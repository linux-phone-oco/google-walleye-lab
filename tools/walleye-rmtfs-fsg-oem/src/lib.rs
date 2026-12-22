//! The check that the modem image's rmtfs answers `/boot/modem_fsg_oem_1` and `_2` from the fsg copy.
//!
//! Why (item walleye-modem-image-fsg-oem-timed, decision 2026-12-22-walleye-modem-fsg-oem-and-timed-logs):
//! the Pixel 2's modem asks rmtfs for both names on every boot and was refused - "request for unknown
//! partition", run modem-boot-20261220-160641 - and the Mi 6 port reports the same stop gone once the
//! two names are mapped to fsg (source sagit-mainline-handover-m3). build/modem-tools.nix patches two
//! entries into rmtfs's storage.c (modem-tools-rmtfs-fsg-oem.patch).
//!
//! What is read:
//!  - the built rmtfs, the very file the image packs, holds both names as whole strings;
//!  - rmtfs's patched storage.c, asked through rmtfs-storage-open the way `rmtfs -r -o DIR` is asked on a
//!    modem's open request, opens each name and reads the bytes of DIR/modem_fsg;
//!  - a name the table lacks is refused in rmtfs's own words - a measuring path that opens anything
//!    proves nothing;
//!  - DIR/modem_fsg is the same bytes after the writes rmtfs-storage-open makes: read-only holds.
//!
//! What it does not read: the built rmtfs answering a modem. It binds QRTR port 14, which the kernel
//! gives only with CAP_NET_ADMIN (net/qrtr/af_qrtr.c qrtr_port_assign), so on the lab host it stops at
//! "bind(14): Permission denied"; its own `[RMTFS] open ...` line is the phone run's to show.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const NAME: &str = "walleye-rmtfs-fsg-oem";
/// The two names the modem asks for (run modem-boot-20261220-160641, daemon-logs.txt) and the patch adds.
pub const ASKED: [&str; 2] = ["/boot/modem_fsg_oem_1", "/boot/modem_fsg_oem_2"];
/// The file of the storage folder both are answered from (storage.c's table: `actual` of /boot/modem_fsg).
pub const ANSWERED_FROM: &str = "modem_fsg";
/// A name no rmtfs table holds: the known case of a refusal.
pub const NEVER_IN_THE_TABLE: &str = "/boot/modem_fsg_oem_3";
/// rmtfs's words for a name its table lacks (rmtfs 1.3 storage.c, storage_open).
pub const REFUSAL: &str = "request for unknown partition";

/// What the check is given; each may be missing.
#[derive(Default)]
pub struct Inputs {
    pub rmtfs: Option<PathBuf>,
    pub storage_open: Option<PathBuf>,
    pub storage: Option<PathBuf>,
    pub qemu: Option<PathBuf>,
}

/// What one run of rmtfs-storage-open left.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Opened {
    /// its exit code; none when a signal ended it
    pub code: Option<i32>,
    pub bytes: Vec<u8>,
    pub complaint: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Verdict {
    Pass,
    Fail,
    Skip,
}

/// Read everything and say what was read: `(text, verdict)`.
pub fn check(inputs: &Inputs) -> (String, Verdict) {
    let (rmtfs, storage_open, fsg_file) = match present(inputs) {
        Ok(found) => found,
        Err(missing) => {
            return (
                format!("skip {NAME} host {missing}: not known yet\n"),
                Verdict::Skip,
            )
        }
    };
    let readings = match read_all(rmtfs, storage_open, &fsg_file, inputs) {
        Ok(readings) => readings,
        Err(e) => vec![("the readings".to_string(), false, e)],
    };
    let mut out = String::new();
    for (what, good, read) in &readings {
        let mark = if *good { "ok  " } else { "FAIL" };
        out.push_str(&format!("{mark} {what}: {read}\n"));
    }
    let (word, verdict, detail) = if readings.iter().all(|(_, good, _)| *good) {
        ("pass", Verdict::Pass, "the built rmtfs holds both names, its storage table opens each as modem_fsg, refuses a name it lacks, and left modem_fsg as it was")
    } else {
        ("fail", Verdict::Fail, "rmtfs does not answer both names from the fsg copy read-only, or the check could not tell (the FAIL lines above)")
    };
    out.push_str(&format!("{word} {NAME} host {detail}\n"));
    (out, verdict)
}

/// The inputs that must be on the machine, or the first that is not, in words.
fn present(inputs: &Inputs) -> Result<(&Path, &Path, PathBuf), String> {
    let file = |given: &'_ Option<PathBuf>, what: &str| -> Result<(), String> {
        match given {
            None => Err(format!("no file given for {what}")),
            Some(f) if !f.is_file() => Err(format!("{} is not a file ({what})", f.display())),
            Some(_) => Ok(()),
        }
    };
    if let Some(q) = &inputs.qemu {
        if !q.is_file() {
            return Err(format!("the emulator {} is not a file", q.display()));
        }
    }
    file(&inputs.rmtfs, "rmtfs")?;
    file(&inputs.storage_open, "rmtfs-storage-open")?;
    let storage = inputs.storage.as_deref().ok_or("no storage folder given")?;
    let fsg = storage.join(ANSWERED_FROM);
    if !fsg.is_file() {
        return Err(format!("{} is not a file", fsg.display()));
    }
    Ok((
        inputs.rmtfs.as_deref().expect("seen above"),
        inputs.storage_open.as_deref().expect("seen above"),
        fsg,
    ))
}

