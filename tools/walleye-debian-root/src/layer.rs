//! The device layer's packages by `lpoco layer pack`: the kernel (`linux-NAME`, with the modules of
//! `kernel_modules` where the declaration names them) and its boot image (`NAME-bootimg`, with the new ramdisk).
//! Packed twice, the same bytes; the kernel's package is the one `[package_files.debian]` names, and goes where it
//! is read.

use crate::facts::Facts;
use crate::inputs::{self, Tools};
use crate::ramdisk::Ramdisk;
use crate::run;
use crate::sum::Sum;
use crate::work::Work;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The packages the layer made.
pub struct Debs {
    pub files: Vec<PathBuf>,
    /// the boot image's package, which the root does not take but installs
    pub bootimg: PathBuf,
}

pub fn packed_twice(
    facts: &Facts,
    ramdisk: &Ramdisk,
    tools: &Tools,
    work: &Work,
) -> Result<Debs, String> {
    let build = kernel_build(facts, work)?;
    let mut made = Vec::new();
    for name in ["layer", "layer.2"] {
        let out = work.dir(name)?;
        run::logged(
            Command::new(&tools.layer)
                .args(["pack", "--format", "deb", "--manifest"])
                .arg(&facts.device)
                .arg("--kernel-build")
                .arg(&build)
                .arg("--ramdisk")
                .arg(&ramdisk.path)
                .arg("--out")
                .arg(&out)
                .args(["--pkg-version", &facts.package_version])
                .env("SOURCE_DATE_EPOCH", facts.source_date_epoch.to_string()),
            &work.path(&format!("{name}.log")),
        )?;
        made.push(debs_of(&out)?);
    }
    let (first, second) = (&made[0], &made[1]);
    let sums = |debs: &[PathBuf]| -> Result<Vec<(String, Sum)>, String> {
        debs.iter()
            .map(|d| Ok((name_of(d)?, Sum::of_file(d)?)))
            .collect()
    };
    if sums(first)? != sums(second)? {
        return Err("the two packings of the device layer differ".into());
    }
    let kernel = &facts.kernel()?.file;
    let named = |name: &str| -> Result<PathBuf, String> {
        first
            .iter()
            .find(|d| name_of(d).is_ok_and(|n| n == name))
            .cloned()
            .ok_or_else(|| format!("lpoco layer pack wrote no {name}"))
    };
    let linux = named(&kernel.file)?;
    kernel.sha256.holds(&linux)?;
    let at = facts.packages_dir.join(&kernel.file);
    if at.exists() {
        kernel.sha256.holds(&at)?;
    } else {
        std::fs::copy(&linux, &at).map_err(|e| format!("{}: {e}", at.display()))?;
    }
    let prefix = format!("{}_", facts.bootimg_package());
    let bootimg = first
        .iter()
        .find(|d| name_of(d).is_ok_and(|n| n.starts_with(&prefix)))
        .cloned()
        .ok_or("lpoco layer pack wrote no boot image package")?;
    println!("device layer: {} packages, packed twice equal", first.len());
    Ok(Debs {
        files: first.clone(),
        bootimg,
    })
}

/// A kernel build folder as `lpoco layer pack` reads one, from the declared parts.
fn kernel_build(facts: &Facts, work: &Work) -> Result<PathBuf, String> {
    let build = work.dir("kernel-build")?;
    let image = build.join("Image");
    let out = std::fs::File::create(&image).map_err(|e| format!("{}: {e}", image.display()))?;
    run::ran(
        Command::new("gzip")
            .arg("-dc")
            .stdin(Stdio::from(
                std::fs::File::open(facts.parts_dir.join("kernel")).map_err(|e| e.to_string())?,
            ))
            .stdout(Stdio::from(out)),
    )?;
    let dtbs = work.dir("kernel-build/dtbs")?;
    let dtb = inputs::dtb(facts);
    let to = dtbs.join(&facts.dtb);
    if let Some(folder) = to.parent() {
        std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    }
    std::fs::copy(&dtb, &to).map_err(|e| format!("{}: {e}", dtb.display()))?;
    std::fs::write(
        build.join("kernel.release"),
        format!("{}\n", facts.kernel_release),
    )
    .map_err(|e| e.to_string())?;
    if let Some(modules) = &facts.kernel_modules {
        run::ran(
            Command::new("cp")
                .arg("-a")
                .arg(modules)
                .arg(build.join("modules")),
        )?;
    }
    Ok(build)
}

fn debs_of(folder: &Path) -> Result<Vec<PathBuf>, String> {
    let said = |e: std::io::Error| format!("{}: {e}", folder.display());
    let mut debs = Vec::new();
    for entry in std::fs::read_dir(folder).map_err(said)? {
        let path = entry.map_err(said)?.path();
        if path.extension().is_some_and(|e| e == "deb") {
            debs.push(path);
        }
    }
    debs.sort();
    Ok(debs)
}

fn name_of(path: &Path) -> Result<String, String> {
    path.file_name()
        .and_then(|n| n.to_str())
        .map(String::from)
        .ok_or_else(|| format!("{}: no file name", path.display()))
}
