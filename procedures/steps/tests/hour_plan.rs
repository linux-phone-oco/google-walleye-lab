//! proven-5's two plans (research/walleye-bootimage/2026-12-24-proven-5/: install.toml, the pack's, and install-hour.toml): their checks are run here as shell
//! lines against stand-ins for what they read and run on the root (the uptime, the report folder, the boot log, lpoco-health, rc-status, sleep), and against what
//! two runs of the phone printed. The root's shell is busybox's and its ssh is not here: what a line does on the phone is the keeper's run.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const PLANS: &str = "research/walleye-bootimage/2026-12-24-proven-5";

/// Run 54's root said UNHEALTHY; run 55's said healthy with 0 fail (each run's own log of its check).
const RUN_54: &str = "research/walleye-bootimage/2026-12-23-migration-run-54";
const RUN_55: &str = "research/walleye-bootimage/2026-12-24-root-healthy-run-55";

fn repo(path: &str) -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path);
    fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn plan(name: &str) -> String {
    repo(&format!("{PLANS}/{name}"))
}

/// The check of a plan's enter step.
fn check_of(name: &str) -> String {
    let t: toml::Table = plan(name).parse().expect("the plan parses");
    t["install"]["step"]
        .as_array()
        .unwrap()
        .iter()
        .find_map(|s| s.get("check").and_then(|c| c.as_str()))
        .expect("the enter step's check")
        .to_string()
}

/// The line image-install sends over ssh for a plan's check, as its dry run says it (quoted for the device's shell).
fn sent(dry_run: &str) -> String {
    plan(dry_run)
        .lines()
        .find_map(|l| {
            let (_, line) = l.strip_prefix("over ssh to ")?.split_once(": ")?;
            Some(line.rsplit_once(" (tried every second")?.0.to_string())
        })
        .expect("the dry run's check line")
}

/// What one run of the phone printed on its check's last try: the boot log and the report.
fn phone(run: &str) -> (String, String) {
    let detail = repo(&format!("{run}/install.log.detail.txt"));
    let said: Vec<&str> = detail
        .lines()
        .filter_map(|l| l.split_once("] < ").map(|(_, said)| said))
        .collect();
    let at = |mark: &str| said.iter().rposition(|l| *l == mark).expect("the mark");
    let (log, latest) = (at("---boot-log"), at("---latest"));
    let lines = |of: &[&str]| of.iter().map(|l| format!("{l}\n")).collect::<String>();
    let report = said[latest + 1..]
        .iter()
        .take_while(|l| l.starts_with('{'))
        .copied()
        .collect::<Vec<_>>();
    (lines(&said[log + 1..latest]), lines(&report))
}

/// A made-up root: the files the checks read and the programs they run, in one folder.
struct Root {
    dir: PathBuf,
}

/// What one try of a check came to.
struct Try {
    ok: bool,
    said: String,
}

const HEALTHY: &str = "healthy: 22 pass, 9 in known gaps, 11 not measured, 0 fail";