/// Every reading in order: `(what, good, what was read)`.
fn read_all(
    rmtfs: &Path,
    storage_open: &Path,
    fsg_file: &Path,
    inputs: &Inputs,
) -> Result<Vec<(String, bool, String)>, String> {
    let read = |f: &Path| fs::read(f).map_err(|e| format!("could not read {}: {e}", f.display()));
    let built = read(rmtfs)?;
    let fsg = read(fsg_file)?;
    let storage = inputs.storage.as_deref().expect("present saw it");
    let ask = |name: &str| {
        open(
            storage_open,
            inputs.qemu.as_deref(),
            storage,
            name,
            fsg.len(),
        )
    };
    let mut readings = Vec::new();
    for name in ASKED {
        let (good, what) = judge_built(&built, name);
        readings.push((format!("the built rmtfs, {name}"), good, what));
    }
    for name in ASKED {
        let (good, what) = judge_opened(&ask(name)?, &fsg);
        readings.push((format!("storage.c asked {name}"), good, what));
    }
    let (good, what) = judge_refused(&ask(NEVER_IN_THE_TABLE)?);
    readings.push((format!("storage.c asked {NEVER_IN_THE_TABLE}"), good, what));
    let (good, what) = judge_untouched(&fsg, &read(fsg_file)?);
    readings.push((format!("{ANSWERED_FROM} after the opens"), good, what));
    Ok(readings)
}

/// Whether the built file holds `name` as a whole string (its bytes with the NUL that ends a C string):
/// `/boot/modem_fsg` alone is not `/boot/modem_fsg_oem_1`.
pub fn judge_built(built: &[u8], name: &str) -> (bool, String) {
    let whole: Vec<u8> = name.bytes().chain([0]).collect();
    if built.windows(whole.len()).any(|w| w == whole) {
        (true, "the name is in the file".into())
    } else {
        (false, "the name is not in the file".into())
    }
}

/// An asked name: opened, and read as the fsg copy is.
pub fn judge_opened(opened: &Opened, fsg: &[u8]) -> (bool, String) {
    let said = said(opened);
    match opened.code {
        Some(0) if opened.bytes == fsg => (
            true,
            format!("opened, its {} bytes are modem_fsg's", fsg.len()),
        ),
        Some(0) => (
            false,
            format!(
                "opened, but its {} bytes are not modem_fsg's {}{said}",
                opened.bytes.len(),
                fsg.len()
            ),
        ),
        Some(1) => (false, format!("refused{said}")),
        other => (
            false,
            format!("rmtfs-storage-open ended with {other:?}{said}"),
        ),
    }
}

/// The name no table holds: refused, in rmtfs's own words, with nothing read.
pub fn judge_refused(opened: &Opened) -> (bool, String) {
    let said = said(opened);
    match opened.code {
        Some(1) if opened.complaint.contains(REFUSAL) && opened.bytes.is_empty() => {
            (true, format!("refused{said}"))
        }
        Some(0) => (
            false,
            "opened: the table is not what answers, so the opens above prove nothing".into(),
        ),
        other => (
            false,
            format!("ended with {other:?}, not rmtfs's refusal{said}"),
        ),
    }
}

/// The fsg copy before and after the opens, each of which ends in a write.
pub fn judge_untouched(before: &[u8], after: &[u8]) -> (bool, String) {
    if before == after {
        (
            true,
            "the same bytes as before: the writes stayed in memory".into(),
        )
    } else {
        (false, "its bytes changed: a write reached the file".into())
    }
}

fn said(opened: &Opened) -> String {
    match opened.complaint.lines().next() {
        Some(line) => format!("; it said: {line}"),
        None => String::new(),
    }
}

/// Run rmtfs-storage-open (under `qemu` when given) for `name` in `storage`, asking for `bytes` bytes.
pub fn open(
    storage_open: &Path,
    qemu: Option<&Path>,
    storage: &Path,
    name: &str,
    bytes: usize,
) -> Result<Opened, String> {
    let mut command = match qemu {
        Some(q) => {
            let mut c = Command::new(q);
            c.arg(storage_open);
            c
        }
        None => Command::new(storage_open),
    };
    let out = command
        .arg(storage)
        .arg(name)
        .arg(bytes.to_string())
        .output()
        .map_err(|e| format!("could not run {}: {e}", storage_open.display()))?;
    Ok(Opened {
        code: out.status.code(),
        bytes: out.stdout,
        complaint: String::from_utf8_lossy(&out.stderr).into_owned(),
    })
}
