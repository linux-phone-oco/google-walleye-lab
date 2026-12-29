//! The slot fall-back (item walleye-step-2-fallback-by-retry-count; the stage go walleye-ufs-on-the-base-stage-go, bound (e): every boot falls back by itself):
//! a boot from the spare slot that is left to fail returns to Android by the bootloader's retry count, with nothing sent by the host.
//!
//! The run is the device's second install, as `image-install plan` makes it from device.toml's own steps over osfact's pack (the start step's `also_left_to_itself = true`: install-steps-left-to-itself.toml beside step 2's
//! install-steps.toml, one plan run, one declaration; item walleye-slot-fallback-takes-the-hand-over-false-plan). The plan is taken as made, never made here ([`plan_leaves_the_start_to_itself`]
//! only reads it): image-install writes the same two images to the slot Android is not on, makes that slot active, says the tries the bootloader gives it, starts it, waits for the image to
//! answer and STAYS - no lease is written, no root is entered, no way back is run. The image (proven-4-lease) ends its boot by itself at its `self_reboot_window`
//! when no lease is ahead (device.toml [images.proven-4-lease]); the bootloader then finds the slot's tries spent and starts Android's slot. The host only looks
//! ([`wait_for_android`], through tests/host/phone-state.sh) until Android answers or the bound ([`bound`]) is over, then reads the slots' flags and judges them ([`the_count_did_it`]).
//!
//! Where each judged value comes from:
//!  - the tries a slot gets from `set_active`: what image-install said in this run after the activation's read back ([`tries_said`]; the line's form is lab-tools' image-install/src/slot.rs at the pinned release,
//!    `flags_said`, held by its image-install/tests/install_slot_flags.rs), 1 on this phone when run 9 read it (fixtures/stage2-run9-slots-after-switch.txt: `slot-retry-count:a:1`), not the 7 of
//!    Qualcomm's source (research walleye-stage2-forced-way-back-argument-finding). NOT KNOWN YET: that line in a phone's own run - none was made on this release; a run that does not say
//!    the count stops at that step, and the way back waits for the phone's own fall-back;
//!  - the flags a fall-back leaves (the slot left unbootable, retry count 0, not successful; Android's slot current, successful, bootable): research
//!    walleye-stage2-run4-stops-at-step-21-no-ssh-from-slot-a, and research/walleye-bootimage/2026-11-23/rehearsal-6-slots-before.txt, the text the phone printed in that state;
//!  - the flags before (run 38 left slot a at retry count 0, not unbootable, not successful): research/walleye-bootimage/2026-12-13-proven-4-lease-run-38-step-2/slots-after.txt;
//!  - the plan and its dry run: research/walleye-bootimage/2026-12-29-image-install-080 (what the pinned image-install's `plan now` wrote and its dry run printed; osfact's pack wrote and printed an
//!    earlier text before the slot rules, research/walleye-bootimage/2026-12-20-slot-fallback-left-to-itself); the dry run reviewed: fixtures/slot-fallback-dry-run-reviewed.txt;
//!  - that this image's own end at its window is a boot the bootloader counts as failed: run 39 (research slot-fallback-run-39), on the plan this file made before osfact packed one.

use crate::android::Android;
use crate::flash_boot::{android_slot_is_a_safe_way_back, flags_of, set_active_args};
use crate::host;
use crate::lab::Lab;
use crate::settings::Settings;
use std::process::Command;
use std::rc::Rc;
use std::time::{Duration, Instant};
use toml::Value;

type Done = Result<(), String>;

/// The plan the run takes, a copy of the packed one, kept in the run's folder.
pub const PLAN_FILE: &str = "install-steps-left-to-itself.toml";
/// The tries the bootloader gave the started slot, as image-install said them in this run.
const TRIES_FILE: &str = "tries.txt";
const DRY_RUN_FILE: &str = "dry-run.txt";
const ANDROID_SLOT_FILE: &str = "android-slot.txt";
const BEFORE_FILE: &str = "slots-before.txt";
const AFTER_FILE: &str = "slots-after.txt";
const INSTALL_LOG_FILE: &str = "install.log.txt";
const WAIT_FILE: &str = "fallback-wait.txt";
const BACK_FILE: &str = "android-back.txt";
const VERDICT_FILE: &str = "verdict.txt";
const WAY_BACK_FILE: &str = "slots-way-back.txt";

/// The tables of step 2's plan that are its hand-over: the lease the host keeps, the root's own connection and the root on the partition.
const HAND_OVER: [&str; 3] = ["lease", "root_connection", "partition_root"];

/// The dry run the pinned image-install 0.8.0 printed of the plan it made for the start left to itself (research walleye-install-battery, material
/// research/walleye-bootimage/2026-12-29-image-install-080, its dry-run-left-to-itself.txt), the images' files and sums as `<<NAME.file>>` and `<<NAME.sha256>>` and the declaration's file as
/// `<<declaration.path>>`. Line 2: the battery's voltage is asked in fastboot before anything else, and under the floor nothing is written. Line 3: the plan's target is slot a and slot b
/// is kept, each a refusal before a write. Line 11: after the activation's read back image-install asks the bootloader the activated slot's three flags (`getvar slot-retry-count`,
/// `slot-unbootable`, `slot-successful`), says them and never judges them - reads only, before the start. Lines 12, 14 and 15 say the start hands nothing over.
const REVIEWED_DRY_RUN: &str = include_str!("../fixtures/slot-fallback-dry-run-reviewed.txt");

/// Seconds between two looks at the phone while it is left alone (a look itself takes up to about 25 s: tests/host/phone-state.sh).
const LOOK_EVERY: Duration = Duration::from_secs(5);

/// The most tries an A/B bootloader gives a slot at `set_active`: the 7 of Qualcomm's source (research walleye-stage2-forced-way-back-argument-finding; this phone printed 1).
/// A count image-install says above it is not taken as a count, and a way back that does not know this run's count waits as long as this many tries could last.
const MOST_TRIES: u64 = 7;

// ---------------------------------------------------------------------------------------------------------------------
// the plan
// ---------------------------------------------------------------------------------------------------------------------

/// The plan is the one `image-install plan` makes for a start left to itself: its last slot step starts `{other}` and says `hand_over = false`, it carries none of a hand-over's tables (no lease,
/// no root to enter, no tool for a host way back), and it asks for no way back after its last step (no `after`, or `after = "stay"`). Step 2's own plan, which
/// hands over, and a plan with the hand-over cut out by hand (what this file made before a tool made one: its start does not say it hands nothing over) are refused, each by
/// name; the plan is read, never changed.
pub fn plan_leaves_the_start_to_itself(plan: &str) -> Done {
    let plan: toml::Table = plan
        .parse()
        .map_err(|e| format!("the plan is not TOML: {e}"))?;
    let install = plan
        .get("install")
        .and_then(Value::as_table)
        .ok_or("the plan has no [install]")?;
    let start = install
        .get("slot_step")
        .and_then(Value::as_array)
        .and_then(|steps| steps.last())
        .filter(|last| last.get("start").and_then(Value::as_str) == Some("{other}"))
        .ok_or("the plan's last slot step is not `start = \"{other}\"`: it starts nothing that could fall back, nothing is done")?;
    if start.get("hand_over").and_then(Value::as_bool) != Some(false) {
        return Err("the plan's start does not say `hand_over = false`: it is not the plan image-install makes for a start left to itself (install-steps-left-to-itself.toml), nothing is done".into());
    }
    let to_bootloader = install
        .get("way_back")
        .and_then(|back| back.get("to_bootloader"))
        .map(|_| "way_back.to_bootloader");
    if let Some(table) = HAND_OVER
        .into_iter()
        .find(|table| install.contains_key(*table))
        .or(to_bootloader)
    {
        return Err(format!("the plan has [install.{table}], a hand-over's table, beside a start left to itself: nothing is done"));
    }
    // image-install writes no `after` into this plan: what a run of it does after its last step is image-install's to say, and the reviewed dry run holds its line (`after = "stay"`)
    match install.get("after").map(Value::as_str) {
        None | Some(Some("stay")) => Ok(()),
        Some(_) => Err("the plan's `after` is not \"stay\": a way back would be sent to an image left to itself, nothing is done".into()),
    }
}

/// The tries the bootloader gave slot `other` at its `set_active`, as image-install said them in `said`, what it printed of the run: its line `slot OTHER after set_active: retry count N,
/// unbootable .., successful ..` (lab-tools' image-install/src/slot.rs `flags_said` at the pinned release, quoted in research slot-fallback-left-to-itself: asked of the bootloader once the activation was read back, said and never judged there).
/// A run that does not say the line, a count image-install says is not known, a count of 0 (no try: the slot would not be started) and one above [`MOST_TRIES`] are errors: the wait is
/// bounded by no guess.
pub fn tries_said(said: &str, other: &str) -> Result<u64, String> {
    let line = format!("slot {other} after set_active: ");
    let flags = said
        .lines()
        .find_map(|l| l.split_once(line.as_str()).map(|(_, flags)| flags))
        .ok_or(format!("image-install did not say `{line}...`: the tries the bootloader gave slot {other} are not known"))?;
    let count = flags
        .split(", ")
        .find_map(|flag| flag.strip_prefix("retry count "))
        .ok_or(format!(
            "image-install's line names no retry count: `{line}{flags}`"
        ))?;
    match count.trim().parse::<u64>() {
        Ok(tries) if (1..=MOST_TRIES).contains(&tries) => Ok(tries),
        _ => Err(format!("the bootloader's retry count of slot {other} after set_active is `{count}`, not a number of tries: the wait is bounded by no guess")),
    }
}

/// The name of the environment variable the plan says image-install reads the device's serial from (`[install] serial_env`, from device.toml's `[device] serial_env`).
fn serial_env_of(plan: &str) -> Result<String, String> {
    let plan: toml::Table = plan
        .parse()
        .map_err(|e| format!("the fall-back plan is not TOML: {e}"))?;
    plan.get("install")
        .and_then(|i| i.get("serial_env"))
        .and_then(Value::as_str)
        .filter(|name| !name.is_empty())
        .map(str::to_string)
        .ok_or_else(|| "the plan's [install] names no serial_env: image-install would be given no serial, nothing is done".into())
}

