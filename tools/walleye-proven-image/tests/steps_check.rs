//! The tool's own check of the declared steps' plan, run as the program: what it says where the image is
//! not built, where it is built without its plan, and where the plan's files are not the pack's own.
//! The lab is this repository (its device.toml, tests/host/proven-images.toml and the captured plan of
//! research/walleye-bootimage/2026-12-20-step-2-on-the-pin); the built folder is made up in a temporary folder
//! and holds no real image, so only this one check's line is read - the others skip or fail as they must.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const CHECK: &str =
    "the plan of the declared steps writes the spare slot's system and boot and nothing else";
const CAPTURE: &str = "research/walleye-bootimage/2026-12-24-step-2-dry-run-on-image-install";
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
    let build = scratch("unbuilt");
    let line = steps_line(&lab(), &build);
    assert!(
        line.starts_with(&format!("skip {CHECK}: no built image in")),
        "{line}"
    );
    fs::remove_dir_all(build).unwrap();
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
        let (made, build) = (scratch(&format!("{name}-lab")), scratch(name));
        for file in [
            "device.toml",
            "tests/host/proven-images.toml",
            "kernel/topics.toml",
            &format!("{CAPTURE}/install-steps.toml"),
            &format!("{CAPTURE}/dry-run.txt"),
        ] {
            fs::create_dir_all(made.join(file).parent().unwrap()).unwrap();
            let mut text = fs::read_to_string(lab().join(file)).unwrap();
            if file == "device.toml" {
                let line = format!("root_sha256 = \"{ROOT}\"");
                assert!(text.contains(&line), "device.toml declares no {line}");
                text = text.replace(&line, &to);
            }
            fs::write(made.join(file), text).unwrap();
        }
        let line = steps_line(&made, &build);
        assert!(line.starts_with(&format!("FAIL {CHECK}")), "{name}: {line}");
        assert!(line.contains(says), "{name}: {line}");
        fs::remove_dir_all(made).unwrap();
        fs::remove_dir_all(build).unwrap();
    }
}

#[test]
fn an_image_built_without_its_steps_plan_fails() {
    let build = scratch("no-plan");
    fs::write(build.join("pack/boot.img"), b"").unwrap();
    let line = steps_line(&lab(), &build);
    assert!(line.starts_with(&format!("FAIL {CHECK}")), "{line}");
    assert!(
        line.contains("a run has no plan of this pack to take"),
        "{line}"
    );
    fs::remove_dir_all(build).unwrap();
}

/// A lab like this one whose named plan, and its kept dry run, write files that are not the built pack's
/// own: `from` (a path under the real built folder) becomes `to` in both. The built folder holds that plan.
fn lab_whose_plan_writes(from: &str, to: &str, name: &str) -> (PathBuf, PathBuf) {
    let (real, made, build) = (lab(), scratch(&format!("{name}-lab")), scratch(name));
    for file in [
        "device.toml",
        "tests/host/proven-images.toml",
        "kernel/topics.toml",
    ] {
        fs::create_dir_all(made.join(file).parent().unwrap()).unwrap();
        fs::copy(real.join(file), made.join(file)).unwrap();
    }
    fs::create_dir_all(made.join(CAPTURE)).unwrap();
    for file in ["install-steps.toml", "dry-run.txt"] {
        let text = fs::read_to_string(real.join(CAPTURE).join(file)).unwrap();
        let changed = text.replace(from, to);
        assert_ne!(changed, text, "`{from}` is not in {file}");
        fs::write(made.join(CAPTURE).join(file), changed).unwrap();
    }
    fs::copy(
        made.join(CAPTURE).join("install-steps.toml"),
        build.join("pack/install-steps.toml"),
    )
    .unwrap();
    fs::write(build.join("pack/boot.img"), b"").unwrap();
    (made, build)
}

/// proven-5's named plan is the reviewed one with its row's hard limit (`steps_hard_limit`), and the kept
/// dry run that stands for it is proven-4-lease's (`steps_dry_run_of`): read whole, only the built pack is
/// left to read.
#[test]
fn proven_5s_named_plan_is_read_and_its_pack_not_built_here_is_not_known_yet() {
    let build = scratch("unbuilt-5");
    let line = steps_line_of("proven-5", &lab(), &build);
    assert!(
        line.starts_with(&format!("skip {CHECK}: no built image in")),
        "{line}"
    );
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
        let (made, build) = (scratch(&format!("{name}-lab")), scratch(name));
        for file in [
            "device.toml",
            "tests/host/proven-images.toml",
            "kernel/topics.toml",
            PROVEN_5_PLAN,
            &format!("{CAPTURE}/install-steps.toml"),
            &format!("{CAPTURE}/dry-run.txt"),
        ] {
            fs::create_dir_all(made.join(file).parent().unwrap()).unwrap();
            let mut text = fs::read_to_string(lab().join(file)).unwrap();
            if file == "tests/host/proven-images.toml" {
                // the key stands at a line's start, and only proven-5's row has it
                let line = text
                    .lines()
                    .find(|l| l.starts_with(from))
                    .unwrap()
                    .to_string();
                text = text.replace(&line, to);
            }
            fs::write(made.join(file), text).unwrap();
        }
        let line = steps_line_of("proven-5", &made, &build);
        assert!(line.starts_with(&format!("FAIL {CHECK}")), "{name}: {line}");
        assert!(line.contains(says), "{name}: {line}");
        fs::remove_dir_all(made).unwrap();
        fs::remove_dir_all(build).unwrap();
    }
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
