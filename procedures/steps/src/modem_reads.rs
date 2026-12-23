//! The modem boot's two reads (item walleye-modem-image-fsg-oem-timed, decision 2026-12-22-walleye-modem-fsg-oem-and-timed-logs):
//! the first inside [`FIRST_READ_WITHIN_S`] of the modem's first `is now up`, the second once the phone's uptime is
//! [`SECOND_READ_AT_S`] or more. Run 41 (modem-boot-20261220-160641) read once, at 87 s, long after the first boot's
//! DOG_HB at 40.30 s (up at 24.26 s: fixtures/modem-run41-dmesg-modem-lines.txt), so whether diag-router had stalled
//! before the dog could not be placed (research modem-run-41-logs-read). Both reads now start with diag-router's own state:
//! its /proc/PID/syscall, stat and stack. The first is led by a wait for the up line and [`SAMPLES`] one-second
//! samples of that state, so the moment a stall starts is in the read, not inferred.
//!
//! Where each judged word comes from (Linux v7.3 tree of ~/Projects/walleye-build/linux-v7.3; no phone has printed these files of
//! diag-router yet: the first real run is the capture):
//!  - /proc/PID/syscall: fs/proc/base.c proc_pid_syscall - `running`, or `-1 SP PC` for a task blocked outside a system call, or the
//!    call's number, its six arguments, SP and PC;
//!  - the state letter of /proc/PID/stat: fs/proc/array.c do_task_stat - the pid, ` (`, the name, `) `, the letter;
//!  - /proc/PID/stack: fs/proc/base.c proc_pid_stack - one `[<0>] function+offset/size` line per frame, root's to read;
//!  - arm64's io_submit is system call 2: include/uapi/asm-generic/unistd.h `#define __NR_io_submit 2`. diag-router writes to the modem
//!    inside it (linux-msm/diag router/watch.c; research modem-run-41-logs-read, 1);
//!  - the kernel's time before a dmesg line and the up line itself: kernel/printk and remoteproc_core.c, as run 41 printed them.

use crate::modem_boot::{DAEMONS, INIT_WINDOW_S, MSS_NAME};
use crate::slpi_boot::section;

/// The first read must begin within this many seconds of the modem's first up: the dog bit 16.04 s after it in run 41.
pub const FIRST_READ_WITHIN_S: f64 = 12.0;
/// The second read begins once the phone's uptime is this or more (the kernel's clock, the one dmesg and the timed logs carry).
pub const SECOND_READ_AT_S: u64 = 120;
/// Seconds the first read waits for the kernel's up line before it reads anyway (run 41: up 1.2 s after `powering up`).
pub const UP_WAIT_S: u64 = 20;
/// One-second samples of diag-router's state between the up line and the first read: 8 of the 12 seconds, 4 left for the wait's last second and the phone.
pub const SAMPLES: u64 = 8;
/// arm64's number for io_submit (see the sources above).
pub const ARM64_IO_SUBMIT: i64 = 2;
/// What the first read may take at most (its wait, its samples, the read itself), and its usual cost (run 41's 1.2 s to the up line, the samples, the read).
pub const FIRST_READ_S: u64 = UP_WAIT_S + SAMPLES + 12;
pub const FIRST_READ_USUAL_S: u64 = 2 + SAMPLES + 2;

/// Where a read finds the phone's clock, its processes and the daemons' logs. The phone's are [`PHONE`]; a test hands its own.
pub struct Places<'a> {
    pub uptime: &'a str,
    pub proc: &'a str,
    pub logs: &'a str,
}
pub const PHONE: Places = Places {
    uptime: "/proc/uptime",
    proc: "/proc",
    logs: "/tmp",
};

/// diag-router's state at one moment, the first part of every read: when (the phone's uptime), its pid, then the three files as the kernel prints them.
/// With no such process the folder asked is PROC/none, which is not there: `/proc//stat` would be the whole machine's CPU file.
const DIAG_ROUTER: &str = "echo ---diag-router; p=$(pidof diag-router | cut -d' ' -f1); echo \"at $(cut -d' ' -f1 UPTIME) pid ${p:-none}\"; echo \"stat $(cat PROC/${p:-none}/stat 2>&1)\"; echo \"syscall $(cat PROC/${p:-none}/syscall 2>&1)\"; cat PROC/${p:-none}/stack 2>&1 | sed 's/^/stack /'; ";
/// The rest of a read: every remoteproc's name and state, the kernel's modem lines (the HTC radio item's driver among them: its one line, or why it wrote nothing; item walleye-modem-htc-radio-smem), the daemons' logs, which daemons still run, qrtr-lookup's list; marks between the parts.
const REST: &str = "echo ---remoteproc; for d in /sys/class/remoteproc/*; do [ -e $d/name ] || continue; echo \"$(cat $d/name) $(cat $d/state)\"; done; echo ---dmesg; dmesg | grep -i -e remoteproc -e remote.processor -e q6v5 -e mss -e rmtfs -e qrtr -e glink -e sysmon -e modem -e htc.radio; echo ---logs; for f in LOGS/*.log; do echo \"== $f\"; cat $f; done; echo ---daemons; for p in DAEMONS; do if pidof $p > /dev/null; then echo \"$p runs\"; else echo \"$p gone\"; fi; done; echo ---qrtr; qrtr-lookup 2>&1; echo ---end";
/// What leads the first read, a line of its own: the wait for the up line (a try a second, at most UP_WAIT), then the samples.
const FIRST: &str = "echo ---up-wait; n=0; until dmesg | grep -q 'remote processor MSS is now up'; do [ $n -ge UP_WAIT ] && break; n=$((n+1)); sleep 1; done; echo \"waited $n s, at $(cut -d' ' -f1 UPTIME)\"; echo ---samples; p=$(pidof diag-router | cut -d' ' -f1); i=0; while [ $i -lt SAMPLES ]; do echo \"at $(cut -d' ' -f1 UPTIME): $(cut -d' ' -f1-3 PROC/${p:-none}/stat 2>&1) | $(cat PROC/${p:-none}/syscall 2>&1)\"; i=$((i+1)); sleep 1; done";
/// What leads the second read, a line of its own: the wait until the phone's uptime is AT.
const SECOND: &str = "echo ---wait; while [ $(cut -d. -f1 UPTIME) -lt AT ]; do sleep 1; done; echo \"at $(cut -d' ' -f1 UPTIME), asked AT\"";

