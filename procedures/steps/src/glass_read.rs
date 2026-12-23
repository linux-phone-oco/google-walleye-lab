//! The glass read by machine (item walleye-glass-read-procedure; decision 2026-12-23-walleye-glass-read-by-the-panel-s-own-answer; research walleye-glass-by-machine):
//! on a booted display image a still frame is sent to /dev/fb0, then the same reading is taken three times over the shell - lit, blanked
//! (`echo 4 > /sys/class/graphics/fb0/blank`), lit again. One reading counts: the sha256 of /dev/fb0 against the frame sent; the CRTC's CRC lines for the
//! capture's seconds (debugfs `crtc-M/crc/data`, source `auto`); the encoder's vsync, underrun and frame-done-timeout counts before and after the same seconds
//! (debugfs `encoder-K/status`), the vsync count over the phone's own uptime being the panel's TE rate; the kernel log's DSI and DPU error lines.
//!
//! What it cannot count (read in source, not measured): the encoder counts the tearing-effect pulse only while the CRTC is on and a vblank user - the open
//! CRC capture - holds its interrupt. Blanked, the CRTC is off and nothing counts, so the BLANKED reading's rate is "not known yet" whatever the panel does:
//! this procedure cannot tell whether the panel's TE stops when it is blanked. The raw counter is still shown (`vsync_counter_moved`), so a run shows whether
//! the source was read rightly.
//!
//! It judges nothing it has not counted: every sign is a number or "not known yet" with what the phone said instead, and a step fails only when the phone
//! does not answer. What the phone printed is kept whole beside the signs (reading-N-LABEL.txt), so a format this file reads wrongly loses no run.
//!
//! Sources. No phone has printed the CRC or the status text yet (the keeper's first run, item walleye-glass-read-known-case, keeps it): their formats are
//! the kernel's own print lines, read at int/walleye/ufs-off-panel-series/v7.3/4 and kept in research walleye-glass-read-kernel-formats - `crtc-%d` and
//! `encoder-%d` (drm_debugfs.c:840, :864), the CRC line (drm_debugfs_crc.c:330-337), the status line (dpu_encoder.c:2504-2511), `dsi_err_worker: status=%x`
//! (dsi_host.c:1575), `frame done timeout` (dpu_encoder.c:2730), `kickoff timeout` (dpu_encoder_phys_cmd.c:196). The DRM state is text a phone printed:
//! fixtures/drm-state-display-defconfig-run-20261130-195140.txt. DPU prints no underrun line (dpu_encoder.c:1491-1507 only counts): the count is the status file's.

use crate::lab::Lab;
use crate::panel_power_mode::{self, PowerMode, DISPLAY_ON, SLEEP_OUT};
use crate::settings::Settings;
use crate::touch::redact;
use crate::touch_glass::{digest_of, read_digest, readback_command, FbGlass, Line};
use crate::touch_guided::Glass;
use crate::touch_words::{self, Geometry, Mark, Screen};
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;
use std::time::Duration;

type Done = Result<(), String>;

/// What a sign says when it was not counted.
pub const NOT_KNOWN: &str = "not known yet";
/// The three readings, in the order they are taken.
pub const LIT: &str = "lit";
pub const BLANKED: &str = "blanked";
pub const LIT_AGAIN: &str = "lit-again";
/// The sign that shows the encoder's vsync counter as it stood, whether or not anything made it count.
const RAW_VSYNC: &str = "vsync_counter_moved";
/// How long the phone has for one short command.
const ANSWER: Duration = Duration::from_secs(10);

/// Prints the atomic state of every DRM device, each led by `== PATH` (debugfs mounted first: the image's init does not mount it).
pub const STATE_COMMAND: &str = "mount -t debugfs none /sys/kernel/debug 2>/dev/null; for s in /sys/kernel/debug/dri/*/state; do echo \"== $s\"; cat \"$s\" 2>&1; done";
/// Prints what fbdev says of the blank state.
pub const BLANK_READ_COMMAND: &str = "cat /sys/class/graphics/fb0/blank 2>&1";
/// Prints the kernel log's lines of the DSI error worker, of DPU's errors, underruns and timeouts, and the panel driver's two lines of its power mode read
/// after display on (panel_power_mode::READ_FAILED_LINE, NOT_SHOWING_LINE: both say `power mode`).
pub const KERNEL_LINES_COMMAND: &str =
    "dmesg | grep -E 'dsi_err_worker|dpu error|underrun|kickoff timeout|frame done|power mode'";

/// The still frame: words the glass font has, no mark.
pub fn still_screen() -> Screen {
    Screen {
        text: "GLASS READ\n\nLIT THEN BLANKED THEN LIT".into(),
        mark: Mark::None,
    }
}

/// Where the DSI output's debugfs files are: the DRM device's folder, its CRTC's name and its encoders' indices.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pipe {
    /// `/sys/kernel/debug/dri/N`
    pub dri: String,
    /// `crtc-M`, the CRTC's name and its debugfs folder (drm_crtc.c:288, drm_debugfs.c:840)
    pub crtc: String,
    /// every K of `encoder-K` the CRTC's `encoder_mask` has set
    pub encoders: Vec<u32>,
}

/// The value of the first line `KEY=VALUE` of a state block (the lines up to the next unindented one).
fn block_value<'a>(block: &[&'a str], key: &str) -> Option<&'a str> {
    block
        .iter()
        .take_while(|l| l.starts_with([' ', '\t']))
        .find_map(|l| l.trim_start().strip_prefix(key)?.strip_prefix('='))
        .map(str::trim)
}

