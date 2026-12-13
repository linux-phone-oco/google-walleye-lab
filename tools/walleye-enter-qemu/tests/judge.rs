//! The judge on what three real runs left (research/walleye-bootimage/2026-12-13-switch-root-foreground: `pass`,
//! the enter as the pinned osfact sends it, its hand-over line in the foreground; `made-up-option`, the overlay
//! line with `walleye-made-up` added; `no-root-init`, the root's init removed from the overlay before the
//! hand-over is asked), and the readers on what they read on the lab: the reviewed plan
//! and the pinned osfact's dry run of it, both in that folder. Each failing case is the passing run with one thing
//! of its text changed, named in the test. No QEMU here: tests/in_qemu.rs runs the machine, and with it
//! the readers of the real boot image.

use walleye_enter_qemu::{
    answers, archive_of, boot_parts, judge, telnet_text, Declared, Enter, Seen, HAND_OVER_STAYED,
};

const PLAN: &str = include_str!(
    "../../../research/walleye-bootimage/2026-12-13-switch-root-foreground/install-steps.toml"
);
const DRY_RUN: &str = include_str!(
    "../../../research/walleye-bootimage/2026-12-13-switch-root-foreground/dry-run.txt"
);

macro_rules! left_by {
    ($run:literal) => {
        (
            include_str!(concat!(
                "../../../research/walleye-bootimage/2026-12-13-switch-root-foreground/",
                $run,
                "/sent.txt"
            )),
            seen(
                include_str!(concat!(
                    "../../../research/walleye-bootimage/2026-12-13-switch-root-foreground/",
                    $run,
                    "/telnet.txt"
                )),
                include_str!(concat!(
                    "../../../research/walleye-bootimage/2026-12-13-switch-root-foreground/",
                    $run,
                    "/console.txt"
                )),
                include_str!(concat!(
                    "../../../research/walleye-bootimage/2026-12-13-switch-root-foreground/",
                    $run,
                    "/partition.txt"
                )),
            ),
        )
    };
}

fn seen(telnet: &str, console: &str, partition: &str) -> Seen {
    let sum = |word: &str| {
        partition
            .lines()
            .find_map(|line| line.strip_prefix(word))
            .unwrap()
            .trim()
            .to_string()
    };
    Seen {
        telnet: telnet.into(),
        console: console.into(),
        sum_before: sum("before "),
        sum_after: sum("after "),
    }
}

fn declared() -> Declared {
    Declared::of(&PLAN.parse().unwrap(), "b").unwrap()
}

fn enter() -> Enter {
    Enter::of(DRY_RUN, "b").unwrap()
}

const LINES: &str = "every line osfact sends for the enter ends 0 in the ramdisk's shell";
const MOUNTS: &str = "the partition is mounted read-only and the overlay with the declared options";
const HAND_OVER: &str = "the hand-over line ends 0 in the ramdisk's shell, or is never answered";
const INIT: &str = "the root's init is reached";
const WRITTEN: &str = "the partition is not written up to the root's init";

/// The checks that fail, each with its reason.
fn failing(enter: &Enter, seen: &Seen) -> Vec<(&'static str, String)> {
    judge(enter, &declared(), seen)
        .into_iter()
        .filter_map(|(name, found)| Some((name, found.err()?)))
        .collect()
}

/// The passing run with its text changed; `from` must be in it, or the case changes nothing.
fn pass_with(change: impl Fn(&mut Seen)) -> Seen {
    let (_, mut seen) = left_by!("pass");
    let before = seen.clone();
    change(&mut seen);
    assert_ne!(seen, before, "the case changed nothing of the run");
    seen
}

/// The one check that fails, and that its reason holds `why`.
fn fails_only(seen: &Seen, check: &str, why: &str) {
    let failing = failing(&enter(), seen);
    let [(name, reason)] = &failing[..] else {
        panic!("not one failing check: {failing:?}")
    };
    assert_eq!(*name, check);
    assert!(reason.contains(why), "{reason}");
}

