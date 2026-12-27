//! The plan of the steps a device declares (install-steps.toml, `image-install plan`'s over osfact's pack) and its dry run: what is written
//! is the spare slot's system and boot and nothing else.
//!
//! Nothing here judges a command or a word: a plan passes only when, but for its two images, it IS the plan
//! the lab reviewed, and a dry run only when it IS, line for line, the reviewed dry run with that plan's
//! images in it. Whatever else a plan or a dry run says - another partition, a typed slot, an erase, a mark
//! of success, a command in another place - is a difference, and a difference is refused.

use toml::{Table, Value};

/// The reviewed plan without its `[[install.image]]` rows: UFS step 2 whole. Source: what osfact's
/// pack wrote, when it still planned (`image-install plan` writes the same bytes), from this lab's device.toml for proven-4-lease,
/// research/walleye-bootimage/2026-12-13-step-2-plan/install-steps.toml: rootfs to system_{other} by
/// Android's dd, boot to boot_{other} by fastboot, {other} made active, the device started from it under the
/// lease, the root on system_{other} entered read-only under a tmpfs overlay, and the way back through the
/// bootloader. It repeats device.toml's tables on purpose: a declaration that changes is reviewed here
/// before a plan of it passes.
const REVIEWED_PLAN: &str = include_str!("steps-plan-reviewed.toml");

/// The reviewed dry run, the images' files and sums as `<<NAME.file>>` and `<<NAME.sha256>>` and the lease's
/// hard limit as `<<lease.hard_limit>>`: the one place an image's dry run differs where its reviewed plan does.
/// Source: research/walleye-bootimage/2026-12-24-step-2-dry-run-on-image-install/dry-run.txt, what the pinned
/// image-install 0.1.0's `run now --plan ... --dry-run` printed of that plan.
/// Line 9: the bootloader is asked the activated slot's tries after the activation's read back, said and never
/// judged (lab-tools #811).
/// Line 13: after the lease of a start that hands over, image-install says whether the started image is asked
/// which slot it started from (lab-tools tag image-install-v0.1.0, image-install/src/slot_start.rs
/// `started_slot_said`; osfact's own `install now` said the same). It is asked only where `[install.connection]` declares
/// `started_slot`, a shell line the started image answers with `_a` or `_b` (install.rs `Connection`);
/// device.toml declares none, so it is not known: a bootloader that fell back to the other slot would have the
/// root entered on the partition written while the old slot's image runs, and nothing here sees it.
/// Before it: 2026-12-20-step-2-on-the-pin/dry-run.txt (osfact, without line 13),
/// 2026-12-13-switch-root-foreground/dry-run.txt, the hand-over line in the foreground (`switch_root ROOT
/// COMMAND`, its status and words read by the plan), and run 38's in the older folder, which sent that line to
/// the background.
const REVIEWED_DRY_RUN: &str = include_str!("steps-dry-run-reviewed.txt");

/// How the reviewed dry run's line of the host's lease begins: a plan with no lease has no such line.
const THE_LEASE_LINE: &str = "the lease ";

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
        let plain = |c: char| c.is_ascii_alphanumeric() || "._/+-".contains(c);
        if !file.starts_with('/')
            || !file.chars().all(plain)
            || file.contains("..")
            || file.contains("//")
            || file.ends_with('/')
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
/// An image whose lease lasts longer than the reviewed plan's says its `hard_limit` (its row's
/// `steps_hard_limit`): that one value is then the reviewed one for it.
pub fn plan_is_the_reviewed_one(plan: &Table, hard_limit: Option<i64>) -> Result<String, String> {
    let mut reviewed = reviewed_plan();
    if let Some(hard_limit) = hard_limit {
        reviewed["install"]["lease"]["hard_limit"] = Value::Integer(hard_limit);
    }
    differs_only_in_images(plan, &reviewed)
}

/// The same for an image whose root writes its own lease (its row's `steps_lease = "root"`): the reviewed plan
/// without the lease the host keeps, which is then the one thing the plan may not carry.
pub fn plan_without_a_lease_is_the_reviewed_one(plan: &Table) -> Result<String, String> {
    let mut reviewed = reviewed_plan();
    if let Some(Value::Table(install)) = reviewed.get_mut("install") {
        install.remove("lease");
    }
    differs_only_in_images(plan, &reviewed)
}

