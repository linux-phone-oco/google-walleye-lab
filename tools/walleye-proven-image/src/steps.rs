//! The plan of the steps a device declares (osfact pack's install-steps.toml) and its dry run: what is written
//! is the spare slot's system and boot and nothing else.
//!
//! Nothing here judges a command or a word: a plan passes only when, but for its two images, it IS the plan
//! the lab reviewed, and a dry run only when it IS, line for line, the reviewed dry run with that plan's
//! images in it. Whatever else a plan or a dry run says - another partition, a typed slot, an erase, a mark
//! of success, a command in another place - is a difference, and a difference is refused.

use toml::{Table, Value};

/// The reviewed plan without its `[[install.image]]` rows. Source: what osfact 0.40.0's pack wrote from this
/// lab's device.toml, research/walleye-bootimage/2026-12-12-install-steps-plan/install-steps.toml: rootfs to
/// system_{other} by Android's dd, boot to boot_{other} by fastboot, {other} made active, and the way back.
/// It repeats device.toml's steps on purpose: a declaration that changes is reviewed here before a plan of
/// it passes.
const REVIEWED_PLAN: &str = include_str!("steps-plan-reviewed.toml");

/// The reviewed dry run, the images' files and sums as `<<NAME.file>>` and `<<NAME.sha256>>`. Source:
/// dry-run.txt of the same folder, what `osfact install now --plan ... --dry-run` printed of that plan.
const REVIEWED_DRY_RUN: &str = include_str!("steps-dry-run-reviewed.txt");

/// The images a steps plan carries, in the order the reviewed plan has them.
const IMAGES: [&str; 2] = ["rootfs", "boot"];

fn install<'a>(of: &'a Table, file: &str) -> Result<&'a Table, String> {
    of.get("install")
        .and_then(Value::as_table)
        .ok_or(format!("{file} has no [install]"))
}

/// One image of the plan: its file and its sha256.
pub struct Image {
    pub file: String,
    pub sha256: String,
}

/// The plan's images: exactly `rootfs` and `boot`, once each, each a name, a file and a sha256 of 64
/// lowercase hex digits - and no other key.
pub fn images(plan: &Table) -> Result<[Image; 2], String> {
    let rows = install(plan, "the plan")?
        .get("image")
        .and_then(Value::as_array)
        .ok_or("the plan has no [[install.image]]")?;
    let names: Vec<Option<&str>> = rows
        .iter()
        .map(|r| r.get("name").and_then(Value::as_str))
        .collect();
    if names != IMAGES.map(Some) {
        return Err(format!(
            "the plan's images are {names:?}, not {IMAGES:?} once each"
        ));
    }
    let image = |row: &Value| {
        let row = row.as_table().ok_or("an image of the plan is no table")?;
        if row.len() != 3 {
            return Err(
                "an image of the plan has other keys than name, file and sha256".to_string(),
            );
        }
        let text = |key: &str| {
            row.get(key)
                .and_then(Value::as_str)
                .ok_or(format!("an image of the plan has no text `{key}`"))
        };
        let (file, sha256) = (text("file")?, text("sha256")?);
        let hex = |c: char| c.is_ascii_digit() || ('a'..='f').contains(&c);
        if sha256.len() != 64 || !sha256.chars().all(hex) {
            return Err(format!(
                "the plan's sha256 `{sha256}` is not 64 lowercase hex digits"
            ));
        }
        if !file.starts_with('/')
            || file
                .chars()
                .any(|c| c.is_whitespace() || "`;&|$<>".contains(c))
        {
            return Err(format!(
                "the plan's image file `{file}` is not one plain absolute path"
            ));
        }
        Ok(Image {
            file: file.to_string(),
            sha256: sha256.to_string(),
        })
    };
    Ok([image(&rows[0])?, image(&rows[1])?])
}

/// But for its images, the plan is the reviewed one: every key and value of it, and nothing beside [install].
pub fn plan_is_the_reviewed_one(plan: &Table) -> Result<String, String> {
    if let Some(other) = plan.keys().find(|k| k.as_str() != "install") {
        return Err(format!("the plan has `{other}` beside [install]"));
    }
    images(plan)?;
    let reviewed: Table = REVIEWED_PLAN.parse().expect("the reviewed plan is TOML");
    let reviewed = install(&reviewed, "the reviewed plan")?;
    let mut rest = install(plan, "the plan")?.clone();
    rest.remove("image");
    let differs = |key: &&String| rest.get(*key) != reviewed.get(*key);
    if let Some(key) = rest.keys().chain(reviewed.keys()).find(differs) {
        return Err(format!(
            "the plan's [install] `{key}` is not the reviewed plan's: what it writes or runs there is not known to be the spare slot's system and boot"
        ));
    }
    Ok("but for its images the plan is the reviewed one: rootfs to system_{other}, boot to boot_{other}, {other} made active, the way back by fastboot reboot".to_string())
}

/// The plan carries what the device declares: its [install.android], its [install.from_android] and its
/// [[install.step]] rows, so a plan packed from another declaration is refused.
pub fn plan_is_the_declarations(plan: &Table, manifest: &Table) -> Result<String, String> {
    let (packed, declared) = (
        install(plan, "the plan")?,
        install(manifest, "device.toml")?,
    );
    if declared.get("android").is_none() {
        return Err(
            "device.toml has no [install.android]: osfact pack makes no steps plan".to_string(),
        );
    }
    for (in_plan, in_manifest) in [
        ("android", "android"),
        ("from_android", "from_android"),
        ("slot_step", "step"),
    ] {
        if packed.get(in_plan) != declared.get(in_manifest) {
            return Err(format!(
                "the plan's [install] `{in_plan}` is not device.toml's [install] `{in_manifest}`"
            ));
        }
    }
    Ok(
        "the plan's [install.android], [install.from_android] and steps are device.toml's"
            .to_string(),
    )
}

/// The dry run is, line for line, the reviewed one with this plan's images in it.
pub fn dry_run_is_the_plans(plan: &Table, dry_run: &str) -> Result<String, String> {
    let images = images(plan)?;
    let mut want = REVIEWED_DRY_RUN.to_string();
    for (name, image) in IMAGES.iter().zip(&images) {
        want = want
            .replace(&format!("<<{name}.file>>"), &image.file)
            .replace(&format!("<<{name}.sha256>>"), &image.sha256);
    }
    let (want, have): (Vec<&str>, Vec<&str>) = (want.lines().collect(), dry_run.lines().collect());
    if let Some(at) = (0..want.len().max(have.len())).find(|&i| want.get(i) != have.get(i)) {
        let line: String = have
            .get(at)
            .unwrap_or(&"(no line)")
            .chars()
            .take(90)
            .collect();
        return Err(format!(
            "the dry run's line {} is not the reviewed dry run's: `{line}`",
            at + 1
        ));
    }
    Ok(format!(
        "the dry run is the reviewed one's {} lines with the plan's images: the slot read two ways before a write, each write read back, the slot set back before the restart",
        want.len()
    ))
}