/// The lines after the first line that `heads` accepts.
fn block_after<'a>(lines: &[&'a str], heads: impl Fn(&str) -> bool) -> Option<Vec<&'a str>> {
    let at = lines.iter().position(|l| heads(l))?;
    Some(lines[at + 1..].to_vec())
}

/// The CRTC block of `crtc` in one state text.
fn crtc_block<'a>(lines: &[&'a str], crtc: &str) -> Option<Vec<&'a str>> {
    block_after(lines, |l| {
        l.starts_with("crtc[") && l.ends_with(&format!("]: {crtc}"))
    })
}

/// The DSI output from what `STATE_COMMAND` printed: the first device whose `connector[N]: DSI-...` names a CRTC, and that CRTC's encoders.
pub fn pipe_of(states: &str) -> Result<Pipe, String> {
    for section in states.split("== ").filter(|s| !s.trim().is_empty()) {
        let lines: Vec<&str> = section.lines().collect();
        let Some(dri) = lines.first().and_then(|p| p.trim().strip_suffix("/state")) else {
            continue;
        };
        let Some(connector) = block_after(&lines, |l| {
            l.starts_with("connector[") && l.contains("]: DSI-")
        }) else {
            continue;
        };
        let Some(crtc) = block_value(&connector, "crtc").filter(|c| *c != "(null)") else {
            continue;
        };
        let mask = crtc_block(&lines, crtc)
            .and_then(|b| block_value(&b, "encoder_mask").map(str::to_string))
            .ok_or_else(|| format!("{dri}/state: no encoder_mask in the block of {crtc}"))?;
        let bits = u32::from_str_radix(&mask, 16)
            .map_err(|_| format!("{dri}/state: encoder_mask={mask} is not hex"))?;
        return Ok(Pipe {
            dri: dri.into(),
            crtc: crtc.into(),
            encoders: (0..32).filter(|k| bits >> k & 1 == 1).collect(),
        });
    }
    Err("no DRM state lists a DSI connector with a CRTC (debugfs dri/*/state)".into())
}

/// Whether the pipe's CRTC is active in what `STATE_COMMAND` printed now; `None` when the text does not say.
pub fn crtc_active(states: &str, pipe: &Pipe) -> Option<bool> {
    let section = states
        .split("== ")
        .find(|s| s.lines().next().map(str::trim) == Some(&format!("{}/state", pipe.dri)))?;
    let lines: Vec<&str> = section.lines().collect();
    match block_value(&crtc_block(&lines, &pipe.crtc)?, "active")? {
        "1" => Some(true),
        "0" => Some(false),
        _ => None,
    }
}

impl Pipe {
    /// Sets the CRC source to the driver's default, `auto` (DPU: the layer mixer's MISR, dpu_crtc.c:71-73).
    pub fn crc_source_command(&self) -> String {
        format!("echo auto > {}/{}/crc/control", self.dri, self.crtc)
    }

    /// Reads the CRC lines for `seconds`, then ends the reader; the kernel ends each record with a NUL (drm_debugfs_crc.c:282), cut here.
    /// It takes `seconds` whether the read is refused or not, so the counts around it are that long apart either way.
    pub fn crc_capture_command(&self, seconds: u64) -> String {
        format!(
            "(cat {}/{}/crc/data 2>&1 & p=$!; sleep {seconds}; kill $p 2>/dev/null) | tr -d '\\000'",
            self.dri, self.crtc
        )
    }

    /// Prints the phone's uptime, then the status line of each encoder.
    pub fn counts_command(&self) -> String {
        let encoders: Vec<String> = self.encoders.iter().map(u32::to_string).collect();
        format!(
            "cat /proc/uptime; for e in {}; do cat {}/encoder-$e/status 2>&1; done",
            encoders.join(" "),
            self.dri
        )
    }
}

/// The command that sets fbdev's blank state (4: FB_BLANK_POWERDOWN, DPMS off; 0: unblank, DPMS on - drm_fb_helper.c:194-211) and prints what it reads back.
pub fn blank_command(value: u8) -> String {
    format!("echo {value} > /sys/class/graphics/fb0/blank; {BLANK_READ_COMMAND}")
}

/// One CRC line: the frame's number (none where the driver has no counter, `XXXXXXXXXX`) and its values, one per mixer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrcLine {
    pub frame: Option<u32>,
    pub values: Vec<u32>,
}

fn hex(word: &str) -> Option<u32> {
    u32::from_str_radix(word.strip_prefix("0x")?, 16).ok()
}

fn read_crc_line(line: &str) -> Option<CrcLine> {
    let mut words = line.split_whitespace();
    let first = words.next()?;
    let frame = if first == "XXXXXXXXXX" {
        None
    } else {
        Some(hex(first)?)
    };
    let values: Vec<u32> = words.map(hex).collect::<Option<_>>()?;
    (!values.is_empty()).then_some(CrcLine { frame, values })
}

/// What a CRC capture printed: its CRC lines, and every other line as the phone said it (a refused open, a missing file).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Crc {
    pub lines: Vec<CrcLine>,
    pub said: Vec<String>,
}

pub fn read_crc(printed: &str) -> Crc {
    let mut crc = Crc::default();
    for line in printed.lines().map(str::trim).filter(|l| !l.is_empty()) {
        match read_crc_line(line) {
            Some(l) => crc.lines.push(l),
            None => crc.said.push(line.into()),
        }
    }
    crc
}

/// The whole number a text starts with (after spaces).
fn whole(text: &str) -> Option<i64> {
    let t = text.trim_start();
    let end = t
        .char_indices()
        .find(|&(i, c)| !(c.is_ascii_digit() || (i == 0 && c == '-')))
        .map_or(t.len(), |(i, _)| i);
    t[..end].parse().ok()
}

fn after<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    line.split_once(key).map(|(_, rest)| rest)
}

