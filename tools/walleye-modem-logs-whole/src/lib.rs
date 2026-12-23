//! The check that each daemon of the modem image writes its stdout a line at a time.
//!
//! Why: modem-up sends each daemon's stdout to /tmp/NAME.log, and musl block-buffers a file's stdout after
//! its first line, so run modem-boot-20261220-142459's diag-router and tqftpserv logs ended mid-line
//! (research modem-diag-packet-read, 3). build/modem-tools.nix links
//! build/modem-tools-stdout-line-buffered.c into the four daemons: it sets stdout line-buffered before
//! main, and carries the probe this check asks.
//!
//! What is read, per daemon: the file is run with `WALLEYE_STDOUT_PROBE=line-buffered` and its stdout in
//! a file; the probe prints two lines, says `ready` past stdio and waits. Both lines must be in the file,
//! whole, while the program still runs. Then the known case of the fault,
//! `WALLEYE_STDOUT_PROBE=libc-default` (the same two lines, no line buffering): the second line must NOT
//! be there - a measuring path that never sees a cut log proves nothing. A reading without `ready` is
//! never good: the probe did not get to its wait, so nothing was measured.
//!
//! Timed (item walleye-modem-image-fsg-oem-timed, decision 2026-12-22-walleye-modem-fsg-oem-and-timed-logs):
//! modem-up now sends each daemon's lines through `awk -f /bin/log-timed.awk`, which puts the kernel's
//! uptime before each. Given the image's busybox and that awk file, the probe's stdout takes the same
//! way to its file, and every line there must start with a time between this machine's uptime at the
//! start and at the read - so the lines are whole and timed as the phone will have them.
//!
//! What it does not read: the daemons' own lines. None of the four prints two stdout lines without a
//! modem (rmtfs stops at /dev/qcom_rmtfs_mem1, tqftpserv prints on a request, diag-router on a
//! peripheral, qrtr-ns prints to stderr only), so those are the phone run's to show.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// The longest wait for a probe's `ready`.
pub const DEFAULT_WAIT_MS: u64 = 5000;

const NAME: &str = "walleye-modem-logs-whole";
/// The variable and the three lines of build/modem-tools-stdout-line-buffered.c, each with its newline:
/// a line cut before its end is not that line.
const PROBE_ENV: &str = "WALLEYE_STDOUT_PROBE";
const LINE_1: &str = "stdout-probe: line 1\n";
const LINE_2: &str = "stdout-probe: line 2\n";
const READY: &str = "stdout-probe: ready\n";
const POLL: Duration = Duration::from_millis(25);
/// How long after the read a program must still run to count as running. The probe waits for ever at its
/// `ready`; a program that only printed the lines is past its last write and on its way out, and read at
/// once it was still there (CI on #2053, 2026-12-23). The length is a choice, not a measure: ten polls.
const SETTLE: Duration = Duration::from_millis(250);

/// One daemon: its name in the image and the built file, when one was given.
pub struct Daemon {
    pub name: &'static str,
    pub file: Option<PathBuf>,
}

impl Daemon {
    pub fn new(name: &'static str, file: Option<String>) -> Self {
        Self {
            name,
            file: file.map(PathBuf::from),
        }
    }
}

/// How the probe is asked to print.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// As the image runs it: stdout line-buffered.
    LineBuffered,
    /// As before the change: the C library's own buffering, the known case of the fault.
    LibcDefault,
}

impl Mode {
    fn value(self) -> &'static str {
        match self {
            Mode::LineBuffered => "line-buffered",
            Mode::LibcDefault => "libc-default",
        }
    }
}

/// What one run left: the stdout file's text, whether the program still ran when it was read, and the
/// first line it wrote to stderr (why it ended, when it did).
#[derive(Clone, PartialEq, Debug)]
pub struct Reading {
    pub text: String,
    pub running: bool,
    pub complaint: String,
    /// When the stdout went through the image's timer: this machine's uptime before the program
    /// started and when the file was read - every line's time must lie between them.
    pub timed: Option<(f64, f64)>,
}

/// The image's timer: the command each daemon's lines pass before the log file
/// (modem-up: `awk -f /bin/log-timed.awk`, busybox's awk), with the emulator in front in the lab.
pub fn timer(qemu: Option<&Path>, busybox: &Path, log_timed: &Path) -> Vec<OsString> {
    qemu.into_iter()
        .chain([busybox])
        .map(|p| p.as_os_str().to_os_string())
        .chain(["awk".into(), "-f".into(), log_timed.into()])
        .collect()
}

