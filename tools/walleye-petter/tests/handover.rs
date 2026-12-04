// SPDX-License-Identifier: MIT OR Apache-2.0
//! The petter across the lab's real hand-over, in QEMU on the host's kernel (item walleye-ram-boot-held-by-a-host-lease):
//! build/initramfs-osfact-display's walleye-switch-root and walleye-handover with busybox's switch_root as PID 1.
//! Sources of what is expected: the rule's values are this test's own (window 8, lease reach 4, beat 1); that a
//! process the ramdisk started is left in the emptied ramdisk is research walleye-petter-is-stranded-after-switch-root.
//! Needs qemu-system-x86_64, cpio, ldd, the host's kernel image and the recorded busybox built for the host
//! (~/Projects/walleye-build/busybox-x86_64, or BUSYBOX_X86_64); without one it says so and is not known yet -
//! WALLEYE_PETTER_HANDOVER=required makes that a failure.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const WINDOW: u64 = 8;
const AHEAD: u64 = 4;
/// How an init names the petter on its line.
const PETTER: &str = "/bin/walleye-petter ";

struct Scenario {
    name: &'static str,
    root: &'static str,
    hard: u64,
    renew: String,
    install: String,
    /// The petter's arguments when they are not the scenario's bounds: a line the program refuses.
    args: Option<&'static str>,
}

struct Seen {
    console: String,
    pets: usize,
    ended_by_itself: bool,
}

impl Seen {
    /// The uptime and the reason of the petter's one fall-back line.
    fn fell_back(&self) -> (u64, String) {
        let line = self
            .console
            .lines()
            .find(|l| l.contains("walleye-petter: falling back at "))
            .unwrap_or_else(|| panic!("no fall-back line on the console:\n{}", self.console));
        let rest = line.split("falling back at ").nth(1).unwrap();
        let (at, why) = rest.split_once(" s: ").unwrap();
        (at.parse().unwrap(), why.trim().to_string())
    }
}

/// An install that is done well inside the window.
fn quick() -> String {
    "sleep 3".into()
}

fn renew_until(uptime: u64) -> String {
    format!(
        "while up=$(cut -d. -f1 /proc/uptime); [ $up -lt {uptime} ]; do mkdir -p /run/walleye && echo $((up + {AHEAD})) > /run/walleye/lease; sleep 1; done"
    )
}

#[test]
fn the_petter_holds_the_root_by_the_lease_and_falls_back_without_it() {
    let Some(parts) = parts() else { return };
    let scenarios = [
        Scenario {
            name: "no-lease",
            root: "/mm",
            hard: 40,
            renew: String::new(),
            install: quick(),
            args: None,
        },
        Scenario {
            name: "renewed-then-quiet",
            root: "/mm",
            hard: 40,
            renew: renew_until(14),
            install: quick(),
            args: None,
        },
        Scenario {
            name: "renewed-forever",
            root: "/mm",
            hard: 16,
            renew: renew_until(1000),
            install: quick(),
            args: None,
        },
        Scenario {
            name: "too-far",
            root: "/mm",
            hard: 40,
            renew: "mkdir -p /run/walleye && echo 99999 > /run/walleye/lease".into(),
            install: quick(),
            args: None,
        },
        Scenario {
            name: "never-entered",
            root: "/nowhere",
            hard: 40,
            renew: renew_until(14),
            install: quick(),
            args: None,
        },
        Scenario {
            name: "long-install",
            root: "/mm",
            hard: 40,
            renew: String::new(),
            install: renew_until(11),
            args: None,
        },
        Scenario {
            name: "petter-refuses-its-line",
            root: "/mm",
            hard: 40,
            renew: String::new(),
            install: "sleep 30".into(),
            args: Some("--window 8 --hard-limit 40"),
        },
    ];
    let seen: Vec<Seen> = std::thread::scope(|s| {
        let runs: Vec<_> = scenarios
            .iter()
            .map(|sc| s.spawn(|| run(&parts, sc)))
            .collect();
        runs.into_iter().map(|r| r.join().unwrap()).collect()
    });
    for (sc, seen) in scenarios.iter().zip(&seen) {
        assert!(
            sc.args.is_some() || seen.console.contains("ROOT-UP"),
            "{}: the root never came up:\n{}",
            sc.name,
            seen.console
        );
        assert!(
            seen.ended_by_itself,
            "{}: the machine was not restarted by the petter:\n{}",
            sc.name, seen.console
        );
    }
    let [no_lease, quiet, forever, too_far, never_entered, long_install, refused] = &seen[..]
    else {
        unreachable!()
    };

    // a petter that could not start (its line lacks a bound: it ends 2 at once) is followed by the line's own
    // restart, before any root is up: the image never stays up with no deadman
    assert!(
        refused
            .console
            .contains("the petter ended (2): self-reboot now")
            && !refused.console.contains("ROOT-UP"),
        "petter-refuses-its-line:\n{}",
        refused.console
    );

    let (at, why) = no_lease.fell_back();
    assert!(
        (WINDOW..=WINDOW + 1).contains(&at) && why.contains("no lease was taken"),
        "no-lease: {at} {why}"
    );
    assert!(
        no_lease
            .console
            .contains("walleye-petter: entered the root"),
        "{}",
        no_lease.console
    );

    let (at, why) = quiet.fell_back();
    assert!(
        (17..=19).contains(&at) && why.contains("lapsed"),
        "renewed-then-quiet: {at} {why}\n{}",
        quiet.console
    );
    assert!(
        quiet.pets as u64 >= at - 3,
        "renewed-then-quiet: {} pets by {at} s",
        quiet.pets
    );

    let (at, why) = forever.fell_back();
    assert!(
        (16..=17).contains(&at) && why.contains("hard limit"),
        "renewed-forever: {at} {why}"
    );

    let (at, why) = too_far.fell_back();
    assert!(
        (WINDOW..=WINDOW + 1).contains(&at) && why.contains("no lease was taken"),
        "too-far: {at} {why}"
    );
    assert!(
        too_far
            .console
            .contains("lease not taken: deadline 99999 s is further ahead"),
        "{}",
        too_far.console
    );

    // left in the emptied ramdisk it reads no lease of the root, and still restarts the machine by its held handles
    let (at, why) = never_entered.fell_back();
    assert!(
        (WINDOW..=WINDOW + 1).contains(&at) && why.contains("no lease was taken"),
        "never-entered: {at} {why}"
    );
    assert!(
        !never_entered.console.contains("entered the root"),
        "{}",
        never_entered.console
    );

    // an install longer than the window, renewed over the ramdisk's shell after the petter entered the root: held, then the root is quiet
    let (at, why) = long_install.fell_back();
    assert!(
        (14..=16).contains(&at) && why.contains("lapsed"),
        "long-install: {at} {why}\n{}",
        long_install.console
    );
    assert!(
        long_install.console.find("ROOT-UP") < long_install.console.find("falling back"),
        "{}",
        long_install.console
    );
}

