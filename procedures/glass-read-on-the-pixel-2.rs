#!/usr/bin/env rust-script
//! The glass read by machine, as one command (item walleye-glass-read-procedure, for the run walleye-glass-read-known-case; decision 2026-12-23-walleye-glass-read-by-the-panel-s-own-answer;
//! research walleye-glass-by-machine). The declared display image ([images.display-panel-series], the SMMU-on try's; the one the author saw lit is [images.display-panel-series-defconfig], by WALLEYE_BOOT_IMAGE) is booted
//! once from memory, nothing flashed; the display try's own signs are read first (every module of the image's own list, read from the image file, loaded; the SMMU on, connected, drm up). Then a still frame is sent to /dev/fb0 and read back equal,
//! the DSI output's CRTC and encoder are found in the DRM state, and the glass is read three times over the shell - lit, blanked (`echo 4 > /sys/class/graphics/fb0/blank`), lit again. Each reading:
//! the sha256 of /dev/fb0, the CRTC's CRC lines for `capture` seconds (debugfs crtc-M/crc/data, source auto), the encoder's vsync, underrun and frame-done-timeout counts before and after
//! (debugfs encoder-K/status; the vsync count over the phone's uptime is the panel's tearing-effect rate), the blank state, the CRTC's `active`, and the kernel log's DSI and DPU error lines;
//! and the panel's own answer to DCS 0x0A, where the image's panel driver has the debugfs file power_mode ([images.display-panel-power-mode]; steps/src/panel_power_mode.rs) - else "not known yet".
//! It judges nothing it has not counted: each sign is a number or "not known yet" with what the phone said, and a reading fails only when the phone does not answer.
//! Blanked, the CRTC is off and the kernel's encoder counts no tearing-effect pulse (read in source: steps/src/glass_read.rs): that reading's rate is "not known yet" by construction,
//! and the raw counter beside it (vsync_counter_moved) shows whether the source was read rightly. What the run can show: lit, the rate (60 a second, or about half with no TE at the pingpong) and whether the pipe's CRC gives lines on this command-mode panel.
//! Kept in ~/lab-material/walleye/glass-read-DAY/: the display signs, glass.txt, drm-state.txt, reading-N-LABEL.txt (what the phone printed, whole), signs-N-LABEL.txt, readings.txt (side by side).
//! NO person step: nobody looks, and the reading never says light was seen. A failed step or a panic ends with the way back to Android, then the console read from the pstore.
//!   procedures/glass-read-on-the-pixel-2.rs [--dry-run] [--log FILE]   (its values: device.toml [procedures.glass-read-on-the-pixel-2])
//!   WALLEYE_BOOT_IMAGE=NAME procedures/glass-read-on-the-pixel-2.rs   (another declared display image of [kernels] test: no hand edit of device.toml)
//!
//! ```cargo
//! [dependencies]
//! walleye-tries = { path = "steps" }
//! ```

use walleye_tries::lpoco_attended::{prelude::*, steps};
use walleye_tries::{
    boot_image,
    display_smmu::DisplaySmmu,
    glass_read::{GlassRead, BLANKED, LIT, LIT_AGAIN},
    settings::{Settings, GLASS_READ_PROCEDURE},
};

fn main() {
    let _run = procedure(GLASS_READ_PROCEDURE, "google-walleye");
    let image = boot_image::override_from_process_env("display-panel-series").unwrap_or_else(|e| panic!("{e}")); // WALLEYE_BOOT_IMAGE names another declared test image
    let settings = Settings::for_glass_read(image); // every key from device.toml and the image's own module list, read here
    let display = DisplaySmmu::new(settings.clone());
    let glass = GlassRead::new(settings);

    check_from("the battery is good enough", "research:walleye-display-reset-smmu-on-image-built", display.battery_is_good());
    check_from("the image is the declared one (sha256, ensured from its recipe)", "research:walleye-display-panel-series-run-9-stubbed-dtb-clean", display.the_image_is_the_declared_one());
    check_from("UFS is off in the image", "research:walleye-display-panel-series-run-9-stubbed-dtb-clean", display.ufs_is_off());
    let kernel = display.kernel();
    let ready = steps::phone_ready(&kernel); // built first: a kernel [kernels] test does not list ends the run before the phone is touched
    step("take the phone to fastboot", display.phone_is_in_fastboot());
    run_group(display.the_console_is_owed()); // before the phone is booted: a failed run reads the console of the boot that died in its way back, after Android is up
    run_group(ready); // boots the image the manifest names from memory, nothing flashed, its gadget on the bus
    step("the shell answers and the image has its delay", display.shell_answers_and_the_image_has_its_delay());
    check_from(
        &format!("the display is up as in the image's clean run: all {} modules of the image's own list loaded, no passthrough, no fault, no warning, connected, drm up", display.modules_expected()),
        "research:walleye-display-panel-series-run-9-stubbed-dtb-clean",
        display.the_signs_are_read_and_judged(),
    );
    check_from(
        "a still frame is sent to /dev/fb0 and read back equal, and the DSI output's CRTC and encoder are found in the DRM state",
        "research:walleye-glass-read-kernel-formats",
        glass.the_still_frame_is_sent_and_the_pipe_is_found(),
    );
    check_from("lit: the glass is read - fb0's hash, the CRC lines, the vsync rate, the error counts", "research:walleye-glass-read-kernel-formats", glass.the_glass_is_read(LIT));
    step("blank the glass: 4 to /sys/class/graphics/fb0/blank", glass.the_blank_state_is_set(4));
    check_from("blanked: the same reading", "research:walleye-glass-read-kernel-formats", glass.the_glass_is_read(BLANKED));
    step("unblank the glass: 0 to /sys/class/graphics/fb0/blank", glass.the_blank_state_is_set(0));
    check_from("lit again: the same reading a third time", "research:walleye-glass-read-kernel-formats", glass.the_glass_is_read(LIT_AGAIN));
    step("the three readings are set side by side and kept; nothing is judged", glass.the_readings_are_set_side_by_side());
    run_group(steps::leave_known_good()); // LAST: the declared way back (device.toml [kernels]), then Android answers
    step("the previous boot's console is read from Android's pstore and judged", display.the_console_is_read_in_the_pstore());
}
