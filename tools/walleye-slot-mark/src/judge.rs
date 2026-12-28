//! The judges, on dumps alone: what must hold before the mark, and what may differ after the flash (plan S4), after
//! the mark (S8 d) and after the restart from slot a (S9). Every reason names a disk, an entry and a slot byte, never
//! an id.

use crate::tables::{entries, whole, Entry, TableCopy, Tables};
use crate::walleye::{
    ACTIVE, DISKS, MARKED, MARKED_DISK, NOT_PLANNED, PRIORITY, SLOT_BYTE, SUCCESSFUL, TRIES,
    UNBOOTABLE,
};
use std::collections::BTreeSet;
use walleye_gpt::{entry_name, le64, Layout, B_HDR, ENTRY, GB};

/// The most differences a judge names; the rest are counted.
const NAMED: usize = 20;

/// A slot byte in words: `0x7f (priority 3, active, tries 7, successful)`.
pub fn slot_words(byte: u8) -> String {
    let mut words = vec![
        format!("priority {}", byte & PRIORITY),
        format!("tries {}", (byte & TRIES) >> 3),
    ];
    for (bit, word) in [
        (ACTIVE, "active"),
        (SUCCESSFUL, "successful"),
        (UNBOOTABLE, "unbootable"),
    ] {
        if byte & bit != 0 {
            words.push(word.into());
        }
    }
    format!("0x{byte:02x} ({})", words.join(", "))
}

fn named<'a>(entries: &'a [Entry], name: &str) -> Option<&'a Entry> {
    entries.iter().find(|e| e.name == name)
}

fn marked_a(name: &str) -> bool {
    name.strip_suffix("_a")
        .is_some_and(|stem| MARKED.contains(&stem))
}

fn ab(name: &str) -> bool {
    name.ends_with("_a") || name.ends_with("_b")
}

/// Each A/B entry whose slot bits differ between the two copies, the bits by name. No reason to stop: the mark sets
/// its bit in each copy's own byte. A write of both copies from the primary would change these in the backup.
pub fn slot_differences(tables: &Tables) -> Vec<String> {
    let mut lines = Vec::new();
    for disk in DISKS {
        let dump = tables.of(disk);
        let Ok(layout) = whole(dump) else {
            continue; // layout_check says it
        };
        let backup = entries(dump, layout, TableCopy::Backup);
        for (p, b) in entries(dump, layout, TableCopy::Primary)
            .iter()
            .zip(&backup)
        {
            let differ = p.slot_byte ^ b.slot_byte;
            if ab(&p.name) && differ != 0 {
                let bits: Vec<&str> = [
                    (ACTIVE, "active"),
                    (SUCCESSFUL, "successful"),
                    (UNBOOTABLE, "unbootable"),
                    (TRIES, "tries"),
                    (PRIORITY, "priority"),
                ]
                .into_iter()
                .filter_map(|(mask, bit)| (differ & mask != 0).then_some(bit))
                .collect();
                lines.push(format!(
                    "sd{disk} {}: primary and backup differ in {}",
                    p.name,
                    bits.join(", ")
                ));
            }
        }
    }
    lines
}

/// Where the two copies of one disk's table differ in anything but the attributes.
fn copies_differ(disk: char, dump: &[u8], layout: Layout) -> Vec<String> {
    let (p, b) = (
        entries(dump, layout, TableCopy::Primary),
        entries(dump, layout, TableCopy::Backup),
    );
    p.iter()
        .zip(&b)
        .enumerate()
        .filter_map(|(i, (p, b))| {
            let what: Vec<&str> = [
                (p.name != b.name, "name"),
                (p.type_guid != b.type_guid, "type GUID"),
                (p.unique_guid != b.unique_guid, "unique GUID"),
                (p.first_lba != b.first_lba, "first LBA"),
                (p.last_lba != b.last_lba, "last LBA"),
            ]
            .into_iter()
            .filter_map(|(differs, what)| differs.then_some(what))
            .collect();
            (!what.is_empty()).then(|| {
                format!(
                    "sd{disk} entry {} ({}): the primary and the backup differ in {}",
                    i + 1,
                    p.name,
                    what.join(", ")
                )
            })
        })
        .collect()
}

