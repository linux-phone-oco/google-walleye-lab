//! The plan of the steps a device declares (install-steps.toml, `image-install plan`'s) and its dry run: what is written
//! is the spare slot's system and boot and nothing else, the spare being slot a and slot b kept. Two plans are read
//! here: the declared steps' (with its start) and the first write's (the two writes alone).
//!
//! Nothing here judges a command or a word: a plan passes only when, but for its two images and the name of the
//! declaration it was made from, it IS the plan the lab reviewed, and a dry run only when it IS, line for line, the
//! reviewed dry run with that plan's images in it. Whatever else a plan or a dry run says - another partition, a
//! typed slot, an erase, a mark of success, a command in another place - is a difference, and a difference is refused.

use toml::{Table, Value};

/// The reviewed plan without its `[[install.image]]` rows and its `[install.declaration]`: UFS step 2 whole. Source:
/// what image-install 0.9.0's `plan now` wrote of this lab's device.toml for proven-4-lease,
/// research/walleye-bootimage/2026-12-29-image-install-090/install-steps.toml: rootfs to system_{other} by
/// Android's dd, boot to boot_{other} by fastboot, {other} made active, the device started from it under the
/// lease, the root on system_{other} entered read-only under a tmpfs overlay, and the way back through the
/// bootloader, with slot a the plan's target and slot b kept, and the battery asked of the bootloader and held to
/// its floor. It repeats device.toml's tables on purpose: a declaration that changes is reviewed here before a plan
/// of it passes.
const REVIEWED_PLAN: &str = include_str!("steps-plan-reviewed.toml");

/// The reviewed dry run, the images' files and sums as `<<NAME.file>>` and `<<NAME.sha256>>`, the lease's hard
/// limit as `<<lease.hard_limit>>` and the declaration's file as `<<declaration.path>>`: the one place an image's
/// dry run differs where its reviewed plan does.
/// Source: research/walleye-bootimage/2026-12-29-image-install-090/dry-run.txt, what the pinned image-install
/// 0.9.0's `run now --plan ... --dry-run` printed of that plan, 0.8.0's, and 0.7.0's but for line 2 (research
/// walleye-slot-rules-dry-run says each line that 0.1.0's did not have).
/// Line 1: the phone's way to fastboot; Android's probe is given 5 s, as said from 0.7.0 on.
/// Line 2: the bootloader is asked the battery at each arrival, and under 3700 mV, or with no number, nothing more
/// is written and the way back is taken.
/// Line 3: the plan's target is slot a and slot b is kept, each a refusal before a write.
/// Line 4, and lines 5 and 7: each image is held to its partition's size, as the device says it, before its write.
/// Line 5: the write by Android's dd, as the first write's line 5 below.
/// Line 11: the bootloader is asked the activated slot's tries after the activation's read back, said and never
/// judged (lab-tools #811).
/// Line 15: after the lease of a start that hands over, image-install says whether the started image is asked
/// which slot it started from. It is asked only where `[install.connection]` declares `started_slot`, a shell line
/// the started image answers with `_a` or `_b`; device.toml declares none, so it is not known: a bootloader that
/// fell back to the other slot would have the root entered on the partition written while the old slot's image
/// runs, and nothing here sees it.
/// Line 18: the partition is set read-only and mounted without its journal replayed.
/// Line 30: the declaration still reads as when the plan was made; a changed one is another line, refused here.
/// The dry runs of releases before the slot rules are refused from line 2 on (the research folders of
/// 2026-12-24-step-2-dry-run-on-image-install, 2026-12-20-step-2-on-the-pin and 2026-12-13-switch-root-foreground).
const REVIEWED_DRY_RUN: &str = include_str!("steps-dry-run-reviewed.txt");

