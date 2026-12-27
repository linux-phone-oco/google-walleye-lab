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
    checked_and_dry_run(
        &facts.device,
        kept,
        &tools.image_install,
        &plan,
        "dry-run.txt",
    )?;
    let text = kept.folder.join("hour-check.toml.txt");
    written_whole(&text, |to| {
        write(to, &hour::check_line(facts.hour.uptime_s, off))
    })?;
    let hour_plan = kept.folder.join("install-hour.toml");
    written_whole(&hour_plan, |to| {
        write(to, &the_hours_plan(facts, &plan, &text)?)
    })?;
    checked_and_dry_run(
        &facts.device,
        kept,
        &tools.image_install,
        &hour_plan,
        "dry-run-hour.txt",
    )?;
    // the root writes its own lease: it can be left running, to see it stay up and then fall back
    let left_up = kept.folder.join("install-left-up.toml");
    written_whole(&left_up, |to| {
        let start =
            std::fs::read_to_string(&plan).map_err(|e| format!("{}: {e}", plan.display()))?;
        write(to, &left_running(&start)?)
    })?;
    checked_and_dry_run(
        &facts.device,
        kept,
        &tools.image_install,
        &left_up,
        "dry-run-left-up.txt",
    )
}

/// The start's plan with the phone left where the checks end, instead of restarted: the root holds itself up.
fn left_running(start: &str) -> Result<String, String> {
    const BACK: &str = "after = \"way-back\"";
    match start.lines().filter(|line| *line == BACK).count() {
        1 => Ok(start.replacen(BACK, "after = \"stay\"", 1)),
        n => Err(format!("the plan has {n} lines `{BACK}`, not one")),
    }
}

/// The write plan of the image that starts by itself, by the pinned image-install from the set's own declaration and
/// image set: install-steps.toml, checked and its dry run kept. The plan of a start from memory it makes beside it is
/// taken away, since this image starts from storage.
pub fn writes_only(kept: &Kept, image_install: &Path) -> Result<(), String> {
    let declaration = kept.folder.join("plan-device.toml");
    let plan = kept.folder.join("install-steps.toml");
    written_whole(&kept.folder.join("plan.log"), |log| {
        run::logged(
            Command::new(image_install)
                .args(["plan", "now", "--device"])
                .arg(&declaration)
                .arg("--set")
                .arg(kept.folder.join("image-set.json")),
            log,
        )
    })?;
    let from_memory = kept.folder.join("install.toml");
    if from_memory.exists() {
        std::fs::remove_file(&from_memory)
            .map_err(|e| format!("{}: {e}", from_memory.display()))?;
    }
    let made = std::fs::read_to_string(&plan).map_err(|e| format!("{}: {e}", plan.display()))?;
    only_the_two_writes(&made).map_err(|e| format!("{}: {e}", plan.display()))?;
    checked_and_dry_run(&declaration, kept, image_install, &plan, "dry-run.txt")
}

/// The two writes of the image that starts by itself, as image-install's plan says them.
const THE_TWO_WRITES: &str = r#"
[[slot_step]]
write = "rootfs"
to = "system_{other}"
via = "android-dd"

[[slot_step]]
write = "boot"
to = "boot_{other}"
via = "fastboot"
"#;

/// The plan read back before it is one to run: image-install makes it from the declaration, and whatever else a later
/// declaration or a new pin would put into it (another write, an activation, a start, a partition handed over) is
/// refused here.
fn only_the_two_writes(plan: &str) -> Result<(), String> {
    let plan: toml::Table = plan.parse().map_err(|e| format!("no TOML: {e}"))?;
    let writes: toml::Table = THE_TWO_WRITES.parse().map_err(|e| format!("{e}"))?;
    let table = |of: &toml::Table, key: &str| {
        of.get(key)
            .and_then(toml::Value::as_table)
            .cloned()
            .ok_or(format!("the plan has no [{key}]"))
    };
    let install = table(&plan, "install")?;
    only_keys(
        &install,
        &[
            "device",
            "serial_env",
            "from_android",
            "android",
            "image",
            "slot_step",
            "way_back",
        ],
    )?;
    if install.get("slot_step") != writes.get("slot_step") {
        return Err("its writes are not rootfs to system_{other} and boot to boot_{other}".into());
    }
    let way_back = table(&install, "way_back")?;
    only_keys(&way_back, &["via", "do", "wait", "back_on"])?;
    match way_back.get("do").and_then(toml::Value::as_str) {
        Some("reboot") => Ok(()),
        other => Err(format!("its way back does {other:?}, not a reboot")),
    }
}

fn only_keys(table: &toml::Table, known: &[&str]) -> Result<(), String> {
    match table.keys().find(|key| !known.contains(&key.as_str())) {
        Some(key) => Err(format!("the plan says `{key}`, which this write has not")),
        None => Ok(()),
    }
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
    device: &Path,
    kept: &Kept,
    image_install: &Path,
    plan: &Path,
    dry_run: &str,
) -> Result<(), String> {
    run::ran(
        Command::new(image_install)
            .args(["check", "--device"])
            .arg(device)
            .arg("--plan")
            .arg(plan),
    )?;
    written_whole(&kept.folder.join(dry_run), |log| {
        run::logged(
            Command::new(image_install)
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

    /// image-install 0.1.0's own plan (the kept set's, research walleye-default-system-a).
    const MADE: &str = include_str!(
        "../../../research/walleye-bootimage/2026-12-27-default-system-a/install-steps.toml"
    );

    #[test]
    fn a_plan_that_says_more_than_the_two_writes_is_refused() {
        assert_eq!(only_the_two_writes(MADE), Ok(()));
        let more = [
            "[[install.slot_step]]\nwrite = \"boot\"\nto = \"dtbo_{other}\"\nvia = \"fastboot\"\n",
            "[[install.slot_step]]\nactivate = \"{other}\"\n",
            "[install.partition_root]\npartition = \"userdata\"\n",
            "[[install.step]]\nwrite = \"boot\"\n",
        ];
        for added in more {
            let plan = format!("{MADE}\n{added}");
            assert!(only_the_two_writes(&plan).is_err(), "{added}");
        }
        for (from, to) in [
            ("system_{other}", "userdata"),
            ("boot_{other}", "boot_{current}"),
            ("do = \"reboot\"", "do = \"erase\""),
        ] {
            assert!(
                only_the_two_writes(&MADE.replace(from, to)).is_err(),
                "{to}"
            );
        }
    }

    /// image-install 0.1.0's own plan of a start from memory (the kept set of debian-5, research 2026-12-26-debian-5).
    const START: &str =
        include_str!("../../../research/walleye-bootimage/2026-12-26-debian-5/install.toml");

    #[test]
    fn the_start_left_running_differs_from_the_start_in_its_end_alone() {
        let left = left_running(START).unwrap();
        assert_eq!(
            left.replace("after = \"stay\"", "after = \"way-back\""),
            START
        );
        let table: toml::Table = left.parse().unwrap();
        assert_eq!(table["install"]["after"].as_str(), Some("stay"));
        assert!(left_running(&left).unwrap_err().contains("0 lines"));
    }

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
