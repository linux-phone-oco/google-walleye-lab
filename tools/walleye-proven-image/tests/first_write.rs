//! The first write's plan and dry run against captured text: research/walleye-bootimage/2026-12-29-image-install-090
//! (write-install-steps.toml, write-plan-device.toml.txt, write-dry-run.txt: what image-install 0.9.0's `plan now` and
//! `run now --dry-run` made and said of the set of debian-root/self-start/f6860ef2c2fa), and the dry runs that 0.5.0
//! and 0.4.0 printed of that set before, which are refused. A case is one of those texts with
//! one thing changed here. The program's own cases run it on a pack made up in a temporary folder, whose image-install
//! is a stand-in that prints the text the case gives it: the real one's refusals are image-install's own to show.

use sha2::{Digest, Sha256};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use toml::Table;
use walleye_debian_root::facts::Facts;
use walleye_debian_root::itself::{declaration, plan_declaration};
use walleye_proven_image::steps;

/// The pinned release's plan of the first write and its dry run of it.
const CAPTURE: &str = "research/walleye-bootimage/2026-12-29-image-install-090";
const DRY_RUN: &str = "research/walleye-bootimage/2026-12-29-image-install-090/write-dry-run.txt";
/// What image-install 0.5.0 printed of the plan 0.4.0 made of the same set: line 1 does not say the time Android's
/// probe is given.
const BEFORE_THE_PROBE_TIME: &str =
    "research/walleye-bootimage/2026-12-28-image-install-050/write-dry-run.txt";
