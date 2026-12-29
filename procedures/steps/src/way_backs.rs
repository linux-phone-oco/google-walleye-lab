//! Every declared way back that has a plan of its own, dry-run anew with the pinned image-install: what each landing and each pin bump runs (Makefile `land-check`), no phone
//! (item walleye-strict-check-reruns-way-backs). The slot fall-back's plan was refused by image-install from 0.4.0 on and nothing said so: its reviewed dry run was a kept text, never a run.
//!
//! The declared way backs with a plan of their own are one, the slot fall-back (`[procedures.slot-fallback-on-the-pixel-2] plan`). `[kernels] way_back` is a procedure, not a plan
//! (lpoco-attended walks it); a plan from our root carries its way back inside itself (`[install.way_back]`), and none is declared apart.
//!
//! The reading is the procedure's own first step, held to the device.toml of the tree it runs in, not to the one the plan names (the main clone's): a change that would make the plan
//! stale fails in its own landing.

use crate::settings::{home_path, Settings, Try};
use crate::slot_fallback::SlotFallback;
use std::path::Path;

/// The declaration's table of the slot fall-back.
const SLOT_FALLBACK: &str = "procedures.slot-fallback-on-the-pixel-2";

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
    let table: toml::Table = match std::fs::read_to_string(&declaration)
        .map_err(|e| e.to_string())
        .and_then(|text| text.parse().map_err(|e: toml::de::Error| e.to_string()))
    {
        Ok(table) => table,
        Err(e) => return Verdict::Fail(format!("{}: {e}", declaration.display())),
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
