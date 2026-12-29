//! `walleye-proven-image --reviewed-write` against a stand-in image-install that makes what the pinned 0.9.0 made
//! (research/walleye-bootimage/2026-12-29-image-install-090/, write-install-steps.toml and write-dry-run.txt), or
//! something else.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const PLAN: &str = include_str!(
    "../../../research/walleye-bootimage/2026-12-29-image-install-090/write-install-steps.toml"
);
const DRY_RUN: &str = include_str!(
    "../../../research/walleye-bootimage/2026-12-29-image-install-090/write-dry-run.txt"
);
/// The declaration the captured plan was made from.
const DECLARATION: &str = "/home/mll/Projects/linux-phone-oco/google-walleye-lab/research/walleye-bootimage/2026-12-29-image-install-090/write-plan-device.toml.txt";

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A lab of this device.toml whose pinned image-install writes `plan` for `plan now` and says `dry_run` of it.
fn lab(name: &str, plan: &str, dry_run: &str) -> PathBuf {
    let lab = std::env::temp_dir().join(format!("reviewed-write-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&lab);
    fs::create_dir_all(lab.join("bin")).unwrap();
    fs::copy(repo().join("device.toml"), lab.join("device.toml")).unwrap();
    fs::write(lab.join("plan.toml"), plan).unwrap();
    fs::write(lab.join("dry-run.txt"), dry_run).unwrap();
    let at = lab.display();
    let program = lab.join("image-install");
    // plan now --device D --set S | run now --plan F --dry-run
    fs::write(
        &program,
        format!(
            "#!/bin/sh\nif [ \"$1\" = plan ]; then sed \"s|{DECLARATION}|$4|\" {at}/plan.toml >\"$(dirname \"$6\")/install-steps.toml\"\nelse sed \"s|{DECLARATION}|$(dirname \"$4\")/plan-device.toml|\" {at}/dry-run.txt; fi\n"
        ),
    )
    .unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    fs::write(
        lab.join("bin/install-image-install.sh"),
        format!("echo {}\n", program.display()),
    )
    .unwrap();
    lab
}

fn run(lab: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_walleye-proven-image"))
        .arg("--reviewed-write")
        .arg("--lab")
        .arg(lab)
        .output()
        .unwrap()
}

fn fails(lab: PathBuf, why: &str) {
    let out = run(&lab);
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    assert_eq!(out.status.code(), Some(1), "{why}: {text}");
    assert!(
        text.lines()
            .any(|l| l.starts_with("FAIL ") && l.contains(why)),
        "no FAIL line saying `{why}`:\n{text}"
    );
    fs::remove_dir_all(lab).unwrap();
}

#[test]
fn what_the_pin_made_is_the_reviewed_write() {
    let lab = lab("same", PLAN, DRY_RUN);
    let out = run(&lab);
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    assert_eq!(out.status.code(), Some(0), "{text}");
    assert!(
        text.contains("pass walleye-proven-image host the reviewed first write"),
        "{text}"
    );
    fs::remove_dir_all(lab).unwrap();
}

#[test]
fn a_pin_that_makes_another_plan_fails() {
    let other = PLAN.replace("floor_mv = 3700", "floor_mv = 3600");
    assert_ne!(other, PLAN);
    fails(
        lab("other-plan", &other, DRY_RUN),
        "the plan the pinned image-install makes",
    );
}

#[test]
fn a_pin_that_says_the_plan_otherwise_fails() {
    let other = DRY_RUN.replacen("then wait for", "then await", 1);
    assert_ne!(other, DRY_RUN);
    fails(
        lab("other-dry-run", PLAN, &other),
        "dry run of the plan it makes",
    );
}

#[test]
fn a_pin_that_makes_no_plan_fails() {
    let lab = lab("refuses", PLAN, DRY_RUN);
    fs::write(
        lab.join("image-install"),
        "#!/bin/sh\necho 'image-install: no such key' >&2\nexit 2\n",
    )
    .unwrap();
    fails(lab, "no such key");
}
