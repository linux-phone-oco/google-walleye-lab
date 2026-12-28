//! `mark`, run whole against doctored disk files: each case says its outcome, whether anything was asked to write,
//! and how the way-out timer was left.

mod common;

use common::{qbootctl_says, said, Disk, Phone, Where};
use std::os::unix::fs::PermissionsExt;
use walleye_gpt::GB;
use walleye_slot_mark::walleye::{ACTIVE, SUCCESSFUL, UNBOOTABLE};

/// The run ended in `outcome`, with that exit status, and its report says so last.
fn ends(phone: &Phone, out: &std::process::Output, outcome: &str, code: i32) -> String {
    let report = phone.read("run/report.txt");
    assert_eq!(out.status.code(), Some(code), "{}", said(out));
    assert_eq!(
        report.lines().last(),
        Some(format!("OUTCOME {outcome}").as_str()),
        "{}",
        said(out)
    );
    report
}

fn asked_to_write(phone: &Phone) -> bool {
    phone.calls().iter().any(|c| c.starts_with("qbootctl -m"))
}

/// REFUSED: nothing asked to write, and the timer neither stopped nor set.
fn refused(phone: &Phone, why: &str) {
    let out = phone.mark();
    let report = ends(phone, &out, "REFUSED", 6);
    assert!(report.contains(why), "expected {why:?} in:\n{report}");
    assert!(!asked_to_write(phone), "{:?}", phone.calls());
    assert!(
        !phone
            .calls()
            .iter()
            .any(|c| c.starts_with("systemctl stop") || c.starts_with("systemd-run")),
        "{:?}",
        phone.calls()
    );
}

#[test]
fn a_good_mark_is_marked_and_the_timer_is_set_again() {
    let phone = Phone::new();
    let out = phone.mark();
    ends(&phone, &out, "MARKED", 0);
    assert_eq!(phone.timer(), "active");
    let calls = phone.calls();
    let at = |start: &str| {
        calls
            .iter()
            .position(|c| c.starts_with(start))
            .unwrap_or_else(|| panic!("no {start} in {calls:?}"))
    };
    assert!(at("systemctl stop walleye-keeper-way-out.timer") < at("qbootctl -m a"));
    // the reads after the write are of the flash: a sync after it, too
    assert!(at("qbootctl -m a") < calls.iter().rposition(|c| c.starts_with("sync")).unwrap());
    let set = at("systemd-run");
    assert!(at("qbootctl -m a") < set);
    assert_eq!(
        calls[set],
        "systemd-run --on-active=2400 --unit=walleye-keeper-way-out systemctl reboot"
    );
    assert_eq!(
        calls
            .iter()
            .filter(|c| c.starts_with("qbootctl -m"))
            .count(),
        1
    );
    // every disk flushed after the write, before the after-dumps
    let after_the_write = &calls[at("qbootctl -m a")..];
    for disk in ['a', 'b', 'c', 'd', 'e', 'f'] {
        let flush = format!(
            "blockdev --flushbufs {}",
            phone.at(&format!("disks/sd{disk}"))
        );
        assert!(
            after_the_write.contains(&flush),
            "no {flush} after the write"
        );
    }
    // private: the folder its owner's alone, the dumps and the report too
    let mode = |p: &str| std::fs::metadata(phone.at(p)).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode("run"), 0o700);
    for file in ["run/before.txt", "run/after.txt", "run/report.txt"] {
        assert_eq!(mode(file), 0o600, "{file}");
    }
    assert_ne!(phone.read("run/before.txt"), phone.read("run/after.txt"));
}

#[test]
fn an_unbootable_boot_a_is_refused() {
    let phone = Phone::new();
    let sda = Disk::new('a').slot("boot_a", Where::Primary, |b| b | UNBOOTABLE);
    phone.put('a', &sda);
    refused(&phone, "unbootable, which qbootctl -m would flip (bit 55)");
}

#[test]
fn a_boot_a_unbootable_in_the_backup_alone_is_refused() {
    let phone = Phone::new();
    phone.put(
        'a',
        &Disk::new('a').slot("boot_a", Where::Backup, |b| b | UNBOOTABLE),
    );
    refused(&phone, "boot_a, backup copy, is unbootable");
}

#[test]
fn a_boot_a_already_successful_is_refused() {
    let phone = Phone::new();
    phone.put(
        'a',
        &Disk::new('a').slot("boot_a", Where::Both, |b| b | SUCCESSFUL),
    );
    refused(&phone, "successful already");
}

#[test]
fn a_boot_a_not_active_is_refused() {
    let phone = Phone::new();
    phone.put(
        'a',
        &Disk::new('a').slot("boot_a", Where::Both, |b| b & !ACTIVE),
    );
    refused(&phone, "not active");
}