#[test]
fn the_plan_declares_the_partition_root() {
    let declared = declared();
    assert_eq!(declared.partition, "system_b");
    assert_eq!(declared.path, "/mm");
    assert_eq!(declared.overlay_mib, 400);
    assert!(declared.boot.sha256.starts_with("9cc8c10a"));
    assert!(declared.rootfs.sha256.starts_with("8b06d486"));
    assert!(Declared::of(&PLAN.parse().unwrap(), "c").is_err());
}

#[test]
fn the_enter_is_the_dry_runs_lines_with_the_slot_in_them() {
    let enter = enter();
    assert_eq!(enter.lines.len(), 6);
    assert_eq!(enter.lines[0], "mkdir -p /mm.lower /mm.overlay /mm");
    assert!(enter.lines[1].contains("PARTNAME=system_b") && !enter.lines[1].contains("{other}"));
    assert_eq!(enter.lines[5], "switch_root /mm /sbin/init");
    assert_eq!(
        enter.lease,
        "mkdir -p /run/walleye && echo $(( $(cut -d. -f1 /proc/uptime) + 90 )) > /run/walleye/lease"
    );
    assert!(Enter::of("enter the root on system_b\nwait", "b").is_err());
}

#[test]
fn the_run_that_passed_sent_the_reviewed_dry_runs_lines() {
    let (sent, _) = left_by!("pass");
    assert_eq!(sent.lines().collect::<Vec<_>>(), enter().asked(&declared()));
}

#[test]
fn the_run_as_osfact_sends_it_passes_every_check() {
    let (_, seen) = left_by!("pass");
    assert_eq!(failing(&enter(), &seen), []);
}

#[test]
fn a_made_up_overlay_option_fails_at_its_line() {
    let (sent, seen) = left_by!("made-up-option");
    let enter = enter().with_overlay_option("walleye-made-up").unwrap();
    assert_eq!(sent.lines().collect::<Vec<_>>(), enter.asked(&declared()));
    let failing = failing(&enter, &seen);
    let names: Vec<&str> = failing.iter().map(|(name, _)| *name).collect();
    assert_eq!(names, [LINES, MOUNTS, HAND_OVER, INIT]);
    let why = &failing[0].1;
    assert!(
        why.starts_with("ended 255: `mount -t overlay ") && why.contains(",walleye-made-up "),
        "{why}"
    );
    // nothing after the failing line was sent: the hand-over was never asked, which is no pass
    assert!(
        failing[2]
            .1
            .starts_with("`switch_root /mm /sbin/init` was not asked"),
        "{}",
        failing[2].1
    );
}

#[test]
fn a_partition_whose_sum_moved_is_written() {
    let seen = pass_with(|seen| seen.sum_after = seen.sum_after.replace('8', "9"));
    fails_only(&seen, WRITTEN, "the partition was written");
}

#[test]
fn a_partition_that_is_not_the_plans_rootfs_fails() {
    let seen = pass_with(|seen| {
        seen.sum_before = seen.sum_before.replace('8', "9");
        seen.sum_after = seen.sum_before.clone();
    });
    fails_only(&seen, WRITTEN, "not the plan's rootfs");
}

#[test]
fn a_lower_mounted_for_writing_fails() {
    let seen = pass_with(|seen| {
        seen.telnet = seen
            .telnet
            .replace(" /mm.lower ext4 ro,", " /mm.lower ext4 rw,")
    });
    fails_only(&seen, MOUNTS, "is not ext4 read-only");
}

#[test]
fn a_lower_that_is_another_device_fails() {
    let seen = pass_with(|seen| {
        seen.telnet = seen
            .telnet
            .replace("/dev/vda2 /mm.lower ", "/dev/vda1 /mm.lower ")
    });
    fails_only(&seen, MOUNTS, "not system_b's node /dev/vda2");
}

#[test]
fn a_lower_of_another_file_system_fails() {
    let seen = pass_with(|seen| {
        seen.telnet = seen
            .telnet
            .replace(" /mm.lower ext4 ro,", " /mm.lower vfat ro,")
    });
    fails_only(&seen, MOUNTS, "is not ext4 read-only");
}

