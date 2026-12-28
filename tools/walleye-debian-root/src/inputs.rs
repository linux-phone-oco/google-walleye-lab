//! Every input, held to what device.toml declares: the package files fetched into `[package_files] dir`, proven-5's
//! kernel, dtb and ramdisk, the released petter, the pinned tools and the lab-tools tree the distribution and the
//! shared parts are read from.

use crate::facts::{Facts, Released};
use crate::run;
use crate::sum::Sum;
use crate::work::Work;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The programs and trees the other steps run.
pub struct Tools {
    pub petter: PathBuf,
    /// the word's program: the petter falls back by it
    pub restart2: PathBuf,
    /// the released `lpoco layer`
    pub layer: PathBuf,
    pub bringup: PathBuf,
    pub osfact: PathBuf,
    pub image_install: PathBuf,
    /// lab-tools at the pinned osfact's tag
    pub lab_tools: PathBuf,
}

impl Tools {
    /// lab-tools' one Debian distribution file.
    pub fn distribution(&self) -> PathBuf {
        self.lab_tools
            .join("osfact/distributions/debian/distribution.toml")
    }
}

/// The programs the image that starts by itself is made with and of.
pub struct ItsTools {
    pub bringup: PathBuf,
    pub osfact: PathBuf,
    pub image_install: PathBuf,
    pub petter: PathBuf,
    pub finder: PathBuf,
    pub restart2: PathBuf,
}

/// The proven parts are what the declaration says, and the released programs of the image that starts by itself and
/// the pinned tools are there.
pub fn fetched_for_itself(facts: &Facts) -> Result<ItsTools, String> {
    the_proven_parts_hold(facts)?;
    let itself = &facts.itself;
    Ok(ItsTools {
        bringup: installed(&facts.lab, "bin/install-bringup.sh")?,
        osfact: installed(&facts.lab, "bin/install-osfact.sh")?,
        image_install: installed(&facts.lab, "bin/install-image-install.sh")?,
        petter: released(facts, "lpoco-lease-petter", &facts.petter_release)?,
        finder: released(facts, "lpoco-root-finder", &itself.finder_release)?,
        restart2: released(facts, "restart2", &facts.restart2_release)?,
    })
}

/// The lab's pinned image-install, installed when it is not there.
pub fn image_install(facts: &Facts) -> Result<PathBuf, String> {
    installed(&facts.lab, "bin/install-image-install.sh")
}

fn the_proven_parts_hold(facts: &Facts) -> Result<(), String> {
    facts.kernel_sha256.holds(&facts.parts_dir.join("kernel"))?;
    facts.dtb_sha256.holds(&dtb(facts))?;
    facts
        .proven_ramdisk_sha256
        .holds(&facts.parts_dir.join("ramdisk"))
}

pub fn fetched_and_checked(facts: &Facts, work: &Work) -> Result<Tools, String> {
    the_proven_parts_hold(facts)?;
    the_packages_folder_is_the_out_folders(facts)?;
    for package in &facts.packages {
        if let Some(url) = &package.url {
            let file = facts.packages_dir.join(&package.file.file);
            fetched(url, &file, &package.file.sha256)?;
        }
    }
    built_here(facts, work)?;
    let petter = released(facts, "lpoco-lease-petter", &facts.petter_release)?;
    let restart2 = released(facts, "restart2", &facts.restart2_release)?;
    let layer = released(facts, "lpoco-layer", &facts.layer_release)?;
    // the distribution file and the shared parts come from the pinned osfact's own tag
    let pin = run::answer(
        Command::new("sh")
            .arg(facts.lab.join("bin/install-osfact.sh"))
            .arg("pin"),
    )?;
    let lab_tools = work.path("lab-tools");
    run::logged(
        Command::new("git")
            .args(["clone", "--depth", "1", "--branch"])
            .arg(format!("osfact-v{}", pin.trim()))
            .arg("https://github.com/linux-phone-oco/lab-tools")
            .arg(&lab_tools),
        &work.path("lab-tools-clone.log"),
    )?;
    Ok(Tools {
        petter,
        restart2,
        layer,
        bringup: installed(&facts.lab, "bin/install-bringup.sh")?,
        osfact: installed(&facts.lab, "bin/install-osfact.sh")?,
        image_install: installed(&facts.lab, "bin/install-image-install.sh")?,
        lab_tools,
    })
}

pub fn dtb(facts: &Facts) -> PathBuf {
    facts.parts_dir.join(&facts.dtb)
}

/// The package files with no URL, built by the lab's `lab_debs` and put where the fetched ones are, each held to
/// its declared sum.
fn built_here(facts: &Facts, work: &Work) -> Result<(), String> {
    let packages = facts.built_here();
    let Some(expression) = facts.lab_debs.as_ref().filter(|_| !packages.is_empty()) else {
        return Ok(());
    };
    let out = work.path("lab-debs");
    run::logged(
        Command::new("nix")
            .args([
                "--extra-experimental-features",
                "nix-command",
                "build",
                "-f",
            ])
            .arg(expression)
            .arg("-o")
            .arg(&out),
        &work.path("lab-debs.log"),
    )?;
    for package in packages {
        let built = out.join(&package.file.file);
        let at = facts.packages_dir.join(&package.file.file);
        if at.exists() {
            package.file.sha256.holds(&at)?;
        } else {
            package.file.sha256.holds(&built)?;
            std::fs::copy(&built, &at).map_err(|e| format!("{}: {e}", at.display()))?;
        }
    }
    Ok(())
}

/// `[package_files] dir` (through the images link) is the out folder's `packages/`: without the link, a fetch would
/// make a real folder in the lab's tree.
fn the_packages_folder_is_the_out_folders(facts: &Facts) -> Result<(), String> {
    let kept = facts.out.join("packages");
    std::fs::create_dir_all(&kept).map_err(|e| format!("{}: {e}", kept.display()))?;
    let same = facts
        .packages_dir
        .canonicalize()
        .is_ok_and(|dir| kept.canonicalize().is_ok_and(|k| k == dir));
    if same {
        Ok(())
    } else {
        Err(format!(
            "[package_files] dir {} is not {}: link the images folder (ln -s ~/Projects/walleye-build build/images)",
            facts.packages_dir.display(),
            kept.display()
        ))
    }
}

/// A released program under the out folder's `tools/`, fetched once, held to its sha256, made to run.
fn released(facts: &Facts, name: &str, release: &Released) -> Result<PathBuf, String> {
    let file = facts
        .out
        .join("tools")
        .join(format!("{name}-{}", release.sha256.short()));
    fetched(&release.url, &file, &release.sha256)?;
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755))
        .map_err(|e| format!("{}: {e}", file.display()))?;
    Ok(file)
}

/// The pinned program the lab's own install script prints.
fn installed(lab: &Path, script: &str) -> Result<PathBuf, String> {
    let said = run::answer(Command::new("sh").arg(lab.join(script)))?;
    Ok(said.trim().into())
}

/// The file at `file` is the one `sum` names: downloaded when it is not there. A file there with other bytes is
/// refused, never written over.
fn fetched(url: &str, file: &Path, sum: &Sum) -> Result<(), String> {
    if file.exists() {
        return sum.holds(file);
    }
    let folder = file
        .parent()
        .ok_or_else(|| format!("{} has no folder", file.display()))?;
    std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let part = file.with_extension("part");
    run::ran(
        Command::new("curl")
            .args(["-fsSL", "--max-time", "600", "-o"])
            .arg(&part)
            .arg(url),
    )?;
    sum.holds(&part)?;
    std::fs::rename(&part, file).map_err(|e| format!("{}: {e}", file.display()))
}