#[test]
fn a_backup_not_at_the_last_block_is_refused() {
    // the disk grew past the table: its last block holds no header
    let phone = Phone::new();
    let mut sda = Disk::new('a');
    sda.0.extend(vec![0u8; 8 * GB]);
    phone.put('a', &sda);
    refused(&phone, "backup GPT header has no EFI PART signature");
}
#[test]
fn a_backup_header_that_places_itself_elsewhere_is_refused() {
    // both headers name a block one before the last: right CRCs, yet not where the header lies
    let phone = Phone::new();
    let mut sda = Disk::new('a');
    let (primary, backup) = (GB, sda.0.len() - GB);
    let put =
        |img: &mut Vec<u8>, at: usize, v: u64| img[at..at + 8].copy_from_slice(&v.to_le_bytes());
    let here = walleye_gpt::le64(&sda.0, backup + 24) - 1;
    let entries = walleye_gpt::le64(&sda.0, backup + 72) - 1;
    put(&mut sda.0, primary + 32, here);
    put(&mut sda.0, backup + 24, here);
    // as many blocks before the header as before, so the dump still finds the entries where they lie
    put(&mut sda.0, backup + 72, entries);
    for header in [primary, backup] {
        sda.0[header + 16..header + 20].fill(0);
        let own = walleye_gpt::crc32(&sda.0[header..header + 92]);
        sda.0[header + 16..header + 20].copy_from_slice(&own.to_le_bytes());
    }
    phone.put('a', &sda);
    refused(&phone, "the disk's last is 63");
}

#[test]
fn a_broken_header_crc_is_refused() {
    let phone = Phone::new();
    let mut sda = Disk::new('a');
    let backup = sda.0.len() - GB;
    sda.0[backup + 40] ^= 1;
    phone.put('a', &sda);
    refused(&phone, "backup GPT header CRC is wrong");
}

#[test]
fn a_broken_entries_crc_is_refused() {
    let phone = Phone::new();
    let mut sda = Disk::new('a');
    sda.0[2 * GB + 60] ^= 1;
    phone.put('a', &sda);
    refused(&phone, "primary GPT entries CRC is wrong");
}

#[test]
fn copies_that_differ_are_refused() {
    let phone = Phone::new();
    phone.put('a', &Disk::new('a').rename("misc", "mist", Where::Backup));
    refused(&phone, "the primary and the backup differ in name");
}

#[test]
fn a_missing_label_is_refused() {
    let phone = Phone::new();
    phone.put('a', &Disk::new('a').rename("tz_b", "gone", Where::Both));
    refused(&phone, "tz_b must be on sda, once: it is on no disk");
}

#[test]
fn a_label_on_another_disk_too_is_refused() {
    let phone = Phone::new();
    phone.put('e', &Disk::new('e').rename("ssd", "abl_a", Where::Both));
    refused(&phone, "abl_a must be on sda, once: it is on sda, sde");
}

#[test]
fn a_pair_qbootctl_would_write_beside_the_plan_is_refused() {
    let phone = Phone::new();
    let sda =
        Disk::new('a')
            .rename("misc", "aop_a", Where::Both)
            .rename("persist", "aop_b", Where::Both);
    phone.put('a', &sda);
    refused(&phone, "aop_a and aop_b exist");
}

#[test]
fn a_disk_read_only_is_refused() {
    let phone = Phone::new();
    phone.state("getro", "1\n");
    refused(&phone, "read-only");
}

#[test]
fn a_timer_that_is_not_active_is_refused() {
    let phone = Phone::new();
    phone.state("timer", "inactive\n");
    refused(&phone, "walleye-keeper-way-out.timer reads \"inactive\"");
}

#[test]
fn a_qbootctl_that_reads_otherwise_is_refused() {
    let phone = Phone::new();
    phone.state("says-before", &qbootctl_says(1, 1, 1));
    refused(&phone, "qbootctl does not read slot a");
}

#[test]
fn a_second_run_writes_over_nothing() {
    let phone = Phone::new();
    ends(&phone, &phone.mark(), "MARKED", 0);
    let kept = (phone.read("run/before.txt"), phone.read("run/report.txt"));
    let out = phone.mark();
    assert_eq!(out.status.code(), Some(6), "{}", said(&out));
    assert!(said(&out).contains("OUTCOME REFUSED"));
    assert_eq!(
        kept,
        (phone.read("run/before.txt"), phone.read("run/report.txt"))
    );
    assert_eq!(
        phone
            .calls()
            .iter()
            .filter(|c| c.starts_with("qbootctl -m"))
            .count(),
        1
    );
}