/// A line of a timed log taken apart: its time and the line the daemon wrote. The layout is
/// build/initramfs-modem/log-timed.awk's: `[`, the uptime right-aligned in 12, `] `, the line.
pub fn timed_line(line: &str) -> Option<(f64, &str)> {
    let (time, rest) = line.strip_prefix('[')?.split_once("] ")?;
    (time.len() == 12)
        .then(|| time.trim_start().parse().ok())
        .flatten()
        .map(|t| (t, rest))
}

/// This machine's uptime in seconds (/proc/uptime's first number), the clock log-timed.awk reads.
fn uptime() -> Result<f64, String> {
    let text = fs::read_to_string("/proc/uptime").map_err(|e| format!("/proc/uptime: {e}"))?;
    text.split_whitespace()
        .next()
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| format!("/proc/uptime does not start with a number: {text}"))
}

impl Reading {
    /// The lines the program wrote, each with its newline; of a timed reading, only the lines that
    /// carry a time inside the reading's own span, without it.
    fn lines(&self) -> Vec<&str> {
        let all = self.text.split_inclusive('\n');
        match self.timed {
            None => all.collect(),
            Some((from, to)) => all
                .filter_map(timed_line)
                .filter(|(t, _)| (from - 0.01..=to).contains(t))
                .map(|(_, line)| line)
                .collect(),
        }
    }

