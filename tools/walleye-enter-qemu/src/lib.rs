//! walleye-enter-qemu: an image's own kernel and ramdisk take, in QEMU, the lines image-install sends to enter a
//! root on a partition (item walleye-step-2-mount-proven-in-qemu). This file is what is read and how a run
//! is judged; machine.rs runs the machine.
//!
//! Sources of what is expected: the lines sent are the pinned image-install's dry run of the plan (its `on the
//! device:` lines after `enter the root on`, and its lease line); the mounts are judged against those same
//! lines and the plan's `[install.partition_root]`; the root's init is known by OpenRC's first line, as the
//! root printed it in research/walleye-bootimage/2026-12-13-switch-root-foreground/pass/console.txt; a
//! hand-over that failed by the words build/initramfs-osfact-display/walleye-handover's `stay` writes; a
//! hand-over line refused by its status and the image's own words, as `no-root-init/telnet.txt` of that
//! folder holds them (build/initramfs-osfact-display/walleye-switch-root ends 2 and says why).

pub mod cli;
pub mod machine;
pub mod start;

use sha2::{Digest, Sha256};
use std::io::Read;
use toml::Table;

/// The word that ends each answer on the telnet shell, followed by the line's exit status. It is sent in two
/// quoted halves, so the shell's echo of what was typed never holds it.
pub const END: &str = "walleye-enter-end";

/// A read of this tool's own, between the overlay's mount and the switch: what the kernel mounted.
pub const MOUNTS_READ: &str = "cat /proc/mounts";

/// The words of OpenRC's first line on the console: the root's init runs.
pub const ROOT_INIT_SAYS: &str = "is starting up Linux";

/// The words every refusal of walleye-handover ends in: PID 1 never left the ramdisk.
pub const HAND_OVER_STAYED: &str = "PID 1 stays";

/// The file system osfact's pack makes the root as (the pack's work/build-N.ext4, research step-2-plan-packed).
const ROOT_FILE_SYSTEM: &str = "ext4";

const ON_THE_DEVICE: &str = "on the device: ";

