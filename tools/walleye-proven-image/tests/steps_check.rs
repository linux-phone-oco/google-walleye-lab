//! The tool's own check of the declared steps' plan, run as the program: what it says where the image is
//! not built, where it is built without its plan, and where the plan's files are not the pack's own.
//! The lab is this repository (its device.toml and tests/host/proven-images.toml). The plans its rows name were
//! made before the slot rules; a case that reads past them holds, at the rows' own paths, the plans made again by
//! the pinned image-install (research/walleye-bootimage/2026-12-28-slot-rules-dry-run). The built folder is made up
//! in a temporary folder and holds no real image, so only this one check's line is read - the others skip or fail
//! as they must.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const CHECK: &str =
    "the plan of the declared steps writes the spare slot's system and boot and nothing else";
const CAPTURE: &str = "research/walleye-bootimage/2026-12-28-slot-rules-dry-run";
/// The pinned release's dry runs of the plans in `CAPTURE`.
const DRY_RUNS: &str = "research/walleye-bootimage/2026-12-29-image-install-070";
const LEASE_PLAN: &str =
    "research/walleye-bootimage/2026-12-24-step-2-dry-run-on-image-install/install-steps.toml";
const LEASE_DRY_RUN: &str =
    "research/walleye-bootimage/2026-12-24-step-2-dry-run-on-image-install/dry-run.txt";
const PROVEN_5_PLAN: &str = "research/walleye-bootimage/2026-12-24-proven-5/install-steps.toml";
const BUILT: &str = "/home/mll/Projects/walleye-build/proven-4-lease";

fn lab() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("steps-check-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("pack")).unwrap();
    dir
}

fn put(lab: &Path, file: &str, text: &str) {
    let file = lab.join(file);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, text).unwrap();
}

fn read(lab: &Path, file: &str) -> String {
    let file = lab.join(file);
    fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
}

/// The device.toml the captured plans are held to, as the lab host's clone had it.
const HELD_TO: &str = "/home/mll/Projects/linux-phone-oco/google-walleye-lab/device.toml";

/// A lab like this one whose plans of proven-4-lease and proven-5 are the ones made again with the slot rules, held
/// to its own device.toml.
fn captured_lab(name: &str) -> PathBuf {
    let made = scratch(name);
    for file in [
        "device.toml",
        "kernel/topics.toml",
        "tests/host/proven-images.toml",
    ] {
        put(&made, file, &read(&lab(), file));
    }
    let own = made.join("device.toml").display().to_string();
    for (capture, at) in [
        (format!("{CAPTURE}/install-steps.toml"), LEASE_PLAN),
        (format!("{DRY_RUNS}/dry-run.txt"), LEASE_DRY_RUN),
        (
            format!("{CAPTURE}/proven-5-install-steps.toml"),
            PROVEN_5_PLAN,
        ),
    ] {
        let text = read(&lab(), &capture);
        assert!(text.contains(HELD_TO), "{capture} is held to another file");
        put(&made, at, &text.replace(HELD_TO, &own));
    }
    made
}

/// The line the program prints for the steps check of proven-4-lease, read in `lab` with `build`.
fn steps_line(lab: &Path, build: &Path) -> String {
    steps_line_of("proven-4-lease", lab, build)
}

fn steps_line_of(image: &str, lab: &Path, build: &Path) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_walleye-proven-image"))
        .args(["--image", image, "--lab"])
        .arg(lab)
        .arg("--build")
        .arg(build)
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    text.lines()
        .find(|l| l.contains(CHECK))
        .unwrap_or_else(|| panic!("no line of the check in:\n{text}"))
        .to_string()
}

#[test]
fn an_image_not_built_here_is_not_known_yet_never_a_pass() {
    let (made, build) = (captured_lab("unbuilt-lab"), scratch("unbuilt"));
    let line = steps_line(&made, &build);
    assert!(
        line.starts_with(&format!("skip {CHECK}: no built image in")),
        "{line}"
    );
    fs::remove_dir_all(made).unwrap();
    fs::remove_dir_all(build).unwrap();
}