/// The reading of an image's plan by what its row says of the lease: the host's (nothing said, with `hard_limit`
/// where the row says one) or the root's own (`steps_lease = "root"`, with no hard limit, and only for a root
/// whose composition, as packed, holds the part that writes it, health/up).
pub fn plan_is_the_reviewed_one_for(
    plan: &Table,
    steps_lease: Option<&str>,
    hard_limit: Option<i64>,
    composition: Option<&str>,
) -> Result<String, String> {
    match (steps_lease, hard_limit) {
        (None, hard_limit) => plan_is_the_reviewed_one(plan, hard_limit),
        (Some("root"), None) => {
            let written = composition.is_some_and(|c| {
                c.lines()
                    .any(|l| l.split_whitespace().take(2).eq(["part", "health/up"]))
            });
            if !written {
                return Err(
                    "steps_lease = \"root\", but the root's composition_as_packed holds no part health/up, which writes it"
                        .into(),
                );
            }
            plan_without_a_lease_is_the_reviewed_one(plan)
        }
        (Some(word), _) => Err(format!(
            "steps_lease = \"{word}\": the one word is \"root\", and it stands with no steps_hard_limit"
        )),
    }
}

fn reviewed_plan() -> Table {
    REVIEWED_PLAN.parse().expect("the reviewed plan is TOML")
}

fn differs_only_in_images(plan: &Table, reviewed: &Table) -> Result<String, String> {
    if let Some(other) = plan.keys().find(|k| k.as_str() != "install") {
        return Err(format!("the plan has `{other}` beside [install]"));
    }
    images(plan)?;
    let reviewed = install(reviewed, "the reviewed plan")?;
    let mut rest = install(plan, "the plan")?.clone();
    rest.remove("image");
    let differs = |key: &&String| rest.get(*key) != reviewed.get(*key);
    if let Some(key) = rest.keys().chain(reviewed.keys()).find(differs) {
        return Err(format!(
            "the plan's [install] `{key}` is not the reviewed plan's: what it writes or runs there is not known to be the spare slot's system and boot"
        ));
    }
    Ok("but for its images the plan is the reviewed one: rootfs to system_{other}, boot to boot_{other}, {other} made active and started from {other}, its root entered read-only under a tmpfs overlay, the way back through the bootloader by the lab's reboot tool".to_string())
}

/// The declared `[[install.step]]` rows as this plan carries them: each row whole but for `also_left_to_itself`, the start step's word for the device's second install - image-install
/// makes that one a plan of its own (install-steps-left-to-itself.toml) and writes the word into neither (docs decision 2026-12-20-osfact-a-device-s-second-install-its-start-left;
/// held here against the plan made from this lab's device.toml, tests/steps.rs). Anything that is not a list of tables is given back as it is, and so differs from a plan's.
fn steps_of_this_plan(declared: Option<&Value>) -> Option<Value> {
    let Some(Value::Array(rows)) = declared else {
        return declared.cloned();
    };
    let rows = rows.iter().cloned().map(|mut row| {
        if let Value::Table(step) = &mut row {
            step.remove("also_left_to_itself");
        }
        row
    });
    Some(Value::Array(rows.collect()))
}

/// The plan carries what the device declares for the image `name`: the tables image-install copies whole, the
/// [[install.step]] rows, that image's lease and the way back's tool, so a plan made from another
/// declaration, or for another image, is refused.
pub fn plan_is_the_declarations(
    plan: &Table,
    manifest: &Table,
    name: &str,
) -> Result<String, String> {
    let (packed, declared) = (
        install(plan, "the plan")?,
        install(manifest, "device.toml")?,
    );
    if declared.get("android").is_none() {
        return Err(
            "device.toml has no [install.android]: image-install makes no steps plan".to_string(),
        );
    }
    for (in_plan, in_manifest) in [
        ("android", "android"),
        ("from_android", "from_android"),
        ("connection", "connection"),
        ("root_connection", "root_connection"),
        ("partition_root", "partition_root"),
    ] {
        if packed.get(in_plan) != declared.get(in_manifest) {
            return Err(format!(
                "the plan's [install] `{in_plan}` is not device.toml's [install] `{in_manifest}`"
            ));
        }
    }
    if packed.get("slot_step") != steps_of_this_plan(declared.get("step")).as_ref() {
        return Err(
            "the plan's [install] `slot_step` is not device.toml's [install] `step`".to_string(),
        );
    }
    let within = |of: &'_ Table, table: &str, key: &str| -> Option<Value> {
        of.get(table)?.as_table()?.get(key).cloned()
    };
    if packed.get("lease") != within(declared, "lease", name).as_ref() {
        return Err(format!(
            "the plan's [install.lease] is not device.toml's [install.lease.{name}]"
        ));
    }
    if within(packed, "way_back", "to_bootloader") != within(declared, "way_back", "to_bootloader")
    {
        return Err("the plan's [install.way_back.to_bootloader] is not device.toml's".to_string());
    }
    Ok(format!(
        "the plan's tables, steps, lease and way back tool are device.toml's for {name}"
    ))
}

