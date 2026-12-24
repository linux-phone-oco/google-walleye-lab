//! The root and the boot image by the pinned osfact: one pack, whose root osfact builds twice and compares, and the
//! boot image made a second time by `osfact boot now` from the same files, compared too.

use crate::facts::Facts;
use crate::inputs::{self, Tools};
use crate::ramdisk::Ramdisk;
use crate::run;
use crate::sum::Sum;
use crate::work::Work;
use std::path::PathBuf;
use std::process::Command;

/// The files of a pack that are kept.
pub const IMAGES: [&str; 3] = ["boot.img", "rootfs.img", "root.tar.gz"];

pub struct Packed {
    /// the pack's folder
    pub dir: PathBuf,
}

pub fn packed_twice(
    facts: &Facts,
    ramdisk: &Ramdisk,
    tools: &Tools,
    work: &Work,
) -> Result<Packed, String> {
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
    let pack = work.path("pack");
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
            .arg(&pack),
        &log,
    )?;
    let said = std::fs::read_to_string(&log).map_err(|e| format!("{}: {e}", log.display()))?;
    if !said.lines().any(|l| l == "built twice: equal") {
        return Err(format!(
            "osfact did not build its root twice equal: see {}",
            log.display()
        ));
    }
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
