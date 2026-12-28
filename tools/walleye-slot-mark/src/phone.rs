//! What the program asks of the phone's own programs: systemctl, systemd-run, blockdev, sync and qbootctl.

use crate::walleye::{DISKS, MARKED, MARKED_DISK, NOT_PLANNED, TIMER_SECONDS, TIMER_UNIT};
use std::path::Path;
use std::process::{Command, Stdio};

/// How a program ended: its exit status (none where a signal ended it) and what it printed.
pub struct Ran {
    pub code: Option<i32>,
    pub out: String,
    pub err: String,
}

impl Ran {
    pub fn ok(&self) -> bool {
        self.code == Some(0)
    }
    pub fn ended(&self) -> String {
        match self.code {
            Some(c) => format!("exit {c}"),
            None => "ended by a signal".into(),
        }
    }
}

fn run(program: impl AsRef<Path>, args: &[&str]) -> Result<Ran, String> {
    let program = program.as_ref();
    let out = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("{} cannot be run: {e}", program.display()))?;
    Ok(Ran {
        code: out.status.code(),
        out: String::from_utf8_lossy(&out.stdout).into_owned(),
        err: String::from_utf8_lossy(&out.stderr).into_owned(),
    })
}

fn run_ok(program: &str, args: &[&str]) -> Result<Ran, String> {
    let ran = run(program, args)?;
    if ran.ok() {
        Ok(ran)
    } else {
        Err(format!(
            "{program} {}: {}: {}",
            args.join(" "),
            ran.ended(),
            ran.err.trim()
        ))
    }
}

/// `blockdev --getro` says 0: the mark could be written.
pub fn writable(disk: &Path) -> Result<(), String> {
    let path = disk.to_string_lossy();
    let ran = run_ok("blockdev", &["--getro", &path])?;
    match ran.out.trim() {
        "0" => Ok(()),
        other => Err(format!(
            "{path} is read-only (blockdev --getro says {other:?})"
        )),
    }
}

/// `sync`, then `blockdev --flushbufs` of each disk: the next read comes from the flash, not from the kernel's cache.
pub fn settle(disks: &Path) -> Result<(), String> {
    run_ok("sync", &[])?;
    for disk in DISKS {
        let node = disks.join(format!("sd{disk}"));
        run_ok("blockdev", &["--flushbufs", &node.to_string_lossy()])?;
    }
    Ok(())
}

fn timer() -> String {
    format!("{TIMER_UNIT}.timer")
}

/// What `systemctl is-active` says of the way-out timer.
pub fn timer_state() -> Result<String, String> {
    Ok(run("systemctl", &["is-active", &timer()])?
        .out
        .trim()
        .into())
}

/// The way-out timer stopped, and seen to be: `inactive`, and no other answer.
pub fn stop_timer() -> Result<(), String> {
    run_ok("systemctl", &["stop", &timer()])?;
    match timer_state()?.as_str() {
        "inactive" => Ok(()),
        state => Err(format!(
            "{} reads {state:?} after its stop, not inactive",
            timer()
        )),
    }
}

/// qbootctl writes through `<disks>/disk/by-partlabel`, not through the disks read here: each name it writes must lead
/// to a partition of the marked disk, whose tables are the ones judged, and no other pair of its list may be there.
pub fn named_on_the_marked_disk(disks: &Path) -> Result<(), Vec<String>> {
    let labels = disks.join("disk/by-partlabel");
    let disks =
        std::fs::canonicalize(disks).map_err(|e| vec![format!("{}: {e}", disks.display())])?;
    let marked = format!("sd{MARKED_DISK}");
    let on_the_marked_disk = |name: &str| {
        std::fs::canonicalize(labels.join(name)).is_ok_and(|node| {
            node.parent() == Some(disks.as_path())
                && node
                    .file_name()
                    .and_then(|n| n.to_str())
                    .and_then(|n| n.strip_prefix(&marked))
                    .is_some_and(|part| {
                        !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit())
                    })
        })
    };
    let mut reasons: Vec<String> = MARKED
        .iter()
        .flat_map(|stem| [format!("{stem}_a"), format!("{stem}_b")])
        .filter(|name| !on_the_marked_disk(name))
        .map(|name| {
            format!(
                "{} does not lead to a partition of {marked}",
                labels.join(name).display()
            )
        })
        .collect();
    reasons.extend(
        NOT_PLANNED
            .iter()
            .filter(|stem| {
                ["a", "b"]
                    .iter()
                    .all(|slot| labels.join(format!("{stem}_{slot}")).exists())
            })
            .map(|stem| {
                format!("by-partlabel has {stem}_a and {stem}_b: qbootctl -m would write them")
            }),
    );
    if reasons.is_empty() {
        Ok(())
    } else {
        Err(reasons)
    }
}

