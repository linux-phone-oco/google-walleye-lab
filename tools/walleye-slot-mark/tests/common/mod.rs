//! A phone on this host for the tests: six disk files with GPTs built here (never the phone's), and stand-ins for
//! qbootctl, systemctl, systemd-run, blockdev and sync that log each call. Each test makes its own.

#![allow(dead_code)] // each test binary uses its own part of this

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use walleye_gpt::{crc32, le32, le64, ENTRY, GB};
use walleye_slot_mark::walleye::{ACTIVE, DISKS, MARKED, SLOT_BYTE, SUCCESSFUL};

/// The blocks of each disk file.
const BLOCKS: usize = 64;
/// How many entries each LUN's table has on the phone (procedures/steps, the GPT reader's note).
const COUNTS: [usize; 6] = [48, 4, 4, 20, 8, 8];

pub const BOOT_A_BEFORE: u8 = 0x3f; // priority 3, active, 7 tries

/// The names on each disk: the 16 pairs on sda, and a few others.
fn names(disk: char) -> Vec<String> {
    let own = |n: &[&str]| n.iter().map(|s| s.to_string()).collect();
    match disk {
        'a' => MARKED
            .iter()
            .flat_map(|stem| [format!("{stem}_a"), format!("{stem}_b")])
            .chain(["misc", "persist", "userdata"].map(String::from))
            .collect(),
        'b' => own(&["xbl_a"]),
        'c' => own(&["xbl_b"]),
        'd' => own(&["cdt", "ddr"]),
        'e' => own(&["ssd"]),
        _ => own(&["frp"]),
    }
}

fn slot_byte(name: &str) -> u8 {
    match name {
        "boot_a" => BOOT_A_BEFORE,
        "boot_b" => 0x7a, // priority 2, 7 tries, successful
        n if n.ends_with("_a") => ACTIVE,
        _ => 0,
    }
}

/// One disk's image.
#[derive(Clone)]
pub struct Disk(pub Vec<u8>);

/// Which copy an edit touches.
#[derive(Clone, Copy)]
pub enum Where {
    Primary,
    Backup,
    Both,
}

impl Disk {
    pub fn new(disk: char) -> Disk {
        let count = COUNTS[DISKS.iter().position(|d| *d == disk).unwrap()];
        let names = names(disk);
        assert!(names.len() <= count);
        let mut img = vec![0u8; BLOCKS * GB];
        let mut entries = vec![0u8; count * ENTRY];
        for (i, name) in names.iter().enumerate() {
            let e = &mut entries[i * ENTRY..(i + 1) * ENTRY];
            e[..16].fill(0x10 + i as u8);
            e[16..32].fill(0x80 + i as u8);
            e[32..40].copy_from_slice(&(10 + i as u64).to_le_bytes());
            e[40..48].copy_from_slice(&(10 + i as u64).to_le_bytes());
            e[SLOT_BYTE] = slot_byte(name);
            for (k, unit) in name.encode_utf16().enumerate() {
                e[56 + 2 * k..58 + 2 * k].copy_from_slice(&unit.to_le_bytes());
            }
        }
        let blocks = (count * ENTRY).div_ceil(GB);
        let last = (BLOCKS - 1) as u64;
        for (here, other, entries_at) in [(1, last, 2), (last, 1, last - blocks as u64)] {
            let at = entries_at as usize * GB;
            img[at..at + entries.len()].copy_from_slice(&entries);
            let h = &mut img[here as usize * GB..];
            h[..8].copy_from_slice(b"EFI PART");
            h[8..12].copy_from_slice(&0x0001_0000u32.to_le_bytes());
            h[12..16].copy_from_slice(&92u32.to_le_bytes());
            h[24..32].copy_from_slice(&here.to_le_bytes());
            h[32..40].copy_from_slice(&other.to_le_bytes());
            h[72..80].copy_from_slice(&entries_at.to_le_bytes());
            h[80..84].copy_from_slice(&(count as u32).to_le_bytes());
            h[84..88].copy_from_slice(&(ENTRY as u32).to_le_bytes());
        }
        let mut disk = Disk(img);
        disk.seal();
        disk
    }

