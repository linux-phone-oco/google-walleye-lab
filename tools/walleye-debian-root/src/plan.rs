//! The install plan of the kept set by the pinned image-install and the hour's plan made from it, each with its dry run
//! beside it. A plan or a dry run that is there stays as it is (the folder is named by what the plans are made from):
//! only a missing one is written.

use crate::facts::Facts;
use crate::hour::{self, Unit};
use crate::inputs::Tools;
use crate::keep::Kept;
use crate::own_root::OwnRoot;
use crate::pack::IMAGES;
use crate::run;
use crate::sum::Sum;
use std::path::{Path, PathBuf};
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
    // the plans name the manifest they are made from, and each run reads it again
    let held_to = &facts.plans_held_to;
    run::ran(
        image_install()
            .args(["check", "--device"])
            .arg(held_to)
            .args(["--image", &facts.image]),
    )?;
    let plan = kept.folder.join("install.toml");
    written_whole(&kept.folder.join("plan.log"), |log| {
        run::logged(
            image_install()
                .args(["plan", "now", "--device"])
                .arg(held_to)
                .arg("--set")
                .arg(kept.folder.join("image-set.json")),
            log,
        )
    })?;
    checked_and_dry_run(
        held_to,
        &kept.folder,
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
        held_to,
        &kept.folder,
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
        held_to,
        &kept.folder,
        &tools.image_install,
        &left_up,
        "dry-run-left-up.txt",
    )?;
    match &facts.own_root {
        Some(root) => {
            let made = made_from_root(&kept.folder, root, held_to)?;
            written_and_dry_run(&made, &kept.folder, held_to, &tools.image_install)
        }
        None => Ok(()),
    }
}

/// Each plan of a start from memory made again for a phone that runs our own root, under its own name: the ones for a
/// phone in Android stay as they are.
const FROM_OUR_ROOT: [(&str, &str, &str); 3] = [
    (
        "install.toml",
        "install-from-root.toml",
        "dry-run-from-root.txt",
    ),
    (
        "install-hour.toml",
        "install-hour-from-root.toml",
        "dry-run-hour-from-root.txt",
    ),
    (
        "install-left-up.toml",
        "install-left-up-from-root.toml",
        "dry-run-left-up-from-root.txt",
    ),
];

/// A plan from our root as the generator makes it: its file, its dry run's and its text.
type Made = (&'static str, &'static str, String);

fn made_from_root(folder: &Path, root: &OwnRoot, held_to: &Path) -> Result<Vec<Made>, String> {
    FROM_OUR_ROOT
        .iter()
        .map(|&(of, name, dry_run)| {
            let of = folder.join(of);
            let start =
                std::fs::read_to_string(&of).map_err(|e| format!("{}: {e}", of.display()))?;
            Ok((name, dry_run, root.planned(&start, held_to)?))
        })
        .collect()
}

fn written_and_dry_run(
    made: &[Made],
    folder: &Path,
    held_to: &Path,
    image_install: &Path,
) -> Result<(), String> {
    for (name, dry_run, text) in made {
        let plan = folder.join(name);
        written_once(&plan, text)?;
        checked_and_dry_run(held_to, folder, image_install, &plan, dry_run)?;
    }
    Ok(())
}

/// The plans of a start from memory and of the declared steps, as `image-install plan` writes them beside the set, each
/// with its dry run's file.
const PLANNED: [(&str, &str); 3] = [
    ("install.toml", "dry-run.txt"),
    ("install-steps.toml", "dry-run-steps.txt"),
    (
        "install-steps-left-to-itself.toml",
        "dry-run-steps-left-to-itself.txt",
    ),
];

/// The plans this generator makes of the first of them: the hour's and the start left running.
const MADE_OF_THEM: [(&str, &str); 2] = [
    ("install-hour.toml", "dry-run-hour.txt"),
    ("install-left-up.toml", "dry-run-left-up.txt"),
];

