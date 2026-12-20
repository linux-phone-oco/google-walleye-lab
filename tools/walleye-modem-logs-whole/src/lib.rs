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
//! What it does not read: the daemons' own lines. None of the four prints two stdout lines without a
//! modem (rmtfs stops at /dev/qcom_rmtfs_mem1, tqftpserv prints on a request, diag-router on a
//! peripheral, qrtr-ns prints to stderr only), so those are the phone run's to show.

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
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Reading {
    pub text: String,
    pub running: bool,
    pub complaint: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Verdict {
    Pass,
    Fail,
    Skip,
}

/// Probe every daemon in both modes and say what was read: `(text, verdict)`.
pub fn check(daemons: &[Daemon], qemu: Option<&Path>, wait: Duration) -> (String, Verdict) {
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
            let (good, what) = match probe(file, qemu, mode, wait) {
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
    let has = |line: &str| reading.text.split_inclusive('\n').any(|l| l == line);
    let (first, second, ready) = (has(LINE_1), has(LINE_2), has(READY));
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
    let measured = ready && reading.running;
    let good = measured
        && match mode {
            Mode::LineBuffered => first && second,
            // The C library decides whether the first line is out (musl: yes; glibc: no); the second never is.
            Mode::LibcDefault => !second,
        };
    let mut what = format!("{lines} in the file {state}, {reached}");
    if !good && !reading.complaint.is_empty() {
        what.push_str(&format!("; it said: {}", reading.complaint));
    }
    (good, what)
}

/// Run `file` (under `qemu` when given) with the probe in `mode`, its stdout and stderr each in a file of
/// its own; read them once the probe said `ready`, the program ended or `wait` is over; then end the program.
/// `ready` is written past stdio after the two lines, so what stdio let through is in the file by then.
pub fn probe(
    file: &Path,
    qemu: Option<&Path>,
    mode: Mode,
    wait: Duration,
) -> Result<Reading, String> {
    let (out, stdout) = OutFile::create("stdout")?;
    let (err, stderr) = OutFile::create("stderr")?;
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
    loop {
        let ready = out.text()?.split_inclusive('\n').any(|l| l == READY);
        if ready || child.has_ended()? || Instant::now() >= end {
            break;
        }
        std::thread::sleep(POLL);
    }
    let running = !child.has_ended()?;
    let complaint = err.text()?.lines().next().unwrap_or_default().to_string();
    Ok(Reading {
        text: out.text()?,
        running,
        complaint,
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
