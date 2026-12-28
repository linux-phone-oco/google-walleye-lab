//! The declared steps' plan against captured text, never typed stand-ins:
//!  - research/walleye-bootimage/2026-12-24-step-2-dry-run-on-image-install/install-steps.toml and
//!    dry-run.txt: the plan osfact's pack wrote for proven-4-lease into its built folder (the plan of
//!    2026-12-13-step-2-plan, kept again with its schema's line; pack.sh.txt there says how), and what the
//!    pinned image-install's `run now --dry-run` printed of it;
//!  - research/walleye-bootimage/2026-12-20-step-2-on-the-pin/dry-run.txt and
//!    2026-12-13-switch-root-foreground/dry-run.txt: the same plan's dry run by osfact, before the line that
//!    says the started image's slot is not asked, and before the tries line too: each refused;
//!  - research/walleye-bootimage/2026-12-24-proven-5/install-steps.toml: proven-5's plan, which differs from
//!    that one in its lease's hard limit and its images; its dry run is derived here, not kept;
//!  - this lab's own device.toml and tests/host/proven-images.toml; a case is one of those texts with one
//!    line changed here.

use std::fs;
use std::path::PathBuf;
use toml::Table;
use walleye_proven_image::{steps, told_of, TOLD};

const CAPTURE: &str = "research/walleye-bootimage/2026-12-24-step-2-dry-run-on-image-install";
const PROVEN_5_PLAN: &str = "research/walleye-bootimage/2026-12-24-proven-5/install-steps.toml";
const BEFORE_THE_SLOT_LINE: &str =
    "research/walleye-bootimage/2026-12-20-step-2-on-the-pin/dry-run.txt";
const BEFORE_THE_TRIES_LINE: &str =
    "research/walleye-bootimage/2026-12-13-switch-root-foreground/dry-run.txt";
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

#[test]
fn the_images_row_names_the_captured_plan_and_its_root() {
    let told = table(&lab(TOLD));
    let named = told_of(&told, IMAGE, "steps_plan").unwrap();
    assert_eq!(named, format!("{CAPTURE}/install-steps.toml"));
    let [rootfs, boot] = steps::images(&table(&plan())).unwrap();
    assert_eq!(
        table(&lab("device.toml"))["images"][IMAGE]["root_sha256"].as_str(),
        Some(rootfs.sha256.as_str())
    );
    // the pack's own record (its sums, how it was packed) stays where the pack was recorded, and the plan
    // kept beside the new dry run is that folder's plan
    let sums = lab("research/walleye-bootimage/2026-12-13-step-2-plan/SHA256SUMS");
    assert_eq!(
        table(&plan()),
        table(&lab(
            "research/walleye-bootimage/2026-12-13-step-2-plan/install-steps.toml"
        ))
    );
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
    assert!(said.contains("27 lines"), "{said}");
}

/// The pinned image-install says after the lease that the started image's slot is not asked (line 13 of the
/// capture: device.toml declares no `[install.connection] started_slot`); osfact's dry run of the same plan,
/// without that line, is refused there.
#[test]
fn the_dry_run_says_the_started_slot_is_not_asked_and_one_without_that_line_is_refused() {
    let text = dry_run();
    let line = text.lines().nth(12).unwrap();
    assert!(line.starts_with("the slot the started image started from is not asked (not known):"));
    let before = lab(BEFORE_THE_SLOT_LINE);
    assert_eq!(with(&text, &format!("{line}\n"), ""), before);
    let refused = steps::dry_run_is_the_plans(&table(&plan()), &before).unwrap_err();
    assert!(
        refused.contains("line 13 is not the reviewed dry run's: `enter the root on"),
        "{refused}"
    );
}

/// proven-5's plan is proven-4-lease's but for its lease's hard limit and its images, so its dry run is
/// proven-4-lease's with those four values: one reviewed text, not two. That the pinned image-install prints
/// exactly this of the built plan is the tool's own reading of the built pack.
#[test]
fn proven_5s_plan_and_dry_run_are_proven_4_leases_where_the_plans_differ() {
    let (lease, five) = (table(&plan()), table(&lab(PROVEN_5_PLAN)));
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
    assert!(refused(&text).contains("line 3 is not"));
    for (from, to) in own.iter().zip(&fives) {
        text = text
            .replace(&from.file, &to.file)
            .replace(&from.sha256, &to.sha256);
    }
    // the images alone are not enough: the lease line still says the other plan's limit
    assert!(refused(&text).contains("line 12 is not"));
    let text = with(&text, "never held past 900 s", "never held past 4500 s");
    steps::dry_run_is_the_plans(&five, &text).unwrap();
    assert!(steps::dry_run_is_the_plans(&lease, &text).is_err());
}

