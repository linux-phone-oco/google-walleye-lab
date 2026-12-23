#!/usr/bin/env rust-script
//! The osfact display-and-NFC image, both parts read in ONE boot (item walleye-osfact-image-display-and-nfc; decision 2026-11-28-walleye-osfact-parts-join-in-one-build-and-run; the image is the one
//! `osfact pack now` made: the identity-client kernel with NFC built in, B-r5-smmu's dtb with the nfc@28 node, slpi's init with the display-load line and /bin/walleye-nfc-up). The gate, the phone to fastboot, the image from memory
//! (nothing flashed), the shell answering with the image's delay of 5 s; then, in this order (decision 2026-11-28-walleye-osfact-shell-death-told-by-order), the DISPLAY's signs, read as display-smmu-on reads them (every module of the image's own list ok, no iommu.passthrough, no SMMU fault, no rcg warning, no DSI -110,
//! DSI-1 connected, drm initialized, the CRTC's thread) and the NFC's, read as the steps of nfc_boot.rs read them (tests/health/base/nfc-present.sh, the nxp-nci lines, nfc0 opened by walleye-nfc-up, the pins), kept in the run's folder
//! (the NFC's in its nfc/ folder). The phone's uptime is kept after each phone step (uptimes.txt; a shell that stops answering is told with the last uptime it answered), a failed display judgement is given back after the NFC's reads. Then the way back to Android and the previous boot's console from the pstore. No person step: the glass is not looked at. The root is not pushed by this procedure: both parts are in the ramdisk.
//!   procedures/osfact-display-nfc-on-the-pixel-2.rs [--dry-run] [--log FILE]   (its values: device.toml [procedures.osfact-display-nfc-on-the-pixel-2], [images.osfact-display-nfc])
//!
//! ```cargo
//! [dependencies]
//! walleye-tries = { path = "steps" }
//! ```

use walleye_tries::lpoco_attended::{prelude::*, steps};
use walleye_tries::{
    display_smmu::DisplaySmmu,
    nfc_boot::NfcBoot,
    settings::{
        Settings, OSFACT_CLK_SUMMARY_S, OSFACT_DISPLAY_NFC_PROCEDURE, OSFACT_DISPLAY_READ_S, OSFACT_I2CDETECT_S, OSFACT_NFC_READ_S,
        OSFACT_OPEN_S, OSFACT_SHELL_S, OSFACT_STATE_AFTER_S, OSFACT_STATE_BEFORE_S,
    },
    uptime::Held,
};

