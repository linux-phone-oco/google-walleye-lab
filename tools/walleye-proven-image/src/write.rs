//! The first write's pack, as `walleye-debian-root --self-start` keeps it: the plan of walleye's first write to
//! storage, read before its go. What is read is held to what will run; what the pack was made of is asked of the tool
//! that makes it. Nothing is written and no phone is asked.

use crate::read::{held_to, pinned_dry_run, sum_of, table, writes_the_packs_own_files, Found};
use std::fs;
use std::path::Path;
use walleye_debian_root::facts::Facts;
use walleye_debian_root::itself::{declaration, plan_declaration};
use walleye_debian_root::sum::Sum;
use walleye_proven_image::steps;

/// The check's name, as its line says it.
pub const NAME: &str =
    "the first write's plan and dry runs are the reviewed ones, held to this lab's device.toml";

/// The pack in `pack`, read with the lab in `lab`; a pack that is not on this machine is not known yet.
pub fn first_write(lab: &Path, pack: &Path) -> Found {
    if !pack.is_dir() {
        return Found::Skip(format!("no pack folder {}", pack.display()));
    }
    Found::of(read(lab, pack))
}

fn read(lab: &Path, pack: &Path) -> Result<String, String> {
    let pack = fs::canonicalize(pack).map_err(|e| format!("{}: {e}", pack.display()))?;
    let plan_file = pack.join("install-steps.toml");
    let plan = table(&plan_file)?;
    let reviewed = steps::write_plan_is_the_reviewed_one(&plan)?;
    let device = lab.join("device.toml");
    let manifest = fs::read_to_string(&device).map_err(|e| format!("{}: {e}", device.display()))?;
    let facts = Facts::of(&device, &manifest)?;
    held_to_this_labs_declaration(&plan, &pack, &manifest)?;
    writes_the_packs_own_files(&plan, &pack)?;
    is_as_it_was_kept(&pack)?;
    writes_the_proven_root(&plan, &facts)?;
    starts_as_this_lab_declares(&pack, &manifest, &facts)?;
    let kept = kept_dry_run(&plan, &pack)?;
    steps::write_dry_run_is_the_plans(&plan, &pinned_dry_run(lab, &plan_file)?)
        .map_err(|why| format!("the pinned image-install's dry run of the plan: {why}"))?;
    let read = fs::read(&plan_file).map_err(|e| format!("{}: {e}", plan_file.display()))?;
    Ok(format!(
        "{reviewed}; held to the pack's own {}, which is what this lab's device.toml declares; its files are as kept and the pack's own, its root the proven one, its boot.img made of the [boot] this lab declares; {kept}, as is the pinned image-install's of it now; the plan read is {}, sha256 {}",
        steps::WRITE_DECLARATION,
        plan_file.display(),
        Sum::of(&read)
    ))
}

/// The pack is as it was kept: every file its SHA256SUMS lists has that sum, the files a run takes among them, and
/// its folder is named by that list's own sum, as walleye-debian-root names it (keep.rs). So a boot.img changed in
/// place - which the dry run would name by its new sum, and nobody would see - makes it another pack.
fn is_as_it_was_kept(pack: &Path) -> Result<(), String> {
    let list = pack.join("SHA256SUMS");
    let sums = fs::read_to_string(&list).map_err(|e| format!("{}: {e}", list.display()))?;
    let name = Sum::of(sums.as_bytes());
    if pack.file_name() != Some(name.short().as_ref()) {
        return Err(format!(
            "{} is not named by its SHA256SUMS ({}): it was changed after it was kept",
            pack.display(),
            name.short()
        ));
    }
    let listed: Vec<(&str, &str)> = sums
        .lines()
        .map(|line| line.split_once("  "))
        .collect::<Option<_>>()
        .ok_or(format!("{} is no SHA256SUMS", list.display()))?;
    for needed in [
        "boot.img",
        "rootfs.img",
        "device.toml",
        steps::WRITE_DECLARATION,
    ] {
        if !listed.iter().any(|(_, file)| *file == needed) {
            return Err(format!("{} does not list {needed}", list.display()));
        }
    }
    for (sum, file) in listed {
        if sum_of(&pack.join(file))? != sum {
            return Err(format!("{file} is not as SHA256SUMS kept it"));
        }
    }
    Ok(())
}

/// The plan is held to the pack's own plan-device.toml, and that file says what walleye-debian-root makes of this
/// lab's device.toml now: a pack made from another declaration is made again.
fn held_to_this_labs_declaration(
    plan: &toml::Table,
    pack: &Path,
    manifest: &str,
) -> Result<(), String> {
    let own = pack.join(steps::WRITE_DECLARATION);
    held_to(plan, &own)?;
    let declared: toml::Table = plan_declaration(manifest)?
        .parse()
        .map_err(|e| format!("the declaration of this lab's device.toml: {e}"))?;
    if table(&own)? != declared {
        return Err(format!(
            "{} is not what this lab's device.toml declares for the first write: make the pack again",
            own.display()
        ));
    }
    Ok(())
}

/// The root written is the one walleye-debian-root takes: the `root_sha256` of the image
/// `[procedures.walleye-debian-root] image` names.
fn writes_the_proven_root(plan: &toml::Table, facts: &Facts) -> Result<(), String> {
    let (_, proven) = facts.itself.proven.as_ref().map_err(Clone::clone)?;
    let [rootfs, _] = steps::images(plan)?;
    if rootfs.sha256 != proven.to_string() {
        return Err(format!(
            "the plan writes the root {}, not the proven root, [images.{}]'s {proven}",
            rootfs.sha256, facts.image
        ));
    }
    Ok(())
}

/// The init inside boot.img is made of the `[boot]` of the pack's device.toml: it is what walleye-debian-root makes of
/// this lab's device.toml now, so the image that goes to the slot enters what the lab declares.
fn starts_as_this_lab_declares(pack: &Path, manifest: &str, facts: &Facts) -> Result<(), String> {
    let own = pack.join("device.toml");
    let made: toml::Table = declaration(manifest, facts)?
        .parse()
        .map_err(|e| format!("the declaration of this lab's device.toml: {e}"))?;
    if table(&own)?.get("boot") != made.get("boot") {
        return Err(format!(
            "{}'s [boot], of which its boot.img was made, is not what this lab's device.toml declares: make the pack again",
            own.display()
        ));
    }
    Ok(())
}

/// The dry run kept beside the plan, which is the one read before the go.
fn kept_dry_run(plan: &toml::Table, pack: &Path) -> Result<String, String> {
    let file = pack.join("dry-run.txt");
    let text = fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    steps::write_dry_run_is_the_plans(plan, &text)
        .map_err(|why| format!("{}: {why}", file.display()))?;
    Ok("the dry run kept beside it is the reviewed one".to_string())
}
