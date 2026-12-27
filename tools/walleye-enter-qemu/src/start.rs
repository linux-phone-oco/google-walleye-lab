//! The image that starts from system_a by itself, proven off the phone (item walleye-default-enters-system-a; gate
//! point 2 of docs decision 2026-12-23-the-gate-to-the-first-write-is-quality): its own kernel, ramdisk and command
//! line in QEMU, the plan's rootfs on a GPT partition of the plan's name, and no host that pushes or says anything.
//! Each case changes one thing of the root and says how the start must end; the machine's end stands for the
//! restart, `Restarting system with command 'bootloader'` for the bootloader.
//!
//! What the machine is not: the bootloader, UFS, the USB gadget (a stand-in, qemu-init-itself), the watchdog (none:
//! the petter says UNGUARDED and falls back at its window all the same), and no root with `up`.

use crate::machine::{kernel_and_ramdisk, Disk, Machine, Parts};
use crate::{cmdline, plan_image, Check, Image};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use toml::Table;

/// Run as PID 1 before the image's own /init.
const STAND_INS: &[u8] = include_bytes!("qemu-init-itself");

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

/// The longest a machine is watched: the petter's window is 300 s of the guest's clock
/// ([procedures.walleye-debian-root] self_start_window), after a boot and the finder's 45 s.
const WATCHED: Duration = Duration::from_secs(600);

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
}

pub const CASES: [Case; 4] = [
    Case::AsWritten,
    Case::InitCrashes,
    Case::InitHangs,
    Case::OtherLabel,
];

impl Case {
    pub fn name(self) -> &'static str {
        match self {
            Case::AsWritten => "as-written",
            Case::InitCrashes => "init-crashes",
            Case::InitHangs => "init-hangs",
            Case::OtherLabel => "other-label",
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
        if self == Case::AsWritten {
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
            Case::AsWritten | Case::OtherLabel => None,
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
}

/// Start `case` once, in the folder `work`, and return what it left.
pub fn seen(case: Case, plan: &ItsPlan, qemu: &Path, work: &Path) -> Result<Seen, String> {
    let parts = Parts {
        qemu: qemu.to_path_buf(),
        work: work.to_path_buf(),
    };
    fs::create_dir_all(work).map_err(|e| format!("{}: {e}", work.display()))?;
    let (kernel, ramdisk) = kernel_and_ramdisk(work, &plan.boot, STAND_INS)?;
    let image = fs::read(&plan.boot.file).map_err(|e| format!("{}: {e}", plan.boot.file))?;
    let append = format!("console=ttyAMA0 {} rdinit=/qemu-init", cmdline(&image)?);
    let root = case.root(plan, work)?;
    let disk = Disk::with_the_root(work, &root.to_string_lossy(), &plan.partition)?;
    let sum_before = disk.partition_sum()?;
    let mut machine = Machine::started(&parts, &kernel, &ramdisk, &disk.file, &append, None)?;
    let began = Instant::now();
    while machine.runs() && began.elapsed() < WATCHED {
        std::thread::sleep(Duration::from_secs(1));
    }
    let restarted = !machine.runs();
    let seconds = began.elapsed().as_secs();
    Ok(Seen {
        console: machine.ended(),
        restarted,
        seconds,
        sum_before,
        sum_after: disk.partition_sum()?,
    })
}

/// Judge a start by what it left.
pub fn judge(case: Case, plan: &ItsPlan, seen: &Seen) -> Vec<Check> {
    let holds = |words: &str| {
        seen.console
            .lines()
            .find(|line| line.contains(words))
            .map(|line| line.trim().to_string())
    };
    let said = |words: &str| holds(words).ok_or(format!("the console never says `{words}`"));
    let never = |words: &str| match holds(words) {
        Some(line) => Err(line),
        None => Ok(format!("the console never says `{words}`")),
    };
    let entered: Check = match case {
        Case::OtherLabel => ("the root is not entered", never(HANDS_OVER)),
        _ => ("the root is entered", said(HANDS_OVER)),
    };
    let ran: Check = match case {
        Case::AsWritten => ("the root's systemd runs", said(SYSTEMD_RUNS)),
        Case::InitCrashes => ("the root's init ending is a panic", said(INIT_DIED)),
        Case::InitHangs => ("no panic", never(INIT_DIED)),
        Case::OtherLabel => ("the finder refuses the root", said(NO_ROOT)),
    };
    // a panic restarts with no word: the slot's one try is spent and the bootloader falls back
    let restart: Check = match case {
        Case::InitCrashes => ("the machine restarts, with no word", never(BY_THE_WORD)),
        _ => (
            "the machine restarts into the bootloader",
            said(BY_THE_WORD),
        ),
    };
    let ended = seen
        .restarted
        .then(|| format!("after {} s", seen.seconds))
        .ok_or(format!("still running after {} s", seen.seconds));
    let mut checks = vec![entered, ran];
    if case == Case::InitHangs {
        checks.push(("the hanging init is what ran", never(SYSTEMD_RUNS)));
    }
    if matches!(case, Case::AsWritten | Case::InitHangs) {
        checks.push(("the petter's window ended it", said(WINDOW_ENDED)));
    }
    checks.extend([
        restart,
        ("the machine ended by itself", ended),
        ("the partition is not written", unwritten(case, plan, seen)),
    ]);
    checks
}

fn unwritten(case: Case, plan: &ItsPlan, seen: &Seen) -> Result<String, String> {
    if case == Case::AsWritten && seen.sum_before != plan.rootfs.sha256 {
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