#[test]
fn a_row_whose_plan_was_made_before_the_slot_rules_fails_saying_so() {
    for image in ["proven-4-lease", "proven-5"] {
        let build = scratch(&format!("before-{image}"));
        let line = steps_line_of(image, &lab(), &build);
        assert!(
            line.starts_with(&format!("FAIL {CHECK}")),
            "{image}: {line}"
        );
        assert!(
            line.contains("made before image-install's slot rules"),
            "{image}: {line}"
        );
        fs::remove_dir_all(build).unwrap();
    }
}

/// The root the plan writes is the one `[images.NAME] root_sha256` declares: another sum, or none, fails.
#[test]
fn a_root_the_manifest_does_not_declare_for_the_image_fails() {
    const ROOT: &str = "8b06d4865d02f80009c859e645b166ba22ca4b93ac874caaa54941fe39ac8778";
    for (to, says, name) in [
        (
            format!("root_sha256 = \"{}\"", "0".repeat(64)),
            "not the root_sha256 [images.proven-4-lease] declares",
            "other-root",
        ),
        (
            String::new(),
            "[images.proven-4-lease] declares no root_sha256",
            "no-root",
        ),
    ] {
        let (made, build) = (captured_lab(&format!("{name}-lab")), scratch(name));
        let manifest = read(&made, "device.toml");
        let line = format!("root_sha256 = \"{ROOT}\"");
        assert!(manifest.contains(&line), "device.toml declares no {line}");
        put(&made, "device.toml", &manifest.replace(&line, &to));

        let line = steps_line(&made, &build);
        assert!(line.starts_with(&format!("FAIL {CHECK}")), "{name}: {line}");
        assert!(line.contains(says), "{name}: {line}");
        fs::remove_dir_all(made).unwrap();
        fs::remove_dir_all(build).unwrap();
    }
}

#[test]
fn an_image_built_without_its_steps_plan_fails() {
    let (made, build) = (captured_lab("no-plan-lab"), scratch("no-plan"));
    fs::write(build.join("pack/boot.img"), b"").unwrap();
    let line = steps_line(&made, &build);
    assert!(line.starts_with(&format!("FAIL {CHECK}")), "{line}");
    assert!(
        line.contains("a run has no plan of this pack to take"),
        "{line}"
    );
    fs::remove_dir_all(made).unwrap();
    fs::remove_dir_all(build).unwrap();
}

/// A captured lab whose proven-4-lease plan, and its kept dry run, write files that are not the built pack's
/// own: `from` (a path under the real built folder) becomes `to` in both. The built folder holds that plan.
fn lab_whose_plan_writes(from: &str, to: &str, name: &str) -> (PathBuf, PathBuf) {
    let (made, build) = (captured_lab(&format!("{name}-lab")), scratch(name));
    for file in [LEASE_PLAN, LEASE_DRY_RUN] {
        let text = read(&made, file);
        let changed = text.replace(from, to);
        assert_ne!(changed, text, "`{from}` is not in {file}");
        put(&made, file, &changed);
    }
    fs::copy(made.join(LEASE_PLAN), build.join("pack/install-steps.toml")).unwrap();
    fs::write(build.join("pack/boot.img"), b"").unwrap();
    (made, build)
}

/// proven-5's plan, made again with the slot rules, is the reviewed one with its row's hard limit
/// (`steps_hard_limit`), and the kept dry run that stands for it is proven-4-lease's (`steps_dry_run_of`): read
/// whole, only the built pack is left to read.
#[test]
fn proven_5s_named_plan_is_read_and_its_pack_not_built_here_is_not_known_yet() {
    let (made, build) = (captured_lab("unbuilt-5-lab"), scratch("unbuilt-5"));
    let line = steps_line_of("proven-5", &made, &build);
    assert!(
        line.starts_with(&format!("skip {CHECK}: no built image in")),
        "{line}"
    );
    fs::remove_dir_all(made).unwrap();
    fs::remove_dir_all(build).unwrap();
}