/// The encoders' counts at one moment of the phone's uptime.
#[derive(Debug, Clone, PartialEq)]
pub struct Counts {
    /// seconds, the first number of /proc/uptime
    pub uptime: f64,
    /// the vsync count: in command mode it rises in the tearing-effect read-pointer interrupt (dpu_encoder_phys_cmd.c:114-122)
    pub vsync: i64,
    pub underrun: i64,
    /// `frame_done_cnt` is the count of frame-done timeouts (dpu_encoder.c:2509)
    pub frame_done_timeouts: i64,
    pub mode: String,
}

/// The counts from what [`Pipe::counts_command`] printed: one status line per physical encoder, their vsync and underrun counts added
/// (only the master counts vsync), the timeout count the largest (it is the encoder's own, printed on every line). `None` when no line is one.
pub fn read_counts(printed: &str) -> Option<Counts> {
    let mut lines = printed.lines();
    let uptime: f64 = lines.next()?.split_whitespace().next()?.parse().ok()?;
    let rows: Vec<(i64, i64, i64, &str)> = lines
        .filter_map(|l| {
            Some((
                whole(after(l, "vsync:")?)?,
                whole(after(l, "underrun:")?)?,
                whole(after(l, "frame_done_cnt:")?)?,
                after(l, "mode:")?.trim(),
            ))
        })
        .collect();
    let first = rows.first()?;
    Some(Counts {
        uptime,
        vsync: rows.iter().map(|r| r.0).sum(),
        underrun: rows.iter().map(|r| r.1).sum(),
        frame_done_timeouts: rows.iter().map(|r| r.2).max()?,
        mode: first.3.into(),
    })
}

/// The kernel log's lines of the display's errors, counted by what each says.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct KernelLines {
    pub dsi_err_worker: usize,
    pub frame_done_timeout: usize,
    pub kickoff_timeout: usize,
    pub dpu_error: usize,
    pub underrun: usize,
    /// the panel driver's read after display on failed
    pub power_mode_read_failed: usize,
    /// the panel answered after display on that it does not show
    pub panel_not_showing: usize,
}

pub fn read_kernel_lines(printed: &str) -> KernelLines {
    let count = |what: &str| printed.lines().filter(|l| l.contains(what)).count();
    KernelLines {
        dsi_err_worker: count("dsi_err_worker: status="),
        frame_done_timeout: count("frame done timeout"),
        kickoff_timeout: count("kickoff timeout"),
        dpu_error: count("[dpu error]"),
        underrun: count("underrun"),
        power_mode_read_failed: count(panel_power_mode::READ_FAILED_LINE),
        panel_not_showing: count(panel_power_mode::NOT_SHOWING_LINE),
    }
}

/// One reading of the glass: what was counted, and for what was not, what the phone said.
#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    pub label: String,
    pub seconds: u64,
    pub fb0: Result<String, String>,
    pub blank: String,
    pub active: Option<bool>,
    /// `Err`: why no capture was made
    pub crc: Result<Crc, String>,
    pub before: Option<Counts>,
    pub after: Option<Counts>,
    pub kernel: KernelLines,
    /// The panel's own answer to DCS 0x0A; `Err`: what the phone said instead of the driver's line
    pub power_mode: Result<PowerMode, String>,
}

fn not_known(why: &str) -> String {
    format!("{NOT_KNOWN} ({why})")
}

