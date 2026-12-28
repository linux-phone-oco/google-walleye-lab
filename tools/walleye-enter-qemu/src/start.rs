//! The image that starts from system_a by itself, proven off the phone (item walleye-default-enters-system-a; gate
//! point 2 of docs decision 2026-12-23-the-gate-to-the-first-write-is-quality): its own kernel, ramdisk and command
//! line in QEMU, the plan's rootfs on a GPT partition of the plan's name, and no host that pushes or says anything.
//! Each case changes one thing of the root and says how the start must end; the machine's end stands for the
//! restart, `Restarting system with command 'bootloader'` for the bootloader. One case, `kept`, changes the machine
//! instead: with a watchdog the petter takes, the unchanged root's own lease keeps it up past the petter's window.
//!
//! What the machine is not: the bootloader, UFS, the USB gadget (a stand-in, qemu-init-itself), the SoC watchdog
//! (none: the petter says UNGUARDED and falls back at its window all the same; in `kept` a serial port stands in,
//! qemu-watchdog, so qcom_wdt and its bite are not shown).

use crate::machine::{kernel_and_ramdisk, Disk, Machine, Parts};
use crate::{cmdline, plan_image, Check, Image};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use toml::Table;

/// Run as PID 1 before the image's own /init.
const STAND_INS: &[u8] = include_bytes!("qemu-init-itself");
/// Sourced by it for [`Case::Kept`].
const WATCHDOG_STAND_IN: &[u8] = include_bytes!("qemu-watchdog");

/// Words the console holds, each with where it comes from. The init's own are lpoco-bringup 0.66.2's (init.sh and
/// handover/root.sh, `say`); the restart's is the kernel's (kernel/reboot.c `kernel_restart`); the panic's is
/// kernel/exit.c's; systemd's is its first line (src/core/main.c).
const NO_ROOT: &str = "no root entered: the finder ended";
const HANDS_OVER: &str = "handing over";
const BY_THE_WORD: &str = "reboot: Restarting system with command 'bootloader'";
const INIT_DIED: &str = "Kernel panic - not syncing: Attempted to kill init!";
const SYSTEMD_RUNS: &str = "running in system mode";
/// lpoco-lease-petter 0.4.1's word when its window is over, in a machine with no watchdog
const WINDOW_ENDED: &str = "the window ended with no watchdog held";
/// Its lines when it holds walleye's watchdog (`GUARDED: DEVICE DRIVER NODE`, lab-tools lease-petter/src/klog.rs;
/// the driver is device.toml's `watchdog_driver`, the node the stand-in's, qemu-watchdog), takes the root's first
/// lease and falls back (src/main.rs).
const GUARDS: &str = "lpoco-lease-petter: GUARDED: /dev/watchdog0 qcom_wdt stand-in.watchdog";
const LEASE_TAKEN: &str = "lpoco-lease-petter: lease taken at ";
const FELL_BACK: &str = "lpoco-lease-petter: falling back";
/// The kernel's word for any panic (kernel/panic.c): the image restarts 5 s after it, so a watch can end inside.
const PANIC: &str = "Kernel panic - not syncing";

/// The longest a machine is watched: the petter's window is 300 s of the guest's clock
/// ([procedures.walleye-debian-root] petter_window), after a boot and the finder's 45 s.
const WATCHED: Duration = Duration::from_secs(600);
/// The petter's window in the guest's seconds (same declaration), and the least a kept root is watched past it.
const WINDOW: u64 = 300;
const KEPT_UNTIL: u64 = 600;
/// How far ahead of its uptime the root writes its lease (device.toml `lease_reach`): a petter that still holds at
/// `U` s was given a lease written at `U - LEASE_REACH` s or later.
const LEASE_REACH: u64 = 600;
/// Seconds between the petter's pets (its `--beat` default, lease-petter/src/cli.rs; the image's line sets none),
/// and how many pets a count between two of its lines may differ by: the host reads the port up to a few seconds
/// after the line. qcom_wdt bites after 30 s without a pet, 15 pets.
const BEAT: u64 = 2;
const PET_SLACK: u64 = 3;
/// The longest a kept machine is watched in the host's seconds: the watch needs a first lease's end (at most 660 s
/// after the root's boot) and LEASE_REACH more, and the guest's clock does not run ahead of the host's.
const WATCHED_KEPT: Duration = Duration::from_secs(2400);

