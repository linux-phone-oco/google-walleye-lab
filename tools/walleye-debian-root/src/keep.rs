//! The set kept in `OUT/root/SHA12`, named by the sha256 of its SHA256SUMS: a folder that is there is never written
//! again, so a plan that names it keeps meaning the same files.

use crate::facts::Facts;
use crate::itself::{self, ProvenRoot};
use crate::layer::Debs;
use crate::pack::{Packed, IMAGES};
use crate::plan;
use crate::proof::Proof;
use crate::ramdisk::Ramdisk;
use crate::run;
use crate::sum::Sum;
use crate::work::Work;
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct Kept {
    pub folder: PathBuf,
}

pub fn in_a_folder_named_by_content(
    facts: &Facts,
    packed: &Packed,
    ramdisk: &Ramdisk,
    debs: &Debs,
    proof: &Proof,
    work: &Work,
) -> Result<Kept, String> {
    let set = work.dir("set")?;
    let mut sums = String::new();
    let mut files: Vec<(PathBuf, String)> = IMAGES
        .iter()
        .map(|name| (packed.dir.join(name), name.to_string()))
        .collect();
    files.push((ramdisk.path.clone(), "ramdisk".into()));
    for deb in &debs.files {
        let name = deb
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or("a package with no name")?;
        files.push((deb.clone(), name.into()));
    }
    for (from, name) in &files {
        copy(from, &set.join(name))?;
        sums.push_str(&format!("{}  {name}\n", Sum::of_file(&set.join(name))?));
    }
    for name in ["image-set.json", "packages"] {
        copy(&packed.dir.join(name), &set.join(name))?;
    }
    run::ran(
        Command::new("cp")
            .arg("-a")
            .arg(packed.dir.join("kept"))
            .arg(set.join("kept")),
    )?;
    write(&set.join("SHA256SUMS"), &sums)?;
    write(&set.join("proof.txt"), &proof.text)?;
    write(&set.join("NOTE"), &note_of_the_root(facts))?;

    let folder = facts.out.join("root").join(name_of(
        &sums,
        &facts.install_tables,
        &plan::hour_declared(facts, &proof.off),
        &facts.plans_held_to,
    ));
    settled(&set, folder, &sums)
}

/// What a write pack's plans are made from and by: the write declaration, and the pinned image-install. Both name the
/// pack's folder, so that a changed declaration or a new pin is a new folder, never the plans of the old one.
pub struct Planning<'a> {
    pub declaration: &'a str,
    pub image_install: &'a Path,
}

/// The set of the image that starts by itself: its boot and ramdisk, the proven root and image set beside them and
/// the declarations it was made from, in `OUT/self-start/SHA12`.
pub fn the_image_that_starts_by_itself(
    facts: &Facts,
    proven: &ProvenRoot,
    ramdisk: &Ramdisk,
    boot: &(PathBuf, Sum),
    declaration: &str,
    planning: &Planning,
    work: &Work,
) -> Result<Kept, String> {
    let set = work.dir("set")?;
    let (image, sum) = boot;
    copy(image, &set.join("boot.img"))?;
    copy(&ramdisk.path, &set.join("ramdisk"))?;
    // the root is the proven one's bytes; a copy that shares them, so that nothing can write the proven file
    for name in ["rootfs.img", "root.tar.gz"] {
        run::ran(
            Command::new("cp")
                .arg("--reflink=auto")
                .arg(proven.folder.join(name))
                .arg(set.join(name)),
        )?;
    }
    let proven_set = std::fs::read_to_string(proven.folder.join("image-set.json"))
        .map_err(|e| format!("{}: {e}", proven.folder.display()))?;
    write(
        &set.join("image-set.json"),
        &itself::image_set(&proven_set, &facts.image, image, sum)?,
    )?;
    write(&set.join("device.toml"), declaration)?;
    kept_by_content(facts, &set, planning)
}

/// A write pack: the image that starts by itself, kept with its write plan and no plan of a start from memory.
pub fn is_a_write_pack(pack: &Path) -> bool {
    pack.join("plan-device.toml").is_file() && !pack.join("install.toml").exists()
}

/// A kept write pack made again for what the pinned image-install and the lab's declaration say now: its images and
/// the declaration its boot.img was made from, unchanged, in a folder of its own for the new write declaration and
/// image-install. The pack is held to its own sums first, and nothing of it is written.
pub fn the_write_pack_again(
    facts: &Facts,
    pack: &Path,
    planning: &Planning,
    work: &Work,
) -> Result<Kept, String> {
    run::ran(
        Command::new("sha256sum")
            .args(["-c", "--quiet", "SHA256SUMS"])
            .current_dir(pack),
    )
    .map_err(|e| {
        format!(
            "{} is not as it was kept (the files it names are above): {e}",
            pack.display()
        )
    })?;
    let set = work.dir("set")?;
    for name in ["boot.img", "ramdisk", "rootfs.img", "root.tar.gz"] {
        run::ran(
            Command::new("cp")
                .arg("--reflink=auto")
                .arg(pack.join(name))
                .arg(set.join(name)),
        )?;
    }
    for name in ["image-set.json", "device.toml"] {
        copy(&pack.join(name), &set.join(name))?;
    }
    kept_by_content(facts, &set, planning)
}