/// The way-out timer set anew, as the plan sets it.
pub fn set_timer() -> Result<(), String> {
    let on = format!("--on-active={TIMER_SECONDS}");
    let unit = format!("--unit={TIMER_UNIT}");
    run_ok("systemd-run", &[&on, &unit, "systemctl", "reboot"])?;
    match timer_state()?.as_str() {
        "active" => Ok(()),
        state => Err(format!("{} reads {state:?} after it was set", timer())),
    }
}

/// Slot a as bare `qbootctl` says it.
#[derive(Debug, PartialEq, Eq)]
pub struct SlotA {
    pub active: bool,
    pub successful: bool,
    pub bootable: bool,
}

/// The `SLOT _a:` block of qbootctl 0.2.2's dump (qbootctl.c `dump_info`).
pub fn parse_slot_a(dump: &str) -> Result<SlotA, String> {
    let mut block = dump
        .lines()
        .skip_while(|l| l.trim() != "SLOT _a:")
        .skip(1)
        .take_while(|l| l.starts_with(char::is_whitespace));
    let said: Vec<(&str, &str)> = block
        .by_ref()
        .filter_map(|l| l.split_once(':'))
        .map(|(k, v)| (k.trim(), v.trim()))
        .collect();
    let flag = |name: &str| match said.iter().find(|(k, _)| *k == name) {
        Some((_, "1")) => Ok(true),
        Some((_, "0")) => Ok(false),
        other => Err(format!("qbootctl says no {name} of slot a: {other:?}")),
    };
    Ok(SlotA {
        active: flag("Active")?,
        successful: flag("Successful")?,
        bootable: flag("Bootable")?,
    })
}

/// Bare `qbootctl`: a read.
pub fn slot_a(qbootctl: &Path) -> Result<SlotA, String> {
    let ran = run(qbootctl, &[])?;
    if !ran.ok() {
        return Err(format!("qbootctl: {}: {}", ran.ended(), ran.err.trim()));
    }
    parse_slot_a(&ran.out)
}

/// `qbootctl -m a`: the one write.
pub fn mark_a(qbootctl: &Path) -> Result<Ran, String> {
    run(qbootctl, &["-m", "a"])
}

#[cfg(test)]
mod tests {
    use super::{parse_slot_a, SlotA};

    /// The bare `qbootctl` of walleye's proven/9 root (research walleye-bootimage/2026-12-28-debian-6-run-78,
    /// b-qbootctl.txt).
    const RUN78: &str = "Current slot: _b\nSLOT _a:\n\tActive      : 0\n\tSuccessful  : 0\n\tBootable    : 0\nSLOT _b:\n\tActive      : 1\n\tSuccessful  : 1\n\tBootable    : 1\n";

    #[test]
    fn slot_a_is_read_from_qbootctls_own_block() {
        assert_eq!(
            parse_slot_a(RUN78),
            Ok(SlotA {
                active: false,
                successful: false,
                bootable: false
            })
        );
    }

    #[test]
    fn a_dump_without_slot_a_is_an_error() {
        assert!(parse_slot_a("").is_err());
        assert!(parse_slot_a("SLOT _b:\n\tActive      : 1\n").is_err());
    }
}
