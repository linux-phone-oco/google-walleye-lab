//! The declared steps' plan against captured text, never typed stand-ins:
//!  - research/walleye-bootimage/2026-12-12-install-steps-plan/install-steps.toml and dry-run.txt: what
//!    osfact 0.40.0's `pack now` wrote from this lab's device.toml and what `install now --dry-run` printed
//!    of it (pack.sh.txt there says how);
//!  - this lab's own device.toml; a case is one of those texts with one line changed here.

use std::fs;
use std::path::PathBuf;
use toml::Table;
use walleye_proven_image::{steps, told_of, TOLD};

const CAPTURE: &str = "research/walleye-bootimage/2026-12-12-install-steps-plan";

fn lab(path: &str) -> String {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path);
    fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn table(text: &str) -> Table {
    text.parse().expect("toml")
}

fn plan() -> String {
    lab(&format!("{CAPTURE}/install-steps.toml"))
}

fn dry_run() -> String {
    lab(&format!("{CAPTURE}/dry-run.txt"))
}

/// The captured text with `from` replaced once; a case that changes nothing is a broken test.
fn with(text: &str, from: &str, to: &str) -> String {
    let changed = text.replacen(from, to, 1);
    assert_ne!(changed, text, "`{from}` is not in the captured text");
    changed
}

/// The refusal of a plan changed in one place, which must name the [install] key that differs.
fn plan_refused(from: &str, to: &str, key: &str) {
    let refused = steps::plan_is_the_reviewed_one(&table(&with(&plan(), from, to))).unwrap_err();
    assert!(
        refused.contains(&format!("`{key}` is not the reviewed plan's")),
        "{from} -> {to}: {refused}"
    );
}

#[test]
fn proven_4_leases_row_names_the_captured_plan() {
    let told = table(&lab(TOLD));
    let named = told_of(&told, "proven-4-lease", "steps_plan").unwrap();
    assert_eq!(named, format!("{CAPTURE}/install-steps.toml"));
}

#[test]
fn the_packed_plan_is_the_reviewed_one_and_what_device_toml_declares() {
    let plan = table(&plan());
    let said = steps::plan_is_the_reviewed_one(&plan).unwrap();
    assert!(
        said.contains("system_{other}") && said.contains("boot_{other}"),
        "{said}"
    );
    steps::plan_is_the_declarations(&plan, &table(&lab("device.toml"))).unwrap();
    let [rootfs, boot] = steps::images(&plan).unwrap();
    let sums = lab(&format!("{CAPTURE}/SHA256SUMS"));
    assert!(sums.contains(&format!("{}  rootfs.img", rootfs.sha256)));
    assert!(sums.contains(&format!("{}  boot.img", boot.sha256)));
}

#[test]
fn a_declaration_without_the_android_table_or_with_other_values_is_refused() {
    let real = lab("device.toml");
    let refused = |manifest: &str| {
        steps::plan_is_the_declarations(&table(&plan()), &table(manifest)).unwrap_err()
    };
    let none = with(&real, "[install.android]", "[install.android-not]");
    assert!(refused(&none).contains("no [install.android]"));
    let staged = with(&real, "stage = \"/data/local/tmp\"", "stage = \"/sdcard\"");
    assert!(refused(&staged).contains("`android` is not device.toml's"));
    let other_step = with(&real, "to = \"boot_{other}\"", "to = \"boot_a\"");
    assert!(refused(&other_step).contains("`slot_step` is not device.toml's"));
    let erases = with(
        &real,
        "fastboot = [\"fastboot\", \"-s\", \"{serial}\", \"getvar\", \"product\"]",
        "fastboot = [\"fastboot\", \"-s\", \"{serial}\", \"erase\", \"userdata\"]",
    );
    assert!(refused(&erases).contains("`from_android` is not device.toml's"));
}

#[test]
fn a_plan_that_writes_another_partition_or_a_typed_slot_is_refused() {
    for (from, to) in [
        ("to = \"boot_{other}\"", "to = \"xbl_{other}\""),
        ("to = \"system_{other}\"", "to = \"system_a\""),
        ("to = \"system_{other}\"", "to = \"userdata\""),
        ("activate = \"{other}\"", "activate = \"a\""),
        ("activate = \"{other}\"", "activate = 7"),
        ("via = \"android-dd\"", "via = \"fastboot\""),
        ("write = \"boot\"", "erase = \"boot\""),
        ("write = \"boot\"", "write = [\"xbl_a\"]"),
    ] {
        plan_refused(from, to, "slot_step");
    }
}

#[test]
fn a_plan_whose_android_table_host_commands_or_way_back_differ_is_refused() {
    plan_refused(
        "by_name = \"/dev/block/by-name\"",
        "by_name = \"/dev/block\"",
        "android",
    );
    plan_refused(
        "stage = \"/data/local/tmp\"",
        "stage = \"/dev/block/by-name\"",
        "android",
    );
    plan_refused(
        "\"getvar\", \"product\"",
        "\"erase\", \"userdata\"",
        "from_android",
    );
    plan_refused(
        "\"reboot\", \"bootloader\"",
        "\"reboot\", \"recovery\"",
        "from_android",
    );
    plan_refused("do = \"reboot\"", "do = \"reboot-bootloader\"", "way_back");
    plan_refused(
        "back_on = [\"adb\", \"-s\", \"{serial}\", \"get-state\"]",
        "back_on = [\"fastboot\", \"-w\"]",
        "way_back",
    );
    plan_refused("after = \"way-back\"", "after = \"stay\"", "after");
    plan_refused(
        "after = \"way-back\"",
        "after = \"way-back\"\nmark_successful = true",
        "mark_successful",
    );
}

