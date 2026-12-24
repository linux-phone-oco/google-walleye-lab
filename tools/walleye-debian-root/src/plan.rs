//! The install plan of the kept set by the pinned image-install and the hour's plan made from it, each with its dry run
//! beside it. A plan or a dry run that is there stays as it is (the folder is named by what the plans are made from):
//! only a missing one is written.

use crate::facts::Facts;
use crate::hour::{self, Unit};
use crate::inputs::Tools;
use crate::keep::Kept;
use crate::run;
use std::path::Path;
use std::process::Command;

/// What the hour's plan is made of beyond the install tables: its own check and that check's wait.
pub fn hour_declared(facts: &Facts, off: &[Unit]) -> String {
    format!(
        "{}check_wait = {}\n",
        hour::check_line(facts.hour.uptime_s, off),
        facts.hour.wait_s
    )
}

pub fn planned_and_dry_run(
    facts: &Facts,
    kept: &Kept,
    tools: &Tools,
    off: &[Unit],
) -> Result<(), String> {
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
    checked_and_dry_run(facts, kept, tools, &plan, "dry-run.txt")?;
    let text = kept.folder.join("hour-check.toml.txt");
    written_whole(&text, |to| {
        write(to, &hour::check_line(facts.hour.uptime_s, off))
    })?;
    let hour_plan = kept.folder.join("install-hour.toml");
    written_whole(&hour_plan, |to| {
        write(to, &the_hours_plan(facts, &plan, &text)?)
    })?;
    checked_and_dry_run(facts, kept, tools, &hour_plan, "dry-run-hour.txt")
}

/// The pack's plan with the hour's text before its check and that check's wait, by the lab's one maker of an hour's plan
/// (procedures/steps: walleye_tries::hour_plan, its example).
fn the_hours_plan(facts: &Facts, plan: &Path, text: &Path) -> Result<String, String> {
    run::answer(
        Command::new("cargo")
            .args(["run", "--locked", "-q", "--manifest-path"])
            .arg(facts.lab.join("procedures/steps/Cargo.toml"))
            .args(["--example", "image_hour_plan", "--", "--plan"])
            .arg(plan)
            .arg("--check")
            .arg(text)
            .args(["--wait", &facts.hour.wait_s.to_string()]),
    )
}

/// The pinned image-install accepts `plan` for this device (its waits within the lease), and its dry run is kept.
fn checked_and_dry_run(
    facts: &Facts,
    kept: &Kept,
    tools: &Tools,
    plan: &Path,
    dry_run: &str,
) -> Result<(), String> {
    run::ran(
        Command::new(&tools.image_install)
            .args(["check", "--device"])
            .arg(&facts.device)
            .arg("--plan")
            .arg(plan),
    )?;
    written_whole(&kept.folder.join(dry_run), |log| {
        run::logged(
            Command::new(&tools.image_install)
                .args(["run", "now", "--dry-run", "--plan"])
                .arg(plan),
            log,
        )
    })?;
    println!("plan: {}, its dry run beside it", plan.display());
    Ok(())
}

fn write(to: &Path, text: &str) -> Result<(), String> {
    std::fs::write(to, text).map_err(|e| format!("{}: {e}", to.display()))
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
