//! The steps on qmicli's words as the phone printed them (keeper run 46: tests/fixtures/, each file's first
//! line says which of the run's files it was copied from), and the program run on a stand-in qmicli that
//! answers with them. The refusal's line is libqmi's format string (src/lib.rs), printed by no phone.

use std::cell::Cell;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::Duration;
use walleye_modem_online::{bind_ipa, low_power, mode_in, online, set_accepted, Ipa, Modem};

const REFUSED: &str =
    "error: couldn't set operating mode: QMI protocol error (52): 'DeviceNotReady'\n";

fn captured(file: &str) -> String {
    let at = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(file);
    let text = fs::read_to_string(&at).unwrap_or_else(|e| panic!("{}: {e}", at.display()));
    text.split_once('\n').expect("a first line").1.to_string()
}

#[test]
fn the_captured_answers_are_read() {
    for (file, mode) in [
        ("mode-shutting-down.txt", "shutting-down"),
        ("mode-low-power.txt", "low-power"),
        ("mode-online.txt", "online"),
    ] {
        assert_eq!(mode_in(&captured(file)), Some(mode), "{file}");
    }
    assert!(set_accepted(&captured("set-low-power-accepted.txt")));
    assert!(!set_accepted(REFUSED));
    assert_eq!(mode_in(REFUSED), None);
}

/// A modem that answers from a list of reads (the last one stays) and keeps what it was asked.
struct Fake {
    reads: Vec<String>,
    set_answer: String,
    asked: Vec<String>,
    clock: Cell<u64>,
}

impl Fake {
    fn new(reads: &[&str], set_answer: &str) -> Fake {
        Fake {
            reads: reads.iter().map(|r| r.to_string()).collect(),
            set_answer: set_answer.to_string(),
            asked: Vec::new(),
            clock: Cell::new(0),
        }
    }
}

impl Modem for Fake {
    fn read_mode(&mut self) -> Result<String, String> {
        self.asked.push("read".into());
        Ok(if self.reads.len() > 1 {
            self.reads.remove(0)
        } else {
            self.reads[0].clone()
        })
    }

    fn set_mode(&mut self, mode: &str) -> Result<String, String> {
        self.asked.push(mode.into());
        Ok(self.set_answer.clone())
    }

    fn elapsed(&self) -> Duration {
        Duration::from_secs(self.clock.get())
    }

    fn pause(&mut self, how_long: Duration) {
        self.clock.set(self.clock.get() + how_long.as_secs());
    }
}

const WAIT: Duration = Duration::from_secs(10);

#[test]
fn a_modem_in_shutting_down_is_set_low_power_then_online_and_each_is_read_back() {
    let (down, low, on) = (
        captured("mode-shutting-down.txt"),
        captured("mode-low-power.txt"),
        captured("mode-online.txt"),
    );
    let ok = captured("set-low-power-accepted.txt");
    // not answering at first, then as the run went
    let mut modem = Fake::new(&["", &down, &low, &on], &ok);
    let said = online(&mut modem, WAIT).unwrap();
    assert!(said.contains("read shutting-down"), "{said}");
    assert_eq!(
        modem.asked,
        ["read", "read", "low-power", "read", "online", "read"]
    );
}

#[test]
fn a_modem_already_online_is_left_as_it_is() {
    let mut modem = Fake::new(&[&captured("mode-online.txt")], "");
    assert!(online(&mut modem, WAIT).unwrap().contains("nothing set"));
    assert_eq!(modem.asked, ["read"]);
}

#[test]
fn the_radio_off_step_sets_low_power_once_and_never_online() {
    let (down, low, on) = (
        captured("mode-shutting-down.txt"),
        captured("mode-low-power.txt"),
        captured("mode-online.txt"),
    );
    let ok = captured("set-low-power-accepted.txt");
    for before in [&down, &on] {
        let mut modem = Fake::new(&[before, &low], &ok);
        low_power(&mut modem, WAIT).unwrap();
        assert_eq!(modem.asked, ["read", "low-power", "read"]);
    }
    let mut already = Fake::new(&[&low], "");
    assert!(low_power(&mut already, WAIT)
        .unwrap()
        .contains("nothing set"));
    assert_eq!(already.asked, ["read"]);

    let stand_in = StandIn::new("radio-off", "shutting-down");
    assert!(stand_in.run(&["low-power", "--wait", "5"]).status.success());
    assert!(stand_in.asked().iter().all(|a| !a.ends_with("=online")));
    assert_eq!(stand_in.asked().len(), 3);
}

#[test]
fn a_refused_set_a_mode_that_did_not_take_and_a_silent_modem_each_fail_and_say_why() {
    let down = captured("mode-shutting-down.txt");
    let mut refused = Fake::new(&[&down], REFUSED);
    let why = online(&mut refused, WAIT).unwrap_err();
    assert!(
        why.contains("the set to low-power was not accepted") && why.contains("DeviceNotReady"),
        "{why}"
    );
    assert_eq!(refused.asked, ["read", "low-power"], "online is not asked");

    let mut stays = Fake::new(&[&down], &captured("set-low-power-accepted.txt"));
    let why = online(&mut stays, WAIT).unwrap_err();
    assert!(why.contains("the modem reads shutting-down"), "{why}");

    let mut silent = Fake::new(&["error: couldn't create client\n"], "");
    let why = online(&mut silent, WAIT).unwrap_err();
    assert!(
        why.contains("within 10 s") && why.contains("couldn't create client"),
        "{why}"
    );
    assert!(silent.asked.iter().all(|a| a == "read"), "nothing is set");
}

