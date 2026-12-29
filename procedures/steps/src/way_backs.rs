//! Every declared way back that has a plan of its own, dry-run anew with the pinned image-install: what each landing and each pin bump runs (Makefile `land-check`), no phone
//! (item walleye-strict-check-reruns-way-backs). The slot fall-back's plan was refused by image-install from 0.4.0 on and nothing said so: its reviewed dry run was a kept text, never a run.
//!
//! The declared way backs with a plan of their own are two: the slot fall-back (`[procedures.slot-fallback-on-the-pixel-2] plan`) and the promote's put-back, the write of
//! the default's image into slot a again after a failed promote (lpoco-promote's `previous_plan`). `[kernels] way_back` is a procedure, not a plan (lpoco-attended walks
//! it); a plan from our root carries its way back inside itself (`[install.way_back]`), and none is declared apart.
//!
//! Each reading is held to the device.toml of the tree it runs in, not to the one the plan names (the main clone's): a change that would make the plan stale fails in its
//! own landing.

use crate::host;
use crate::settings::{home_path, Settings, Try};
use crate::slot_fallback::{image_of, serial_env_of, SlotFallback};
use std::path::{Path, PathBuf};
use std::process::Command;
use walleye_debian_root::itself::plan_declaration;

/// The declaration's table of the slot fall-back.
const SLOT_FALLBACK: &str = "procedures.slot-fallback-on-the-pixel-2";

/// A write pack's files (walleye-debian-root's `--self-start` and `--plans-again`): the write plan, the put-back plan beside it, its kept dry run and the
/// declaration both are planned from.
const WRITE_PLAN: &str = "install-steps.toml";
const PUT_BACK_PLAN: &str = "install-steps-put-back.toml";
const PUT_BACK_DRY_RUN: &str = "dry-run-put-back.txt";
const PACK_DECLARATION: &str = "plan-device.toml";

/// What the dry run of one way back showed.
#[derive(Debug)]
pub enum Verdict {
    Pass(String),
    /// the machine holds no built images: nothing to read
    Skip(String),
    Fail(String),
}

/// Why the dry run is skipped: only a machine that holds no built images at all. The words come first, for land cuts a long line.
fn skipped(plan: &Path, built: &Path) -> Option<String> {
    (!plan.exists() && !built.is_dir()).then(|| {
        format!(
            "its dry run was NOT run: no built images on this machine (no {}), so nothing shows that its plan {} is still accepted",
            built.display(),
            plan.display()
        )
    })
}

/// The slot fall-back of `lab`'s device.toml: its plan taken as it lies, held to that device.toml, accepted by image-install (the pinned one, or `image_install` in a test) and
/// its dry run the reviewed one.
pub fn the_slot_fall_back(lab: &Path, image_install: Option<String>) -> Verdict {
    let declaration = lab.join("device.toml");
    let table: toml::Table = match toml_of(&declaration) {
        Ok(table) => table,
        Err(why) => return Verdict::Fail(why),
    };
    let value = |key: &str| -> String {
        let mut parts = key.split('.');
        let first = parts.next().and_then(|k| table.get(k));
        match parts.fold(first, |v, k| v.and_then(|v| v.get(k))) {
            Some(toml::Value::String(s)) => s.clone(),
            Some(toml::Value::Integer(n)) => n.to_string(),
            other => panic!("{key} in device.toml is not a text or a whole number: {other:?}"),
        }
    };
    let mut s = Settings::read(Try::SlotFallback, &value, &|key| {
        value(&format!("{SLOT_FALLBACK}.{key}"))
    });
    let plan = s.steps_plan.clone();
    if let Some(why) = skipped(&plan, &home_path("~/Projects/walleye-build")) {
        return Verdict::Skip(why);
    }
    s.lab = lab.to_path_buf();
    let kept = std::env::temp_dir().join(format!(
        "walleye-way-backs-{}-{}",
        std::process::id(),
        lab.file_name()
            .map(|n| n.to_string_lossy())
            .unwrap_or_default()
    ));
    s.out = kept.clone();
    let mut fall_back = SlotFallback::new(s).held_to(declaration.clone());
    if let Some(program) = image_install {
        fall_back = fall_back.with_image_install(program);
    }
    let read = (fall_back.the_plan_is_the_packed_one_left_to_itself())();
    let _ = std::fs::remove_dir_all(&kept);
    match read {
        Ok(()) => Verdict::Pass(format!(
            "{} is accepted by image-install, held to {}, and its dry run is the reviewed one",
            plan.display(),
            declaration.display()
        )),
        Err(why) => Verdict::Fail(format!("{}: {why}", plan.display())),
    }
}