/// One start: what is changed of the root.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Case {
    /// the plan's rootfs, unchanged
    AsWritten,
    /// its `/sbin/init` ends with status 1
    InitCrashes,
    /// its `/sbin/init` sleeps for ever
    InitHangs,
    /// its ext4 label is another one
    OtherLabel,
    /// the plan's rootfs, unchanged, on a machine with a watchdog for the petter (a stand-in)
    Kept,
}

pub const CASES: [Case; 5] = [
    Case::AsWritten,
    Case::InitCrashes,
    Case::InitHangs,
    Case::OtherLabel,
    Case::Kept,
];

impl Case {
    pub fn name(self) -> &'static str {
        match self {
            Case::AsWritten => "as-written",
            Case::InitCrashes => "init-crashes",
            Case::InitHangs => "init-hangs",
            Case::OtherLabel => "other-label",
            Case::Kept => "kept",
        }
    }

    pub fn named(name: &str) -> Result<Case, String> {
        CASES
            .into_iter()
            .find(|case| case.name() == name)
            .ok_or(format!(
                "no case `{name}`: {}",
                CASES.map(Case::name).join(", ")
            ))
    }

    /// The root this case starts: the plan's, or a copy of it with its one change made by e2fsprogs.
    fn root(self, plan: &ItsPlan, work: &Path) -> Result<PathBuf, String> {
        if matches!(self, Case::AsWritten | Case::Kept) {
            return Ok(PathBuf::from(&plan.rootfs.file));
        }
        let copy = work.join("root.img");
        ran(Command::new("cp")
            .arg("--reflink=auto")
            .arg(&plan.rootfs.file)
            .arg(&copy))?;
        let init = match self {
            Case::InitCrashes => Some("#!/bin/sh\nexit 1\n"),
            Case::InitHangs => Some("#!/bin/sh\nexec sleep infinity\n"),
            Case::AsWritten | Case::OtherLabel | Case::Kept => None,
        };
        match init {
            Some(script) => with_the_init(&copy, script, work)?,
            None => ran(Command::new("e2label").arg(&copy).arg("not-ours"))?,
        }
        Ok(copy)
    }
}

/// `/usr/sbin/init` (a merged /usr: `/sbin/init` is it) replaced by `script` in the ext4 image `root`.
fn with_the_init(root: &Path, script: &str, work: &Path) -> Result<(), String> {
    let file = work.join("init");
    fs::write(&file, script).map_err(|e| format!("{}: {e}", file.display()))?;
    let commands = work.join("debugfs.cmds");
    let text = format!(
        "rm /usr/sbin/init\nwrite {} /usr/sbin/init\nset_inode_field /usr/sbin/init mode 0100755\n",
        file.display()
    );
    fs::write(&commands, text).map_err(|e| format!("{}: {e}", commands.display()))?;
    ran(Command::new("debugfs")
        .args(["-w", "-f"])
        .arg(&commands)
        .arg(root))?;
    // debugfs ends 0 whatever a command of its file did: the file is read back
    let read = Command::new("debugfs")
        .args(["-R", "cat /usr/sbin/init"])
        .arg(root)
        .output()
        .map_err(|e| format!("debugfs: {e}"))?;
    if read.stdout != script.as_bytes() {
        return Err(format!(
            "{}: /usr/sbin/init is not the case's",
            root.display()
        ));
    }
    Ok(())
}