/// The kernel and the ramdisk of an Android boot image, header version 0.
/// Source: mkbootimg's bootimg.h (`boot_img_hdr_v0`: magic[8], kernel_size, kernel_addr, ramdisk_size,
/// ramdisk_addr, second_size, second_addr, tags_addr, page_size): the kernel starts at the second page, the
/// ramdisk at the next page boundary after it.
pub fn boot_parts(image: &[u8]) -> Result<(&[u8], &[u8]), String> {
    if image.get(..8) != Some(b"ANDROID!") {
        return Err("not an Android boot image: no ANDROID! at its start".into());
    }
    let word = |at: usize| {
        image
            .get(at..at + 4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
    };
    let (Some(kernel), Some(ramdisk), Some(page)) = (word(8), word(16), word(36)) else {
        return Err("the boot image ends inside its header".into());
    };
    if page == 0 {
        return Err("the boot image's page size is 0".into());
    }
    let cut = |at: usize, length: usize, what: &str| {
        image
            .get(at..at + length)
            .ok_or(format!("the boot image ends inside its {what}"))
    };
    let ramdisk_at = page + kernel.div_ceil(page) * page;
    Ok((
        cut(page, kernel, "kernel")?,
        cut(ramdisk_at, ramdisk, "ramdisk")?,
    ))
}

/// The command line an Android boot image, header version 0, hands its kernel: `cmdline` at 64 (512 bytes) and
/// `extra_cmdline` at 608 (1024 bytes), each ended by a NUL (mkbootimg's bootimg.h).
pub fn cmdline(image: &[u8]) -> Result<String, String> {
    let field = |at: usize, length: usize| {
        image
            .get(at..at + length)
            .map(|b| b.split(|byte| *byte == 0).next().unwrap_or_default())
            .ok_or("the boot image ends inside its header".to_string())
    };
    let mut line = field(64, 512)?.to_vec();
    line.extend_from_slice(field(608, 1024)?);
    String::from_utf8(line).map_err(|e| format!("the boot image's command line: {e}"))
}

/// The kernel QEMU loads: the first gzip member of the image's kernel (the dtb appended after it is the
/// phone's, and QEMU's machine brings its own).
pub fn inflated(kernel: &[u8]) -> Result<Vec<u8>, String> {
    let mut image = Vec::new();
    flate2::read::GzDecoder::new(kernel)
        .read_to_end(&mut image)
        .map_err(|e| format!("the image's kernel is not a gzip member: {e}"))?;
    Ok(image)
}

/// One file as a cpio archive (newc), to follow the image's ramdisk: the kernel unpacks each archive in turn
/// (Documentation/driver-api/early-userspace/buffer-format.rst).
pub fn archive_of(name: &str, mode: u32, data: &[u8]) -> Vec<u8> {
    fn entry(out: &mut Vec<u8>, name: &str, mode: u32, data: &[u8]) {
        let fields = [
            0,
            mode,
            0,
            0,
            1,
            0,
            data.len() as u32,
            0,
            0,
            0,
            0,
            name.len() as u32 + 1,
            0,
        ];
        out.extend_from_slice(b"070701");
        for field in fields {
            out.extend_from_slice(format!("{field:08x}").as_bytes());
        }
        out.extend_from_slice(name.as_bytes());
        out.push(0);
        out.resize(out.len().next_multiple_of(4), 0);
        out.extend_from_slice(data);
        out.resize(out.len().next_multiple_of(4), 0);
    }
    let mut out = Vec::new();
    entry(&mut out, name, mode, data);
    entry(&mut out, "TRAILER!!!", 0, &[]);
    out
}

pub fn sha256_hex(mut from: impl Read) -> std::io::Result<String> {
    let mut sum = Sha256::new();
    let mut block = vec![0u8; 1 << 20];
    loop {
        let n = from.read(&mut block)?;
        if n == 0 {
            break;
        }
        sum.update(&block[..n]);
    }
    Ok(sum
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

/// One image the plan writes: its file and the sum the plan names for it.
#[derive(Debug, Clone, PartialEq)]
pub struct Image {
    pub file: String,
    pub sha256: String,
}

/// What the plan declares of the enter: the two images and `[install.partition_root]`.
#[derive(Debug, Clone, PartialEq)]
pub struct Declared {
    pub boot: Image,
    pub rootfs: Image,
    /// The partition's GPT name with the slot in it (`system_b`).
    pub partition: String,
    /// Where the root is entered (`/mm`).
    pub path: String,
    pub overlay_mib: u64,
}

impl Declared {
    pub fn of(plan: &Table, slot: &str) -> Result<Declared, String> {
        if !matches!(slot, "a" | "b") {
            return Err(format!("the slot is a or b, not `{slot}`"));
        }
        let install = plan
            .get("install")
            .and_then(|i| i.as_table())
            .ok_or("the plan has no [install]")?;
        let root = install
            .get("partition_root")
            .and_then(|r| r.as_table())
            .ok_or("the plan has no [install.partition_root]: it enters no root on a partition")?;
        let said = |key: &str| {
            root.get(key)
                .and_then(|v| v.as_str())
                .ok_or(format!("[install.partition_root] has no {key}"))
        };
        Ok(Declared {
            boot: plan_image(install, "boot")?,
            rootfs: plan_image(install, "rootfs")?,
            partition: said("partition")?.replace("{other}", slot),
            path: said("path")?.to_string(),
            overlay_mib: root
                .get("overlay_size_mib")
                .and_then(|v| v.as_integer())
                .and_then(|mib| u64::try_from(mib).ok())
                .ok_or("[install.partition_root] has no overlay_size_mib")?,
        })
    }
}

/// The plan's `[[install.image]]` of that name.
pub(crate) fn plan_image(install: &Table, name: &str) -> Result<Image, String> {
    let row = install
        .get("image")
        .and_then(|rows| rows.as_array())
        .into_iter()
        .flatten()
        .find(|row| row.get("name").and_then(|n| n.as_str()) == Some(name))
        .ok_or(format!("the plan has no [[install.image]] named {name}"))?;
    let said = |key: &str| {
        row.get(key)
            .and_then(|v| v.as_str())
            .map(str::to_string)
            .ok_or(format!("the plan's image {name} has no {key}"))
    };
    Ok(Image {
        file: said("file")?,
        sha256: said("sha256")?,
    })
}

/// What image-install sends over the image's telnet for the enter, read from its dry run.
#[derive(Debug, Clone, PartialEq)]
pub struct Enter {
    /// The lease's line: sent first, as image-install keeps the lease from the connection's answer.
    pub lease: String,
    /// The enter's lines in order. The last asks for the hand-over in the foreground: its status says whether
    /// the image took the ask (0), or refused it and why (the image's `switch_root` ends 2 with its reason);
    /// the hand-over itself stops the shell it was typed in, so a line never answered is the console's to judge.
    pub lines: Vec<String>,
    /// A line of this tool's own sent right before the hand-over, to see the enter fail: the root's init
    /// removed from the overlay ([`Enter::without_the_roots_init`]).
    pub made_up: Option<String>,
}

impl Enter {
    pub fn of(dry_run: &str, slot: &str) -> Result<Enter, String> {
        let lines: Vec<String> = dry_run
            .lines()
            .skip_while(|line| !line.starts_with("enter the root on "))
            .skip(1)
            .map_while(|line| line.strip_prefix(ON_THE_DEVICE))
            .map(|line| line.replace("{other}", slot))
            .collect();
        if lines.len() < 2 {
            return Err(
                "the dry run has no `enter the root on` line followed by its `on the device:` lines"
                    .into(),
            );
        }
        let lease = dry_run
            .lines()
            .find(|line| line.starts_with("the lease "))
            .and_then(|line| line.split_once("has taken over: "))
            .and_then(|(_, rest)| rest.split_once(" (then the lease lapses"))
            .map(|(line, _)| line.to_string())
            .ok_or("the dry run has no lease line with its command")?;
        Ok(Enter {
            lease,
            lines,
            made_up: None,
        })
    }

    /// The same enter into a made-up root without its init: the file the hand-over line names is removed
    /// from the overlay (its upper is a tmpfs: the partition is not written) before the hand-over is asked.
    /// How the hand-over line's refusal is seen.
    pub fn without_the_roots_init(mut self) -> Result<Enter, String> {
        let hand_over = self.lines.last().expect("an enter has lines");
        let [_, root, command] = hand_over.split_whitespace().collect::<Vec<_>>()[..] else {
            return Err(format!(
                "the hand-over line is not `switch_root ROOT COMMAND`: `{hand_over}`"
            ));
        };
        self.made_up = Some(format!("rm {root}{command}"));
        Ok(self)
    }

    /// The same enter with a word added to the overlay's options: how the check is seen to fail.
    pub fn with_overlay_option(mut self, word: &str) -> Result<Enter, String> {
        let line = self
            .lines
            .iter_mut()
            .find(|line| line.starts_with("mount -t overlay "))
            .ok_or("the enter has no `mount -t overlay` line")?;
        let options = overlay_options(line)
            .ok_or("the overlay line has no -o")?
            .to_string();
        *line = line.replace(&options, &format!("{options},{word}"));
        Ok(self)
    }

    /// Every line in the order it is sent: the lease, the enter up to the overlay, this tool's two reads (the
    /// partition's node, the mounts), its made-up line when it has one, then the hand-over.
    pub fn asked(&self, declared: &Declared) -> Vec<String> {
        let (last, before) = self.lines.split_last().expect("an enter has lines");
        std::iter::once(&self.lease)
            .chain(before)
            .cloned()
            .chain([node_read(&declared.partition), MOUNTS_READ.into()])
            .chain(self.made_up.clone())
            .chain([last.clone()])
            .collect()
    }
}

/// A read of this tool's own: the block device whose GPT name is the partition's, as the kernel says it.
fn node_read(partition: &str) -> String {
    format!("grep -lxF PARTNAME={partition} /sys/class/block/*/uevent")
}

fn overlay_options(line: &str) -> Option<&str> {
    let mut words = line.split_whitespace();
    words.find(|word| *word == "-o")?;
    words.next()
}

/// What a run left: the telnet shell's text (telnet's own bytes and carriage returns taken out), the serial
/// console's, and the partition's sum over its range of the disk before the machine started and after it ended.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Seen {
    pub telnet: String,
    pub console: String,
    pub sum_before: String,
    pub sum_after: String,
}

/// The text of a telnet stream: its commands taken out (RFC 854: IAC, then WILL/WONT/DO/DONT and an option,
/// or SB ... IAC SE, or one command byte), and carriage returns.
pub fn telnet_text(bytes: &[u8]) -> String {
    const IAC: u8 = 255;
    const SB: u8 = 250;
    const SE: u8 = 240;
    let mut text = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        match (bytes[at], bytes.get(at + 1)) {
            (IAC, Some(&SB)) => {
                let end = bytes[at..].windows(2).position(|pair| pair == [IAC, SE]);
                at = end.map_or(bytes.len(), |end| at + end + 2);
            }
            (IAC, Some(251..=254)) => at += 3,
            (IAC, Some(&IAC)) => {
                text.push(IAC);
                at += 2;
            }
            (IAC, _) => at += 2,
            (b'\r', _) => at += 1,
            (byte, _) => {
                text.push(byte);
                at += 1;
            }
        }
    }
    String::from_utf8_lossy(&text).into_owned()
}

/// The shell's answers in order: each line's exit status, and the text printed before it since the last
/// answer (the shell's echo of what was typed is in it; a line of output starts at the line's start).
pub fn answers(telnet: &str) -> Vec<(i32, Vec<&str>)> {
    let mut answers = Vec::new();
    let mut said = Vec::new();
    for line in telnet.lines() {
        let status = line
            .strip_prefix(END)
            .and_then(|rest| rest.trim().parse().ok());
        match status {
            Some(status) => answers.push((status, std::mem::take(&mut said))),
            None => said.push(line),
        }
    }
    answers
}

/// One check of a run: what it shows, and what was read or why it fails.
pub type Check = (&'static str, Result<String, String>);

/// Judge a run by what it left. Each check stands alone.
pub fn judge(enter: &Enter, declared: &Declared, seen: &Seen) -> Vec<Check> {
    vec![
        (
            "every line osfact sends for the enter ends 0 in the ramdisk's shell",
            every_line_ended_0(enter, declared, seen),
        ),
        (
            "the partition is mounted read-only and the overlay with the declared options",
            mounted_as_declared(enter, declared, seen),
        ),
        (
            "the hand-over line ends 0 in the ramdisk's shell, or is never answered",
            hand_over_taken(enter, declared, seen),
        ),
        ("the root's init is reached", root_init_reached(seen)),
        (
            "the partition is not written up to the root's init",
            not_written(declared, seen),
        ),
    ]
}

/// The hand-over line, asked in the foreground, was taken: it ended 0, or the shell was stopped by the
/// hand-over before it answered (then the console says whether PID 1 handed over). Any other status is the
/// image's refusal, given with the reason the image printed. A line never asked - an earlier one was not
/// answered with 0, so nothing after it was sent - is no pass.
fn hand_over_taken(enter: &Enter, declared: &Declared, seen: &Seen) -> Result<String, String> {
    let line = enter.lines.last().expect("an enter has lines");
    let before = enter.asked(declared).len() - 1;
    let mut answered = answers(&seen.telnet);
    if answered.len() < before {
        return Err(format!(
            "`{line}` was not asked: a line before it did not end 0 or was never answered"
        ));
    }
    if answered.len() == before {
        return Ok(format!(
            "`{line}` was not answered: the console says whether it handed over"
        ));
    }
    let (status, said) = answered.swap_remove(before);
    // what the shell printed for the line: not its prompt lines, which echo what was typed
    let said: Vec<&str> = said
        .into_iter()
        .filter(|line| !line.starts_with("~ # ") && !line.trim().is_empty())
        .collect();
    match status {
        0 => Ok(format!("`{line}` ended 0: {}", said.join("; "))),
        _ => Err(format!("ended {status}: `{line}`: {}", said.join("; "))),
    }
}

/// Every line before the hand-over ended 0. The hand-over's own line is [`hand_over_taken`]'s.
fn every_line_ended_0(enter: &Enter, declared: &Declared, seen: &Seen) -> Result<String, String> {
    let asked = enter.asked(declared);
    let before_the_hand_over = &asked[..asked.len() - 1];
    let answered = answers(&seen.telnet);
    for (line, (status, _)) in before_the_hand_over.iter().zip(&answered) {
        if *status != 0 {
            return Err(format!("ended {status}: `{line}`"));
        }
    }
    match before_the_hand_over.get(answered.len()) {
        Some(line) => Err(format!("never answered: `{line}`")),
        None => Ok(format!(
            "{} lines, each ended 0: the lease, the enter's {} before the hand-over, this tool's two reads{}",
            before_the_hand_over.len(),
            enter.lines.len() - 1,
            enter
                .made_up
                .as_ref()
                .map_or(String::new(), |line| format!(" and its made-up `{line}`"))
        )),
    }
}

/// One line of /proc/mounts: what is mounted, where, as what, with which options.
struct Mount<'a> {
    what: &'a str,
    at: &'a str,
    kind: &'a str,
    options: Vec<&'a str>,
}

/// What the shell printed for this tool's two reads: the partition's node, and /proc/mounts.
fn reads<'a>(
    enter: &Enter,
    declared: &Declared,
    seen: &'a Seen,
) -> Result<(String, Vec<Mount<'a>>), String> {
    let asked = enter.asked(declared);
    let answered = answers(&seen.telnet);
    let said = |sent: &str| {
        asked
            .iter()
            .position(|line| line == sent)
            .and_then(|n| answered.get(n))
            .map(|(_, said)| said)
            .ok_or(format!("never answered: `{sent}`"))
    };
    let nodes: Vec<&str> = said(&node_read(&declared.partition))?
        .iter()
        .filter_map(|line| {
            line.strip_prefix("/sys/class/block/")?
                .strip_suffix("/uevent")
        })
        .collect();
    let [node] = nodes[..] else {
        return Err(format!(
            "PARTNAME={} names {} block devices, not one: {nodes:?}",
            declared.partition,
            nodes.len()
        ));
    };
    let mounts = said(MOUNTS_READ)?
        .iter()
        .filter_map(|line| {
            let fields: Vec<&str> = line.split_whitespace().collect();
            match fields[..] {
                [what, at, kind, options, _, _] if !line.starts_with(char::is_whitespace) => {
                    Some(Mount {
                        what,
                        at,
                        kind,
                        options: options.split(',').collect(),
                    })
                }
                _ => None,
            }
        })
        .collect();
    Ok((format!("/dev/{node}"), mounts))
}