/// The promote's put-back of `lab`'s device.toml: `[procedures.promote] previous_plan`, or, while the candidate is the default, the plan beside the promote's write
/// plan in the same pack. It is planned from what this device.toml declares, it is the write plan but for going on under the battery floor, it writes the default's
/// root, and image-install (the pinned one, or `image_install` in a test) accepts it and says of it what the kept dry run says.
pub fn the_promotes_put_back(lab: &Path, image_install: Option<String>) -> Verdict {
    let declaration = lab.join("device.toml");
    let (manifest, table) = match read(&declaration)
        .and_then(|text| Ok((text.clone(), parsed(&declaration, &text)?)))
    {
        Ok(read) => read,
        Err(why) => return Verdict::Fail(why),
    };
    let plan = match put_back_of(&table) {
        Ok(plan) => plan,
        Err(why) => return Verdict::Fail(why),
    };
    if let Some(why) = skipped(&plan, &home_path("~/Projects/walleye-build")) {
        return Verdict::Skip(why);
    }
    let held = planned_as_declared(&plan, &manifest)
        .and_then(|put_back| writes_as_the_write_plan(&plan, &put_back).map(|()| put_back))
        .and_then(|put_back| writes_the_defaults_root(&table, &put_back))
        .and_then(|()| dry_run_as_kept(lab, &plan, image_install));
    let undeclared = match text_of(&table, &["procedures", "promote", "previous_plan"]) {
        Some(_) => "",
        None => "; it is not declared as previous_plan, so lpoco-promote itself puts nothing back",
    };
    match held {
        Ok(()) => Verdict::Pass(format!(
            "{} is accepted by image-install, held to {}, writes the default's root and goes on under the battery floor, and its dry run is the kept one{undeclared}",
            plan.display(),
            declaration.display()
        )),
        Err(why) => Verdict::Fail(format!("{}: {why}", plan.display())),
    }
}

fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn parsed(path: &Path, text: &str) -> Result<toml::Table, String> {
    text.parse()
        .map_err(|e: toml::de::Error| format!("{}: {e}", path.display()))
}

fn toml_of(path: &Path) -> Result<toml::Table, String> {
    parsed(path, &read(path)?)
}

fn text_of<'a>(table: &'a toml::Table, keys: &[&str]) -> Option<&'a str> {
    let first = table.get(*keys.first()?);
    keys[1..]
        .iter()
        .fold(first, |v, k| v.and_then(|v| v.get(k)))
        .and_then(toml::Value::as_str)
}

/// Where the put-back plan is. A candidate other than the default has its write plan in another pack than the default's image, so it needs `previous_plan` said.
fn put_back_of(table: &toml::Table) -> Result<PathBuf, String> {
    let promote = |key| text_of(table, &["procedures", "promote", key]);
    if let Some(plan) = promote("previous_plan") {
        return Ok(home_path(plan));
    }
    let (Some(default), Some(candidate), Some(write)) =
        (promote("default"), promote("candidate"), promote("plan"))
    else {
        return Err("device.toml [procedures.promote] lacks default, candidate or plan".into());
    };
    if default != candidate {
        return Err(format!(
            "device.toml [procedures.promote] has no previous_plan, and its candidate {candidate} is not its default {default}: no plan puts {default} back"
        ));
    }
    Ok(home_path(write).with_file_name(PUT_BACK_PLAN))
}