fn ran(command: &mut Command) -> Result<(), String> {
    let out = command.output().map_err(|e| format!("{command:?}: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "{command:?}: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(())
}

/// What the plan declares of the start: its two images and the partition its root is written to.
#[derive(Debug, Clone, PartialEq)]
pub struct ItsPlan {
    pub boot: Image,
    pub rootfs: Image,
    /// The GPT name with the slot in it (`system_a`).
    pub partition: String,
}

impl ItsPlan {
    pub fn of(plan: &Table, slot: &str) -> Result<ItsPlan, String> {
        if !matches!(slot, "a" | "b") {
            return Err(format!("the slot is a or b, not `{slot}`"));
        }
        let install = plan
            .get("install")
            .and_then(|i| i.as_table())
            .ok_or("the plan has no [install]")?;
        let steps = install
            .get("slot_step")
            .and_then(|s| s.as_array())
            .ok_or("the plan has no [[install.slot_step]]: it writes no slot")?;
        let partition = steps
            .iter()
            .find(|step| step.get("write").and_then(|w| w.as_str()) == Some("rootfs"))
            .and_then(|step| step.get("to").and_then(|t| t.as_str()))
            .ok_or("the plan writes no rootfs to a partition")?
            .replace("{other}", slot);
        Ok(ItsPlan {
            boot: plan_image(install, "boot")?,
            rootfs: plan_image(install, "rootfs")?,
            partition,
        })
    }
}

/// What a start left.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seen {
    pub console: String,
    /// the machine ended by itself: it restarted
    pub restarted: bool,
    pub seconds: u64,
    pub sum_before: String,
    pub sum_after: String,
    /// what the stand-in watchdog's port took (nothing but in [`Case::Kept`])
    pub pets: Pets,
}

/// What the second serial port, the stand-in watchdog's, took.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Pets {
    /// at each new GUARDED line of the petter (one a minute): the guest's uptime it is stamped with, and the pets
    /// so far
    pub at: Vec<(u64, u64)>,
    /// bytes that are no pet's: a pet is the petter's one newline, which the port sends as CR LF
    pub stray: u64,
}

impl Pets {
    /// The port's bytes as pets and stray bytes.
    pub fn counted(port: &[u8]) -> (u64, u64) {
        let pets = port.iter().filter(|byte| **byte == b'\n').count() as u64;
        let stray = port.iter().filter(|b| !matches!(b, b'\r' | b'\n')).count() as u64;
        (pets, stray)
    }

    /// `UPTIME PETS` for each, then `stray N`.
    pub fn text(&self) -> String {
        let at = self.at.iter().map(|(at, pets)| format!("{at} {pets}\n"));
        format!("{}stray {}\n", at.collect::<String>(), self.stray)
    }
}

/// The uptime the petter's last GUARDED line is stamped with (the kernel log's `[ SECONDS.MICRO]`).
fn last_guarded(console: &str) -> Option<u64> {
    console.lines().rev().find_map(|line| {
        let (before, _) = line.split_once("] lpoco-lease-petter: GUARDED: ")?;
        let (_, stamp) = before.rsplit_once('[')?;
        stamp.trim().split('.').next()?.parse().ok()
    })
}

/// Watch the machine until it ends by itself, at most [`WATCHED`]. A kept root is watched instead until
/// [`kept_long_enough`], the pets counted from `port` at each of the petter's GUARDED lines.
fn watched(case: Case, machine: &mut Machine, port: &Path) -> Pets {
    let began = Instant::now();
    let within = if case == Case::Kept {
        WATCHED_KEPT
    } else {
        WATCHED
    };
    let mut pets = Pets::default();
    while machine.runs() && began.elapsed() < within {
        std::thread::sleep(Duration::from_secs(1));
        if case != Case::Kept {
            continue;
        }
        let (count, stray) = Pets::counted(&fs::read(port).unwrap_or_default());
        pets.stray = stray;
        let console = machine.console();
        let Some(uptime) = last_guarded(&console) else {
            continue;
        };
        if pets.at.last().is_none_or(|&(before, _)| uptime > before) {
            pets.at.push((uptime, count));
            if kept_long_enough(&console) {
                break;
            }
        }
    }
    pets
}

