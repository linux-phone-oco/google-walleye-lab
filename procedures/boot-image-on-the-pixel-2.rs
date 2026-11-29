#!/usr/bin/env rust-script
//! The named image boot as ONE command (item walleye-boot-named-image-procedure; research walleye-board-image-first-boot-boots-shell-and-gadget, run by hand for want of this; decision 2026-11-19-walleye-attended-tries-one-command):
//! from Android the phone is taken to its bootloader and the test image NAME ([images.NAME], listed in [kernels] test) is booted ONCE from memory - nothing flashed by this procedure
//! (steps::phone_ready(NAME), `fastboot boot`). Over the image's shell the lab reads the base health: the gadget and shell answer, the kernel log's oops/panic/BUG lines are counted (one stops the run),
//! the power supplies are listed (none is an answer, said, not a fault); the reads are kept in the run's folder (read.txt, dmesg.txt, verdict.txt). Then steps::leave_known_good, last.
//! The image is chosen by the environment, declared once with argenv (the runner refuses a flag of its own): WALLEYE_BOOT_IMAGE=NAME.
//!   WALLEYE_BOOT_IMAGE=board procedures/boot-image-on-the-pixel-2.rs [--dry-run] [--log FILE]   (its values: device.toml [procedures.boot-image-on-the-pixel-2], [images.NAME])
//!   (or: WALLEYE_BOOT_IMAGE=board bin/attended run boot-image-on-the-pixel-2 [--dry-run])
//!
//! ```cargo
//! [dependencies]
//! walleye-tries = { path = "steps" }
//! ```
// SPDX-License-Identifier: MIT OR Apache-2.0

use walleye_tries::boot_image::BootImage;
use walleye_tries::lpoco_attended::{prelude::*, steps};
use walleye_tries::{settings::BOOT_IMAGE_PROCEDURE, watch};

fn main() {
    let _run = procedure(BOOT_IMAGE_PROCEDURE, "google-walleye");
    let b = BootImage::from_env(std::env::args().any(|a| a == "--dry-run")).unwrap_or_else(|e| {
        eprintln!("boot image on the Pixel 2: {e}");
        std::process::exit(1)
    }); // the name from WALLEYE_BOOT_IMAGE, every key from device.toml, read here
    // a real run is watched: whatever ends it (an unread shell, a failed check, Ctrl-C), the way back runs after, so the phone never stays on the RAM image
    let args: Vec<String> = std::env::args().skip(1).collect();
    if watch::watches(&args) {
        watch::watch_the_try(b.way_back());
    }

    check_from("the battery is good enough", "research:walleye-rootfs-boots-run-5-passed", b.battery_is_good());
    check_from("the image is the declared one, built, and UFS is off in it", "research:walleye-board-image-first-boot-boots-shell-and-gadget", b.the_image_is_the_declared_ufs_off_image());
    step("say what to expect", b.author_is_told());
    step("take the phone to fastboot", b.phone_is_in_fastboot());
    run_group(steps::phone_ready(b.kernel())); // boots [images.NAME] from memory, nothing flashed, its gadget on the bus, the shell answering
    check_from("the gadget is up and the shell answers at walleye's address", "research:walleye-board-image-first-boot-boots-shell-and-gadget", b.the_gadget_is_up());
    check_from("the kernel log has no oops, panic or BUG; the power supplies are listed and the answer is kept", "research:walleye-ufs-root-kernel-text-2026-11-25", b.the_base_is_read());
    run_group(steps::leave_known_good()); // LAST: the declared way back (device.toml [kernels]), then Android answers
}
