// SPDX-License-Identifier: MIT OR Apache-2.0
//! The proven/1 health run (item walleye-proven-list; decision 2026-11-29-walleye-kernel-work-in-topics-one-proven-list; research walleye-proven-1-image-built):
//! the image of the list proven ([images.proven-1], UFS off by the gate) is booted ONCE from memory by the library's group `steps::phone_ready(kernel)` (nothing flashed), and over its telnet the lab runs
//! its own health checks from the lab's copies - tests/health/base/kernel-from-proven-list.sh and display-boot-clean.sh - each as its OWN short command, the lib once before them (the image restarts itself after its window, device.toml
//! `self_reboot_window`, so the reads are few and early; one line of 1.3 kB was not answered: [`MAX_COMMAND`]). Each `pass|fail|skip TEST COMPONENT detail` line is kept (checks.txt). The root's own suite output (rc-status, /var/lib/lpoco-health) is read after them and kept
//! (root.txt): the root's report is written once the service has settled, so it is read at the end of the window, and what it does not say is not known yet.
//! The verdict is [`judge`]: pass only when every check run said pass; a skip or a missing line is not known yet, never a pass. The way back is the library's `steps::leave_known_good`, last.
//!
//! Where each judged word comes from:
//!  - the health line `pass|fail|skip TEST COMPONENT detail`: lab-tools health/suite/lib.sh, `say` and `check` (copied as [`crate::nfc_boot::LIB`], with `klog` as the lib's own fallback `dmesg`: the image has no journal);
//!    the test names: the two check files themselves, which this procedure runs from the lab's own copy;
//!  - the root's report: lab-tools health/src/main.rs (one `RUN.jsonl` per run, a line per test with `"outcome"`, `latest.jsonl` linking the newest) and health/suite/lpoco-health.initd (`after-boot` waits 120 s, then runs once);
//!  - NOT KNOWN YET: that the checks print these lines on the phone (no run has read them there), what the root's report holds at the end of the window.
//!    touch: tests/health/base/touch-axes.sh (decision 2026-12-02-walleye-proven-touch-is-an-unattended-axes-check), read on run 19's and run 21's input-devices text by tests/host/touch-axes-selftest.sh; a person's guided test stays for a touch change.

use crate::host;
use crate::lab::Lab;
use crate::settings::Settings;
use std::rc::Rc;
use std::time::Duration;

type Done = Result<(), String>;

/// A health check the procedure runs from the lab's own copy: the test name its line carries and the file.
pub struct Check {
    pub test: &'static str,
    pub script: &'static str,
}

/// The checks run on the phone, in order: the proven list's kernel, the display's clean boot, and the touchscreen bound with its axes (decision 2026-12-02-walleye-proven-touch-is-an-unattended-axes-check).
pub const CHECKS: [Check; 3] = [
    Check {
        test: "kernel-from-proven-list",
        script: "tests/health/base/kernel-from-proven-list.sh",
    },
    Check {
        test: "display-boot-clean",
        script: "tests/health/base/display-boot-clean.sh",
    },
    Check {
        test: "touch-axes",
        script: "tests/health/base/touch-axes.sh",
    },
];

/// The files of the run's folder; an earlier run of the day's are forgotten at the start (a stale answer is never this run's).
pub const STALE: [&str; 6] = [
    "checks.txt",
    "partial.txt",
    "dmesg.txt",
    "root.txt",
    "verdict.txt",
    "root-reads.txt",
];

/// `say`, `check` and `klog` of the health suite's lib.sh, one line: the image's shell has no suite lib to source (its `klog` reads the journal and falls back to `dmesg`; the image has no journal).
pub fn lib() -> String {
    format!("{}; klog() {{ dmesg; }}", crate::nfc_boot::LIB)
}

/// A check file as one line for a shell that takes one line at a time: the comments and the line that sources the suite's lib are left out, a line joins the next by `;`, except where
/// the shell's own words say the command goes on (`then`, `else`, `do`, `in`, `;;`, `&&`, `||`, `|`, `{`, `(`). A trailing comment or a here-document cannot be joined and is refused: nothing is run half understood.
pub fn one_line(script: &str) -> Result<String, String> {
    let mut out = String::new();
    for l in script.lines().map(str::trim) {
        if l.is_empty() || l.starts_with('#') || l.starts_with(". ") {
            continue;
        }
        if l.contains("<<") || l.contains(" #") {
            return Err(format!(
                "`{l}`: a here-document or a trailing comment cannot be sent as one line"
            ));
        }
        if !out.is_empty() {
            let last = out.rsplit(' ').next().unwrap_or("");
            let goes_on = out.ends_with(';')
                || matches!(
                    last,
                    "then" | "else" | "do" | "in" | "{" | "(" | "&&" | "||" | "|"
                );
            out.push_str(if goes_on { " " } else { "; " });
        }
        out.push_str(l);
    }
    if out.is_empty() {
        return Err("the check has no line to run".into());
    }
    Ok(out)
}

/// The longest command (characters) sent to the image's shell in one line. The first real run sent the lib and both checks as one line of 1.3 kB and nothing was answered within 30 s; the shell is busybox ash with line
/// editing, whose line is 1024 characters by default (NOT KNOWN YET on this image), and no command any procedure sent before was longer than about 700 (nfc_boot's open read). The line the lab sends adds about 40 more.
pub const MAX_COMMAND: usize = 700;

