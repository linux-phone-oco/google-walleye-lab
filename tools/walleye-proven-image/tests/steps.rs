//! The declared steps' plan against captured text, never typed stand-ins:
//!  - research/walleye-bootimage/2026-12-29-image-install-090/install-steps.toml: what image-install 0.9.0's
//!    `plan now` wrote of this lab's device.toml for proven-4-lease, from the files of its built pack (the folder of
//!    2026-12-28-slot-rules-dry-run says how), and dry-run.txt beside it: what the same release's `run now --dry-run`
//!    prints of it; 2026-12-28-image-install-050/dry-run.txt, what 0.5.0 printed of an earlier plan: refused;
//!  - that folder's proven-5-install-steps.toml, debian-6-install-steps.toml and debian-6-dry-run.txt: the same of
//!    those images' packs; proven-5's dry run is derived here, not kept;
//!  - research/walleye-bootimage/2026-12-24-step-2-dry-run-on-image-install/install-steps.toml and dry-run.txt:
//!    proven-4-lease's plan made before the slot rules, which its row names, and image-install 0.1.0's dry run of
//!    it; 2026-12-20-step-2-on-the-pin/dry-run.txt and 2026-12-13-switch-root-foreground/dry-run.txt: osfact's of
//!    the same plan: each refused;
//!  - this lab's own device.toml and tests/host/proven-images.toml; a case is one of those texts with one
//!    line changed here.

use std::fs;
use std::path::PathBuf;
use toml::Table;
use walleye_proven_image::{steps, told_of, TOLD};

/// The pinned release's plans and its dry runs of them.
const CAPTURE: &str = "research/walleye-bootimage/2026-12-29-image-install-090";
const BEFORE_THE_PROBE_TIME: &str =
    "research/walleye-bootimage/2026-12-28-image-install-050/dry-run.txt";
const BEFORE_THE_SLOT_RULES: &str =
    "research/walleye-bootimage/2026-12-24-step-2-dry-run-on-image-install";
const EARLIER_DRY_RUNS: [&str; 2] = [
    "research/walleye-bootimage/2026-12-20-step-2-on-the-pin/dry-run.txt",
    "research/walleye-bootimage/2026-12-13-switch-root-foreground/dry-run.txt",
];
const IMAGE: &str = "proven-4-lease";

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
    let changed = table(&with(&plan(), from, to));
    let refused = steps::plan_is_the_reviewed_one(&changed, None).unwrap_err();
    assert!(
        refused.contains(&format!("`{key}` is not the reviewed plan's")),
        "{from} -> {to}: {refused}"
    );
}

/// The refusal of the captured plan against device.toml changed in one place.
fn declaration_refused(from: &str, to: &str) -> String {
    let manifest = with(&lab("device.toml"), from, to);
    steps::plan_is_the_declarations(&table(&plan()), &table(&manifest), IMAGE).unwrap_err()
}

/// The captured plan is the one the image's row names made again from the same files by a release with the slot
/// rules and the battery's floor: what it says more is the target slot, the kept slot, the declaration and the
/// battery, and nothing else differs.
#[test]
fn the_captured_plan_is_the_rows_made_again_with_the_slot_rules_and_the_battery() {
    let told = table(&lab(TOLD));
    let named = told_of(&told, IMAGE, "steps_plan").unwrap();
    assert_eq!(named, format!("{BEFORE_THE_SLOT_RULES}/install-steps.toml"));
    let mut again = table(&plan());
    let install = again["install"].as_table_mut().unwrap();
    for added in ["target_slot", "kept_slot", "declaration", "battery"] {
        assert!(install.remove(added).is_some(), "{added}");
    }
    assert_eq!(again, table(&lab(&named)));
    let [rootfs, boot] = steps::images(&again).unwrap();
    assert_eq!(
        table(&lab("device.toml"))["images"][IMAGE]["root_sha256"].as_str(),
        Some(rootfs.sha256.as_str())
    );
    // the pack's own record (its sums, how it was packed) stays where the pack was recorded
    let sums = lab("research/walleye-bootimage/2026-12-13-step-2-plan/SHA256SUMS");
    assert!(sums.contains(&format!("{}  pack/rootfs.img", rootfs.sha256)));
    assert!(sums.contains(&format!("{}  pack/boot.img", boot.sha256)));
    let manifest = table(&lab("device.toml"));
    assert_eq!(
        manifest["images"][IMAGE]["sha256"].as_str(),
        Some(boot.sha256.as_str())
    );
}

