//! The judges on two kept dumps (`judge flash|mark|restart`, `restart`, `check`), through the program.

mod common;

use common::{said, Disk, Phone, Where};
use walleye_slot_mark::walleye::{ACTIVE, PRIORITY, SUCCESSFUL, TRIES, UNBOOTABLE};

/// `judge KIND` of the tables before and after `change`: exit status and print.
fn judged(kind: &str, start: impl Fn(&Phone), change: impl Fn(&Phone)) -> (Option<i32>, String) {
    let phone = Phone::new();
    start(&phone);
    let before = phone.dumped("before.txt");
    change(&phone);
    let after = phone.dumped("after.txt");
    let out = phone.run(&["judge", kind, "--before", &before, "--after", &after]);
    (out.status.code(), said(&out))
}

fn marked(phone: &Phone) {
    phone.put('a', &Disk::new('a').marked(Where::Both));
}

fn sda(phone: &Phone, change: impl Fn(Disk) -> Disk) {
    phone.put('a', &change(phone.disk('a')));
}

fn passes(r: (Option<i32>, String)) {
    assert_eq!(r.0, Some(0), "{}", r.1);
    assert!(r.1.contains("JUDGE PASS"), "{}", r.1);
}

fn stops(r: (Option<i32>, String), why: &str) {
    assert_eq!(r.0, Some(6), "{}", r.1);
    assert!(r.1.contains(why) && r.1.contains("JUDGE STOP"), "{}", r.1);
}

#[test]
fn the_restart_may_change_the_tries_of_ab_entries() {
    passes(judged("restart", marked, |p| {
        sda(p, |d| d.slot("boot_a", Where::Both, |b| b & !TRIES | 0x30))
    }));
}

#[test]
fn a_priority_changed_after_the_restart_stops() {
    stops(
        judged("restart", marked, |p| {
            sda(p, |d| {
                d.slot("boot_a", Where::Both, |b| b & !PRIORITY | 0x02)
            })
        }),
        "(boot_a): slot byte",
    );
}

#[test]
fn a_tries_change_on_an_entry_without_slots_stops() {
    stops(
        judged("restart", marked, |p| {
            sda(p, |d| d.slot("misc", Where::Both, |b| b ^ 0x08))
        }),
        "(misc): slot byte",
    );
}

#[test]
fn a_table_that_is_not_whole_stops_each_judge_of_a_restart_or_flash() {
    // the primary header's CRC field alone: a place every judge allows to change, in a table that is no longer whole
    for kind in ["restart", "flash"] {
        stops(
            judged(kind, marked, |p| {
                let mut d = p.disk('a');
                d.0[walleye_gpt::GB + 16] ^= 1;
                p.put('a', &d);
            }),
            "after, sda: the primary GPT header CRC is wrong",
        );
    }
}

#[test]
fn a_boot_a_no_longer_successful_stops() {
    stops(
        judged("restart", marked, |p| {
            sda(p, |d| d.slot("boot_a", Where::Both, |b| b & !SUCCESSFUL))
        }),
        "boot_a reads",
    );
}

#[test]
fn a_boot_b_unbootable_after_the_restart_stops() {
    let bad = |p: &Phone| {
        sda(p, |d| d.slot("boot_b", Where::Both, |b| b | UNBOOTABLE));
    };
    // unbootable before and after: nothing differs, and it is still asked outright
    stops(
        judged(
            "restart",
            |p| {
                marked(p);
                bad(p);
            },
            |_| {},
        ),
        "boot_b reads",
    );
}

#[test]
fn another_disk_changed_after_the_restart_stops() {
    stops(
        judged("restart", marked, |p| {
            let mut sde = p.disk('e');
            sde.0[200] ^= 1;
            p.put('e', &sde);
        }),
        "sde dump block 0 byte 200",
    );
}

#[test]
fn the_flash_may_change_boot_as_slot_byte_alone() {
    passes(judged(
        "flash",
        |_| {},
        |p| sda(p, |d| d.slot("boot_a", Where::Both, |_| 0x3f ^ 0x08)),
    ));
    stops(
        judged(
            "flash",
            |_| {},
            |p| sda(p, |d| d.slot("system_a", Where::Both, |b| b | SUCCESSFUL)),
        ),
        "(system_a): slot byte",
    );
    stops(
        judged(
            "flash",
            |_| {},
            |p| {
                let mut sdd = p.disk('d');
                sdd.0[10] ^= 1;
                p.put('d', &sdd);
            },
        ),
        "sdd dump block 0 byte 10",
    );
}