    fn headers(&self, which: Where) -> Vec<usize> {
        let (primary, backup) = (GB, (BLOCKS - 1) * GB);
        match which {
            Where::Primary => vec![primary],
            Where::Backup => vec![backup],
            Where::Both => vec![primary, backup],
        }
    }

    /// The CRCs made right again for what the table holds now.
    pub fn seal(&mut self) {
        for header in self.headers(Where::Both) {
            let at = le64(&self.0, header + 72) as usize * GB;
            let len = le32(&self.0, header + 80) as usize * ENTRY;
            let entries = crc32(&self.0[at..at + len]);
            self.0[header + 88..header + 92].copy_from_slice(&entries.to_le_bytes());
            self.0[header + 16..header + 20].fill(0);
            let own = crc32(&self.0[header..header + 92]);
            self.0[header + 16..header + 20].copy_from_slice(&own.to_le_bytes());
        }
    }

    /// Where the entry called `name` starts, in each copy asked.
    pub fn at(&self, name: &str, which: Where) -> Vec<usize> {
        self.headers(which)
            .into_iter()
            .map(|header| {
                let at = le64(&self.0, header + 72) as usize * GB;
                (0..le32(&self.0, header + 80) as usize)
                    .map(|i| at + i * ENTRY)
                    .find(|&e| walleye_gpt::entry_name(&self.0, e) == name)
                    .unwrap_or_else(|| panic!("no {name}"))
            })
            .collect()
    }

    /// Byte `offset` of the header flipped, in the copies asked, the CRCs made right.
    pub fn header_byte(mut self, offset: usize, which: Where) -> Disk {
        for header in self.headers(which) {
            self.0[header + offset] ^= 1;
        }
        self.seal();
        self
    }

    /// Byte `offset` of the entry `name` flipped, in the copies asked, the CRCs made right.
    pub fn entry_byte(mut self, name: &str, offset: usize, which: Where) -> Disk {
        for at in self.at(name, which) {
            self.0[at + offset] ^= 1;
        }
        self.seal();
        self
    }

    /// The slot byte of `name` changed by `change`, the CRCs made right.
    pub fn slot(mut self, name: &str, which: Where, change: impl Fn(u8) -> u8) -> Disk {
        for at in self.at(name, which) {
            self.0[at + SLOT_BYTE] = change(self.0[at + SLOT_BYTE]);
        }
        self.seal();
        self
    }

    /// The disk as `qbootctl -m a` leaves it: successful set on the 16 `_a` entries, in the copies asked.
    pub fn marked(mut self, which: Where) -> Disk {
        for stem in MARKED {
            self = self.slot(&format!("{stem}_a"), which, |b| b | SUCCESSFUL);
        }
        self
    }

    /// The entry `name` renamed, in the copies asked.
    pub fn rename(mut self, name: &str, to: &str, which: Where) -> Disk {
        for at in self.at(name, which) {
            self.0[at + 56..at + ENTRY].fill(0);
            for (k, unit) in to.encode_utf16().enumerate() {
                self.0[at + 56 + 2 * k..at + 58 + 2 * k].copy_from_slice(&unit.to_le_bytes());
            }
        }
        self.seal();
        self
    }
}

/// The bare `qbootctl` of walleye's proven/9 root, captured (research walleye-bootimage/2026-12-28-debian-6-run-78,
/// b-qbootctl.txt); the values are replaced below by what each step reads.
const CAPTURED: &str = "Current slot: _b\nSLOT _a:\n\tActive      : 0\n\tSuccessful  : 0\n\tBootable    : 0\nSLOT _b:\n\tActive      : 1\n\tSuccessful  : 1\n\tBootable    : 1\n";