#[test]
fn the_packed_plan_is_the_reviewed_one_and_what_device_toml_declares() {
    let (plan, manifest) = (table(&plan()), table(&lab("device.toml")));
    let said = steps::plan_is_the_reviewed_one(&plan, None).unwrap();
    assert!(
        said.contains("started from {other}") && said.contains("read-only"),
        "{said}"
    );
    steps::plan_is_the_declarations(&plan, &manifest, IMAGE).unwrap();
    steps::way_back_tool_is_the_declared(&plan, &manifest).unwrap();
}

#[test]
fn a_declaration_that_differs_from_the_plan_is_refused_naming_the_table() {
    assert!(
        declaration_refused("[install.android]", "[install.android-not]")
            .contains("no [install.android]")
    );
    assert!(
        declaration_refused("stage = \"/data/local/tmp\"", "stage = \"/sdcard\"")
            .contains("`android` is not device.toml's")
    );
    assert!(
        declaration_refused("to = \"boot_{other}\"", "to = \"boot_a\"")
            .contains("`slot_step` is not device.toml's")
    );
    assert!(declaration_refused("start = \"{other}\"", "start = \"a\"")
        .contains("`slot_step` is not device.toml's"));
    // the start's word for the second install is the one word the plan does not carry: this lab's device.toml says it, the same file without it declares the same
    // plan, and a start that itself hands nothing over is another declaration than this plan's
    const WORD: &str = "also_left_to_itself = true\n";
    let real = lab("device.toml");
    assert_eq!(real.matches(WORD).count(), 1);
    steps::plan_is_the_declarations(&table(&plan()), &table(&with(&real, WORD, "")), IMAGE)
        .unwrap();
    assert!(declaration_refused(WORD, "hand_over = false\n")
        .contains("`slot_step` is not device.toml's"));
    assert!(declaration_refused(
        "fastboot = [\"fastboot\", \"-s\", \"{serial}\", \"getvar\", \"product\"]",
        "fastboot = [\"fastboot\", \"-s\", \"{serial}\", \"erase\", \"userdata\"]"
    )
    .contains("`from_android` is not device.toml's"));
    assert!(
        declaration_refused("partition = \"system_{other}\"", "partition = \"userdata\"")
            .contains("`partition_root` is not device.toml's")
    );
    assert!(
        declaration_refused("overlay_size_mib = 400", "overlay_size_mib = 0")
            .contains("`partition_root` is not device.toml's")
    );
    assert!(declaration_refused("hard_limit = 900", "hard_limit = 9000")
        .contains("[install.lease.proven-4-lease]"));
    assert!(declaration_refused(
        "command = \"/tmp/walleye-reboot --command bootloader\"",
        "command = \"/tmp/walleye-reboot --command edl\""
    )
    .contains("[install.way_back.to_bootloader]"));
    // the battery's variable and its floor are device.toml's: another variable or floor, or none, is refused
    for (from, to) in [
        (
            "variable = \"battery-voltage\"",
            "variable = \"battery-soc-ok\"",
        ),
        ("battery_floor_mv = 3700", "battery_floor_mv = 3600"),
        ("[install.battery]", "[install.battery-not]"),
    ] {
        let refused = declaration_refused(from, to);
        assert!(
            refused.contains("[install.battery]"),
            "{from} -> {to}: {refused}"
        );
    }
    // the slot written and the slot kept are device.toml's too: each changed or taken out is refused
    for (from, to, rule) in [
        ("target_slot = \"a\"", "target_slot = \"b\"", "target_slot"),
        ("target_slot = \"a\"", "", "target_slot"),
        ("kept_slot = \"b\"", "kept_slot = \"a\"", "kept_slot"),
        ("kept_slot = \"b\"", "", "kept_slot"),
    ] {
        let refused = declaration_refused(from, to);
        assert!(
            refused.contains(&format!("`{rule}` is not device.toml's")),
            "{from} -> {to}: {refused}"
        );
    }
}

