//! The root and the boot image by the pinned osfact: one pack, whose root osfact builds twice and compares, and the
//! boot image made a second time by `osfact boot now` from the same files, compared too.

use crate::facts::Facts;
use crate::inputs::{self, Tools};
use crate::ramdisk::Ramdisk;
use crate::run;
use crate::sum::Sum;
use crate::work::Work;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The files of a pack that are kept.
pub const IMAGES: [&str; 3] = ["boot.img", "rootfs.img", "root.tar.gz"];

pub struct Packed {
    /// the pack's folder
    pub dir: PathBuf,
}

/// The folder a pack ended in, by osfact's own line: it names each pack's folder by its content, below `--out`.
fn folder_said(log: &str) -> Option<PathBuf> {
    log.lines()
        .find_map(|line| line.strip_prefix("pack folder: "))
        .map(PathBuf::from)
        // a dry run's line says where packs would go, in words
        .filter(|folder| folder.is_absolute())
}

/// The folder osfact builds a boot image from: the kernel, the ramdisk and the dtb.
fn built_of(facts: &Facts, ramdisk: &Ramdisk, work: &Work) -> Result<PathBuf, String> {
    let built = work.dir("built")?;
    let dtb = built.join(&facts.dtb);
    if let Some(folder) = dtb.parent() {
        std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    }
    for (from, to) in [
        (facts.parts_dir.join("kernel"), built.join("kernel")),
        (ramdisk.path.clone(), built.join("ramdisk")),
        (inputs::dtb(facts), dtb),
    ] {
        std::fs::copy(&from, &to).map_err(|e| format!("{}: {e}", from.display()))?;
    }
    Ok(built)
}

/// The boot image of `declaration`, made twice equal by `osfact boot now`.
pub fn boot_twice(
    facts: &Facts,
    osfact: &Path,
    declaration: &str,
    ramdisk: &Ramdisk,
    work: &Work,
) -> Result<(PathBuf, Sum), String> {
    let built = built_of(facts, ramdisk, work)?;
    let device = work.path("boot-device.toml");
    std::fs::write(&device, declaration).map_err(|e| format!("{}: {e}", device.display()))?;
    let mut made = Vec::new();
    for name in ["boot", "boot.2"] {
        let out = work.path(name);
        run::logged(
            Command::new(osfact)
                .args(["boot", "now", "--device"])
                .arg(&device)
                .arg("--built")
                .arg(&built)
                .args(["--image", &facts.image])
                .arg("--out")
                .arg(&out),
            &work.path(&format!("{name}.log")),
        )?;
        let image = out.join("boot.img");
        made.push((image.clone(), Sum::of_file(&image)?));
    }
    match &made[..] {
        [(first, sum), (_, again)] if sum == again => {
            println!("boot.img: {sum}, made twice equal");
            Ok((first.clone(), sum.clone()))
        }
        _ => Err("boot.img differs between two boots".into()),
    }
}

pub fn packed_twice(
    facts: &Facts,
    ramdisk: &Ramdisk,
    tools: &Tools,
    work: &Work,
) -> Result<Packed, String> {
    let built = built_of(facts, ramdisk, work)?;
    let packs = work.path("pack");
    let log = work.path("pack.log");
    run::logged(
        Command::new(&tools.osfact)
            .args(["pack", "now", "--device"])
            .arg(&facts.device)
            .arg("--distro")
            .arg(tools.distribution())
            .arg("--commons")
            .arg(&tools.lab_tools)
            .arg("--built")
            .arg(&built)
            .args(["--image", &facts.image])
            .arg("--out")
            .arg(&packs),
        &log,
    )?;
    let said = std::fs::read_to_string(&log).map_err(|e| format!("{}: {e}", log.display()))?;
    if !said.lines().any(|l| l == "built twice: equal") {
        return Err(format!(
            "osfact did not build its root twice equal: see {}",
            log.display()
        ));
    }
    let pack = folder_said(&said)
        .ok_or_else(|| format!("osfact named no pack folder: see {}", log.display()))?;
    let again = work.path("boot.2");
    run::logged(
        Command::new(&tools.osfact)
            .args(["boot", "now", "--device"])
            .arg(&facts.device)
            .arg("--built")
            .arg(&built)
            .args(["--image", &facts.image])
            .arg("--out")
            .arg(&again),
        &work.path("boot.2.log"),
    )?;
    let boot = Sum::of_file(&pack.join("boot.img"))?;
    if boot != Sum::of_file(&again.join("boot.img"))? {
        return Err("boot.img differs between the pack and a second boot".into());
    }
    println!("boot.img: {boot}, made twice equal");
    for name in ["rootfs.img", "root.tar.gz"] {
        println!(
            "{name}: {}, built twice equal by osfact",
            Sum::of_file(&pack.join(name))?
        );
    }
    Ok(Packed { dir: pack })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The last lines of a pack as osfact said them (the proof of root 8b06d486, research osfact-0-63-on-walleye).
    const SAID: &str = "built twice: equal\nroot.tar.gz sha256 6d8bec421deb5af0fd3ea2102588ceca0ae5723cf2c5527f255c1b6cc71c9577\npack folder: /home/mll/.cache/agent-build/ee9ada/osfact063-proof/out/6e1618a38cbf\n";

    #[test]
    fn a_packs_folder_is_the_one_osfact_names() {
        assert_eq!(
            folder_said(SAID),
            Some(PathBuf::from(
                "/home/mll/.cache/agent-build/ee9ada/osfact063-proof/out/6e1618a38cbf"
            ))
        );
        // a dry run says where it would go, which is no folder
        let dry = "pack folder: in /tmp/out, named by the first 12 hex digits of its image-set.json's sha256\n";
        assert_eq!(folder_said(dry), None);
    }
}