/// The 16 pairs on the marked disk, once each and on no other disk; and no pair qbootctl would write beside them.
fn labels(tables: &Tables) -> Vec<String> {
    let mut reasons = Vec::new();
    let mut names: Vec<(char, String)> = Vec::new();
    for disk in DISKS {
        match whole(tables.of(disk)) {
            Err(e) => reasons.push(format!("sd{disk}: its names cannot be read: {e}")),
            Ok(layout) => names.extend(
                entries(tables.of(disk), layout, TableCopy::Primary)
                    .into_iter()
                    .map(|e| (disk, e.name)),
            ),
        }
    }
    let disks_of = |name: &str| -> Vec<char> {
        names
            .iter()
            .filter(|(_, n)| n == name)
            .map(|(d, _)| *d)
            .collect()
    };
    for stem in MARKED {
        for slot in ["a", "b"] {
            let name = format!("{stem}_{slot}");
            let on = disks_of(&name);
            if on != [MARKED_DISK] {
                let on: Vec<String> = on.iter().map(|d| format!("sd{d}")).collect();
                reasons.push(format!(
                    "{name} must be on sd{MARKED_DISK}, once: it is on {}",
                    if on.is_empty() {
                        "no disk".into()
                    } else {
                        on.join(", ")
                    }
                ));
            }
        }
    }
    for stem in NOT_PLANNED {
        if !disks_of(&format!("{stem}_a")).is_empty() && !disks_of(&format!("{stem}_b")).is_empty()
        {
            reasons.push(format!(
                "{stem}_a and {stem}_b exist: qbootctl -m would write them, and the plan does not name them"
            ));
        }
    }
    reasons
}

/// Plan S2 b, any time: all six tables whole, their copies equal, the 16 pairs where the mark writes them.
pub fn layout_check(tables: &Tables) -> Vec<String> {
    let mut reasons = Vec::new();
    for disk in DISKS {
        match whole(tables.of(disk)) {
            Err(e) => reasons.push(format!("sd{disk}: {e}")),
            Ok(layout) => reasons.extend(copies_differ(disk, tables.of(disk), layout)),
        }
    }
    reasons.extend(labels(tables));
    reasons
}

/// What must hold before the one write (plan S8 a and b). `blocks` is the marked disk's size.
pub fn preconditions(tables: &Tables, blocks: u64) -> Vec<String> {
    let dump = tables.of(MARKED_DISK);
    let layout = match whole(dump) {
        Err(e) => return vec![format!("sd{MARKED_DISK}: {e}")],
        Ok(layout) => layout,
    };
    let mut reasons = Vec::new();
    let backup_at = le64(dump, B_HDR + 24);
    if backup_at.checked_add(1) != Some(blocks) {
        reasons.push(format!(
            "sd{MARKED_DISK}: the backup header says it is at LBA {backup_at}, the disk's last is {}",
            blocks.saturating_sub(1)
        ));
    }
    reasons.extend(copies_differ(MARKED_DISK, dump, layout));
    reasons.extend(labels(tables));
    for copy in TableCopy::BOTH {
        let Some(boot) = named(&entries(dump, layout, copy), "boot_a").cloned() else {
            continue; // labels said it
        };
        let said = |why: &str| {
            format!(
                "boot_a, {} copy, is {why}: {}",
                copy.word(),
                slot_words(boot.slot_byte)
            )
        };
        if boot.slot_byte & UNBOOTABLE != 0 {
            reasons.push(said("unbootable, which qbootctl -m would flip (bit 55)"));
        }
        // qbootctl reads the primary alone; a backup that differs is Android's way of writing (plan S8 d)
        if copy == TableCopy::Primary {
            if boot.slot_byte & ACTIVE == 0 {
                reasons.push(said("not active"));
            }
            if boot.slot_byte & SUCCESSFUL != 0 {
                reasons.push(said("successful already"));
            }
        }
    }
    reasons
}