struct Parts {
    kernel: PathBuf,
    busybox: PathBuf,
    libraries: Vec<PathBuf>,
    work: PathBuf,
}

/// What the run needs from the host, or none (said) when a part is not there.
fn parts() -> Option<Parts> {
    let missing = |what: &str| -> Option<Parts> {
        let line = format!("skip walleye-petter-handover host {what}: not known yet");
        assert!(
            std::env::var("WALLEYE_PETTER_HANDOVER").as_deref() != Ok("required"),
            "{line}"
        );
        eprintln!("{line}");
        None
    };
    for tool in ["qemu-system-x86_64", "cpio", "ldd"] {
        if Command::new("sh")
            .args(["-c", "command -v \"$1\" > /dev/null", "sh", tool])
            .status()
            .map_or(true, |s| !s.success())
        {
            return missing(&format!("no {tool}"));
        }
    }
    let busybox = std::env::var_os("BUSYBOX_X86_64")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
                .join("Projects/walleye-build/busybox-x86_64")
        });
    if !busybox.is_file() {
        return missing(&format!("no {}", busybox.display()));
    }
    let mut kernels: Vec<PathBuf> = std::fs::read_dir("/usr/lib/modules")
        .into_iter()
        .flatten()
        .flatten()
        .map(|d| d.path().join("vmlinuz"))
        .filter(|k| k.is_file())
        .collect();
    kernels.sort();
    let Some(kernel) = kernels.pop() else {
        return missing("no host kernel under /usr/lib/modules");
    };
    let ldd = Command::new("ldd")
        .arg(env!("CARGO_BIN_EXE_walleye-petter"))
        .output()
        .unwrap();
    let libraries = String::from_utf8_lossy(&ldd.stdout)
        .split_whitespace()
        .filter(|w| w.starts_with('/'))
        .map(PathBuf::from)
        .collect();
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("handover");
    let _ = std::fs::remove_dir_all(&work);
    Some(Parts {
        kernel,
        busybox,
        libraries,
        work,
    })
}