/// The plan names its pack's own declaration, and that file is what this device.toml declares now.
fn planned_as_declared(plan: &Path, manifest: &str) -> Result<toml::Table, String> {
    let put_back = toml_of(plan)?;
    let own = plan.with_file_name(PACK_DECLARATION);
    if text_of(&put_back, &["install", "declaration", "path"]).map(Path::new) != Some(&own) {
        return Err(format!(
            "the plan's [install.declaration] path is not its pack's {}",
            own.display()
        ));
    }
    let now: toml::Table = plan_declaration(manifest)?
        .parse()
        .map_err(|e| format!("the declaration of this device.toml: {e}"))?;
    if toml_of(&own)? != now {
        return Err(format!(
            "{} is not what this device.toml declares: make the pack again (tools/walleye-debian-root --plans-again PACK)",
            own.display()
        ));
    }
    Ok(put_back)
}

/// The put-back plan says `[install.battery] not_passed = "goes on"`, and is the write plan beside it but for that line and the sum of its own values.
fn writes_as_the_write_plan(plan: &Path, put_back: &toml::Table) -> Result<(), String> {
    let write = toml_of(&plan.with_file_name(WRITE_PLAN))?;
    let mut rest = put_back.clone();
    let not_passed = rest
        .get_mut("install")
        .and_then(|i| i.get_mut("battery")?.as_table_mut()?.remove("not_passed"));
    if not_passed.as_ref().and_then(toml::Value::as_str) != Some("goes on") {
        return Err(
            "the plan does not say [install.battery] not_passed = \"goes on\": under the floor it would leave the slot unwritten".into(),
        );
    }
    let without_its_sum = |mut plan: toml::Table| {
        if let Some(declaration) = plan
            .get_mut("install")
            .and_then(|i| i.get_mut("declaration")?.as_table_mut())
        {
            declaration.remove("values_sha256");
        }
        plan
    };
    if without_its_sum(rest) != without_its_sum(write) {
        return Err(format!(
            "the plan is not {WRITE_PLAN} beside it but for going on under the battery floor"
        ));
    }
    Ok(())
}

fn writes_the_defaults_root(table: &toml::Table, put_back: &toml::Table) -> Result<(), String> {
    let default = text_of(table, &["procedures", "promote", "default"])
        .ok_or("device.toml has no [procedures.promote] default")?;
    let declared = text_of(table, &["images", default, "root_sha256"])
        .ok_or_else(|| format!("device.toml [images.{default}] declares no root_sha256"))?;
    let (_, written) = image_of(put_back, "rootfs")?;
    if written != declared {
        return Err(format!(
            "the plan writes the root {written}, not the default's, [images.{default}]'s {declared}"
        ));
    }
    Ok(())
}