/// What image-install 0.4.0 printed of its plan of the set: one dd for the root.
const ONE_DD: &str = "research/walleye-bootimage/2026-12-28-slot-rules-dry-run/write-dry-run.txt";
const PACKED: &str = "/home/mll/Projects/walleye-build/debian-root/self-start/f6860ef2c2fa";
const ROOTFS: &str = "76795754baeca8622ef6ef1c4864607f880aa2643608359f7ca3fddb01267ec1";
const BOOT: &str = "e747c1017989cc7724d60bdd7eeac246448328bfd398f9aef8b38eb761efc0a2";
const HELD_TO: &str = "/home/mll/Projects/linux-phone-oco/google-walleye-lab/research/walleye-bootimage/2026-12-29-image-install-090/write-plan-device.toml.txt";
/// The declaration the plan of the releases before the battery's floor was held to.
const HELD_BEFORE: &str = "/home/mll/Projects/linux-phone-oco/google-walleye-lab/research/walleye-bootimage/2026-12-28-slot-rules-dry-run/write-plan-device.toml.txt";

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_repo(path: &str) -> String {
    let p = repo().join(path);
    fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn captured(file: &str) -> String {
    read_repo(&format!("{CAPTURE}/{file}"))
}

fn table(text: &str) -> Table {
    text.parse().expect("toml")
}

/// `text` with `from`, which it must hold, replaced everywhere; a case that replaces nothing is a broken test.
fn with(text: &str, from: &str, to: &str) -> String {
    assert!(text.contains(from), "`{from}` is not in the text");
    text.replace(from, to)
}

/// The captured plan and dry run of a pack in `folder` holding images of these sums: the files, the sums and the
/// declaration they are held to are the only things another pack says otherwise.
fn of_pack(folder: &str, rootfs: &str, boot: &str) -> (String, String) {
    let as_of = |text: String| {
        let text = with(&text, HELD_TO, &format!("{folder}/plan-device.toml"));
        let text = with(&text, PACKED, folder);
        with(&with(&text, ROOTFS, rootfs), BOOT, boot)
    };
    (
        as_of(captured("write-install-steps.toml")),
        as_of(read_repo(DRY_RUN)),
    )
}

#[test]
fn the_dry_run_of_the_release_before_is_refused_at_the_probe_line() {
    let (plan, _) = of_pack("/packs/a", ROOTFS, BOOT);
    let earlier = read_repo(BEFORE_THE_PROBE_TIME)
        .replace(HELD_BEFORE, "/packs/a/plan-device.toml")
        .replace(PACKED, "/packs/a");
    let refused = steps::write_dry_run_is_the_plans(&table(&plan), &earlier).unwrap_err();
    assert!(refused.contains("line 1 is not the reviewed"), "{refused}");
}

/// image-install 0.5.0 writes and reads back in pieces of 16 MiB; a dry run that says one dd is another release's.
/// Lines 1 and 2 of 0.4.0's capture are put as they are now, so that the write is what is judged: line 1 says the
/// time Android's probe is given, and the line of the battery's question, which it did not have, is put after it.
#[test]
fn an_earlier_releases_dry_run_with_one_dd_is_refused_at_the_write() {
    let (plan, now) = of_pack("/packs/a", ROOTFS, BOOT);
    let battery = now.lines().nth(1).unwrap();
    assert!(battery.contains("getvar battery-voltage"), "{battery}");
    let earlier = with(
        &read_repo(ONE_DD),
        "(in Android) run",
        "within 5 s (the running system answers) run",
    )
    .replacen('\n', &format!("\n{battery}\n"), 1)
    .replace(HELD_BEFORE, "/packs/a/plan-device.toml")
    .replace(PACKED, "/packs/a");
    let refused = steps::write_dry_run_is_the_plans(&table(&plan), &earlier).unwrap_err();
    assert!(refused.contains("line 5 is not the reviewed"), "{refused}");
}

#[test]
fn the_captured_write_plan_and_its_dry_run_are_the_reviewed_ones() {
    // held to a device.toml of its own name in the research folder: the real pack's is its plan-device.toml
    let (plan, dry_run) = of_pack("/packs/a", ROOTFS, BOOT);
    let said = steps::write_plan_is_the_reviewed_one(&table(&plan)).unwrap();
    assert!(
        said.contains("slot a its target") && said.contains("slot b kept"),
        "{said}"
    );
    let said = steps::write_dry_run_is_the_plans(&table(&plan), &dry_run).unwrap();
    assert!(said.contains("12 lines"), "{said}");
}

#[test]
fn another_packs_files_and_sums_pass_as_the_reviewed_text_holds_them_by_placeholder() {
    let (plan, dry_run) = of_pack("/packs/b", &"1".repeat(64), &"2".repeat(64));
    steps::write_plan_is_the_reviewed_one(&table(&plan)).unwrap();
    steps::write_dry_run_is_the_plans(&table(&plan), &dry_run).unwrap();
}

#[test]
fn a_dry_run_that_differs_in_anything_else_is_refused_naming_the_line() {
    let (plan, real) = of_pack("/packs/a", ROOTFS, BOOT);
    let plan = table(&plan);
    for (from, to, line) in [
        ("bring the phone", "` bring the phone", 1),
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
            "to /dev/block/by-name/system_{other}",
            "to /dev/block/by-name/userdata",
            5,
        ),
        (
            "blockdev --getsize64 /dev/block/by-name/system_{other}",
            "true",
            5,
        ),
        ("/data/local/tmp/rootfs.img`", "/dev/block/sda`", 5),
        ("flash boot_{other}", "flash boot_a", 7),
        ("flash boot_{other}", "flash xbl_{other}", 7),
        ("after = \"stay\"", "after = \"way-back\"", 9),
        (
            "way back: fastboot -s $WALLEYE_SERIAL reboot",
            "way back: fastboot -s $WALLEYE_SERIAL erase userdata",
            10,
        ),
        (
            "reads as when the plan was made",
            "has changed since the plan was made",
            12,
        ),
    ] {
        let refused = steps::write_dry_run_is_the_plans(&plan, &with(&real, from, to)).unwrap_err();
        assert!(
            refused.contains(&format!("line {line} is not the reviewed")),
            "{from} -> {to}: {refused}"
        );
    }
    let activated = with(
        &real,
        "after the last step:",
        "activate {other} (fastboot): in the bootloader, `fastboot -s $WALLEYE_SERIAL set_active {other}`\nafter the last step:",
    );
    assert!(steps::write_dry_run_is_the_plans(&plan, &activated)
        .unwrap_err()
        .contains("line 9"));
    let more = format!("{real}then: `fastboot -s $WALLEYE_SERIAL erase userdata`\n");
    assert!(steps::write_dry_run_is_the_plans(&plan, &more)
        .unwrap_err()
        .contains("line 13"));
    let cut = real.trim_end_matches('\n');
    assert!(steps::write_dry_run_is_the_plans(&plan, cut)
        .unwrap_err()
        .contains("line 13"));
    // the sum in the text is not the plan's
    let other_sum = with(&real, &ROOTFS[..12], "000000000000");
    assert!(steps::write_dry_run_is_the_plans(&plan, &other_sum)
        .unwrap_err()
        .contains("line 6"));
}