#[test]
fn proven_5s_row_that_does_not_say_what_its_plan_differs_in_fails() {
    const LIMIT: &str = "steps_hard_limit = 4500";
    const DRY_RUN: &str = "steps_dry_run_of = \"proven-4-lease\"";
    for (from, to, says, name) in [
        (
            LIMIT,
            "steps_hard_limit = 45000",
            "`lease` is not the reviewed plan's",
            "other-limit",
        ),
        (LIMIT, "", "`lease` is not the reviewed plan's", "no-limit"),
        (
            LIMIT,
            "steps_hard_limit = \"4500\"",
            "steps_hard_limit is not a whole number",
            "text-limit",
        ),
        (DRY_RUN, "", "dry-run.txt", "no-dry-run"),
        (
            DRY_RUN,
            "steps_dry_run_of = \"proven-4\"",
            "names no steps_plan for proven-4",
            "dry-run-of-none",
        ),
    ] {
        let (made, build) = (captured_lab(&format!("{name}-lab")), scratch(name));
        // the key stands at a line's start, and only proven-5's row has it
        let rows = read(&made, "tests/host/proven-images.toml");
        let line = rows.lines().find(|l| l.starts_with(from)).unwrap();
        put(
            &made,
            "tests/host/proven-images.toml",
            &rows.replace(line, to),
        );

        let line = steps_line_of("proven-5", &made, &build);
        assert!(line.starts_with(&format!("FAIL {CHECK}")), "{name}: {line}");
        assert!(line.contains(says), "{name}: {line}");
        fs::remove_dir_all(made).unwrap();
        fs::remove_dir_all(build).unwrap();
    }
}

/// image-install holds a plan to the file it names, and runs it unchecked where that file is not there: the built
/// plan is held to the lab's own device.toml, never to a copy of it or to another one.
#[test]
fn a_built_plan_held_to_another_device_toml_fails() {
    let (made, build) = (captured_lab("other-held-lab"), scratch("other-held"));
    let elsewhere = made.join("elsewhere/device.toml");
    put(&made, "elsewhere/device.toml", &read(&made, "device.toml"));
    let own = made.join("device.toml").display().to_string();
    for file in [LEASE_PLAN, LEASE_DRY_RUN] {
        let text = read(&made, file);
        let changed = text.replace(&own, &elsewhere.display().to_string());
        assert_ne!(changed, text, "{file}");
        put(&made, file, &changed);
    }
    fs::copy(made.join(LEASE_PLAN), build.join("pack/install-steps.toml")).unwrap();
    fs::write(build.join("pack/boot.img"), b"").unwrap();

    let line = steps_line(&made, &build);
    assert!(line.starts_with(&format!("FAIL {CHECK}")), "{line}");
    assert!(
        line.contains("the plan is held to") && line.contains("elsewhere/device.toml"),
        "{line}"
    );
    fs::remove_dir_all(made).unwrap();
    fs::remove_dir_all(build).unwrap();
}

#[test]
fn a_plan_whose_files_are_not_the_built_packs_own_fails() {
    // the reviewed plan and dry run hold for any file path, so only the tie to the built folder refuses these
    for (to, name) in [
        ("/tmp", "elsewhere"),
        ("/home/mll/Projects/walleye-build/proven-4", "another-image"),
    ] {
        let (made, build) = lab_whose_plan_writes(BUILT, to, name);
        let line = steps_line(&made, &build);
        assert!(line.starts_with(&format!("FAIL {CHECK}")), "{line}");
        assert!(line.contains("which is not the built pack's own"), "{line}");
        fs::remove_dir_all(made).unwrap();
        fs::remove_dir_all(build).unwrap();
    }
}