#[test]
fn a_name_that_two_devices_carry_fails() {
    let seen = pass_with(|seen| {
        seen.telnet = seen.telnet.replace(
            "/sys/class/block/vda2/uevent\n",
            "/sys/class/block/vda1/uevent\n/sys/class/block/vda2/uevent\n",
        )
    });
    fails_only(&seen, MOUNTS, "names 2 block devices, not one");
}

#[test]
fn mounts_that_were_never_read_fail() {
    let seen = pass_with(|seen| {
        let from = seen.telnet.find("~ # cat /proc/mounts").unwrap();
        seen.telnet.truncate(from);
    });
    let failing = failing(&enter(), &seen);
    assert_eq!(
        failing,
        [
            (LINES, "never answered: `cat /proc/mounts`".to_string()),
            (MOUNTS, "never answered: `cat /proc/mounts`".to_string()),
            (
                HAND_OVER,
                "`switch_root /mm /sbin/init` was not asked: a line before it did not end 0 or was never answered"
                    .to_string()
            )
        ]
    );
}

#[test]
fn a_mount_line_outside_the_read_of_the_mounts_is_not_read() {
    // the overlay's line of /proc/mounts taken out of the read's answer and put after the hand-over's
    let seen = pass_with(|seen| {
        let line = seen
            .telnet
            .lines()
            .find(|line| line.starts_with("overlay /mm overlay "))
            .unwrap()
            .to_string();
        seen.telnet = seen.telnet.replace(&format!("{line}\n"), "") + &line + "\n";
    });
    fails_only(&seen, MOUNTS, "/proc/mounts shows nothing at /mm");
}

#[test]
fn an_overlay_of_another_size_fails() {
    let seen = pass_with(|seen| seen.telnet = seen.telnet.replace("size=409600k", "size=204800k"));
    fails_only(&seen, MOUNTS, "is not on a tmpfs of size=409600k");
}

#[test]
fn an_overlay_without_an_option_sent_fails() {
    let seen = pass_with(|seen| {
        seen.telnet = seen
            .telnet
            .replace(",upperdir=/mm.overlay/upper,", ",upperdir=/elsewhere,")
    });
    fails_only(
        &seen,
        MOUNTS,
        "lacks the option sent `upperdir=/mm.overlay/upper`",
    );
}

#[test]
fn a_console_without_the_roots_init_fails() {
    let seen = pass_with(|seen| seen.console = seen.console.replace("is starting up Linux", ""));
    fails_only(&seen, INIT, "never shows the root's init");
}

#[test]
fn a_hand_over_that_stayed_fails() {
    // the words are walleye-handover's own (its `stay`), read here from the file the ramdisk packs
    let handover = include_str!("../../../build/initramfs-osfact-display/walleye-handover");
    assert!(handover.contains(&format!("- {HAND_OVER_STAYED}, the window ends the run")));
    let seen = pass_with(|seen| {
        seen.console.push_str(&format!(
            "walleye-handover: mount --move /proc /mm/proc failed - {HAND_OVER_STAYED}, the window ends the run\n"
        ))
    });
    fails_only(&seen, INIT, "the hand-over stayed in the ramdisk");
}

#[test]
fn a_root_without_its_init_fails_at_the_hand_over_line_with_the_images_reason() {
    let (sent, seen) = left_by!("no-root-init");
    let enter = enter().without_the_roots_init().unwrap();
    assert_eq!(enter.made_up.as_deref(), Some("rm /mm/sbin/init"));
    assert_eq!(sent.lines().collect::<Vec<_>>(), enter.asked(&declared()));
    let failing = failing(&enter, &seen);
    let names: Vec<&str> = failing.iter().map(|(name, _)| *name).collect();
    assert_eq!(names, [HAND_OVER, INIT]);
    // the reason is the image's own words (build/initramfs-osfact-display/walleye-switch-root, its `say`)
    assert_eq!(
        failing[0].1,
        "ended 2: `switch_root /mm /sbin/init`: walleye-switch-root: /mm/sbin/init is not an executable of the root (/mm/sbin/init)"
    );
    // the made-up line itself ended 0 and is said with the lines sent, and the partition was not written by it
    let judged = judge(&enter, &declared(), &seen);
    assert!(judged
        .iter()
        .any(|(name, found)| *name == WRITTEN && found.is_ok()));
    let lines = judged.iter().find(|(name, _)| *name == LINES).unwrap();
    assert_eq!(
        lines.1.as_deref(),
        Ok("9 lines, each ended 0: the lease, the enter's 5 before the hand-over, this tool's two reads and its made-up `rm /mm/sbin/init`")
    );
}