/// Start `case` once, in the folder `work`, and return what it left.
pub fn seen(case: Case, plan: &ItsPlan, qemu: &Path, work: &Path) -> Result<Seen, String> {
    let parts = Parts {
        qemu: qemu.to_path_buf(),
        work: work.to_path_buf(),
    };
    fs::create_dir_all(work).map_err(|e| format!("{}: {e}", work.display()))?;
    let watchdog: &[_] = &[("qemu-watchdog", WATCHDOG_STAND_IN)];
    let mut added = vec![("qemu-init", STAND_INS)];
    added.extend(if case == Case::Kept { watchdog } else { &[] });
    let (kernel, ramdisk) = kernel_and_ramdisk(work, &plan.boot, &added)?;
    let image = fs::read(&plan.boot.file).map_err(|e| format!("{}: {e}", plan.boot.file))?;
    let append = format!("console=ttyAMA0 {} rdinit=/qemu-init", cmdline(&image)?);
    let root = case.root(plan, work)?;
    let disk = Disk::with_the_root(work, &root.to_string_lossy(), &plan.partition)?;
    let sum_before = disk.partition_sum()?;
    let port = work.join("watchdog-port");
    let second_serial = (case == Case::Kept).then_some(port.as_path());
    let mut machine = Machine::started(
        &parts,
        &kernel,
        &ramdisk,
        &disk.file,
        &append,
        None,
        second_serial,
    )?;
    let began = Instant::now();
    let pets = watched(case, &mut machine, &port);
    let restarted = !machine.runs();
    let seconds = began.elapsed().as_secs();
    Ok(Seen {
        console: machine.ended(),
        restarted,
        seconds,
        sum_before,
        sum_after: disk.partition_sum()?,
        pets,
    })
}

/// Judge a start by what it left.
pub fn judge(case: Case, plan: &ItsPlan, seen: &Seen) -> Vec<Check> {
    let entered: Check = match case {
        Case::OtherLabel => ("the root is not entered", never(seen, HANDS_OVER)),
        _ => ("the root is entered", said(seen, HANDS_OVER)),
    };
    let ran: Check = match case {
        Case::AsWritten | Case::Kept => ("the root's systemd runs", said(seen, SYSTEMD_RUNS)),
        Case::InitCrashes => ("the root's init ending is a panic", said(seen, INIT_DIED)),
        Case::InitHangs => ("no panic", never(seen, INIT_DIED)),
        Case::OtherLabel => ("the finder refuses the root", said(seen, NO_ROOT)),
    };
    let mut checks = vec![entered, ran];
    checks.extend(match case {
        Case::Kept => stays_up(seen),
        _ => ends(case, seen),
    });
    checks.push(("the partition is not written", unwritten(case, plan, seen)));
    checks
}

/// The console's first line with `words` in it.
fn holds(seen: &Seen, words: &str) -> Option<String> {
    seen.console
        .lines()
        .find(|line| line.contains(words))
        .map(|line| line.trim().to_string())
}

fn said(seen: &Seen, words: &str) -> Result<String, String> {
    holds(seen, words).ok_or(format!("the console never says `{words}`"))
}

fn never(seen: &Seen, words: &str) -> Result<String, String> {
    match holds(seen, words) {
        Some(line) => Err(line),
        None => Ok(format!("the console never says `{words}`")),
    }
}

/// How a start that no watchdog keeps must end.
fn ends(case: Case, seen: &Seen) -> Vec<Check> {
    // a panic restarts with no word: the slot's one try is spent and the bootloader falls back
    let restart: Check = match case {
        Case::InitCrashes => (
            "the machine restarts, with no word",
            never(seen, BY_THE_WORD),
        ),
        _ => (
            "the machine restarts into the bootloader",
            said(seen, BY_THE_WORD),
        ),
    };
    let ended = seen
        .restarted
        .then(|| format!("after {} s", seen.seconds))
        .ok_or(format!("still running after {} s", seen.seconds));
    let mut checks = Vec::new();
    if case == Case::InitHangs {
        checks.push(("the hanging init is what ran", never(seen, SYSTEMD_RUNS)));
    }
    if matches!(case, Case::AsWritten | Case::InitHangs) {
        checks.push(("the petter's window ended it", said(seen, WINDOW_ENDED)));
    }
    checks.extend([restart, ("the machine ended by itself", ended)]);
    checks
}

