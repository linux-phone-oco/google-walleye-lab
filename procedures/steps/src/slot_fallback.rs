//! The slot fall-back (item walleye-step-2-fallback-by-retry-count; the stage go walleye-ufs-on-the-base-stage-go, bound (e): every boot falls back by itself):
//! a boot from the spare slot that is left to fail returns to Android by the bootloader's retry count, with nothing sent by the host.
//!
//! The run is UFS step 2's own plan without its hand-over ([`fallback_plan`]): osfact writes the same two images to the slot Android is not on, makes that slot active, starts it, waits
//! for the image to answer and STAYS - no lease is written, no root is entered, no way back is run. The image (proven-4-lease) ends its boot by itself at its `self_reboot_window`
//! when no lease is ahead (device.toml [images.proven-4-lease]); the bootloader then finds the slot's tries spent and starts Android's slot. The host only looks
//! ([`wait_for_android`], through tests/host/phone-state.sh) until Android answers or the bound ([`bound`]) is over, then reads the slots' flags and judges them ([`the_count_did_it`]).
//!
//! Where each judged value comes from:
//!  - the tries a slot gets from `set_active` (device.toml `tries`, 1 on this phone, not the 7 of Qualcomm's source): research walleye-stage2-forced-way-back-argument-finding, and
//!    fixtures/stage2-run9-slots-after-switch.txt (the flags the phone printed after a set_active a: `slot-retry-count:a:1`);
//!  - the flags a fall-back leaves (the slot left unbootable, retry count 0, not successful; Android's slot current, successful, bootable): research
//!    walleye-stage2-run4-stops-at-step-21-no-ssh-from-slot-a, and research/walleye-bootimage/2026-11-23/rehearsal-6-slots-before.txt, the text the phone printed in that state;
//!  - the flags before (run 38 left slot a at retry count 0, not unbootable, not successful): research/walleye-bootimage/2026-12-13-proven-4-lease-run-38-step-2/slots-after.txt;
//!  - the plan: research/walleye-bootimage/2026-12-13-step-2-plan/install-steps.toml, what osfact's pack wrote for step 2; its dry run without the hand-over: fixtures/slot-fallback-dry-run-reviewed.txt.
//!  - NOT KNOWN YET: that this image's own end at its window is a boot the bootloader counts as failed (runs 4 and 8 fell back after a watchdog reset and after a hold); the run shows it.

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

/// The plan the run takes, made from step 2's, kept in the run's folder.
pub const PLAN_FILE: &str = "fallback-steps.toml";
const DRY_RUN_FILE: &str = "dry-run.txt";
const ANDROID_SLOT_FILE: &str = "android-slot.txt";
const BEFORE_FILE: &str = "slots-before.txt";
const AFTER_FILE: &str = "slots-after.txt";
const INSTALL_LOG_FILE: &str = "install.log.txt";
const WAIT_FILE: &str = "fallback-wait.txt";
const BACK_FILE: &str = "android-back.txt";
const VERDICT_FILE: &str = "verdict.txt";
const WAY_BACK_FILE: &str = "slots-way-back.txt";
/// Where the root a steps plan writes is recorded for its image (`steps_rootfs_sha256`; tools/walleye-proven-image reads the same row).
const TOLD: &str = "tests/host/proven-images.toml";

/// The tables of step 2's plan that are its hand-over: the lease the host keeps, the root's own connection and the root on the partition.
const HAND_OVER: [&str; 3] = ["lease", "root_connection", "partition_root"];

/// The dry run the pinned osfact printed (its release: research fallback-on-the-pin, its dry-run-stripped-plan.txt) of the fall-back plan made from the reviewed step 2 plan, the images' files and
/// sums as `<<NAME.file>>` and `<<NAME.sha256>>`. Its line 9 came with that release (lab-tools #811, osfact/src/slot.rs): after the activation's read back osfact asks the bootloader the
/// activated slot's three flags (`getvar slot-retry-count`, `slot-unbootable`, `slot-successful`), says them and never judges them - reads only, before the start.
const REVIEWED_DRY_RUN: &str = include_str!("../fixtures/slot-fallback-dry-run-reviewed.txt");