/// The commands that run the checks, each its own line: [`lib`] first (defined once in the shell), then each check's lines in a subshell of its own (an `exit 0` of a check ends it, never the telnet shell).
/// A check with no line left to run is an error: nothing would be measured; so is a command over [`MAX_COMMAND`]: it would not be sent.
pub fn health_commands(scripts: &[&str]) -> Result<Vec<String>, String> {
    if scripts.is_empty() {
        return Err("no check to run".into());
    }
    let mut commands = vec![lib()];
    for s in scripts {
        commands.push(format!("({})", one_line(s)?));
    }
    for c in &commands {
        if c.len() > MAX_COMMAND {
            return Err(format!(
                "a command of {} characters is over the {MAX_COMMAND} the image's shell is sent: {c}",
                c.len()
            ));
        }
    }
    Ok(commands)
}

/// What one health line said.
#[derive(Debug, PartialEq, Eq, Clone, Copy, PartialOrd, Ord)]
pub enum Said {
    Pass,
    Skip,
    Fail,
}

/// One health line: `pass|fail|skip TEST COMPONENT detail`.
#[derive(Debug, PartialEq, Clone)]
pub struct Line {
    pub said: Said,
    pub test: String,
    pub detail: String,
}

/// The health lines in what the phone printed, in order; any other line is the check talking, or the shell.
pub fn lines_in(text: &str) -> Vec<Line> {
    text.lines()
        .filter_map(|l| {
            let mut w = l.trim().splitn(4, ' ');
            let said = match w.next()? {
                "pass" => Said::Pass,
                "skip" => Said::Skip,
                "fail" => Said::Fail,
                _ => return None,
            };
            let test = w.next()?.to_string();
            w.next()?; // the component
            Some(Line {
                said,
                test,
                detail: w.next().unwrap_or("").trim().to_string(),
            })
        })
        .collect()
}

/// What the checks said of one test.
#[derive(Debug, PartialEq, Clone)]
pub enum Found {
    Pass(String),
    Fail(String),
    Skip(String),
    /// no line of the test came: it did not measure
    Missing,
}

/// The verdict of the run: only `Pass` is a pass.
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Verdict {
    Pass,
    Fail,
    NotKnownYet,
}

/// The tests judged, each with what its lines said (the worst of them, a fail over a skip over a pass), and the verdict they make.
#[derive(Debug, PartialEq)]
pub struct Judged {
    pub tests: Vec<(String, Found)>,
    pub verdict: Verdict,
}

/// The checks' text judged against the tests that were to run: any fail is a fail; else any skip or missing line is not known yet; else (and only else) a pass. No test to judge is not known yet.
pub fn judge(expected: &[&str], text: &str) -> Judged {
    let lines = lines_in(text);
    let tests: Vec<(String, Found)> = expected
        .iter()
        .map(|t| {
            let worst = lines.iter().filter(|l| l.test == *t).max_by_key(|l| l.said);
            let found = match worst {
                None => Found::Missing,
                Some(l) => match l.said {
                    Said::Pass => Found::Pass(l.detail.clone()),
                    Said::Skip => Found::Skip(l.detail.clone()),
                    Said::Fail => Found::Fail(l.detail.clone()),
                },
            };
            (t.to_string(), found)
        })
        .collect();
    let verdict = if tests.iter().any(|(_, f)| matches!(f, Found::Fail(_))) {
        Verdict::Fail
    } else if tests.is_empty() || tests.iter().any(|(_, f)| !matches!(f, Found::Pass(_))) {
        Verdict::NotKnownYet
    } else {
        Verdict::Pass
    };
    Judged { tests, verdict }
}

impl Judged {
    /// The verdict file's text: the word first, then one line per test.
    pub fn said(&self) -> String {
        let word = match self.verdict {
            Verdict::Pass => "pass: every check run said pass",
            Verdict::Fail => "fail: a check said fail",
            Verdict::NotKnownYet => {
                "not known yet: a check said skip or printed no line (never a pass)"
            }
        };
        let mut said = vec![format!("verdict {word}")];
        for (t, f) in &self.tests {
            said.push(match f {
                Found::Pass(d) => format!("pass {t}: {d}"),
                Found::Fail(d) => format!("FAIL {t}: {d}"),
                Found::Skip(d) => format!("skip {t}: {d} (not known yet)"),
                Found::Missing => format!("no line {t}: not measured (not known yet)"),
            });
        }
        said.join("\n")
    }

    /// The step's error when the verdict is not a pass, the first words of what is said.
    pub fn refusal(&self) -> Option<String> {
        match self.verdict {
            Verdict::Pass => None,
            _ => Some(
                self.said()
                    .lines()
                    .take(self.tests.len() + 1)
                    .collect::<Vec<_>>()
                    .join("; "),
            ),
        }
    }
}

/// The root's own suite output, read in one line: the uptime, the services, the report's folder and its newest report, the service's own log. Marks between the parts; a missing part prints the shell's own words.
pub const ROOT_COMMAND: &str = "echo ---uptime; cat /proc/uptime; echo ---rc-status; rc-status 2>&1; echo ---files; ls -l /var/lib/lpoco-health 2>&1; echo ---latest; cat /var/lib/lpoco-health/latest.jsonl 2>&1; echo ---boot-log; cat /var/log/lpoco-health-boot.log 2>&1; echo ---end";

fn section<'a>(text: &'a str, name: &str) -> Option<Vec<&'a str>> {
    let mark = format!("---{name}");
    let mut lines = text.lines().map(str::trim_end);
    lines.find(|l| *l == mark)?;
    Some(lines.take_while(|l| !l.starts_with("---")).collect())
}

/// What the root's own report counts, by its lines' `"outcome"`.
#[derive(Debug, PartialEq, Clone, Copy, Default)]
pub struct Counts {
    pub pass: u32,
    pub fail: u32,
    pub skip: u32,
}