fn main() {
    let _run = procedure(OSFACT_DISPLAY_NFC_PROCEDURE, "google-walleye");
    let settings = Settings::for_osfact_display_nfc(); // every key from device.toml and the image's own module list, read once for both halves
    let display = DisplaySmmu::new(settings.clone());
    let mut nfc_settings = settings.clone();
    nfc_settings.out = nfc_settings.out.join("nfc"); // the two halves keep files of the same names (dmesg.txt, verdict.txt): each in its own folder
    let nfc = NfcBoot::new(nfc_settings);

    let out = settings.out;
    step("the display half's files of an earlier run are forgotten", move || -> Result<(), String> {
        for name in ["dmesg.txt", "drm.txt", "ps.txt", "drm-state.txt", "panel-driver.txt", "signs.txt", "pstore-console.txt", "uptimes.txt", "dmesg-partial.txt", "dmesg-stall.txt"] {
            let _ = std::fs::remove_file(out.join(name));
        }
        Ok(())
    });
    check_from("the battery is good enough (the NFC half's files of an earlier run are forgotten)", "research:walleye-osfact-display-nfc-image-packed-equal", nfc.battery_is_good());
    check_from("the image is the declared one (sha256)", "research:walleye-osfact-display-nfc-image-packed-equal", display.the_image_is_the_declared_one());
    check_from("UFS is off in the image", "research:walleye-osfact-display-nfc-image-packed-equal", display.ufs_is_off());
    let kernel = display.kernel();
    let ready = steps::phone_ready(&kernel); // built first: a kernel [kernels] test does not list ends the run before the phone is touched
    step("take the phone to fastboot", display.phone_is_in_fastboot());
    run_group(display.the_console_is_owed()); // before the phone is booted: a failed run reads the console of the boot that died in its way back
    run_group(ready); // boots the image the manifest names from memory, nothing flashed, its gadget on the bus
    let lab = display.lab(); // its folder holds uptimes.txt: the phone's uptime after each of the four steps below, or that it did not answer (the shell's death, told by the order)
    let judged = Held::default(); // a display that fails its signs does not hide the NFC's reads of the same boot: its judgement is given back after them
    run_step(Step::new(Kind::Do, "the shell answers and the image has its delay", lab.timed("the shell answers", display.shell_answers_and_the_image_has_its_delay())).within(OSFACT_SHELL_S as u32)); // bounds count in the image's window (device.toml self_reboot_window; its boot_wait is the first)
    // the display is read FIRST, the NFC opened after (decision 2026-11-28-walleye-osfact-shell-death-told-by-order): runs 1 and 2 lost the shell right after the NFC open
    check_from_within(
        "the display is read on this kernel: its signs and the log are kept (judged after the NFC's reads)",
        "research:walleye-display-reset-image-b-r5-tried-signs-vanish",
        OSFACT_DISPLAY_READ_S as u32,
        judged.hold(lab.timed("the display read", display.the_signs_are_read_and_judged())),
    );
    check_from_within("nfc-present is run and the kernel's nxp-nci lines are read and kept", "research:walleye-nfc-image-built", OSFACT_NFC_READ_S as u32, judged.alongside(lab.timed("the nfc read", nfc.the_nfc_is_read())));
    // the open read in five pieces, each with its uptime (decision 2026-11-28-walleye-osfact-check-13-cut-in-one-run; research walleye-osfact-shell-and-nfc-share-what): the cause tested is what the open LEAVES BEHIND (the chip on and polling, gpio92's level-high interrupt),
    // so the state is read before (the control), the open is alone, the state is read right after it (the interrupt count), and i2cdetect and clk_summary (the old suspect, which run 2 answered) come last. The last step answered is where a dead shell stopped; on a dead shell the host's view of the gadget is kept with it.
    check_from_within(
        "the pins and the interrupt count are read before the open (the control)",
        "research:walleye-osfact-shell-and-nfc-share-what",
        OSFACT_STATE_BEFORE_S as u32,
        judged.alongside(lab.timed("the state before the open", nfc.the_state_before_the_open_is_read())),
    );
    check_from_within(
        "nfc0 is opened (the opener's answer is kept)",
        "research:walleye-nfc-clock-and-minus-121",
        OSFACT_OPEN_S as u32,
        judged.alongside(lab.timed("the nfc0 open", nfc.the_nfc0_is_opened())),
    );
    check_from_within(
        "the pins and the interrupt count are read right after the open",
        "research:walleye-osfact-shell-and-nfc-share-what",
        OSFACT_STATE_AFTER_S as u32,
        judged.alongside(lab.timed("the state after the open", nfc.the_state_after_the_open_is_read())),
    );
    check_from_within(
        "i2cdetect reads the bus of the node",
        "research:walleye-nfc-clock-and-minus-121",
        OSFACT_I2CDETECT_S as u32,
        judged.alongside(lab.timed("the i2cdetect read", nfc.the_bus_is_probed())),
    );
    check_from_within(
        "clk_summary is read last, and the five answers are judged",
        "research:walleye-osfact-shell-and-nfc-share-what",
        OSFACT_CLK_SUMMARY_S as u32,
        judged.alongside(lab.timed("the clk_summary read", nfc.the_clock_summary_is_read())),
    );
    check_from(
        &format!("the display was clean on this kernel: all {} modules of the image's own list loaded, no passthrough, no fault, no warning, connected, drm up", display.modules_expected()),
        "research:walleye-display-reset-image-b-r5-tried-signs-vanish",
        judged.give_back(),
    );

    run_group(steps::leave_known_good()); // LAST: the declared way back (device.toml [kernels]), then Android answers
    step("the previous boot's console is read from Android's pstore and judged", display.the_console_is_read_in_the_pstore());
}
