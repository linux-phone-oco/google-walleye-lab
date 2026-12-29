//! Whether the reviewed first write is still what the pinned image-install makes: its plan made anew from this lab's
//! declaration, of stand-in images, held to the reviewed plan, and its dry run to the reviewed dry run. A pin that
//! makes another plan fails here, at its landing, not at the go of a pack made before it. Nothing is written but a
//! temporary folder, and no phone is asked.

use crate::read::{pinned, pinned_dry_run, table, Found};
use std::fs;
use std::path::{Path, PathBuf};
use walleye_debian_root::itself::plan_declaration;
use walleye_debian_root::sum::Sum;
use walleye_proven_image::steps;

/// The check's name, as its line says it.
pub const NAME: &str = "the pinned image-install makes the reviewed first write";

/// The images a write pack's set lists: name, file, format. Here each is only its name and its sum.
const IMAGES: [(&str, &str, &str); 3] = [
    ("rootfs", "rootfs.img", "ext4"),
    ("boot", "boot.img", "android-bootimg"),
    ("root", "root.tar.gz", "tar+gzip"),
];

pub fn made_by_the_pin(lab: &Path) -> Found {
    let dir = std::env::temp_dir().join(format!("walleye-reviewed-write-{}", std::process::id()));
    let found = Found::of(made(lab, &dir));
    // what is left behind holds no image and nothing secret
    let _ = fs::remove_dir_all(&dir);
    found
}

fn made(lab: &Path, dir: &Path) -> Result<String, String> {
    let lab = fs::canonicalize(lab).map_err(|e| format!("{}: {e}", lab.display()))?;
    let device = lab.join("device.toml");
    let manifest = fs::read_to_string(&device).map_err(|e| format!("{}: {e}", device.display()))?;
    fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let declaration = dir.join(steps::WRITE_DECLARATION);
    write(&declaration, &plan_declaration(&manifest)?)?;
    let set = stand_in_set(dir)?;
    pinned(
        &lab,
        &[
            "plan",
            "now",
            "--device",
            &declaration.to_string_lossy(),
            "--set",
            &set.to_string_lossy(),
        ],
    )?;
    let plan_file = dir.join("install-steps.toml");
    let plan = table(&plan_file)?;
    steps::write_plan_is_the_reviewed_one(&plan)
        .map_err(|why| format!("the plan the pinned image-install makes: {why}"))?;
    steps::write_dry_run_is_the_plans(&plan, &pinned_dry_run(&lab, &plan_file)?)
        .map_err(|why| format!("the pinned image-install's dry run of the plan it makes: {why}"))?;
    Ok("its plan of this device.toml's write declaration is the reviewed one (src/write-plan-reviewed.toml) but for its images, and its dry run of it the reviewed one (src/write-dry-run-reviewed.txt)".to_string())
}

/// The image-set.json of the stand-in images, written beside them: image-install plans from it.
fn stand_in_set(dir: &Path) -> Result<PathBuf, String> {
    let rows = IMAGES
        .iter()
        .map(|(name, file, format)| {
            write(&dir.join(file), name)?;
            Ok(format!(
                r#"{{"filename":"{file}","format":"{format}","name":"{name}","sha256":"{}","size":{}}}"#,
                Sum::of(name.as_bytes()),
                name.len()
            ))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let set = dir.join("image-set.json");
    write(
        &set,
        &format!(
            r#"{{"arch":"aarch64","compatible":"google-walleye","files":[{}],"image":"stand-in","made_by":"walleye-proven-image","may_not_be_passed_on":[],"version":2}}"#,
            rows.join(",")
        ),
    )?;
    Ok(set)
}

fn write(to: &Path, text: &str) -> Result<(), String> {
    fs::write(to, text).map_err(|e| format!("{}: {e}", to.display()))
}