/// The signs of one reading, each a name and a number or "not known yet": the lines of its report, and what the readings are compared by.
pub fn signs(r: &Reading, sent: Option<&str>) -> Vec<(&'static str, String)> {
    let counted = r.before.as_ref().zip(r.after.as_ref());
    let per_counts = |f: &dyn Fn(&Counts, &Counts) -> String| {
        counted.map_or_else(
            || not_known("the encoder's status was not read as counts"),
            |(b, a)| f(b, a),
        )
    };
    // The encoder counts only while something makes it: with the CRTC off its interrupts are unregistered and the tearcheck is off
    // (dpu_encoder_phys_cmd.c:327-340, :543-566), and on an idle encoder (msm8998 has idle power collapse, dpu_3_0_msm8998.h:15) only a vblank user -
    // here the open CRC capture - holds the tearing-effect interrupt (dpu_crtc.c:159-166). Outside that a standing count says nothing of the panel.
    let capture_opened = matches!(&r.crc, Ok(c) if !c.lines.is_empty() || c.said.is_empty());
    let while_counting = |f: &dyn Fn(&Counts, &Counts) -> String| match r.active {
        Some(true) if capture_opened => per_counts(f),
        Some(true) => not_known(
            "no CRC capture held the encoder's interrupts on: an idle encoder does not count",
        ),
        Some(false) => {
            not_known("the CRTC is off: the encoder does not count, whatever the panel does")
        }
        None => not_known("the DRM state does not say whether the CRTC is on"),
    };
    let crc = |f: &dyn Fn(&Crc) -> String| match &r.crc {
        Err(why) => not_known(why),
        Ok(c) if c.lines.is_empty() && c.said.is_empty() => {
            not_known(&format!("no line in {} s", r.seconds))
        }
        Ok(c) if c.lines.is_empty() => {
            not_known(&format!("the phone said: {}", c.said.join(" | ")))
        }
        Ok(c) => f(c),
    };
    // the panel's answer, when the driver asked it and the read returned
    let answered = |f: &dyn Fn(u8) -> String| match &r.power_mode {
        Ok(PowerMode::Read(mode)) => f(*mode),
        Ok(PowerMode::Unprepared) => {
            not_known("the panel is not prepared: the driver does not ask it")
        }
        Ok(PowerMode::Unread { rc }) => not_known(&format!("the DSI read returned {rc}")),
        Err(why) => not_known(why),
    };
    let bit = |bit: u8| answered(&|mode| u8::from(mode & bit != 0).to_string());
    vec![
        (
            "fb0_sha256",
            r.fb0.clone().unwrap_or_else(|why| not_known(&why)),
        ),
        (
            "fb0_is_the_frame_sent",
            match (&r.fb0, sent) {
                (Ok(read), Some(sent)) => if read == sent { "yes" } else { "no" }.into(),
                _ => not_known("no hash to compare"),
            },
        ),
        ("fb_blank", r.blank.clone()),
        (
            "crtc_active",
            r.active.map_or_else(
                || not_known("the DRM state does not say"),
                |a| u8::from(a).to_string(),
            ),
        ),
        ("crc_lines", crc(&|c| c.lines.len().to_string())),
        (
            "crc_distinct_values",
            crc(&|c| {
                c.lines
                    .iter()
                    .map(|l| &l.values)
                    .collect::<BTreeSet<_>>()
                    .len()
                    .to_string()
            }),
        ),
        (
            "vsync_per_second",
            while_counting(&|b, a| {
                let seconds = a.uptime - b.uptime;
                if seconds > 0.0 {
                    // whole pulses per second: the two counts are a shell round trip apart from the capture's ends
                    format!("{:.0}", (a.vsync - b.vsync) as f64 / seconds)
                } else {
                    not_known("the uptime did not advance between the two counts")
                }
            }),
        ),
        (
            RAW_VSYNC,
            per_counts(&|b, a| format!("{} in {:.2} s", a.vsync - b.vsync, a.uptime - b.uptime)),
        ),
        (
            "underruns_counted",
            while_counting(&|b, a| (a.underrun - b.underrun).to_string()),
        ),
        (
            "frame_done_timeouts_counted",
            while_counting(&|b, a| (a.frame_done_timeouts - b.frame_done_timeouts).to_string()),
        ),
        ("encoder_mode", per_counts(&|_, a| a.mode.clone())),
        ("dsi_err_worker_lines", r.kernel.dsi_err_worker.to_string()),
        (
            "frame_done_timeout_lines",
            r.kernel.frame_done_timeout.to_string(),
        ),
        (
            "kickoff_timeout_lines",
            r.kernel.kickoff_timeout.to_string(),
        ),
        ("dpu_error_lines", r.kernel.dpu_error.to_string()),
        ("underrun_lines", r.kernel.underrun.to_string()),
        (
            "power_mode_read_failed_lines",
            r.kernel.power_mode_read_failed.to_string(),
        ),
        (
            "panel_not_showing_lines",
            r.kernel.panel_not_showing.to_string(),
        ),
        (
            "panel_prepared",
            match &r.power_mode {
                Ok(PowerMode::Unprepared) => "0".into(),
                Ok(_) => "1".into(),
                Err(why) => not_known(why),
            },
        ),
        (
            "panel_power_mode",
            answered(&|mode| format!("0x{mode:02x}")),
        ),
        ("panel_display_on", bit(DISPLAY_ON)),
        ("panel_sleep_out", bit(SLEEP_OUT)),
    ]
}

/// The readings side by side, a sign a line; a sign whose values are not all equal is marked. It says what was counted, never that light was seen.
pub fn side_by_side(readings: &[Reading], sent: Option<&str>) -> String {
    let all: Vec<Vec<(&str, String)>> = readings.iter().map(|r| signs(r, sent)).collect();
    let mut out = format!(
        "frame_sent_sha256 {}\n",
        sent.map_or_else(|| not_known("no frame was sent"), str::to_string)
    );
    for (i, (name, first)) in all.first().into_iter().flatten().enumerate() {
        let cells: Vec<String> = readings
            .iter()
            .zip(&all)
            .map(|(r, s)| format!("{}={}", r.label, s[i].1))
            .collect();
        // the raw count carries its own seconds, never twice the same: it is shown, not compared
        let differs = *name != RAW_VSYNC && all.iter().any(|s| &s[i].1 != first);
        out += &format!(
            "{name}: {}{}\n",
            cells.join(" | "),
            if differs { "  <- differs" } else { "" }
        );
    }
    out + "These are the pipe's and the panel's own answers as counted; nobody saw light.\n"
}

/// A way to reach the phone's shell: the lab's telnet shell in a run, a fake phone in the rehearsal.
pub type Connect = Rc<dyn Fn() -> Result<Box<dyn Line>, String>>;

impl Line for Box<dyn Line> {
    fn say(&mut self, command: &str, wait: Duration) -> Result<String, String> {
        (**self).say(command, wait)
    }
}

/// What the steps of one run hand each other.
#[derive(Default)]
struct Seen {
    geometry: Option<Geometry>,
    sent: Option<String>,
    /// `Err`: why the DSI output's debugfs files are not known
    pipe: Option<Result<Pipe, String>>,
    readings: Vec<Reading>,
}

/// The glass read: its settings, the lab's folder for what is kept, the way to the phone, and what its steps have seen. Cheap to clone: each step takes its own.
#[derive(Clone)]
pub struct GlassRead {
    s: Rc<Settings>,
    lab: Lab,
    connect: Connect,
    seen: Rc<RefCell<Seen>>,
}

impl GlassRead {
    /// The glass read over the lab's shell of the booted image.
    pub fn new(s: Settings) -> GlassRead {
        let s = Rc::new(s);
        let lab = Lab::new(s.clone());
        let shell = lab.clone();
        GlassRead::build(
            s,
            lab,
            Rc::new(move || Ok(Box::new(shell.shell(10)?) as Box<dyn Line>)),
        )
    }