fn mounted_as_declared(enter: &Enter, declared: &Declared, seen: &Seen) -> Result<String, String> {
    let (node, mounts) = reads(enter, declared, seen)?;
    let sent = enter
        .lines
        .iter()
        .find(|line| line.starts_with("mount -t overlay "))
        .and_then(|line| overlay_options(line))
        .ok_or("the enter has no `mount -t overlay -o` line")?;
    let lower = sent
        .split(',')
        .find_map(|option| option.strip_prefix("lowerdir="))
        .ok_or("the overlay line names no lowerdir")?;
    let upper = sent
        .split(',')
        .find_map(|option| option.strip_prefix("upperdir="))
        .ok_or("the overlay line names no upperdir")?;
    let is_at = |place: &str| {
        mounts
            .iter()
            .rev()
            .find(|mount| mount.at == place)
            .ok_or(format!("/proc/mounts shows nothing at {place}"))
    };

    let lower_is = is_at(lower)?;
    if lower_is.what != node {
        return Err(format!(
            "{lower} holds {}, not {}'s node {node}",
            lower_is.what, declared.partition
        ));
    }
    if lower_is.kind != ROOT_FILE_SYSTEM || !lower_is.options.contains(&"ro") {
        return Err(format!(
            "the partition at {lower} is not {ROOT_FILE_SYSTEM} read-only: {} {:?}",
            lower_is.kind, lower_is.options
        ));
    }
    let root = is_at(&declared.path)?;
    if root.kind != "overlay" {
        return Err(format!(
            "{} is {}, not an overlay",
            declared.path, root.kind
        ));
    }
    if let Some(lost) = sent
        .split(',')
        .find(|option| !root.options.contains(option))
    {
        return Err(format!(
            "the overlay at {} lacks the option sent `{lost}`: {:?}",
            declared.path, root.options
        ));
    }
    let size = format!("size={}k", declared.overlay_mib * 1024);
    let upper_is_on_a_tmpfs_of_that_size = mounts.iter().any(|mount| {
        mount.kind == "tmpfs"
            && upper.starts_with(&format!("{}/", mount.at))
            && mount.options.contains(&size.as_str())
    });
    if !upper_is_on_a_tmpfs_of_that_size {
        return Err(format!(
            "the overlay's upper {upper} is not on a tmpfs of {size} ({} MiB declared)",
            declared.overlay_mib
        ));
    }
    Ok(format!(
        "{} is {node}, {ROOT_FILE_SYSTEM} read-only at {lower}; {} is an overlay with {sent}; its upper is on a tmpfs of {size}",
        declared.partition, declared.path
    ))
}