/// Seconds between two looks at the phone while it is left alone (a look itself takes up to about 25 s: tests/host/phone-state.sh).
const LOOK_EVERY: Duration = Duration::from_secs(5);

// ---------------------------------------------------------------------------------------------------------------------
// the plan
// ---------------------------------------------------------------------------------------------------------------------

/// Step 2's plan without its hand-over: the same images, the same slot steps (two writes, the activation, the start), the same connection - and no lease, no root to enter, no
/// tool for a host way back; a run that went through every step leaves the device in the image it started (`after = "stay"`). A plan that is not step 2's whole (no start of
/// `{other}` as its last slot step, or one of the hand-over's tables missing) is refused: nothing is guessed about another plan.
pub fn fallback_plan(step_2: &str) -> Result<String, String> {
    let mut plan: toml::Table = step_2
        .parse()
        .map_err(|e| format!("step 2's plan is not TOML: {e}"))?;
    let install = plan
        .get_mut("install")
        .and_then(Value::as_table_mut)
        .ok_or("step 2's plan has no [install]")?;
    let last_start = install
        .get("slot_step")
        .and_then(Value::as_array)
        .and_then(|steps| steps.last())
        .and_then(|last| last.get("start"))
        .and_then(Value::as_str);
    if last_start != Some("{other}") {
        return Err("the plan's last slot step is not `start = \"{other}\"`: it is not step 2's plan, nothing is made from it".into());
    }
    for table in HAND_OVER {
        install.remove(table).ok_or(format!(
            "the plan has no [install.{table}]: it is not step 2's plan, nothing is made from it"
        ))?;
    }
    install
        .get_mut("way_back")
        .and_then(Value::as_table_mut)
        .and_then(|back| back.remove("to_bootloader"))
        .ok_or("the plan has no [install.way_back.to_bootloader]: it is not step 2's plan, nothing is made from it")?;
    install.insert("after".into(), Value::String("stay".into()));
    toml::to_string(&plan).map_err(|e| format!("the fall-back plan cannot be written: {e}"))
}