    /// The glass read over another line (the rehearsal's fake phone).
    pub fn over(s: Settings, connect: Connect) -> GlassRead {
        let s = Rc::new(s);
        let lab = Lab::new(s.clone());
        GlassRead::build(s, lab, connect)
    }

    fn build(s: Rc<Settings>, lab: Lab, connect: Connect) -> GlassRead {
        GlassRead {
            s,
            lab,
            connect,
            seen: Rc::default(),
        }
    }

    /// The seconds one capture lasts (`capture` of the procedure's table).
    fn seconds(&self) -> u64 {
        self.s.window
    }

    /// The still frame is on the glass: the framebuffer console let go, the frame sent and read back equal (the guided touch test's own glass, kept as glass.txt);
    /// then the DSI output's debugfs files are found in the DRM state (kept as drm-state.txt). A state that names none is said, not a failure: the readings
    /// then count what needs no debugfs.
    pub fn the_still_frame_is_sent_and_the_pipe_is_found(&self) -> impl FnOnce() -> Done + 'static {
        let g = self.clone();
        move || {
            let geometry = g.geometry_is_read()?;
            let screen = still_screen();
            let mut glass = FbGlass::new((g.connect)()?, (geometry.width, geometry.height));
            let shown = glass.prepare().and_then(|()| glass.show(&screen));
            g.lab.save("glass.txt", &glass.record.join("\n"))?;
            shown?;
            let (canvas, _) = touch_words::draw(&screen, geometry.width, geometry.height)?;
            let sent = digest_of(&touch_words::frame(&canvas, &geometry)?);
            println!("  the frame sent: sha256 {sent}");
            let states = (g.connect)()?.say(STATE_COMMAND, ANSWER)?;
            g.lab.save("drm-state.txt", &redact(&states))?;
            let pipe = pipe_of(&states);
            match &pipe {
                Ok(p) => println!("  the DSI output: {}/{}, encoders {:?}", p.dri, p.crtc, p.encoders),
                Err(why) => println!("NOT KNOWN YET: {why}: the CRC, the vsync rate and the CRTC's state will not be counted"),
            }
            let mut seen = g.seen.borrow_mut();
            seen.geometry = Some(geometry);
            seen.sent = Some(sent);
            seen.pipe = Some(pipe);
            Ok(())
        }
    }

    fn geometry_is_read(&self) -> Result<Geometry, String> {
        let printed = (self.connect)()?
            .say(touch_words::GEOMETRY_COMMAND, ANSWER)
            .map_err(|e| format!("the framebuffer was not read (/sys/class/graphics/fb0): {e}"))?;
        touch_words::read_geometry(&printed)
    }

    /// One reading, called `label`: the counts, the capture, the counts again, the framebuffer's hash, the blank state, the CRTC's state and the kernel's lines,
    /// each asked alone and kept as the phone printed it (reading-N-LABEL.txt), then said as signs (signs-N-LABEL.txt). It fails only when the phone does not answer.
    pub fn the_glass_is_read(&self, label: &'static str) -> impl FnOnce() -> Done + 'static {
        let g = self.clone();
        move || {
            let (geometry, pipe, sent, n) = {
                let seen = g.seen.borrow();
                (
                    seen.geometry
                        .ok_or("the still frame was not sent before the reading")?,
                    seen.pipe
                        .clone()
                        .ok_or("the pipe was not looked for before the reading")?,
                    seen.sent.clone(),
                    seen.readings.len() + 1,
                )
            };
            let mut line = (g.connect)()?;
            let mut kept = String::new();
            // what the phone printed is kept after every answer: a command that is not answered later loses none of it
            let file = format!("reading-{n}-{label}.txt");
            let mut ask = |command: &str, wait: Duration| -> Result<String, String> {
                let answer = line.say(command, wait);
                kept += &match &answer {
                    Ok(said) => format!("== {command}\n{said}\n"),
                    Err(why) => format!("== {command}\nNOT ANSWERED: {why}\n"),
                };
                g.lab.save(&file, &redact(&kept))?;
                answer
            };
            let seconds = g.seconds();
            let (before, crc, after, active) = match &pipe {
                Ok(p) => {
                    ask(&p.crc_source_command(), ANSWER)?;
                    let before = read_counts(&ask(&p.counts_command(), ANSWER)?);
                    let crc = read_crc(&ask(
                        &p.crc_capture_command(seconds),
                        Duration::from_secs(seconds + 15),
                    )?);
                    let after = read_counts(&ask(&p.counts_command(), ANSWER)?);
                    let active = crtc_active(&ask(STATE_COMMAND, ANSWER)?, p);
                    (before, Ok(crc), after, active)
                }
                Err(why) => (None, Err(why.clone()), None, None),
            };
            let fb0 = read_digest(&ask(&readback_command(&geometry), ANSWER)?);
            let blank = ask(BLANK_READ_COMMAND, ANSWER)?.trim().to_string();
            let kernel = read_kernel_lines(&ask(KERNEL_LINES_COMMAND, Duration::from_secs(20))?);
            let power_mode = match &pipe {
                Ok(p) => panel_power_mode::read(&ask(&panel_power_mode::command(&p.dri), ANSWER)?),
                Err(why) => Err(why.clone()),
            };
            let reading = Reading {
                power_mode,
                label: label.into(),
                seconds,
                fb0,
                blank,
                active,
                crc,
                before,
                after,
                kernel,
            };
            let said: String = signs(&reading, sent.as_deref())
                .iter()
                .map(|(name, value)| format!("{name} {value}\n"))
                .collect();
            g.lab.save(&format!("signs-{n}-{label}.txt"), &said)?;
            for l in said.lines() {
                println!("  {l}");
            }
            g.seen.borrow_mut().readings.push(reading);
            Ok(())
        }
    }

    /// fbdev's blank state is set to `value` (4 blanks, 0 unblanks); what the phone reads back is said. Whether the CRTC went off is the next reading's `crtc_active`.
    pub fn the_blank_state_is_set(&self, value: u8) -> impl FnOnce() -> Done + 'static {
        let g = self.clone();
        move || {
            let said = (g.connect)()?.say(&blank_command(value), ANSWER)?;
            println!(
                "  fb0/blank set to {value}; the phone reads back: {}",
                said.trim()
            );
            Ok(())
        }
    }

    /// The readings side by side, said and kept as readings.txt: a sign a line, the ones that differ marked. Nothing is judged.
    pub fn the_readings_are_set_side_by_side(&self) -> impl FnOnce() -> Done + 'static {
        let g = self.clone();
        move || {
            let seen = g.seen.borrow();
            let said = side_by_side(&seen.readings, seen.sent.as_deref());
            g.lab.save("readings.txt", &said)?;
            for l in said.lines() {
                println!("  {l}");
            }
            Ok(())
        }
    }

    /// The reading called `label` says `value` for the sign `name` (the rehearsal's checks: a fake phone's answer is known beforehand).
    pub fn the_reading_says(
        &self,
        label: &'static str,
        name: &'static str,
        value: &'static str,
    ) -> impl FnOnce() -> Done + 'static {
        let g = self.clone();
        move || {
            let seen = g.seen.borrow();
            let reading = seen
                .readings
                .iter()
                .find(|r| r.label == label)
                .ok_or_else(|| format!("no reading is called {label}"))?;
            let said = signs(reading, seen.sent.as_deref())
                .into_iter()
                .find(|(n, _)| *n == name)
                .map(|(_, v)| v)
                .ok_or_else(|| format!("no sign is called {name}"))?;
            if said == value || (value == NOT_KNOWN && said.starts_with(NOT_KNOWN)) {
                Ok(())
            } else {
                Err(format!("{label}: {name} is {said:?}, expected {value:?}"))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::glass_fake::{self, Phone};
    use crate::settings::Try;

    /// The DRM state the display image printed in run 20261130-195140 (display-panel-series-defconfig, ~/lab-material/walleye/display-smmu-on-20261130-195140/drm-state.txt).
    const STATE: &str =
        include_str!("../fixtures/drm-state-display-defconfig-run-20261130-195140.txt");

    fn states() -> String {
        format!("== /sys/kernel/debug/dri/0/state\n{STATE}")
    }

    fn pipe() -> Pipe {
        pipe_of(&states()).unwrap()
    }

    #[test]
    fn the_captured_state_names_the_dsi_output_s_crtc_and_encoder() {
        assert_eq!(
            pipe(),
            Pipe {
                dri: "/sys/kernel/debug/dri/0".into(),
                crtc: "crtc-0".into(),
                encoders: vec![0],
            }
        );
        assert_eq!(crtc_active(&states(), &pipe()), Some(true));
    }

    #[test]
    fn a_state_whose_dsi_connector_has_no_crtc_names_no_pipe() {
        let unrouted = states().replace("crtc=crtc-0", "crtc=(null)");
        assert!(pipe_of(&unrouted)
            .unwrap_err()
            .contains("no DRM state lists a DSI connector"));
        assert!(pipe_of("== /sys/kernel/debug/dri/*/state\ncat: can't open").is_err());
    }

    #[test]
    fn an_encoder_mask_of_several_bits_names_each_encoder() {
        let two = states().replace("encoder_mask=1", "encoder_mask=5");
        assert_eq!(pipe_of(&two).unwrap().encoders, vec![0, 2]);
    }

    #[test]
    fn an_inactive_crtc_is_read_from_the_state() {
        let off = states().replace("active=1\n        self", "active=0\n        self");
        assert_eq!(crtc_active(&off, &pipe()), Some(false));
        assert_eq!(crtc_active("== elsewhere/state\n", &pipe()), None);
    }

    #[test]
    fn a_crc_line_is_the_kernel_s_own_print() {
        // drm_debugfs_crc.c:330-337: "0x%08x" or "XXXXXXXXXX", then " 0x%08x" per value
        let line = glass_fake::crc_line(Some(0x2a), &[0xdead_beef, 0x1]);
        assert_eq!(line, "0x0000002a 0xdeadbeef 0x00000001");
        let crc = read_crc(&format!(
            "{line}\nXXXXXXXXXX 0x00000007\ncat: read error: Input/output error\n"
        ));
        assert_eq!(
            crc.lines,
            vec![
                CrcLine {
                    frame: Some(0x2a),
                    values: vec![0xdead_beef, 1]
                },
                CrcLine {
                    frame: None,
                    values: vec![7]
                },
            ]
        );
        assert_eq!(crc.said, vec!["cat: read error: Input/output error"]);
    }

    #[test]
    fn a_status_line_is_the_kernel_s_own_print() {
        // dpu_encoder.c:2504-2511: the counts and "mode: %s" run together, no space between
        let line = glass_fake::status_line(1, 123, 0, 2);
        assert_eq!(
            line,
            "intf:1  wb:-1  vsync:     123     underrun:       0    frame_done_cnt:2mode: INTF_MODE_CMD"
        );
        let counts = read_counts(&format!("100.25 399.10\n{line}\n")).unwrap();
        assert_eq!(
            counts,
            Counts {
                uptime: 100.25,
                vsync: 123,
                underrun: 0,
                frame_done_timeouts: 2,
                mode: "INTF_MODE_CMD".into()
            }
        );
    }

    #[test]
    fn a_status_that_is_not_one_gives_no_counts() {
        assert_eq!(
            read_counts("100.25 399.10\ncat: can't open 'x': No such file or directory\n"),
            None
        );
        assert_eq!(read_counts(""), None);
    }

    #[test]
    fn the_kernel_s_error_lines_are_counted_by_what_they_say() {
        // dsi_host.c:1575, dpu_encoder.c:2730 (DPU_ERROR_ENC_RATELIMITED), dpu_encoder_phys_cmd.c:196 (DRM_ERROR)
        // and the panel driver's two lines (panel-samsung-s6e3fa5.c, s6e3fa5_check_power_mode; their text is held to the built module in panel_power_mode's tests)
        let log = "[   12.1] dsi_err_worker: status=4\n[   12.2] [drm:dpu_encoder_frame_done_timeout:2730] [dpu error]enc35 frame done timeout\n[   12.3] [drm:dpu_encoder_phys_cmd_handle_ppdone_timeout] *ERROR* id:35 pp:0 kickoff timeout 0 cnt 1 koff_cnt 1\n[   12.4] panel-samsung-s6e3fa5 c994000.dsi.0: Failed to read the power mode: -110\n[   12.5] panel-samsung-s6e3fa5 c994000.dsi.0: Panel does not show after display on: power mode 0x08\n";
        assert_eq!(
            read_kernel_lines(log),
            KernelLines {
                dsi_err_worker: 1,
                frame_done_timeout: 1,
                kickoff_timeout: 1,
                dpu_error: 1,
                underrun: 0,
                power_mode_read_failed: 1,
                panel_not_showing: 1,
            }
        );
        assert_eq!(read_kernel_lines(""), KernelLines::default());
    }

    #[test]
    fn the_capture_takes_its_seconds_whether_the_read_is_refused_or_not() {
        let command = pipe().crc_capture_command(5);
        assert!(command.contains("crtc-0/crc/data"), "{command}");
        assert!(command.contains("& p=$!; sleep 5; kill $p"), "{command}");
        assert!(command.ends_with("| tr -d '\\000'"), "{command}");
    }

    #[test]
    fn every_command_fits_the_phone_shell_s_line() {
        // the phone shell's line editor keeps 1023 bytes and Shell::run adds about 65 (touch_words.rs, CHUNK)
        let p = pipe();
        for c in [
            STATE_COMMAND.to_string(),
            KERNEL_LINES_COMMAND.to_string(),
            panel_power_mode::command(&p.dri),
            p.crc_source_command(),
            p.crc_capture_command(5),
            p.counts_command(),
            blank_command(4),
        ] {
            assert!(c.len() < 900, "{c}");
        }
    }

    fn read_three(phone: Phone, dir: &std::path::Path) -> (GlassRead, String) {
        let mut s = Settings::stand_in(Try::GlassRead);
        s.out = dir.to_path_buf();
        let g = GlassRead::over(s, phone.connect());
        g.the_still_frame_is_sent_and_the_pipe_is_found()().unwrap();
        g.the_glass_is_read(LIT)().unwrap();
        g.the_blank_state_is_set(4)().unwrap();
        g.the_glass_is_read(BLANKED)().unwrap();
        g.the_blank_state_is_set(0)().unwrap();
        g.the_glass_is_read(LIT_AGAIN)().unwrap();
        g.the_readings_are_set_side_by_side()().unwrap();
        let said = std::fs::read_to_string(dir.join("readings.txt")).unwrap();
        (g, said)
    }

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("glass-read-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn lit_reads_60_a_second_and_blanked_is_not_known_yet_because_the_encoder_does_not_count() {
        let dir = scratch("display-image");
        let (g, said) = read_three(Phone::new(), &dir);
        g.the_reading_says(LIT, "vsync_per_second", "60")().unwrap();
        g.the_reading_says(LIT_AGAIN, "vsync_per_second", "60")().unwrap();
        g.the_reading_says(LIT, "fb0_is_the_frame_sent", "yes")().unwrap();
        g.the_reading_says(LIT, "crc_distinct_values", "1")().unwrap();
        g.the_reading_says(BLANKED, "crtc_active", "0")().unwrap();
        // the counter stood still, and that is shown raw; as the panel's rate, as underruns and as timeouts it is not known yet, never 0
        g.the_reading_says(BLANKED, RAW_VSYNC, "0 in 5.00 s")().unwrap();
        for sign in [
            "vsync_per_second",
            "underruns_counted",
            "frame_done_timeouts_counted",
            "crc_lines",
        ] {
            g.the_reading_says(BLANKED, sign, NOT_KNOWN)().unwrap();
        }
        assert!(
            said.contains("vsync_per_second: lit=60 | blanked=not known yet (the CRTC is off"),
            "{said}"
        );
        let raw = said.lines().find(|l| l.starts_with(RAW_VSYNC)).unwrap();
        assert!(!raw.contains("differs"), "{raw}");
        assert!(said.contains("nobody saw light"), "{said}");
        for kept in [
            "glass.txt",
            "drm-state.txt",
            "reading-1-lit.txt",
            "signs-2-blanked.txt",
            "reading-3-lit-again.txt",
        ] {
            assert!(dir.join(kept).is_file(), "{kept}");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// Lit, the panel's answer is said with its two bits; blanked, the panel is not prepared and is not asked, so its answer is not known yet, never 0.
    #[test]
    fn the_panel_s_power_mode_is_said_lit_and_not_known_yet_when_the_panel_is_not_prepared() {
        let dir = scratch("power-mode");
        let (g, said) = read_three(Phone::new(), &dir);
        for label in [LIT, LIT_AGAIN] {
            g.the_reading_says(label, "panel_prepared", "1")().unwrap();
            g.the_reading_says(label, "panel_power_mode", "0x9c")().unwrap();
            g.the_reading_says(label, "panel_display_on", "1")().unwrap();
            g.the_reading_says(label, "panel_sleep_out", "1")().unwrap();
        }
        g.the_reading_says(BLANKED, "panel_prepared", "0")().unwrap();
        for sign in ["panel_power_mode", "panel_display_on", "panel_sleep_out"] {
            g.the_reading_says(BLANKED, sign, NOT_KNOWN)().unwrap();
        }
        assert!(
            said.contains(
                "panel_power_mode: lit=0x9c | blanked=not known yet (the panel is not prepared"
            ),
            "{said}"
        );
        let kept = std::fs::read_to_string(dir.join("reading-1-lit.txt")).unwrap();
        assert!(
            kept.contains("panel=prepared rc=0 power_mode=0x9c"),
            "{kept}"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// An image before tag /5 has no file: every panel sign is not known yet, with what the phone said, and the reading goes on.
    #[test]
    fn a_kernel_without_the_power_mode_file_says_not_known_yet_and_the_reading_goes_on() {
        let dir = scratch("no-power-mode");
        let (g, said) = read_three(Phone::new().without_power_mode(), &dir);
        for sign in [
            "panel_prepared",
            "panel_power_mode",
            "panel_display_on",
            "panel_sleep_out",
        ] {
            g.the_reading_says(LIT, sign, NOT_KNOWN)().unwrap();
        }
        g.the_reading_says(LIT, "vsync_per_second", "60")().unwrap();
        assert!(said.contains("No such file or directory"), "{said}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_kernel_without_the_crc_files_counts_no_rate_either_since_nothing_held_the_interrupt() {
        let dir = scratch("no-crc");
        let (g, _) = read_three(Phone::new().without_crc(), &dir);
        g.the_reading_says(LIT, "crc_lines", NOT_KNOWN)().unwrap();
        g.the_reading_says(LIT, "vsync_per_second", NOT_KNOWN)().unwrap();
        g.the_reading_says(LIT, RAW_VSYNC, "0 in 5.00 s")().unwrap();
        g.the_reading_says(LIT, "fb0_is_the_frame_sent", "yes")().unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_capture_that_opened_and_gave_no_line_still_counts_the_rate() {
        // the MISR may give no line on a still frame in command mode (not known yet): the open capture holds the interrupt all the same
        let mut reading = Reading {
            power_mode: Ok(PowerMode::Unprepared),
            label: LIT.into(),
            seconds: 5,
            fb0: Err("not read".into()),
            blank: "0".into(),
            active: Some(true),
            crc: Ok(Crc::default()),
            before: read_counts(&format!(
                "10.00 1\n{}\n",
                glass_fake::status_line(1, 100, 0, 0)
            )),
            after: read_counts(&format!(
                "15.02 1\n{}\n",
                glass_fake::status_line(1, 401, 1, 0)
            )),
            kernel: KernelLines::default(),
        };
        let sign = |r: &Reading, name: &str| {
            signs(r, None)
                .into_iter()
                .find(|(n, _)| *n == name)
                .unwrap()
                .1
        };
        assert_eq!(sign(&reading, "vsync_per_second"), "60");
        assert_eq!(sign(&reading, "underruns_counted"), "1");
        assert!(sign(&reading, "crc_lines").starts_with("not known yet (no line in 5 s)"));
        reading.active = None;
        assert!(sign(&reading, "vsync_per_second").starts_with(NOT_KNOWN));
    }

    #[test]
    fn what_the_phone_printed_is_kept_when_a_later_command_is_not_answered() {
        let dir = scratch("hung");
        let mut s = Settings::stand_in(Try::GlassRead);
        s.out = dir.clone();
        let phone = Phone::new();
        let g = GlassRead::over(s, phone.connect());
        g.the_still_frame_is_sent_and_the_pipe_is_found()().unwrap();
        phone.silent_on(KERNEL_LINES_COMMAND);
        assert!(g.the_glass_is_read(LIT)().is_err());
        let kept = std::fs::read_to_string(dir.join("reading-1-lit.txt")).unwrap();
        assert!(
            kept.contains("frame_done_cnt:0mode: INTF_MODE_CMD"),
            "{kept}"
        );
        assert!(kept.contains("NOT ANSWERED"), "{kept}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_phone_without_a_dsi_output_in_its_state_still_gives_the_hash_and_the_kernel_lines() {
        let dir = scratch("no-pipe");
        let (g, said) = read_three(Phone::new().without_state(), &dir);
        g.the_reading_says(LIT, "fb0_is_the_frame_sent", "yes")().unwrap();
        g.the_reading_says(LIT, "vsync_per_second", NOT_KNOWN)().unwrap();
        g.the_reading_says(LIT, "crc_lines", NOT_KNOWN)().unwrap();
        g.the_reading_says(LIT, "dsi_err_worker_lines", "0")().unwrap();
        assert!(!said.contains("vsync_per_second: lit=60"), "{said}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn dsi_error_lines_in_the_log_are_counted_in_every_reading() {
        let dir = scratch("dsi-errors");
        let (g, _) = read_three(
            Phone::new().with_kernel_lines(
                "[   12.1] dsi_err_worker: status=4\n[   12.4] dsi_err_worker: status=4\n",
            ),
            &dir,
        );
        g.the_reading_says(LIT, "dsi_err_worker_lines", "2")().unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_reading_before_the_frame_is_refused() {
        let mut s = Settings::stand_in(Try::GlassRead);
        s.out = scratch("refused");
        let g = GlassRead::over(s, Phone::new().connect());
        assert!(g.the_glass_is_read(LIT)()
            .unwrap_err()
            .contains("the still frame was not sent"));
    }
}
