// SPDX-License-Identifier: MIT OR Apache-2.0
//! The plumbing both tries share: this lab's shell, its host scripts, the phone's serial, and the steps that
//! every try starts or ends with (battery, fastboot, Android back). A try holds one `Lab`, never a copy.

use crate::{host, phone::Shell, settings::Settings};
use std::{
    rc::Rc,
    time::{Duration, Instant},
};

type Done = Result<(), String>;

/// How long the phone has to be listed by fastboot after `adb reboot bootloader`.
const FASTBOOT_WAIT: Duration = Duration::from_secs(90);

/// The two ways to restart a test image that has no self-reboot, over its telnet shell (PMIC run 3 of the keeper).
pub const REBOOT_NOW: &str = "reboot -f";
pub const SYSRQ_REBOOT: &str = "echo b > /proc/sysrq-trigger";
/// What is said when the phone does not return by itself: the one hand step left.
pub const POWER_HOLD: &str =
    "hold the power button about 15 seconds until the phone starts or shows the bootloader screen";

/// What the way back says of one `fastboot reboot` leg: after how long Android came back, or that it did not within the wait (that long).
fn leg_said(leg: u8, waited: Duration, back: bool) -> String {
    let verdict = if back {
        "brought Android back after"
    } else {
        "did not bring Android back within"
    };
    format!(
        "way back: leg {leg} (`fastboot reboot`) {verdict} {} s",
        waited.as_secs()
    )
}

#[derive(Clone)]
pub struct Lab {
    pub s: Rc<Settings>,
}

impl Lab {
    pub fn new(s: Rc<Settings>) -> Lab {
        Lab { s }
    }

    pub fn shell(&self, wait: u64) -> Result<Shell, String> {
        Shell::open(&self.s.address, self.s.port, Duration::from_secs(wait))
    }

    /// A new connection whose shell has answered `echo up-42`: a line sent before the shell starts can be lost, so a connection is trusted only after this.
    pub fn shell_that_answers(&self) -> Result<Shell, String> {
        let mut sh = self.shell(5)?;
        let said = sh.run("echo up-$((6*7))", Duration::from_secs(5))?;
        if said.contains("up-42") {
            Ok(sh)
        } else {
            Err(format!("the shell said: {said}"))
        }
    }

    /// The phone's shell, tried until it answers or `device_wait` is over: the gadget on the bus is not yet telnetd.
    pub fn shell_when_up(&self) -> Result<Shell, String> {
        let until = Instant::now() + Duration::from_secs(self.s.device_wait);
        loop {
            match self.shell_that_answers() {
                Ok(sh) => return Ok(sh),
                Err(e) if Instant::now() >= until => {
                    return Err(format!("no shell within {} s: {e}", self.s.device_wait))
                }
                Err(_) => std::thread::sleep(Duration::from_secs(2)),
            }
        }
    }

    /// What the phone is asked on a new connection when `dmesg` was not answered: how long it has been up, its load, and which processes wait where. It keeps the evidence of a stall (a kernel
    /// that is wedged, a line lost on a fresh connection and a blocked reader leave different files); it does not decide the cause (research walleye-osfact-display-dmesg-silent-read).
    pub const STALL_PROBE: &'static str =
        "cat /proc/uptime /proc/loadavg; (ps -o pid,stat,wchan,args 2>&1 || ps 2>&1)";