/// After the activation's read back the bootloader is asked the activated slot's three flags, and they are
/// said (line 9 of the capture); the same plan's dry run without that line is refused there.
#[test]
fn the_dry_run_asks_the_tries_after_the_activation_and_one_without_that_line_is_refused() {
    let text = dry_run();
    let line = text.lines().nth(8).unwrap();
    assert!(line.starts_with("the tries the bootloader gives {other}, said and never judged:"));
    let before = lab(BEFORE_THE_TRIES_LINE);
    let slot_line = text.lines().nth(12).unwrap();
    let without = with(&text, &format!("{line}\n"), "");
    assert_eq!(with(&without, &format!("{slot_line}\n"), ""), before);
    let refused = steps::dry_run_is_the_plans(&table(&plan()), &before).unwrap_err();
    assert!(
        refused.contains("line 9 is not the reviewed dry run's: `start from {other} (fastboot)"),
        "{refused}"
    );
}

/// Each line of the proof the item asks of the dry run is in the captured text, in this order.
#[test]
fn the_dry_run_lists_the_writes_the_start_the_read_only_root_and_the_way_back_through_the_bootloader(
) {
    let text = dry_run();
    let mut lines = text.lines();
    for start in [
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
        .contains("line 28 is not"));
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
            "mount -o ro \"$node\" /mm.lower",
            "mount -o rw \"$node\" /mm.lower",
            16,
        ),
        ("PARTNAME=system_{other}", "PARTNAME=userdata", 16),
        ("getvar slot-retry-count:{other}`", "set_active:{other}`", 9),
        ("never held past 900 s", "never held past 9000 s", 12),
        ("is not asked (not known)", "is asked", 13),
        (
            "lowerdir=/mm.lower,upperdir=/mm.overlay/upper",
            "lowerdir=/mm.overlay/upper,upperdir=/mm.lower",
            19,
        ),
        (
            "`/tmp/walleye-reboot --command bootloader` run",
            "`/tmp/walleye-reboot --command edl` run",
            23,
        ),
        ("set_active THE-SLOT-IT-RAN-FROM", "set_active {other}", 24),
        (
            "way back: fastboot -s $WALLEYE_SERIAL reboot",
            "way back: fastboot -s $WALLEYE_SERIAL oem off-mode-charge 0",
            26,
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
        .contains("line 28"));
    let less = with(
        &real,
        "way back once an activation was sent:",
        "\nway back once an activation was sent:",
    );
    assert!(steps::dry_run_is_the_plans(&plan, &less)
        .unwrap_err()
        .contains("line 24"));
    let swapped = with(&real, "8b06d4865d02", "000000000000");
    assert!(steps::dry_run_is_the_plans(&plan, &swapped)
        .unwrap_err()
        .contains("line 4"));
}

/// proven-9's root writes its own lease, so its plan carries no lease of the host's: it is the reviewed plan but
/// for that, its dry run (the pinned image-install's, kept beside it) is the reviewed one without the lease's line,
/// and it is not the plan of an image whose host writes the lease.
#[test]
fn a_plan_of_a_root_that_writes_its_lease_is_the_reviewed_one_without_the_hosts() {
    const PLAN: &str = "research/walleye-bootimage/2026-12-27-debian-6-steps";
    let (plan, dry_run) = (
        table(&lab(&format!("{PLAN}/install-steps.toml"))),
        lab(&format!("{PLAN}/dry-run.txt")),
    );
    steps::plan_without_a_lease_is_the_reviewed_one(&plan).unwrap();
    assert!(steps::plan_is_the_reviewed_one(&plan, None)
        .unwrap_err()
        .contains("`lease`"));
    let said = steps::dry_run_is_the_plans(&plan, &dry_run).unwrap();
    assert!(said.contains("26 lines"), "{said}");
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
        .contains("line 12"));
}

/// `steps_lease = "root"` is the one word, stands with no hard limit, and only for a root that holds health/up.
#[test]
fn a_plan_without_a_lease_is_read_only_for_a_root_that_writes_it() {
    let plan = table(&lab(
        "research/walleye-bootimage/2026-12-27-debian-6-steps/install-steps.toml",
    ));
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