/// The file and the sha256 of the plan's image `name`.
fn image_of(plan: &toml::Table, name: &str) -> Result<(String, String), String> {
    let row = plan
        .get("install")
        .and_then(|i| i.get("image"))
        .and_then(Value::as_array)
        .and_then(|rows| {
            rows.iter()
                .find(|r| r.get("name").and_then(Value::as_str) == Some(name))
        })
        .ok_or(format!("the plan has no image `{name}`"))?;
    let text = |key: &str| {
        row.get(key)
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or(format!("the plan's image `{name}` has no `{key}`"))
    };
    Ok((text("file")?, text("sha256")?))
}

/// The device.toml the plan's [install.declaration] names.
fn declaration_of(plan: &toml::Table) -> Result<&str, String> {
    plan.get("install")
        .and_then(|i| i.get("declaration")?.get("path")?.as_str())
        .filter(|path| path.starts_with('/') && path.ends_with("/device.toml"))
        .ok_or_else(|| {
            "the plan names no [install.declaration] path to a device.toml: it is held to none"
                .to_string()
        })
}

/// The plan's text with its [install.declaration] naming `declaration`: the pinned image-install then reads that file's values against the plan's own sum of them.
fn held_to_the_declaration(plan: &str, declaration: &std::path::Path) -> Result<String, String> {
    let parse = |text: &str| -> Result<toml::Table, String> {
        text.parse()
            .map_err(|e| format!("the fall-back plan is not TOML: {e}"))
    };
    let parsed = parse(plan)?;
    let named = declaration_of(&parsed)?;
    let held = plan.replace(
        &format!("\"{named}\""),
        &format!("\"{}\"", declaration.display()),
    );
    // another way of quoting the path would leave it as it was, and image-install would read the main clone's file
    if std::path::Path::new(declaration_of(&parse(&held)?)?) != declaration {
        return Err(format!(
            "the plan's declaration {named} could not be replaced by {}: nothing shows what it would be held to",
            declaration.display()
        ));
    }
    Ok(held)
}

