//! The install plan of the kept set by the pinned image-install, and its dry run beside it. A plan or a dry run that
//! is there stays as it is (the folder is named by the tables the plan is made from): only a missing one is written.

use crate::facts::Facts;
use crate::inputs::Tools;
use crate::keep::Kept;
use crate::run;
use std::path::Path;
use std::process::Command;

pub fn planned_and_dry_run(facts: &Facts, kept: &Kept, tools: &Tools) -> Result<(), String> {
    let image_install = || Command::new(&tools.image_install);
    run::ran(
        image_install()
            .args(["check", "--device"])
            .arg(&facts.device)
            .args(["--image", &facts.image]),
    )?;
    let plan = kept.folder.join("install.toml");
    written_whole(&kept.folder.join("plan.log"), |log| {
        run::logged(
            image_install()
                .args(["plan", "now", "--device"])
                .arg(&facts.device)
                .arg("--set")
                .arg(kept.folder.join("image-set.json")),
            log,
        )
    })?;
    run::ran(
        image_install()
            .args(["check", "--device"])
            .arg(&facts.device)
            .arg("--plan")
            .arg(&plan),
    )?;
    written_whole(&kept.folder.join("dry-run.txt"), |log| {
        run::logged(
            image_install()
                .args(["run", "now", "--dry-run", "--plan"])
                .arg(&plan),
            log,
        )
    })?;
    println!("plan: {}, its dry run beside it", plan.display());
    Ok(())
}

/// `file` is there only when `write` ended well: it writes beside it and the name is given on success, so a step that
/// failed is done again by the next run. A file that is there is left as it is.
fn written_whole(
    file: &Path,
    write: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<(), String> {
    if file.exists() {
        return Ok(());
    }
    let beside = file.with_extension("unfinished");
    write(&beside)?;
    std::fs::rename(&beside, file).map_err(|e| format!("{}: {e}", file.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_step_that_failed_leaves_no_file_and_is_done_again() {
        let folder = std::env::temp_dir().join(format!("written-whole-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let file = folder.join("dry-run.txt");
        let failed = written_whole(&file, |to| {
            std::fs::write(to, "half").unwrap();
            Err("stopped".into())
        });
        assert!(failed.is_err() && !file.exists());
        written_whole(&file, |to| {
            std::fs::write(to, "whole").map_err(|e| e.to_string())
        })
        .unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "whole");
        written_whole(&file, |_| Err("not asked again".into())).unwrap();
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