/// A byte of a disk's dump, in words.
fn locate(disk: char, layout: Layout, before: &[u8], after: &[u8], at: usize) -> String {
    let changed = format!("0x{:02x} -> 0x{:02x}", before[at], after[at]);
    for copy in TableCopy::BOTH {
        let (header, start) = (copy.header(), copy.entries(layout));
        if (header..header + GB).contains(&at) {
            return format!(
                "sd{disk} {} header, byte {}: changed",
                copy.word(),
                at - header
            );
        }
        if (start..start + layout.count * ENTRY).contains(&at) {
            let (i, byte) = ((at - start) / ENTRY, (at - start) % ENTRY);
            let name = entry_name(before, start + i * ENTRY);
            let what = match byte {
                SLOT_BYTE => format!(
                    "slot byte {} -> {}",
                    slot_words(before[at]),
                    slot_words(after[at])
                ),
                0..=15 => "type GUID byte changed".into(),
                16..=31 => "unique GUID byte changed".into(),
                _ => format!("byte {byte} {changed}"),
            };
            return format!("sd{disk} {} entry {} ({name}): {what}", copy.word(), i + 1);
        }
    }
    format!("sd{disk} dump block {} byte {}: changed", at / GB, at % GB)
}

/// The CRC fields a write of a table renews: the header's own and the entries', in both headers.
fn crc_field(at: usize) -> bool {
    TableCopy::BOTH.iter().any(|copy| {
        let header = copy.header();
        (header + 16..header + 20).contains(&at) || (header + 88..header + 92).contains(&at)
    })
}

/// The places of the slot byte, in both copies, of the entries `name` answers yes to.
fn slot_bytes(dump: &[u8], layout: Layout, name: impl Fn(&str) -> bool) -> BTreeSet<usize> {
    TableCopy::BOTH
        .iter()
        .flat_map(|copy| entries(dump, layout, *copy))
        .filter(|e| name(&e.name))
        .map(|e| e.at + SLOT_BYTE)
        .collect()
}

/// Every byte of one disk that differs and that `may(at, before, after)` does not allow.
fn not_allowed(
    disk: char,
    layout: Layout,
    before: &[u8],
    after: &[u8],
    may: impl Fn(usize, u8, u8) -> bool,
) -> Vec<String> {
    (0..before.len())
        .filter(|&at| before[at] != after[at] && !may(at, before[at], after[at]))
        .map(|at| locate(disk, layout, before, after, at))
        .collect()
}

fn capped(mut reasons: Vec<String>) -> Vec<String> {
    if reasons.len() > NAMED {
        let more = reasons.len() - NAMED;
        reasons.truncate(NAMED);
        reasons.push(format!("and {more} more"));
    }
    reasons
}

/// What the mark came to, by the bytes alone.
#[derive(Debug, PartialEq, Eq)]
pub enum Written {
    /// Only the successful bit of the 16 `_a` entries, set in both copies, and the CRCs.
    Marked,
    /// Every dumped byte as before.
    Nothing,
    /// Nothing but what the mark may change, and the mark is not whole.
    Partly(Vec<String>),
    /// A byte changed that the mark may not change.
    Other(Vec<String>),
}