/// Every plan of a kept pack made again by what the pinned image-install, the declaration and this generator say now,
/// in a folder of the pack's own named by their bytes: a new release of either may refuse the pack's own. The pack's
/// files are read and none is rewritten, so a plan a go names stays as it is; the new plans name the pack's own
/// images. The door is told the manifest the pack's plans name, which must still say what they were made from. `set`
/// is an empty folder of the work; `hour` makes the hour's plan of the start's.
pub fn plans_again(
    pack: &Path,
    set: &Path,
    facts: &mut Facts,
    image_install: &Path,
    hour: impl FnOnce(&Facts, &Path) -> Result<String, String>,
) -> Result<PathBuf, String> {
    // the plans name the pack's files by this path: however it was typed, they are the files where they lie
    let pack = &pack
        .canonicalize()
        .map_err(|e| format!("{}: {e}", pack.display()))?;
    facts.hold_plans_to(&declaration_of(pack)?)?;
    let root = facts
        .own_root
        .as_ref()
        .ok_or("the phone is not declared to run our own root: [procedures.promote] default")?;
    let held_to = &facts.plans_held_to;
    planned_over(pack, set, held_to, image_install)?;
    let start = set.join("install.toml");
    write(&set.join("install-hour.toml"), &hour(facts, &start)?)?;
    write(
        &set.join("install-left-up.toml"),
        &left_running(&read(&start)?)?,
    )?;
    let mut made = Vec::new();
    for (name, dry_run) in PLANNED.into_iter().chain(MADE_OF_THEM) {
        made.push((name, dry_run, read(&set.join(name))?));
    }
    made.extend(made_from_root(set, root, held_to)?);
    let texts: String = made.iter().map(|(_, _, text)| text.as_str()).collect();
    let folder = pack.join(format!("plans-{}", Sum::of(texts.as_bytes()).short()));
    std::fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    written_and_dry_run(&made, &folder, held_to, image_install)?;
    Ok(folder)
}

/// The pack's plan of the hour made again over `start`, by the pack's own kept check.
pub fn the_packs_hour(facts: &Facts, pack: &Path, start: &Path) -> Result<String, String> {
    the_hours_plan(facts, start, &pack.join("hour-check.toml.txt"))
}

/// `image-install plan` of the pack's image set, asked in `set` over links to the pack's images (it writes beside the
/// set, and the pack's own plans are not to be written over); each plan then names the pack's files.
fn planned_over(
    pack: &Path,
    set: &Path,
    held_to: &Path,
    image_install: &Path,
) -> Result<(), String> {
    let image_set = set.join("image-set.json");
    write(&image_set, &read(&pack.join("image-set.json"))?)?;
    for image in IMAGES {
        let link = set.join(image);
        std::os::unix::fs::symlink(pack.join(image), &link)
            .map_err(|e| format!("{}: {e}", link.display()))?;
    }
    run::logged(
        Command::new(image_install)
            .args(["plan", "now", "--device"])
            .arg(held_to)
            .arg("--set")
            .arg(&image_set),
        &set.join("plan.log"),
    )?;
    let folder = |of: &Path| format!("{}/", of.display());
    for (name, _) in PLANNED {
        let plan = set.join(name);
        write(&plan, &read(&plan)?.replace(&folder(set), &folder(pack)))?;
    }
    Ok(())
}

fn read(file: &Path) -> Result<String, String> {
    std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))
}

/// The manifest every plan of a start from memory in `pack` names in its [install.declaration].
fn declaration_of(pack: &Path) -> Result<PathBuf, String> {
    let mut named: Option<PathBuf> = None;
    for (of, _, _) in FROM_OUR_ROOT {
        let of = pack.join(of);
        let why = |e: &dyn std::fmt::Display| format!("{}: {e}", of.display());
        let plan: toml::Table = std::fs::read_to_string(&of)
            .map_err(|e| why(&e))?
            .parse()
            .map_err(|e| why(&e))?;
        let path = plan
            .get("install")
            .and_then(|i| i.get("declaration")?.get("path")?.as_str())
            .map(PathBuf::from)
            .ok_or_else(|| why(&"the plan names no manifest in [install.declaration]"))?;
        if named.as_ref().is_some_and(|first| *first != path) {
            return Err(why(
                &"the plan names another manifest than the pack's first",
            ));
        }
        named = Some(path);
    }
    named.ok_or_else(|| "no plan to read".to_string())
}

