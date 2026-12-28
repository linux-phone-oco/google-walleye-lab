//! The machine: QEMU's `virt` board with the image's own kernel and ramdisk, the root on a GPT partition of a
//! virtio disk, the image's telnet reached through QEMU's own network. What stands in for the phone is said
//! where it is made: the cable (qemu-init), the disk (a virtio disk, not UFS), the board (no SoC watchdog).

use crate::{
    archive_of, boot_parts, inflated, sha256_hex, telnet_text, Declared, Enter, Image, Seen, END,
    HAND_OVER_STAYED, ROOT_INIT_SAYS,
};
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// The image's telnet, as its init binds it (build/initramfs-osfact-lease/init: `telnetd -b 172.16.43.1`).
const TELNET: &str = "172.16.43.1:23";
/// How long the telnet may take to answer: the image's init waits 30 s for a USB controller QEMU's board
/// does not have before it raises usb0 (the phone has one: the plan's own wait there is 60 s).
const ANSWERS_WITHIN: Duration = Duration::from_secs(150);
const LINE_WITHIN: Duration = Duration::from_secs(60);
const ROOT_INIT_WITHIN: Duration = Duration::from_secs(180);
const SECTOR: u64 = 512;
/// The root's partition starts after a decoy of 8 MiB, so it is never the disk's first.
const DECOY: (u64, u64) = (2048, 18431);

pub struct Parts {
    pub qemu: PathBuf,
    pub work: PathBuf,
}

/// Run the enter once and return what it left.
pub fn seen(parts: &Parts, declared: &Declared, enter: &Enter) -> Result<Seen, String> {
    fs::create_dir_all(&parts.work).map_err(|e| format!("{}: {e}", parts.work.display()))?;
    let (kernel, ramdisk) =
        kernel_and_ramdisk(&parts.work, &declared.boot, &[("qemu-init", CABLE)])?;
    let disk = Disk::with_the_root(&parts.work, &declared.rootfs.file, &declared.partition)?;
    let sum_before = disk.partition_sum()?;
    let port = free_port()?;
    let mut machine = Machine::started(
        parts,
        &kernel,
        &ramdisk,
        &disk.file,
        "console=ttyAMA0 rdinit=/qemu-init panic=-1",
        Some(port),
        None,
    )?;
    let (telnet, hand_over_taken) = asked_over_telnet(&enter.asked(declared), port, &mut machine);
    if hand_over_taken {
        machine.waits_for_the_root_init();
    }
    let console = machine.ended();
    Ok(Seen {
        telnet,
        console,
        sum_before,
        sum_after: disk.partition_sum()?,
    })
}

/// What stands for the USB cable, run as PID 1 before the image's own /init.
const CABLE: &[u8] = include_bytes!("qemu-init");

/// The plan's boot image's kernel and its ramdisk with `added` scripts at its root (`/qemu-init` and what it
/// sources), written into `work`.
pub(crate) fn kernel_and_ramdisk(
    work: &Path,
    boot: &Image,
    added: &[(&str, &[u8])],
) -> Result<(PathBuf, PathBuf), String> {
    let image = fs::read(&boot.file).map_err(|e| format!("{}: {e}", boot.file))?;
    if sha256_hex(&image[..]).unwrap_or_default() != boot.sha256 {
        return Err(format!("{} is not the sha256 the plan names", boot.file));
    }
    let (kernel, ramdisk) = boot_parts(&image)?;
    let write = |name: &str, data: &[u8]| {
        let file = work.join(name);
        fs::write(&file, data)
            .map(|()| file.clone())
            .map_err(|e| format!("{}: {e}", file.display()))
    };
    let mut with_the_cable = ramdisk.to_vec();
    for (name, script) in added {
        // an uncompressed archive after another starts on four bytes (the kernel's init/initramfs.c)
        with_the_cable.resize(with_the_cable.len().next_multiple_of(4), 0);
        with_the_cable.extend(archive_of(name, 0o100755, script));
    }
    Ok((
        write("Image", &inflated(kernel)?)?,
        write("ramdisk", &with_the_cable)?,
    ))
}

/// The disk: GPT, a decoy first, then a root image as the partition of that name.
pub(crate) struct Disk {
    pub(crate) file: PathBuf,
    start: u64,
    length: u64,
}

