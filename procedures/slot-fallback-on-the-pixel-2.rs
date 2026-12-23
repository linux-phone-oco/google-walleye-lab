#!/usr/bin/env rust-script
//! The slot fall-back as ONE command (item walleye-step-2-fallback-by-retry-count; the stage go walleye-ufs-on-the-base-stage-go, bound (e): every boot falls back by itself):
//! a boot from the spare slot that is left to fail returns to Android by the bootloader's retry count, with nothing sent by the host.
//! The plan is the one `image-install plan` makes beside UFS step 2's for the start left to itself (device.toml's start step says `also_left_to_itself = true`: no lease, no root entered, no host way back;
//! `after = "stay"`); it is taken as made, held to its reviewed dry run, and carried out by the pinned image-install:
//! the same two writes read back (rootfs to system_{other} by Android's dd, boot to boot_{other} by fastboot), {other} made active, the phone started from it, the image's answer waited for.
//! Then NOTHING is sent - no lease, no reboot, no set_active: the image ends its boot by itself at its window, and the phone is only looked at until Android answers adb, within a bound made of
//! the slot's tries - read from what image-install said the bootloader gives the slot after the activation, declared nowhere - and the image's window. Android must run from the slot it ran from before; only then are the slots' flags read in the bootloader (before: at the start; after: here), and the
//! verdict is pass only when they say the started slot's tries are spent (retry count 0, unbootable, not successful) and Android's slot is current, successful and bootable.
//! The way back, whatever ended the run: on Android nothing is sent; in the bootloader Android's slot is set active and started; anywhere else the phone's own fall-back is waited for, then the hand step is said.
//!   procedures/slot-fallback-on-the-pixel-2.rs [--dry-run] [--log FILE]   (its values: device.toml [procedures.slot-fallback-on-the-pixel-2], [images.proven-4-lease])
//!   (or: bin/attended run slot-fallback-on-the-pixel-2 [--dry-run])
//!
//! ```cargo
//! [dependencies]
//! walleye-tries = { path = "steps" }
//! ```

use walleye_tries::lpoco_attended::prelude::*;
use walleye_tries::slot_fallback::SlotFallback;
use walleye_tries::{settings::{Settings, SLOT_FALLBACK_PROCEDURE}, watch};

fn main() {
    let _run = procedure(SLOT_FALLBACK_PROCEDURE, "google-walleye");
    let f = SlotFallback::new(Settings::for_slot_fallback()); // every key from device.toml, read here
    // a real run is watched: whatever ends it, the way back runs after, and sends a phone that is on Android nothing
    let args: Vec<String> = std::env::args().skip(1).collect();
    if watch::watches(&args) {
        watch::watch_the_try(f.way_back());
    }

    check_from("the battery is good enough", "research:walleye-rootfs-boots-run-5-passed", f.battery_is_good());
    check_from("the plan is the one image-install made for the start left to itself, its boot image the declared one, and the pinned image-install's dry run of it is the reviewed one", "research:slot-fallback-left-to-itself", f.the_plan_is_the_packed_one_left_to_itself());
    step("say what to expect, and each outcome", f.the_keeper_is_told());
    step("the slot Android runs from is read by adb", f.androids_slot_is_read());
    check_from("in the bootloader the slots' flags are kept, and Android's slot is current, successful and bootable: it is what the phone falls back to", "research:step-2-run-38-root-boots", f.the_flags_are_read_before());
    step("the phone goes back to Android, where image-install starts", f.android_runs_again());
    step("image-install, given the phone's serial from device.toml [fastboot] serial in the variable the plan names (serial_env), writes the spare slot, makes it active, starts it, hears the image answer - and stays", f.image_install_starts_the_other_slot_and_stays());
    check_from("the tries the bootloader gave the started slot are read from what image-install said after set_active: they bound the wait", "research:slot-fallback-left-to-itself", f.the_tries_are_read());
    check_from("nothing is sent: Android answers by itself within the bound of the slot's tries", "research:walleye-stage2-run4-stops-at-step-21-no-ssh-from-slot-a", f.android_answers_by_itself());
    check_from("Android runs from the slot it ran from before, its boot complete", "research:step-2-run-38-root-boots", f.android_runs_from_its_own_slot());
    step("the slots' flags are read in the bootloader after, and the phone is back on Android", f.the_flags_are_read_after());
    check_from("the flags say the retry count did it: the started slot unbootable with no try left, Android's slot current and good", "research:walleye-stage2-run4-stops-at-step-21-no-ssh-from-slot-a", f.the_flags_say_the_count_did_it());
}
