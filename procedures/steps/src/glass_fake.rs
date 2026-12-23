//! A fake phone for the glass read (item walleye-glass-read-procedure): it answers the commands of `glass_read` as a booted display image would, so the
//! rehearsal and the tests walk the three readings with no phone. Its glass (the framebuffer, the console drivers) is the guided touch test's stand-in.
//!
//! Where its text comes from. The DRM state is text a phone printed (fixtures/drm-state-display-defconfig-run-20261130-195140.txt, the display image's run of
//! 2026-11-30); blanked, its CRTC line reads `active=0`. The CRC and status lines are written by the kernel's own print formats, each named at its function
//! below (research walleye-glass-read-kernel-formats); NO PHONE HAS PRINTED THEM YET, and what the shell says for a refused or missing file is this file's
//! own wording, which nothing reads as a sign. Its vsync counter runs as the kernel's does, read in source, not measured: only while the CRTC is on and
//! an open CRC capture holds the encoder's interrupt (dpu_crtc.c:159-166, dpu_encoder_phys_cmd.c:327-340) - so the fake cannot say what the panel's
//! tearing-effect line does when blanked, and neither can a run. The keeper's run (item walleye-glass-read-known-case) keeps the phone's own text, which
//! then replaces these lines as fixtures.

use crate::glass_read::{Connect, BLANK_READ_COMMAND, KERNEL_LINES_COMMAND, STATE_COMMAND};
use crate::panel_power_mode::{self, PowerMode, ANDROID_SCREEN_ON};
use crate::touch_glass::{stand_in, Line};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

const STATE: &str = include_str!("../fixtures/drm-state-display-defconfig-run-20261130-195140.txt");
/// The panel's refresh rate, the mode line of the captured state (`mode: "1080x1920": 60 ...`).
const RATE: i64 = 60;

/// One CRC line as the kernel prints it: `0x%08x` or `XXXXXXXXXX`, then ` 0x%08x` per value (drm_debugfs_crc.c:330-337).
pub fn crc_line(frame: Option<u32>, values: &[u32]) -> String {
    let frame = frame.map_or_else(|| "XXXXXXXXXX".into(), |f| format!("0x{f:08x}"));
    let values: String = values.iter().map(|v| format!(" 0x{v:08x}")).collect();
    format!("{frame}{values}")
}

/// One status line as DPU prints it for a command-mode encoder with no writeback: `"intf:%d  wb:%d  vsync:%8d     underrun:%8d    frame_done_cnt:%d"`
/// and `"mode: %s\n"` with nothing between (dpu_encoder.c:2504-2511).
pub fn status_line(intf: i32, vsync: i64, underrun: i64, frame_done_timeouts: i64) -> String {
    format!(
        "intf:{intf}  wb:-1  vsync:{vsync:8}     underrun:{underrun:8}    frame_done_cnt:{frame_done_timeouts}mode: INTF_MODE_CMD"
    )
}

struct Inner {
    glass: stand_in::Phone,
    /// a command holding this text is not answered
    silent_on: Option<String>,
    /// fbdev's blank state: 0 or 4
    blank: u8,
    uptime: f64,
    vsync: i64,
    has_crc: bool,
    has_state: bool,
    /// the panel driver has the power_mode file (a kernel from int/walleye/ufs-off-panel-series/v7.3/5 on)
    has_power_mode: bool,
    kernel_lines: String,
}

/// The fake phone; every connection made from it reaches the same one.
#[derive(Clone)]
pub struct Phone(Rc<RefCell<Inner>>);

impl Phone {
    /// A phone as the display image stands after its boot: lit, the framebuffer console bound, a clean log.
    #[allow(clippy::new_without_default)]
    pub fn new() -> Phone {
        Phone(Rc::new(RefCell::new(Inner {
            glass: stand_in::Phone::new(),
            silent_on: None,
            blank: 0,
            uptime: 20.0,
            vsync: 0,
            has_crc: true,
            has_state: true,
            has_power_mode: true,
            kernel_lines: String::new(),
        })))
    }

    /// A kernel whose panel driver has no power_mode file (every image before tag /5).
    pub fn without_power_mode(self) -> Phone {
        self.0.borrow_mut().has_power_mode = false;
        self
    }

    /// A kernel whose CRTC has no CRC files.
    pub fn without_crc(self) -> Phone {
        self.0.borrow_mut().has_crc = false;
        self
    }

    /// A phone whose debugfs lists no DRM state.
    pub fn without_state(self) -> Phone {
        self.0.borrow_mut().has_state = false;
        self
    }

    /// A phone whose kernel log holds these lines of the display's errors.
    pub fn with_kernel_lines(self, lines: &str) -> Phone {
        self.0.borrow_mut().kernel_lines = lines.into();
        self
    }

    /// From now on a command holding `text` is not answered (a hung read).
    pub fn silent_on(&self, text: &str) {
        self.0.borrow_mut().silent_on = Some(text.into());
    }