/// The first write's reviewed plan: walleye's root and the boot image that enters it by itself, written to the spare
/// slot, {other}, with slot a the target and slot b kept, and nothing made active and nothing started. Source, whole
/// and as captured: what image-install 0.9.0's `plan now` wrote of the plan-device.toml
/// `walleye-debian-root --self-start` makes of this lab's device.toml and of the kept set
/// debian-root/self-start/f6860ef2c2fa (research/walleye-bootimage/2026-12-29-image-install-090/
/// write-install-steps.toml). That set is proven/8's; the pack that will run is made anew, so its `[[install.image]]`
/// rows and its `[install.declaration]` are no part of what is compared.
const REVIEWED_WRITE_PLAN: &str = include_str!("write-plan-reviewed.toml");

/// The first write's reviewed dry run, the images' files and sums as `<<NAME.file>>` and `<<NAME.sha256>>` and the
/// declaration's file as `<<declaration.path>>`. Source: research/walleye-bootimage/2026-12-29-image-install-090/
/// write-dry-run.txt, what the pinned image-install 0.9.0's `run now --plan ... --dry-run` printed of the plan above
/// (0.8.0's, and 0.7.0's but for line 2; research walleye-write-pack-050 for what 0.5.0 changed). What each line does and what it
/// writes on the phone:
/// 1. a phone in Android is restarted into its bootloader and waited for, one already there is left. Writes nothing.
/// 2. each time the run comes to the bootloader, its `battery-voltage` is asked first: under 3700 mV, or with no
///    number in the answer, nothing more is written and the way back is taken. Writes nothing.
/// 3. the slot it runs from is read in the bootloader and in Android, which must agree; {other} is the other one,
///    and the run is refused where the phone runs from slot a, the target, or where {other} would be b, the kept
///    slot. So {other} is a and the phone runs from b. Writes nothing.
/// 4. each image is held to its partition's size before the first write. Writes nothing.
/// 5. as root in Android: the size of system_{other} is read; the root image is pushed to /data/local/tmp/rootfs.img
///    (a staged copy, written to userdata; `adb push` held to [install.android] write_wait), and one root script sums
///    the staged copy, writes it by dd to system_{other} 16 MiB at a time, each piece synced, and sums what the
///    partition then holds. Writes the staged copy and system_{other}: what system_{other} held is gone. The script
///    has no total: it says each piece it has done and is given up once it finishes no further one for
///    [install.android] stall_wait, 60 s where not said (0.4.1: one dd, the whole script within write_wait). A script
///    given up may leave system_{other} untouched, partly written, or written and not verified; slot b and Android
///    are untouched.
/// 6. system_{other} is read back over the image's length and its sha256 compared (by line 5's script); the staged
///    copy is removed. Writes nothing but that removal.
/// 7. in the bootloader: the size of boot_{other} is read, then `fastboot flash boot_{other}` (held to write_wait).
///    Writes boot_{other}: what it held is gone.
/// 8. the phone is restarted to Android (no slot was made active) and boot_{other} is read back as root, in pieces
///    under stall_wait as line 5's, and its sha256 compared. Writes nothing.
/// 9. nothing follows the last step: no slot is made active, nothing is started and nothing is marked, so the next
///    start is still from the slot it ran from, b.
/// 10. and 11. the way back, run where a step fails: `fastboot reboot`, then adb waited for. It writes nothing and
///     takes nothing back: what was written stays.
/// 12. the plan-device.toml the plan was made from still reads as it did; a changed one refuses the run. Writes
///     nothing.
///
/// No line erases, formats, unlocks, names a partition but system_{other} and boot_{other} to write, or sends
/// set_active.
const REVIEWED_WRITE_DRY_RUN: &str = include_str!("write-dry-run-reviewed.txt");

/// The file the first write's plan is held to: the pack's own, as `walleye-debian-root --self-start` names it.
pub const WRITE_DECLARATION: &str = "plan-device.toml";

/// The file a plan of the declared steps is held to.
pub const STEPS_DECLARATION: &str = "device.toml";

/// How the reviewed dry run's line of the host's lease begins: a plan with no lease has no such line.
const THE_LEASE_LINE: &str = "the lease ";