    /// The phone's kernel log, bounded by `wait`. A `dmesg` not answered in time is not the end of the read: the lines that did come are kept (`dmesg-partial.txt`), the phone is asked
    /// on a NEW connection whether it lives ([`Lab::STALL_PROBE`], kept as `dmesg-stall.txt`), and `dmesg` is asked there once more; if that answers, `sh` becomes the new connection
    /// and the log is the answer, said on the way. Otherwise the error says how many lines came and whether a new connection answers: not known yet, never a verdict on the log.
    pub fn read_dmesg(&self, sh: &mut Shell, wait: Duration) -> Result<String, String> {
        let (lines, ended) = sh.run_partial("dmesg", wait)?;
        if ended {
            return Ok(lines.join("\n"));
        }
        // the evidence is kept redacted (the serial is in the command line) and a failed save is said, never a reason to give up the read
        let kept = |name: &str, text: &str| {
            if let Err(e) = self.save(name, &crate::touch::redact(text)) {
                println!("NOT KNOWN YET: {name} could not be kept: {e}");
            }
        };
        kept("dmesg-partial.txt", &lines.join("\n"));
        let mut fresh = match self.shell_that_answers() {
            Ok(f) => f,
            Err(e) => {
                kept(
                    "dmesg-stall.txt",
                    &format!("no new connection answers: {e}"),
                );
                return Err(format!(
                    "`dmesg` was not answered within {} s ({} lines came, kept in dmesg-partial.txt) and no new connection answers ({e}): the phone's shell is not known yet",
                    wait.as_secs(),
                    lines.len()
                ));
            }
        };
        let probe = match fresh.run(Self::STALL_PROBE, Duration::from_secs(10)) {
            Ok(p) => p,
            Err(e) => format!("the probe was not answered: {e}"),
        };
        kept("dmesg-stall.txt", &probe);
        match fresh.run("dmesg", wait) {
            Ok(text) => {
                println!(
                    "  dmesg was not answered on the first connection within {} s ({} lines came); the new connection answered ({} lines); kept: dmesg-partial.txt, dmesg-stall.txt",
                    wait.as_secs(),
                    lines.len(),
                    text.lines().count()
                );
                *sh = fresh;
                Ok(text)
            }
            Err(_) => Err(format!(
                "`dmesg` was not answered within {} s on two connections ({} lines came on the first, kept in dmesg-partial.txt); a new connection answers other commands (dmesg-stall.txt holds its uptime, load and processes)",
                wait.as_secs(),
                lines.len()
            )),
        }
    }

    /// Keep what a try read in its folder of the lab's material (mode 700, never in git).
    pub fn save(&self, name: &str, text: &str) -> Done {
        std::fs::create_dir_all(&self.s.out)
            .map_err(|e| format!("{}: {e}", self.s.out.display()))?;
        let _ = std::fs::set_permissions(
            &self.s.out,
            std::os::unix::fs::PermissionsExt::from_mode(0o700),
        );
        std::fs::write(self.s.out.join(name), format!("{text}\n"))
            .map_err(|e| format!("{name}: {e}"))
    }

    pub fn script(
        &self,
        name: &str,
        args: &[&str],
        env: &[(&str, &str)],
    ) -> Result<String, String> {
        host::script(&self.s.host_script(name), args, env)
    }

    /// The phone's serial, the first of device.toml; an unreadable file or one without a serial is named.
    pub fn serial(&self) -> Result<String, String> {
        let path = self.s.device_toml();
        let toml =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        host::serial_of(&toml).ok_or_else(|| format!("no serial in {}", path.display()))
    }

    /// The battery is above the lab's minimum (a skip - nothing answers - stops the run too: not known yet).
    pub fn battery_is_good(&self) -> Done {
        let toml = self.s.device_toml();
        self.script("battery-ok.sh", &[&toml.to_string_lossy()], &[])
            .map(|_| ())
    }

    /// The phone is in fastboot: already, or taken there from Android by `adb reboot bootloader`.
    pub fn phone_is_in_fastboot(&self) -> Done {
        host::to_fastboot(
            &self.s.adb,
            &self.s.fastboot,
            &self.serial()?,
            FASTBOOT_WAIT,
        )
    }

    /// Fastboot lists this lab's phone now.
    pub fn in_fastboot(&self) -> Result<bool, String> {
        host::in_fastboot(&self.s.fastboot, &self.serial()?)
    }

    /// UFS is off in the image (the gate every image passes before a boot, decision 2026-11-19-walleye-ufs-off-by-a-gate).
    pub fn ufs_is_off(&self, image: &std::path::Path) -> Done {
        let image = image.to_string_lossy().into_owned();
        let line = self.script("ufs-off-image.sh", &[&image], &[])?;
        if line.starts_with("pass ") {
            Ok(())
        } else {
            Err(line)
        }
    }

    /// Boot the image from the phone's fastboot, from memory: nothing is written to it.
    pub fn boot_image(&self, image: &std::path::Path) -> Done {
        let mut c = std::process::Command::new(&self.s.lpoco);
        c.args(["lab", "--device"])
            .arg(self.s.device_toml())
            .args(["fastboot", "boot", "now"])
            .arg(image);
        let said = host::run(c)?;
        if said.ok {
            Ok(())
        } else {
            Err(format!("the boot did not go: {}", said.text))
        }
    }

    /// Android answers now (one look, no waiting).
    pub fn is_on_android_now(&self) -> bool {
        self.android_within(0, Duration::from_secs(1)).is_ok()
    }