/// Written, and judged `outcome`; for a stop the timer stays stopped.
fn written(phone: &Phone, outcome: &str, code: i32, why: &str) {
    let out = phone.mark();
    let report = ends(phone, &out, outcome, code);
    assert!(report.contains(why), "expected {why:?} in:\n{report}");
    assert!(asked_to_write(phone));
    let set = phone.calls().iter().any(|c| c.starts_with("systemd-run"));
    let good = outcome == "NOT WRITTEN";
    assert_eq!(set, good, "{:?}", phone.calls());
    assert_eq!(phone.timer(), if good { "active" } else { "inactive" });
}

#[test]
fn an_after_equal_to_the_before_is_not_written() {
    let phone = Phone::new();
    phone.writes(&Disk::new('a'));
    phone.state("mark-exit", "1");
    written(&phone, "NOT WRITTEN", 2, "qbootctl: exit 1");
}

#[test]
fn one_copy_marked_and_the_other_not_is_partly() {
    let phone = Phone::new();
    phone.writes(&Disk::new('a').marked(Where::Primary));
    written(&phone, "PARTLY", 3, "backup copy: boot_a is not successful");
}

#[test]
fn an_entry_of_the_16_left_unmarked_is_partly() {
    let phone = Phone::new();
    let sda = Disk::new('a')
        .marked(Where::Both)
        .slot("modem_a", Where::Both, |b| b & !SUCCESSFUL);
    phone.writes(&sda);
    written(&phone, "PARTLY", 3, "modem_a is not successful");
}

#[test]
fn a_whole_mark_qbootctl_says_it_failed_is_partly() {
    let phone = Phone::new();
    phone.state("mark-exit", "1");
    written(&phone, "PARTLY", 3, "qbootctl's write exited not 0");
}

#[test]
fn a_whole_mark_qbootctl_does_not_read_is_partly() {
    let phone = Phone::new();
    phone.state("says-after", &qbootctl_says(1, 0, 1));
    written(&phone, "PARTLY", 3, "both copies hold the mark, but");
}

#[test]
fn a_second_bit_changed_is_other_bytes() {
    let phone = Phone::new();
    let sda = Disk::new('a')
        .marked(Where::Both)
        .slot("boot_b", Where::Both, |b| b ^ 0x01);
    phone.writes(&sda);
    written(&phone, "OTHER BYTES CHANGED", 4, "(boot_b): slot byte");
}

#[test]
fn bit_55_flipped_is_other_bytes() {
    let phone = Phone::new();
    let sda = Disk::new('a')
        .marked(Where::Both)
        .slot("abl_a", Where::Both, |b| b | UNBOOTABLE);
    phone.writes(&sda);
    written(&phone, "OTHER BYTES CHANGED", 4, "(abl_a): slot byte");
}

#[test]
fn a_successful_bit_cleared_is_other_bytes() {
    let phone = Phone::new();
    let sda = Disk::new('a')
        .marked(Where::Both)
        .slot("boot_b", Where::Primary, |b| b & !SUCCESSFUL);
    phone.writes(&sda);
    written(&phone, "OTHER BYTES CHANGED", 4, "(boot_b): slot byte");
}

#[test]
fn a_changed_name_is_other_bytes() {
    let phone = Phone::new();
    phone.writes(
        &Disk::new('a')
            .marked(Where::Both)
            .rename("misc", "mist", Where::Both),
    );
    written(&phone, "OTHER BYTES CHANGED", 4, "entry");
}

#[test]
fn a_byte_of_another_disk_changed_is_other_bytes() {
    let phone = Phone::new();
    let sdf = phone.at("disks/sdf");
    // the stand-in's write also touches sdf: the mark must never reach it
    let mut touched = Disk::new('f');
    touched.0[100] = 1;
    std::fs::write(phone.at("state/sdf"), &touched.0).unwrap();
    let qbootctl = phone
        .read("bin/qbootctl")
        .replace(": >", &format!("cp {} {sdf}\n  : >", phone.at("state/sdf")));
    std::fs::write(phone.at("bin/qbootctl"), qbootctl).unwrap();
    written(
        &phone,
        "OTHER BYTES CHANGED",
        4,
        "sdf dump block 0 byte 100",
    );
}

#[test]
fn a_death_after_the_write_leaves_the_timer_stopped_and_no_outcome() {
    let phone = Phone::new();
    phone.state("flush-fails", "");
    let out = phone.mark();
    assert_eq!(out.status.code(), Some(70), "{}", said(&out));
    let report = phone.read("run/report.txt");
    assert!(!report.contains("OUTCOME"), "{report}");
    assert!(report.contains("DIED after the mark was asked"), "{report}");
    assert_eq!(phone.timer(), "inactive");
    assert!(!phone.calls().iter().any(|c| c.starts_with("systemd-run")));
}

#[test]
fn a_write_said_done_with_nothing_changed_is_partly() {
    let phone = Phone::new();
    phone.writes(&Disk::new('a'));
    written(&phone, "PARTLY", 3, "exited 0 and no dumped byte changed");
}

