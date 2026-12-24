//! The set kept in `OUT/root/SHA12`, named by the sha256 of its SHA256SUMS: a folder that is there is never written
//! again, so a plan that names it keeps meaning the same files.

use crate::facts::Facts;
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
    write(
        &set.join("NOTE"),
        "walleye's Debian root and its RAM-boot image (tools/walleye-debian-root). For the phone by the lane coordinator's go only, started from RAM by image-install; never booted unless a record says so. It holds neard (GPL-2.0-only) and walleye's kernel package: not to be passed on.\n",
    )?;

    let folder = facts.out.join("root").join(name_of(
        &sums,
        &facts.install_tables,
        &plan::hour_declared(facts, &proof.off),
    ));
    if !folder.exists() {
        let parent = folder.parent().ok_or("no parent")?;
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        std::fs::rename(&set, &folder).map_err(|e| format!("{}: {e}", folder.display()))?;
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

/// The folder's name: the files' sums, the tables the plan beside them is made from and the hour's own declaration, so a
/// change of any is another folder and a plan that is kept is never one of an older declaration.
fn name_of(sums: &str, install_tables: &str, hour: &str) -> String {
    Sum::of(format!("{sums}{install_tables}{hour}").as_bytes())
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