/// Seconds one QMI question may take before the phone's own `timeout` ends it (its KILL a second later), so a service that never answers costs the run this and no more; the ids read answered in under a second in run 42.
pub const QMI_ASK_S: u64 = 3;
/// The modem's state beside its mode, each a read-only question (decision 2026-12-23-walleye-modem-read-mode-and-chosen-radio: no mode set, no slot switch): the read's part and qmicli's option
/// (the strings of the image's qmicli, sha256 acd5b8b5 in build/initramfs-modem/tools.sha256, hold each option's name). The slots' answer holds the ICCID: the whole is kept private (modem_boot.rs).
pub const STATE_ASKS: [(&str, &str); 4] = [
    ("band-capabilities", "--dms-get-band-capabilities"),
    ("capabilities", "--dms-get-capabilities"),
    ("slot-status", "--uim-get-slot-status"),
    ("system-info", "--nas-get-system-info"),
];
/// What every ---operating-mode part starts with, then the phone's uptime: when the modem was asked.
const MODE: &str = "echo ---operating-mode; echo \"at $(cut -d' ' -f1 UPTIME)\"; ";
/// Every file under the device tree's /chosen/radio as hex, one line each (the bootloader fills them; stock's kernel copies them to the modem: research modem-after-up-read, 4), and what /chosen holds beside it.
/// `od -A n -t x1 -v` is the image's busybox's (run under the pinned qemu on 2026-12-23: ` 01 00 00 00` for a four-byte file).
const CHOSEN_RADIO: &str = "echo ---chosen-radio; d=PROC/device-tree/chosen/radio; [ -d $d ] || echo \"no $d\"; find $d -type f 2>/dev/null | sort | while read f; do echo \"$f$(od -A n -t x1 -v $f | tr -d '\\n')\"; done; echo ---chosen; ls PROC/device-tree/chosen 2>&1; echo ---end";

/// One read-only QMI question over QRTR, as the ids read asks (`-d qrtr://0`), bounded by [`QMI_ASK_S`].
pub(crate) fn qmi(option: &str) -> String {
    qmi_within(QMI_ASK_S, option)
}

/// One QMI message over QRTR, ended by the phone's own `timeout` after `bound_s` seconds (its KILL a second later).
pub(crate) fn qmi_within(bound_s: u64, option: &str) -> String {
    format!("timeout -k 1 {bound_s} qmicli -d qrtr://0 {option} 2>&1")
}

/// The modem's operating mode, asked once: DMS Get Operating Mode, read only. tests/health/base/modem-up.sh judges the part (modem-operating-mode).
pub fn mode_command() -> String {
    mode_command_on(&PHONE)
}
pub fn mode_command_on(at: &Places) -> String {
    filled(&format!("{MODE}{}", qmi("--dms-get-operating-mode")), at)
}

/// Every question of [`STATE_ASKS`], one after the other, each in its own part.
pub fn state_command() -> String {
    let asks: String = STATE_ASKS
        .iter()
        .map(|(part, option)| format!("echo ---{part}; {}; ", qmi(option)))
        .collect();
    format!("{asks}echo ---end")
}

/// The read of /chosen/radio.
pub fn chosen_radio_command() -> String {
    chosen_radio_command_on(&PHONE)
}
pub fn chosen_radio_command_on(at: &Places) -> String {
    filled(CHOSEN_RADIO, at)
}

/// What a question cut by the phone's `timeout` leaves in its part: the shell's word for a job ended by TERM or by KILL (the image's busybox ash, `sh -i` on a pty under the pinned qemu with a
/// stand-in that hangs printed `Terminated`, and `Killed` when it ignored TERM: the review of builder/walleye-modem-mode-reads-built, 2026-12-23), and qmicli's own word on a TERM (a string of the image's qmicli).
pub(crate) const CUT_WORDS: [&str; 3] = ["Terminated", "Killed", "cancelling the operation..."];