/// The plan of a release before the slot rules, which a row may still name: the pinned release runs it not.
#[test]
fn a_plan_made_before_the_slot_rules_is_refused_saying_so() {
    let before = table(&lab(&format!("{BEFORE_THE_SLOT_RULES}/install-steps.toml")));
    let refused = steps::plan_is_the_reviewed_one(&before, None).unwrap_err();
    assert!(
        refused.contains("names no `kept_slot`") && refused.contains("make it anew"),
        "{refused}"
    );
    for rule in ["target_slot = \"a\"\n", "kept_slot = \"b\"\n"] {
        let one = table(&with(&plan(), rule, ""));
        let refused = steps::plan_is_the_reviewed_one(&one, None).unwrap_err();
        let key = rule.split(' ').next().unwrap();
        assert!(refused.contains(&format!("names no `{key}`")), "{refused}");
    }
}

/// A plan of a release before the battery's floor, and one whose floor is another, are each refused.
#[test]
fn a_plan_that_asks_no_battery_or_holds_it_to_another_floor_is_refused() {
    let mut before = table(&plan());
    let install = before["install"].as_table_mut().unwrap();
    assert!(install.remove("battery").is_some());
    let refused = steps::plan_is_the_reviewed_one(&before, None).unwrap_err();
    assert!(
        refused.contains("names no `battery`") && refused.contains("the battery's floor"),
        "{refused}"
    );
    plan_refused("floor_mv = 3700", "floor_mv = 3000", "battery");
}

#[test]
fn a_plan_that_keeps_no_slot_or_targets_the_kept_one_is_refused() {
    plan_refused("target_slot = \"a\"", "target_slot = \"b\"", "target_slot");
    plan_refused("kept_slot = \"b\"", "kept_slot = \"a\"", "kept_slot");
}

#[test]
fn a_plan_held_to_no_device_toml_is_refused() {
    let real = plan();
    let refused = |text: &str| steps::plan_is_the_reviewed_one(&table(text), None).unwrap_err();
    let path = "path = \"/home/mll/Projects/linux-phone-oco/google-walleye-lab/device.toml\"";
    assert!(
        refused(&with(&real, "[install.declaration]", "[install.other]"))
            .contains("`other` is not the reviewed plan's")
    );
    let none = {
        let mut plan = table(&real);
        plan["install"]
            .as_table_mut()
            .unwrap()
            .remove("declaration");
        steps::plan_is_the_reviewed_one(&plan, None).unwrap_err()
    };
    assert!(none.contains("no [install.declaration]"), "{none}");
    for to in [
        "path = \"device.toml\"",
        "path = \"/x/plan-device.toml\"",
        "path = \"/x/../device.toml\"",
        "path = \"/x/<<boot.file>>/device.toml\"",
        "path = \"/x/device.toml reads as when the plan was made\"",
    ] {
        let said = refused(&with(&real, path, to));
        assert!(said.contains("is not a device.toml's"), "{to}: {said}");
    }
    assert!(
        refused(&with(&real, "values_sha256 = \"", "values_sha256 = \"0 "))
            .contains("is not a device.toml's")
    );
}

#[test]
fn a_plan_packed_for_an_image_without_a_lease_is_refused() {
    let manifest = table(&lab("device.toml"));
    let refused =
        steps::plan_is_the_declarations(&table(&plan()), &manifest, "proven-4").unwrap_err();
    assert!(refused.contains("[install.lease.proven-4]"), "{refused}");
}