impl Root {
    /// `uptime` in seconds; `suite` is the stand-in lpoco-health's body. The boot's suite has said it is healthy.
    fn new(name: &str, uptime: u32, suite: &str) -> Root {
        let dir = std::env::temp_dir().join(format!("check-root-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("bin")).unwrap();
        fs::create_dir_all(dir.join("reports")).unwrap();
        fs::write(dir.join("init"), "").unwrap();
        fs::write(dir.join("uptime"), format!("{uptime}.42 1.00\n")).unwrap();
        fs::write(dir.join("lease"), "9999\n").unwrap();
        fs::write(dir.join("reports/boot.jsonl"), "{\"run\":\"boot\"}\n").unwrap();
        std::os::unix::fs::symlink("boot.jsonl", dir.join("reports/latest.jsonl")).unwrap();
        let root = Root { dir };
        root.boot_said(&format!("lpoco-health boot: {HEALTHY}\n"));
        root.program("dmesg", "echo walleye-petter: the watchdog is petted");
        root.program("rc-status", "echo Runlevel: default");
        root.program("rc-service", "echo ' * status: started'");
        root.program("lpoco-health", suite);
        root
    }

    /// The root as a run of the phone found it.
    fn of_the_run(name: &str, run: &str) -> Root {
        let (log, report) = phone(run);
        let root = Root::new(name, 170, "echo \"$1\" >> $D/started");
        root.boot_said(&log);
        fs::write(root.dir.join("reports/boot.jsonl"), report).unwrap();
        root
    }

    fn boot_said(&self, log: &str) {
        fs::write(self.dir.join("boot.log"), log).unwrap();
    }

    fn at(&self, name: &str) -> String {
        self.dir.join(name).display().to_string()
    }

    fn program(&self, name: &str, body: &str) {
        let p = self.dir.join("bin").join(name);
        fs::write(&p, format!("#!/bin/sh\nD={}\n{body}\n", self.dir.display())).unwrap();
        fs::set_permissions(&p, fs::Permissions::from_mode(0o755)).unwrap();
    }

    /// One try of the pack's check, with each path of the root moved here.
    fn try_boot(&self, check: &str) -> Try {
        self.run(check.to_string(), &[])
    }

    /// One try of the hour's check: it names the hour's own places too.
    fn try_hour(&self, check: &str) -> Try {
        self.run(
            check.to_string(),
            &[
                // the check's own /tmp first: the made-up root's folder may itself be below a /tmp
                ("/tmp/hour", self.at("hour")),
                ("/proc/uptime", self.at("uptime")),
                ("/run/walleye/lease", self.at("lease")),
                ("sleep 30;", "/bin/sleep 0.05;".to_string()),
            ],
        )
    }

    fn run(&self, mut check: String, first: &[(&str, String)]) -> Try {
        let both = [
            ("/sbin/init", self.at("init")),
            ("/var/lib/lpoco-health", self.at("reports")),
            ("/var/log/lpoco-health-boot.log", self.at("boot.log")),
            ("/tmp/lpoco-health-boot.log", self.at("journal.log")),
            ("/tmp/walleye-petter-said", self.at("petter-said")),
            // the pid file and the /proc folder the login reading reads
            ("/run/sshd.pid 2>", format!("{} 2>", self.at("sshd.pid"))),
            ("/proc/${p:-0}/stat", self.at("proc/${p:-0}/stat")),
            ("/proc/uptime", self.at("uptime")),
            ("/sbin:/usr/sbin:", String::new()),
            // the check's sleeps are cut short: what it waits for is judged, not the seconds (by path: busybox's
            // shell has a sleep of its own, so a stand-in program would not be asked)
            ("sleep 1;", "/bin/sleep 0.05;".to_string()),
        ];
        // every check reads the report's folder; what else it names is moved where it is named
        assert!(check.contains("/var/lib/lpoco-health"), "{check}");
        for (there, here) in first.iter().chain(&both) {
            check = check.replace(there, here);
        }
        let path = std::env::var("PATH").unwrap_or_default();
        let out = Command::new("sh")
            .args(["-c", &check])
            .env("PATH", format!("{}:{path}", self.at("bin")))
            .env_remove("HEALTH_SAID")
            .output()
            .expect("sh runs");
        Try {
            ok: out.status.success(),
            said: format!(
                "{}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            ),
        }
    }

    fn suite_starts(&self) -> usize {
        fs::read_to_string(self.dir.join("started")).map_or(0, |s| s.lines().count())
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

/// A stand-in suite that writes a report of its own, says its verdict and ends with `status`.
fn suite(verdict: &str, status: u8) -> String {
    format!(
        "echo \"$1\" >> $D/started\necho '{{\"run\":\"hour\"}}' > $D/reports/hour.jsonl\nrm $D/reports/latest.jsonl\nln -s hour.jsonl $D/reports/latest.jsonl\necho 'lpoco-health hour: {verdict}' >&2\nexit {status}"
    )
}

fn said_whole(t: &Try, lines: &str) {
    for line in lines.lines() {
        assert!(t.said.contains(line), "not said: {line}\n{}", t.said);
    }
}

#[test]
fn the_packs_check_fails_on_run_54s_report_and_holds_on_run_55s() {
    let manifest: toml::Table = repo("device.toml").parse().unwrap();
    let declared = manifest["install"]["root"]["check"].as_str().unwrap();
    for (name, check) in [
        ("declared", declared.to_string()),
        ("plan", check_of("install.toml")),
        ("sent", sent("dry-run-install.txt")),
    ] {
        let ill = Root::of_the_run(&format!("run-54-{name}"), RUN_54);
        let (log, report) = phone(RUN_54);
        assert!(log.contains(": UNHEALTHY: 10 failing of 42"), "{log}");
        // image-install tries it again until check_wait: each try fails the same, says the whole of it and runs no suite
        for _ in 0..2 {
            let t = ill.try_boot(&check);
            assert!(!t.ok, "{name}: {}", t.said);
            said_whole(&t, &log);
            said_whole(&t, &report);
        }
        assert_eq!(ill.suite_starts(), 0);

        let well = Root::of_the_run(&format!("run-55-{name}"), RUN_55);
        let (log, report) = phone(RUN_55);
        assert!(log.contains(HEALTHY), "{log}");
        let t = well.try_boot(&check);
        assert!(t.ok, "{name}: {}", t.said);
        said_whole(&t, &log);
        said_whole(&t, &report);
    }
}

/// Under systemd (walleye's Debian root, which has no rc-status) the same line reads the health service's journal,
/// says the failed units and the boot time, and judges the verdict there. The programs are stand-ins: the root's own
/// journal is not captured yet.
#[test]
fn under_systemd_the_packs_check_judges_the_verdict_of_the_journal() {
    let manifest: toml::Table = repo("device.toml").parse().unwrap();
    let check = manifest["install"]["root"]["check"].as_str().unwrap();
    for (name, said, ok) in [
        ("well", HEALTHY, true),
        ("ill", "UNHEALTHY: 1 failing of 42", false),
    ] {
        let root = Root::new(&format!("systemd-{name}"), 170, "exit 0");
        fs::remove_file(root.dir.join("bin/rc-status")).unwrap();
        root.program("systemctl", "echo 'stand-in: the failed units'");
        root.program("systemd-analyze", "echo 'stand-in: the boot time'");
        root.program("journalctl", &format!("echo 'lpoco-health boot: {said}'"));
        let t = root.try_boot(check);
        assert_eq!(t.ok, ok, "{name}: {}", t.said);
        for words in ["the failed units", "the boot time", said] {
            assert!(t.said.contains(words), "not said: {words}\n{}", t.said);
        }
    }
}

/// A try the phone dies in, or one past image-install's 60 s, leaves nothing in install.log. So the first try of a
/// root with no report yet says the petter's lines and ends at once, and only the later tries wait. The line is the
/// petter's own format (lab-tools lease-petter/src/klog.rs).
#[test]
fn the_first_try_with_no_report_yet_says_the_petters_lines_and_ends_at_once() {
    let manifest: toml::Table = repo("device.toml").parse().unwrap();
    let check = manifest["install"]["root"]["check"].as_str().unwrap();
    let guarded = "lpoco-lease-petter: GUARDED: /dev/watchdog0 qcom_wdt 17817000.watchdog";
    let root = Root::new("petter", 90, "exit 0");
    fs::remove_file(root.dir.join("reports/latest.jsonl")).unwrap();
    root.program("dmesg", &format!("echo '{guarded}'; echo 'another line'"));
    let first = root.try_boot(check);
    assert!(!first.ok, "{}", first.said);
    assert!(first.said.contains(guarded), "{}", first.said);
    assert!(!first.said.contains("another line"), "{}", first.said);
    assert!(!first.said.contains("---waited"), "{}", first.said);
    let second = root.try_boot(check);
    assert!(!second.ok, "{}", second.said);
    assert!(second.said.contains(guarded), "{}", second.said);
    assert!(second.said.contains("---waited 40 s"), "{}", second.said);
}

/// Boot-to-login is read the same way on both roots (walleye_tries::login_time): the sshd listener's start, field 22 of its /proc stat in USER_HZ
/// ticks (Documentation/filesystems/proc.rst; USER_HZ is 100 on arm64, include/asm-generic/param.h), and the kernel's time it was read at. The stat
/// line is the format of that file, its command with a space and a parenthesis in it.
#[test]
fn every_try_says_when_the_sshd_listener_started_and_when_it_was_read() {
    let manifest: toml::Table = repo("device.toml").parse().unwrap();
    let check = manifest["install"]["root"]["check"].as_str().unwrap();
    let stat =
        "1234 (sshd: a ) name) S 1 1234 1234 0 -1 4194560 100 0 0 0 5 3 0 0 20 0 1 0 8055 9000 300";
    let root = Root::new("login", 90, "exit 0");
    fs::remove_file(root.dir.join("reports/latest.jsonl")).unwrap();
    fs::write(root.dir.join("sshd.pid"), "1234\n").unwrap();
    fs::create_dir_all(root.dir.join("proc/1234")).unwrap();
    fs::write(root.dir.join("proc/1234/stat"), format!("{stat}\n")).unwrap();
    let said = "reading login: sshd listener started at 80.55 s of kernel time, read at 90.42 s";
    for _ in 0..2 {
        let t = root.try_boot(check);
        assert!(t.said.contains(said), "not said: {said}\n{}", t.said);
    }
    fs::remove_file(root.dir.join("sshd.pid")).unwrap();
    let t = root.try_boot(check);
    assert!(
        t.said
            .contains("reading login: not read: no sshd listener named by /run/sshd.pid"),
        "{}",
        t.said
    );
}

#[test]
fn anything_but_a_healthy_verdict_with_0_fail_fails_the_packs_check() {
    let check = check_of("install.toml");
    let line = |said: &str| format!("lpoco-health 19700101-000222: {said}\n");
    let quoting = format!("UNHEALTHY: 1 failing of 42 - a/b (lpoco-health x: {HEALTHY})");
    for (name, log) in [
        ("empty", String::new()),
        ("error", "lpoco-health: cannot write x\n".to_string()),
        ("quoting", line(&quoting)),
        (
            "later-ill",
            line(HEALTHY) + &line("UNHEALTHY: 1 failing of 42"),
        ),
        (
            "ten-fail",
            line("healthy: 22 pass, 9 in known gaps, 11 not measured, 10 fail"),
        ),
    ] {
        let root = Root::new(&format!("not-{name}"), 170, "exit 0");
        root.boot_said(&log);
        let t = root.try_boot(&check);
        assert!(!t.ok, "{name}: {}", t.said);
    }
    // what lpoco-health appends to a healthy verdict keeps it healthy
    let root = Root::new("appended", 170, "exit 0");
    root.boot_said(&line(&format!(
        "{HEALTHY}; a known gap now passes: a/b [conditions: no-modem, no-network]"
    )));
    let t = root.try_boot(&check);
    assert!(t.ok, "{}", t.said);
}

#[test]
fn before_an_hour_of_uptime_the_check_does_not_hold_and_no_suite_is_run() {
    let root = Root::new("early", 3599, &suite(HEALTHY, 0));
    let t = root.try_hour(&check_of("install-hour.toml"));
    assert!(!t.ok, "{}", t.said);
    assert!(t.said.contains("waiting for 3600"), "{}", t.said);
    assert_eq!(root.suite_starts(), 0);
}

#[test]
fn at_an_hour_the_suite_is_run_again_and_its_own_verdict_and_report_are_said() {
    for (name, check) in [
        ("hour", check_of("install-hour.toml")),
        ("hour-sent", sent("dry-run-install-hour.txt")),
    ] {
        let root = Root::new(name, 3600, &suite(HEALTHY, 0));
        // what the boot's suite said does not judge the hour
        root.boot_said("lpoco-health boot: UNHEALTHY: 1 failing of 42\n");
        let t = root.try_hour(&check);
        assert!(t.ok, "{}", t.said);
        assert_eq!(root.suite_starts(), 1);
        assert_eq!(
            fs::read_to_string(root.dir.join("started")).unwrap(),
            "run\n"
        );
        for said in [HEALTHY, "{\"run\":\"hour\"}", "ended with status 0"] {
            assert!(t.said.contains(said), "not said: {said}\n{}", t.said);
        }
        assert!(!t.said.contains("{\"run\":\"boot\"}"), "{}", t.said);
    }
}

/// One try of image-install's is cut at 60 s: a suite still running ends the try without it, and the next try waits for that run and starts no other.
#[test]
fn a_suite_longer_than_one_try_is_waited_for_by_the_next_and_started_once() {
    let slow = format!(
        "n=0; while [ ! -e $D/go ] && [ $n -lt 400 ]; do /bin/sleep 0.05; n=$((n+1)); done\n{}",
        suite(HEALTHY, 0)
    );
    let root = Root::new("slow", 3700, &slow);
    let check = check_of("install-hour.toml");
    let first = root.try_hour(&check);
    assert!(!first.ok, "{}", first.said);
    assert!(first.said.contains("still runs"), "{}", first.said);
    fs::write(root.dir.join("go"), "").unwrap();
    let second = root.try_hour(&check);
    assert!(second.ok, "{}", second.said);
    assert!(second.said.contains(HEALTHY), "{}", second.said);
    assert_eq!(root.suite_starts(), 1);
}

/// Run 54's verdict at the hour, the boot's own being healthy: the hour fails, every try says the verdict and the report whole, and the suite is run once.
#[test]
fn an_unhealthy_hour_fails_and_is_said_whole_on_every_try() {
    let (log, _) = phone(RUN_54);
    let verdict = log.trim().split_once(": ").expect("the verdict").1;
    // a detail of the captured verdict holds a quote mark for no shell, so it stands in the stand-in's single quotes
    assert!(!verdict.contains('\''), "{verdict}");
    let root = Root::new("ill", 3600, &suite(verdict, 1));
    let check = check_of("install-hour.toml");
    for _ in 0..2 {
        let t = root.try_hour(&check);
        assert!(!t.ok, "{}", t.said);
        for words in [verdict, "{\"run\":\"hour\"}", "ended with status 1"] {
            assert!(t.said.contains(words), "not said: {words}\n{}", t.said);
        }
    }
    assert_eq!(root.suite_starts(), 1);
}

#[test]
fn a_suite_that_says_no_verdict_of_its_own_leaves_the_check_not_holding() {
    for (name, status) in [("none", 2), ("silent", 0)] {
        let root = Root::new(name, 3600, &format!("exit {status}"));
        let t = root.try_hour(&check_of("install-hour.toml"));
        assert!(!t.ok, "status {status}: {}", t.said);
    }
}

/// What judges a verdict is written once, in the pack's check (device.toml's [install.root] check, as image-install wrote it into install.toml): the
/// hour's check is the hour's own text, which judges nothing, and then that same check.
#[test]
fn both_plans_judge_by_one_text() {
    let (boot, hour) = (check_of("install.toml"), plan("hour-check.toml.txt"));
    assert!(check_of("install-hour.toml").ends_with(&format!(" && {boot}")));
    assert!(boot.contains("healthy") && !hour.contains("healthy"));
    let made = walleye_tries::hour_plan::of(&plan("install.toml"), &hour, 4200).unwrap();
    assert_eq!(made, plan("install-hour.toml"));
    for (boot, hour) in [("", hour.as_str()), (&plan("install.toml"), "")] {
        assert!(walleye_tries::hour_plan::of(boot, hour, 4200).is_err());
    }
}

/// The hour's plan is install.toml with its check and that check's wait changed, and nothing else; the wait covers the hour. That the waits fit the lease's hard
/// limit is image-install's own rule (`image-install check --plan`), not repeated here.
#[test]
fn the_hours_plan_is_the_packs_plan_but_for_the_check_and_its_wait() {
    let (boot, hour) = (plan("install.toml"), plan("install-hour.toml"));
    let changed: Vec<(&str, &str)> = boot
        .lines()
        .zip(hour.lines())
        .filter(|(a, b)| a != b)
        .collect();
    assert_eq!(boot.lines().count(), hour.lines().count());
    let keys: Vec<&str> = changed
        .iter()
        .map(|(_, b)| b.split(' ').next().unwrap())
        .collect();
    assert_eq!(keys, ["check", "check_wait"]);
    let t: toml::Table = hour.parse().unwrap();
    let wait = t["install"]["step"][2]["check_wait"].as_integer().unwrap();
    assert!(
        wait > 3600,
        "check_wait {wait} s does not reach past the hour"
    );
    assert_eq!(t["install"]["after"].as_str(), Some("way-back"));
}
