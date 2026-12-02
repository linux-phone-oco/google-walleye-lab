#!/usr/bin/env rust-script
//! The proven/1 health run as ONE command (item walleye-proven-list; decision 2026-11-29-walleye-kernel-work-in-topics-one-proven-list; research walleye-proven-1-image-built, walleye-proven-1-image-run-boots-clean):
//! from Android the phone is taken to its bootloader and the image of the list proven ([images.proven-1]: UFS off by the gate, the osfact root with the health suite) is booted ONCE from memory -
//! nothing flashed by this procedure (steps::phone_ready(proven-1), `fastboot boot`). Over the image's shell the lab runs its own health checks from the lab's copies, tests/health/base/kernel-from-proven-list.sh and
//! display-boot-clean.sh, each as its OWN short command, the lib once before them (one line of 1.3 kB was not answered in the first run; the image restarts itself after its window), and keeps each `pass|fail|skip TEST COMPONENT detail` line in the run's folder (checks.txt, dmesg.txt). Then the root's own
//! suite is read - rc-status and /var/lib/lpoco-health, until its report is there or the window is nearly over - and kept (root.txt); it is not judged here, and what it does not say is not known yet.
//! The verdict is pass only when every check run said pass; a skip or a missing line is not known yet, never a pass. There is no touch health check yet (tests/health has none): the verdict says so.
//! Then steps::leave_known_good, last. A run whose verdict is not a pass stops at the verdict step, the evidence kept; the watching parent then runs the way back.
//!   procedures/proven-1-health-on-the-pixel-2.rs [--dry-run] [--log FILE]   (its values: device.toml [procedures.proven-1-health-on-the-pixel-2], [images.proven-1])
//!   (or: bin/attended run proven-1-health-on-the-pixel-2 [--dry-run])
//!   WALLEYE_BOOT_IMAGE=proven-2 bin/attended run proven-1-health-on-the-pixel-2   (a later list's image, declared in device.toml: no hand edit)
//!
//! ```cargo
//! [dependencies]
//! walleye-tries = { path = "steps" }
//! ```
// SPDX-License-Identifier: MIT OR Apache-2.0

use walleye_tries::lpoco_attended::{prelude::*, steps};
use walleye_tries::proven_health::ProvenHealth;
use walleye_tries::{boot_image, settings::{Settings, PROVEN_HEALTH_PROCEDURE}, watch};

fn main() {
    let _run = procedure(PROVEN_HEALTH_PROCEDURE, "google-walleye");
    let image = boot_image::override_from_process_env("proven-1").unwrap_or_else(|e| panic!("{e}")); // WALLEYE_BOOT_IMAGE names another declared test image, e.g. proven-2
    let b = ProvenHealth::new(Settings::for_proven_health(image)); // every key from device.toml, read here
    // a real run is watched: whatever ends it (an unread shell, a failed check, Ctrl-C), the way back runs after, so the phone never stays on the RAM image
    let args: Vec<String> = std::env::args().skip(1).collect();
    if watch::watches(&args) {
        watch::watch_the_try(b.way_back());
    }

    check_from("the battery is good enough", "research:walleye-rootfs-boots-run-5-passed", b.battery_is_good());
    check_from("the image is the declared one, built, and UFS is off in it", "research:walleye-proven-1-image-built", b.the_image_is_the_declared_ufs_off_image());
    step("say what to expect", b.author_is_told());
    step("take the phone to fastboot", b.phone_is_in_fastboot());
    let kernel = b.kernel();
    run_group(steps::phone_ready(&kernel)); // boots [images.proven-1] (or the image WALLEYE_BOOT_IMAGE names) from memory, nothing flashed, its gadget on the bus, the shell answering
    check_from("the gadget is up under the roof's serial and the shell answers at walleye's address", "research:walleye-proven-1-image-run-boots-clean", b.the_gadget_is_up());
    check_from("the health checks are run over the shell, each as its own short command, and each health line is kept (what a command that does not answer printed is kept too)", "research:walleye-proven-1-image-run-boots-clean", b.the_health_checks_are_run());
    check_from("the root's own suite is read and kept (rc-status, /var/lib/lpoco-health), judged by nothing but what it says", "research:walleye-proven-1-image-run-boots-clean", b.the_roots_own_suite_is_read());
    check_from("the verdict is pass: every check run said pass; a skip or a missing line is not known yet", "research:walleye-proven-1-image-built", b.the_verdict_is_pass());
    run_group(steps::leave_known_good()); // LAST: the declared way back (device.toml [kernels]), then Android answers
}