#[test]
fn a_way_back_tool_of_another_sum_or_file_is_refused() {
    let (plan, real) = (table(&plan()), lab("device.toml"));
    let refused =
        |manifest: &str| steps::way_back_tool_is_the_declared(&plan, &table(manifest)).unwrap_err();
    // [images.walleye-reboot]'s own lines: its sha256 and its path
    let sum = "sha256 = \"fd73925bffb8462f212267b9cfc120bd87b80239bbd4866856eeed6487e554ba\"\n\n# The nfc0 opener";
    assert!(
        refused(&with(&real, sum, &sum.replacen("fd73925b", "00000000", 1)))
            .contains("not [images.walleye-reboot]'s")
    );
    let path = "path = \"walleye-reboot/walleye-reboot\"";
    assert!(
        refused(&with(&real, path, "path = \"walleye-reboot/other\""))
            .contains("is not [images.walleye-reboot]'s file")
    );
    let without = with(
        &self::plan(),
        "[install.way_back.to_bootloader]",
        "[install.way_back.to_nowhere]",
    );
    assert!(
        steps::way_back_tool_is_the_declared(&table(&without), &table(&real))
            .unwrap_err()
            .contains("names no tool")
    );
}

#[test]
fn a_plan_that_writes_or_starts_another_partition_or_a_typed_slot_is_refused() {
    for (from, to) in [
        ("to = \"boot_{other}\"", "to = \"xbl_{other}\""),
        ("to = \"system_{other}\"", "to = \"system_a\""),
        ("to = \"system_{other}\"", "to = \"userdata\""),
        ("activate = \"{other}\"", "activate = \"a\""),
        ("activate = \"{other}\"", "activate = 7"),
        ("start = \"{other}\"", "start = \"b\""),
        ("via = \"android-dd\"", "via = \"fastboot\""),
        ("write = \"boot\"", "erase = \"boot\""),
        ("write = \"boot\"", "write = [\"xbl_a\"]"),
    ] {
        plan_refused(from, to, "slot_step");
    }
}

#[test]
fn a_plan_whose_root_way_back_lease_or_host_commands_differ_is_refused() {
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
    plan_refused(
        "partition = \"system_{other}\"",
        "partition = \"userdata\"",
        "partition_root",
    );
    plan_refused(
        "command = \"/sbin/init\"",
        "command = \"/bin/dd if=/dev/zero of=/dev/sda\"",
        "partition_root",
    );
    plan_refused(
        "test -e /sbin/init && {",
        "mkfs.ext4 /dev/sda; {",
        "partition_root",
    );
    plan_refused("do = \"reboot\"", "do = \"reboot-bootloader\"", "way_back");
    plan_refused(
        "back_on = [\"adb\", \"-s\", \"{serial}\", \"get-state\"]",
        "back_on = [\"fastboot\", \"-w\"]",
        "way_back",
    );
    plan_refused(
        "to = \"/tmp/walleye-reboot\"",
        "to = \"/dev/block/by-name/xbl_a\"",
        "way_back",
    );
    plan_refused(
        "--command bootloader\"",
        "--command bootloader; dd if=/dev/zero of=/dev/sda\"",
        "way_back",
    );
    plan_refused("fd73925bffb8462f", "0000000000000000", "way_back");
    plan_refused("hard_limit = 900", "hard_limit = 90000", "lease");
    plan_refused("shell_port = 23", "shell_port = 2323", "connection");
    plan_refused("user = \"root\"", "user = \"other\"", "root_connection");
    plan_refused("after = \"way-back\"", "after = \"stay\"", "after");
    plan_refused(
        "after = \"way-back\"",
        "after = \"way-back\"\nmark_successful = true",
        "mark_successful",
    );
}