/// Plan S8 d: the after-dumps against the before-dumps. `before` must be one the preconditions passed.
pub fn judge_mark(before: &Tables, after: &Tables) -> Result<Written, String> {
    let mut other = Vec::new();
    for disk in DISKS {
        let layout = whole(before.of(disk)).map_err(|e| format!("before, sd{disk}: {e}"))?;
        let marked = if disk == MARKED_DISK {
            slot_bytes(before.of(disk), layout, marked_a)
        } else {
            BTreeSet::new()
        };
        other.extend(not_allowed(
            disk,
            layout,
            before.of(disk),
            after.of(disk),
            |at, b, a| {
                disk == MARKED_DISK
                    && (crc_field(at) || (marked.contains(&at) && a == b | SUCCESSFUL))
            },
        ));
    }
    if !other.is_empty() {
        return Ok(Written::Other(capped(other)));
    }
    if before == after {
        return Ok(Written::Nothing);
    }
    let dump = after.of(MARKED_DISK);
    let mut missing = Vec::new();
    match whole(dump) {
        Err(e) => missing.push(format!("sd{MARKED_DISK}: {e}")),
        Ok(layout) => {
            for copy in TableCopy::BOTH {
                missing.extend(
                    entries(dump, layout, copy)
                        .iter()
                        .filter(|e| marked_a(&e.name) && e.slot_byte & SUCCESSFUL == 0)
                        .map(|e| format!("{} copy: {} is not successful", copy.word(), e.name)),
                );
            }
        }
    }
    Ok(if missing.is_empty() {
        Written::Marked
    } else {
        Written::Partly(capped(missing))
    })
}

/// Both reads' six tables must be whole before what differs is judged.
fn all_whole(before: &Tables, after: &Tables) -> Vec<String> {
    let mut reasons = Vec::new();
    for disk in DISKS {
        for (when, tables) in [("before", before), ("after", after)] {
            if let Err(e) = whole(tables.of(disk)) {
                reasons.push(format!("{when}, sd{disk}: {e}"));
            }
        }
    }
    reasons
}

/// Plan S4, after `fastboot flash boot_a`: sdb to sdf as before, sda other only in boot_a's slot byte and the CRCs.
pub fn judge_flash(before: &Tables, after: &Tables) -> Vec<String> {
    let mut reasons = all_whole(before, after);
    if !reasons.is_empty() {
        return reasons;
    }
    for disk in DISKS {
        let Ok(layout) = whole(before.of(disk)) else {
            continue;
        };
        let boot = slot_bytes(before.of(disk), layout, |n| n == "boot_a");
        reasons.extend(not_allowed(
            disk,
            layout,
            before.of(disk),
            after.of(disk),
            |at, _, _| disk == MARKED_DISK && (crc_field(at) || boot.contains(&at)),
        ));
    }
    capped(reasons)
}

/// Plan S9, after the restart from slot a, against S8's after-dumps: only the tries of A/B entries and the CRCs may
/// differ (priority may not), and the slots must read as the mark left them.
pub fn judge_restart(before: &Tables, after: &Tables) -> Vec<String> {
    let mut reasons = all_whole(before, after);
    if !reasons.is_empty() {
        return reasons;
    }
    for disk in DISKS {
        let Ok(layout) = whole(before.of(disk)) else {
            continue;
        };
        let slots = slot_bytes(before.of(disk), layout, ab);
        reasons.extend(not_allowed(
            disk,
            layout,
            before.of(disk),
            after.of(disk),
            |at, b, a| crc_field(at) || (slots.contains(&at) && (a ^ b) & !TRIES == 0),
        ));
    }
    let dump = after.of(MARKED_DISK);
    let Ok(layout) = whole(dump) else {
        return capped(reasons);
    };
    for copy in TableCopy::BOTH {
        let es = entries(dump, layout, copy);
        let asked: [(String, u8, u8); 2] = [
            ("boot_a".into(), ACTIVE | SUCCESSFUL, UNBOOTABLE),
            ("boot_b".into(), SUCCESSFUL, UNBOOTABLE),
        ];
        let others = MARKED
            .iter()
            .filter(|stem| **stem != "boot")
            .map(|stem| (format!("{stem}_a"), SUCCESSFUL, 0));
        for (name, set, clear) in asked.into_iter().chain(others) {
            match named(&es, &name) {
                None => reasons.push(format!("{} copy: no {name}", copy.word())),
                Some(e) if e.slot_byte & set != set || e.slot_byte & clear != 0 => {
                    reasons.push(format!(
                        "{} copy: {name} reads {}, not as the mark left it",
                        copy.word(),
                        slot_words(e.slot_byte)
                    ));
                }
                Some(_) => {}
            }
        }
    }
    capped(reasons)
}