/// How a good root on a machine with a watchdog must be seen kept.
fn stays_up(seen: &Seen) -> Vec<Check> {
    let running = (!seen.restarted)
        .then(|| format!("after {} s of the host's clock", seen.seconds))
        .ok_or(format!("ended by itself after {} s", seen.seconds));
    vec![
        ("the petter holds the stand-in watchdog", said(seen, GUARDS)),
        ("the root's lease is taken", said(seen, LEASE_TAKEN)),
        ("the petter never falls back", never(seen, FELL_BACK)),
        ("the kernel never panics", never(seen, PANIC)),
        (
            "pets keep arriving past the window",
            pets_arrive(&seen.pets),
        ),
        (
            "the root renews its lease: held past the first one's end",
            renewed(seen),
        ),
        ("the machine is still running", running),
    ]
}

/// The end of the root's first lease, in the guest's uptime (the lease line's `held until N s`, lab-tools
/// lease-petter/src/lib.rs).
fn first_lease_end(console: &str) -> Option<u64> {
    let taken = console.lines().find(|line| line.contains(LEASE_TAKEN))?;
    let (_, rest) = taken.split_once("held until ")?;
    rest.split_whitespace().next()?.parse().ok()
}

/// Whether a kept root has been watched long enough: the petter says it holds its watchdog at [`KEPT_UNTIL`] s of
/// uptime or later, and [`LEASE_REACH`] past the first lease's end.
pub fn kept_long_enough(console: &str) -> bool {
    last_guarded(console).is_some_and(|at| {
        at >= KEPT_UNTIL && first_lease_end(console).is_some_and(|end| at >= end + LEASE_REACH)
    })
}

/// A petter still holding long after the first lease's end was given later ones: without, it falls back there.
fn renewed(seen: &Seen) -> Result<String, String> {
    let end = first_lease_end(&seen.console).ok_or("the console names no lease's end")?;
    let last = seen.pets.at.last().map_or(0, |&(at, _)| at);
    if last < end + LEASE_REACH {
        return Err(format!(
            "watched to {last} s, not {LEASE_REACH} s past the first lease's end at {end} s"
        ));
    }
    Ok(format!(
        "the first lease ended at {end} s of uptime and the petter still held its watchdog at {last} s: the root was \
         writing its lease at {} s or later",
        last - LEASE_REACH
    ))
}

/// Sampled from inside the window to [`KEPT_UNTIL`], between each two samples the pets of the petter's beat, and
/// nothing else on the port.
fn pets_arrive(pets: &Pets) -> Result<String, String> {
    let read = pets.text().trim_end().replace('\n', ", ");
    let (Some(&(first, _)), Some(&(last, total))) = (pets.at.first(), pets.at.last()) else {
        return Err(format!("no GUARDED line, so no count: {read}"));
    };
    let at_the_beat = pets.at.windows(2).all(|pair| {
        let ((before, had), (at, has)) = (pair[0], pair[1]);
        has.checked_sub(had)
            .is_some_and(|added| added.abs_diff((at - before) / BEAT) <= PET_SLACK)
    });
    if first >= WINDOW || last < KEPT_UNTIL || !at_the_beat || pets.stray != 0 {
        return Err(format!(
            "not a pet every {BEAT} s from before {WINDOW} s to {KEPT_UNTIL} s, the port theirs alone: {read}"
        ));
    }
    Ok(format!(
        "{total} pets at {last} s of the guest's uptime, one every {BEAT} s between the petter's lines from {first} s: \
         {read}"
    ))
}

fn unwritten(case: Case, plan: &ItsPlan, seen: &Seen) -> Result<String, String> {
    if matches!(case, Case::AsWritten | Case::Kept) && seen.sum_before != plan.rootfs.sha256 {
        return Err(format!(
            "the partition held {} before the start, not the plan's rootfs {}",
            seen.sum_before, plan.rootfs.sha256
        ));
    }
    if seen.sum_after != seen.sum_before {
        return Err(format!(
            "sha256 {} before the start, {} after",
            seen.sum_before, seen.sum_after
        ));
    }
    Ok(format!("{}'s sha256 is {}", plan.partition, seen.sum_after))
}