/// That print with slot a's three values.
pub fn qbootctl_says(active: u8, successful: u8, bootable: u8) -> String {
    CAPTURED
        .replacen("Current slot: _b", "Current slot: _a", 1)
        .replacen(
            "SLOT _a:\n\tActive      : 0\n\tSuccessful  : 0\n\tBootable    : 0",
            &format!("SLOT _a:\n\tActive      : {active}\n\tSuccessful  : {successful}\n\tBootable    : {bootable}"),
            1,
        )
        .replacen(
            "SLOT _b:\n\tActive      : 1",
            "SLOT _b:\n\tActive      : 0",
            1,
        )
}

/// Write an executable script, whole and closed before anyone can run it: by a child, so that no other test's fork
/// holds it open for writing (procedures/steps src/fixture.rs says why).
fn executable(path: &Path, body: &str) {
    let mut writer = Command::new("sh")
        .args(["-c", "cat > \"$1\" && chmod 755 \"$1\"", "sh"])
        .arg(path)
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    writer
        .stdin
        .take()
        .unwrap()
        .write_all(body.as_bytes())
        .unwrap();
    assert!(writer.wait().unwrap().success());
}

pub struct Phone {
    pub root: PathBuf,
}

impl Drop for Phone {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

impl Phone {
    /// The phone as the mark finds it: sound tables, the way-out timer active, sda writable.
    pub fn new() -> Phone {
        static N: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "walleye-slot-mark-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&root);
        for sub in ["disks", "bin", "state"] {
            std::fs::create_dir_all(root.join(sub)).unwrap();
        }
        let phone = Phone { root };
        for disk in DISKS {
            phone.put(disk, &Disk::new(disk));
        }
        phone.partition_labels();
        phone.state("timer", "active\n");
        phone.state("getro", "0\n");
        phone.state("mark-exit", "0");
        phone.state("says-before", &qbootctl_says(1, 0, 1));
        phone.state("says-after", &qbootctl_says(1, 1, 1));
        phone.stand_ins();
        // what qbootctl -m writes unless a test says otherwise
        phone.writes(&Disk::new('a').marked(Where::Both));
        phone
    }

    /// `disks/disk/by-partlabel` as udev lays it: each of sda's 32 names to a partition node of sda.
    fn partition_labels(&self) {
        let labels = self.root.join("disks/disk/by-partlabel");
        std::fs::create_dir_all(&labels).unwrap();
        for (i, name) in names('a').iter().enumerate() {
            let node = format!("sda{}", i + 1);
            std::fs::write(self.root.join("disks").join(&node), "").unwrap();
            self.label(name, &node);
        }
    }

    /// The by-partlabel link of `name`, made to lead to `disks/NODE`; a `node` of "" takes it away.
    pub fn label(&self, name: &str, node: &str) {
        let link = self.root.join("disks/disk/by-partlabel").join(name);
        let _ = std::fs::remove_file(&link);
        if !node.is_empty() {
            std::os::unix::fs::symlink(format!("../../{node}"), link).unwrap();
        }
    }

    pub fn disk(&self, disk: char) -> Disk {
        Disk(std::fs::read(self.root.join(format!("disks/sd{disk}"))).unwrap())
    }

    pub fn put(&self, disk: char, image: &Disk) {
        std::fs::write(self.root.join(format!("disks/sd{disk}")), &image.0).unwrap();
    }

    /// What sda holds once `qbootctl -m a` has run.
    pub fn writes(&self, sda: &Disk) {
        std::fs::write(self.root.join("state/written"), &sda.0).unwrap();
    }

    pub fn state(&self, name: &str, value: &str) {
        std::fs::write(self.root.join("state").join(name), value).unwrap();
    }

    pub fn timer(&self) -> String {
        std::fs::read_to_string(self.root.join("state/timer"))
            .unwrap()
            .trim()
            .into()
    }