    /// How many lines of a timed reading carry no time of its span (a last line cut before its end is one).
    fn untimed(&self) -> usize {
        match self.timed {
            None => 0,
            Some(_) => self.text.split_inclusive('\n').count() - self.lines().len(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Verdict {
    Pass,
    Fail,
    Skip,
}

/// Probe every daemon in both modes and say what was read: `(text, verdict)`.
pub fn check(daemons: &[Daemon], qemu: Option<&Path>, wait: Duration) -> (String, Verdict) {
    check_through(daemons, qemu, wait, None)
}

/// The same with every daemon's stdout passed through the image's timer, and every line's time read.
pub fn check_through(
    daemons: &[Daemon],
    qemu: Option<&Path>,
    wait: Duration,
    timer: Option<&[OsString]>,
) -> (String, Verdict) {
    if let Some(missing) = first_missing(daemons, qemu) {
        return (
            format!("skip {NAME} host {missing}: not known yet\n"),
            Verdict::Skip,
        );
    }
    let mut out = String::new();
    let mut ok = true;
    for d in daemons {
        let file = d.file.as_deref().expect("first_missing saw every file");
        for mode in [Mode::LineBuffered, Mode::LibcDefault] {
            let (good, what) = match probe_through(file, qemu, mode, wait, timer) {
                Ok(reading) => judge(mode, &reading),
                Err(e) => (false, e),
            };
            out.push_str(&format!(
                "{} {} {}: {what}\n",
                if good { "ok  " } else { "FAIL" },
                d.name,
                mode.value()
            ));
            ok &= good;
        }
    }
    let (word, verdict, detail) = if ok {
        ("pass", Verdict::Pass, "every daemon's stdout file held both probe lines while it ran, and not the second without the line buffering")
    } else {
        ("fail", Verdict::Fail, "a daemon's stdout is not line-buffered, or the probe could not tell (the FAIL lines above)")
    };
    out.push_str(&format!("{word} {NAME} host {detail}\n"));
    (out, verdict)
}

/// The first input that is not on the machine, in words.
fn first_missing(daemons: &[Daemon], qemu: Option<&Path>) -> Option<String> {
    if let Some(q) = qemu {
        if !q.is_file() {
            return Some(format!("the emulator {} is not a file", q.display()));
        }
    }
    daemons.iter().find_map(|d| match &d.file {
        None => Some(format!("no file given for {}", d.name)),
        Some(f) if !f.is_file() => Some(format!("{} is not a file ({})", f.display(), d.name)),
        Some(_) => None,
    })
}

/// Judge one reading: `(good, what was read)`.
pub fn judge(mode: Mode, reading: &Reading) -> (bool, String) {
    let written = reading.lines();
    let has = |line: &str| written.contains(&line);
    let (first, second, ready) = (has(LINE_1), has(LINE_2), has(READY));
    let untimed = reading.untimed();
    let lines = match (first, second) {
        (true, true) => "both probe lines",
        (true, false) => "the first probe line only",
        (false, true) => "the second probe line without the first",
        (false, false) => "no probe line",
    };
    let reached = if ready {
        "the probe at its wait"
    } else {
        "the probe never said ready"
    };
    let state = if reading.running {
        "while it ran"
    } else {
        "after it had ended"
    };
    let measured = ready && reading.running && untimed == 0;
    let good = measured
        && match mode {
            Mode::LineBuffered => first && second,
            // The C library decides whether the first line is out (musl: yes; glibc: no); the second never is.
            Mode::LibcDefault => !second,
        };
    let mut what = format!("{lines} in the file {state}, {reached}");
    if reading.timed.is_some() {
        what.push_str(&match untimed {
            0 => ", every line after this machine's uptime".to_string(),
            n => format!(", {n} line(s) without a time of the reading's span"),
        });
    }
    if !good && !reading.complaint.is_empty() {
        what.push_str(&format!("; it said: {}", reading.complaint));
    }
    (good, what)
}

/// Run `file` (under `qemu` when given) with the probe in `mode`, its stdout and stderr each in a file of
/// its own; read them once the probe said `ready`, the program ended or `wait` is over; it counts
/// as running only if it still runs [`SETTLE`] later; then end the program.
/// `ready` is written past stdio after the two lines, so what stdio let through is in the file by then.
pub fn probe(
    file: &Path,
    qemu: Option<&Path>,
    mode: Mode,
    wait: Duration,
) -> Result<Reading, String> {
    probe_through(file, qemu, mode, wait, None)
}

/// The same with the program's stdout passed through `timer` (see [`timer`]) on its way to the file, as
/// modem-up sends each daemon's: the timer is started first and ended last.
pub fn probe_through(
    file: &Path,
    qemu: Option<&Path>,
    mode: Mode,
    wait: Duration,
    timer: Option<&[OsString]>,
) -> Result<Reading, String> {
    let (out, stdout) = OutFile::create("stdout")?;
    let (err, stderr) = OutFile::create("stderr")?;
    let started = timer.map(|_| uptime()).transpose()?;
    let (_timing, stdout) = match timer {
        None => (None, Stdio::from(stdout)),
        Some(argv) => {
            let (program, args) = argv.split_first().ok_or("the timer names no program")?;
            let mut timing = Command::new(program)
                .args(args)
                .stdin(Stdio::piped())
                .stdout(stdout)
                .spawn()
                .map(Ended)
                .map_err(|e| format!("could not run the timer {program:?}: {e}"))?;
            let into = timing.0.stdin.take().expect("the timer's stdin is piped");
            (Some(timing), Stdio::from(into))
        }
    };
    let mut command = match qemu {
        Some(q) => {
            let mut c = Command::new(q);
            c.arg(file);
            c
        }
        None => Command::new(file),
    };
    let child = command
        .env(PROBE_ENV, mode.value())
        .stdin(Stdio::null())
        .stdout(stdout)
        .stderr(stderr)
        .spawn()
        .map_err(|e| format!("could not run {}: {e}", file.display()))?;
    let mut child = Ended(child);
    let end = Instant::now() + wait;
    // of a timed file the line is `[TIME] ready`: its end is looked for, and the judge reads the time
    let says_ready = |text: &str| text.split_inclusive('\n').any(|l| l.ends_with(READY));
    loop {
        if says_ready(&out.text()?) || child.has_ended()? || Instant::now() >= end {
            break;
        }
        std::thread::sleep(POLL);
    }
    let running = child.still_runs_after(SETTLE)?;
    let complaint = err.text()?.lines().next().unwrap_or_default().to_string();
    let text = out.text()?;
    let timed = started
        .map(|from| uptime().map(|to| (from, to)))
        .transpose()?;
    Ok(Reading {
        text,
        running,
        complaint,
        timed,
    })
}

/// A child that is ended when the value goes, on every path.
struct Ended(Child);

impl Ended {
    fn has_ended(&mut self) -> Result<bool, String> {
        self.0
            .try_wait()
            .map(|s| s.is_some())
            .map_err(|e| format!("could not ask the program's state: {e}"))
    }

    /// Whether it still runs once `settle` is over; an end seen earlier answers at once.
    fn still_runs_after(&mut self, settle: Duration) -> Result<bool, String> {
        let end = Instant::now() + settle;
        while Instant::now() < end {
            if self.has_ended()? {
                return Ok(false);
            }
            std::thread::sleep(POLL);
        }
        Ok(!self.has_ended()?)
    }
}

impl Drop for Ended {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// A file of this run's own, made new (never one that was there), removed when the value goes.
struct OutFile(PathBuf);

impl OutFile {
    fn create(kind: &str) -> Result<(Self, fs::File), String> {
        use std::sync::atomic::{AtomicU32, Ordering};
        static N: AtomicU32 = AtomicU32::new(0);
        let path = std::env::temp_dir().join(format!(
            "{NAME}.{}.{}.{kind}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|e| format!("could not make {}: {e}", path.display()))?;
        Ok((Self(path), file))
    }

    /// The file's text as it stands; bytes that are not UTF-8 are shown, not dropped.
    fn text(&self) -> Result<String, String> {
        fs::read(&self.0)
            .map(|b| String::from_utf8_lossy(&b).into_owned())
            .map_err(|e| format!("could not read {}: {e}", self.0.display()))
    }
}

impl Drop for OutFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}