#[test]
fn a_hand_over_line_that_ends_with_another_status_fails_though_the_console_shows_the_init() {
    let seen = pass_with(|seen| {
        let cut = seen.telnet.rfind("walleye-enter-end 0").unwrap();
        seen.telnet.replace_range(cut.., "walleye-enter-end 1\n");
    });
    fails_only(&seen, HAND_OVER, "ended 1: `switch_root /mm /sbin/init`");
}

#[test]
fn a_hand_over_line_never_answered_is_left_to_the_console() {
    let seen = pass_with(|seen| {
        let cut = seen.telnet.rfind("walleye-enter-end 0").unwrap();
        seen.telnet.truncate(cut);
    });
    assert_eq!(failing(&enter(), &seen), []);
}

#[test]
fn the_end_word_counts_only_at_a_lines_start() {
    // the shell's echo of the typed line, as telnet.txt of the kept runs shows it, then the answer; an end
    // word inside a line of output is output
    let heard =
        "~ # echo \"walleye-\"\"enter-end $?\"\nwalleye-enter-end 0\nsaid: walleye-enter-end 7\n";
    let answered = answers(heard);
    assert_eq!(answered.len(), 1);
    assert_eq!(answered[0].0, 0);
    let (_, kept) = left_by!("pass");
    assert!(kept
        .telnet
        .contains("~ # echo \"walleye-\"\"enter-end $?\"\nwalleye-enter-end 0\n"));
}

#[test]
fn telnets_own_bytes_are_taken_out() {
    // RFC 854: IAC DO ECHO, IAC SB ... IAC SE, a doubled IAC is the byte itself (not UTF-8: shown replaced)
    let stream = [
        255, 253, 1, b'a', b'\r', b'\n', 255, 250, 24, 1, 255, 240, b'b', 255, 255, b'c',
    ];
    assert_eq!(telnet_text(&stream), "a\nb\u{fffd}c");
}

#[test]
fn a_boot_image_gives_its_kernel_and_ramdisk() {
    // a header as mkbootimg's bootimg.h lays it: kernel_size at 8, ramdisk_size at 16, page_size at 36;
    // the pages of 64 bytes: the header, a kernel of 70 bytes over two pages, the ramdisk on the fourth
    let mut image = vec![0u8; 64 * 5];
    image[..8].copy_from_slice(b"ANDROID!");
    image[8..12].copy_from_slice(&70u32.to_le_bytes());
    image[16..20].copy_from_slice(&3u32.to_le_bytes());
    image[36..40].copy_from_slice(&64u32.to_le_bytes());
    image[64 + 69] = b'k';
    image[192..195].copy_from_slice(b"rd!");
    let (kernel, ramdisk) = boot_parts(&image).unwrap();
    assert_eq!((kernel.len(), kernel[69], ramdisk), (70, b'k', &b"rd!"[..]));
    assert!(boot_parts(&image[..40]).is_err());
    assert!(boot_parts(b"not an image").is_err());
}

#[test]
fn the_added_archive_is_one_file_and_its_trailer() {
    let archive = archive_of("qemu-init", 0o100755, b"#!x\n");
    assert_eq!(&archive[..6], b"070701");
    assert_eq!(archive.len() % 4, 0);
    let text = String::from_utf8_lossy(&archive);
    assert!(
        text.contains("qemu-init\0") && text.contains("#!x\n") && text.contains("TRAILER!!!\0")
    );
    // c_mode, the second field; c_filesize, the seventh
    assert_eq!(&archive[14..22], b"000081ed");
    assert_eq!(&archive[54..62], b"00000004");
}