#[test]
fn a_successful_bit_on_a_b_entry_is_other_bytes() {
    let phone = Phone::new();
    let sda = Disk::new('a')
        .marked(Where::Both)
        .slot("tz_b", Where::Both, |b| b | SUCCESSFUL);
    phone.writes(&sda);
    written(&phone, "OTHER BYTES CHANGED", 4, "(tz_b): slot byte");
}

#[test]
fn a_successful_bit_on_an_entry_without_slots_is_other_bytes() {
    let phone = Phone::new();
    let sda = Disk::new('a')
        .marked(Where::Both)
        .slot("misc", Where::Both, |b| b | SUCCESSFUL);
    phone.writes(&sda);
    written(&phone, "OTHER BYTES CHANGED", 4, "(misc): slot byte");
}

#[test]
fn a_changed_disk_guid_is_other_bytes() {
    let phone = Phone::new();
    phone.writes(
        &Disk::new('a')
            .marked(Where::Both)
            .header_byte(60, Where::Both),
    );
    written(&phone, "OTHER BYTES CHANGED", 4, "header, byte 60");
}

#[test]
fn copies_that_differ_in_an_id_or_a_place_alone_are_refused() {
    for (offset, what) in [
        (3, "type GUID"),
        (20, "unique GUID"),
        (32, "first LBA"),
        (40, "last LBA"),
    ] {
        let phone = Phone::new();
        phone.put(
            'a',
            &Disk::new('a').entry_byte("misc", offset, Where::Backup),
        );
        refused(
            &phone,
            &format!("the primary and the backup differ in {what}"),
        );
    }
}

#[test]
fn headers_that_do_not_name_each_other_are_refused() {
    let phone = Phone::new();
    // the primary says its backup is one block before where it is
    phone.put('a', &Disk::new('a').header_byte(32, Where::Primary));
    refused(&phone, "do not name each other");
}

#[test]
fn a_partlabel_that_leads_elsewhere_is_refused() {
    let phone = Phone::new();
    std::fs::write(phone.at("disks/sdb1"), "").unwrap();
    phone.label("boot_a", "sdb1");
    refused(&phone, "boot_a does not lead to a partition of sda");
}

#[test]
fn a_partlabel_that_is_missing_is_refused() {
    let phone = Phone::new();
    phone.label("modem_b", "");
    refused(&phone, "modem_b does not lead to a partition of sda");
}

#[test]
fn a_partlabel_pair_qbootctl_would_write_is_refused() {
    let phone = Phone::new();
    phone.label("aop_a", "sda1");
    phone.label("aop_b", "sda2");
    refused(&phone, "by-partlabel has aop_a and aop_b");
}

/// REFUSED after the stop was asked: the timer's state said, nothing written.
fn refused_at_the_stop(phone: &Phone, outcome: &str, code: i32) {
    let out = phone.mark();
    ends(phone, &out, outcome, code);
    assert!(!asked_to_write(phone), "{:?}", phone.calls());
}

#[test]
fn a_timer_still_active_after_its_stop_is_refused_before_the_write() {
    let phone = Phone::new();
    phone.state("stop-does-nothing", "");
    refused_at_the_stop(&phone, "REFUSED", 6);
    assert_eq!(phone.timer(), "active");
}

#[test]
fn a_stop_that_fails_after_stopping_sets_the_timer_again() {
    let phone = Phone::new();
    phone.state("stop-exits-1", "");
    refused_at_the_stop(&phone, "REFUSED", 6);
    assert_eq!(phone.timer(), "active");
    assert!(phone.calls().iter().any(|c| c.starts_with("systemd-run")));
}

#[test]
fn a_timer_state_that_cannot_be_read_after_the_stop_is_no_stop() {
    let phone = Phone::new();
    phone.state("silent-after-stop", "");
    refused_at_the_stop(&phone, "REFUSED, TIMER NOT SET", 5);
}

#[test]
fn a_timer_that_cannot_be_set_again_is_said_in_the_last_line_and_the_status() {
    let phone = Phone::new();
    phone.state("systemd-run-fails", "");
    let out = phone.mark();
    let report = ends(&phone, &out, "MARKED, TIMER NOT SET", 5);
    assert!(report.contains("NOT SET AGAIN"), "{report}");
    assert_eq!(phone.timer(), "inactive");
}

#[test]
fn a_stdout_that_takes_nothing_costs_the_run_nothing() {
    let phone = Phone::new();
    let full = std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .unwrap();
    let out = phone
        .command(&[
            "mark",
            "--disks",
            &phone.at("disks"),
            "--dir",
            &phone.at("run"),
            "--qbootctl",
            &phone.at("bin/qbootctl"),
        ])
        .stdout(full)
        .status()
        .unwrap();
    assert_eq!(out.code(), Some(0));
    assert!(phone.read("run/report.txt").ends_with("OUTCOME MARKED\n"));
}
