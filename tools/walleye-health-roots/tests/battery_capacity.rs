//! Proves tests/health/base/battery-capacity.sh on roots made from text our phone printed, never touching
//! the phone (the 19 cases of the shell selftest this replaces, item walleye-health-selftests-in-rust).
//!
//! Sources of what is expected:
//!  - tests/fixtures/phone-text/power-supply-facts-fg1-2026-11-19.cap: our kernel with the fuel gauge
//!    (qcom-battery, type Battery, capacity 99, voltage_now 4374500 - research
//!    walleye-fg1-tried-capacity-matches); it passes;
//!  - power-supply-facts-ufs-root-20261125-043720.cap (a charger, no qcom-battery) and
//!    power-supply-facts-android-b-2026-11-25.cap (Android names its supply `battery`): both fail;
//!  - a root with no /sys/class is made here, not captured: the check skips it (not known yet);
//!  - the rest is the fg1 read with one file changed here, each a loss the check's own text names; the
//!    voltage bounds 3300 and 4500 mV are the check's (the board dts' design limits 3400000 and 4400000 uV,
//!    topic/walleye-board 083057777db5, widened by 100 mV) and are held on both sides.

use std::fs;
use std::path::{Path, PathBuf};

use walleye_health_roots::{empty, lab, reads, root_of, said, POWER_SUPPLY};

const CHECK: &str = "tests/health/base/battery-capacity.sh";
const FG1: &str = "power-supply-facts-fg1-2026-11-19.cap";
const SCRATCH: &str = env!("CARGO_TARGET_TMPDIR");

fn scratch() -> PathBuf {
    Path::new(SCRATCH).join("battery-capacity")
}

/// What the check says on the fg1 read with the battery's `file` holding `value` (`None`: no such file).
fn fg1_with(name: &str, file: &str, value: Option<&str>) -> String {
    let root = root_of(&scratch(), name, FG1);
    let path = root.join(POWER_SUPPLY).join("qcom-battery").join(file);
    match value {
        Some(v) => fs::write(&path, format!("{v}\n")).expect("write"),
        None => fs::remove_file(&path).expect("remove"),
    }
    said(CHECK, &root)
}

fn fails(line: &str, then: &[&str]) {
    assert!(
        reads(line, "fail battery-capacity battery ", then),
        "{line}"
    );
}

/// A fail whose detail starts with `first`: junk before it is refused.
fn fails_saying_first(line: &str, first: &str, then: &[&str]) {
    assert!(
        reads(
            line,
            &format!("fail battery-capacity battery {first}"),
            then
        ),
        "{line}"
    );
}

fn passes(line: &str, then: &[&str]) {
    assert!(
        reads(line, "pass battery-capacity battery ", then),
        "{line}"
    );
}

#[test]
fn the_fg1_read_passes_with_its_capacity_and_voltage() {
    let line = said(CHECK, &root_of(&scratch(), "fg1", FG1));
    passes(&line, &["capacity 99 %", "4374 mV"]);
}

#[test]
fn the_ufs_root_read_fails_and_names_the_charger_it_found() {
    let root = root_of(
        &scratch(),
        "ufs-root",
        "power-supply-facts-ufs-root-20261125-043720.cap",
    );
    fails_saying_first(
        &said(CHECK, &root),
        "no qcom-battery power supply",
        &["pmi8998-charger"],
    );
}

#[test]
fn androids_supplies_fail() {
    let root = root_of(
        &scratch(),
        "android",
        "power-supply-facts-android-b-2026-11-25.cap",
    );
    fails_saying_first(&said(CHECK, &root), "no qcom-battery power supply", &[]);
}

#[test]
fn a_root_without_sys_class_skips_as_not_known_yet() {
    let line = said(CHECK, &empty(&scratch(), "none"));
    assert!(
        reads(&line, "skip battery-capacity battery ", &["not known yet"]),
        "{line}"
    );
}

#[test]
fn another_type_fails() {
    fails(&fg1_with("type", "type", Some("USB")), &["type is 'USB'"]);
}

#[test]
fn a_capacity_that_is_no_whole_number_up_to_100_fails() {
    for (name, value, says) in [
        ("over", Some("101"), "capacity reads '101'"),
        ("no-capacity", None, "capacity reads ''"),
        ("negative", Some("-1"), "capacity reads '-1'"),
        (
            "twenty-digits",
            Some("99999999999999999999"),
            "capacity reads",
        ),
    ] {
        fails(&fg1_with(name, "capacity", value), &[says]);
    }
}

#[test]
fn a_voltage_outside_a_cells_fails_and_the_bounds_hold_on_both_sides() {
    for (value, says) in [
        // what the phone's charger prints for its own voltage_now
        ("0", "voltage_now 0 mV"),
        ("4600000", "voltage_now 4600 mV"),
        ("3299000", "voltage_now 3299 mV"),
        ("4501000", "voltage_now 4501 mV"),
    ] {
        fails(
            &fg1_with(&format!("v{value}"), "voltage_now", Some(value)),
            &[says],
        );
    }
    for (value, says) in [
        ("3300000", "voltage_now 3300 mV"),
        ("4500000", "voltage_now 4500 mV"),
        // a leading zero is no octal number
        ("04374500", "voltage_now 4374 mV"),
    ] {
        passes(
            &fg1_with(&format!("v{value}"), "voltage_now", Some(value)),
            &[says],
        );
    }
}

#[test]
fn a_voltage_that_is_no_number_of_microvolts_fails() {
    for (name, value, says) in [
        (
            "ten-digits",
            Some("4374500000"),
            "not a number of microvolts",
        ),
        ("decimal", Some("4.37"), "not a number of microvolts"),
        ("no-voltage", None, "voltage_now reads ''"),
    ] {
        fails(&fg1_with(name, "voltage_now", value), &[says]);
    }
}

/// The root carries the check through parts/lab/fuel-gauge.toml, a copy (osfact has no way yet to take a
/// lab's check folder), with the fuel gauge and not with lab/health (item
/// walleye-charger-fg-checks-on-the-base): its `[[file]]` holds the lab's file byte for byte.
#[test]
fn the_fuel_gauge_part_carries_the_check_as_the_lab_has_it() {
    let part = fs::read_to_string(lab().join("parts/lab/fuel-gauge.toml")).expect("the part");
    let check = fs::read_to_string(lab().join(CHECK)).expect("the check");
    let path = "usr/lib/lpoco-health/device/base/battery-capacity.sh";
    let file = format!("path = \"{path}\"\ncontent = '''\n{check}'''\n");
    assert!(
        part.contains(&file),
        "parts/lab/fuel-gauge.toml's {path} is not {CHECK}"
    );
}
