//! The reading off the phone's files, under a root (`/` on the phone, a folder in the tests). Nothing is judged here.
//!
//! The way is the attended glass read's, proven in runs 52 and 53: the CRC source `auto`, the CRTC's `crc/data` held
//! open for the window (only a vblank user keeps an idle encoder's tearing-effect interrupt on, dpu_crtc.c:159-166),
//! and the encoder's counts before and after it. The CRC lines are drained and not kept: an undrained buffer logs a
//! DRM error (drm_debugfs_crc.c, "Overflow of CRC buffer").

use crate::counts::{read_counts, Counts};
use crate::drm::{self, Pipe};
use crate::power_mode::{self, PowerMode};
use std::fs::{self, File};
use std::io::{ErrorKind, Read};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// What was read of a lit display; each part is a number or why it was not read.
#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    /// the refresh rate of the CRTC's mode
    pub refresh: Result<u32, String>,
    /// the counts before and after the window the CRC file was held open
    pub window: Result<(Counts, Counts), String>,
    /// the counts as they stand, window or not
    pub now: Result<Counts, String>,
    pub power_mode: Result<PowerMode, String>,
}

/// The display as found: read while lit, or why it was not read.
#[derive(Debug, Clone, PartialEq)]
pub enum Display {
    NotRead(String),
    Lit(Reading),
}

fn text(path: impl AsRef<Path>) -> Result<String, String> {
    let path = path.as_ref();
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// Every DRM device's state, each led by `== PATH`, the numbered folders first (the kernel lists a device twice, by
/// its minor's number and by a link of its name).
fn states(dri: &Path) -> Result<String, String> {
    let mut devices: Vec<PathBuf> = fs::read_dir(dri)
        .map_err(|e| format!("no debugfs to read: {}: {e}", dri.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    devices.sort();
    Ok(devices
        .iter()
        .filter_map(|d| {
            let path = d.join("state");
            let state = fs::read_to_string(&path).ok()?;
            Some(format!("== {}\n{state}\n", path.display()))
        })
        .collect())
}

/// Whether the DSI output's CRTC is on in `states`, or why it is not read.
fn lit(states: &str, pipe: &Pipe) -> Result<(), String> {
    match drm::crtc_active(states, pipe) {
        Some(true) => Ok(()),
        Some(false) => Err("the display is not lit: its CRTC is off".into()),
        None => Err("the DRM state does not say whether the CRTC is on".into()),
    }
}

fn counts(root: &Path, pipe: &Pipe) -> Result<Counts, String> {
    let mut printed = text(root.join("proc/uptime"))?;
    for encoder in &pipe.encoders {
        let status = text(format!("{}/encoder-{encoder}/status", pipe.dri))?;
        printed = format!("{}\n{}", printed.trim_end(), status.trim_end());
    }
    read_counts(&printed).ok_or_else(|| "the encoder's status was not read as counts".into())
}

/// Sets the CRC source to `auto` and opens the CRTC's `crc/data`: while it is open the encoder counts.
fn hold_the_crc(pipe: &Pipe) -> Result<File, String> {
    let crc = format!("{}/{}/crc", pipe.dri, pipe.crtc);
    // refused while another reader holds the file; the open below says so
    let _ = fs::write(format!("{crc}/control"), "auto\n");
    File::options()
        .read(true)
        .custom_flags(libc::O_NONBLOCK)
        .open(format!("{crc}/data"))
        .map_err(|e| {
            format!("{crc}/data was not opened, so nothing held the encoder counting: {e}")
        })
}

/// Reads and drops the CRC lines for `window`.
pub fn drain(crc: &mut File, window: Duration) {
    let end = Instant::now() + window;
    let mut lines = [0u8; 4096];
    while Instant::now() < end {
        match crc.read(&mut lines) {
            Ok(n) if n > 0 => {}
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            _ => std::thread::sleep(Duration::from_millis(50)),
        }
    }
}

/// The DSI output's reading under `root`; `wait` spends the window on the held CRC file.
pub fn read(root: &Path, wait: impl FnOnce(&mut File)) -> Display {
    let dri = root.join("sys/kernel/debug/dri");
    let found = states(&dri).and_then(|states| {
        let pipe = drm::pipe_of(&states)?;
        lit(&states, &pipe)?;
        Ok((states, pipe))
    });
    let (states_before, pipe) = match found {
        Ok(found) => found,
        Err(why) => return Display::NotRead(why),
    };
    let window = hold_the_crc(&pipe).and_then(|mut crc| {
        let before = counts(root, &pipe)?;
        wait(&mut crc);
        Ok((before, counts(root, &pipe)?))
    });
    let now = counts(root, &pipe);
    let power_mode = text(format!("{}/{}/panel/power_mode", pipe.dri, pipe.connector))
        .and_then(|said| power_mode::read(&said));
    // asked last: a display that went dark during the read counted only part of the window, and a panel on its way off
    // may answer so - neither says anything of a lit panel
    let still_lit = states(&dri)
        .and_then(|s| lit(&s, &pipe))
        .map_err(|why| format!("the display went dark during the read ({why})"));
    Display::Lit(Reading {
        refresh: drm::refresh(&states_before, &pipe)
            .ok_or_else(|| "the DRM state names no refresh rate for the mode".into()),
        window: still_lit.clone().and(window),
        now,
        power_mode: still_lit.and(power_mode),
    })
}
