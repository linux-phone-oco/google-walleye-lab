//! Proves tests/health/base/charger-online.sh on roots made from text our phone printed, never touching the
//! phone (the 8 cases of the shell selftest this replaces, item walleye-health-selftests-in-rust).
//!
//! Sources of what is expected:
//!  - tests/fixtures/phone-text/power-supply-facts-ufs-root-20261125-043720.cap and
//!    power-supply-facts-fg1-2026-11-19.cap: our kernel's pmi8998-charger, type USB, online 1; both pass;
//!  - power-supply-facts-android-b-2026-11-25.cap: Android's supplies (battery, bms, usb), no
//!    pmi8998-charger; it fails and names what it found;
//!  - a root with /sys/class and no power_supply class is made here, not captured: research walleye-c2-tried
//!    says in words that c2, its charger deferred, had none; it fails;
//!  - a root with no /sys/class is made here: the check skips it (not known yet);
//!  - the rest is the ufs-root read with one file changed here: another type and no online file fail,
//!    online 0 skips (whether a cable is in is not known on the phone);
//!  - parts/lab/health.toml, which puts the check in the root: its copy is the lab's file.

use std::fs;
use std::path::{Path, PathBuf};

use walleye_health_roots::{empty, lab, reads, root_of, said, POWER_SUPPLY};

const CHECK: &str = "tests/health/base/charger-online.sh";
const UFS_ROOT: &str = "power-supply-facts-ufs-root-20261125-043720.cap";
const SCRATCH: &str = env!("CARGO_TARGET_TMPDIR");

fn scratch() -> PathBuf {
    Path::new(SCRATCH).join("charger-online")
}

/// What the check says on the ufs-root read with the charger's `file` holding `value` (`None`: no such file).
fn ufs_root_with(name: &str, file: &str, value: Option<&str>) -> String {
    let root = root_of(&scratch(), name, UFS_ROOT);
    let path = root.join(POWER_SUPPLY).join("pmi8998-charger").join(file);
    match value {
        Some(v) => fs::write(&path, format!("{v}\n")).expect("write"),
        None => fs::remove_file(&path).expect("remove"),
    }
    said(CHECK, &root)
}

fn says(line: &str, result: &str, then: &[&str]) {
    says_first(line, result, "", then);
}

/// A line whose detail starts with `first`: junk before it is refused.
fn says_first(line: &str, result: &str, first: &str, then: &[&str]) {
    assert!(
        reads(
            line,
            &format!("{result} charger-online battery {first}"),
            then
        ),
        "{line}"
    );
}

#[test]
fn the_ufs_root_read_passes_with_its_cable_in() {
    let line = said(CHECK, &root_of(&scratch(), "ufs-root", UFS_ROOT));
    says_first(&line, "pass", "pmi8998-charger", &["online 1"]);
}

#[test]
fn the_fg1_read_passes() {
    let root = root_of(&scratch(), "fg1", "power-supply-facts-fg1-2026-11-19.cap");
    says_first(&said(CHECK, &root), "pass", "pmi8998-charger", &[]);
}

#[test]
fn androids_supplies_fail_and_are_named() {
    let root = root_of(
        &scratch(),
        "android",
        "power-supply-facts-android-b-2026-11-25.cap",
    );
    says_first(
        &said(CHECK, &root),
        "fail",
        "no pmi8998-charger power supply",
        &["battery", "usb"],
    );
}

#[test]
fn a_phone_with_no_power_supply_class_fails() {
    let root = empty(&scratch(), "c2");
    fs::create_dir_all(root.join("sys/class")).expect("sys/class");
    says_first(
        &said(CHECK, &root),
        "fail",
        "no pmi8998-charger power supply",
        &[],
    );
}

#[test]
fn a_root_without_sys_class_skips_as_not_known_yet() {
    let line = said(CHECK, &empty(&scratch(), "none"));
    says(&line, "skip", &["not known yet"]);
}

#[test]
fn another_type_fails() {
    let line = ufs_root_with("mains", "type", Some("Mains"));
    says(&line, "fail", &["type is 'Mains'"]);
}

#[test]
fn online_0_skips_since_a_cable_out_is_not_known_on_the_phone() {
    let line = ufs_root_with("out", "online", Some("0"));
    says(&line, "skip", &["online 0", "not known"]);
}

#[test]
fn no_online_file_fails() {
    let line = ufs_root_with("no-online", "online", None);
    says(&line, "fail", &["online reads ''"]);
}

/// The root carries the check through parts/lab/health.toml, a copy (osfact has no way yet to take a lab's
/// check folder): its `[[file]]` holds the lab's file byte for byte - TOML's literal multi-line string
/// drops the newline after the opening quotes - and health.env's PIECE_FILES names it
/// (decision 2026-12-20-walleye-charger-stays-built-in-the-root-carries-its-check).
#[test]
fn the_roots_part_carries_the_check_as_the_lab_has_it() {
    let part = fs::read_to_string(lab().join("parts/lab/health.toml")).expect("the part");
    let check = fs::read_to_string(lab().join(CHECK)).expect("the check");
    let path = "usr/lib/lpoco-health/device/base/charger-online.sh";
    let file = format!("path = \"{path}\"\ncontent = '''\n{check}'''\n");
    assert!(
        part.contains(&file),
        "parts/lab/health.toml's {path} is not {CHECK}"
    );
    let pieces = part
        .lines()
        .find_map(|l| l.strip_prefix("PIECE_FILES='"))
        .expect("health.env's PIECE_FILES");
    assert!(
        pieces.split([' ', '\'']).any(|f| f == format!("/{path}")),
        "PIECE_FILES does not name /{path}"
    );
}