/// The name of the environment variable the plan says osfact reads the device's serial from (`[install] serial_env`, from device.toml's `[device] serial_env`).
fn serial_env_of(plan: &str) -> Result<String, String> {
    let plan: toml::Table = plan
        .parse()
        .map_err(|e| format!("the fall-back plan is not TOML: {e}"))?;
    plan.get("install")
        .and_then(|i| i.get("serial_env"))
        .and_then(Value::as_str)
        .filter(|name| !name.is_empty())
        .map(str::to_string)
        .ok_or_else(|| "the plan's [install] names no serial_env: osfact would be given no serial, nothing is done".into())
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

/// The dry run osfact printed of `plan` is, line for line, the reviewed one with the plan's images in it: whatever else it says - a lease, a root entered, another
/// partition, a way back run after the last step - is a difference, and a difference is refused.
pub fn dry_run_is_the_reviewed_one(plan: &str, dry_run: &str) -> Done {
    let plan: toml::Table = plan
        .parse()
        .map_err(|e| format!("the fall-back plan is not TOML: {e}"))?;
    let mut want = REVIEWED_DRY_RUN.trim_end().to_string();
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

/// The seconds, from our image's first answer, within which Android must answer by itself: each try of the slot lasts at most the image's window, a restart into the
/// next try takes `start_wait`, and after the last try the bootloader's fall-back and Android's start take `fallback_wait`.
pub fn bound(s: &Settings) -> u64 {
    s.tries * s.self_reboot_window + (s.tries - 1) * s.start_wait + s.fallback_wait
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

/// What the wait saw: the seconds until Android answered and how many times our image was seen started (the start osfact waited for is the first).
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
        "The spare slot is written as in step 2 (the same plan, {plan}), made active and started; then NOTHING is sent: no lease, no hand-over, no reboot, no set_active.\n\
         The image ends its boot by itself {window} s after its start; the bootloader has given the slot {tries} try(s) and must start Android's slot after the last.\n\
         Outcomes: (1) Android answers adb within {bound} s on its own slot, and the flags read after say the started slot is unbootable with retry count 0: a failed boot falls back by the retry count - the stage go's bound (e) is shown.\n\
         (2) Android answers, but the flags differ: the phone came back, not by the count as known - the flags are kept, the step fails, read them before anything else.\n\
         (3) our image is seen started more than {tries} time(s): the count did not end the tries; the phone restarts into our image every {window} s. The way back waits the bound once more, then restarts the image over its shell; if our image still starts: hold power and volume-down until the bootloader shows, then `fastboot set_active ANDROIDS-SLOT && fastboot reboot` (the way back says the slot).\n\
         (4) the phone is found in the bootloader: no slot was started; the way back keeps the flags (slots-way-back.txt), sets Android's slot active when it is not, and starts it, no hand.\n\
         (5) nothing answers within the bound: not known - the way back as in (3); `sh tests/host/phone-state.sh` says where the phone is.\n\
         (6) osfact stops before the start (a write's read-back differs, the activation is not read back): nothing was started; osfact's own way back sets the slot back.",
        plan = s.steps_plan.display(),
        window = s.self_reboot_window,
        tries = s.tries,
        bound = bound(s),
    )
}

#[derive(Clone)]
pub struct SlotFallback {
    s: Rc<Settings>,
    lab: Lab,
    android: Android,
    /// the pinned osfact (a test names a stand-in; a run asks bin/install-osfact.sh)
    osfact: Option<String>,
}

impl SlotFallback {
    pub fn new(s: Settings) -> SlotFallback {
        let s = Rc::new(s);
        let lab = Lab::new(s.clone());
        SlotFallback {
            android: Android::new(s.clone(), lab.clone()),
            lab,
            s,
            osfact: None,
        }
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

    /// The sum of the root the image's steps plan writes, as the lab records it ([`TOLD`]).
    fn told_root(&self) -> Result<String, String> {
        let path = self.s.lab.join(TOLD);
        let told: toml::Table = std::fs::read_to_string(&path)
            .map_err(|e| format!("{}: {e}", path.display()))?
            .parse()
            .map_err(|e| format!("{}: {e}", path.display()))?;
        told.get(&self.s.image_name)
            .and_then(|row| row.get("steps_rootfs_sha256"))
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or(format!(
                "{TOLD} names no steps_rootfs_sha256 for {}: the root the plan writes is tied to nothing",
                self.s.image_name
            ))
    }

    /// The pinned osfact: the program bin/install-osfact.sh installs and names.
    fn osfact(&self) -> Result<String, String> {
        match &self.osfact {
            Some(program) => Ok(program.clone()),
            None => host::script(&self.s.lab.join("bin/install-osfact.sh"), &[], &[]),
        }
    }

    /// `osfact install now --plan` of this run's plan, with `--dry-run` or not; what it printed and whether it ended 0.
    /// osfact reads the phone's serial from the variable the plan names (`serial_env`): it is set here, from device.toml's `[fastboot] serial`, whatever the
    /// caller's environment holds - run 39's try 1 stopped at this step with the variable unset (research slot-fallback-run-39).
    fn install(&self, dry_run: bool) -> Result<host::Said, String> {
        let plan = self.s.out.join(PLAN_FILE);
        let serial_env = std::fs::read_to_string(&plan)
            .map_err(|e| format!("{}: {e}", plan.display()))
            .and_then(|text| serial_env_of(&text))?;
        let mut c = Command::new(self.osfact()?);
        c.args(["install", "now", "--plan"])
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

    /// The fall-back plan is made from step 2's packed plan and kept; the boot image it starts is the declared image by its sha256 (the window the bound counts is that
    /// image's: osfact itself holds the file to this sum before it writes, and reads the partition back); and the pinned osfact's dry run of the plan is the reviewed one.
    /// tools/walleye-proven-image's whole reading of step 2's pack is step 2's own gate, not this run's: it also holds the hand-over's lines, which this plan never sends.
    pub fn the_plan_is_step_2s_without_the_hand_over(&self) -> impl FnOnce() -> Done + 'static {
        let u = self.clone();
        move || {
            let step_2 = std::fs::read_to_string(&u.s.steps_plan)
                .map_err(|e| format!("{}: {e}", u.s.steps_plan.display()))?;
            let plan = fallback_plan(&step_2)?;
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
            let told = u.told_root()?;
            if sum != told {
                return Err(format!(
                    "the plan's root {file} has the sha256 {sum}, not the steps_rootfs_sha256 {TOLD} names for {} ({told}): nothing is done",
                    u.s.image_name
                ));
            }
            u.lab.save(PLAN_FILE, &plan)?;
            let said = u.install(true)?;
            u.lab.save(DRY_RUN_FILE, &said.text)?;
            if !said.ok {
                return Err(format!(
                    "osfact refuses the fall-back plan: {}",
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

    /// Out of the bootloader to Android again: osfact starts from Android, as in run 38.
    pub fn android_runs_again(&self) -> impl FnOnce() -> Done + 'static {
        let lab = self.lab.clone();
        move || {
            lab.fastboot_reboot();
            lab.android_is_back()
        }
    }

    /// The one act on the phone: osfact carries the plan out - two writes read back, the activation read back, the start, the image's answer - and stays.
    pub fn osfact_starts_the_other_slot_and_stays(&self) -> impl FnOnce() -> Done + 'static {
        let u = self.clone();
        move || {
            crate::watch::phone_is_touched();
            let said = u.install(false)?;
            u.lab.save(INSTALL_LOG_FILE, &said.text)?;
            println!("{}", said.text);
            if said.ok {
                Ok(())
            } else {
                Err(format!("osfact install ended with a failure ({INSTALL_LOG_FILE} in the run's folder): {}", host::last_line(&said.text)))
            }
        }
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
            let (bound, began) = (bound(&u.s), Instant::now());
            println!("  the phone is sent nothing for up to {bound} s: only looked at");
            let waited = wait_for_android(
                u.s.tries,
                bound,
                &mut || u.look(),
                &mut || began.elapsed().as_secs(),
                &mut || std::thread::sleep(LOOK_EVERY),
            );
            let said = match &waited {
                Ok(w) => format!("Android answered adb {} s after our image's start, by itself; our image was seen started {} time(s) of {} tries; the bound was {bound} s", w.seconds, w.starts, u.s.tries),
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
            if u.lab.android_within(bound(&u.s), LOOK_EVERY).is_ok() {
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

    /// What osfact's pack wrote for UFS step 2 (the reviewed plan's source).
    const STEP_2_PLAN: &str = include_str!(
        "../../../research/walleye-bootimage/2026-12-13-step-2-plan/install-steps.toml"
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

    #[test]
    fn the_fallback_plan_is_step_2s_but_for_the_hand_over_and_the_stay() {
        let (made, step_2) = (
            install_of(&fallback_plan(STEP_2_PLAN).unwrap()),
            install_of(STEP_2_PLAN),
        );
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
                "after",
                "android",
                "connection",
                "device",
                "from_android",
                "image",
                "serial_env",
                "slot_step",
                "way_back"
            ]
        );
        assert_eq!(made["after"].as_str(), Some("stay"));
        assert_eq!(step_2["after"].as_str(), Some("way-back"));
        let mut back = step_2["way_back"].as_table().unwrap().clone();
        assert!(back.remove("to_bootloader").is_some());
        assert_eq!(made["way_back"].as_table().unwrap(), &back);
        // everything else is step 2's, key for key: the images, the four slot steps, the connection, Android's values
        let rest = |t: &toml::Table| -> Vec<(String, Value)> {
            t.iter()
                .filter(|(k, _)| {
                    !GONE.contains(&k.as_str()) && !["after", "way_back"].contains(&k.as_str())
                })
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect()
        };
        assert_eq!(rest(&made), rest(&step_2));
        assert_eq!(made["slot_step"].as_array().unwrap().len(), 4);
    }

    #[test]
    fn a_plan_that_is_not_step_2s_whole_is_refused() {
        // the fall-back plan itself has no hand-over left to take out
        let made = fallback_plan(STEP_2_PLAN).unwrap();
        assert!(fallback_plan(&made)
            .unwrap_err()
            .contains("[install.lease]"));
        // a plan of writes and an activation starts nothing
        let no_start = STEP_2_PLAN.replace("start = \"{other}\"", "activate = \"{other}\"");
        assert!(fallback_plan(&no_start)
            .unwrap_err()
            .contains("last slot step"));
        assert!(fallback_plan("x = 1").unwrap_err().contains("no [install]"));
    }

    /// The reviewed dry run with step 2's own images in it, as the pinned osfact printed it (research fallback-on-the-pin).
    fn printed() -> String {
        REVIEWED_DRY_RUN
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

    /// What the pinned osfact printed of the fall-back plan, and that plan: research fallback-on-the-pin, captured on the lab host with no phone.
    const PIN_DRY_RUN: &str = include_str!(
        "../../../research/walleye-bootimage/2026-12-20-slot-fallback-on-the-pin/dry-run-stripped-plan.txt"
    );
    const PIN_PLAN: &str = include_str!(
        "../../../research/walleye-bootimage/2026-12-20-slot-fallback-on-the-pin/stripped-plan.toml.txt"
    );

    #[test]
    fn the_pinned_osfacts_own_dry_run_is_the_reviewed_one() {
        dry_run_is_the_reviewed_one(PIN_PLAN, PIN_DRY_RUN).unwrap();
        // the capture is of the plan this file makes from step 2's: the same tables, key for key
        let made: toml::Table = fallback_plan(STEP_2_PLAN).unwrap().parse().unwrap();
        assert_eq!(made, PIN_PLAN.parse::<toml::Table>().unwrap());
        // the line the pin added (lab-tools osfact/src/slot.rs, #811, after the activation's read back): three getvars of the activated slot's
        // flags, read and said, never judged and never a write - the reviewed text holds it at its place, between the activation's read back and the start
        let lines: Vec<&str> = REVIEWED_DRY_RUN.lines().collect();
        assert!(lines[7].starts_with(
            "read back: `fastboot -s $WALLEYE_SERIAL getvar current-slot` names {other}"
        ));
        assert!(
            lines[8].starts_with("the tries the bootloader gives {other}, said and never judged:")
        );
        assert!(lines[9].starts_with("start from {other} (fastboot):"));
    }

    #[test]
    fn the_dry_run_is_held_to_the_reviewed_one_line_for_line() {
        let plan = fallback_plan(STEP_2_PLAN).unwrap();
        dry_run_is_the_reviewed_one(&plan, &printed()).unwrap();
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
        assert!(dry_run_is_the_reviewed_one(&plan, &lease)
            .unwrap_err()
            .contains("line 17"));
        // the text reviewed before the pin (no line for the tries asked after the activation) is a line less: refused where the pin says them
        let before_the_pin = printed()
            .lines()
            .filter(|l| !l.starts_with("the tries the bootloader gives"))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(dry_run_is_the_reviewed_one(&plan, &before_the_pin)
            .unwrap_err()
            .contains("line 9"));
        let erased = printed().replace("set_active {other}", "erase system_{other}");
        assert!(dry_run_is_the_reviewed_one(&plan, &erased)
            .unwrap_err()
            .contains("line 7"));
        let short = printed().lines().take(9).collect::<Vec<_>>().join("\n");
        assert!(dry_run_is_the_reviewed_one(&plan, &short)
            .unwrap_err()
            .contains("line 10"));
    }

    #[test]
    fn the_bound_is_the_tries_windows_the_restarts_between_and_the_fall_back() {
        let mut s = Settings::stand_in(Try::SlotFallback);
        assert_eq!(
            (s.tries, s.self_reboot_window, s.start_wait, s.fallback_wait),
            (1, 180, 60, 420)
        );
        assert_eq!(bound(&s), 180 + 420);
        s.tries = 3;
        assert_eq!(bound(&s), 3 * 180 + 2 * 60 + 420);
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
    fn the_tries_declared_are_the_count_the_phone_printed_after_a_set_active() {
        let s = Settings::stand_in(Try::SlotFallback);
        assert_eq!(
            flags_of(AFTER_SET_ACTIVE)["slot-retry-count:a"],
            s.tries.to_string()
        );
        // and this lab's device.toml declares that count
        let manifest: toml::Table = include_str!("../../../device.toml").parse().unwrap();
        let own = &manifest["procedures"]["slot-fallback-on-the-pixel-2"];
        assert_eq!(own["tries"].as_integer(), Some(1));
        // the window is the image's own, and the plan is the pack of that image
        let image = own["image"].as_str().unwrap();
        assert!(manifest["images"][image]
            .get("self_reboot_window")
            .is_some());
        assert!(own["plan"]
            .as_str()
            .unwrap()
            .ends_with(&format!("/{image}/pack/install-steps.toml")));
    }

    /// A lab of stand-ins in a folder of its own: an adb that says Android's slot `suffix` (and `device` while `android-up` exists), a fastboot that lists the phone while
    /// `in-fastboot` exists and prints `flags.txt` for getvar all, an osfact that prints the reviewed dry run and ends `install_ends` on a real install, and a
    /// phone-state.sh that prints the verdict in `state.txt`. Every call is kept in NAME.calls.
    fn bench(name: &str, suffix: &str, install_ends: u8) -> (SlotFallback, PathBuf) {
        let d = std::env::temp_dir().join(format!("wt-fallback-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("tests/host")).unwrap();
        std::fs::write(d.join("device.toml"), "[fastboot]\nserial = \"SER1\"\n").unwrap();
        std::fs::write(d.join("install-steps.toml"), STEP_2_PLAN).unwrap();
        std::fs::write(d.join("dry-run.txt"), printed()).unwrap();
        std::fs::write(d.join("flags.txt"), AFTER_RUN_38).unwrap();
        std::fs::write(d.join("state.txt"), "verdict android adb says device").unwrap();
        let at = d.display();
        executable(&d.join("adb"), &format!("#!/bin/sh\necho \"$@\" >> {at}/adb.calls\ncase \"$3 $4\" in 'get-state '*) [ -e {at}/android-up ] && echo device || exit 1;; 'shell getprop ro.boot.slot_suffix') echo {suffix};; 'shell getprop ro.boot.bootreason') echo reboot;; 'shell getprop sys.boot_completed') echo 1;; 'reboot bootloader') rm -f {at}/android-up; touch {at}/in-fastboot;; esac\n"));
        executable(&d.join("fastboot"), &format!("#!/bin/sh\necho \"$@\" >> {at}/fastboot.calls\ncase \"$1 $3\" in devices*) [ -e {at}/in-fastboot ] && printf 'SER1\\tfastboot\\n';; '-s getvar') cat {at}/flags.txt >&2;; '-s reboot') rm -f {at}/in-fastboot; touch {at}/android-up;; esac\nexit 0\n"));
        std::fs::write(d.join("refused.txt"), REFUSED_WITHOUT_A_SERIAL).unwrap();
        executable(&d.join("osfact"), &format!("#!/bin/sh\necho \"$@\" >> {at}/osfact.calls\ncase \"$*\" in *--dry-run) cat {at}/dry-run.txt;; *) name=$(sed -n 's/^serial_env = \"\\(.*\\)\"$/\\1/p' \"$4\"); eval \"serial=\\${{$name:-}}\"; [ -n \"$serial\" ] || {{ cat {at}/refused.txt; exit 1; }}; echo \"$serial\" > {at}/osfact.serial; echo 'wait for the connection 172.16.43.1:23: answered'; exit {install_ends};; esac\n"));
        executable(
            &d.join("tests/host/phone-state.sh"),
            &format!("#!/bin/sh\necho look >> {at}/looks.calls\ncat {at}/state.txt\n"),
        );
        executable(&d.join("tests/host/idle-android.sh"), &format!("#!/bin/sh\n[ -e {at}/android-up ] && echo 'pass walleye-idle-android host up' || {{ echo 'fail walleye-idle-android host not up'; exit 1; }}\n"));
        let mut s = Settings::stand_in(Try::SlotFallback);
        s.lab = d.clone();
        s.out = d.join("out");
        s.steps_plan = d.join("install-steps.toml");
        s.adb = d.join("adb").to_string_lossy().into_owned();
        s.fastboot = d.join("fastboot").to_string_lossy().into_owned();
        (s.back_wait, s.fallback_wait, s.self_reboot_window) = (1, 1, 1);
        // [images.proven-4-lease]'s sha256, which step 2's plan names for its boot image
        s.image_sha256 = "9cc8c10a657bf7f4cc739731ac7f167e5a118170a182218ee3bebcbbe5033383".into();
        // the lab's row for the root step 2's plan writes (tests/host/proven-images.toml [proven-4-lease]), under the stand-in image's name
        std::fs::write(
            d.join(TOLD),
            format!("[{}]\nsteps_rootfs_sha256 = \"8b06d4865d02f80009c859e645b166ba22ca4b93ac874caaa54941fe39ac8778\"\n", s.image_name),
        )
        .unwrap();
        // no image's shell answers on the stand-in lab: the way back's shell legs find a port that hangs up
        s.port = crate::phone::fake::closed();
        let mut f = SlotFallback::new(s);
        f.osfact = Some(d.join("osfact").to_string_lossy().into_owned());
        std::fs::write(d.join("android-up"), "").unwrap();
        (f, d)
    }

    fn calls(d: &std::path::Path, of: &str) -> String {
        std::fs::read_to_string(d.join(format!("{of}.calls"))).unwrap_or_default()
    }

    #[test]
    fn the_whole_walk_passes_on_a_phone_that_falls_back_and_only_osfact_and_the_reads_act_on_it() {
        let (f, d) = bench("walk", "_b", 0);
        (f.the_plan_is_step_2s_without_the_hand_over())().unwrap();
        (f.androids_slot_is_read())().unwrap();
        (f.the_flags_are_read_before())().unwrap();
        (f.android_runs_again())().unwrap();
        (f.osfact_starts_the_other_slot_and_stays())().unwrap();
        let (adb_before, fastboot_before) = (calls(&d, "adb"), calls(&d, "fastboot"));
        (f.android_answers_by_itself())().unwrap();
        // the wait sent the phone nothing: no adb call, no fastboot call, one look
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
        // osfact was asked twice, for the same plan of this run: the dry run, then the install
        let plan = d.join("out").join(PLAN_FILE);
        assert_eq!(
            calls(&d, "osfact"),
            format!(
                "install now --plan {p} --dry-run\ninstall now --plan {p}\n",
                p = plan.display()
            )
        );
        // osfact was given the phone's serial as device.toml says it, whatever the caller's environment held
        assert_eq!(
            std::fs::read_to_string(d.join("osfact.serial")).unwrap(),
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
        let why = (f.the_plan_is_step_2s_without_the_hand_over())().unwrap_err();
        assert!(why.contains("is not the reviewed dry run's"), "{why}");
        assert_eq!(calls(&d, "adb"), "");
        assert_eq!(calls(&d, "fastboot"), "");
        // and a plan whose boot image is not the declared one is refused before osfact is asked anything
        let (f, d) = bench("other-image", "_b", 0);
        let other = STEP_2_PLAN.replace("9cc8c10a", "00000000");
        std::fs::write(d.join("install-steps.toml"), other).unwrap();
        let why = (f.the_plan_is_step_2s_without_the_hand_over())().unwrap_err();
        assert!(why.contains("not [images.b-a5]'s 9cc8c10a"), "{why}");
        assert_eq!(calls(&d, "osfact"), "");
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
    fn a_plan_whose_root_is_not_the_recorded_one_is_refused_before_osfact_is_asked() {
        let (f, d) = bench("other-root", "_b", 0);
        let other = STEP_2_PLAN.replace("8b06d486", "00000000");
        std::fs::write(d.join("install-steps.toml"), other).unwrap();
        let why = (f.the_plan_is_step_2s_without_the_hand_over())().unwrap_err();
        assert!(
            why.contains("not the steps_rootfs_sha256") && why.contains("(8b06d486"),
            "{why}"
        );
        assert_eq!(calls(&d, "osfact"), "");
        // and a lab that records no root for the image ties the plan's root to nothing
        std::fs::write(d.join(TOLD), "[another]\n").unwrap();
        let why = (f.the_plan_is_step_2s_without_the_hand_over())().unwrap_err();
        assert!(
            why.contains("names no steps_rootfs_sha256 for b-a5"),
            "{why}"
        );
        // this lab's own row for the declared image is the root step 2's plan writes
        let manifest: toml::Table = include_str!("../../../device.toml").parse().unwrap();
        let image = manifest["procedures"]["slot-fallback-on-the-pixel-2"]["image"]
            .as_str()
            .unwrap();
        let told: toml::Table = include_str!("../../../tests/host/proven-images.toml")
            .parse()
            .unwrap();
        let plan: toml::Table = STEP_2_PLAN.parse().unwrap();
        assert_eq!(
            told[image]["steps_rootfs_sha256"].as_str(),
            Some(image_of(&plan, "rootfs").unwrap().1.as_str())
        );
    }

    #[test]
    fn the_declared_image_is_the_one_step_2s_plan_starts() {
        let manifest: toml::Table = include_str!("../../../device.toml").parse().unwrap();
        let image = manifest["procedures"]["slot-fallback-on-the-pixel-2"]["image"]
            .as_str()
            .unwrap();
        let plan: toml::Table = STEP_2_PLAN.parse().unwrap();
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
        assert_eq!(calls(&d, "osfact"), "");
    }

    #[test]
    fn the_serial_is_given_in_the_variable_the_plan_names_and_a_lab_without_one_stops_at_the_plan()
    {
        assert_eq!(
            serial_env_of(&fallback_plan(STEP_2_PLAN).unwrap()).unwrap(),
            "WALLEYE_SERIAL"
        );
        let why = serial_env_of("[install]\ndevice = \"google-walleye\"\n").unwrap_err();
        assert!(why.contains("names no serial_env"), "{why}");
        // a device.toml that names no serial stops the plan's check, before osfact is asked anything and before the phone is touched
        let (f, d) = bench("no-serial", "_b", 0);
        std::fs::write(d.join("device.toml"), "[fastboot]\n").unwrap();
        let why = (f.the_plan_is_step_2s_without_the_hand_over())().unwrap_err();
        assert!(why.contains("no serial in"), "{why}");
        assert_eq!(calls(&d, "osfact"), "");
        // the name is the plan's, not this code's: a plan that names another variable has the serial given in that one (the stand-in reads the name as osfact does, from the plan)
        let (f, d) = bench("other-name", "_b", 0);
        std::fs::create_dir_all(d.join("out")).unwrap();
        let other = fallback_plan(STEP_2_PLAN)
            .unwrap()
            .replace("\"WALLEYE_SERIAL\"", "\"SPARE_PHONE_SERIAL\"");
        std::fs::write(d.join("out").join(PLAN_FILE), other).unwrap();
        assert!(f.install(false).unwrap().ok);
        assert_eq!(
            std::fs::read_to_string(d.join("osfact.serial")).unwrap(),
            "SER1\n"
        );
    }

    #[test]
    fn an_install_that_fails_and_a_phone_that_never_answers_stop_their_steps() {
        let (f, d) = bench("fails", "_b", 1);
        (f.the_plan_is_step_2s_without_the_hand_over())().unwrap();
        let why = (f.osfact_starts_the_other_slot_and_stays())().unwrap_err();
        assert!(why.contains("ended with a failure"), "{why}");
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
        let why = (f.way_back())().unwrap_err();
        assert!(
            why.contains("fastboot set_active b && fastboot reboot"),
            "{why}"
        );
        assert!(!calls(&d, "fastboot").contains("set_active"));
    }
}