fn run(parts: &Parts, sc: &Scenario) -> Seen {
    let dir = parts.work.join(sc.name);
    let ramdisk = ramdisk(parts, sc, &dir);
    let console = dir.join("console.txt");
    let pets = dir.join("pets");
    let accel = if Path::new("/dev/kvm")
        .metadata()
        .is_ok_and(|m| !m.permissions().readonly())
    {
        "kvm"
    } else {
        "tcg"
    };
    let status = Command::new("timeout")
        .args(["120", "qemu-system-x86_64", "-machine"])
        .arg(format!("accel={accel}"))
        .args([
            "-cpu",
            "max",
            "-m",
            "512",
            "-display",
            "none",
            "-no-reboot",
            "-kernel",
        ])
        .arg(&parts.kernel)
        .arg("-initrd")
        .arg(&ramdisk)
        .arg("-serial")
        .arg(format!("file:{}", console.display()))
        .arg("-serial")
        .arg(format!("file:{}", pets.display()))
        .args(["-append", "console=ttyS0 loglevel=5 panic=-1"])
        .stdin(Stdio::null())
        .status()
        .unwrap();
    Seen {
        console: String::from_utf8_lossy(&std::fs::read(&console).unwrap_or_default())
            .replace('\r', ""),
        pets: std::fs::read(&pets).map_or(0, |p| p.len()),
        ended_by_itself: status.success(),
    }
}

/// The petter line of the lease image's own init (build/initramfs-osfact-lease/init), its arguments replaced by the
/// scenario's: the line's shape - what follows the petter's end - is the image's, not a stand-in's.
fn petter_line(here: &Path, args: &str) -> String {
    let init = here.join("../../build/initramfs-osfact-lease/init");
    let text = std::fs::read_to_string(&init).unwrap();
    let lines: Vec<&str> = text
        .lines()
        .filter(|l| !l.starts_with('#') && l.contains(PETTER))
        .collect();
    let [line] = lines[..] else {
        panic!(
            "{} has {} petter lines, not one",
            init.display(),
            lines.len()
        )
    };
    let (before, rest) = line.split_once(PETTER).unwrap();
    let (_, after) = rest
        .split_once(';')
        .unwrap_or_else(|| panic!("nothing follows the petter's end in: {line}"));
    format!("{before}{PETTER}{args};{after}")
}

/// The scenario's ramdisk:busybox, the petter with its libraries, the lab's shim and hand-over, the two stand-ins.
fn ramdisk(parts: &Parts, sc: &Scenario, dir: &Path) -> PathBuf {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let lab = here.join("../../build/initramfs-osfact-display");
    let tree = dir.join("tree");
    let pushed = tree.join("root-pushed");
    for folder in ["bin", "proc", "sys", "dev"] {
        std::fs::create_dir_all(tree.join(folder)).unwrap();
    }
    for folder in ["bin", "sbin", "proc", "sys", "dev", "run", "tmp"] {
        std::fs::create_dir_all(pushed.join(folder)).unwrap();
    }
    let petter = sc.args.map(String::from).unwrap_or_else(|| {
        format!(
            "--window {WINDOW} --hard-limit {} --lease-ahead {AHEAD} --beat 1 --root {} --watchdog /dev/ttyS1",
            sc.hard, sc.root
        )
    });
    let stand_in =
        |name: &str| std::fs::read_to_string(here.join("tests/stand-in").join(name)).unwrap();
    std::fs::write(
        tree.join("init"),
        stand_in("init")
            .replace("@PETTER_LINE@", &petter_line(here, &petter))
            .replace("@INSTALL@", &sc.install),
    )
    .unwrap();
    std::fs::write(
        pushed.join("sbin/init"),
        stand_in("root-init").replace("@RENEW@", &sc.renew),
    )
    .unwrap();
    std::fs::copy(&parts.busybox, tree.join("bin/busybox")).unwrap();
    std::fs::copy(&parts.busybox, pushed.join("bin/busybox")).unwrap();
    std::fs::copy(
        env!("CARGO_BIN_EXE_walleye-petter"),
        tree.join("bin/walleye-petter"),
    )
    .unwrap();
    for file in ["walleye-switch-root", "walleye-handover"] {
        std::fs::copy(lab.join(file), tree.join("bin").join(file)).unwrap();
    }
    for library in &parts.libraries {
        let to = tree.join(library.strip_prefix("/").unwrap());
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::copy(library, to).unwrap();
    }
    for applet in ["sh", "mount", "mkdir", "cut", "echo", "sleep"] {
        std::os::unix::fs::symlink("busybox", pushed.join("bin").join(applet)).unwrap();
    }
    let out = dir.join("ramdisk.cpio");
    // every file of the tree was written by this test as mode 644: the programs become executable
    let packed = Command::new("sh")
        .args(["-c", "cd \"$1\" && chmod 755 init bin/* root-pushed/sbin/init root-pushed/bin/busybox && find . | cpio -o -H newc --quiet > \"$2\"", "sh"])
        .arg(&tree)
        .arg(&out)
        .status()
        .unwrap();
    assert!(packed.success(), "cpio did not pack {}", tree.display());
    out
}