/// The tool the way back sends to the root is the lab's declared reboot tool: its sha256 is
/// [images.walleye-reboot]'s and its file that image's path under the images folder. A plan without the
/// tool has no start step to come back from, which [`plan_is_the_reviewed_one`] decides.
pub fn way_back_tool_is_the_declared(plan: &Table, manifest: &Table) -> Result<String, String> {
    const TOOL: &str = "walleye-reboot";
    let text = |of: Option<&Value>, key: &str| -> Option<String> {
        Some(of?.as_table()?.get(key)?.as_str()?.to_string())
    };
    let sent = install(plan, "the plan")?
        .get("way_back")
        .and_then(|w| w.get("to_bootloader"));
    let declared = manifest.get("images").and_then(|i| i.get(TOOL));
    let (Some(file), Some(sum)) = (text(sent, "file"), text(sent, "sha256")) else {
        return Err("the plan's way back names no tool to reach the bootloader".to_string());
    };
    let (Some(path), Some(want)) = (text(declared, "path"), text(declared, "sha256")) else {
        return Err(format!(
            "device.toml has no [images.{TOOL}] with a path and a sha256"
        ));
    };
    if sum != want {
        return Err(format!(
            "the way back's tool has the sha256 {sum}, not [images.{TOOL}]'s"
        ));
    }
    if !file.ends_with(&format!("/{path}")) {
        return Err(format!(
            "the way back's tool `{file}` is not [images.{TOOL}]'s file {path}"
        ));
    }
    Ok(format!(
        "the way back's tool is [images.{TOOL}] by path and sha256"
    ))
}

/// The tool the plan's way back sends to the root, as a file and its sha256.
pub fn way_back_tool(plan: &Table) -> Option<Image> {
    let tool = plan.get("install")?.get("way_back")?.get("to_bootloader")?;
    Some(Image {
        file: tool.get("file")?.as_str()?.to_string(),
        sha256: tool.get("sha256")?.as_str()?.to_string(),
    })
}

/// The dry run is, line for line, the reviewed one with this plan's images and its lease's hard limit in it; a
/// plan with no lease is the reviewed one without the lease's line.
pub fn dry_run_is_the_plans(plan: &Table, dry_run: &str) -> Result<String, String> {
    let images = images(plan)?;
    let mut want = match install(plan, "the plan")?.get("lease") {
        Some(lease) => {
            let hard_limit = lease
                .get("hard_limit")
                .and_then(Value::as_integer)
                .ok_or("the plan's [install.lease] has no hard_limit")?;
            REVIEWED_DRY_RUN.replace("<<lease.hard_limit>>", &hard_limit.to_string())
        }
        None => REVIEWED_DRY_RUN
            .split_inclusive('\n')
            .filter(|line| !line.starts_with(THE_LEASE_LINE))
            .collect(),
    };
    let lines = want.lines().count();
    for (name, image) in IMAGES.iter().zip(&images) {
        want = want
            .replace(&format!("<<{name}.file>>"), &image.file)
            .replace(&format!("<<{name}.sha256>>"), &image.sha256);
    }
    // split, not lines(): a carriage return or a missing last newline is a difference too
    let (want, have): (Vec<&str>, Vec<&str>) =
        (want.split('\n').collect(), dry_run.split('\n').collect());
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
        "the dry run is the reviewed one's {lines} lines with the plan's images: the slot read two ways before a write, each write read back, the slot set back before the restart"
    ))
}