/// The dry run image-install printed of `plan` is, line for line, the reviewed one with the plan's images in it: whatever else it says - a lease, a root entered, another
/// partition, a way back run after the last step - is a difference, and a difference is refused.
pub fn dry_run_is_the_reviewed_one(plan: &str, dry_run: &str) -> Done {
    let plan: toml::Table = plan
        .parse()
        .map_err(|e| format!("the fall-back plan is not TOML: {e}"))?;
    let declaration = declaration_of(&plan)?;
    let mut want = REVIEWED_DRY_RUN
        .trim_end()
        .replace("<<declaration.path>>", declaration);
    for name in ["rootfs", "boot"] {
        let (file, sha256) = image_of(&plan, name)?;
        want = want
            .replace(&format!("<<{name}.file>>"), &file)
            .replace(&format!("<<{name}.sha256>>"), &sha256);
    }
    let (want, have): (Vec<&str>, Vec<&str>) = (
        want.split('\n').collect(),
        dry_run.trim_end().split('\n').collect(),
    );
    match (0..want.len().max(have.len())).find(|&i| want.get(i) != have.get(i)) {
        None => Ok(()),
        Some(at) => Err(format!(
            "the dry run's line {} is not the reviewed dry run's: `{}`",
            at + 1,
            have.get(at)
                .unwrap_or(&"(no line)")
                .chars()
                .take(120)
                .collect::<String>()
        )),
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// the wait
// ---------------------------------------------------------------------------------------------------------------------

/// The seconds, from our image's first answer, within which Android must answer by itself when the slot has `tries` (one or more: [`tries_said`]): each try of the slot lasts at
/// most the image's window, a restart into the next try takes `start_wait`, and after the last try the bootloader's fall-back and Android's start take `fallback_wait`.
pub fn bound(s: &Settings, tries: u64) -> u64 {
    tries * s.self_reboot_window + tries.saturating_sub(1) * s.start_wait + s.fallback_wait
}

/// One look at the phone, as tests/host/phone-state.sh judges its witnesses.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Look {
    /// adb says device
    Android,
    /// fastboot lists the phone
    Bootloader,
    /// our gadget is listed (answering or silent)
    Ours,
    /// no witness lists the phone, or they do not agree: between two boots, or not known
    Away,
}

/// The look a phone-state report holds: the word of its `verdict` line.
pub fn look_of(phone_state: &str) -> Look {
    let verdict = phone_state
        .lines()
        .find_map(|l| l.strip_prefix("verdict "))
        .and_then(|rest| rest.split_whitespace().next());
    match verdict {
        Some("android") => Look::Android,
        Some("fastboot") => Look::Bootloader,
        Some("mainline-answering" | "mainline-silent") => Look::Ours,
        _ => Look::Away,
    }
}

/// What the wait saw: the seconds until Android answered and how many times our image was seen started (the start image-install waited for is the first).
#[derive(Debug, PartialEq)]
pub struct Waited {
    pub seconds: u64,
    pub starts: u64,
}

/// Looks at the phone until Android answers, sending it nothing. It ends early, as an error, when the answer is already known: the phone is in the bootloader (no slot
/// was started), or our image is seen started once more than the slot has tries (the count did not end them). A host that keeps a stale listing of our gadget between
/// two starts hides that start: the count seen is then low, never high, and the bound still ends the wait.
pub fn wait_for_android(
    tries: u64,
    bound: u64,
    look: &mut dyn FnMut() -> Look,
    now: &mut dyn FnMut() -> u64,
    pause: &mut dyn FnMut(),
) -> Result<Waited, String> {
    let (mut starts, mut was_ours) = (1, true);
    loop {
        let seconds = now();
        let last = look();
        match last {
            Look::Android => return Ok(Waited { seconds: now(), starts }),
            Look::Bootloader => {
                return Err(format!("the phone is in the bootloader {seconds} s into the wait, not on Android: the bootloader started no slot by itself"))
            }
            Look::Ours if !was_ours => starts += 1,
            Look::Ours | Look::Away => {}
        }
        was_ours = last == Look::Ours;
        if starts > tries {
            return Err(format!("our image was seen started {starts} times, {seconds} s into the wait, and the slot has {tries}: the retry count did not end its tries"));
        }
        if now() >= bound {
            return Err(format!("Android did not answer within {bound} s of our image's start (the last look: {last:?}; our image seen started {starts} time(s)): the fall-back by the retry count is not shown"));
        }
        pause();
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// the verdict
// ---------------------------------------------------------------------------------------------------------------------

/// The flags after the fall-back say the count did it: Android's slot is the current one, successful and bootable, and the slot that was started has no try left, is
/// not successful and is counted unbootable - the state the phone printed after run 4's fall-back. Anything else is said with the flags: Android may be back, but not
/// by the count as it is known.
pub fn the_count_did_it(
    before: &str,
    after: &str,
    android: &str,
    other: &str,
) -> Result<String, String> {
    let (b, a) = (flags_of(before), flags_of(after));
    let now = |key: &str| a.get(key).map(String::as_str);
    if now("current-slot") != Some(android) {
        return Err(format!(
            "current-slot is {:?} after the fall-back, not Android's slot {android}\n{after}",
            now("current-slot")
        ));
    }
    android_slot_is_a_safe_way_back(after, android)?;
    for (flag, want) in [
        ("slot-retry-count", "0"),
        ("slot-successful", "no"),
        ("slot-unbootable", "yes"),
    ] {
        let key = format!("{flag}:{other}");
        if now(&key) != Some(want) {
            return Err(format!(
                "{key} is {:?} after the fall-back, not {want:?}: Android answered by itself, but the flags do not say the retry count ended slot {other}'s tries\n{after}",
                now(&key)
            ));
        }
    }
    let retry = format!("slot-retry-count:{other}");
    Ok(format!(
        "slot {other}: retry count {} before, 0 after, unbootable and not successful; slot {android}: current, successful, bootable",
        b.get(&retry).map_or("not read", String::as_str)
    ))
}

/// `_a` / `_b`, as Android's `ro.boot.slot_suffix` says it, as `a` / `b` with the other slot.
fn slots_of(suffix: &str) -> Result<(&'static str, &'static str), String> {
    match suffix.trim() {
        "_a" => Ok(("a", "b")),
        "_b" => Ok(("b", "a")),
        other => Err(format!("Android's slot suffix is {other:?}, not _a or _b: the slot it runs from is not known, nothing is written")),
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// the steps
// ---------------------------------------------------------------------------------------------------------------------

/// What the keeper is told before the phone is touched.
pub fn expect(s: &Settings) -> String {
    format!(
        "The spare slot is written as in step 2 (the same images and steps; the plan image-install made for a start left to itself, {plan}), made active and started; then NOTHING is sent: no lease, no hand-over, no reboot, no set_active.\n\
         The image ends its boot by itself {window} s after its start; the bootloader gives the slot its tries at set_active - image-install says them in the run (1 when this phone last printed them) - and must start Android's slot after the last.\n\
         Outcomes: (1) Android answers adb within the bound ({bound} s with one try; each try more adds {window} s and {start_wait} s) on its own slot, and the flags read after say the started slot is unbootable with retry count 0: a failed boot falls back by the retry count - the stage go's bound (e) is shown.\n\
         (2) Android answers, but the flags differ: the phone came back, not by the count as known - the flags are kept, the step fails, read them before anything else.\n\
         (3) our image is seen started more times than the tries image-install said: the count did not end the tries; the phone restarts into our image every {window} s. The way back waits the bound once more, then restarts the image over its shell; if our image still starts: hold power and volume-down until the bootloader shows, then `fastboot set_active ANDROIDS-SLOT && fastboot reboot` (the way back says the slot).\n\
         (4) the phone is found in the bootloader: no slot was started; the way back keeps the flags (slots-way-back.txt), sets Android's slot active when it is not, and starts it, no hand.\n\
         (5) nothing answers within the bound: not known - the way back as in (3); `sh tests/host/phone-state.sh` says where the phone is.\n\
         (6) image-install stops before the start (a write's read-back differs, the activation is not read back): nothing was started; image-install's own way back sets the slot back.\n\
         (7) image-install starts the slot but its output does not say the slot's retry count: the step after it fails, nothing more is sent, and the way back waits for the phone's own fall-back as in (3).",
        plan = s.steps_plan.display(),
        window = s.self_reboot_window,
        start_wait = s.start_wait,
        bound = bound(s, 1),
    )
}

#[derive(Clone)]
pub struct SlotFallback {
    s: Rc<Settings>,
    lab: Lab,
    android: Android,
    /// the pinned image-install (a test names a stand-in; a run asks bin/install-image-install.sh)
    image_install: Option<String>,
    /// the device.toml the plan is held to instead of the one it names: a check before a landing holds it to the tree it checks; a run holds it to none but its own
    held_to: Option<std::path::PathBuf>,
}

impl SlotFallback {
    pub fn new(s: Settings) -> SlotFallback {
        let s = Rc::new(s);
        let lab = Lab::new(s.clone());
        SlotFallback {
            android: Android::new(s.clone(), lab.clone()),
            lab,
            s,
            image_install: None,
            held_to: None,
        }
    }

    pub fn held_to(mut self, declaration: std::path::PathBuf) -> SlotFallback {
        self.held_to = Some(declaration);
        self
    }

    pub fn with_image_install(mut self, program: String) -> SlotFallback {
        self.image_install = Some(program);
        self
    }

    fn saved(&self, name: &str) -> Result<String, String> {
        std::fs::read_to_string(self.s.out.join(name))
            .map(|t| t.trim().to_string())
            .map_err(|e| format!("{name} of this run is not read yet: {e}"))
    }

    /// Android's slot and the other one, as this run read them.
    fn slots(&self) -> Result<(&'static str, &'static str), String> {
        slots_of(&format!("_{}", self.saved(ANDROID_SLOT_FILE)?))
    }

    /// The sum of the root the image's steps plan writes, as device.toml declares it (`[images.NAME] root_sha256`;
    /// tools/walleye-proven-image holds the plan to the same key).
    fn declared_root(&self) -> Result<String, String> {
        let path = self.s.device_toml();
        let manifest: toml::Table = std::fs::read_to_string(&path)
            .map_err(|e| format!("{}: {e}", path.display()))?
            .parse()
            .map_err(|e| format!("{}: {e}", path.display()))?;
        manifest
            .get("images")
            .and_then(|images| images.get(&self.s.image_name))
            .and_then(|image| image.get("root_sha256"))
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or(format!(
                "device.toml [images.{}] declares no root_sha256: the root the plan writes is tied to nothing",
                self.s.image_name
            ))
    }

    /// The pinned image-install: the program bin/install-image-install.sh installs and names.
    fn image_install(&self) -> Result<String, String> {
        match &self.image_install {
            Some(program) => Ok(program.clone()),
            None => host::script(&self.s.lab.join("bin/install-image-install.sh"), &[], &[]),
        }
    }

    /// `image-install run now --plan` of this run's plan, with `--dry-run` or not; what it printed and whether it ended 0.
    /// image-install reads the phone's serial from the variable the plan names (`serial_env`): it is set here, from device.toml's `[fastboot] serial`, whatever the
    /// caller's environment holds - run 39's try 1 stopped at this step with the variable unset (research slot-fallback-run-39).
    fn install(&self, dry_run: bool) -> Result<host::Said, String> {
        let plan = self.s.out.join(PLAN_FILE);
        let serial_env = std::fs::read_to_string(&plan)
            .map_err(|e| format!("{}: {e}", plan.display()))
            .and_then(|text| serial_env_of(&text))?;
        let mut c = Command::new(self.image_install()?);
        c.args(["run", "now", "--plan"])
            .arg(plan)
            .env(serial_env, self.lab.serial()?);
        if dry_run {
            c.arg("--dry-run");
        }
        host::run(c)
    }

    pub fn battery_is_good(&self) -> impl FnOnce() -> Done + 'static {
        let lab = self.lab.clone();
        move || lab.battery_is_good()
    }

    /// The packed plan is read, found to leave its start to itself, and kept as it is; the boot image it starts is the declared image by its sha256 (the window the bound
    /// counts is that image's: image-install itself holds the file to this sum before it writes, and reads the partition back); and the pinned image-install's dry run of the plan is the reviewed one.
    /// tools/walleye-proven-image's whole reading of step 2's pack is step 2's own gate, not this run's: it also holds the hand-over's lines, which this plan never sends.
    pub fn the_plan_is_the_packed_one_left_to_itself(&self) -> impl FnOnce() -> Done + 'static {
        let u = self.clone();
        move || {
            let mut plan = std::fs::read_to_string(&u.s.steps_plan)
                .map_err(|e| format!("{}: {e}", u.s.steps_plan.display()))?;
            if let Some(declaration) = &u.held_to {
                plan = held_to_the_declaration(&plan, declaration)?;
            }
            plan_leaves_the_start_to_itself(&plan)?;
            let parsed: toml::Table = plan
                .parse()
                .map_err(|e| format!("the fall-back plan is not TOML: {e}"))?;
            let (file, sum) = image_of(&parsed, "boot")?;
            if sum != u.s.image_sha256 {
                return Err(format!(
                    "the plan's boot image {file} has the sha256 {sum}, not [images.{}]'s {}: the image that would be started is not the declared one, nothing is done",
                    u.s.image_name, u.s.image_sha256
                ));
            }
            let (file, sum) = image_of(&parsed, "rootfs")?;
            let declared = u.declared_root()?;
            if sum != declared {
                return Err(format!(
                    "the plan's root {file} has the sha256 {sum}, not the [images.{}] root_sha256 device.toml declares ({declared}): nothing is done",
                    u.s.image_name
                ));
            }
            u.lab.save(PLAN_FILE, &plan)?;
            let said = u.install(true)?;
            u.lab.save(DRY_RUN_FILE, &said.text)?;
            if !said.ok {
                return Err(format!(
                    "image-install refuses the fall-back plan: {}",
                    host::last_line(&said.text)
                ));
            }
            dry_run_is_the_reviewed_one(&plan, &said.text)
        }
    }

    pub fn the_keeper_is_told(&self) -> impl FnOnce() -> Done + 'static {
        let s = self.s.clone();
        move || {
            println!("{}", expect(&s));
            Ok(())
        }
    }

    /// The slot Android runs from, read by adb and kept: the other one is the slot the plan writes and starts.
    pub fn androids_slot_is_read(&self) -> impl FnOnce() -> Done + 'static {
        let u = self.clone();
        move || {
            let (android, other) = slots_of(&u.android.slot_suffix()?)?;
            println!("  Android runs from slot {android}: the plan's {{other}} is {other}");
            u.lab.save(ANDROID_SLOT_FILE, android)
        }
    }

    /// In the bootloader, before anything is written: the flags are kept, and Android's slot is the current one, successful and bootable - it is what the phone falls back to.
    pub fn the_flags_are_read_before(&self) -> impl FnOnce() -> Done + 'static {
        let u = self.clone();
        move || {
            let (android, _) = u.slots()?;
            // from here the phone is acted on (the restart to the bootloader): whatever ends the run now, the watching parent runs the way back
            crate::watch::phone_is_touched();
            u.lab.phone_is_in_fastboot()?;
            let flags = host::slot_flags(&u.s.fastboot, &u.lab.serial()?)?;
            u.lab.save(BEFORE_FILE, &flags)?;
            println!("{flags}");
            if flags_of(&flags).get("current-slot").map(String::as_str) != Some(android) {
                return Err(format!("the bootloader's current slot is not {android}, the slot adb read Android on: nothing is written\n{flags}"));
            }
            android_slot_is_a_safe_way_back(&flags, android)
        }
    }

    /// Out of the bootloader to Android again: image-install starts from Android, as in run 38.
    pub fn android_runs_again(&self) -> impl FnOnce() -> Done + 'static {
        let lab = self.lab.clone();
        move || {
            lab.fastboot_reboot();
            lab.android_is_back()
        }
    }

    /// The one act on the phone: image-install carries the plan out - two writes read back, the activation read back, the start, the image's answer - and stays.
    pub fn image_install_starts_the_other_slot_and_stays(&self) -> impl FnOnce() -> Done + 'static {
        let u = self.clone();
        move || {
            crate::watch::phone_is_touched();
            // the run's folder is the day's: tries an earlier run of the day read are not this run's
            match std::fs::remove_file(u.s.out.join(TRIES_FILE)) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                    return Err(format!(
                        "{TRIES_FILE} of an earlier run cannot be removed: {e}"
                    ))
                }
                _ => {}
            }
            let said = u.install(false)?;
            u.lab.save(INSTALL_LOG_FILE, &said.text)?;
            println!("{}", said.text);
            if said.ok {
                Ok(())
            } else {
                Err(format!("image-install run ended with a failure ({INSTALL_LOG_FILE} in the run's folder): {}", host::last_line(&said.text)))
            }
        }
    }

    /// The tries the bootloader gave the started slot, read from what image-install said in this run and kept: they bound the wait. Nothing is sent here.
    pub fn the_tries_are_read(&self) -> impl FnOnce() -> Done + 'static {
        let u = self.clone();
        move || {
            let (_, other) = u.slots()?;
            let tries = tries_said(&u.saved(INSTALL_LOG_FILE)?, other)?;
            println!("  the bootloader gave slot {other} {tries} try(s) at set_active, as image-install said: the bound is {} s", bound(&u.s, tries));
            u.lab.save(TRIES_FILE, &tries.to_string())
        }
    }

    /// The tries this run read ([`Self::the_tries_are_read`]).
    fn tries(&self) -> Result<u64, String> {
        self.saved(TRIES_FILE)?
            .parse()
            .map_err(|e| format!("{TRIES_FILE} of this run is not a number: {e}"))
    }

    fn look(&self) -> Look {
        let toml = self.s.device_toml();
        let report = self
            .lab
            .script("phone-state.sh", &[&toml.to_string_lossy()], &[])
            .unwrap_or_else(|said| said);
        look_of(&report)
    }

    /// Nothing is sent: the phone is looked at until Android answers by itself, within the bound.
    pub fn android_answers_by_itself(&self) -> impl FnOnce() -> Done + 'static {
        let u = self.clone();
        move || {
            let tries = u.tries()?;
            let (bound, began) = (bound(&u.s, tries), Instant::now());
            println!("  the phone is sent nothing for up to {bound} s: only looked at");
            let waited = wait_for_android(
                tries,
                bound,
                &mut || u.look(),
                &mut || began.elapsed().as_secs(),
                &mut || std::thread::sleep(LOOK_EVERY),
            );
            let said = match &waited {
                Ok(w) => format!("Android answered adb {} s after our image's start, by itself; our image was seen started {} time(s) of {} tries; the bound was {bound} s", w.seconds, w.starts, tries),
                Err(e) => e.clone(),
            };
            u.lab.save(WAIT_FILE, &said)?;
            println!("  {said}");
            waited.map(|_| ())
        }
    }

    /// Android runs from the slot it ran from before, and has finished its boot; its own word for why it started is kept.
    pub fn android_runs_from_its_own_slot(&self) -> impl FnOnce() -> Done + 'static {
        let u = self.clone();
        move || {
            let (android, _) = u.slots()?;
            let suffix = u.android.slot_suffix()?;
            let reason = u
                .android
                .adb(&["shell", "getprop ro.boot.bootreason"])
                .unwrap_or_else(|e| format!("(not read: {e})"));
            u.lab.save(
                BACK_FILE,
                &format!(
                    "ro.boot.slot_suffix={}\nro.boot.bootreason={}",
                    suffix.trim(),
                    reason.trim()
                ),
            )?;
            if slots_of(&suffix)?.0 != android {
                return Err(format!("Android answers from slot suffix {:?}, not from slot {android} it ran from before", suffix.trim()));
            }
            u.lab.android_is_back()
        }
    }

    /// After the proof is taken: the flags are read in the bootloader and kept, and the phone goes back to Android.
    pub fn the_flags_are_read_after(&self) -> impl FnOnce() -> Done + 'static {
        let u = self.clone();
        move || {
            u.lab.phone_is_in_fastboot()?;
            let flags = host::slot_flags(&u.s.fastboot, &u.lab.serial()?);
            u.lab.fastboot_reboot();
            let flags = flags?;
            u.lab.save(AFTER_FILE, &flags)?;
            println!("{flags}");
            u.lab.android_is_back()
        }
    }

    /// The verdict, kept: the flags say the retry count ended the started slot's tries.
    pub fn the_flags_say_the_count_did_it(&self) -> impl FnOnce() -> Done + 'static {
        let u = self.clone();
        move || {
            let (android, other) = u.slots()?;
            let judged = the_count_did_it(
                &u.saved(BEFORE_FILE)?,
                &u.saved(AFTER_FILE)?,
                android,
                other,
            );
            let said = match &judged {
                Ok(how) => format!("pass: {how}; {}", u.saved(WAIT_FILE)?),
                Err(why) => format!("fail: {why}"),
            };
            u.lab.save(VERDICT_FILE, &said)?;
            println!("  {said}");
            judged.map(|_| ())
        }
    }

    /// The way back, whatever ended the run. On Android: nothing is sent. In the bootloader: the flags as found are kept, Android's slot is made the active one when
    /// both are known and it is not, and the lab's own way back starts the phone (two `fastboot reboot` legs: rerun 7's second was the one that worked). Anywhere else
    /// the phone is left alone for the bound - its own fall-back is the way back - and only when Android still does not answer does the lab's way back restart an image
    /// whose shell answers: the proof is lost by then, and a restart from a slot whose tries are spent falls back without a set_active. What is left is the hand step.
    pub fn way_back(&self) -> impl FnOnce() -> Done + 'static {
        let u = self.clone();
        move || {
            if u.lab.is_on_android_now() {
                return Ok(());
            }
            let android = u.slots().map(|(android, _)| android);
            if u.lab.in_fastboot().unwrap_or(false) {
                let flags = u
                    .lab
                    .serial()
                    .and_then(|serial| host::slot_flags(&u.s.fastboot, &serial));
                if let (Ok(android), Ok(flags)) = (&android, &flags) {
                    let _ = u.lab.save(WAY_BACK_FILE, flags);
                    if flags_of(flags).get("current-slot").map(String::as_str) != Some(*android) {
                        let mut c = Command::new(&u.s.fastboot);
                        c.args(set_active_args(&u.lab.serial()?, android)?);
                        let said = host::run(c)?;
                        if !said.ok {
                            return Err(format!("fastboot set_active {android} failed ({}): run it by hand, then fastboot reboot", said.text));
                        }
                    }
                }
                return u.lab.way_back();
            }
            // the tries as this run read them; a run that stopped before that read does not know them and waits as long as the most a bootloader gives could
            // last: the lab's way back restarts an image whose shell answers, and a restart sent between two tries of a slot would not be the phone's own fall-back
            let tries = u.tries().unwrap_or(MOST_TRIES);
            if u.lab.android_within(bound(&u.s, tries), LOOK_EVERY).is_ok() {
                return Ok(());
            }
            let slot = android.unwrap_or("ANDROIDS-SLOT (the one `fastboot getvar current-slot` does not name while our image restarts)");
            u.lab.way_back().map_err(|e| {
                format!("{e}; if our image starts again: hold power and volume-down until the bootloader screen shows, then run: fastboot set_active {slot} && fastboot reboot")
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixture::executable;
    use crate::settings::Try;
    use std::cell::{Cell, RefCell};
    use std::path::PathBuf;

    /// What the pinned image-install's `plan now` wrote for UFS step 2 (the reviewed plan's source).
    const STEP_2_PLAN: &str = include_str!(
        "../../../research/walleye-bootimage/2026-12-29-image-install-080/install-steps.toml"
    );
    /// The flags the phone printed after run 38: slot a retry count 0, not unbootable, not successful; b current and successful.
    const AFTER_RUN_38: &str = include_str!("../../../research/walleye-bootimage/2026-12-13-proven-4-lease-run-38-step-2/slots-after.txt");
    /// The flags the phone printed with slot a fallen back from (as run 4's read says it left them): a unbootable, retry count 0; b current and successful.
    const FALLEN_BACK: &str =
        include_str!("../../../research/walleye-bootimage/2026-11-23/rehearsal-6-slots-before.txt");
    /// The flags the phone printed right after `set_active a` (run 9): a current with one try.
    const AFTER_SET_ACTIVE: &str = include_str!("../fixtures/stage2-run9-slots-after-switch.txt");
    /// What osfact printed on run 39's try 1, asked to install with the plan's `serial_env` variable unset (research slot-fallback-run-39; the keeper's
    /// ~/lab-material/walleye/slot-fallback-20261214-001555/install.log.txt): the plan's lines, then its refusal, nothing written.
    const REFUSED_WITHOUT_A_SERIAL: &str =
        include_str!("../fixtures/slot-fallback-run39-try1-install-refused.txt");

    fn install_of(plan: &str) -> toml::Table {
        let plan: toml::Table = plan.parse().unwrap();
        plan["install"].as_table().unwrap().clone()
    }

    /// What the same `plan now` wrote for the start left to itself, from device.toml's start step (`also_left_to_itself = true`), beside step 2's plan.
    const LEFT_TO_ITSELF_PLAN: &str = include_str!(
        "../../../research/walleye-bootimage/2026-12-29-image-install-080/install-steps-left-to-itself.toml"
    );
    /// Step 2's plan with its hand-over cut out by hand, what this file made until osfact packed a plan of its own (research fallback-on-the-pin); run 39 took one like it.
    const STRIPPED_PLAN: &str = include_str!(
        "../../../research/walleye-bootimage/2026-12-20-slot-fallback-on-the-pin/stripped-plan.toml.txt"
    );
    /// What image-install says after an activation, as its own test holds a run to it (lab-tools' image-install/tests/install_slot_flags.rs at the pinned release; first quoted from osfact's, in research slot-fallback-left-to-itself's osfact-says-the-tries.txt: the line of
    /// `after_an_activation_the_log_holds_the_slots_flags_as_the_bootloader_printed_them`): the flags are the ones this phone printed after a set_active a ([`AFTER_SET_ACTIVE`]).
    const SAID_AFTER_SET_ACTIVE: &str =
        "slot a after set_active: retry count 1, unbootable no, successful no";
    /// The same line from a bootloader that names no flag (the same file, `a_bootloader_that_names_no_flag_is_said_not_known_and_the_activation_holds`).
    const SAID_NOT_KNOWN: &str = "slot a after set_active: retry count not known, unbootable not known, successful not known";

    #[test]
    fn the_packed_plan_leaves_its_start_to_itself_and_is_step_2s_but_for_the_hand_over() {
        plan_leaves_the_start_to_itself(LEFT_TO_ITSELF_PLAN).unwrap();
        let (made, step_2) = (install_of(LEFT_TO_ITSELF_PLAN), install_of(STEP_2_PLAN));
        // the tables named here, not read from the code: the lease, the root's ssh and the root on the partition are what step 2's dry run hands over with
        const GONE: [&str; 3] = ["lease", "root_connection", "partition_root"];
        for gone in GONE {
            assert!(
                step_2.contains_key(gone) && !made.contains_key(gone),
                "{gone}"
            );
        }
        let kept: Vec<&str> = made.keys().map(String::as_str).collect();
        assert_eq!(
            kept,
            [
                "android",
                "battery",
                "connection",
                "declaration",
                "device",
                "from_android",
                "image",
                "kept_slot",
                "serial_env",
                "slot_step",
                "target_slot",
                "way_back"
            ]
        );
        // image-install writes no `after` for a start left to itself (its dry run says the device stays: the reviewed text's line); step 2's plan asks for the way back
        assert_eq!(step_2["after"].as_str(), Some("way-back"));
        let mut back = step_2["way_back"].as_table().unwrap().clone();
        assert!(back.remove("to_bootloader").is_some());
        assert_eq!(made["way_back"].as_table().unwrap(), &back);
        // everything else is step 2's, key for key: the images, the connection, Android's values - and the four slot steps, the start alone saying more
        let rest = |t: &toml::Table| -> Vec<(String, Value)> {
            t.iter()
                .filter(|(k, _)| {
                    !GONE.contains(&k.as_str())
                        && !["after", "way_back", "slot_step"].contains(&k.as_str())
                })
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect()
        };
        assert_eq!(rest(&made), rest(&step_2));
        let (mut steps, theirs) = (
            made["slot_step"].as_array().unwrap().clone(),
            step_2["slot_step"].as_array().unwrap(),
        );
        assert_eq!(steps.len(), 4);
        let said = steps[3].as_table_mut().unwrap().remove("hand_over");
        assert_eq!(said, Some(Value::Boolean(false)));
        assert_eq!(&steps, theirs);
        // and it is the plan run 39's was, table for table, but for the start's own word, the `after` that plan wrote out and the battery floor, slot rules and
        // declaration of a release after run 39: what fell back then is what image-install plans now
        let mut packed: toml::Table = LEFT_TO_ITSELF_PLAN.parse().unwrap();
        packed["install"]["slot_step"] = Value::Array(steps);
        let install = packed["install"].as_table_mut().unwrap();
        for added in ["battery", "target_slot", "kept_slot", "declaration"] {
            assert!(install.remove(added).is_some(), "{added}");
        }
        assert!(install
            .insert("after".into(), Value::String("stay".into()))
            .is_none());
        assert_eq!(packed, STRIPPED_PLAN.parse::<toml::Table>().unwrap());
    }

    #[test]
    fn a_plan_that_hands_over_or_does_not_say_its_start_is_left_is_refused() {
        // the plan cut by hand, which this procedure took until osfact packed one: its start does not say it hands nothing over
        let why = plan_leaves_the_start_to_itself(STRIPPED_PLAN).unwrap_err();
        assert!(why.contains("does not say `hand_over = false`"), "{why}");
        // step 2's own plan hands over
        assert!(plan_leaves_the_start_to_itself(STEP_2_PLAN).is_err());
        // a start that says it hands nothing over beside a hand-over's table: each table is named
        let start = "start = \"{other}\"\n";
        let said = STEP_2_PLAN.replace(start, "start = \"{other}\"\nhand_over = false\n");
        assert_ne!(said, STEP_2_PLAN, "step 2's plan has no start step");
        let why = plan_leaves_the_start_to_itself(&said).unwrap_err();
        assert!(why.contains("[install.lease]"), "{why}");
        let tool =
            format!("{LEFT_TO_ITSELF_PLAN}\n[install.way_back.to_bootloader]\ncommand = \"x\"\n");
        let why = plan_leaves_the_start_to_itself(&tool).unwrap_err();
        assert!(why.contains("[install.way_back.to_bootloader]"), "{why}");
        // a way back after the last step would be sent to an image left to itself
        let after = |word: &str| {
            LEFT_TO_ITSELF_PLAN.replacen(
                "[install]\n",
                &format!("[install]\nafter = \"{word}\"\n"),
                1,
            )
        };
        let why = plan_leaves_the_start_to_itself(&after("way-back")).unwrap_err();
        assert!(why.contains("`after` is not \"stay\""), "{why}");
        plan_leaves_the_start_to_itself(&after("stay")).unwrap();
        // an `after` that is no word is refused too; the packed plan, which writes none, is the one accepted (the test above)
        let number = LEFT_TO_ITSELF_PLAN.replacen("[install]\n", "[install]\nafter = 1\n", 1);
        assert!(plan_leaves_the_start_to_itself(&number).is_err());
        assert!(!install_of(LEFT_TO_ITSELF_PLAN).contains_key("after"));
        // a plan of writes and an activation starts nothing
        let no_start = LEFT_TO_ITSELF_PLAN.replace(start, "activate = \"{other}\"\n");
        assert!(plan_leaves_the_start_to_itself(&no_start)
            .unwrap_err()
            .contains("last slot step"));
        assert!(plan_leaves_the_start_to_itself("x = 1")
            .unwrap_err()
            .contains("no [install]"));
    }

    /// The reviewed dry run with the captured plan's own images and declaration in it.
    fn printed() -> String {
        REVIEWED_DRY_RUN
            .replace(
                "<<declaration.path>>",
                "/home/mll/Projects/linux-phone-oco/google-walleye-lab/device.toml",
            )
            .replace(
                "<<rootfs.file>>",
                "/home/mll/Projects/walleye-build/proven-4-lease/pack/rootfs.img",
            )
            .replace(
                "<<rootfs.sha256>>",
                "8b06d4865d02f80009c859e645b166ba22ca4b93ac874caaa54941fe39ac8778",
            )
            .replace(
                "<<boot.file>>",
                "/home/mll/Projects/walleye-build/proven-4-lease/pack/boot.img",
            )
            .replace(
                "<<boot.sha256>>",
                "9cc8c10a657bf7f4cc739731ac7f167e5a118170a182218ee3bebcbbe5033383",
            )
    }

    /// What the pinned image-install's dry run printed of the captured plan (research walleye-install-battery, 2026-12-29-image-install-080), captured with no phone.
    const PIN_DRY_RUN: &str = include_str!(
        "../../../research/walleye-bootimage/2026-12-29-image-install-080/dry-run-left-to-itself.txt"
    );
    /// The same plan's dry run before the slot rules, as osfact printed it when it ran plans (research slot-fallback-left-to-itself).
    const EARLIER_DRY_RUN: &str = include_str!(
        "../../../research/walleye-bootimage/2026-12-20-slot-fallback-left-to-itself/dry-run.txt"
    );

    #[test]
    fn the_captured_dry_run_is_the_reviewed_one() {
        dry_run_is_the_reviewed_one(LEFT_TO_ITSELF_PLAN, PIN_DRY_RUN).unwrap();
        // the battery's floor before anything else in fastboot; the plan's target is slot a and slot b is kept, said before a write; three getvars of the activated
        // slot's flags, read and said, never judged and never a write: between the activation's read back and the start (lab-tools image-install/src/slot.rs;
        // #811); then the start, which says it hands nothing over, and after the image's answer the line that says what that means
        let lines: Vec<&str> = REVIEWED_DRY_RUN.lines().collect();
        assert!(lines[1]
            .contains("`fastboot -s $WALLEYE_SERIAL getvar battery-voltage`, at least 3700 mV"));
        assert!(lines[2].ends_with(
            "the plan's target is slot a: refused where the device runs from it; slot b is kept: refused where {other} is it"
        ));
        assert!(lines[9].starts_with(
            "read back: `fastboot -s $WALLEYE_SERIAL getvar current-slot` names {other}"
        ));
        assert!(
            lines[10].starts_with("the tries the bootloader gives {other}, said and never judged:")
        );
        assert!(lines[11].starts_with("start from {other} with no hand-over (fastboot):"));
        assert!(lines[12].starts_with("wait for the connection 172.16.43.1:23"));
        assert!(lines[13].starts_with("no hand-over (hand_over = false): no lease is kept, no root is entered and nothing is sent to the started image"));
    }

    /// A dry run that asks no battery voltage, names no target slot or names no kept slot is refused at the line that says it (the text printed before the slot
    /// rules already at its first line, worded as it was then), and a plan that names no declaration is held to none.
    #[test]
    fn a_dry_run_without_the_slot_rules_or_a_plan_without_a_declaration_is_refused() {
        let refused_at =
            |dry_run: &str| dry_run_is_the_reviewed_one(LEFT_TO_ITSELF_PLAN, dry_run).unwrap_err();
        let why = refused_at(EARLIER_DRY_RUN);
        assert!(why.contains("line 1 is not"), "{why}");
        let mut lines: Vec<String> = printed().lines().map(str::to_string).collect();
        assert!(lines.remove(1).contains("getvar battery-voltage"));
        let why = refused_at(&lines.join("\n"));
        assert!(why.contains("line 2 is not"), "{why}");
        for rule in [
            "; the plan's target is slot a: refused where the device runs from it",
            "; slot b is kept: refused where {other} is it",
        ] {
            let without = printed().replace(rule, "");
            assert_ne!(without, printed(), "{rule}");
            let why = refused_at(&without);
            assert!(why.contains("line 3 is not"), "{why}");
        }
        let none = LEFT_TO_ITSELF_PLAN.replace("[install.declaration]", "[install.other]");
        assert_ne!(none, LEFT_TO_ITSELF_PLAN);
        let why = dry_run_is_the_reviewed_one(&none, &printed()).unwrap_err();
        assert!(why.contains("names no [install.declaration]"), "{why}");
        // another file than a device.toml is refused, though the dry run printed for it says the same
        let other = "/home/mll/Projects/linux-phone-oco/google-walleye-lab/other.toml";
        let plan = LEFT_TO_ITSELF_PLAN.replace(
            "/home/mll/Projects/linux-phone-oco/google-walleye-lab/device.toml",
            other,
        );
        assert_ne!(plan, LEFT_TO_ITSELF_PLAN);
        let dry_run = printed().replace(
            "/home/mll/Projects/linux-phone-oco/google-walleye-lab/device.toml",
            other,
        );
        let why = dry_run_is_the_reviewed_one(&plan, &dry_run).unwrap_err();
        assert!(why.contains("to a device.toml"), "{why}");
    }

    #[test]
    fn the_dry_run_is_held_to_the_reviewed_one_line_for_line() {
        let plan = LEFT_TO_ITSELF_PLAN;
        dry_run_is_the_reviewed_one(plan, &printed()).unwrap();
        // the reviewed dry run keeps no lease, enters no root and runs no way back after the last step
        for never in [
            "the lease",
            "enter the root",
            "switch_root",
            "walleye-reboot",
        ] {
            assert!(!REVIEWED_DRY_RUN.contains(never), "{never}");
        }
        assert!(REVIEWED_DRY_RUN.contains("after the last step: the device stays in the image of the slot written (after = \"stay\")"));
        // a line more, a line less or a line changed is refused, with its number
        let lease = format!(
            "{}\nthe lease /run/walleye/lease: from the connection's answer",
            printed().trim_end()
        );
        assert!(dry_run_is_the_reviewed_one(plan, &lease)
            .unwrap_err()
            .contains("line 21"));
        // a start that does not say it hands nothing over (the text reviewed for the plan cut by hand) is refused where the start is said
        let hands_over = printed().replace(" with no hand-over (fastboot)", " (fastboot)");
        assert_ne!(hands_over, printed());
        assert!(dry_run_is_the_reviewed_one(plan, &hands_over)
            .unwrap_err()
            .contains("line 12"));
        let erased = printed().replace("set_active {other}", "erase system_{other}");
        assert!(dry_run_is_the_reviewed_one(plan, &erased)
            .unwrap_err()
            .contains("line 9"));
        let short = printed().lines().take(10).collect::<Vec<_>>().join("\n");
        assert!(dry_run_is_the_reviewed_one(plan, &short)
            .unwrap_err()
            .contains("line 11"));
    }

    #[test]
    fn the_bound_is_the_tries_windows_the_restarts_between_and_the_fall_back() {
        let s = Settings::stand_in(Try::SlotFallback);
        assert_eq!(
            (s.self_reboot_window, s.start_wait, s.fallback_wait),
            (180, 60, 420)
        );
        assert_eq!(bound(&s, 1), 180 + 420);
        assert_eq!(bound(&s, 3), 3 * 180 + 2 * 60 + 420);
    }

    #[test]
    fn a_look_is_the_word_of_the_reports_verdict_line() {
        // the last two lines of run 38's android-back.txt, as phone-state.sh printed them
        assert_eq!(look_of("witness age not known yet\nverdict android adb lists the serial as device (usb pixel:18d1:4ee7); a stale listing cannot outvote it"), Look::Android);
        assert_eq!(
            look_of("verdict fastboot the serial is listed"),
            Look::Bootloader
        );
        assert_eq!(look_of("verdict mainline-answering x"), Look::Ours);
        assert_eq!(
            look_of("verdict mainline-silent NOT KNOWN: the host may hold a stale enumeration"),
            Look::Ours
        );
        for away in [
            "verdict gone no witness lists the phone",
            "verdict not-known x",
            "",
            "witness adb device",
        ] {
            assert_eq!(look_of(away), Look::Away, "{away}");
        }
    }

    /// The wait over a list of looks, each look and each pause 5 s of a clock of its own; the looks left over and the number of pauses.
    fn waited(tries: u64, bound: u64, looks: &[Look]) -> (Result<Waited, String>, usize, u64) {
        let (clock, pauses) = (Cell::new(0u64), Cell::new(0u64));
        let left = RefCell::new(looks.to_vec());
        let got = wait_for_android(
            tries,
            bound,
            &mut || {
                clock.set(clock.get() + 5);
                let mut l = left.borrow_mut();
                if l.len() > 1 {
                    l.remove(0)
                } else {
                    l[0]
                }
            },
            &mut || clock.get(),
            &mut || {
                pauses.set(pauses.get() + 1);
                clock.set(clock.get() + 5)
            },
        );
        let n = left.borrow().len();
        (got, n, pauses.get())
    }

    #[test]
    fn android_answering_after_our_image_left_ends_the_wait_with_one_start_seen() {
        use Look::*;
        let (got, _, pauses) = waited(1, 600, &[Ours, Ours, Away, Away, Android]);
        assert_eq!(
            got,
            Ok(Waited {
                seconds: 45,
                starts: 1
            })
        );
        assert_eq!(pauses, 4);
    }

    #[test]
    fn our_image_started_once_more_than_the_tries_ends_the_wait_at_once() {
        use Look::*;
        let (got, left, _) = waited(1, 600, &[Ours, Away, Ours, Ours, Android]);
        let why = got.unwrap_err();
        assert!(
            why.contains("seen started 2 times") && why.contains("has 1"),
            "{why}"
        );
        assert_eq!(left, 2, "the looks after the second start were not taken");
        // with two tries the same looks are a pass: the second start is the slot's second try
        assert_eq!(
            waited(2, 600, &[Ours, Away, Ours, Away, Android])
                .0
                .unwrap()
                .starts,
            2
        );
    }

    #[test]
    fn a_phone_in_the_bootloader_or_away_past_the_bound_is_no_fall_back() {
        use Look::*;
        let why = waited(1, 600, &[Ours, Away, Bootloader]).0.unwrap_err();
        assert!(
            why.contains("in the bootloader") && why.contains("started no slot"),
            "{why}"
        );
        let (got, _, pauses) = waited(1, 30, &[Ours, Away]);
        let why = got.unwrap_err();
        assert!(
            why.contains("did not answer within 30 s") && why.contains("Away"),
            "{why}"
        );
        assert_eq!(
            pauses, 3,
            "looks at 5, 15 and 25 are inside the bound; the look at 35 is the last"
        );
    }

    #[test]
    fn the_flags_the_phone_printed_after_a_fall_back_pass_and_run_38s_do_not() {
        let how = the_count_did_it(AFTER_RUN_38, FALLEN_BACK, "b", "a").unwrap();
        assert!(
            how.contains("slot a: retry count 0 before, 0 after, unbootable"),
            "{how}"
        );
        // run 38 came back by the host's set_active: slot a is not unbootable
        let why = the_count_did_it(AFTER_RUN_38, AFTER_RUN_38, "b", "a").unwrap_err();
        assert!(why.contains("slot-unbootable:a is Some(\"no\")"), "{why}");
        // right after the activation the started slot is the current one
        let why = the_count_did_it(AFTER_RUN_38, AFTER_SET_ACTIVE, "b", "a").unwrap_err();
        assert!(why.contains("current-slot is Some(\"a\")"), "{why}");
        // the other way round the same text refuses: slot b is not the one fallen back from
        assert!(the_count_did_it(AFTER_RUN_38, FALLEN_BACK, "a", "b").is_err());
        // each flag of the slot fallen back from is held: a try left, or a slot counted successful, is not the count's end
        for (from, to, key) in [
            (
                "slot-retry-count:a:0",
                "slot-retry-count:a:1",
                "slot-retry-count:a",
            ),
            (
                "slot-successful:a:no",
                "slot-successful:a:yes",
                "slot-successful:a",
            ),
        ] {
            let other = FALLEN_BACK.replace(from, to);
            assert_ne!(other, FALLEN_BACK, "{from} is not in the captured text");
            let why = the_count_did_it(AFTER_RUN_38, &other, "b", "a").unwrap_err();
            assert!(why.starts_with(&format!("{key} is Some(")), "{why}");
        }
        // Android's slot must be counted good
        let bad = FALLEN_BACK.replace("slot-successful:b:yes", "slot-successful:b:no");
        assert!(the_count_did_it(AFTER_RUN_38, &bad, "b", "a")
            .unwrap_err()
            .contains("slot-successful:b"));
    }

    #[test]
    fn the_lines_osfact_says_are_the_ones_quoted_from_its_source() {
        let quoted: Vec<&str> = include_str!(
            "../../../research/walleye-bootimage/2026-12-20-slot-fallback-left-to-itself/osfact-says-the-tries.txt"
        )
        .lines()
        .filter_map(|l| l.trim().strip_prefix("let line = \"")?.strip_suffix("\";"))
        .collect();
        assert_eq!(quoted, [SAID_AFTER_SET_ACTIVE, SAID_NOT_KNOWN]);
    }

    #[test]
    fn the_tries_are_the_count_image_install_said_after_the_activation_and_nothing_declares_them() {
        // image-install's line holds the count the phone printed after a set_active a
        assert_eq!(flags_of(AFTER_SET_ACTIVE)["slot-retry-count:a"], "1");
        assert_eq!(tries_said(SAID_AFTER_SET_ACTIVE, "a"), Ok(1));
        // wherever the line stands in what image-install printed, and whatever precedes it on its line
        let run = format!("slot step 3 (activate {{other}})\n  {SAID_AFTER_SET_ACTIVE}\nslot step 4 (start from {{other}})\n");
        assert_eq!(tries_said(&run, "a"), Ok(1));
        let seven = SAID_AFTER_SET_ACTIVE.replace("retry count 1", "retry count 7");
        assert_eq!(tries_said(&seven, "a"), Ok(7));
        // the other slot's line, no line (run 39's output, of a release that did not ask), a count not known and no try are each refused: nothing is guessed
        let why = tries_said(SAID_AFTER_SET_ACTIVE, "b").unwrap_err();
        assert!(
            why.contains("did not say `slot b after set_active: "),
            "{why}"
        );
        assert!(tries_said(REFUSED_WITHOUT_A_SERIAL, "a").is_err());
        let why = tries_said(SAID_NOT_KNOWN, "a").unwrap_err();
        assert!(why.contains("is `not known`"), "{why}");
        let none = SAID_AFTER_SET_ACTIVE.replace("retry count 1", "retry count 0");
        assert!(tries_said(&none, "a").unwrap_err().contains("is `0`"));
        // more than any bootloader gives, or a number no wait could be counted from, is no count
        for many in ["8", "18446744073709551615", "99999999999999999999"] {
            let said =
                SAID_AFTER_SET_ACTIVE.replace("retry count 1", &format!("retry count {many}"));
            assert!(tries_said(&said, "a").is_err(), "{many}");
        }
        let unnamed = SAID_AFTER_SET_ACTIVE.replace("retry count 1, ", "");
        assert!(tries_said(&unnamed, "a")
            .unwrap_err()
            .contains("names no retry count"));
        // this lab's device.toml declares no count: its start step asks image-install for the second plan, and the procedure takes that plan
        let manifest: toml::Table = include_str!("../../../device.toml").parse().unwrap();
        let own = &manifest["procedures"]["slot-fallback-on-the-pixel-2"];
        assert!(own.get("tries").is_none());
        let start = manifest["install"]["step"]
            .as_array()
            .unwrap()
            .last()
            .unwrap();
        assert_eq!(start["start"].as_str(), Some("{other}"));
        assert_eq!(start["also_left_to_itself"].as_bool(), Some(true));
        // the window is the image's own, and the plan is the pack of that image
        let image = own["image"].as_str().unwrap();
        assert!(manifest["images"][image]
            .get("self_reboot_window")
            .is_some());
        // the pack's plans made again beside its files, for the pinned image-install
        let plan = own["plan"].as_str().unwrap();
        assert!(plan.contains(&format!("/{image}/pack/plans-")), "{plan}");
        assert!(plan.ends_with(&format!("/{PLAN_FILE}")), "{plan}");
    }

    /// The stand-in lab's device.toml without the line that starts with `key`.
    fn without_line(d: &std::path::Path, key: &str) {
        let file = d.join("device.toml");
        let text = std::fs::read_to_string(&file).unwrap();
        let kept: Vec<&str> = text.lines().filter(|l| !l.starts_with(key)).collect();
        assert!(kept.len() < text.lines().count(), "no line of {key}");
        std::fs::write(&file, kept.join("\n") + "\n").unwrap();
    }

    /// A lab of stand-ins in a folder of its own: an adb that says Android's slot `suffix` (and `device` while `android-up` exists), a fastboot that lists the phone while
    /// `in-fastboot` exists and prints `flags.txt` for getvar all, an image-install that prints the reviewed dry run and, on a real install, says the tries as image-install
    /// says them ([`SAID_AFTER_SET_ACTIVE`]) and ends `install_ends`, and a
    /// phone-state.sh that prints the verdict in `state.txt`. Every call is kept in NAME.calls.
    fn bench(name: &str, suffix: &str, install_ends: u8) -> (SlotFallback, PathBuf) {
        let d = std::env::temp_dir().join(format!("wt-fallback-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("tests/host")).unwrap();
        std::fs::write(d.join(PLAN_FILE), LEFT_TO_ITSELF_PLAN).unwrap();
        std::fs::write(d.join("dry-run.txt"), printed()).unwrap();
        std::fs::write(d.join("said.txt"), SAID_AFTER_SET_ACTIVE).unwrap();
        std::fs::write(d.join("flags.txt"), AFTER_RUN_38).unwrap();
        std::fs::write(d.join("state.txt"), "verdict android adb says device").unwrap();
        let at = d.display();
        executable(&d.join("adb"), &format!("#!/bin/sh\necho \"$@\" >> {at}/adb.calls\ncase \"$3 $4\" in 'get-state '*) [ -e {at}/android-up ] && echo device || exit 1;; 'shell getprop ro.boot.slot_suffix') echo {suffix};; 'shell getprop ro.boot.bootreason') echo reboot;; 'shell getprop sys.boot_completed') echo 1;; 'reboot bootloader') rm -f {at}/android-up; touch {at}/in-fastboot;; esac\n"));
        executable(&d.join("fastboot"), &format!("#!/bin/sh\necho \"$@\" >> {at}/fastboot.calls\ncase \"$1 $3\" in devices*) [ -e {at}/in-fastboot ] && printf 'SER1\\tfastboot\\n';; '-s getvar') cat {at}/flags.txt >&2;; '-s reboot') rm -f {at}/in-fastboot; touch {at}/android-up;; esac\nexit 0\n"));
        std::fs::write(d.join("refused.txt"), REFUSED_WITHOUT_A_SERIAL).unwrap();
        executable(&d.join("image-install"), &format!("#!/bin/sh\necho \"$@\" >> {at}/image-install.calls\ncase \"$*\" in *--dry-run) cat {at}/dry-run.txt;; *) name=$(sed -n 's/^serial_env = \"\\(.*\\)\"$/\\1/p' \"$4\"); eval \"serial=\\${{$name:-}}\"; [ -n \"$serial\" ] || {{ cat {at}/refused.txt; exit 1; }}; echo \"$serial\" > {at}/image-install.serial; cat {at}/said.txt; echo; echo 'wait for the connection 172.16.43.1:23: answered'; exit {install_ends};; esac\n"));
        executable(
            &d.join("tests/host/phone-state.sh"),
            &format!("#!/bin/sh\necho look >> {at}/looks.calls\ncat {at}/state.txt\n"),
        );
        executable(&d.join("tests/host/idle-android.sh"), &format!("#!/bin/sh\n[ -e {at}/android-up ] && echo 'pass walleye-idle-android host up' || {{ echo 'fail walleye-idle-android host not up'; exit 1; }}\n"));
        let mut s = Settings::stand_in(Try::SlotFallback);
        s.lab = d.clone();
        s.out = d.join("out");
        s.steps_plan = d.join(PLAN_FILE);
        s.adb = d.join("adb").to_string_lossy().into_owned();
        s.fastboot = d.join("fastboot").to_string_lossy().into_owned();
        (
            s.back_wait,
            s.fallback_wait,
            s.self_reboot_window,
            s.start_wait,
        ) = (1, 1, 1, 0);
        // [images.proven-4-lease]'s sha256, which step 2's plan names for its boot image
        s.image_sha256 = "9cc8c10a657bf7f4cc739731ac7f167e5a118170a182218ee3bebcbbe5033383".into();
        // the root step 2's plan writes, declared for the stand-in image as device.toml [images.proven-4-lease] declares it
        std::fs::write(
            d.join("device.toml"),
            format!("[fastboot]\nserial = \"SER1\"\n[images.{}]\nroot_sha256 = \"8b06d4865d02f80009c859e645b166ba22ca4b93ac874caaa54941fe39ac8778\"\n", s.image_name),
        )
        .unwrap();
        // no image's shell answers on the stand-in lab: the way back's shell legs find a port that hangs up
        s.port = crate::phone::fake::closed();
        let mut f = SlotFallback::new(s);
        f.image_install = Some(d.join("image-install").to_string_lossy().into_owned());
        std::fs::write(d.join("android-up"), "").unwrap();
        (f, d)
    }

    fn calls(d: &std::path::Path, of: &str) -> String {
        std::fs::read_to_string(d.join(format!("{of}.calls"))).unwrap_or_default()
    }

    #[test]
    fn the_whole_walk_passes_on_a_phone_that_falls_back_and_only_image_install_and_the_reads_act_on_it(
    ) {
        let (f, d) = bench("walk", "_b", 0);
        (f.the_plan_is_the_packed_one_left_to_itself())().unwrap();
        (f.androids_slot_is_read())().unwrap();
        (f.the_flags_are_read_before())().unwrap();
        (f.android_runs_again())().unwrap();
        (f.image_install_starts_the_other_slot_and_stays())().unwrap();
        let (adb_before, fastboot_before) = (calls(&d, "adb"), calls(&d, "fastboot"));
        (f.the_tries_are_read())().unwrap();
        assert_eq!(f.tries(), Ok(1));
        (f.android_answers_by_itself())().unwrap();
        // the read of the tries and the wait sent the phone nothing: no adb call, no fastboot call, one look
        assert_eq!(
            (calls(&d, "adb"), calls(&d, "fastboot")),
            (adb_before, fastboot_before)
        );
        assert_eq!(calls(&d, "looks").lines().count(), 1);
        (f.android_runs_from_its_own_slot())().unwrap();
        std::fs::write(d.join("flags.txt"), FALLEN_BACK).unwrap();
        (f.the_flags_are_read_after())().unwrap();
        (f.the_flags_say_the_count_did_it())().unwrap();
        (f.way_back())().unwrap();
        // image-install was asked twice, for the same plan of this run: the dry run, then the run
        let plan = d.join("out").join(PLAN_FILE);
        assert_eq!(
            calls(&d, "image-install"),
            format!(
                "run now --plan {p} --dry-run\nrun now --plan {p}\n",
                p = plan.display()
            )
        );
        // image-install was given the phone's serial as device.toml says it, whatever the caller's environment held
        assert_eq!(
            std::fs::read_to_string(d.join("image-install.serial")).unwrap(),
            "SER1\n"
        );
        // no set_active by the host, and the only fastboot restarts are the two that leave the bootloader after a read of the flags
        let fb = calls(&d, "fastboot");
        assert!(
            !fb.contains("set_active") && !fb.contains("flash") && !fb.contains("erase"),
            "{fb}"
        );
        assert_eq!(
            fb.lines().filter(|l| l.ends_with(" reboot")).count(),
            2,
            "{fb}"
        );
        let verdict = std::fs::read_to_string(d.join("out").join(VERDICT_FILE)).unwrap();
        assert!(
            verdict.starts_with("pass: slot a: retry count 0 before, 0 after")
                && verdict.contains("by itself"),
            "{verdict}"
        );
        assert!(std::fs::read_to_string(d.join("out").join(BACK_FILE))
            .unwrap()
            .contains("ro.boot.slot_suffix=_b"));
    }

    #[test]
    fn a_dry_run_that_is_not_the_reviewed_one_stops_before_the_phone_is_touched() {
        let (f, d) = bench("dry", "_b", 0);
        std::fs::write(
            d.join("dry-run.txt"),
            printed().replace("boot_{other}", "boot_a"),
        )
        .unwrap();
        let why = (f.the_plan_is_the_packed_one_left_to_itself())().unwrap_err();
        assert!(why.contains("is not the reviewed dry run's"), "{why}");
        assert_eq!(calls(&d, "adb"), "");
        assert_eq!(calls(&d, "fastboot"), "");
        // and a plan whose boot image is not the declared one is refused before image-install is asked anything
        let (f, d) = bench("other-image", "_b", 0);
        let other = LEFT_TO_ITSELF_PLAN.replace("9cc8c10a", "00000000");
        std::fs::write(d.join(PLAN_FILE), other).unwrap();
        let why = (f.the_plan_is_the_packed_one_left_to_itself())().unwrap_err();
        assert!(why.contains("not [images.b-a5]'s 9cc8c10a"), "{why}");
        assert_eq!(calls(&d, "image-install"), "");
    }

    /// A run that stops at or after its first restart to the bootloader must get its way back: the watching parent runs it only when the marker was written
    /// (watch::watch), so the mark comes before that restart is asked. Read from the step's own source: the marker is one environment variable of the whole
    /// test process, which a test cannot set for itself alone.
    #[test]
    fn the_phone_is_marked_touched_before_its_first_restart_to_the_bootloader() {
        let source = include_str!("slot_fallback.rs");
        let step = source
            .split("pub fn the_flags_are_read_before")
            .nth(1)
            .unwrap();
        let step = &step[..step.find("pub fn android_runs_again").unwrap()];
        let (mark, restart) = (
            step.find("watch::phone_is_touched()").unwrap(),
            step.find("phone_is_in_fastboot()").unwrap(),
        );
        assert!(mark < restart);
        // and no step before it acts on the phone: the slot's read is one adb getprop
        let read = source.split("pub fn androids_slot_is_read").nth(1).unwrap();
        let read = &read[..read.find("pub fn the_flags_are_read_before").unwrap()];
        assert!(!read.contains("fastboot") && !read.contains("reboot"));
    }

    #[test]
    fn a_plan_whose_root_is_not_the_declared_one_is_refused_before_image_install_is_asked() {
        let (f, d) = bench("other-root", "_b", 0);
        let other = LEFT_TO_ITSELF_PLAN.replace("8b06d486", "00000000");
        std::fs::write(d.join(PLAN_FILE), other).unwrap();
        let why = (f.the_plan_is_the_packed_one_left_to_itself())().unwrap_err();
        assert!(
            why.contains("not the [images.b-a5] root_sha256") && why.contains("(8b06d486"),
            "{why}"
        );
        assert_eq!(calls(&d, "image-install"), "");
        // and a lab that declares no root for the image ties the plan's root to nothing
        without_line(&d, "root_sha256 = ");
        let why = (f.the_plan_is_the_packed_one_left_to_itself())().unwrap_err();
        assert!(
            why.contains("declares no root_sha256") && why.contains("[images.b-a5]"),
            "{why}"
        );
        // this lab's own declared image names the root step 2's plan writes
        let manifest: toml::Table = include_str!("../../../device.toml").parse().unwrap();
        let image = manifest["procedures"]["slot-fallback-on-the-pixel-2"]["image"]
            .as_str()
            .unwrap();
        let plan: toml::Table = LEFT_TO_ITSELF_PLAN.parse().unwrap();
        assert_eq!(
            manifest["images"][image]["root_sha256"].as_str(),
            Some(image_of(&plan, "rootfs").unwrap().1.as_str())
        );
    }

    #[test]
    fn the_declared_image_is_the_one_the_packed_plan_starts() {
        let manifest: toml::Table = include_str!("../../../device.toml").parse().unwrap();
        let image = manifest["procedures"]["slot-fallback-on-the-pixel-2"]["image"]
            .as_str()
            .unwrap();
        let plan: toml::Table = LEFT_TO_ITSELF_PLAN.parse().unwrap();
        assert_eq!(
            manifest["images"][image]["sha256"].as_str(),
            Some(image_of(&plan, "boot").unwrap().1.as_str())
        );
    }

    #[test]
    fn an_android_slot_the_bootloader_does_not_count_good_stops_before_anything_is_written() {
        let (f, d) = bench("unsafe", "_b", 0);
        std::fs::write(
            d.join("flags.txt"),
            AFTER_RUN_38.replace("slot-successful:b: yes", "slot-successful:b: no"),
        )
        .unwrap();
        (f.androids_slot_is_read())().unwrap();
        let why = (f.the_flags_are_read_before())().unwrap_err();
        assert!(
            why.contains("slot-successful:b") && why.contains("nothing is written"),
            "{why}"
        );
        // and a bootloader on the other slot than adb read
        let (f, d) = bench("disagree", "_a", 0);
        (f.androids_slot_is_read())().unwrap();
        let why = (f.the_flags_are_read_before())().unwrap_err();
        assert!(why.contains("current slot is not a"), "{why}");
        assert_eq!(calls(&d, "image-install"), "");
    }

    #[test]
    fn the_serial_is_given_in_the_variable_the_plan_names_and_a_lab_without_one_stops_at_the_plan()
    {
        assert_eq!(
            serial_env_of(LEFT_TO_ITSELF_PLAN).unwrap(),
            "WALLEYE_SERIAL"
        );
        let why = serial_env_of("[install]\ndevice = \"google-walleye\"\n").unwrap_err();
        assert!(why.contains("names no serial_env"), "{why}");
        // a device.toml that names no serial stops the plan's check, before image-install is asked anything and before the phone is touched
        let (f, d) = bench("no-serial", "_b", 0);
        without_line(&d, "serial = ");
        let why = (f.the_plan_is_the_packed_one_left_to_itself())().unwrap_err();
        assert!(why.contains("no serial in"), "{why}");
        assert_eq!(calls(&d, "image-install"), "");
        // the name is the plan's, not this code's: a plan that names another variable has the serial given in that one (the stand-in reads the name as image-install does, from the plan)
        let (f, d) = bench("other-name", "_b", 0);
        std::fs::create_dir_all(d.join("out")).unwrap();
        let other = LEFT_TO_ITSELF_PLAN.replace("\"WALLEYE_SERIAL\"", "\"SPARE_PHONE_SERIAL\"");
        std::fs::write(d.join("out").join(PLAN_FILE), other).unwrap();
        assert!(f.install(false).unwrap().ok);
        assert_eq!(
            std::fs::read_to_string(d.join("image-install.serial")).unwrap(),
            "SER1\n"
        );
    }

    #[test]
    fn an_install_that_fails_and_a_phone_that_never_answers_stop_their_steps() {
        let (f, d) = bench("fails", "_b", 1);
        (f.the_plan_is_the_packed_one_left_to_itself())().unwrap();
        (f.androids_slot_is_read())().unwrap();
        // before image-install ran nothing says the tries, and the wait does not begin on a guess
        let why = (f.the_tries_are_read())().unwrap_err();
        assert!(
            why.contains("install.log.txt of this run is not read yet"),
            "{why}"
        );
        let why = (f.android_answers_by_itself())().unwrap_err();
        assert!(
            why.contains("tries.txt of this run is not read yet"),
            "{why}"
        );
        assert_eq!(calls(&d, "looks"), "");
        let why = (f.image_install_starts_the_other_slot_and_stays())().unwrap_err();
        assert!(why.contains("ended with a failure"), "{why}");
        // an image-install whose bootloader named no count: the step that reads the tries stops the run
        std::fs::write(d.join("said.txt"), SAID_NOT_KNOWN).unwrap();
        let _ = (f.image_install_starts_the_other_slot_and_stays())();
        let why = (f.the_tries_are_read())().unwrap_err();
        assert!(why.contains("is `not known`"), "{why}");
        std::fs::write(d.join("said.txt"), SAID_AFTER_SET_ACTIVE).unwrap();
        let _ = (f.image_install_starts_the_other_slot_and_stays())();
        (f.the_tries_are_read())().unwrap();
        // the folder is the day's: a later start in it forgets the tries read before, until they are read from its own output
        let _ = (f.image_install_starts_the_other_slot_and_stays())();
        assert!(f.tries().is_err());
        (f.the_tries_are_read())().unwrap();
        std::fs::write(
            d.join("state.txt"),
            "verdict gone no witness lists the phone",
        )
        .unwrap();
        let why = (f.android_answers_by_itself())().unwrap_err();
        assert!(why.contains("did not answer within 2 s"), "{why}");
        assert!(std::fs::read_to_string(d.join("out").join(WAIT_FILE))
            .unwrap()
            .contains("not shown"));
    }

    #[test]
    fn the_way_back_sends_android_nothing_sets_a_bootloader_back_and_says_the_hand_step_otherwise()
    {
        // on Android: nothing
        let (f, d) = bench("back-android", "_b", 0);
        (f.androids_slot_is_read())().unwrap();
        let before = calls(&d, "fastboot");
        (f.way_back())().unwrap();
        assert!(
            !calls(&d, "fastboot").replace(&before, "").contains("-s"),
            "{}",
            calls(&d, "fastboot")
        );
        // in the bootloader on the started slot: Android's slot is set active, then the restart
        let (f, d) = bench("back-fastboot", "_b", 0);
        (f.androids_slot_is_read())().unwrap();
        std::fs::remove_file(d.join("android-up")).unwrap();
        std::fs::write(d.join("in-fastboot"), "").unwrap();
        std::fs::write(d.join("flags.txt"), AFTER_SET_ACTIVE).unwrap();
        (f.way_back())().unwrap();
        let fb = calls(&d, "fastboot");
        let acts: Vec<&str> = fb
            .lines()
            .filter(|l| l.contains("set_active") || l.ends_with(" reboot"))
            .collect();
        assert_eq!(acts, ["-s SER1 set_active b", "-s SER1 reboot"], "{fb}");
        // the flags as found were kept before anything was sent
        assert!(std::fs::read_to_string(d.join("out").join(WAY_BACK_FILE))
            .unwrap()
            .contains("current-slot:a"));
        // in the bootloader already on Android's slot (the flags run 38 left): no set_active, only the restart
        let (f, d) = bench("back-fastboot-own-slot", "_b", 0);
        (f.androids_slot_is_read())().unwrap();
        std::fs::remove_file(d.join("android-up")).unwrap();
        std::fs::write(d.join("in-fastboot"), "").unwrap();
        (f.way_back())().unwrap();
        let fb = calls(&d, "fastboot");
        assert!(!fb.contains("set_active"), "{fb}");
        assert_eq!(
            fb.lines().filter(|l| l.ends_with(" reboot")).count(),
            1,
            "{fb}"
        );
        // in the bootloader with the slot never read (a run stopped before it, or its folder not found): no set_active is guessed, the phone is still started
        let (f, d) = bench("back-fastboot-no-slot", "_b", 0);
        std::fs::remove_file(d.join("android-up")).unwrap();
        std::fs::write(d.join("in-fastboot"), "").unwrap();
        std::fs::write(d.join("flags.txt"), AFTER_SET_ACTIVE).unwrap();
        (f.way_back())().unwrap();
        let fb = calls(&d, "fastboot");
        assert!(!fb.contains("set_active"), "{fb}");
        assert_eq!(
            fb.lines().filter(|l| l.ends_with(" reboot")).count(),
            1,
            "{fb}"
        );
        // neither: left alone for the bound, then the hand step with Android's slot in its command
        let (f, d) = bench("back-away", "_b", 0);
        (f.androids_slot_is_read())().unwrap();
        std::fs::remove_file(d.join("android-up")).unwrap();
        let began = Instant::now();
        let why = (f.way_back())().unwrap_err();
        assert!(
            why.contains("fastboot set_active b && fastboot reboot"),
            "{why}"
        );
        assert!(!calls(&d, "fastboot").contains("set_active"));
        // this run read no tries: the phone was left alone as long as the most tries a bootloader gives could last, not one try's bound
        assert!(f.tries().is_err());
        let (most, one) = (bound(&f.s, MOST_TRIES), bound(&f.s, 1));
        assert_eq!((most, one), (8, 2));
        assert!(began.elapsed().as_secs() >= most, "{:?}", began.elapsed());
        // and with the tries read, their own bound
        std::fs::write(d.join("out").join(TRIES_FILE), "1").unwrap();
        let began = Instant::now();
        (f.way_back())().unwrap_err();
        assert!(began.elapsed().as_secs() < most, "{:?}", began.elapsed());
    }
}
