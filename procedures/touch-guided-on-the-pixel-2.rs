#!/usr/bin/env rust-script
//! The guided touch test (item walleye-touch-guided-test; decision 2026-12-01-walleye-touch-on-the-composed-base-guided-on-screen).
//! One command: the gate, the call to the author's phone (the test is coming; asked while the phone is still on Android, never inside the image's own 180 s), the boot, the reader open and showing EVENTS-READY, THEN the phone's own screen (drawn on its framebuffer, capitals 8 mm tall, touch_words) asks the author
//! for one touch at a time - each corner, then a left-to-right swipe - and the touch node's events say whether he did it; each
//! step's pass or fail is shown on the glass and saved. The author needs only the glass. Then the count and the way back.
//! The picture owns the glass, measured: the framebuffer console is unbound before the first frame, and after each screen a kernel log line is written and
//! the framebuffer is hashed on the phone, equal to the frame sent (glass.txt; procedures/steps/src/touch_glass.rs).
//!   procedures/touch-guided-on-the-pixel-2.rs [--dry-run] [--log FILE]      (its values: device.toml [procedures.touch-guided-on-the-pixel-2], keys listed in procedures/steps/src/settings.rs)
//!   WALLEYE_BOOT_IMAGE=NAME procedures/touch-guided-on-the-pixel-2.rs      (another declared test image, the composed base's included)
//!
//! ```cargo
//! [dependencies]
//! walleye-tries = { path = "steps" }
//! ```
// SPDX-License-Identifier: MIT OR Apache-2.0

use walleye_tries::lpoco_attended::{prelude::*, steps};
use walleye_tries::{boot_image, settings::{Settings, TOUCH_GUIDED_PROCEDURE}, touch::Touch};

fn main() {
    let _run = procedure(TOUCH_GUIDED_PROCEDURE, "google-walleye");
    let image = boot_image::override_from_process_env("z21").unwrap_or_else(|e| panic!("{e}"));
    let guided = Touch::new(Settings::for_touch_guided(image));

    check_from("the battery is good enough", "research:walleye-z21-built", guided.battery_is_good());
    check_from("the image is the declared one", "research:walleye-z21-built", guided.image_is_the_declared_one());
    check_from("UFS is off in the image", "research:walleye-z21-built", guided.ufs_is_off());
    confirm(&guided.coming_text()); // BEFORE the phone leaves Android: the author is called on his phone (the test is coming, about when, what comes first on the glass). The image restarts itself 180 s after its boot and its init has no hold, so his answer is never waited for inside that window (run 30); no answer here leaves the phone on Android, nothing to undo
    step("take the phone to fastboot", guided.phone_is_in_fastboot());
    let kernel = guided.kernel();
    run_group(steps::phone_ready(&kernel));
    check_from("the phone's dmesg is saved", "research:walleye-z21-built", guided.dmesg_is_saved());
    check_from("the touch controller is listed", "research:walleye-z21-touch-events-pass", guided.touch_device_is_listed());
    check_from("the reader's window is long enough", "research:walleye-z21-touch-events-window-missed", guided.window_is_long_enough());
    step("start the touch reader", guided.guided_reader_is_started());
    check_from("the reader shows EVENTS-READY", "research:walleye-z21-touch-events-pass", guided.reader_shows_events_ready());
    check_from("the glass asks and the touches answer", "research:walleye-z21-touch-events-pass", guided.author_is_guided_on_the_glass());
    step("wait for the reader's window to close", guided.window_has_closed());
    check_from("a touch made events", "research:walleye-z21-touch-events-pass", guided.events_are_counted());
    run_group(steps::leave_known_good()); // LAST: the declared way back, then Android answers
}