/// What the state read says WITHOUT its values: per question, whether qmicli answered, was cut by the phone's `timeout` ([`CUT_WORDS`]), said an error (every error of qmicli starts `error:`) or printed nothing. The answers stay in the kept file.
pub fn state_says(text: &str) -> String {
    STATE_ASKS
        .iter()
        .map(|(part, _)| {
            let lines: Vec<&str> = section(text, part)
                .unwrap_or_default()
                .into_iter()
                .filter(|l| !l.trim().is_empty())
                .collect();
            if lines.iter().any(|l| CUT_WORDS.contains(&l.trim())) {
                format!("{part}: cut at {QMI_ASK_S} s, no answer")
            } else if lines.iter().any(|l| l.trim_start().starts_with("error:")) {
                format!("{part}: qmicli said an error")
            } else if lines.is_empty() {
                format!("{part}: printed nothing")
            } else {
                format!("{part}: answered, {} line(s)", lines.len())
            }
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// What the read of /chosen/radio says: how many files it read, or that the node is not there (the read's own `no PATH` line), or that the part is missing.
pub fn chosen_radio_says(text: &str) -> String {
    match section(text, "chosen-radio") {
        None => "not known yet what /chosen/radio holds: the read has no chosen-radio part".into(),
        Some(lines) if lines.iter().any(|l| l.starts_with("no ")) => {
            "the running device tree has no /chosen/radio".into()
        }
        Some(lines) => format!(
            "{} file(s) under /chosen/radio read as hex",
            lines.iter().filter(|l| !l.trim().is_empty()).count()
        ),
    }
}

/// The line a health check's text holds for `test` (lab-tools health/suite/lib.sh `say`: `pass|fail|skip TEST COMPONENT detail`), or that it holds none - the check's words, never judged again here.
pub fn check_line(checked: &str, test: &str) -> String {
    checked
        .lines()
        .find(|l| l.split_whitespace().nth(1) == Some(test))
        .map(str::to_string)
        .unwrap_or_else(|| format!("not known yet: the check printed no {test} line ({checked})"))
}

fn filled(template: &str, at: &Places) -> String {
    template
        .replace("UPTIME", at.uptime)
        .replace("PROC", at.proc)
        .replace("LOGS", at.logs)
        .replace("DAEMONS", &DAEMONS.join(" "))
        .replace("MSS", MSS_NAME)
        .replace("UP_WAIT", &UP_WAIT_S.to_string())
        .replace("SAMPLES", &SAMPLES.to_string())
}

/// The one read over telnet: diag-router's state, then the rest.
pub fn read_command() -> String {
    read_command_on(&PHONE)
}
pub fn read_command_on(at: &Places) -> String {
    filled(&format!("{DIAG_ROUTER}{REST}"), at)
}

/// The first read, two lines run one after the other (as one they are longer than the phone's shell takes: [`crate::phone::LINE_MAX`]):
/// the wait for the modem's up line with the samples, then the read. Their answers, in order, are the read's text.
pub fn first_read_commands() -> [String; 2] {
    first_read_commands_on(&PHONE)
}
pub fn first_read_commands_on(at: &Places) -> [String; 2] {
    [filled(FIRST, at), read_command_on(at)]
}

/// The second read, three lines: the wait until the phone's uptime is `at_s` (0: no wait), the modem's operating mode asked then (item walleye-modem-mode-reads-built), then the read.
pub fn second_read_commands(at_s: u64) -> [String; 3] {
    second_read_commands_on(&PHONE, at_s)
}
pub fn second_read_commands_on(at: &Places, at_s: u64) -> [String; 3] {
    [
        filled(&SECOND.replace("AT", &at_s.to_string()), at),
        mode_command_on(at),
        read_command_on(at),
    ]
}

/// The uptime the second read waits for: [`SECOND_READ_AT_S`] when the wait and the `after_s` seconds of the steps after it still fit the init's
/// window, `elapsed_s` seconds in on the host's count; else 0 - the read is taken now and says its own time, never skipped.
pub fn second_read_at(uptime_s: f64, elapsed_s: u64, after_s: u64) -> u64 {
    let wait = (SECOND_READ_AT_S as f64 - uptime_s).max(0.0).ceil() as u64;
    if elapsed_s + wait + after_s <= INIT_WINDOW_S {
        SECOND_READ_AT_S
    } else {
        0
    }
}

/// What /proc/PID/syscall said.
#[derive(Debug, PartialEq)]
pub enum Syscall {
    /// inside the system call of this number
    In(i64),
    /// blocked, outside any system call (`-1`)
    Outside,
    Running,
    /// the file's own words when it is none of these (the process is gone, or the kernel has no such file)
    Unread(String),
}

impl Syscall {
    pub fn of(file: &str) -> Syscall {
        match file.split_whitespace().next() {
            Some("running") => Syscall::Running,
            Some("-1") => Syscall::Outside,
            Some(word) => match word.parse() {
                Ok(n) if n >= 0 => Syscall::In(n),
                _ => Syscall::Unread(file.trim().to_string()),
            },
            None => Syscall::Unread("nothing".into()),
        }
    }

    pub fn is_io_submit(&self) -> bool {
        *self == Syscall::In(ARM64_IO_SUBMIT)
    }

    fn said(&self) -> String {
        match self {
            Syscall::In(n) if self.is_io_submit() => {
                format!("in system call {n} (io_submit: a write to the modem it waits on)")
            }
            Syscall::In(n) => format!("in system call {n}"),
            Syscall::Outside => "blocked outside a system call".into(),
            Syscall::Running => "running".into(),
            Syscall::Unread(why) => format!("its system call not read ({why})"),
        }
    }
}

/// The state letter of a /proc/PID/stat line (or of its first three fields): what follows the name's `) `. The name may hold anything, so the last `) ` counts.
pub fn state_of(stat: &str) -> Option<char> {
    stat.rsplit_once(") ")?.1.chars().next()
}

/// diag-router as a read's first part holds it.
#[derive(Debug, PartialEq)]
pub struct DiagRouter {
    /// the phone's uptime when it was looked at
    pub at: f64,
    /// none: no process of that name
    pub pid: Option<u32>,
    pub state: Option<char>,
    pub syscall: Syscall,
    pub stack: Vec<String>,
}

pub fn diag_router_in(text: &str) -> Result<DiagRouter, String> {
    let lines = section(text, "diag-router").ok_or("the read has no diag-router part")?;
    let line = |word: &str| lines.iter().find_map(|l| l.strip_prefix(word));
    let head = line("at ").ok_or("the diag-router part has no `at` line")?;
    let (at, pid) = head.split_once(" pid ").ok_or_else(|| {
        format!("the diag-router part's first line is not `at TIME pid PID`: {head}")
    })?;
    Ok(DiagRouter {
        at: at
            .parse()
            .map_err(|_| format!("the diag-router part's time is not a number: {at}"))?,
        pid: pid.parse().ok(),
        state: line("stat ").and_then(state_of),
        syscall: Syscall::of(line("syscall ").unwrap_or_default()),
        stack: lines
            .iter()
            .filter_map(|l| l.strip_prefix("stack "))
            .map(str::to_string)
            .collect(),
    })
}

impl DiagRouter {
    fn said(&self) -> String {
        let Some(pid) = self.pid else {
            return "diag-router does not run".into();
        };
        let state = match self.state {
            Some(letter) => format!("state {letter}"),
            None => "its state not read".into(),
        };
        let stack = match self.stack.first() {
            Some(top) => format!("{} stack line(s), the top: {top}", self.stack.len()),
            None => "no stack line".into(),
        };
        format!(
            "diag-router (pid {pid}): {state}, {}, {stack}",
            self.syscall.said()
        )
    }
}

/// The kernel's time before a line of dmesg: `[`, seconds, `]`.
pub(crate) fn kernel_time(line: &str) -> Option<f64> {
    line.trim_start()
        .strip_prefix('[')?
        .split_once(']')?
        .0
        .trim()
        .parse()
        .ok()
}

/// The times of the read's kernel lines that hold `words`.
fn kernel_lines_at(text: &str, words: &str) -> Vec<f64> {
    section(text, "dmesg")
        .unwrap_or_default()
        .into_iter()
        .filter(|l| l.contains(words))
        .filter_map(kernel_time)
        .collect()
}

/// When the kernel first said the modem is up, by its own clock.
pub fn first_up_in(text: &str) -> Option<f64> {
    kernel_lines_at(text, &format!("remote processor {MSS_NAME} is now up"))
        .into_iter()
        .next()
}

/// The samples of the first read: when, and what diag-router was in.
pub fn samples_in(text: &str) -> Vec<(f64, Syscall)> {
    section(text, "samples")
        .unwrap_or_default()
        .into_iter()
        .filter_map(|l| l.strip_prefix("at ")?.split_once(": "))
        .filter_map(|(at, rest)| {
            let syscall = rest.split_once(" | ").map_or("", |(_, s)| s);
            Some((at.parse().ok()?, Syscall::of(syscall)))
        })
        .collect()
}

fn samples_say(samples: &[(f64, Syscall)]) -> String {
    let (Some(first), Some(last)) = (samples.first(), samples.last()) else {
        return "no sample of diag-router before it".into();
    };
    let stalled: Vec<f64> = samples
        .iter()
        .filter(|(_, s)| s.is_io_submit())
        .map(|(at, _)| *at)
        .collect();
    let io = match stalled.first() {
        Some(at) => format!("{} in io_submit, the first at {at:.2} s", stalled.len()),
        None => "none in io_submit".into(),
    };
    format!(
        "of {} samples from {:.2} to {:.2} s: {io}",
        samples.len(),
        first.0,
        last.0
    )
}

/// The sentence of the first read: how long after the modem's first up it began and whether that is inside [`FIRST_READ_WITHIN_S`], diag-router's state then,
/// and what the samples before it saw. A late read is said, never hidden: its state is not the one before the dog.
pub fn first_read_says(text: &str) -> String {
    let router = match diag_router_in(text) {
        Ok(router) => router,
        Err(e) => return format!("not known yet what diag-router was in at the first read: {e}"),
    };
    let when = match first_up_in(text) {
        Some(up) => {
            let after = router.at - up;
            let judged = if (0.0..=FIRST_READ_WITHIN_S).contains(&after) {
                format!("inside its {FIRST_READ_WITHIN_S:.0} s")
            } else {
                format!("OUTSIDE its {FIRST_READ_WITHIN_S:.0} s, so this is not the state before the dog")
            };
            format!("the first read began {after:.2} s after the modem's first up ({up:.2} s): {judged}")
        }
        None => format!(
            "not known yet how long after the modem's up the first read began (at {:.2} s): the kernel never said {MSS_NAME} is now up",
            router.at
        ),
    };
    format!(
        "{when}; {}; {}",
        router.said(),
        samples_say(&samples_in(text))
    )
}

/// What the read's kernel lines say of the dog: how often, first and last by the kernel's clock.
pub fn dog_says(text: &str) -> String {
    let at = kernel_lines_at(text, "DOG_HB");
    match (at.first(), at.last()) {
        (Some(first), Some(last)) => format!(
            "DOG_HB {} time(s), the first at {first:.2} s, the last at {last:.2} s",
            at.len()
        ),
        _ => "no DOG_HB line".into(),
    }
}

/// The sentence of the second read: when it began against [`SECOND_READ_AT_S`], the dog's lines up to it, diag-router's state.
pub fn second_read_says(text: &str) -> String {
    let router = match diag_router_in(text) {
        Ok(router) => router,
        Err(e) => {
            return format!(
                "not known yet when the second read began: {e}; {}",
                dog_says(text)
            )
        }
    };
    let judged = if router.at >= SECOND_READ_AT_S as f64 {
        format!("at or after its {SECOND_READ_AT_S} s")
    } else {
        format!("BEFORE its {SECOND_READ_AT_S} s (the init's window did not cover the wait)")
    };
    format!(
        "the second read began at {:.2} s of the phone's uptime, {judged}; {}; {}",
        router.at,
        dog_says(text),
        router.said()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;
    use std::process::{Command, Stdio};

    /// The modem's kernel lines of run 41, as the phone printed them (~/lab-material/walleye/modem-boot-20261220-160641/dmesg.txt, lines 339-365 less udevd's).
    const RUN41: &str = include_str!("../fixtures/modem-run41-dmesg-modem-lines.txt");
    /// The kernel's format for a task inside io_submit, filled by hand (fs/proc/base.c proc_pid_syscall; number: asm-generic/unistd.h): NOT captured - no phone has printed diag-router's yet.
    const SOURCE_IN_IO_SUBMIT: &str =
        "2 0x7f8c2d1000 0x1 0x7fd3a4e2f8 0x0 0x0 0x0 0x7fd3a4e2a0 0x7f8c1b3e44";
    /// The stand-in for /proc/PID/stack, which only root reads: its words are passed on and counted, never judged.
    const STACK_STAND_IN: &str = "[<0>] a stand-in line: /proc/PID/stack is root's to read on this host, the phone's run is its capture\n";

    /// A fake phone in a folder: a clock file only `sleep` moves (by `sleep_factor` seconds a second), `dmesg` printing run 41's lines up to the clock,
    /// `pidof` knowing every daemon, a /proc holding the stat and syscall files of a real sleeping process of this host (read now, not typed), and one timed log.
    struct FakePhone {
        dir: PathBuf,
        sleeper: std::process::Child,
    }

    impl FakePhone {
        fn new(name: &str, clock: &str, sleep_factor: u64) -> FakePhone {
            let dir =
                std::env::temp_dir().join(format!("wt-modem-reads-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(dir.join("proc/4242")).unwrap();
            std::fs::create_dir_all(dir.join("logs")).unwrap();
            std::fs::write(dir.join("uptime"), format!("{clock} 0.00\n")).unwrap();
            std::fs::write(dir.join("dmesg.txt"), RUN41).unwrap();
            std::fs::write(
                dir.join("logs/rmtfs.log"),
                "[       24.30] [RMTFS] open /boot/modem_fsg_oem_1 => 3 (0:0)\n",
            )
            .unwrap();
            let sleeper = Command::new("sleep")
                .arg("60")
                .stdout(Stdio::null())
                .spawn()
                .unwrap();
            // the real files of a process blocked in a system call, read once it sleeps there (however loaded this host is)
            let stat = format!("/proc/{}/stat", sleeper.id());
            let asleep = || state_of(&std::fs::read_to_string(&stat).unwrap()) == Some('S');
            let until = std::time::Instant::now() + std::time::Duration::from_secs(20);
            while !asleep() && std::time::Instant::now() < until {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            for file in ["stat", "syscall"] {
                let real =
                    std::fs::read_to_string(format!("/proc/{}/{file}", sleeper.id())).unwrap();
                std::fs::write(dir.join("proc/4242").join(file), real).unwrap();
            }
            std::fs::write(dir.join("proc/4242/stack"), STACK_STAND_IN).unwrap();
            let phone = FakePhone { dir, sleeper };
            let d = phone.dir.display();
            phone.tool("dmesg", &format!("awk -v now=\"$(cut -d' ' -f1 {d}/uptime)\" -F'[][]' '$2 + 0 <= now + 0' {d}/dmesg.txt"));
            phone.tool("pidof", "echo 4242");
            phone.tool(
                "qrtr-lookup",
                "echo '  Service Version Instance Node  Port'",
            );
            phone.tool("sleep", &format!("awk -v s=\"$1\" '{{ printf \"%.2f 0.00\\n\", $1 + s * {sleep_factor} }}' {d}/uptime > {d}/uptime.next && mv {d}/uptime.next {d}/uptime"));
            phone
        }

        fn tool(&self, name: &str, body: &str) {
            let file = self.dir.join(name);
            std::fs::write(&file, format!("#!/bin/sh\n{body}\n")).unwrap();
            std::fs::set_permissions(&file, PermissionsExt::from_mode(0o755)).unwrap();
        }

        fn file(&self, name: &str) -> String {
            self.dir.join(name).display().to_string()
        }

        /// Run a read's lines, one after the other as the step sends them, with this phone's places and tools in front of the host's; their answers in order.
        /// Each line is sent between the shell's markers and must fit the phone's shell.
        fn run<const N: usize>(&self, commands: impl Fn(&Places) -> [String; N]) -> String {
            let (uptime, proc, logs) = (self.file("uptime"), self.file("proc"), self.file("logs"));
            let places = Places {
                uptime: &uptime,
                proc: &proc,
                logs: &logs,
            };
            let path = format!("{}:{}", self.dir.display(), std::env::var("PATH").unwrap());
            let mut text = String::new();
            for command in commands(&places) {
                let out = Command::new("sh")
                    .args(["-c", &crate::phone::marked(1, &command)])
                    .env("PATH", &path)
                    .output()
                    .unwrap();
                let said = String::from_utf8_lossy(&out.stdout).into_owned();
                let inside = said
                    .strip_prefix("WT-BEGIN-1\n")
                    .and_then(|s| s.strip_suffix("WT-END-1\n"))
                    .unwrap_or_else(|| {
                        panic!("the line did not run from marker to marker: {said}")
                    });
                text.push_str(inside);
            }
            text
        }

        fn real_syscall(&self) -> Syscall {
            Syscall::of(&std::fs::read_to_string(self.dir.join("proc/4242/syscall")).unwrap())
        }
    }

    impl Drop for FakePhone {
        fn drop(&mut self) {
            let _ = self.sleeper.kill();
            let _ = self.sleeper.wait();
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    /// The procedure's selftest, first half: started as `powering up` is printed (23.05 s), the first read waits for run 41's up line (24.26 s), samples
    /// diag-router eight times and begins inside 12 s of the up, holding its syscall, stat and stack.
    #[test]
    fn the_first_read_begins_inside_12_s_of_the_up_and_holds_diag_routers_state() {
        let phone = FakePhone::new("first", "23.05", 1);
        let text = phone.run(first_read_commands_on);
        assert_eq!(
            section(&text, "up-wait").unwrap(),
            ["waited 2 s, at 25.05"],
            "{text}"
        );
        assert_eq!(first_up_in(&text), Some(24.259086));
        let router = diag_router_in(&text).unwrap();
        assert_eq!(router.at, 33.05, "{text}");
        assert!(router.at - 24.259086 <= FIRST_READ_WITHIN_S);
        assert_eq!(router.pid, Some(4242));
        assert_eq!(
            router.state,
            Some('S'),
            "a sleeping process of this host: {text}"
        );
        assert!(
            matches!(router.syscall, Syscall::In(_)),
            "{:?}",
            router.syscall
        );
        assert_eq!(router.syscall, phone.real_syscall());
        assert_eq!(router.stack, [STACK_STAND_IN.trim_end()]);
        let samples = samples_in(&text);
        assert_eq!(samples.len() as u64, SAMPLES, "{text}");
        assert_eq!((samples[0].0, samples[7].0), (25.05, 32.05));
        assert!(samples.iter().all(|(_, s)| *s == phone.real_syscall()));
        let said = first_read_says(&text);
        assert!(
            said.starts_with("the first read began 8.79 s after the modem's first up (24.26 s): inside its 12 s; diag-router (pid 4242): state S, in system call "),
            "{said}"
        );
        assert!(
            said.ends_with("of 8 samples from 25.05 to 32.05 s: none in io_submit"),
            "{said}"
        );
        // the rest of the read is there for the judge of the whole
        for part in ["remoteproc", "dmesg", "logs", "daemons", "qrtr"] {
            assert!(section(&text, part).is_some(), "{part}: {text}");
        }
        assert!(
            text.contains("[       24.30] [RMTFS] open /boot/modem_fsg_oem_1 => 3 (0:0)"),
            "{text}"
        );
        assert_eq!(dog_says(&text), "no DOG_HB line");
    }

    /// The known bad case: a phone whose seconds take two (its `sleep 1` costs 2 s) reads 16.79 s after the up - after the dog - and the sentence says so.
    #[test]
    fn a_first_read_that_comes_late_is_said_late() {
        let phone = FakePhone::new("late", "23.05", 2);
        let text = phone.run(first_read_commands_on);
        let said = first_read_says(&text);
        assert!(
            said.starts_with("the first read began 16.79 s after the modem's first up (24.26 s): OUTSIDE its 12 s, so this is not the state before the dog; "),
            "{said}"
        );
        assert_eq!(
            dog_says(&text),
            "DOG_HB 1 time(s), the first at 40.30 s, the last at 40.30 s"
        );
    }

    /// A modem that never comes up: the wait ends at its bound, the read is taken anyway and says what it cannot know.
    #[test]
    fn without_an_up_line_the_first_read_is_taken_after_the_wait_and_says_not_known() {
        let phone = FakePhone::new("no-up", "1.00", 1);
        std::fs::write(
            phone.dir.join("dmesg.txt"),
            "[    0.50] remoteproc remoteproc0: 4080000.remoteproc is available\n",
        )
        .unwrap();
        let text = phone.run(first_read_commands_on);
        assert_eq!(
            section(&text, "up-wait").unwrap(),
            [format!("waited {UP_WAIT_S} s, at 21.00")]
        );
        assert!(
            first_read_says(&text).starts_with("not known yet how long after the modem's up the first read began (at 29.00 s): the kernel never said 4080000.remoteproc is now up; diag-router (pid 4242)"),
            "{}",
            first_read_says(&text)
        );
    }

    /// The procedure's selftest, second half: asked at 60 s, the second read waits until the phone's uptime is 120 s and holds both of run 41's dog lines.
    #[test]
    fn the_second_read_waits_for_120_s_of_uptime() {
        let phone = FakePhone::new("second", "60.40", 1);
        let text = phone.run(|at| second_read_commands_on(at, SECOND_READ_AT_S));
        assert_eq!(
            section(&text, "wait").unwrap(),
            ["at 120.40, asked 120"],
            "{text}"
        );
        assert_eq!(
            second_read_says(&text).split("; diag-router").next().unwrap(),
            "the second read began at 120.40 s of the phone's uptime, at or after its 120 s; DOG_HB 2 time(s), the first at 40.30 s, the last at 57.72 s"
        );
        // asked not to wait (the window would not cover it), it reads at once and says so
        let phone = FakePhone::new("second-now", "60.40", 1);
        let text = phone.run(|at| second_read_commands_on(at, 0));
        assert!(
            second_read_says(&text).starts_with("the second read began at 60.40 s of the phone's uptime, BEFORE its 120 s (the init's window did not cover the wait); DOG_HB 2 time(s)"),
            "{}",
            second_read_says(&text)
        );
    }

    /// A stand-in qmicli for the fake phone: per option, the answer in the format of the image's qmicli (its strings: "[%s] Operating mode retrieved:", "\tMode: '%s'", "\tHW restricted: '%s'"; the mode word
    /// is the one run 42's modem answered, tests/fixtures/phone-text/modem-operating-mode-20261223-005640.cap), qmicli's error line as the phone printed one (research walleye-modem-qmicli-qrtr-uri-error),
    /// or the words a question cut by `timeout` leaves ([`CUT_WORDS`]). NOT captured: no phone has printed these answers yet - only their shape is counted here, the mode's judge is tests/health/base/modem-up.sh.
    const QMICLI_STAND_IN: &str = r#"case "$*" in
*--dms-get-operating-mode*) printf "[qrtr://0] Operating mode retrieved:\n\tMode: 'factory-test'\n\tHW restricted: 'no'\n" ;;
*--dms-get-band-capabilities*) printf "[qrtr://0] Device band capabilities retrieved:\n\tBands: 'none'\n" ;;
*--dms-get-capabilities*) echo "error: URI is not a local file path: (NULL)" ;;
*--uim-get-slot-status*) printf "a stand-in answer\nof three lines\nwith no id\n" ;;
*--nas-get-system-info*) printf "cancelling the operation...\nTerminated\n" ;;
esac"#;

    /// The second read asks the mode once the wait is over and before the read, with the phone's uptime; every line is a read-only question to the modem's own address.
    #[test]
    fn the_second_read_asks_the_operating_mode_after_its_wait() {
        let phone = FakePhone::new("mode", "118.40", 1);
        phone.tool("qmicli", QMICLI_STAND_IN);
        let text = phone.run(|at| second_read_commands_on(at, SECOND_READ_AT_S));
        assert_eq!(
            section(&text, "operating-mode").unwrap(),
            [
                "at 120.40",
                "[qrtr://0] Operating mode retrieved:",
                "\tMode: 'factory-test'",
                "\tHW restricted: 'no'"
            ],
            "{text}"
        );
        let at = |mark: &str| text.find(&format!("---{mark}\n")).expect(mark);
        assert!(at("wait") < at("operating-mode") && at("operating-mode") < at("diag-router"));
        assert!(text.trim_end().ends_with("---end"), "{text}");
        assert_eq!(
            mode_command(),
            "echo ---operating-mode; echo \"at $(cut -d' ' -f1 /proc/uptime)\"; timeout -k 1 3 qmicli -d qrtr://0 --dms-get-operating-mode 2>&1"
        );
    }

    /// The state read keeps each question's answer in its own part and says only its shape; /chosen/radio's files come as hex, and a tree without the node says so.
    #[test]
    fn the_state_and_chosen_radio_are_read_and_said_by_their_shape() {
        let phone = FakePhone::new("state", "61.00", 1);
        phone.tool("qmicli", QMICLI_STAND_IN);
        let text = phone.run(|_| [state_command()]);
        assert_eq!(
            state_says(&text),
            "band-capabilities: answered, 2 line(s); capabilities: qmicli said an error; slot-status: answered, 3 line(s); system-info: cut at 3 s, no answer"
        );
        assert!(!state_says(&text).contains("stand-in"), "no value is said");

        let absent = phone.run(|at| [chosen_radio_command_on(at)]);
        assert_eq!(
            section(&absent, "chosen-radio").unwrap(),
            [format!(
                "no {}/proc/device-tree/chosen/radio",
                phone.dir.display()
            )]
        );
        assert_eq!(
            chosen_radio_says(&absent),
            "the running device tree has no /chosen/radio"
        );
        let radio = phone.dir.join("proc/device-tree/chosen/radio");
        std::fs::create_dir_all(&radio).unwrap();
        std::fs::write(radio.join("b_flag"), [1u8, 0, 0, 0]).unwrap();
        std::fs::write(radio.join("a_version"), b"ab\0").unwrap();
        std::fs::write(phone.dir.join("proc/device-tree/chosen/bootargs"), "x").unwrap();
        let there = phone.run(|at| [chosen_radio_command_on(at)]);
        assert_eq!(
            section(&there, "chosen-radio").unwrap(),
            [
                format!("{}/a_version 61 62 00", radio.display()),
                format!("{}/b_flag 01 00 00 00", radio.display())
            ],
            "{there}"
        );
        assert_eq!(section(&there, "chosen").unwrap(), ["bootargs", "radio"]);
        assert_eq!(
            chosen_radio_says(&there),
            "2 file(s) under /chosen/radio read as hex"
        );
        assert!(chosen_radio_says("---end").starts_with("not known yet"));
    }

    /// Reads only (decision 2026-12-23-walleye-modem-read-mode-and-chosen-radio): every QMI option the run sends is a `get`, and none sets a mode or switches a slot.
    #[test]
    fn every_qmi_question_is_a_get() {
        for (_, option) in STATE_ASKS {
            assert!(
                ["--dms-get-", "--uim-get-", "--nas-get-"]
                    .iter()
                    .any(|get| option.starts_with(get)),
                "{option}"
            );
        }
        let sent = [mode_command(), state_command(), chosen_radio_command()].join("; ");
        assert_eq!(sent.matches("qmicli").count(), 1 + STATE_ASKS.len());
        assert_eq!(sent.matches("-get-").count(), 1 + STATE_ASKS.len());
        for banned in ["-set-", "switch", "reset", "--dms-set-operating-mode"] {
            assert!(!sent.contains(banned), "{banned}");
        }
    }

    /// A check's line is found by its test's name, whatever it says; a text without it is not known yet.
    #[test]
    fn a_checks_line_is_taken_by_its_test_name() {
        let checked = "skip modem-remoteproc-running modem-data no remoteproc listed: not read\nfail modem-operating-mode modem-data DMS operating mode: factory-test (qmicli's answer); wanted online or low-power";
        assert_eq!(
            check_line(checked, "modem-operating-mode"),
            "fail modem-operating-mode modem-data DMS operating mode: factory-test (qmicli's answer); wanted online or low-power"
        );
        assert!(check_line("not run: no lib", "modem-operating-mode")
            .starts_with("not known yet: the check printed no modem-operating-mode line"));
    }

    #[test]
    fn the_second_read_waits_only_when_the_window_covers_the_wait_and_what_follows() {
        // 100 s on the host's count, the phone at 94 s: 26 s of wait and 50 s after it end at 176 s
        assert_eq!(second_read_at(94.0, 100, 50), SECOND_READ_AT_S);
        // 5 s later the same no longer fits the 180 s
        assert_eq!(second_read_at(94.0, 105, 50), 0);
        // already past 120 s: nothing to wait for
        assert_eq!(second_read_at(131.2, 140, 40), SECOND_READ_AT_S);
        assert_eq!(second_read_at(131.2, 141, 40), 0);
    }

    #[test]
    fn the_syscall_file_is_read_by_the_kernels_three_forms() {
        assert_eq!(Syscall::of(SOURCE_IN_IO_SUBMIT), Syscall::In(2));
        assert!(Syscall::of(SOURCE_IN_IO_SUBMIT).is_io_submit());
        assert_eq!(
            Syscall::of("-1 0x7fd3a4e2a0 0x7f8c1b3e44\n"),
            Syscall::Outside
        );
        assert_eq!(Syscall::of("running\n"), Syscall::Running);
        // anything else is kept as the file's own words (a process that is gone: the test below reads cat's real refusal)
        assert_eq!(
            Syscall::of("cat: no such file"),
            Syscall::Unread("cat: no such file".into())
        );
        assert_eq!(Syscall::of(""), Syscall::Unread("nothing".into()));
        assert!(!Syscall::of("22 0x1").is_io_submit());
    }

    /// A read whose samples turn to io_submit says how many and from when: the stall's start, read before the dog.
    #[test]
    fn samples_in_io_submit_are_counted_from_the_first() {
        let text = format!(
            "---samples\nat 25.05: 301 (diag-router) S | 22 0x4 0x0 0x0 0x0 0x0 0x0 0x7fd0 0x7f80\nat 26.05: 301 (diag-router) S | {SOURCE_IN_IO_SUBMIT}\nat 27.05: 301 (diag-router) S | {SOURCE_IN_IO_SUBMIT}\n---diag-router\nat 28.05 pid 301\nstat 301 (diag-router) S 1 301 301 0\nsyscall {SOURCE_IN_IO_SUBMIT}\nstack [<0>] qrtr_tx_wait+0x9c/0x1a0\nstack [<0>] qrtr_sendmsg+0x1f4/0x3a0\n---dmesg\n{RUN41}---end"
        );
        assert_eq!(
            first_read_says(&text),
            "the first read began 3.79 s after the modem's first up (24.26 s): inside its 12 s; diag-router (pid 301): state S, in system call 2 (io_submit: a write to the modem it waits on), 2 stack line(s), the top: [<0>] qrtr_tx_wait+0x9c/0x1a0; of 3 samples from 25.05 to 27.05 s: 2 in io_submit, the first at 26.05 s"
        );
    }

    /// A phone on which diag-router has ended (`pidof` prints nothing), read for real: the folder asked is PROC/none, so each file's answer is cat's own
    /// refusal - never `/proc//stat`, the whole machine's CPU file, which the image's busybox prints for an empty pid.
    #[test]
    fn a_diag_router_that_is_gone_is_said_gone_and_a_read_without_the_part_is_not_known() {
        let phone = FakePhone::new("gone", "23.05", 1);
        phone.tool("pidof", "exit 1");
        let gone = phone.run(first_read_commands_on);
        let part = section(&gone, "diag-router").unwrap();
        assert_eq!(
            part.len(),
            4,
            "the at line and one refusal a file: {part:?}"
        );
        assert_eq!(part[0], "at 33.05 pid none");
        for (line, file) in part[1..].iter().zip(["stat", "syscall", "stack"]) {
            assert!(
                line.starts_with(&format!("{file} cat: "))
                    && line.contains(&format!("/proc/none/{file}")),
                "{line}"
            );
        }
        for sample in section(&gone, "samples").unwrap() {
            assert_eq!(sample.matches("/proc/none/").count(), 2, "{sample}");
        }
        let router = diag_router_in(&gone).unwrap();
        assert_eq!((router.pid, router.state), (None, None));
        assert!(matches!(router.syscall, Syscall::Unread(_)));
        let said = first_read_says(&gone);
        assert!(
            said.ends_with(
                "diag-router does not run; of 8 samples from 25.05 to 32.05 s: none in io_submit"
            ),
            "{said}"
        );
        assert!(first_read_says("---dmesg\n---end").starts_with("not known yet what diag-router was in at the first read: the read has no diag-router part"));
        assert!(second_read_says("---dmesg\n---end")
            .starts_with("not known yet when the second read began"));
    }

    #[test]
    fn the_state_letter_follows_the_last_closing_bracket() {
        assert_eq!(state_of("301 (diag-router) S 1 301"), Some('S'));
        assert_eq!(state_of("9 (a) b) R 1"), Some('R'));
        assert_eq!(state_of("cat: can't open"), None);
    }

    /// The commands name the phone's own places, every daemon of modem-up, and the marks the judges read; the first read's parts come in the order the 12 s need.
    #[test]
    fn the_commands_read_the_phones_places_in_order() {
        let first = first_read_commands().join("; ");
        for d in DAEMONS {
            assert!(
                first.contains(&format!(" {d} ")) || first.contains(&format!(" {d};")),
                "{d}"
            );
        }
        let at = |mark: &str| {
            first
                .find(&format!("echo ---{mark}"))
                .unwrap_or_else(|| panic!("{mark}"))
        };
        assert!(
            at("up-wait") < at("samples")
                && at("samples") < at("diag-router")
                && at("diag-router") < at("remoteproc")
        );
        assert!(
            first.contains("'remote processor 4080000.remoteproc is now up'"),
            "{first}"
        );
        assert!(
            first.contains("/proc/${p:-none}/syscall")
                && first.contains("/proc/${p:-none}/stat")
                && first.contains("/proc/${p:-none}/stack")
        );
        assert!(first.contains("/proc/uptime") && first.contains("/tmp/*.log"));
        assert!(first.ends_with(&read_command()) && read_command().ends_with("echo ---end"));
        assert!(second_read_commands(120)[0].starts_with(
            "echo ---wait; while [ $(cut -d. -f1 /proc/uptime) -lt 120 ]; do sleep 1; done; "
        ));
        const { assert!(SAMPLES as f64 + 2.0 < FIRST_READ_WITHIN_S) };
    }

    /// Every line a read sends fits the phone's shell with the markers `run` puts around it, however many commands the session has run.
    /// As one line the first read does not: it was 1214 bytes, cut on the image's own busybox inside its last `for` (the review's run).
    #[test]
    fn every_line_of_a_read_fits_the_phones_shell() {
        use crate::phone::{marked, LINE_MAX};
        let lines = first_read_commands()
            .into_iter()
            .chain(second_read_commands(SECOND_READ_AT_S))
            .chain([read_command(), state_command(), chosen_radio_command()]);
        for line in lines {
            let sent = marked(u32::MAX, &line);
            assert!(sent.len() <= LINE_MAX, "{} bytes: {sent}", sent.len());
        }
        assert!(marked(1, &first_read_commands().join("; ")).len() > LINE_MAX);
    }
}