#[test]
fn a_plan_with_a_step_more_a_step_less_a_ram_boot_or_another_table_is_refused() {
    let real = plan();
    let refused = |text: &str| steps::plan_is_the_reviewed_one(&table(text), None).unwrap_err();
    let missing = with(
        &real,
        "[[install.slot_step]]\nactivate = \"{other}\"\nvia = \"fastboot\"\n",
        "",
    );
    assert!(refused(&missing).contains("`slot_step` is not the reviewed plan's"));
    let twice = with(&real, "[[install.slot_step]]\nstart =", "[[install.slot_step]]\nwrite = \"boot\"\nto = \"boot_{other}\"\nvia = \"fastboot\"\n\n[[install.slot_step]]\nstart =");
    assert!(refused(&twice).contains("`slot_step` is not the reviewed plan's"));
    let ram = with(
        &real,
        "[install.partition_root]",
        "[[install.step]]\ndo = \"boot-from-ram\"\n\n[install.partition_root]",
    );
    assert!(refused(&ram).contains("`step` is not the reviewed plan's"));
    let no_root = with(&real, "[install.partition_root]", "[install.root]");
    assert!(refused(&no_root).contains("is not the reviewed plan's"));
    let beside = format!("{real}\n[extra]\nrun = \"fastboot erase userdata\"\n");
    assert!(refused(&beside).contains("`extra` beside [install]"));
}

#[test]
fn a_plan_with_a_third_image_a_second_boot_or_a_broken_sum_or_file_is_refused() {
    let real = plan();
    let refused = |text: &str| steps::plan_is_the_reviewed_one(&table(text), None).unwrap_err();
    let image = |name: &str| {
        format!("[[install.image]]\nname = \"{name}\"\nfile = \"/x\"\nsha256 = \"{}\"\n\n[[install.slot_step]]", "0".repeat(64))
    };
    let more = |name: &str| with(&real, "[[install.slot_step]]", &image(name));
    assert!(refused(&more("xbl")).contains("once each"));
    assert!(refused(&more("boot")).contains("once each"));
    assert!(refused(&with(&real, "name = \"rootfs\"", "name = \"boot\"")).contains("once each"));
    assert!(
        refused(&with(&real, "sha256 = \"8b06d486", "sha256 = \"8B06D486"))
            .contains("64 lowercase hex")
    );
    assert!(
        refused(&with(&real, "/pack/boot.img\"", "/pack/boot.img boot_a\""))
            .contains("one plain absolute path")
    );
    assert!(refused(&with(
        &real,
        "/pack/boot.img\"",
        "/pack/boot.img\"\npartition = \"xbl_a\""
    ))
    .contains("other keys"));
}

#[test]
fn the_captured_dry_run_is_the_reviewed_one_with_the_plans_images() {
    let said = steps::dry_run_is_the_plans(&table(&plan()), &dry_run()).unwrap();
    assert!(said.contains("30 lines"), "{said}");
}

/// Line 1 of a release before 0.7.0 does not say the time Android's probe is given.
#[test]
fn the_dry_run_of_the_release_before_is_refused_at_the_probe_line() {
    let refused =
        steps::dry_run_is_the_plans(&table(&plan()), &lab(BEFORE_THE_PROBE_TIME)).unwrap_err();
    assert!(
        refused.contains("line 1 is not the reviewed dry run's: `bring the phone"),
        "{refused}"
    );
}

/// The dry run of a release before the slot rules names no target slot: image-install 0.1.0's and osfact's of the
/// same plan are refused at line 3, the line that now says which slot is written and which is kept. Their line 1,
/// which 0.7.0 alone says otherwise, is put as it is now, and after it the line of the battery's question, which they
/// did not have, so that the slot line is what is judged.
#[test]
fn the_dry_runs_of_releases_before_the_slot_rules_are_refused_at_the_slot_line() {
    let now = dry_run();
    let battery = now.lines().nth(1).unwrap();
    assert!(battery.contains("getvar battery-voltage"), "{battery}");
    let earlier = [format!("{BEFORE_THE_SLOT_RULES}/dry-run.txt")];
    for path in earlier.iter().map(String::as_str).chain(EARLIER_DRY_RUNS) {
        let text = with(
            &lab(path),
            "(in Android) run",
            "within 5 s (the running system answers) run",
        )
        .replacen('\n', &format!("\n{battery}\n"), 1);
        let refused = steps::dry_run_is_the_plans(&table(&plan()), &text).unwrap_err();
        assert!(
            refused.contains("line 3 is not the reviewed dry run's: `read the slot"),
            "{path}: {refused}"
        );
    }
}