/// What the root said, at the uptime it was read.
#[derive(Debug, PartialEq)]
pub struct RootRead {
    pub uptime: Option<f64>,
    /// None: no report line is there (the folder or the file is not there, or it holds none)
    pub report: Option<Counts>,
}

/// The root's read parsed: the uptime (first number of /proc/uptime) and the counts of the report's lines. A read with no marks is an error: nothing was measured.
pub fn root_read(text: &str) -> Result<RootRead, String> {
    let uptime = section(text, "uptime")
        .ok_or_else(|| {
            format!(
                "the root read has no ---uptime mark; it said: {:?}",
                text.lines().next().unwrap_or("nothing")
            )
        })?
        .first()
        .and_then(|l| l.split_whitespace().next())
        .and_then(|n| n.parse().ok());
    let mut counts = Counts::default();
    let mut any = false;
    for l in section(text, "latest").unwrap_or_default() {
        let compact: String = l.split_whitespace().collect();
        let Some(rest) = compact.split("\"outcome\":\"").nth(1) else {
            continue;
        };
        any = true;
        match rest.split('"').next() {
            Some("pass") => counts.pass += 1,
            Some("fail") => counts.fail += 1,
            _ => counts.skip += 1,
        }
    }
    Ok(RootRead {
        uptime,
        report: any.then_some(counts),
    })
}

impl RootRead {
    /// The report is there, or the window is nearly over (the uptime is `window` minus `slack` seconds or more), or the uptime was not read: no later read adds anything.
    pub fn is_settled(&self, window: u64, slack: u64) -> bool {
        self.report.is_some()
            || self
                .uptime
                .is_none_or(|u| u >= window.saturating_sub(slack) as f64)
    }

    /// What the root said, said: its counts are not part of the verdict, and a report that is not there is not known yet.
    pub fn said(&self) -> String {
        let at = self.uptime.map_or("an unread uptime".to_string(), |u| {
            format!("uptime {u:.0} s")
        });
        match self.report {
            Some(c) => format!(
                "the root's own suite, read at {at}: {} pass, {} fail, {} skip (kept in root.txt, not judged here)",
                c.pass, c.fail, c.skip
            ),
            None => format!(
                "the root's own suite has no report at {at}: not known yet (rc-status and the folder are kept in root.txt)"
            ),
        }
    }
}

/// What the author is told before the run.
pub fn expect(window: u64) -> String {
    format!(
        "The proven health run, about 5 minutes: the image of the list proven is booted once from memory (UFS off by the gate, nothing flashed), the lab's own checks (kernel-from-proven-list, display-boot-clean, touch-axes) are run over its shell in one line and their lines kept, then the root's own suite (rc-status, /var/lib/lpoco-health) is read until its report is there or the image's {window} s window is nearly over. The verdict is pass only when every check run said pass; touch is the unattended axes check (decision 2026-12-02-walleye-proven-touch-is-an-unattended-axes-check). No act of yours."
    )
}

/// The try: its settings and the lab. Cheap to clone: each step takes its own.
#[derive(Clone)]
pub struct ProvenHealth {
    s: Rc<Settings>,
    lab: Lab,
}

impl ProvenHealth {
    pub fn new(s: Settings) -> ProvenHealth {
        let s = Rc::new(s);
        ProvenHealth {
            lab: Lab::new(s.clone()),
            s,
        }
    }