/// image-install's dry run of the plan, which reaches no device, is the one kept beside it.
fn dry_run_as_kept(lab: &Path, plan: &Path, image_install: Option<String>) -> Result<(), String> {
    let program = match image_install {
        Some(program) => program,
        None => host::script(&lab.join("bin/install-image-install.sh"), &[], &[])?,
    };
    let mut dry_run = Command::new(program);
    dry_run
        .args(["run", "now", "--plan"])
        .arg(plan)
        .arg("--dry-run")
        .env(serial_env_of(&read(plan)?)?, "a-dry-run-reaches-no-device");
    let said = host::run(dry_run)?;
    if !said.ok {
        return Err(format!(
            "image-install refuses the put-back plan: {}",
            said.text
        ));
    }
    let kept = read(&plan.with_file_name(PUT_BACK_DRY_RUN))?;
    let (want, have): (Vec<&str>, Vec<&str>) = (
        kept.trim_end().lines().collect(),
        said.text.trim_end().lines().collect(),
    );
    match (0..want.len().max(have.len())).find(|&i| want.get(i) != have.get(i)) {
        None => Ok(()),
        Some(at) => Err(format!(
            "the dry run's line {} is not the kept one's: `{}`",
            at + 1,
            have.get(at)
                .unwrap_or(&"(no line)")
                .chars()
                .take(120)
                .collect::<String>()
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;

    const DEVICE: &str = include_str!("../../../device.toml");
    /// The plan image-install 0.9.0 made for the start left to itself (research/walleye-bootimage/2026-12-29-image-install-090).
    const PLAN: &str = include_str!(
        "../../../research/walleye-bootimage/2026-12-29-image-install-090/install-steps-left-to-itself.toml"
    );
    /// The plan osfact packed before the slot rules: it names no target slot (research walleye-slot-fallback-left-to-itself; sha256 84f60a07).
    const OLD_PLAN: &str = include_str!(
        "../../../research/walleye-bootimage/2026-12-20-slot-fallback-left-to-itself/install-steps-left-to-itself.toml"
    );
    /// What image-install 0.8.0 printed for [`OLD_PLAN`]'s dry run, exit 2 (captured 2026-12-29; 0.9.0 prints the same).
    const REFUSAL: &str = include_str!("../fixtures/slot-fallback-refused-no-target-slot.txt");
    /// What image-install 0.9.0 printed for [`PLAN`]'s dry run.
    const DRY_RUN: &str = include_str!(
        "../../../research/walleye-bootimage/2026-12-29-image-install-090/dry-run-left-to-itself.txt"
    );
    const PLANS_DECLARATION: &str =
        "/home/mll/Projects/linux-phone-oco/google-walleye-lab/device.toml";

    /// A lab whose device.toml is the real one with the fall-back's plan pointed at `plan`, and an image-install that answers as 0.9.0 did: the refusal for a plan with no
    /// target slot, the captured dry run for one that names it. It keeps the plan it was given.
    fn lab(name: &str, plan: &str) -> (PathBuf, String) {
        let d = std::env::temp_dir().join(format!("wt-way-backs-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("plan.toml"), plan).unwrap();
        let declared: String = DEVICE.parse::<toml::Table>().unwrap()["procedures"]
            ["slot-fallback-on-the-pixel-2"]["plan"]
            .as_str()
            .unwrap()
            .to_string();
        let device = DEVICE.replace(
            &format!("\"{declared}\""),
            &format!("\"{}\"", d.join("plan.toml").display()),
        );
        std::fs::write(d.join("device.toml"), device).unwrap();
        std::fs::write(d.join("refused.txt"), REFUSAL).unwrap();
        let printed = DRY_RUN.replace(PLANS_DECLARATION, &d.join("device.toml").to_string_lossy());
        std::fs::write(d.join("dry-run.txt"), printed).unwrap();
        let at = d.display();
        let program = d.join("image-install");
        std::fs::write(
            &program,
            format!("#!/bin/sh\ncp \"$4\" {at}/given.toml\nif grep -q '^target_slot = ' \"$4\"; then cat {at}/dry-run.txt; else cat {at}/refused.txt; exit 2; fi\n"),
        )
        .unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
        let program = program.to_string_lossy().into_owned();
        (d, program)
    }

    /// The plans and the dry run walleye-debian-root kept in the write pack self-start/4154af8ff156 (image-install 0.9.0; research walleye-put-back-plan).
    const WRITE: &str = include_str!(
        "../../../research/walleye-bootimage/2026-12-29-put-back-plan/install-steps.toml"
    );
    const PUT_BACK: &str = include_str!(
        "../../../research/walleye-bootimage/2026-12-29-put-back-plan/install-steps-put-back.toml"
    );
    const PUT_BACK_SAID: &str = include_str!(
        "../../../research/walleye-bootimage/2026-12-29-put-back-plan/dry-run-put-back.txt"
    );
    const PACK: &str = "/home/mll/Projects/walleye-build/debian-root/self-start/4154af8ff156";

    /// A lab and a write pack of the captured plans, in temporary folders: the promote's plan is the pack's, its default and candidate proven-10, its declaration
    /// what this device.toml declares, and image-install a stand-in that says the captured dry run.
    struct PutBack {
        lab: PathBuf,
        pack: PathBuf,
        program: String,
    }
    impl PutBack {
        fn new(name: &str) -> PutBack {
            let lab =
                std::env::temp_dir().join(format!("wt-put-back-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&lab);
            let pack = lab.join("pack");
            std::fs::create_dir_all(&pack).unwrap();
            let table: toml::Table = DEVICE.parse().unwrap();
            let promote = &table["procedures"]["promote"];
            let mut device = DEVICE.replacen(
                &format!("plan = \"{}\"", promote["plan"].as_str().unwrap()),
                &format!("plan = \"{}\"", pack.join("install-steps.toml").display()),
                1,
            );
            // where the put-back is read is each test's to say
            device = device
                .lines()
                .filter(|l| !l.starts_with("previous_plan ="))
                .map(|l| format!("{l}\n"))
                .collect();
            // the write pack is proven/10's: it is the default and the candidate here, whatever the lab declares now
            for key in ["default", "candidate"] {
                device = device.replacen(
                    &format!("\n{key} = \"{}\"", promote[key].as_str().unwrap()),
                    &format!("\n{key} = \"proven-10\""),
                    1,
                );
            }
            std::fs::write(lab.join("device.toml"), &device).unwrap();
            std::fs::write(
                pack.join("plan-device.toml"),
                plan_declaration(&device).unwrap(),
            )
            .unwrap();
            let here = |text: &str| text.replace(PACK, &pack.to_string_lossy());
            std::fs::write(pack.join("install-steps.toml"), here(WRITE)).unwrap();
            std::fs::write(pack.join("install-steps-put-back.toml"), here(PUT_BACK)).unwrap();
            std::fs::write(pack.join("dry-run-put-back.txt"), here(PUT_BACK_SAID)).unwrap();
            std::fs::write(lab.join("said.txt"), here(PUT_BACK_SAID)).unwrap();
            let program = lab.join("image-install");
            std::fs::write(
                &program,
                format!("#!/bin/sh\ncat {}/said.txt\n", lab.display()),
            )
            .unwrap();
            std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
            let program = program.to_string_lossy().into_owned();
            PutBack { lab, pack, program }
        }

        fn change(&self, file: &Path, from: &str, to: &str) {
            let text = std::fs::read_to_string(file).unwrap();
            assert!(text.contains(from), "`{from}` is not in {}", file.display());
            std::fs::write(file, text.replacen(from, to, 1)).unwrap();
        }

        fn read(&self) -> Verdict {
            the_promotes_put_back(&self.lab, Some(self.program.clone()))
        }

        fn fails(self, why: &str) {
            let read = self.read();
            let Verdict::Fail(said) = &read else {
                panic!("not refused: {read:?}")
            };
            assert!(said.contains(why), "{said}");
            let _ = std::fs::remove_dir_all(self.lab);
        }
    }

    #[test]
    fn the_put_back_plan_beside_the_write_plan_passes() {
        let made = PutBack::new("pass");
        let read = made.read();
        assert!(matches!(read, Verdict::Pass(_)), "{read:?}");
        let _ = std::fs::remove_dir_all(made.lab);
    }

    #[test]
    fn a_put_back_plan_that_would_refuse_under_the_floor_fails() {
        let made = PutBack::new("refuses");
        let plan = made.pack.join("install-steps-put-back.toml");
        made.change(&plan, "not_passed = \"goes on\"\n", "");
        made.fails("would leave the slot unwritten");
    }

    #[test]
    fn a_put_back_plan_that_writes_otherwise_than_the_write_plan_fails() {
        let made = PutBack::new("otherwise");
        let plan = made.pack.join("install-steps-put-back.toml");
        made.change(&plan, "floor_mv = 3700", "floor_mv = 3600");
        made.fails("is not install-steps.toml beside it");
    }

    #[test]
    fn a_put_back_pack_this_trees_declaration_no_longer_makes_fails() {
        let made = PutBack::new("older");
        made.change(
            &made.lab.join("device.toml"),
            "write_wait = 600",
            "write_wait = 601",
        );
        made.fails("is not what this device.toml declares");
    }

    #[test]
    fn a_put_back_plan_of_another_root_than_the_defaults_fails() {
        let made = PutBack::new("other-root");
        let table: toml::Table = DEVICE.parse().unwrap();
        let root = table["images"]["proven-10"]["root_sha256"]
            .as_str()
            .unwrap();
        made.change(&made.lab.join("device.toml"), root, &"3".repeat(64));
        made.fails("not the default's");
    }

    #[test]
    fn a_dry_run_that_is_refused_or_reads_otherwise_fails() {
        let made = PutBack::new("otherwise-said");
        made.change(
            &made.lab.join("said.txt"),
            "system_{other}",
            "system_{same}",
        );
        made.fails("is not the kept one's");

        let made = PutBack::new("refused-said");
        std::fs::write(&made.program, "#!/bin/sh\necho no such key\nexit 2\n").unwrap();
        made.fails("image-install refuses the put-back plan: no such key");
    }

    #[test]
    fn a_candidate_other_than_the_default_needs_previous_plan() {
        let made = PutBack::new("no-previous");
        let device = made.lab.join("device.toml");
        made.change(
            &device,
            "\ncandidate = \"proven-10\"",
            "\ncandidate = \"proven-13\"",
        );
        made.fails("has no previous_plan");

        // said, it is where the put-back is read, wherever the write plan lies
        let made = PutBack::new("previous");
        let device = made.lab.join("device.toml");
        made.change(
            &device,
            "\ncandidate = \"proven-10\"",
            &format!(
                "\ncandidate = \"proven-13\"\nprevious_plan = \"{}\"",
                made.pack.join("install-steps-put-back.toml").display()
            ),
        );
        let read = made.read();
        assert!(matches!(read, Verdict::Pass(_)), "{read:?}");
        let _ = std::fs::remove_dir_all(made.lab);
    }

    #[test]
    fn the_plan_of_the_pin_passes_held_to_this_trees_declaration() {
        let (d, program) = lab("pass", PLAN);
        let read = the_slot_fall_back(&d, Some(program));
        assert!(matches!(read, Verdict::Pass(_)), "{read:?}");
        let given = std::fs::read_to_string(d.join("given.toml")).unwrap();
        assert!(given.contains(&format!("path = \"{}\"", d.join("device.toml").display())));
        assert!(!given.contains(PLANS_DECLARATION));
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn only_a_machine_without_built_images_skips_and_it_says_what_was_not_run() {
        let (d, _) = lab("skip", PLAN);
        let gone = d.join("no-plan.toml");
        let why = skipped(&gone, &d.join("no-walleye-build")).unwrap();
        assert!(
            why.starts_with("its dry run was NOT run: no built images"),
            "{why}"
        );
        assert!(why.contains(&gone.display().to_string()), "{why}");
        // built images with the plan gone, or a plan that is there: not skipped
        assert_eq!(skipped(&gone, &d), None);
        assert_eq!(
            skipped(&d.join("plan.toml"), &d.join("no-walleye-build")),
            None
        );
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn a_plan_that_cannot_be_held_to_this_trees_declaration_fails() {
        let single_quoted = PLAN.replace(
            &format!("\"{PLANS_DECLARATION}\""),
            &format!("'{PLANS_DECLARATION}'"),
        );
        assert_ne!(single_quoted, PLAN);
        let (d, program) = lab("quoted", &single_quoted);
        let Verdict::Fail(why) = the_slot_fall_back(&d, Some(program)) else {
            panic!("a plan still naming another declaration passed")
        };
        assert!(why.contains("could not be replaced"), "{why}");
        assert!(!d.join("given.toml").exists());
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn a_plan_image_install_refuses_fails_the_check() {
        // the old plan names no declaration: one of its own is put in, so that what fails is the pinned image-install's refusal
        let named = format!("{OLD_PLAN}\n[install.declaration]\npath = \"{PLANS_DECLARATION}\"\n");
        let (d, program) = lab("refused", &named);
        let Verdict::Fail(why) = the_slot_fall_back(&d, Some(program)) else {
            panic!("a refused plan passed")
        };
        assert!(
            why.contains("image-install refuses the fall-back plan"),
            "{why}"
        );
        assert!(why.contains("target_slot"), "{why}");
        let _ = std::fs::remove_dir_all(d);
    }
}