    /// The phone is back on Android (adb device, boot completed, not parked in fastboot).
    pub fn android_is_back(&self) -> Done {
        self.android_within(self.s.back_wait, Duration::from_secs(5))
    }

    /// Android answers within `secs` (one look when 0), looked at again every `poll`.
    pub fn android_within(&self, secs: u64, poll: Duration) -> Done {
        let until = Instant::now() + Duration::from_secs(secs);
        let toml = self.s.device_toml();
        loop {
            match self.script("idle-android.sh", &[&toml.to_string_lossy()], &[]) {
                Ok(_) => return Ok(()),
                Err(e) if Instant::now() >= until => {
                    return Err(format!("not back on Android within {secs} s: {e}"))
                }
                Err(_) => std::thread::sleep(poll),
            }
        }
    }

    /// `fastboot reboot` for the phone in the bootloader; what it answers is not read (the phone is on its way).
    pub fn fastboot_reboot(&self) {
        let mut c = std::process::Command::new(&self.s.fastboot);
        c.args(["-s", &self.serial().unwrap_or_default(), "reboot"]);
        let _ = host::run(c);
    }

    /// The way back, the last step of an attended try however it ended: the phone ends on Android without a hand step.
    /// Already on Android: nothing is sent. In fastboot: `fastboot reboot`, and once more when the phone still lists in fastboot after it. On a test image's shell: `reboot -f`, and
    /// when Android does not come, the sysrq trigger. A phone that does not return is said so, with the power-hold
    /// sentence ([`POWER_HOLD`]) - the only hand step left.
    pub fn way_back(&self) -> Done {
        let poll = Duration::from_secs(1);
        if self.android_within(0, poll).is_ok() {
            println!("way back: the phone is on Android already; nothing sent");
            return Ok(());
        }
        // a phone that still lists in fastboot after the first `fastboot reboot` is sent ONE more (rerun 7: the second was the leg that worked), each leg timed, no third
        let mut still_in_fastboot = false;
        for leg in [1u8, 2] {
            if !self.in_fastboot().unwrap_or(false) {
                break;
            }
            println!(
                "way back: leg {leg}, `fastboot reboot`, then Android within {} s",
                self.s.back_wait
            );
            let sent = Instant::now();
            self.fastboot_reboot();
            let back = self.android_within(self.s.back_wait, poll).is_ok();
            println!("{}", leg_said(leg, sent.elapsed(), back));
            if back {
                return Ok(());
            }
            still_in_fastboot = leg == 2 && self.in_fastboot().unwrap_or(false);
        }
        if still_in_fastboot {
            // a phone in fastboot has no shell: nothing more is tried, the hand command is said at once
            return Err(format!(
                "the phone is still in fastboot after two `fastboot reboot` (each waited {} s): by hand `fastboot reboot`, else {POWER_HOLD}",
                self.s.back_wait
            ));
        }
        let mut shell_answered = false;
        for command in [REBOOT_NOW, SYSRQ_REBOOT] {
            let Ok(mut sh) = self.shell(3) else { continue };
            shell_answered = true;
            println!(
                "way back: leg on the image's shell, `{command}`, then Android within {} s",
                self.s.back_wait
            );
            // the phone hangs up as it goes down: its answer is not read
            let _ = sh.run_partial(command, Duration::from_secs(3));
            if self.android_within(self.s.back_wait, poll).is_ok() {
                return Ok(());
            }
        }
        // no shell: the phone may be restarting by itself; look once more for as long as the wait
        if !shell_answered && self.android_within(self.s.back_wait, poll).is_ok() {
            return Ok(());
        }
        Err(format!(
            "the phone did not come back to Android within {} s of each way: {POWER_HOLD}",
            self.s.back_wait
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lab_in(name: &str, device_toml: Option<&str>) -> Lab {
        let d = std::env::temp_dir().join(format!("wt-lab-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        if let Some(t) = device_toml {
            std::fs::write(d.join("device.toml"), t).unwrap();
        }
        let mut s = Settings::stand_in(crate::settings::Try::Touch);
        s.lab = d;
        Lab::new(Rc::new(s))
    }

    /// A lab whose fastboot lists the phone always and logs each `reboot` it is sent, and whose idle-android check passes once that log holds `needs` lines: the phone that
    /// stays in fastboot after the first `fastboot reboot` (rerun 7, research walleye-fastboot-reboot-stays-in-fastboot-causes-ranked: a second `fastboot reboot` was the leg that
    /// brought Android home). Returns the lab and the reboot log's path. No clock decides: the count does.
    fn fastboot_lab(name: &str, needs: u32) -> (Lab, std::path::PathBuf) {
        let lab = lab_in(name, Some("[connection]\nserial = \"SER1\"\n"));
        let d = lab.s.lab.clone();
        let log = d.join("fastboot.log");
        std::fs::create_dir_all(d.join("tests/host")).unwrap();
        crate::fixture::executable(
            &d.join("tests/host/idle-android.sh"),
            &format!(
                "[ \"$(cat '{0}' 2>/dev/null | wc -l)\" -ge {needs} ] && echo 'pass walleye-idle-android host back' && exit 0\necho 'fail walleye-idle-android not yet'; exit 1\n",
                log.display()
            ),
        );
        crate::fixture::executable(
            &d.join("fastboot"),
            &format!(
                "#!/bin/sh\nif [ \"$3\" = reboot ]; then echo reboot >> '{0}'; exit 0; fi\necho 'SER1 fastboot'\n",
                log.display()
            ),
        );
        let mut s = (*lab.s).clone();
        s.fastboot = d.join("fastboot").to_string_lossy().into_owned();
        s.back_wait = 2;
        s.port = crate::phone::fake::closed();
        s.address = "127.0.0.1".into();
        (Lab::new(Rc::new(s)), log)
    }

    fn reboots(log: &std::path::Path) -> usize {
        std::fs::read_to_string(log).map_or(0, |t| t.lines().count())
    }

    #[test]
    fn a_phone_that_stays_in_fastboot_after_the_first_reboot_is_sent_one_more() {
        let (lab, log) = fastboot_lab("twice", 2);
        lab.way_back().unwrap();
        assert_eq!(reboots(&log), 2);
    }

    #[test]
    fn a_phone_that_is_back_after_the_first_reboot_is_sent_no_second() {
        let (lab, log) = fastboot_lab("once", 1);
        lab.way_back().unwrap();
        assert_eq!(reboots(&log), 1);
    }

    #[test]
    fn a_phone_still_in_fastboot_after_two_reboots_is_sent_no_third_and_gets_the_hand_command() {
        let (lab, log) = fastboot_lab("never", 99);
        let e = lab.way_back().unwrap_err();
        assert_eq!(reboots(&log), 2);
        assert!(
            e.contains("still in fastboot after two `fastboot reboot`"),
            "{e}"
        );
        assert!(e.contains("fastboot reboot"), "{e}");
        assert!(e.contains(POWER_HOLD), "{e}");
    }

    #[test]
    fn each_leg_is_said_with_its_time_and_whether_it_brought_android() {
        assert_eq!(
            leg_said(1, Duration::from_secs(42), true),
            "way back: leg 1 (`fastboot reboot`) brought Android back after 42 s"
        );
        assert_eq!(
            leg_said(2, Duration::from_secs(2), false),
            "way back: leg 2 (`fastboot reboot`) did not bring Android back within 2 s"
        );
    }

    // The shell legs of the way back, on stand-in phones (ported from the removed pmic `the_way_back` module,
    // `git show a855d3a:tools/walleye-tries/src/pmic.rs`; the stand-in phone is `phone::fake`). No clock decides:
    // Android is "back" when the stand-in phone has restarted.

    /// A lab whose idle-android check passes once the file `marker` is in the lab's folder (the stand-in phone
    /// creates it when it restarts), or never when `marker` is None; fastboot lists nothing.
    fn shell_lab(name: &str, marker: Option<&str>) -> (Lab, std::path::PathBuf) {
        let lab = lab_in(name, Some("[connection]\nserial = \"SER1\"\n"));
        let d = lab.s.lab.clone();
        std::fs::create_dir_all(d.join("tests/host")).unwrap();
        // a marker left by an earlier run with the same pid would read as "already on Android"
        for m in ["restarted", "sysrq-sent"] {
            let _ = std::fs::remove_file(d.join(m));
        }
        let check = match marker {
            Some(m) => format!(
                "[ -e \"{0}/{m}\" ] && echo 'pass walleye-idle-android host back' && exit 0\necho 'fail walleye-idle-android not yet'; exit 1\n",
                d.display()
            ),
            None => "echo 'fail walleye-idle-android not yet'; exit 1\n".into(),
        };
        crate::fixture::executable(&d.join("tests/host/idle-android.sh"), &check);
        crate::fixture::executable(&d.join("fastboot"), "#!/bin/sh\nexit 0\n");
        let mut s = (*lab.s).clone();
        s.fastboot = d.join("fastboot").to_string_lossy().into_owned();
        s.back_wait = 3;
        s.address = "127.0.0.1".into();
        (Lab::new(Rc::new(s)), d)
    }

    fn on_port(lab: &Lab, port: u16) -> Lab {
        let mut s = (*lab.s).clone();
        s.port = port;
        Lab::new(Rc::new(s))
    }

    #[test]
    fn a_test_image_is_sent_reboot_f_over_its_shell() {
        let (lab, d) = shell_lab("reboot", Some("restarted"));
        let port = crate::phone::fake::phone_marking(
            vec![(REBOOT_NOW, "!going")],
            vec![],
            Some(d.join("restarted")),
        );
        on_port(&lab, port).way_back().unwrap();
        assert!(d.join("restarted").exists(), "reboot -f was not sent");
    }

    #[test]
    fn when_reboot_f_does_nothing_the_sysrq_trigger_is_sent() {
        // Android returns only when the phone restarts, which only the sysrq command makes it do
        let (lab, d) = shell_lab("sysrq", Some("restarted"));
        let port = crate::phone::fake::phone_marking(
            vec![(REBOOT_NOW, "ignored"), ("sysrq-trigger", "!going")],
            vec![],
            Some(d.join("restarted")),
        );
        on_port(&lab, port).way_back().unwrap();
        assert!(
            d.join("restarted").exists(),
            "the sysrq command was not sent"
        );
    }

    #[test]
    fn a_silent_shell_and_no_android_says_the_power_hold_sentence() {
        let (lab, _d) = shell_lab("silent", None);
        let e = on_port(&lab, crate::phone::fake::closed())
            .way_back()
            .unwrap_err();
        assert!(e.contains(POWER_HOLD), "{e}");
    }

    #[test]
    fn a_shell_that_answers_and_a_phone_that_stays_away_says_it_after_both_ways() {
        let (lab, d) = shell_lab("stays", None);
        // the first way is ignored, the second is sent (the phone marks it) and Android still does not come
        let port = crate::phone::fake::phone_marking(
            vec![(REBOOT_NOW, "ignored"), ("sysrq-trigger", "!x")],
            vec![],
            Some(d.join("sysrq-sent")),
        );
        let e = on_port(&lab, port).way_back().unwrap_err();
        assert!(d.join("sysrq-sent").exists(), "the second way was not sent");
        assert!(e.contains("did not come back to Android"), "{e}");
        assert!(e.contains(POWER_HOLD), "{e}");
    }

    /// source: a kernel log a phone printed, 378 lines and 27 KB (tests/fixtures/phone-text/SOURCES.toml, display-b-r5-smmu-id-dmesg-20261128.cap) - the size run 1's `dmesg` had to carry.
    const CAPTURED_DMESG: &str =
        include_str!("../../../tests/fixtures/phone-text/display-b-r5-smmu-id-dmesg-20261128.cap");

    fn dmesg_lab(name: &str, port: u16) -> Lab {
        let lab = lab_in(name, None);
        let mut s = (*lab.s).clone();
        s.port = port;
        s.out = lab.s.lab.join("out");
        Lab::new(Rc::new(s))
    }

    #[test]
    fn a_captured_log_of_the_real_size_is_read_whole_within_its_bound() {
        let port = crate::phone::fake::phone(vec![("dmesg", CAPTURED_DMESG)], vec![]);
        let lab = dmesg_lab("dmesg-size", port);
        let mut sh = lab.shell(5).unwrap();
        let t = Instant::now();
        let text = lab.read_dmesg(&mut sh, Duration::from_secs(20)).unwrap();
        assert!(t.elapsed() < Duration::from_secs(5), "{:?}", t.elapsed());
        assert_eq!(text.lines().count(), CAPTURED_DMESG.lines().count());
        assert!(
            !lab.s.out.join("dmesg-partial.txt").exists(),
            "a read that ended keeps no stall files"
        );
    }

    #[test]
    fn a_first_dmesg_that_is_never_answered_is_asked_again_on_a_new_connection_and_the_stall_is_kept(
    ) {
        // the first asker of "dmesg" on any connection hangs (the stand-in's `?once=`), the next gets the log
        let port = crate::phone::fake::phone(
            vec![
                ("dmesg", "?once=[    0.1] first\n[    0.2] second"),
                ("echo up-", "up-42"),
                ("cat /proc/uptime", "17.5 3.0\n0.00 0.00 0.00 1/80 600\n  PID STAT WCHAN ARGS\n    1 S    -     init"),
            ],
            vec![],
        );
        let lab = dmesg_lab("dmesg-retry", port);
        let mut sh = lab.shell(5).unwrap();
        let text = lab.read_dmesg(&mut sh, Duration::from_secs(2)).unwrap();
        assert_eq!(text, "[    0.1] first\n[    0.2] second");
        let stall = std::fs::read_to_string(lab.s.out.join("dmesg-stall.txt")).unwrap();
        assert!(
            stall.contains("17.5 3.0") && stall.contains("init"),
            "{stall}"
        );
        assert!(lab.s.out.join("dmesg-partial.txt").exists());
        // `sh` is the connection that answered: it works for the commands after
        assert_eq!(sh.run("dmesg", Duration::from_secs(2)).unwrap(), text);
    }

    #[test]
    fn the_lines_that_came_before_a_stall_are_kept_redacted_and_counted() {
        // a dmesg that prints two lines (the second the command line, serial in it: the phone's own format, from the captured log's line) and then never ends
        let port = crate::phone::fake::phone(
            vec![
                ("dmesg", "?partial=[    0.0] Linux version 7\n[    0.0] Kernel command line: ignore_loglevel androidboot.serialno=SECRET123 panic=5"),
                ("echo up-", "up-42"),
                ("cat /proc/uptime", "17.5 3.0"),
            ],
            vec![],
        );
        let lab = dmesg_lab("dmesg-partial", port);
        let mut sh = lab.shell(5).unwrap();
        let e = lab.read_dmesg(&mut sh, Duration::from_secs(2)).unwrap_err();
        assert!(e.contains("2 lines came"), "{e}");
        let kept = std::fs::read_to_string(lab.s.out.join("dmesg-partial.txt")).unwrap();
        assert!(
            kept.contains("Linux version 7") && kept.contains("ignore_loglevel"),
            "{kept}"
        );
        assert!(
            kept.contains("androidboot.serialno=REDACTED") && !kept.contains("SECRET123"),
            "{kept}"
        );
    }

    #[test]
    fn a_dmesg_never_answered_on_two_connections_ends_the_read_within_two_bounds_as_not_known_yet()
    {
        let port = crate::phone::fake::phone(
            vec![
                ("dmesg", "?"),
                ("echo up-", "up-42"),
                ("cat /proc/uptime", "17.5 3.0"),
            ],
            vec![],
        );
        let lab = dmesg_lab("dmesg-stall", port);
        let mut sh = lab.shell(5).unwrap();
        let t = Instant::now();
        let e = lab.read_dmesg(&mut sh, Duration::from_secs(2)).unwrap_err();
        assert!(t.elapsed() < Duration::from_secs(12), "{:?}", t.elapsed());
        assert!(
            e.contains("two connections") && e.contains("0 lines came"),
            "{e}"
        );
        let stall = std::fs::read_to_string(lab.s.out.join("dmesg-stall.txt")).unwrap();
        assert!(
            stall.contains("17.5 3.0"),
            "the probe was asked and kept: {stall}"
        );
    }

    #[test]
    fn a_new_connection_that_does_not_answer_its_handshake_is_said_and_no_connection_is_trusted() {
        let port = crate::phone::fake::phone(vec![("dmesg", "?")], vec![]);
        let lab = dmesg_lab("dmesg-gone", port);
        let mut sh = lab.shell(5).unwrap();
        // the stand-in's one hung connection holds the port, but the next `echo up-42` is answered "" (no table row): no handshake
        let e = lab.read_dmesg(&mut sh, Duration::from_secs(2)).unwrap_err();
        assert!(e.contains("no new connection answers"), "{e}");
    }

    #[test]
    fn the_serial_is_read_and_a_missing_file_or_serial_is_named() {
        let ok = lab_in("ok", Some("[connection]\nserial = \"SER1\"\n"));
        assert_eq!(ok.serial().unwrap(), "SER1");
        let none = lab_in("none", Some("[x]\n"));
        assert!(none.serial().unwrap_err().contains("no serial in"));
        let gone = lab_in("gone", None);
        let e = gone.serial().unwrap_err();
        assert!(e.contains("device.toml"), "{e}");
        assert!(gone
            .phone_is_in_fastboot()
            .unwrap_err()
            .contains("device.toml"));
    }
}