impl Disk {
    pub(crate) fn with_the_root(
        work: &Path,
        rootfs: &str,
        partition: &str,
    ) -> Result<Disk, String> {
        let mut from = File::open(rootfs).map_err(|e| format!("{rootfs}: {e}"))?;
        let length = from.metadata().map_err(|e| format!("{rootfs}: {e}"))?.len();
        if length == 0 || length % SECTOR != 0 {
            return Err(format!("{rootfs} is {length} bytes: not whole sectors"));
        }
        let start = DECOY.1 + 1;
        let end = start + length / SECTOR - 1;
        let disk = Disk {
            file: work.join("disk.img"),
            start: start * SECTOR,
            length,
        };
        let failed = |e: std::io::Error| format!("{}: {e}", disk.file.display());
        let mut to = File::create(&disk.file).map_err(failed)?;
        to.set_len((end + 1 + 2048) * SECTOR).map_err(failed)?;
        let made = Command::new("sgdisk")
            .arg("-Z")
            .args([
                "-n",
                &format!("1:{}:{}", DECOY.0, DECOY.1),
                "-c",
                "1:userdata",
            ])
            .args(["-n", &format!("2:{start}:{end}")])
            .args(["-c", &format!("2:{partition}")])
            .arg(&disk.file)
            .output()
            .map_err(|e| format!("sgdisk: {e}"))?;
        if !made.status.success() {
            return Err(format!(
                "sgdisk did not make the disk: {}",
                String::from_utf8_lossy(&made.stderr).trim()
            ));
        }
        to.seek(SeekFrom::Start(disk.start)).map_err(failed)?;
        std::io::copy(&mut from, &mut to).map_err(failed)?;
        to.sync_all().map_err(failed)?;
        Ok(disk)
    }

    pub(crate) fn partition_sum(&self) -> Result<String, String> {
        let failed = |e: std::io::Error| format!("{}: {e}", self.file.display());
        let mut disk = File::open(&self.file).map_err(failed)?;
        disk.seek(SeekFrom::Start(self.start)).map_err(failed)?;
        sha256_hex(disk.take(self.length)).map_err(failed)
    }
}

fn free_port() -> Result<u16, String> {
    TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .and_then(|listener| listener.local_addr())
        .map(|address| address.port())
        .map_err(|e| format!("no free port on this machine: {e}"))
}

pub(crate) struct Machine {
    qemu: Child,
    console: PathBuf,
}

impl Machine {
    /// QEMU on its `virt` board. The disk is writable, so a write would show in the partition's sum. A restart
    /// ends QEMU (-no-reboot), and QEMU ends with this tool (-run-with exit-with-parent=on), so one whose tool was
    /// killed is not left running: a kept root has no end of its own.
    /// `append` is the kernel's command line; with `port`, this machine's port reaches the image's telnet; with
    /// `second_serial`, the machine has a second serial port (ttyAMA1) and what is written to it goes to that file.
    pub(crate) fn started(
        parts: &Parts,
        kernel: &Path,
        ramdisk: &Path,
        disk: &Path,
        append: &str,
        port: Option<u16>,
        second_serial: Option<&Path>,
    ) -> Result<Machine, String> {
        let console = parts.work.join("console.txt");
        let _ = fs::remove_file(&console);
        let cable = "user,id=cable,net=172.16.43.0/24,host=172.16.43.2,dhcpstart=172.16.43.9";
        let cable = port.map_or_else(
            || cable.to_string(),
            |port| format!("{cable},hostfwd=tcp:127.0.0.1:{port}-{TELNET}"),
        );
        let second_serial = second_serial.map(|file| {
            let _ = fs::remove_file(file);
            ["-serial".into(), format!("file:{}", file.display())]
        });
        let qemu = Command::new(&parts.qemu)
            .args([
                "-M",
                "virt",
                "-cpu",
                "cortex-a72",
                "-smp",
                "2",
                "-m",
                "2048",
            ])
            .args(["-display", "none", "-no-reboot"])
            .args(["-run-with", "exit-with-parent=on"])
            .arg("-kernel")
            .arg(kernel)
            .arg("-initrd")
            .arg(ramdisk)
            .args(["-append", append])
            .arg("-serial")
            .arg(format!("file:{}", console.display()))
            // after the console's, so the second port
            .args(second_serial.iter().flatten())
            .arg("-drive")
            .arg(format!(
                "file={},format=raw,if=none,id=root",
                disk.display()
            ))
            .args(["-device", "virtio-blk-pci,drive=root"])
            .arg("-netdev")
            .arg(cable)
            .args(["-device", "virtio-net-pci,netdev=cable"])
            .stdin(Stdio::null())
            .spawn()
            .map_err(|e| format!("{}: {e}", parts.qemu.display()))?;
        Ok(Machine { qemu, console })
    }