#[test]
fn a_plan_with_a_fourth_step_a_missing_one_a_ram_boot_or_another_table_is_refused() {
    let real = plan();
    let refused = |text: &str| steps::plan_is_the_reviewed_one(&table(text)).unwrap_err();
    let fourth = format!("{real}\n[[install.slot_step]]\nwrite = \"boot\"\nto = \"boot_{{other}}\"\nvia = \"fastboot\"\n");
    assert!(refused(&fourth).contains("`slot_step` is not the reviewed plan's"));
    let missing = with(
        &real,
        "[[install.slot_step]]\nactivate = \"{other}\"\nvia = \"fastboot\"\n",
        "",
    );
    assert!(refused(&missing).contains("`slot_step` is not the reviewed plan's"));
    let ram = format!("{real}\n[[install.step]]\ndo = \"boot-from-ram\"\n");
    assert!(refused(&ram).contains("`step` is not the reviewed plan's"));
    let beside = format!("{real}\n[extra]\nrun = \"fastboot erase userdata\"\n");
    assert!(refused(&beside).contains("`extra` beside [install]"));
}

#[test]
fn a_plan_with_a_third_image_a_second_boot_or_a_broken_sum_or_file_is_refused() {
    let real = plan();
    let refused = |text: &str| steps::plan_is_the_reviewed_one(&table(text)).unwrap_err();
    let image = |name: &str| {
        format!(
            "\n[[install.image]]\nname = \"{name}\"\nfile = \"/x\"\nsha256 = \"{}\"\n",
            "0".repeat(64)
        )
    };
    assert!(refused(&format!("{real}{}", image("xbl"))).contains("once each"));
    assert!(refused(&format!("{real}{}", image("boot"))).contains("once each"));
    assert!(refused(&with(&real, "name = \"rootfs\"", "name = \"boot\"")).contains("once each"));
    assert!(
        refused(&with(&real, "sha256 = \"8b06d486", "sha256 = \"8B06D486"))
            .contains("64 lowercase hex")
    );
    assert!(refused(&with(
        &real,
        "/after/boot.img\"",
        "/after/boot.img boot_a\""
    ))
    .contains("one plain absolute path"));
    assert!(refused(&with(
        &real,
        "/after/boot.img\"",
        "/after/boot.img\"\npartition = \"xbl_a\""
    ))
    .contains("other keys"));
}

#[test]
fn the_captured_dry_run_is_the_reviewed_one_with_the_plans_images() {
    let said = steps::dry_run_is_the_plans(&table(&plan()), &dry_run()).unwrap();
    assert!(said.contains("12 lines"), "{said}");
}

#[test]
fn a_dry_run_changed_in_any_line_is_refused_naming_the_line() {
    let real = dry_run();
    for (from, to, line) in [
        ("flash boot_{other}", "flash xbl_{other}", 5),
        ("flash boot_{other}", "flash boot_a", 5),
        ("flash boot_{other}", "erase boot_{other}", 5),
        (
            "set_active {other}`",
            "set_active {other} --set-slot-successful`",
            7,
        ),
        ("set_active {other}`", "set_active a`", 7),
        (
            "getprop ro.boot.slot_suffix`",
            "getprop ro.boot.slot_suffix && dd if=x of=/dev/block/by-name/xbl_a`",
            2,
        ),
        (
            "/data/local/tmp/rootfs.img`",
            "/dev/block/by-name/xbl_a`",
            3,
        ),
        (
            "to /dev/block/by-name/system_{other}",
            "to /dev/block/by-name/xbl_a",
            3,
        ),
        (
            "reads /dev/block/by-name/system_{other}",
            "reads nothing",
            4,
        ),
        (
            "way back: fastboot -s $WALLEYE_SERIAL reboot",
            "way back: fastboot -s $WALLEYE_SERIAL oem off-mode-charge 0",
            11,
        ),
        ("bring the phone", "` bring the phone", 1),
        (
            "activate {other} (fastboot):",
            "then `sgdisk --zap-all /dev/block/sda`; activate {other} (fastboot):",
            7,
        ),
    ] {
        let refused =
            steps::dry_run_is_the_plans(&table(&plan()), &with(&real, from, to)).unwrap_err();
        assert!(
            refused.contains(&format!("line {line} is not the reviewed")),
            "{from} -> {to}: {refused}"
        );
    }
}

#[test]
fn a_dry_run_with_a_line_more_a_line_less_or_another_plans_images_is_refused() {
    let (real, plan) = (dry_run(), table(&plan()));
    let more = format!("{real}then: `fastboot -s $WALLEYE_SERIAL erase userdata`\n");
    assert!(steps::dry_run_is_the_plans(&plan, &more)
        .unwrap_err()
        .contains("line 13"));
    let less = with(
        &real,
        "way back once an activation was sent:",
        "\nway back once an activation was sent:",
    );
    assert!(steps::dry_run_is_the_plans(&plan, &less)
        .unwrap_err()
        .contains("line 9"));
    let swapped = with(&real, "8b06d4865d02", "000000000000");
    assert!(steps::dry_run_is_the_plans(&plan, &swapped)
        .unwrap_err()
        .contains("line 4"));
}