/// The pinned image-install says after the lease that the started image's slot is not asked (line 15 of the
/// capture: device.toml declares no `[install.connection] started_slot`), and after the activation's read back asks
/// the activated slot's three flags (line 11): a dry run without either line is refused there.
#[test]
fn a_dry_run_without_the_line_of_the_started_slot_or_of_the_tries_is_refused() {
    let text = dry_run();
    for (at, start, next) in [
        (
            14,
            "the slot the started image started from is not asked (not known):",
            "line 15 is not the reviewed dry run's: `enter the root on",
        ),
        (
            10,
            "the tries the bootloader gives {other}, said and never judged:",
            "line 11 is not the reviewed dry run's: `start from {other} (fastboot)",
        ),
    ] {
        let line = text.lines().nth(at).unwrap();
        assert!(line.starts_with(start), "{line}");
        let without = with(&text, &format!("{line}\n"), "");
        let refused = steps::dry_run_is_the_plans(&table(&plan()), &without).unwrap_err();
        assert!(refused.contains(next), "{refused}");
    }
}

/// proven-5's plan is proven-4-lease's but for its lease's hard limit and its images, so its dry run is
/// proven-4-lease's with those four values: one reviewed text, not two. That the pinned image-install prints
/// exactly this of the built plan is the tool's own reading of the built pack.
#[test]
fn proven_5s_plan_and_dry_run_are_proven_4_leases_where_the_plans_differ() {
    let (lease, five) = (
        table(&plan()),
        table(&lab(&format!("{CAPTURE}/proven-5-install-steps.toml"))),
    );
    let mut same = five.clone();
    for key in ["lease", "image"] {
        same["install"].as_table_mut().unwrap()[key] = lease["install"][key].clone();
    }
    assert_eq!(same, lease);
    assert_eq!(
        five["install"]["lease"]["hard_limit"].as_integer(),
        Some(4500)
    );
    let mut text = dry_run();
    let [own, fives] = [&lease, &five].map(|p| steps::images(p).unwrap());
    let refused = |text: &str| steps::dry_run_is_the_plans(&five, text).unwrap_err();
    assert!(refused(&text).contains("line 5 is not"));
    for (from, to) in own.iter().zip(&fives) {
        text = text
            .replace(&from.file, &to.file)
            .replace(&from.sha256, &to.sha256);
    }
    // the images alone are not enough: the lease line still says the other plan's limit
    assert!(refused(&text).contains("line 14 is not"));
    let text = with(&text, "never held past 900 s", "never held past 4500 s");
    steps::dry_run_is_the_plans(&five, &text).unwrap();
    assert!(steps::dry_run_is_the_plans(&lease, &text).is_err());
}

/// Each line of the proof the item asks of the dry run is in the captured text, in this order.
#[test]
fn the_dry_run_lists_the_writes_the_start_the_read_only_root_and_the_way_back_through_the_bootloader(
) {
    let text = dry_run();
    let mut lines = text.lines();
    for start in [
        "as soon as the phone answers in fastboot",
        "read the slot the device runs from:",
        "before the first write every image is held to its partition's size",
        "write rootfs to system_{other} (android-dd):",
        "write boot to boot_{other} (fastboot):",
        "activate {other} (fastboot):",
        "start from {other} (fastboot):",
        "the lease /run/walleye/lease:",
        "the slot the started image started from is not asked (not known):",
        "enter the root on system_{other}: switch-root /mm /sbin/init (the partition read-only under a 400 MiB tmpfs overlay: nothing is written to it)",
        "on the device: mount -t overlay -o lowerdir=/mm.lower,upperdir=/mm.overlay/upper,workdir=/mm.overlay/work overlay /mm",
        "over ssh to root@172.16.43.1:22: sh -c ",
        "way back once the device was started from {other}: over ssh to root@172.16.43.1:22, /home/mll/Projects/walleye-build/walleye-reboot/walleye-reboot sent to /tmp/walleye-reboot and its sha256 fd73925bffb8462f212267b9cfc120bd87b80239bbd4866856eeed6487e554ba checked there, `/tmp/walleye-reboot --command bootloader` run;",
        "way back once an activation was sent: in the bootloader, `fastboot -s $WALLEYE_SERIAL set_active THE-SLOT-IT-RAN-FROM`",
        "way back: fastboot -s $WALLEYE_SERIAL reboot",
        "declaration: /home/mll/Projects/linux-phone-oco/google-walleye-lab/device.toml reads as when the plan was made",
    ] {
        assert!(lines.any(|l| l.starts_with(start)), "no line `{start}` at its place");
    }
    // and that captured text is what the tool takes for the reviewed dry run
    steps::dry_run_is_the_plans(&table(&plan()), &text).unwrap();
}