/// `file` holds `text`: written where it is missing. A file that says something else was made of a declaration or a
/// generator that says otherwise now; it is not rewritten in place, and not one to run.
fn written_once(file: &Path, text: &str) -> Result<(), String> {
    written_whole(file, |to| write(to, text))?;
    match std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))? {
        there if there == text => Ok(()),
        _ => Err(format!(
            "{}: what is there is not what is made now, and is not rewritten",
            file.display()
        )),
    }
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
/// taken away, since this image starts from storage. Beside them the put-back of the same two writes, made by
/// `plan now --put-back`: install-steps-put-back.toml with its own dry run.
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
    // image-install names the file as it was given, made absolute
    let named =
        std::path::absolute(&declaration).map_err(|e| format!("{}: {e}", declaration.display()))?;
    only_the_two_writes(&made, &named).map_err(|e| format!("{}: {e}", plan.display()))?;
    checked_and_dry_run(
        &declaration,
        &kept.folder,
        image_install,
        &plan,
        "dry-run.txt",
    )?;
    the_put_back(kept, image_install, &declaration, &named)
}

/// The put-back of a promote that failed (lpoco-promote's `previous_plan`): the same two writes, whose plan says the
/// battery and goes on.
fn the_put_back(
    kept: &Kept,
    image_install: &Path,
    declaration: &Path,
    named: &Path,
) -> Result<(), String> {
    let plan = kept.folder.join("install-steps-put-back.toml");
    written_whole(&kept.folder.join("put-back.log"), |log| {
        run::logged(
            Command::new(image_install)
                .args(["plan", "now", "--put-back", "--device"])
                .arg(declaration)
                .arg("--set")
                .arg(kept.folder.join("image-set.json")),
            log,
        )
    })?;
    let made = read(&plan)?;
    only_the_two_writes(&made, named)
        .and_then(|()| goes_on_under_the_floor(&made))
        .map_err(|e| format!("{}: {e}", plan.display()))?;
    checked_and_dry_run(
        declaration,
        &kept.folder,
        image_install,
        &plan,
        "dry-run-put-back.txt",
    )
}

/// A put-back that stopped under the battery floor would leave the slot unwritten.
fn goes_on_under_the_floor(plan: &str) -> Result<(), String> {
    let plan: toml::Table = plan.parse().map_err(|e| format!("no TOML: {e}"))?;
    let said = plan
        .get("install")
        .and_then(|i| i.get("battery")?.get("not_passed")?.as_str());
    if said != Some("goes on") {
        return Err("it does not say [install.battery] not_passed = \"goes on\"".into());
    }
    Ok(())
}