    /// The way to this phone, as `GlassRead::over` takes it.
    pub fn connect(&self) -> Connect {
        let phone = self.clone();
        Rc::new(move || Ok(Box::new(phone.clone()) as Box<dyn Line>))
    }
}

impl Inner {
    fn lit(&self) -> bool {
        self.blank == 0
    }

    fn state(&self) -> String {
        if !self.has_state {
            return "== /sys/kernel/debug/dri/*/state\ncat: can't open '/sys/kernel/debug/dri/*/state': No such file or directory".into();
        }
        let state = if self.lit() {
            STATE.to_string()
        } else {
            STATE.replace("active=1\n        self", "active=0\n        self")
        };
        format!("== /sys/kernel/debug/dri/0/state\n{state}")
    }

    /// The capture: the seconds pass; only an active CRTC whose capture opened counts the panel's pulses, and it gives a line per frame after the two
    /// the driver skips (dpu_crtc.c:257), each with one value that follows the picture.
    fn capture(&mut self, seconds: i64) -> String {
        let pulses = if self.lit() && self.has_crc {
            RATE * seconds
        } else {
            0
        };
        let first = self.vsync;
        self.vsync += pulses;
        self.uptime += seconds as f64;
        if !self.has_crc {
            return "cat: can't open '/sys/kernel/debug/dri/0/crtc-0/crc/data': No such file or directory".into();
        }
        if !self.lit() {
            // drm_debugfs_crc.c:209-210: an inactive CRTC refuses the open with -EIO
            return "cat: can't open '/sys/kernel/debug/dri/0/crtc-0/crc/data': Input/output error"
                .into();
        }
        let picture = (&mut self.glass)
            .say("dd if=/dev/fb0 | sha256sum", Duration::ZERO)
            .ok()
            .and_then(|digest| u32::from_str_radix(digest.get(..8)?, 16).ok())
            .unwrap_or(0);
        (first + 2..first + pulses)
            .map(|frame| crc_line(Some(frame as u32), &[picture]))
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn answer(&mut self, command: &str) -> Result<String, String> {
        if self
            .silent_on
            .as_deref()
            .is_some_and(|t| command.contains(t))
        {
            return Err(format!("no answer within the wait: {command}"));
        }
        if let Ok(said) = (&mut self.glass).say(command, Duration::ZERO) {
            return Ok(said);
        }
        if command == STATE_COMMAND {
            return Ok(self.state());
        }
        if command == BLANK_READ_COMMAND {
            return Ok(self.blank.to_string());
        }
        if command == KERNEL_LINES_COMMAND {
            return Ok(self.kernel_lines.clone());
        }
        if command.ends_with(panel_power_mode::FILE) {
            // Lit, stock Android's answer with the screen on (the only value a phone has printed for this register). Blanked, DRM has unprepared the panel and
            // the driver does not ask it (read in source, not measured). The shell's words for a missing file are this file's own wording.
            let line = if !self.has_power_mode {
                "cat: can't open '/sys/kernel/debug/dri/0/DSI-*/panel/power_mode': No such file or directory".into()
            } else if self.lit() {
                PowerMode::Read(ANDROID_SCREEN_ON).line()
            } else {
                PowerMode::Unprepared.line()
            };
            // the kernel lists the device twice, by name and by the link dri/0 (drm_debugfs.c): a command over dri/* is answered once for each
            return Ok(if command.contains("dri/*") {
                format!("{line}\n{line}")
            } else {
                line
            });
        }
        if let Some(value) = command.strip_prefix("echo ").and_then(|c| {
            c.strip_suffix(&format!(
                " > /sys/class/graphics/fb0/blank; {BLANK_READ_COMMAND}"
            ))
        }) {
            self.blank = value
                .parse()
                .map_err(|_| format!("not a blank state: {value}"))?;
            return Ok(self.blank.to_string());
        }
        if command.ends_with("/crc/control") {
            return Ok(if self.has_crc {
                String::new()
            } else {
                "sh: can't create /sys/kernel/debug/dri/0/crtc-0/crc/control: nonexistent directory"
                    .into()
            });
        }
        if command.starts_with("cat /proc/uptime; for e in ") {
            return Ok(format!(
                "{:.2} {:.2}\n{}",
                self.uptime,
                self.uptime * 7.0,
                status_line(1, self.vsync, 0, 0)
            ));
        }
        if command.contains("/crc/data") {
            let seconds = command
                .split("sleep ")
                .nth(1)
                .and_then(|rest| rest.split(';').next())
                .and_then(|n| n.trim().parse().ok())
                .ok_or_else(|| format!("the capture names no seconds: {command}"))?;
            return Ok(self.capture(seconds));
        }
        Err(format!("the fake phone does not know: {command}"))
    }
}

impl Line for Phone {
    fn say(&mut self, command: &str, _wait: Duration) -> Result<String, String> {
        self.0.borrow_mut().answer(command)
    }
}