    pub(crate) fn runs(&mut self) -> bool {
        matches!(self.qemu.try_wait(), Ok(None))
    }

    pub(crate) fn console(&self) -> String {
        String::from_utf8_lossy(&fs::read(&self.console).unwrap_or_default()).replace('\r', "")
    }

    /// Until the console shows the root's init or the hand-over's refusal, or QEMU ended, or the wait is over.
    fn waits_for_the_root_init(&mut self) {
        let until = Instant::now() + ROOT_INIT_WITHIN;
        while Instant::now() < until && self.runs() {
            let console = self.console();
            if console.contains(ROOT_INIT_SAYS) || console.contains(HAND_OVER_STAYED) {
                return;
            }
            std::thread::sleep(Duration::from_secs(1));
        }
    }

    pub(crate) fn ended(mut self) -> String {
        let _ = self.qemu.kill();
        let _ = self.qemu.wait();
        self.console()
    }
}

impl Drop for Machine {
    fn drop(&mut self) {
        let _ = self.qemu.kill();
        let _ = self.qemu.wait();
    }
}

/// Send the lines over the image's telnet, each after the last one's answer, stopping at the first that does
/// not end 0. The last line is the hand-over, which stops the shell it was typed in: it is sent, and its
/// answer is not waited on for long. Returns the shell's text and whether the hand-over was asked and not
/// refused (the line ended 0 or was never answered): only then is the root's init worth waiting for.
fn asked_over_telnet(asked: &[String], port: u16, machine: &mut Machine) -> (String, bool) {
    let (hand_over, before) = asked.split_last().expect("an enter has lines");
    let Some(mut shell) = Shell::answering(port, &before[0], machine) else {
        return (String::new(), false);
    };
    let all_ended_0 = before[1..]
        .iter()
        .all(|line| shell.ask(line, LINE_WITHIN) == Some(0));
    let taken =
        all_ended_0 && matches!(shell.ask(hand_over, Duration::from_secs(5)), None | Some(0));
    (telnet_text(&shell.heard), taken)
}

struct Shell {
    stream: TcpStream,
    heard: Vec<u8>,
}

impl Shell {
    /// A shell that answered `first` with 0. QEMU takes a connection before the image listens and closes it
    /// again: one that does not answer is dropped and another tried, until the wait is over or this run's
    /// QEMU has ended (then whatever answers on the port is not this machine).
    fn answering(port: u16, first: &str, machine: &mut Machine) -> Option<Shell> {
        let until = Instant::now() + ANSWERS_WITHIN;
        while Instant::now() < until && machine.runs() {
            if let Ok(stream) = TcpStream::connect((Ipv4Addr::LOCALHOST, port)) {
                let mut shell = Shell {
                    stream,
                    heard: Vec::new(),
                };
                if shell.ask(first, Duration::from_secs(10)) == Some(0) {
                    return Some(shell);
                }
            }
            std::thread::sleep(Duration::from_secs(1));
        }
        None
    }

    /// Send one line as it is, then the echo of its exit status; the status, or none within the wait.
    fn ask(&mut self, line: &str, within: Duration) -> Option<i32> {
        let (half, rest) = END.split_at(END.len() / 2);
        // only whole lines: half an end word's line is not yet its status
        let answered = |heard: &[u8]| -> Vec<i32> {
            let whole = heard
                .iter()
                .rposition(|byte| *byte == b'\n')
                .map_or(0, |n| n + 1);
            crate::answers(&telnet_text(&heard[..whole]))
                .into_iter()
                .map(|(status, _)| status)
                .collect()
        };
        let answered_before = answered(&self.heard).len();
        self.stream
            .write_all(format!("{line}\necho \"{half}\"\"{rest} $?\"\n").as_bytes())
            .ok()?;
        self.stream
            .set_read_timeout(Some(Duration::from_secs(1)))
            .ok()?;
        let until = Instant::now() + within;
        let mut block = [0u8; 4096];
        while Instant::now() < until {
            match self.stream.read(&mut block) {
                Ok(0) => return None,
                Ok(n) => self.heard.extend_from_slice(&block[..n]),
                Err(e)
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                    ) => {}
                Err(_) => return None,
            }
            let now = answered(&self.heard);
            if now.len() > answered_before {
                return now.last().copied();
            }
        }
        None
    }
}