    /// The tests the checks print lines for, in the order they run.
    pub fn tests() -> Vec<&'static str> {
        CHECKS.iter().map(|c| c.test).collect()
    }

    /// The battery is above the lab's minimum (the shared step), after the files of an earlier run of the day are forgotten.
    pub fn battery_is_good(&self) -> impl FnOnce() -> Done + 'static {
        let n = self.clone();
        move || {
            for name in STALE {
                let _ = std::fs::remove_file(n.s.out.join(name));
            }
            n.lab.battery_is_good()
        }
    }

    pub fn author_is_told(&self) -> impl FnOnce() -> Done + 'static {
        let text = expect(self.s.self_reboot_window);
        move || {
            println!("  {text}");
            Ok(())
        }
    }

    /// The test kernel the try boots (its `[images.NAME]` and `[kernels] test` entry): steps::phone_ready names it.
    pub fn kernel(&self) -> String {
        self.s.image_name.clone()
    }

    /// The image is the declared one (a recipe image is ensured by its sha256 from device.toml; a seed also has its SHA256SUMS line) and UFS is off in it.
    pub fn the_image_is_the_declared_ufs_off_image(&self) -> impl FnOnce() -> Done + 'static {
        let n = self.clone();
        move || {
            println!(
                "  {}",
                host::the_image_is_declared(
                    &n.s.bringup,
                    &n.s.image_name,
                    &n.s.device_toml(),
                    &n.s.image,
                    &n.s.image_sha256
                )?
            );
            n.lab.ufs_is_off(&n.s.image)
        }
    }

    /// The phone is in fastboot (the shared step); nothing is written to it.
    pub fn phone_is_in_fastboot(&self) -> impl FnOnce() -> Done + 'static {
        let lab = self.lab.clone();
        move || lab.phone_is_in_fastboot()
    }

    /// The gadget is up on USB under the roof's serial and the shell answers at walleye's own address (the lab's gadget-up check, waiting up to a minute).
    pub fn the_gadget_is_up(&self) -> impl FnOnce() -> Done + 'static {
        let n = self.clone();
        move || {
            let toml = n.s.device_toml();
            n.lab.script(
                "gadget-up.sh",
                &[&toml.to_string_lossy()],
                &[("GADGET_WAIT", "60")],
            )?;
            n.lab.shell_when_up().map(|_| ())
        }
    }

    /// The watching parent's way back (the Ctrl-C safety): the phone ends on Android whatever stopped the run (the shared step).
    pub fn way_back(&self) -> impl FnOnce() -> Done + 'static {
        let lab = self.lab.clone();
        move || lab.way_back()
    }

    /// The lab's checks are run in one line on the phone and their lines kept whole (checks.txt), then the kernel log (dmesg.txt), then the verdict is kept (verdict.txt). Whatever the verdict is, the step passes:
    /// the verdict is its own step, after the root's read, so the evidence is complete before the run stops on it.
    pub fn the_health_checks_are_run(&self) -> impl FnOnce() -> Done + 'static {
        let n = self.clone();
        move || {
            let mut scripts = Vec::new();
            for c in &CHECKS {
                let path = n.s.lab.join(c.script);
                scripts.push(
                    std::fs::read_to_string(&path)
                        .map_err(|e| format!("{}: {e}", path.display()))?,
                );
            }
            let commands =
                health_commands(&scripts.iter().map(String::as_str).collect::<Vec<_>>())?;
            let wait = Duration::from_secs(n.s.check_wait);
            let mut sh = match n.lab.shell_when_up() {
                Ok(sh) => sh,
                Err(e) => {
                    n.lab.save("partial.txt", &format!("no shell: {e}"))?;
                    return Err(e);
                }
            };
            let mut text = String::new();
            let mut unanswered: Vec<String> = Vec::new();
            for (i, command) in commands.iter().enumerate() {
                let (lines, ended) = sh.run_partial(command, wait)?;
                for l in &lines {
                    text.push_str(l);
                    text.push('\n');
                }
                n.lab.save("checks.txt", &crate::touch::redact(&text))?; // kept as it comes: a later command that hangs loses nothing
                if ended {
                    continue;
                }
                unanswered.push(format!(
                    "command {} of {} ({} characters) was not answered within {} s; {} line(s) came (kept in checks.txt)",
                    i + 1,
                    commands.len(),
                    command.len(),
                    wait.as_secs(),
                    lines.len()
                ));
                // the shell may hold a half line: the rest goes on a new connection, the lib sent again there
                match n.lab.shell_that_answers().and_then(|mut f| {
                    f.run(&commands[0], wait)?;
                    Ok(f)
                }) {
                    Ok(f) => sh = f,
                    Err(e) => {
                        unanswered.push(format!(
                            "no new connection takes the lib: {e}; the rest of the checks were not run"
                        ));
                        break;
                    }
                }
            }
            let mut said = judge(&Self::tests(), &text).said();
            let mut dmesg = None;
            if !unanswered.is_empty() {
                let probe = match n
                    .lab
                    .shell_that_answers()
                    .and_then(|mut f| f.run("cat /proc/uptime", wait))
                {
                    Ok(up) => format!("a new connection answers; uptime {}", up.trim()),
                    Err(e) => format!("no new connection answers: {e}"),
                };
                unanswered.push(probe);
                n.lab.save("partial.txt", &unanswered.join("\n"))?;
                said = format!(
                    "verdict not known yet: a command was not answered (never a pass)\n{}\n{}",
                    unanswered.join("\n"),
                    said.lines().skip(1).collect::<Vec<_>>().join("\n")
                );
                dmesg = n.lab.read_dmesg(&mut sh, wait).ok();
            }
            n.lab.save("verdict.txt", &said)?;
            println!("  {}", said.replace('\n', "\n  "));
            let dmesg = match dmesg {
                Some(d) => d,
                None if unanswered.is_empty() => n.lab.read_dmesg(&mut sh, wait)?,
                None => String::new(),
            };
            if dmesg.trim().is_empty() {
                return if unanswered.is_empty() {
                    Err("the shell answered, but dmesg is empty".into())
                } else {
                    Ok(()) // the account is kept in partial.txt; the verdict step stops the run
                };
            }
            n.lab.save("dmesg.txt", &crate::touch::redact(&dmesg))
        }
    }

    /// The root's own suite is read (rc-status, /var/lib/lpoco-health), again every `root_poll` seconds until its report is there or the window is nearly over (`root_slack` seconds before it),
    /// and kept (root.txt: the last read; root-reads.txt: the uptime and the counts of each read). What it says is added to verdict.txt; it is not judged, and a report that never came is not known yet.
    pub fn the_roots_own_suite_is_read(&self) -> impl FnOnce() -> Done + 'static {
        let n = self.clone();
        move || {
            let wait = Duration::from_secs(n.s.read_wait);
            let mut sh = n.lab.shell_when_up()?;
            let mut reads = String::new();
            let (last, root) = loop {
                let text = sh.run(ROOT_COMMAND, wait)?;
                let root = root_read(&text)?;
                reads.push_str(&format!("{}\n", root.said()));
                if root.is_settled(n.s.self_reboot_window, n.s.root_slack) {
                    break (text, root);
                }
                std::thread::sleep(Duration::from_secs(n.s.root_poll));
            };
            n.lab.save("root.txt", &crate::touch::redact(&last))?;
            n.lab.save("root-reads.txt", reads.trim_end())?;
            let path = n.s.out.join("verdict.txt");
            let first =
                std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            n.lab.save(
                "verdict.txt",
                &format!("{}\n{}", first.trim_end(), root.said()),
            )?;
            println!("  {}", root.said());
            Ok(())
        }
    }

    /// The verdict is the kept checks' text judged again: a pass when every check run said pass; anything else stops the run, saying what each check said. The way back runs after it.
    pub fn the_verdict_is_pass(&self) -> impl FnOnce() -> Done + 'static {
        let n = self.clone();
        move || {
            if let Ok(why) = std::fs::read_to_string(n.s.out.join("partial.txt")) {
                return Err(format!(
                    "not known yet: a command of the checks was not answered; {}",
                    why.lines().next().unwrap_or("see partial.txt")
                ));
            }
            let path = n.s.out.join("checks.txt");
            let text = std::fs::read_to_string(&path)
                .map_err(|e| format!("{}: {e}: the checks were not run", path.display()))?;
            match judge(&Self::tests(), &text).refusal() {
                None => Ok(()),
                Some(why) => Err(why),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KERNEL: &str = include_str!("../../../tests/health/base/kernel-from-proven-list.sh");
    const DISPLAY: &str = include_str!("../../../tests/health/base/display-boot-clean.sh");
    const TOUCH: &str = include_str!("../../../tests/health/base/touch-axes.sh");
    /// A real kernel log of our image (UFS root boot, 2026-11-25) with none of the display's faults.
    const CLEAN_LOG: &str =
        include_str!("../../../tests/fixtures/phone-text/dmesg-ufs-root-20261125-043720.cap");

    /// The lines the checks print (their own words, typed from the checks' `check` calls: NOT printed by a phone yet).
    const ALL_PASS: &str = "pass kernel-from-proven-list kernel release 7.3.0-proven-1-00023-g20c66a9f6063 (wanted: ...-proven-N, from int/walleye/proven/v7.3/N)\npass display-boot-clean display smmu faults 0, pixel rcg warnings 0, dsi dma timeouts 0, autorefresh failures 0\npass touch-axes touch EV=b ABS=6f3800001000003 (wanted EV_ABS, ABS_MT_POSITION_X/Y)";

    fn with(first: &str, second: &str) -> String {
        format!("{first}\n{second}")
    }

    #[test]
    fn every_check_passing_is_a_pass() {
        let j = judge(&ProvenHealth::tests(), ALL_PASS);
        assert_eq!(j.verdict, Verdict::Pass);
        assert!(j.refusal().is_none());
        assert!(j
            .said()
            .starts_with("verdict pass: every check run said pass"));
    }

    #[test]
    fn one_fail_is_a_fail_even_beside_a_skip() {
        let text = with(
            "fail kernel-from-proven-list kernel release 7.3.0-00011-gb24d9bc68235-dirty (wanted: ...-proven-N, from int/walleye/proven/v7.3/N)",
            "skip display-boot-clean display no kernel log to read (not known yet)",
        );
        let j = judge(&ProvenHealth::tests(), &text);
        assert_eq!(j.verdict, Verdict::Fail);
        assert!(j
            .refusal()
            .unwrap()
            .contains("FAIL kernel-from-proven-list"));
    }

    #[test]
    fn a_skip_is_not_known_yet_never_a_pass() {
        let text = format!(
            "{}\npass touch-axes touch EV=b ABS=6f3800001000003 (wanted EV_ABS, ABS_MT_POSITION_X/Y)",
            with(
                "pass kernel-from-proven-list kernel release 7.3.0-proven-1-x",
            "skip display-boot-clean display no kernel log to read (not known yet)",
        )
        );
        let j = judge(&ProvenHealth::tests(), &text);
        assert_eq!(j.verdict, Verdict::NotKnownYet);
        assert!(j.said().contains("skip display-boot-clean"));
        assert!(j.refusal().is_some());
    }

    #[test]
    fn a_missing_line_is_not_known_yet_never_a_pass() {
        let one = "pass kernel-from-proven-list kernel release 7.3.0-proven-1-x";
        let j = judge(&ProvenHealth::tests(), one);
        assert_eq!(j.verdict, Verdict::NotKnownYet);
        assert_eq!(
            j.tests[1],
            ("display-boot-clean".to_string(), Found::Missing)
        );
        assert_eq!(
            judge(&ProvenHealth::tests(), "sh: check: not found").verdict,
            Verdict::NotKnownYet
        );
        assert_eq!(
            judge(&[], ALL_PASS).verdict,
            Verdict::NotKnownYet,
            "nothing to judge is nothing measured"
        );
    }

    #[test]
    fn a_test_that_says_pass_and_fail_is_a_fail_and_other_lines_are_ignored() {
        let text = format!(
            "{ALL_PASS}\nfail display-boot-clean display smmu faults 2\nsome noise pass x y"
        );
        assert_eq!(judge(&ProvenHealth::tests(), &text).verdict, Verdict::Fail);
        assert_eq!(lines_in("noise\n\npass a b\npass a").len(), 1);
    }

    #[test]
    fn the_verdict_names_touch_among_the_checks_and_says_no_check_is_missing() {
        let said = judge(&ProvenHealth::tests(), ALL_PASS).said();
        assert!(said.contains("pass touch-axes: EV=b"), "{said}");
        assert!(!said.contains("no health check exists yet"), "{said}");
        let no_touch = ALL_PASS.lines().take(2).collect::<Vec<_>>().join("\n");
        let j = judge(&ProvenHealth::tests(), &no_touch);
        assert_eq!(
            j.verdict,
            Verdict::NotKnownYet,
            "a touch line never printed is not known yet"
        );
        assert!(j.said().contains("no line touch-axes"));
    }

    #[test]
    fn the_checks_are_the_files_the_item_names_and_exist() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../");
        for c in &CHECKS {
            assert!(
                std::path::Path::new(&format!("{dir}{}", c.script)).exists(),
                "{}",
                c.script
            );
        }
        assert_eq!(
            ProvenHealth::tests(),
            [
                "kernel-from-proven-list",
                "display-boot-clean",
                "touch-axes"
            ]
        );
    }

    /// The first real run (2026-12-02): the lib and both checks in ONE line of 1.3 kB were not answered within 30 s and nothing came back. The image's shell is busybox ash with line editing, whose line is 1024 characters
    /// by default (CONFIG_FEATURE_EDITING_MAX_LEN; NOT KNOWN YET on this image: its config is not read), and no command any procedure sent before was longer than about 700. So each command is short: the lib once, then each check.
    #[test]
    fn each_command_is_short_one_line_and_the_shell_parses_it() {
        let cmds = health_commands(&[KERNEL, DISPLAY, TOUCH]).unwrap();
        assert_eq!(cmds.len(), 4, "the lib, then each check");
        assert!(cmds[0].starts_with("say() {") && cmds[0].contains("klog() { dmesg; }"));
        assert!(
            cmds[1].contains("kernel-from-proven-list") && cmds[2].contains("display-boot-clean")
        );
        for c in &cmds {
            assert!(c.len() <= MAX_COMMAND, "{} characters: {c}", c.len());
            assert!(!c.contains('\n') && !c.contains("lib.sh"), "{c}");
            let parsed = std::process::Command::new("sh")
                .arg("-n")
                .arg("-c")
                .arg(c)
                .output()
                .unwrap();
            assert!(
                parsed.status.success(),
                "{c}: {}",
                String::from_utf8_lossy(&parsed.stderr)
            );
        }
        assert!(
            !cmds[1].contains("say() {") && !cmds[2].contains("say() {"),
            "the lib is sent once"
        );
        assert!(
            cmds.join("; ").len() > MAX_COMMAND,
            "joined, they would be over the limit again"
        );
        assert!(health_commands(&[]).is_err());
        assert!(health_commands(&["# only a comment\n. /x/lib.sh\n"]).is_err());
        let long = format!("echo {}", "x".repeat(MAX_COMMAND));
        assert!(health_commands(&[&long])
            .unwrap_err()
            .contains("characters"));
        assert!(one_line("echo a # why").is_err());
        assert!(one_line("cat <<EOF").is_err());
    }

    /// Run the two checks as the one line on this host's own sh, with a `dmesg` of ours in front on the PATH: the lib's `say` and `check` print the line, whatever the host.
    fn on_host(dmesg: &str, tag: &str) -> String {
        let dir =
            std::env::temp_dir().join(format!("wt-proven-health-{tag}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        crate::fixture::executable(
            &dir.join("dmesg"),
            &format!("#!/bin/sh\ncat <<'EOF'\n{dmesg}\nEOF\n"),
        );
        let command = health_commands(&[KERNEL, DISPLAY]).unwrap().join("; ");
        let out = std::process::Command::new("sh")
            .arg("-c")
            .arg(&command)
            .env(
                "PATH",
                format!(
                    "{}:{}",
                    dir.display(),
                    std::env::var("PATH").unwrap_or_default()
                ),
            )
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).to_string()
    }

    #[test]
    fn the_real_checks_print_the_lines_the_verdict_reads_on_a_clean_log_and_on_a_faulty_one() {
        // this host's kernel is not a proven one: the kernel check fails by its own words; the display check reads the log in front on the PATH
        let clean = on_host(CLEAN_LOG, "clean");
        let lines = lines_in(&clean);
        assert_eq!(lines.len(), 2, "{clean}");
        assert_eq!(
            (lines[0].test.as_str(), lines[0].said),
            ("kernel-from-proven-list", Said::Fail),
            "{clean}"
        );
        assert_eq!(
            (lines[1].test.as_str(), lines[1].said),
            ("display-boot-clean", Said::Pass),
            "{clean}"
        );
        assert_eq!(judge(&ProvenHealth::tests(), &clean).verdict, Verdict::Fail);
        // typed: the kernel's words of the display faults the check counts
        let bad = on_host(
            &format!(
                "{CLEAN_LOG}\n[ 5.0] arm-smmu 5000000.iommu: Unhandled context fault: fsr=0x402\n"
            ),
            "bad",
        );
        assert!(
            bad.contains("fail display-boot-clean display smmu faults 1"),
            "{bad}"
        );
    }

    #[test]
    fn an_empty_kernel_log_is_a_skip() {
        let none = on_host("", "none");
        let l = lines_in(&none);
        assert_eq!(
            (l[1].test.as_str(), l[1].said),
            ("display-boot-clean", Said::Skip),
            "{none}"
        );
    }

    /// The root's read as the phone would print it (the shapes of rc-status, ls -l and the report's json lines: typed, NOT printed by a phone yet).
    fn root(uptime: &str, latest: &str) -> String {
        format!("---uptime\n{uptime} 100.00\n---rc-status\nRunlevel: default\n lpoco-health [ started ]\n---files\ntotal 0\n---latest\n{latest}\n---boot-log\n---end")
    }

    #[test]
    fn the_roots_report_is_counted_and_not_judged() {
        let report = "{\"test\":\"a\",\"outcome\":\"pass\"}\n{\"test\":\"b\", \"outcome\": \"fail\"}\n{\"test\":\"c\",\"outcome\":\"skip\"}";
        let r = root_read(&root("140.5", report)).unwrap();
        assert_eq!(
            r.report,
            Some(Counts {
                pass: 1,
                fail: 1,
                skip: 1
            })
        );
        assert_eq!(r.uptime, Some(140.5));
        assert!(
            r.said().contains("1 pass, 1 fail, 1 skip") && r.said().contains("not judged here"),
            "{}",
            r.said()
        );
    }

    #[test]
    fn no_report_is_not_known_yet_and_the_read_waits_until_the_window_is_nearly_over() {
        let none = root_read(&root(
            "40.0",
            "cat: can't open '/var/lib/lpoco-health/latest.jsonl': No such file or directory",
        ))
        .unwrap();
        assert_eq!(none.report, None);
        assert!(
            none.said()
                .contains("no report at uptime 40 s: not known yet"),
            "{}",
            none.said()
        );
        assert!(!none.is_settled(180, 30), "40 s of 180: read again");
        assert!(
            root_read(&root("150.0", "")).unwrap().is_settled(180, 30),
            "at 150 s of 180 with a slack of 30 the read ends"
        );
        assert!(
            root_read(&root("40.0", "{\"outcome\":\"pass\"}"))
                .unwrap()
                .is_settled(180, 30),
            "a report ends the wait"
        );
        assert!(
            root_read("---uptime\n\n---end")
                .unwrap()
                .is_settled(180, 30),
            "no uptime: no later read adds anything"
        );
        assert!(root_read("sh: not found").is_err());
    }

    #[test]
    fn the_root_read_has_the_marks_the_parser_reads() {
        for part in ["uptime", "rc-status", "files", "latest", "boot-log", "end"] {
            assert!(ROOT_COMMAND.contains(&format!("echo ---{part}")), "{part}");
        }
        assert!(
            ROOT_COMMAND.contains("rc-status") && ROOT_COMMAND.contains("/var/lib/lpoco-health")
        );
    }

    /// The entry file itself: it boots the declared image through the library's group and ends in the shared way back; it reads no go.
    #[test]
    fn the_entry_walks_the_steps_in_order_and_leaves_known_good_last() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../procedures/");
        let real =
            std::fs::read_to_string(format!("{dir}proven-1-health-on-the-pixel-2.rs")).unwrap();
        let at = |w: &str| {
            real.find(w)
                .unwrap_or_else(|| panic!("{w} is not in the entry"))
        };
        let order = [
            "battery_is_good",
            "the_image_is_the_declared_ufs_off_image",
            "author_is_told",
            "phone_is_in_fastboot",
            "steps::phone_ready(&kernel)",
            "the_gadget_is_up",
            "the_health_checks_are_run",
            "the_roots_own_suite_is_read",
            "the_verdict_is_pass",
            "steps::leave_known_good()",
        ];
        let places: Vec<usize> = order.iter().map(|w| at(w)).collect();
        assert!(places.windows(2).all(|w| w[0] < w[1]), "{places:?}");
        for banned in ["author_has_said_go", "set_active", "the_guard_holds"] {
            assert!(!real.contains(banned), "{banned}");
        }
    }
}