#[test]
fn a_write_plan_that_says_more_or_less_than_the_two_writes_is_refused() {
    let (plan, _) = of_pack("/packs/a", ROOTFS, BOOT);
    let refused = |text: &str| steps::write_plan_is_the_reviewed_one(&table(text)).unwrap_err();
    for (from, to, key) in [
        ("to = \"system_{other}\"", "to = \"userdata\"", "slot_step"),
        ("to = \"boot_{other}\"", "to = \"boot_a\"", "slot_step"),
        ("target_slot = \"a\"", "target_slot = \"b\"", "target_slot"),
        ("kept_slot = \"b\"", "kept_slot = \"a\"", "kept_slot"),
        ("do = \"reboot\"", "do = \"erase\"", "way_back"),
    ] {
        let said = refused(&with(&plan, from, to));
        assert!(
            said.contains(&format!("`{key}` is not the reviewed plan's")),
            "{from} -> {to}: {said}"
        );
    }
    let activated =
        format!("{plan}\n[[install.slot_step]]\nactivate = \"{{other}}\"\nvia = \"fastboot\"\n");
    assert!(refused(&activated).contains("`slot_step`"));
    let started = format!("{plan}\n[install.partition_root]\npartition = \"userdata\"\n");
    assert!(refused(&started).contains("`partition_root`"));
    // the write is held to its pack's own plan-device.toml, never to the lab's device.toml or to none
    assert!(refused(&with(&plan, "/plan-device.toml", "/device.toml"))
        .contains("is not a plan-device.toml's"));
    assert!(
        refused(&with(&plan, "[install.declaration]", "[install.other]"))
            .contains("`other` is not the reviewed plan's")
    );
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("first-write-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn sum(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// A lab like this one, whose proven root is the made-up rootfs.img, and a pack of its first write, both in
/// temporary folders. image-install is a stand-in that prints the pack's `printed.txt`.
struct Made {
    lab: PathBuf,
    pack: PathBuf,
}
impl Made {
    fn new(name: &str) -> Made {
        let (lab, packs) = (
            scratch(&format!("{name}-lab")),
            scratch(&format!("{name}-packs")),
        );
        let manifest = fs::read_to_string(repo().join("device.toml")).unwrap();
        // a first write starts from a proven root: proven-9's here, whatever the tool packs now
        let packed = table(&manifest)["procedures"]["walleye-debian-root"]["image"]
            .as_str()
            .unwrap()
            .to_string();
        let manifest = with(
            &manifest,
            &format!("image = \"{packed}\""),
            "image = \"proven-9\"",
        );
        let proven = table(&manifest)["images"]["proven-9"]["root_sha256"]
            .as_str()
            .unwrap()
            .to_string();
        let manifest = with(&manifest, &proven, &sum(b"the proven root"));
        write(&lab.join("device.toml"), &manifest);
        write(&lab.join("tests/host/proven-images.toml"), "");
        let stand_in = lab.join("image-install-stand-in");
        // run now --plan PACK/install-steps.toml --dry-run
        write(
            &stand_in,
            "#!/bin/sh\ncat \"$(dirname \"$4\")/printed.txt\"\n",
        );
        fs::set_permissions(&stand_in, fs::Permissions::from_mode(0o755)).unwrap();
        write(
            &lab.join("bin/install-image-install.sh"),
            &format!("echo {}\n", stand_in.display()),
        );
        // the pack's folder is named by the sum of its own SHA256SUMS
        let set = fs::canonicalize(&packs).unwrap().join("set");
        fs::create_dir(&set).unwrap();
        fs::write(set.join("rootfs.img"), b"the proven root").unwrap();
        fs::write(set.join("boot.img"), b"the boot that enters it").unwrap();
        let facts = Facts::of(&lab.join("device.toml"), &manifest).unwrap();
        write(
            &set.join("device.toml"),
            &declaration(&manifest, &facts).unwrap(),
        );
        write(
            &set.join("plan-device.toml"),
            &plan_declaration(&manifest).unwrap(),
        );
        let sums = sums_of(&set);
        write(&set.join("SHA256SUMS"), &sums);
        let pack = set.with_file_name(&sum(sums.as_bytes())[..12]);
        fs::rename(&set, &pack).unwrap();
        let (plan, dry_run) = of_pack(
            pack.to_str().unwrap(),
            &sum(b"the proven root"),
            &sum(b"the boot that enters it"),
        );
        write(&pack.join("install-steps.toml"), &plan);
        write(&pack.join("dry-run.txt"), &dry_run);
        write(&pack.join("printed.txt"), &dry_run);
        Made { lab, pack }
    }

    /// The plan and both dry runs say `to` where they said `from`.
    fn change_what_is_read(&self, from: &str, to: &str) {
        for file in ["install-steps.toml", "dry-run.txt", "printed.txt"] {
            self.change(&self.pack.join(file), from, to);
        }
    }

    fn change(&self, file: &Path, from: &str, to: &str) {
        let text = fs::read_to_string(file).unwrap();
        fs::write(file, with(&text, from, to)).unwrap();
    }

    fn run(&self) -> Output {
        Command::new(env!("CARGO_BIN_EXE_walleye-proven-image"))
            .arg("--write-pack")
            .arg(&self.pack)
            .arg("--lab")
            .arg(&self.lab)
            .output()
            .unwrap()
    }

    /// The program fails with a line that says `why`.
    fn fails(self, why: &str) {
        let out = self.run();
        let text = String::from_utf8_lossy(&out.stdout).to_string();
        assert_eq!(out.status.code(), Some(1), "{why}: {text}");
        assert!(
            text.lines()
                .any(|l| l.starts_with("FAIL ") && l.contains(why)),
            "no FAIL line saying `{why}`:\n{text}"
        );
        self.remove();
    }

    fn remove(self) {
        fs::remove_dir_all(self.lab).unwrap();
        fs::remove_dir_all(self.pack.parent().unwrap()).unwrap();
    }
}

/// SHA256SUMS of these files of `dir`, as walleye-debian-root keeps the list (keep.rs).
fn sums_of(dir: &Path) -> String {
    ["boot.img", "rootfs.img", "device.toml", "plan-device.toml"]
        .map(|file| format!("{}  {file}\n", sum(&fs::read(dir.join(file)).unwrap())))
        .concat()
}

#[test]
fn the_program_passes_a_pack_whose_plan_and_dry_runs_are_the_reviewed_ones() {
    let made = Made::new("pass");
    let out = made.run();
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    assert_eq!(out.status.code(), Some(0), "{text}");
    assert!(text.contains("pass walleye-proven-image host"), "{text}");
    made.remove();
}

#[test]
fn the_program_says_a_pack_that_is_not_here_is_not_known_yet() {
    let made = Made::new("absent");
    fs::remove_dir_all(&made.pack).unwrap();
    let out = made.run();
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    assert_eq!(out.status.code(), Some(2), "{text}");
    fs::create_dir_all(&made.pack).unwrap();
    made.remove();
}

#[test]
fn a_write_plan_held_to_another_file_fails() {
    let made = Made::new("another-file");
    let elsewhere = made.lab.join("plan-device.toml");
    fs::copy(made.pack.join("plan-device.toml"), &elsewhere).unwrap();
    let own = made.pack.join("plan-device.toml").display().to_string();
    made.change_what_is_read(&own, &elsewhere.display().to_string());
    made.fails("the plan is held to");
}

/// A link to the right file reads the same today; once it is gone image-install only warns and runs unchecked.
#[test]
fn a_write_plan_held_through_a_link_fails() {
    let made = Made::new("through-a-link");
    let link = made.lab.join("plan-device.toml");
    std::os::unix::fs::symlink(made.pack.join("plan-device.toml"), &link).unwrap();
    let own = made.pack.join("plan-device.toml").display().to_string();
    made.change_what_is_read(&own, &link.display().to_string());
    made.fails("the plan is held to");
}

#[test]
fn a_plan_that_does_more_than_the_two_writes_fails_beside_an_unchanged_dry_run() {
    let made = Made::new("one-step-more");
    let plan = made.pack.join("install-steps.toml");
    let mut text = fs::read_to_string(&plan).unwrap();
    text.push_str("\n[[install.slot_step]]\nactivate = \"{other}\"\nvia = \"fastboot\"\n");
    fs::write(plan, text).unwrap();
    made.fails("`slot_step` is not the reviewed plan's");
}

/// boot.img is what goes to the slot, and the dry run says only its sum: it is the one that was kept.
#[test]
fn a_boot_image_changed_in_the_kept_pack_fails() {
    let (old, new) = (sum(b"the boot that enters it"), sum(b"another boot"));
    let made = Made::new("boot-changed");
    fs::write(made.pack.join("boot.img"), b"another boot").unwrap();
    made.change_what_is_read(&old, &new);
    made.fails("boot.img is not as SHA256SUMS kept it");

    let made = Made::new("list-changed-too");
    fs::write(made.pack.join("boot.img"), b"another boot").unwrap();
    made.change_what_is_read(&old, &new);
    made.change(&made.pack.join("SHA256SUMS"), &old, &new);
    made.fails("is not named by its SHA256SUMS");
}

#[test]
fn a_pack_whose_init_is_not_the_one_the_lab_declares_now_fails() {
    let made = Made::new("older-init");
    made.change(
        &made.lab.join("device.toml"),
        "self_start_listen_wait = 45",
        "self_start_listen_wait = 46",
    );
    made.fails("[boot]");
}

#[test]
fn a_first_write_of_a_root_no_run_proved_fails() {
    let made = Made::new("unproven-root");
    made.change(
        &made.lab.join("device.toml"),
        "name = \"up\"\nrun = \"78\"\n",
        "name = \"up\"\n",
    );
    made.fails("brings up, which has no run");
}

#[test]
fn a_pack_made_from_a_declaration_the_lab_no_longer_makes_fails() {
    let made = Made::new("older-declaration");
    made.change(
        &made.lab.join("device.toml"),
        "write_wait = 600",
        "write_wait = 601",
    );
    made.fails("is not what this lab's device.toml declares");
}

#[test]
fn a_pack_whose_root_is_not_the_proven_one_or_whose_files_differ_from_the_plan_fails() {
    let made = Made::new("other-root");
    made.change(
        &made.lab.join("device.toml"),
        &sum(b"the proven root"),
        &"3".repeat(64),
    );
    made.fails("not the proven root");

    let made = Made::new("other-boot");
    fs::write(made.pack.join("boot.img"), b"another boot").unwrap();
    made.fails("is not the sha256 the plan names");
}

#[test]
fn a_kept_or_printed_dry_run_that_differs_fails() {
    for (file, name) in [("dry-run.txt", "kept"), ("printed.txt", "printed")] {
        let made = Made::new(&format!("differs-{name}"));
        made.change(&made.pack.join(file), "flash boot_{other}", "flash boot_a");
        made.fails("line 7 is not the reviewed");
    }
}