/// The two writes of the image that starts by itself, as image-install's plan says them, and the slot rules the plan
/// must carry beside them: a is written, b, Android's, is kept.
const THE_TWO_WRITES: &str = r#"
target_slot = "a"
kept_slot = "b"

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
/// refused here. It is held to `declaration`, the one it was made from: a run refuses it once that file says otherwise.
fn only_the_two_writes(plan: &str, declaration: &Path) -> Result<(), String> {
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
            "target_slot",
            "kept_slot",
            "battery",
            "declaration",
        ],
    )?;
    // the writes are what a sagging battery leaves half done: the plan asks the bootloader and holds a floor
    if !install.contains_key("battery") {
        return Err("it asks the bootloader no battery floor: [install.battery]".into());
    }
    if install.get("slot_step") != writes.get("slot_step") {
        return Err("its writes are not rootfs to system_{other} and boot to boot_{other}".into());
    }
    for rule in ["target_slot", "kept_slot"] {
        if install.get(rule) != writes.get(rule) {
            return Err(format!(
                "its {rule} is not the one of this write: a is written and b is kept"
            ));
        }
    }
    let held_to = install
        .get("declaration")
        .and_then(|d| d.get("path")?.as_str());
    if held_to.map(Path::new) != Some(declaration) {
        return Err(format!(
            "its [install.declaration] is not {}, which it was made from",
            declaration.display()
        ));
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
    folder: &Path,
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
    written_whole(&folder.join(dry_run), |log| {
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

    /// image-install 0.9.0's own plan of this write (the pinned release, of the kept set's images and the declaration
    /// this tool writes beside them). It names its declaration too.
    const MADE: &str = include_str!(
        "../../../research/walleye-bootimage/2026-12-29-image-install-090/write-install-steps.toml"
    );

    /// image-install 0.1.0's plan of the same write (research walleye-default-system-a): no slot rule in it.
    const BEFORE_THE_SLOT_RULES: &str = include_str!(
        "../../../research/walleye-bootimage/2026-12-27-default-system-a/install-steps.toml"
    );

    /// MADE with `rules` where its two slot rules are.
    fn with_rules(rules: &str) -> String {
        const RULES: &str = "target_slot = \"a\"\nkept_slot = \"b\"\n";
        assert!(MADE.contains(RULES));
        MADE.replacen(RULES, rules, 1)
    }

    /// The declaration file MADE was made from, as MADE names it.
    const DECLARATION: &str = "/home/mll/Projects/linux-phone-oco/google-walleye-lab/research/walleye-bootimage/2026-12-29-image-install-090/write-plan-device.toml.txt";

    fn only_the_two_writes(plan: &str) -> Result<(), String> {
        super::only_the_two_writes(plan, Path::new(DECLARATION))
    }

    #[test]
    fn a_plan_held_to_no_declaration_or_to_another_is_refused() {
        for other in [
            MADE.replace("[install.declaration]", "[install.other]"),
            MADE.replace("write-plan-device.toml.txt", "another.toml"),
        ] {
            assert_ne!(other, MADE);
            assert!(only_the_two_writes(&other).is_err(), "{other}");
        }
    }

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
            let plan = MADE.replace(from, to);
            assert_ne!(plan, MADE);
            assert!(only_the_two_writes(&plan).is_err(), "{to}");
        }
    }

    #[test]
    fn a_plan_that_does_not_name_slot_a_as_its_target_and_slot_b_as_kept_is_refused() {
        // 0.1.0's plan names neither: run from slot a it would overwrite slot b
        assert!(only_the_two_writes(BEFORE_THE_SLOT_RULES).is_err());
        for other in [
            "",
            "target_slot = \"a\"\n",
            "kept_slot = \"b\"\n",
            "target_slot = \"b\"\nkept_slot = \"b\"\n",
            "target_slot = \"a\"\nkept_slot = \"a\"\n",
            "target_slot = 1\nkept_slot = \"b\"\n",
        ] {
            assert!(only_the_two_writes(&with_rules(other)).is_err(), "{other}");
        }
    }

    /// A plan that asks the bootloader no battery is one a release before its floor made.
    #[test]
    fn a_plan_that_asks_no_battery_floor_is_refused() {
        const BATTERY: &str =
            "[install.battery]\nvariable = \"battery-voltage\"\nfloor_mv = 3700\n\n";
        assert!(MADE.contains(BATTERY));
        assert_eq!(
            only_the_two_writes(&MADE.replacen(BATTERY, "", 1)),
            Err("it asks the bootloader no battery floor: [install.battery]".to_string())
        );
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
    fn a_kept_pack_s_plans_are_all_made_again_in_a_folder_of_their_own_and_none_of_its_files_is_written(
    ) {
        let base = std::env::temp_dir().join(format!("plans-again-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("pack")).unwrap();
        let pack = base.join("pack").canonicalize().unwrap();
        let tool = Path::new(env!("CARGO_MANIFEST_DIR"));
        let lab = tool.join("../../device.toml").canonicalize().unwrap();
        let fake = tool.join("tests/fixtures/image-install-plan.sh");
        let packed = held_to(&lab);
        let old = PLANNED.into_iter().chain(MADE_OF_THEM);
        for name in old.map(|(name, _)| name).chain(FROM_OUR_ROOT.map(|f| f.1)) {
            std::fs::write(pack.join(name), &packed).unwrap();
        }
        for image in IMAGES {
            std::fs::write(pack.join(image), image).unwrap();
        }
        // what the stand-in makes each plan of
        std::fs::write(pack.join("image-set.json"), START).unwrap();
        let text = std::fs::read_to_string(&lab).unwrap();
        // the facts of a packing elsewhere: the door must still be told what the pack's plans name
        let facts = || Facts::of(Path::new("/worktree/device.toml"), &text).unwrap();
        // the pack as a shell completes it, and through a link to it: the plans name the files where they lie
        let linked = base.join("linked");
        std::os::unix::fs::symlink(&pack, &linked).unwrap();
        let typed = linked.join("");
        let mut sets = 0;
        let mut again = || {
            sets += 1;
            let set = base.join(format!("set-{sets}"));
            std::fs::create_dir_all(&set).unwrap();
            plans_again(&typed, &set, &mut facts(), &fake, |_, start| {
                Ok(format!("{}# the hour's\n", read(start)?))
            })
        };
        let folder = again().unwrap();
        assert_eq!(folder.parent(), Some(pack.as_path()));
        let root = facts().own_root.expect("walleye declares its default");
        let made = |name: &str| std::fs::read_to_string(folder.join(name)).unwrap();
        for (name, dry_run) in PLANNED.into_iter().chain(MADE_OF_THEM) {
            let plan = made(name);
            let named = format!("# an image: {}/boot.img", pack.display());
            assert!(plan.contains(&named), "{name}: {plan}");
            assert!(folder.join(dry_run).exists(), "{dry_run}");
            assert_eq!(std::fs::read_to_string(pack.join(name)).unwrap(), packed);
        }
        assert!(made("install-hour.toml").ends_with("# the hour's\n"));
        assert!(made("install-left-up.toml").contains("after = \"stay\""));
        for (of, name, dry_run) in FROM_OUR_ROOT {
            assert_eq!(made(name), root.planned(&made(of), &lab).unwrap());
            assert!(folder.join(dry_run).exists(), "{dry_run}");
            assert_eq!(std::fs::read_to_string(pack.join(name)).unwrap(), packed);
        }
        assert_eq!(again().unwrap(), folder, "the same plans, the same folder");
        std::fs::write(pack.join("image-set.json"), format!("{START}# other\n")).unwrap();
        assert_ne!(again().unwrap(), folder, "other plans, another folder");
        for (other, why) in [
            (held_to(Path::new("/other/device.toml")), "another manifest"),
            (START.to_string(), "names no manifest"),
        ] {
            std::fs::write(pack.join("install-left-up.toml"), other).unwrap();
            let refused = again().unwrap_err();
            assert!(refused.contains(why), "{refused}");
        }
        std::fs::remove_file(pack.join("install-hour.toml")).unwrap();
        assert!(again().unwrap_err().contains("install-hour.toml"));
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn a_write_pack_is_kept_again_whole_with_its_write_and_put_back_plans_and_the_old_one_is_not_written(
    ) {
        let base = std::env::temp_dir().join(format!("write-pack-again-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let pack = base.join("pack");
        std::fs::create_dir_all(&pack).unwrap();
        let tool = Path::new(env!("CARGO_MANIFEST_DIR"));
        let lab = tool.join("../../device.toml").canonicalize().unwrap();
        // the set the stand-in makes each plan of: the pinned release's write plan without its declaration's table
        let (from, to) = (
            MADE.find("[install.declaration]").unwrap(),
            MADE.find("[install.from_android]").unwrap(),
        );
        let set = format!("{}{}", &MADE[..from], &MADE[to..]);
        let files = [
            ("boot.img", "boot"),
            ("ramdisk", "ramdisk"),
            ("rootfs.img", "rootfs"),
            ("root.tar.gz", "root"),
            ("image-set.json", set.as_str()),
            ("device.toml", "[boot]\n"),
            ("plan-device.toml", "old declaration\n"),
            ("NOTE", "old note\n"),
        ];
        let mut sums = String::new();
        for (name, text) in files {
            std::fs::write(pack.join(name), text).unwrap();
            sums += &format!("{}  {name}\n", crate::sum::Sum::of(text.as_bytes()));
        }
        std::fs::write(pack.join("SHA256SUMS"), sums).unwrap();
        assert!(crate::keep::is_a_write_pack(&pack));
        let text = std::fs::read_to_string(&lab).unwrap();
        let mut facts = Facts::of(&lab, &text).unwrap();
        facts.out = base.join("out");
        let work = crate::work::Work::fresh(&facts).unwrap();

        let fake = tool.join("tests/fixtures/image-install-plan.sh");
        let planning = crate::keep::Planning {
            declaration: "new declaration\n",
            image_install: &fake,
        };
        let kept = crate::keep::the_write_pack_again(&facts, &pack, &planning, &work).unwrap();
        assert_eq!(
            kept.folder.parent(),
            Some(facts.out.join("self-start").as_path())
        );
        let now = |name: &str| std::fs::read_to_string(kept.folder.join(name)).unwrap();
        assert_eq!(now("plan-device.toml"), "new declaration\n");
        assert_eq!(now("rootfs.img"), "rootfs");
        assert!(now("NOTE").contains("install-steps-put-back.toml"));
        assert_eq!(
            std::fs::read_to_string(pack.join("plan-device.toml")).unwrap(),
            "old declaration\n"
        );
        writes_only(&kept, &fake).unwrap();
        assert!(now("install-steps-put-back.toml").contains("# put back"));
        assert!(kept.folder.join("dry-run-put-back.txt").exists());

        // another image-install, another folder: its plans are never the old one's
        let other = base.join("image-install-other");
        std::fs::write(
            &other,
            std::fs::read_to_string(&fake).unwrap() + "# other\n",
        )
        .unwrap();
        let pinned = crate::keep::Planning {
            image_install: &other,
            ..planning
        };
        let again = crate::keep::the_write_pack_again(&facts, &pack, &pinned, &work).unwrap();
        assert_ne!(again.folder, kept.folder);

        // a pack that is not as it was kept is not taken
        std::fs::write(pack.join("boot.img"), "another boot").unwrap();
        let refused = crate::keep::the_write_pack_again(&facts, &pack, &pinned, &work)
            .err()
            .unwrap();
        assert!(refused.contains("is not as it was kept"), "{refused}");
        std::fs::remove_dir_all(&base).unwrap();
    }

    /// START, which names no manifest (image-install 0.1.0's), naming `file` as the pinned release's plans do.
    fn held_to(file: &Path) -> String {
        format!(
            "{START}\n[install.declaration]\npath = \"{}\"\n",
            file.display()
        )
    }

    #[test]
    fn a_plan_made_otherwise_is_neither_taken_nor_rewritten() {
        let file = std::env::temp_dir().join(format!("written-once-{}", std::process::id()));
        written_once(&file, "one").unwrap();
        written_once(&file, "one").unwrap();
        let why = written_once(&file, "two").unwrap_err();
        assert!(why.contains("is not rewritten"), "{why}");
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "one");
        std::fs::remove_file(&file).unwrap();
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