#[cfg(test)]
mod walkthrough {
    //! The steps in the entry file's order against a stand-in shell: it answers the one-line checks and the root's read from a table.
    use super::*;
    use crate::phone::fake;
    use std::path::PathBuf;

    fn tmp(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("wt-proven-walk-{name}-{}", std::process::id()))
    }

    /// A run folder, the lab's own checks copied into a made-up lab folder (the steps read the check files from `lab`).
    fn health(name: &str, port: u16) -> (ProvenHealth, PathBuf) {
        let out = tmp(name);
        let _ = std::fs::remove_dir_all(&out);
        let mut s = Settings::stand_in(crate::settings::Try::ProvenHealth);
        s.address = "127.0.0.1".into();
        s.port = port;
        s.out_given = Some(out.clone());
        s.out = out.clone();
        s.read_wait = 5;
        s.check_wait = 1;
        s.device_wait = 3;
        s.root_poll = 1;
        s.self_reboot_window = 180;
        s.root_slack = 30;
        s.lab = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
        (ProvenHealth::new(s), out)
    }

    const ROOT_LATE: &str = "---uptime\n152.40 300.00\n---rc-status\nRunlevel: default\n---files\ntotal 0\n---latest\ncat: can't open '/var/lib/lpoco-health/latest.jsonl': No such file or directory\n---boot-log\n---end";

    /// A stand-in shell: the lib command answers nothing, each check its own text, the root read and the uptime theirs.
    fn phone_of(kernel: &'static str, display: &'static str) -> u16 {
        fake::phone(
            vec![
                ("---uptime", ROOT_LATE),
                ("cat /proc/uptime", "152.40 300.00"),
                ("klog()", ""),
                ("kernel-from-proven-list", kernel),
                ("display-boot-clean", display),
                ("touch-axes", TOUCH_PASS),
                ("dmesg", "[    0.0] Linux version 7.3.0-proven-1"),
                ("echo up-", "up-42"),
            ],
            vec![],
        )
    }

    const KERNEL_PASS: &str =
        "pass kernel-from-proven-list kernel release 7.3.0-proven-1-00023-g20c66a9f6063";
    const DISPLAY_PASS: &str = "pass display-boot-clean display smmu faults 0, pixel rcg warnings 0, dsi dma timeouts 0, autorefresh failures 0";
    const TOUCH_PASS: &str =
        "pass touch-axes touch EV=b ABS=6f3800001000003 (wanted EV_ABS, ABS_MT_POSITION_X/Y)";
    const DISPLAY_FAIL: &str = "fail display-boot-clean display smmu faults 3, pixel rcg warnings 0, dsi dma timeouts 0, autorefresh failures 0";

    #[test]
    fn all_pass_is_kept_and_the_verdict_step_passes() {
        let (h, out) = health("pass", phone_of(KERNEL_PASS, DISPLAY_PASS));
        h.the_health_checks_are_run()().unwrap();
        h.the_roots_own_suite_is_read()().unwrap();
        h.the_verdict_is_pass()().unwrap();
        let checks = std::fs::read_to_string(out.join("checks.txt")).unwrap();
        assert!(checks.contains("pass display-boot-clean"), "{checks}");
        let verdict = std::fs::read_to_string(out.join("verdict.txt")).unwrap();
        assert!(verdict.starts_with("verdict pass"), "{verdict}");
        assert!(
            verdict.contains("the root's own suite has no report at uptime 152 s: not known yet"),
            "{verdict}"
        );
        assert!(
            out.join("root.txt").exists()
                && out.join("dmesg.txt").exists()
                && out.join("root-reads.txt").exists()
        );
    }

    #[test]
    fn a_fail_is_kept_whole_and_stops_the_run_at_the_verdict_after_the_roots_read() {
        let (h, out) = health("fail", phone_of(KERNEL_PASS, DISPLAY_FAIL));
        h.the_health_checks_are_run()().unwrap();
        h.the_roots_own_suite_is_read()().unwrap();
        let e = h.the_verdict_is_pass()().unwrap_err();
        assert!(e.contains("FAIL display-boot-clean: smmu faults 3"), "{e}");
        assert!(std::fs::read_to_string(out.join("verdict.txt"))
            .unwrap()
            .starts_with("verdict fail"));
    }

    #[test]
    fn a_shell_that_printed_no_line_is_not_known_yet() {
        let (h, _) = health("none", phone_of("sh: say: not found", "sh: say: not found"));
        h.the_health_checks_are_run()().unwrap();
        let e = h.the_verdict_is_pass()().unwrap_err();
        assert!(e.contains("not known yet"), "{e}");
    }

    #[test]
    fn the_verdict_without_the_checks_run_is_an_error_not_a_pass() {
        let (h, _) = health("never", fake::closed());
        assert!(h.the_verdict_is_pass()()
            .unwrap_err()
            .contains("the checks were not run"));
    }

    /// Each command is sent alone and bounded by `check_wait`: the checks are sent one after the other, the lib before them.
    #[test]
    fn each_check_is_its_own_command_and_the_lib_is_sent_once() {
        let (h, out) = health("each", phone_of(KERNEL_PASS, DISPLAY_PASS));
        h.the_health_checks_are_run()().unwrap();
        let checks = std::fs::read_to_string(out.join("checks.txt")).unwrap();
        assert_eq!(
            checks.lines().collect::<Vec<_>>(),
            [KERNEL_PASS, DISPLAY_PASS, TOUCH_PASS]
        );
        assert!(!out.join("partial.txt").exists(), "everything answered");
    }

    /// A check that prints something and then does not end (the stand-in's `?partial=`): what it printed is kept, the unanswered command is said with its length and bound, the shell is asked on a new connection
    /// (its uptime kept), the lib is sent again there and the next check runs. The run goes on to its own verdict step, which stops: not known yet, never a pass.
    #[test]
    fn a_command_not_answered_keeps_what_came_and_what_the_shell_says_then() {
        let (h, out) = health(
            "partial",
            phone_of(KERNEL_PASS, "?partial=sh: a half answer, then silence"),
        );
        h.the_health_checks_are_run()().unwrap();
        let checks = std::fs::read_to_string(out.join("checks.txt")).unwrap();
        assert!(
            checks.contains(KERNEL_PASS) && checks.contains("sh: a half answer, then silence"),
            "{checks}"
        );
        let partial = std::fs::read_to_string(out.join("partial.txt")).unwrap();
        assert!(
            partial.contains("command 3 of 4")
                && partial.contains("was not answered within 1 s")
                && partial.contains("1 line(s) came"),
            "{partial}"
        );
        assert!(
            partial.contains("uptime 152.40"),
            "the shell asked on a new connection: {partial}"
        );
        assert!(
            out.join("dmesg.txt").exists(),
            "the log is kept when the shell still answers"
        );
        let verdict = std::fs::read_to_string(out.join("verdict.txt")).unwrap();
        assert!(verdict.starts_with("verdict not known yet"), "{verdict}");
        assert!(h.the_verdict_is_pass()()
            .unwrap_err()
            .contains("not known yet"));
    }

    /// Nothing answers a command (the first real run's case): the run folder is not left empty, it says which command and why, and the run stops at its verdict, not here.
    #[test]
    fn a_shell_that_answers_no_command_still_leaves_the_run_folder_its_account() {
        let lib_hangs = fake::phone(vec![("klog()", "?"), ("echo up-", "up-42")], vec![]);
        let (h, out) = health("silent", lib_hangs);
        h.the_health_checks_are_run()().unwrap();
        let partial = std::fs::read_to_string(out.join("partial.txt")).unwrap();
        assert!(
            partial.contains("command 1 of 4") && partial.contains("not answered"),
            "{partial}"
        );
        assert!(out.join("checks.txt").exists() && out.join("verdict.txt").exists());
        assert!(h.the_verdict_is_pass()()
            .unwrap_err()
            .contains("not known yet"));
    }

    /// No shell at all: the error is the step's, and the run folder says so first.
    #[test]
    fn no_shell_is_kept_in_the_run_folder_before_the_step_fails() {
        let (h, out) = health("noshell", fake::closed());
        let e = h.the_health_checks_are_run()().unwrap_err();
        assert!(e.contains("no shell"), "{e}");
        assert!(std::fs::read_to_string(out.join("partial.txt"))
            .unwrap()
            .contains("no shell"));
    }
}