#[test]
fn an_image_file_that_is_not_one_plain_absolute_path_is_refused() {
    let real = plan();
    for file in [
        "pack/boot.img",
        "/x/boot.img'x",
        "/x/*.img",
        "/x/../boot.img",
        "/x//boot.img",
        "/x/boot.img/",
        "/x/boot\u{200b}.img",
        "/x/<<boot.file>>",
        "/x/boot.img#",
    ] {
        let changed = with(
            &real,
            "/home/mll/Projects/walleye-build/proven-4-lease/pack/boot.img",
            file,
        );
        let refused = steps::plan_is_the_reviewed_one(&table(&changed), None).unwrap_err();
        assert!(
            refused.contains("one plain absolute path"),
            "{file}: {refused}"
        );
    }
}

#[test]
fn a_dry_run_with_carriage_returns_or_without_its_last_newline_is_refused() {
    let (real, plan) = (dry_run(), table(&plan()));
    let crlf = real.replace('\n', "\r\n");
    assert!(steps::dry_run_is_the_plans(&plan, &crlf)
        .unwrap_err()
        .contains("line 1 is not"));
    let cut = real.trim_end_matches('\n');
    assert!(steps::dry_run_is_the_plans(&plan, cut)
        .unwrap_err()
        .contains("line 31 is not"));
}