fn root_init_reached(seen: &Seen) -> Result<String, String> {
    if let Some(stayed) = seen
        .console
        .lines()
        .find(|line| line.contains("walleye-handover:") && line.contains(HAND_OVER_STAYED))
    {
        return Err(format!("the hand-over stayed in the ramdisk: {stayed}"));
    }
    seen.console
        .lines()
        .find(|line| line.contains("OpenRC") && line.contains(ROOT_INIT_SAYS))
        .map(|line| format!("the root's init said: {}", line.trim()))
        .ok_or(format!(
            "the console never shows the root's init (OpenRC's `{ROOT_INIT_SAYS}` line)"
        ))
}

/// The partition's sum over its range of the disk is the plan's rootfs before the machine starts and after
/// it is ended, which is when the root's init has said its first line: what the root does later, and a write
/// the machine had not yet put on its disk, are not in it.
fn not_written(declared: &Declared, seen: &Seen) -> Result<String, String> {
    if seen.sum_before != declared.rootfs.sha256 {
        return Err(format!(
            "the partition held {} before the run, not the plan's rootfs {}",
            seen.sum_before, declared.rootfs.sha256
        ));
    }
    if seen.sum_after != seen.sum_before {
        return Err(format!(
            "the partition was written: sha256 {} before, {} after",
            seen.sum_before, seen.sum_after
        ));
    }
    Ok(format!(
        "{}'s sha256 is {} before the machine started and when it was ended, the plan's rootfs",
        declared.partition, seen.sum_after
    ))
}