    fn stand_ins(&self) {
        let bin = self.root.join("bin");
        let state = self.root.join("state").display().to_string();
        let disks = self.root.join("disks").display().to_string();
        let log = format!("echo \"${{0##*/}} $*\" >>{state}/calls");
        executable(
            &bin.join("qbootctl"),
            &format!(
                "#!/bin/sh\n{log}\nif [ \"$1\" = -m ]; then\n  cp {state}/written {disks}/sda\n  : >{state}/asked\n  echo 'SLOT _a: Marked boot successful'\n  exit \"$(cat {state}/mark-exit)\"\nfi\nif [ -e {state}/asked ]; then cat {state}/says-after; else cat {state}/says-before; fi\n"
            ),
        );
        // `stopped` marks that a stop was asked: what goes wrong from then on is set by the other files
        executable(
            &bin.join("systemctl"),
            &format!(
                "#!/bin/sh\n{log}\ncase \"$1\" in\n  is-active)\n    if [ -e {state}/stopped ] && [ -e {state}/silent-after-stop ]; then exit 1; fi\n    s=$(cat {state}/timer); echo \"$s\"; [ \"$s\" = active ] ;;\n  stop)\n    : >{state}/stopped\n    if [ ! -e {state}/stop-does-nothing ]; then echo inactive >{state}/timer; fi\n    if [ -e {state}/stop-exits-1 ]; then exit 1; fi ;;\nesac\n"
            ),
        );
        executable(
            &bin.join("systemd-run"),
            &format!(
                "#!/bin/sh\n{log}\nif [ -e {state}/systemd-run-fails ]; then exit 1; fi\necho active >{state}/timer\n"
            ),
        );
        executable(
            &bin.join("blockdev"),
            &format!(
                "#!/bin/sh\n{log}\ncase \"$1\" in\n  --getro) cat {state}/getro ;;\n  --flushbufs) if [ -e {state}/asked ] && [ -e {state}/flush-fails ]; then exit 1; fi ;;\nesac\n"
            ),
        );
        executable(&bin.join("sync"), &format!("#!/bin/sh\n{log}\n"));
    }

    /// The program, with the stand-ins first on PATH. `WALLEYE_SLOT_MARK_BIN` names another build of it to hold to the
    /// same self-test (the static aarch64 one the phone runs), `WALLEYE_SLOT_MARK_RUNNER` what runs it (qemu-aarch64).
    pub fn run(&self, args: &[&str]) -> Output {
        self.command(args).output().unwrap()
    }

    /// `run`'s command, not yet started.
    pub fn command(&self, args: &[&str]) -> Command {
        let path = format!(
            "{}:{}",
            self.root.join("bin").display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let program = std::env::var("WALLEYE_SLOT_MARK_BIN")
            .unwrap_or_else(|_| env!("CARGO_BIN_EXE_walleye-slot-mark").into());
        let mut command = match std::env::var("WALLEYE_SLOT_MARK_RUNNER") {
            Ok(runner) => {
                let mut c = Command::new(runner);
                c.arg(program);
                c
            }
            Err(_) => Command::new(program),
        };
        command.args(args).env("PATH", path);
        command
    }

    /// `mark` on this phone, into the folder `run`.
    pub fn mark(&self) -> Output {
        self.run(&[
            "mark",
            "--disks",
            &self.at("disks"),
            "--dir",
            &self.at("run"),
            "--qbootctl",
            &self.at("bin/qbootctl"),
        ])
    }

    pub fn at(&self, relative: &str) -> String {
        self.root.join(relative).display().to_string()
    }

    pub fn read(&self, relative: &str) -> String {
        std::fs::read_to_string(self.root.join(relative)).unwrap_or_default()
    }

    /// Each call of a stand-in, in order.
    pub fn calls(&self) -> Vec<String> {
        self.read("state/calls").lines().map(String::from).collect()
    }

    /// The six tables as they are now, dumped by the program into `name`.
    pub fn dumped(&self, name: &str) -> String {
        let out = self.at(name);
        let done = self.run(&["dump", "--disks", &self.at("disks"), "--out", &out]);
        assert!(done.status.success(), "{}", said(&done));
        out
    }
}

pub fn said(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}