/// The set of a write pack with the write declaration, what plans it and the NOTE, its files' sums listed in
/// SHA256SUMS, in `OUT/self-start/SHA12` named by that list.
fn kept_by_content(facts: &Facts, set: &Path, planning: &Planning) -> Result<Kept, String> {
    write(&set.join("plan-device.toml"), planning.declaration)?;
    write(
        &set.join("planned-by"),
        &format!("image-install {}\n", Sum::of_file(planning.image_install)?),
    )?;
    // the note is among the sums: a changed word to the keeper is a new folder
    write(
        &set.join("NOTE"),
        &note_of_the_image_that_starts_by_itself(facts),
    )?;
    let mut sums = String::new();
    for name in [
        "boot.img",
        "ramdisk",
        "rootfs.img",
        "root.tar.gz",
        "image-set.json",
        "device.toml",
        "plan-device.toml",
        "planned-by",
        "NOTE",
    ] {
        sums.push_str(&format!("{}  {name}\n", Sum::of_file(&set.join(name))?));
    }
    write(&set.join("SHA256SUMS"), &sums)?;
    let folder = facts
        .out
        .join("self-start")
        .join(Sum::of(sums.as_bytes()).short());
    settled(set, folder, &sums)
}

/// What the keeper of a start from memory has to know, beside the plans.
fn note_of_the_root(facts: &Facts) -> String {
    format!(
        "walleye's Debian root and its RAM-boot image (tools/walleye-debian-root). For the phone by the lane coordinator's go only, started from RAM by image-install; never booted unless a record says so. It holds neard (GPL-2.0-only) and walleye's kernel package: not to be passed on.\n\nThe root writes its own lease, {reach} s ahead, while ssh.service is active (parts/up.toml); the host writes none. A start that is not ended stays up: end it by restarting the phone, or by `systemctl stop lpoco-up.timer` in the root, after which it falls back to the bootloader within {reach} s. install.toml and install-hour.toml restart the phone at their end; install-left-up.toml leaves it up. These start from Android by adb and end by it. Where the phone runs our own root ([procedures.promote] default), take the plan of the same name ending in -from-root.toml.\n",
        reach = facts.lease_reach,
    )
}

/// What the keeper of the first write has to know, beside the plan.
fn note_of_the_image_that_starts_by_itself(facts: &Facts) -> String {
    format!(
        "walleye's image that starts from {partition} by itself, and its write (tools/walleye-debian-root --self-start). It holds neard (GPL-2.0-only) and walleye's kernel package: not to be passed on.\n\nThe plan (install-steps.toml) writes system_{{other}} and boot_{{other}} and nothing else. {{other}} is the slot the phone is not on: the plan names slot a as its target and slot b as kept, so image-install refuses a run from slot a, which would overwrite Android on slot b, before anything is written. Run it only through the promote procedure, or on a go that names as its condition that the current slot reads b (`adb shell getprop ro.boot.slot_suffix` says _b). It activates and starts nothing. The procedure then sends `fastboot set_active a`, which clears slot b's ACTIVE flag and leaves b's contents and marks as they are.\n\nThe put-back plan (install-steps-put-back.toml) writes the same two, to put this image back into the slot after a later promote failed: it says the battery and goes on whatever it reads ([install.battery] not_passed), where the write plan refuses under the floor.\n\nA first start that enters no root waits in the bootloader; one restart from there should land on b (inferred from run 39's spent try, not seen).\n\nThe root writes its own lease while ssh.service is active (parts/up.toml), so a start from this image stays up while it is well. A keeper plan that leaves it running must stop lpoco-up.timer or restart the phone, or the root stays up.\n",
        partition = facts.itself.partition,
    )
}

/// `set` moved to `folder`, or, where that folder is there, its files read and held to the same sums: a folder is
/// never written over.
fn settled(set: &Path, folder: PathBuf, sums: &str) -> Result<Kept, String> {
    if !folder.exists() {
        let parent = folder.parent().ok_or("no parent")?;
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        std::fs::rename(set, &folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    } else {
        // the files there are read, not the list's words alone
        let there =
            std::fs::read_to_string(folder.join("SHA256SUMS")).map_err(|e| e.to_string())?;
        if there != sums {
            return Err(format!(
                "{} is there with other files: nothing is written over it",
                folder.display()
            ));
        }
        run::ran(
            Command::new("sha256sum")
                .args(["-c", "--quiet", "SHA256SUMS"])
                .current_dir(&folder),
        )?;
        println!(
            "{}: there already, the same files; none is written again",
            folder.display()
        );
    }
    Ok(Kept { folder })
}

/// The folder's name: the files' sums, the tables the plan beside them is made from, the hour's own declaration and the
/// manifest the plan is held to, so a change of any is another folder and a plan that is kept is never one of an older
/// declaration.
fn name_of(sums: &str, install_tables: &str, hour: &str, held_to: &Path) -> String {
    Sum::of(format!("{sums}{install_tables}{hour}{}", held_to.display()).as_bytes())
        .short()
        .to_string()
}

fn copy(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::copy(from, to)
        .map(drop)
        .map_err(|e| format!("{}: {e}", from.display()))
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plans_held_to_another_manifest_are_in_another_folder() {
        let name = |held_to: &str| name_of("sums", "tables", "hour", Path::new(held_to));
        assert_eq!(name("/lab/device.toml"), name("/lab/device.toml"));
        assert_ne!(name("/lab/device.toml"), name("/worktree/device.toml"));
    }
}