/// A stand-in qmicli in a temporary folder: it reads the mode from the file `mode`, takes a set by writing it
/// there (the captured answers), and keeps the options it was given in `asked`.
struct StandIn {
    dir: PathBuf,
}

impl StandIn {
    fn new(name: &str, starts_as: &str) -> StandIn {
        let dir = std::env::temp_dir().join(format!("modem-online-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
        let script = format!(
            "#!/bin/sh\necho \"$*\" >> {d}/asked\ncase $3 in\n--dms-get-operating-mode) tail -n +2 \"{f}/mode-$(cat {d}/mode).txt\" ;;\n--dms-set-operating-mode=*) echo \"${{3#*=}}\" > {d}/mode; tail -n +2 {f}/set-low-power-accepted.txt ;;\nesac\n",
            d = dir.display(),
            f = fixtures.display()
        );
        fs::write(dir.join("qmicli"), script).unwrap();
        fs::set_permissions(dir.join("qmicli"), fs::Permissions::from_mode(0o755)).unwrap();
        fs::write(dir.join("mode"), format!("{starts_as}\n")).unwrap();
        StandIn { dir }
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_walleye-modem-online"))
            .args(args)
            .arg("--qmicli")
            .arg(self.dir.join("qmicli"))
            .output()
            .unwrap()
    }

    fn asked(&self) -> Vec<String> {
        fs::read_to_string(self.dir.join("asked"))
            .unwrap_or_default()
            .lines()
            .map(str::to_string)
            .collect()
    }
}

impl Drop for StandIn {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn the_program_asks_qmicli_over_qrtr_and_leaves_an_online_modem_alone_the_second_time() {
    let stand_in = StandIn::new("twice", "shutting-down");
    let first = stand_in.run(&["online", "--wait", "5"]);
    assert!(first.status.success(), "{first:?}");
    let asked: Vec<String> = [
        "get-operating-mode",
        "set-operating-mode=low-power",
        "get-operating-mode",
        "set-operating-mode=online",
        "get-operating-mode",
    ]
    .iter()
    .map(|o| format!("-d qrtr://0 --dms-{o}"))
    .collect();
    assert_eq!(stand_in.asked(), asked);
    let second = stand_in.run(&["online"]);
    assert!(String::from_utf8_lossy(&second.stdout).contains("nothing set"));
    assert_eq!(stand_in.asked().len(), asked.len() + 1);
}

#[test]
fn the_program_fails_at_once_on_a_missing_qmicli_and_refuses_a_wrong_call() {
    let gone = StandIn::new("gone", "online");
    // no waiting cures a program that is not there: said at once, whatever the wait
    let out = Command::new(env!("CARGO_BIN_EXE_walleye-modem-online"))
        .args(["online", "--wait", "600", "--qmicli"])
        .arg(gone.dir.join("no-such-qmicli"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("cannot be run"));
    for wrong in [
        vec!["online", "--wait", "soon"],
        vec!["online", "extra"],
        vec!["onlin"],
        vec![],
    ] {
        assert_eq!(gone.run(&wrong).status.code(), Some(64), "{wrong:?}");
    }
    assert!(gone.asked().is_empty(), "a wrong call asks nothing");
}

/// The IPA as sysfs has it: whether the driver holds the device, and whether a bind takes.
struct FakeIpa {
    held: bool,
    probe_passes: bool,
    binds: u32,
}

impl Ipa for FakeIpa {
    fn bound(&self) -> bool {
        self.held
    }

    fn bind(&mut self) -> Result<(), String> {
        self.binds += 1;
        self.held = self.probe_passes;
        Ok(())
    }
}

#[test]
fn the_ipa_is_bound_once_when_unbound_left_when_bound_and_a_failed_probe_is_said() {
    let ipa = |held, probe_passes| FakeIpa {
        held,
        probe_passes,
        binds: 0,
    };
    let mut unbound = ipa(false, true);
    assert_eq!(bind_ipa(&mut unbound).unwrap(), "the ipa is bound");
    assert_eq!(unbound.binds, 1);
    let mut bound = ipa(true, true);
    assert!(bind_ipa(&mut bound).unwrap().contains("nothing done"));
    assert_eq!(bound.binds, 0);
    let mut failing = ipa(false, false);
    assert!(bind_ipa(&mut failing).unwrap_err().contains("not bound"));
}

/// The program on a made-up driver folder: the device is there once the write to `bind` is made (here it is
/// there before, as the kernel's answer to the write is not a folder's to give), and without the driver's
/// `bind` it says so.
#[test]
fn the_program_binds_through_the_drivers_folder() {
    let dir = std::env::temp_dir().join(format!("modem-ipa-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let run = || {
        Command::new(env!("CARGO_BIN_EXE_walleye-modem-online"))
            .args(["bind-ipa", "--ipa-driver"])
            .arg(&dir)
            .output()
            .unwrap()
    };
    let without = run();
    assert_eq!(without.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&without.stderr).contains("not loaded"));
    // the driver's bind takes the write; the device does not appear, as when its probe fails
    fs::write(dir.join("bind"), "").unwrap();
    let failed = run();
    assert_eq!(failed.status.code(), Some(1));
    assert_eq!(fs::read_to_string(dir.join("bind")).unwrap(), "1e40000.ipa");
    fs::create_dir_all(dir.join("1e40000.ipa")).unwrap();
    assert!(run().status.success());
    let _ = fs::remove_dir_all(&dir);
}