#[test]
fn the_mark_judge_names_the_outcome_of_two_dumps() {
    let (code, print) = judged("mark", |_| {}, marked);
    assert_eq!(code, Some(0), "{print}");
    assert!(print.contains("BYTES MARKED"), "{print}");
    let (code, print) = judged("mark", |_| {}, |_| {});
    assert_eq!(code, Some(2), "{print}");
    assert!(print.contains("BYTES NOT WRITTEN"), "{print}");
    let (code, print) = judged(
        "mark",
        |_| {},
        |p| p.put('a', &Disk::new('a').marked(Where::Backup)),
    );
    assert_eq!(code, Some(3), "{print}");
}

#[test]
fn restart_reads_the_disks_and_judges_against_the_kept_dumps() {
    let phone = Phone::new();
    marked(&phone);
    let after_mark = phone.dumped("after.txt");
    sda(&phone, |d| {
        d.slot("boot_a", Where::Both, |b| b & !TRIES | 0x30)
    });
    let out = phone.run(&[
        "restart",
        "--disks",
        &phone.at("disks"),
        "--against",
        &after_mark,
        "--out",
        &phone.at("restart.txt"),
    ]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(phone.read("restart.txt").starts_with("sda "));
}

#[test]
fn check_passes_sound_tables_and_stops_on_a_missing_label() {
    let phone = Phone::new();
    let good = phone.dumped("good.txt");
    let out = phone.run(&["check", "--dumps", &good]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    phone.put('a', &Disk::new('a').rename("vendor_a", "gone", Where::Both));
    let bad = phone.dumped("bad.txt");
    let out = phone.run(&["check", "--dumps", &bad]);
    stops((out.status.code(), said(&out)), "vendor_a must be on sda");
}

#[test]
fn check_names_the_slot_bits_the_two_copies_differ_in_and_still_passes() {
    let phone = Phone::new();
    sda(&phone, |d| {
        d.slot("boot_a", Where::Backup, |b| b & !PRIORITY | 0x01)
            .slot("boot_b", Where::Backup, |b| b & !(SUCCESSFUL | TRIES))
            .slot("system_a", Where::Backup, |b| b & !ACTIVE | UNBOOTABLE)
            .slot("misc", Where::Backup, |b| b | SUCCESSFUL)
    });
    phone.put(
        'b',
        &Disk::new('b').slot("xbl_a", Where::Primary, |b| b | 0x08),
    );
    let kept = phone.dumped("kept.txt");
    let out = phone.run(&["check", "--dumps", &kept]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    // the whole print, the lines before the verdict: the label and the bits' names, never a value of the entry
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "sda boot_a: primary and backup differ in priority\n\
         sda boot_b: primary and backup differ in successful, tries\n\
         sda system_a: primary and backup differ in active, unbootable\n\
         sdb xbl_a: primary and backup differ in tries\n\
         JUDGE PASS\n"
    );
}

#[test]
fn check_names_the_differing_slot_bits_where_it_stops_too() {
    let phone = Phone::new();
    sda(&phone, |d| {
        d.rename("vendor_a", "gone", Where::Both)
            .slot("boot_a", Where::Backup, |b| b ^ TRIES)
    });
    let kept = phone.dumped("kept.txt");
    let out = phone.run(&["check", "--dumps", &kept]);
    let print = said(&out);
    assert!(
        print.contains("sda boot_a: primary and backup differ in tries"),
        "{print}"
    );
    stops((out.status.code(), print), "vendor_a must be on sda");
}

#[test]
fn what_cannot_be_read_is_not_a_pass() {
    let phone = Phone::new();
    std::fs::write(phone.at("short.txt"), "sda 00ff\n").unwrap();
    let out = phone.run(&["check", "--dumps", &phone.at("short.txt")]);
    assert_eq!(out.status.code(), Some(64), "{}", said(&out));
    let out = phone.run(&["judge", "mark", "--before", &phone.at("short.txt")]);
    assert_eq!(out.status.code(), Some(64), "{}", said(&out));
    let out = phone.run(&["mark", "--forse"]);
    assert!(!out.status.success(), "{}", said(&out));
    assert!(phone.calls().is_empty(), "{:?}", phone.calls());
}