#[test]
fn a_dry_run_changed_in_any_line_is_refused_naming_the_line() {
    let real = dry_run();
    for (from, to, line) in [
        ("flash boot_{other}", "flash xbl_{other}", 7),
        ("flash boot_{other}", "flash boot_a", 7),
        ("flash boot_{other}", "erase boot_{other}", 7),
        ("getvar partition-size:boot_{other}", "getvar product", 7),
        ("at least 3700 mV", "at least 3000 mV", 2),
        ("getvar battery-voltage", "getvar battery-soc-ok", 2),
        (
            "the plan's target is slot a",
            "the plan's target is slot b",
            3,
        ),
        ("slot b is kept", "slot a is kept", 3),
        (
            "held to its partition's size",
            "written whatever its size",
            4,
        ),
        (
            "set_active {other}`",
            "set_active {other} --set-slot-successful`",
            9,
        ),
        ("set_active {other}`", "set_active a`", 9),
        (
            "getprop ro.boot.slot_suffix`",
            "getprop ro.boot.slot_suffix && dd if=x of=/dev/block/by-name/xbl_a`",
            3,
        ),
        (
            "/data/local/tmp/rootfs.img`",
            "/dev/block/by-name/xbl_a`",
            5,
        ),
        (
            "to /dev/block/by-name/system_{other}",
            "to /dev/block/by-name/xbl_a",
            5,
        ),
        (
            "blockdev --getsize64 /dev/block/by-name/system_{other}",
            "true",
            5,
        ),
        (
            "reads /dev/block/by-name/system_{other}",
            "reads nothing",
            6,
        ),
        ("blockdev --setro \"$node\"", "true", 18),
        ("-o ro,noload", "-o rw", 18),
        ("PARTNAME=system_{other}", "PARTNAME=userdata", 18),
        (
            "getvar slot-retry-count:{other}`",
            "set_active:{other}`",
            11,
        ),
        ("never held past 900 s", "never held past 9000 s", 14),
        ("is not asked (not known)", "is asked", 15),
        (
            "lowerdir=/mm.lower,upperdir=/mm.overlay/upper",
            "lowerdir=/mm.overlay/upper,upperdir=/mm.lower",
            21,
        ),
        (
            "`/tmp/walleye-reboot --command bootloader` run",
            "`/tmp/walleye-reboot --command edl` run",
            25,
        ),
        ("set_active THE-SLOT-IT-RAN-FROM", "set_active {other}", 26),
        (
            "way back: fastboot -s $WALLEYE_SERIAL reboot",
            "way back: fastboot -s $WALLEYE_SERIAL oem off-mode-charge 0",
            28,
        ),
        (
            "reads as when the plan was made",
            "has changed since the plan was made",
            30,
        ),
        ("bring the phone", "` bring the phone", 1),
        (
            "activate {other} (fastboot):",
            "then `sgdisk --zap-all /dev/block/sda`; activate {other} (fastboot):",
            9,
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
        .contains("line 31"));

    let less = with(
        &real,
        "way back once an activation was sent:",
        "\nway back once an activation was sent:",
    );
    assert!(steps::dry_run_is_the_plans(&plan, &less)
        .unwrap_err()
        .contains("line 26"));
    let swapped = with(&real, "8b06d4865d02", "000000000000");
    assert!(steps::dry_run_is_the_plans(&plan, &swapped)
        .unwrap_err()
        .contains("line 6"));
}

/// A root that writes its own lease (debian-6's) has a plan with no lease of the host's: it is the reviewed plan but
/// for that, its dry run (the pinned image-install's, captured) is the reviewed one without the lease's line, and it
/// is not the plan of an image whose host writes the lease.
#[test]
fn a_plan_of_a_root_that_writes_its_lease_is_the_reviewed_one_without_the_hosts() {
    let (plan, dry_run) = (
        table(&lab(&format!("{CAPTURE}/debian-6-install-steps.toml"))),
        lab(&format!("{CAPTURE}/debian-6-dry-run.txt")),
    );
    steps::plan_without_a_lease_is_the_reviewed_one(&plan).unwrap();
    assert!(steps::plan_is_the_reviewed_one(&plan, None)
        .unwrap_err()
        .contains("`lease`"));
    let said = steps::dry_run_is_the_plans(&plan, &dry_run).unwrap();
    assert!(said.contains("29 lines"), "{said}");
    let leased = table(&self::plan());
    assert!(steps::plan_without_a_lease_is_the_reviewed_one(&leased)
        .unwrap_err()
        .contains("`lease`"));
    let lease = self::dry_run()
        .lines()
        .find(|l| l.starts_with("the lease "))
        .unwrap()
        .to_string();
    let with_one = with(
        &dry_run,
        "\nthe slot the",
        &format!("\n{lease}\nthe slot the"),
    );
    assert!(steps::dry_run_is_the_plans(&plan, &with_one)
        .unwrap_err()
        .contains("line 14"));
}

/// `steps_lease = "root"` is the one word, stands with no hard limit, and only for a root that holds health/up.
#[test]
fn a_plan_without_a_lease_is_read_only_for_a_root_that_writes_it() {
    let plan = table(&lab(&format!("{CAPTURE}/debian-6-install-steps.toml")));
    let packed = lab("research/walleye-bootimage/2026-12-27-debian-6/composition.txt");
    let read = |word, limit, composition| {
        steps::plan_is_the_reviewed_one_for(&plan, word, limit, composition)
    };
    read(Some("root"), None, Some(packed.as_str())).unwrap();
    // proven/8's composition, as packed: no health/up
    let before = lab("research/walleye-bootimage/2026-12-26-debian-5/composition.txt");
    for composition in [None, Some(before.as_str())] {
        assert!(read(Some("root"), None, composition)
            .unwrap_err()
            .contains("health/up"));
    }
    for (word, limit) in [(Some("host"), None), (Some("root"), Some(4500))] {
        assert!(read(word, limit, Some(packed.as_str()))
            .unwrap_err()
            .contains("the one word"));
    }
    assert!(read(None, None, Some(packed.as_str()))
        .unwrap_err()
        .contains("`lease`"));
}
