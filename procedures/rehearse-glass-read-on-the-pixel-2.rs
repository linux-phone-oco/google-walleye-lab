#!/usr/bin/env rust-script
//! The rehearsal of the glass read (item walleye-glass-read-procedure): the frame, the three readings and the side-by-side of procedures/glass-read-on-the-pixel-2.rs, taken from FAKE phones
//! (procedures/steps/src/glass_fake.rs: the DRM state a phone printed, the CRC and status lines in the kernel's own print formats, research walleye-glass-read-kernel-formats). NO PHONE IS REACHED:
//! nothing is booted, no adb, no fastboot, no go. Two fakes: the display image as the kernel's source says it answers, and a kernel without the CRC files. For each the readings are taken as the
//! run takes them, and the signs a fake is known to give are checked - above all that what nothing counted reads "not known yet", never 0: blanked, the CRTC is off and the encoder counts nothing,
//! so the panel's rate while blanked is not known yet; without a capture nothing holds the encoder's interrupt, so the rate is not known yet either. Kept in ~/lab-material/walleye/glass-read-rehearsal-DAY/CASE/.
//! It proves the steps and the reading of the kernel's formats; what the Pixel 2 answers is the keeper's run (item walleye-glass-read-known-case).
//! It reads the module list of the image the run would boot, as the run does, so a list that cannot be expected is refused here first.
//!   procedures/rehearse-glass-read-on-the-pixel-2.rs [--dry-run] [--log FILE]   (its values: device.toml [procedures.rehearse-glass-read-on-the-pixel-2])
//!
//! ```cargo
//! [dependencies]
//! walleye-tries = { path = "steps" }
//! ```

use walleye_tries::boot_image;
use walleye_tries::glass_fake::Phone;
use walleye_tries::glass_read::{GlassRead, BLANKED, LIT, LIT_AGAIN, NOT_KNOWN};
use walleye_tries::lpoco_attended::prelude::*;
use walleye_tries::settings::{Settings, REHEARSE_GLASS_READ_PROCEDURE};

/// The run's own steps from the frame on, against one fake; its readings are kept in the folder `case`.
fn read_three_times(case: &str, settings: &Settings, phone: Phone) -> GlassRead {
    let mut s = settings.clone();
    s.out = s.out.join(case);
    let glass = GlassRead::over(s, phone.connect());
    check_from(&format!("{case}: a still frame is sent and read back equal, and the DSI output is looked for in the DRM state"), "research:walleye-glass-read-kernel-formats",glass.the_still_frame_is_sent_and_the_pipe_is_found());
    check_from(&format!("{case}: lit, the glass is read"), "research:walleye-glass-read-kernel-formats",glass.the_glass_is_read(LIT));
    step(&format!("{case}: blank the glass"), glass.the_blank_state_is_set(4));
    check_from(&format!("{case}: blanked, the same reading"), "research:walleye-glass-read-kernel-formats",glass.the_glass_is_read(BLANKED));
    step(&format!("{case}: unblank the glass"), glass.the_blank_state_is_set(0));
    check_from(&format!("{case}: lit again, the same reading"), "research:walleye-glass-read-kernel-formats",glass.the_glass_is_read(LIT_AGAIN));
    step(&format!("{case}: the three readings side by side, kept"), glass.the_readings_are_set_side_by_side());
    glass
}

fn main() {
    let _run = procedure(REHEARSE_GLASS_READ_PROCEDURE, "google-walleye");
    let image = boot_image::override_from_process_env("display-panel-series").unwrap_or_else(|e| panic!("{e}")); // as the run: WALLEYE_BOOT_IMAGE names another declared test image
    let settings = Settings::for_rehearse_glass_read(image); // every key from device.toml and the image's own module list, read here
    println!("the image the run would boot lists {} display modules", settings.modules.len());

    let image = read_three_times("display-image", &settings, Phone::new());
    check_from("display-image: lit reads 60 vsync per second", "research:walleye-glass-read-kernel-formats",image.the_reading_says(LIT, "vsync_per_second", "60"));
    check_from("display-image: lit again reads 60 vsync per second", "research:walleye-glass-read-kernel-formats",image.the_reading_says(LIT_AGAIN, "vsync_per_second", "60"));
    check_from("display-image: lit, fb0 holds the frame sent", "research:walleye-glass-read-kernel-formats",image.the_reading_says(LIT, "fb0_is_the_frame_sent", "yes"));
    check_from("display-image: lit, the still frame gives one CRC value", "research:walleye-glass-read-kernel-formats",image.the_reading_says(LIT, "crc_distinct_values", "1"));
    check_from("display-image: blanked, the CRTC is off", "research:walleye-glass-read-kernel-formats",image.the_reading_says(BLANKED, "crtc_active", "0"));
    check_from("display-image: blanked, the vsync rate is not known yet, not 0: the encoder does not count with the CRTC off", "research:walleye-glass-read-kernel-formats",image.the_reading_says(BLANKED, "vsync_per_second", NOT_KNOWN));
    check_from("display-image: blanked, the CRC lines are not known yet, not 0", "research:walleye-glass-read-kernel-formats",image.the_reading_says(BLANKED, "crc_lines", NOT_KNOWN));
    check_from("display-image: blanked, fb0 still holds the frame sent", "research:walleye-glass-read-kernel-formats",image.the_reading_says(BLANKED, "fb0_is_the_frame_sent", "yes"));

    let no_crc = read_three_times("kernel-without-crc", &settings, Phone::new().without_crc());
    check_from("kernel-without-crc: the CRC lines are not known yet", "research:walleye-glass-read-kernel-formats",no_crc.the_reading_says(LIT, "crc_lines", NOT_KNOWN));
    check_from("kernel-without-crc: the vsync rate is not known yet either: no capture held the encoder's interrupt", "research:walleye-glass-read-kernel-formats",no_crc.the_reading_says(LIT, "vsync_per_second", NOT_KNOWN));
    check_from("kernel-without-crc: fb0 holds the frame sent all the same", "research:walleye-glass-read-kernel-formats",no_crc.the_reading_says(LIT, "fb0_is_the_frame_sent", "yes"));
}