fn is_sum(text: &str) -> bool {
    text.len() == 64
        && text
            .chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
}

/// One absolute path with nothing a line of a dry run could read as more than a path.
fn is_plain_path(path: &str) -> bool {
    let plain = |c: char| c.is_ascii_alphanumeric() || "._/+-".contains(c);
    path.starts_with('/')
        && path.chars().all(plain)
        && !path.contains("..")
        && !path.contains("//")
        && !path.ends_with('/')
}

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
        if !is_sum(sha256) {
            return Err(format!(
                "the plan's sha256 `{sha256}` is not 64 lowercase hex digits"
            ));
        }
        if !is_plain_path(file) {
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
    the_reviewed_steps(plan, &reviewed)
}

/// The same for an image whose root writes its own lease (its row's `steps_lease = "root"`): the reviewed plan
/// without the lease the host keeps, which is then the one thing the plan may not carry.
pub fn plan_without_a_lease_is_the_reviewed_one(plan: &Table) -> Result<String, String> {
    let mut reviewed = reviewed_plan();
    if let Some(Value::Table(install)) = reviewed.get_mut("install") {
        install.remove("lease");
    }
    the_reviewed_steps(plan, &reviewed)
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

/// But for its images and the file it is held to, `plan` is `reviewed`: every key and value of it, and nothing beside
/// [install]; the file it is held to is named `declaration`.
fn differs_only_in_images(plan: &Table, reviewed: &Table, declaration: &str) -> Result<(), String> {
    if let Some(other) = plan.keys().find(|k| k.as_str() != "install") {
        return Err(format!("the plan has `{other}` beside [install]"));
    }
    images(plan)?;
    // the two plans' images and the files they are held to are each their own
    let beside_those = |of: &Table, who: &str| -> Result<Table, String> {
        let mut rest = install(of, who)?.clone();
        rest.remove("image");
        rest.remove("declaration");
        Ok(rest)
    };
    let reviewed = beside_those(reviewed, "the reviewed plan")?;
    let rest = beside_those(plan, "the plan")?;
    // a plan made before a rule of the pinned release is said as such, whatever else differs
    for (key, before) in [
        ("kept_slot", "image-install's slot rules"),
        ("target_slot", "image-install's slot rules"),
        ("battery", "the battery's floor"),
    ] {
        if reviewed.contains_key(key) && !rest.contains_key(key) {
            return Err(format!(
                "the plan's [install] names no `{key}`: it was made before {before}, and the pinned release runs it not; make it anew, in a new folder"
            ));
        }
    }
    let differs = |key: &&String| rest.get(*key) != reviewed.get(*key);
    if let Some(key) = rest.keys().chain(reviewed.keys()).find(differs) {
        return Err(format!(
            "the plan's [install] `{key}` is not the reviewed plan's: what it writes or runs there is not known to be the spare slot's system and boot"
        ));
    }
    declaration_path(plan, declaration)?;
    Ok(())
}

/// The declared steps' plan is `reviewed` but for its images; what that says of it.
fn the_reviewed_steps(plan: &Table, reviewed: &Table) -> Result<String, String> {
    differs_only_in_images(plan, reviewed, STEPS_DECLARATION)?;
    Ok("but for its images the plan is the reviewed one: rootfs to system_{other}, boot to boot_{other}, slot a its target and slot b kept, {other} made active and started from {other}, its root entered read-only under a tmpfs overlay, the way back through the bootloader by the lab's reboot tool".to_string())
}

/// The first write's plan is the reviewed one but for its images and the pack's own plan-device.toml it is held to:
/// the two writes, to the spare slot, and nothing made active or started.
pub fn write_plan_is_the_reviewed_one(plan: &Table) -> Result<String, String> {
    let reviewed = REVIEWED_WRITE_PLAN
        .parse()
        .expect("the reviewed write plan is TOML");
    differs_only_in_images(plan, &reviewed, WRITE_DECLARATION)?;
    Ok("but for its images the plan is the reviewed first write: rootfs to system_{other}, boot to boot_{other}, slot a its target and slot b kept, nothing made active or started".to_string())
}

/// The file the plan says it was made from: `[install.declaration]`, a file named `file` by one plain absolute path
/// and the sum of its values, which image-install holds the plan to at each run.
pub fn declaration_path<'a>(plan: &'a Table, file: &str) -> Result<&'a str, String> {
    let declaration = install(plan, "the plan")?
        .get("declaration")
        .and_then(Value::as_table)
        .ok_or(format!(
            "the plan has no [install.declaration]: it is held to no {file}"
        ))?;
    let text = |key: &str| declaration.get(key).and_then(Value::as_str);
    match (text("path"), text("values_sha256"), declaration.len()) {
        (Some(path), Some(sum), 2)
            if is_sum(sum) && is_plain_path(path) && path.ends_with(&format!("/{file}")) =>
        {
            Ok(path)
        }
        _ => Err(format!(
            "the plan's [install.declaration] is not a {file}'s plain absolute path and the sum of its values"
        )),
    }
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
    // the slot the plan writes is [install]'s word, the slot never written the promote procedure's
    let kept_slot = manifest
        .get("procedures")
        .and_then(|p| p.get("promote")?.get("kept_slot"));
    for (rule, said) in [
        ("target_slot", declared.get("target_slot")),
        ("kept_slot", kept_slot),
    ] {
        if said.is_none() || packed.get(rule) != said {
            return Err(format!(
                "the plan's [install] `{rule}` is not device.toml's: {rule} is not the slot declared there"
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
    // the battery's question is [install.battery]'s word, its floor [health]'s one
    let floor = manifest
        .get("health")
        .and_then(|h| h.get("battery_floor_mv"));
    let battery = declared
        .get("battery")
        .and_then(Value::as_table)
        .map(|battery| {
            let mut battery = battery.clone();
            if let Some(floor) = floor {
                battery.insert("floor_mv".into(), floor.clone());
            }
            Value::Table(battery)
        });
    if packed.get("battery") != battery.as_ref() {
        return Err(
            "the plan's [install.battery] is not device.toml's [install.battery] with [health] battery_floor_mv"
                .to_string(),
        );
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

/// The dry run is, line for line, the reviewed one with this plan's images, its lease's hard limit and its
/// declaration's file in it; a plan with no lease is the reviewed one without the lease's line.
pub fn dry_run_is_the_plans(plan: &Table, dry_run: &str) -> Result<String, String> {
    let want = match install(plan, "the plan")?.get("lease") {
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
    let lines = lines_are(want, plan, STEPS_DECLARATION, dry_run)?;
    Ok(format!(
        "the dry run is the reviewed one's {lines} lines with the plan's images: the slot read two ways before a write, each write read back, the slot set back before the restart"
    ))
}

/// The first write's dry run is, line for line, the reviewed one with this pack's files, sums and declaration in it.
pub fn write_dry_run_is_the_plans(plan: &Table, dry_run: &str) -> Result<String, String> {
    let want = REVIEWED_WRITE_DRY_RUN.to_string();
    let lines = lines_are(want, plan, WRITE_DECLARATION, dry_run)?;
    Ok(format!(
        "the dry run is the reviewed first write's {lines} lines with the plan's images: the slot read two ways before a write, system_{{other}} and boot_{{other}} written and read back, nothing made active, started or marked"
    ))
}

/// `dry_run` is `want`, the reviewed text, with the plan's images and its declaration's file in it; how many lines
/// that is.
fn lines_are(
    mut want: String,
    plan: &Table,
    declaration: &str,
    dry_run: &str,
) -> Result<usize, String> {
    let images = images(plan)?;
    let declaration = declaration_path(plan, declaration)?;
    let lines = want.lines().count();
    want = want.replace("<<declaration.path>>", declaration);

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
    Ok(lines)
}
