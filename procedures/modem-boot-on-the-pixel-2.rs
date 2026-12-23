#!/usr/bin/env rust-script
//! The modem boot as ONE command (item walleye-modem-firmware-push-procedure, for the try walleye-try-modem-mss; research walleye-modem-image-built; decision 2026-11-27-walleye-modem-firmware-is-pushed-not-packed):
//! from Android the phone is taken to its bootloader and the modem image ([images.modem-defconfig]: UFS off by the gate, the modem drivers as modules, static rmtfs, qrtr-ns, diag-router and tqftpserv, the modem's storage copies, no firmware) is booted ONCE
//! from memory - nothing flashed, no slot changed. Over the image's USB network (172.16.43.1) the lab starts `firmware-recv` on its telnet, pushes the firmware tar (the procedure table's firmware, its sha256 checked
//! first) to port 9000, runs `modem-up`, and reads twice - inside 12 s of the modem's first up and again once the phone has been up 120 s - diag-router's own state, every remoteproc's state, the kernel's modem lines, the daemons' timed logs and qrtr-lookup, all inside the init's 180 s window; the answer, whatever it is, is kept in the
//! run's folder (push.txt, modem-up.txt, read-first.txt, daemon-logs-first.txt, verdict-first.txt, read.txt, dmesg.txt, daemon-logs.txt, verdict.txt) for the research row. Then the way back is the shared one (`reboot -f` on the image's shell, `fastboot reboot`); the card,
//! the boot chain and the slots' flags are read before and after and must be equal.
//! Between ModemManager's list and the second read the modem's state is read, nothing set (item walleye-modem-mode-reads-built, decision 2026-12-23-walleye-modem-read-mode-and-chosen-radio): its operating mode
//! (operating-mode-first.txt, asked again in the second read and judged there by tests/health/base/modem-up.sh's modem-operating-mode), its bands, capabilities, SIM slots and system info (qmi-state.txt, private) and /chosen/radio as hex (chosen-radio.txt).
//! After that state read and before the second read ONE thing is written to the modem (item walleye-modem-set-mode-step, decision 2026-12-23-walleye-modem-mode-is-ours-to-set): its operating mode set once to low-power and read,
//! then once to online and read with the serving system and the signal; qmicli's own answers are kept (set-mode.txt, private) and the outcome (a) to (e) in set-mode-outcome.txt and verdict.txt. The mode is NOT SET BACK: the way back's restart
//! resets it (the modem's firmware ends with the phone's restart, what it stores in this boot goes to the ramdisk's copies with UFS off, and Android sets its radio itself: research modem-set-step-built).
//! After the sets the SIM card is read, nothing entered (item walleye-modem-card-reads-step; steps/src/modem_card.rs): its status (card-status.txt, private; card-outcome.txt), and with a card in that asks for no PIN the network,
//! right then and again at 140 s of uptime (network-first.txt, network-later.txt, private). A PIN asked stops those reads: the author is asked. No PIN is entered, no call, SMS, data bearer or connect is made.
//! The run's FIRST step reads the SIM tray on stock Android (item walleye-modem-run-reads-the-tray-first; steps/src/sim_tray.rs): `getprop gsm.sim.state` over adb, nothing set. ABSENT stops the run there,
//! before the battery, the bootloader and the boot: an empty tray costs one read. A run WITHOUT a card says so
//! (item walleye-modem-run-takes-the-card-expectation): WALLEYE_MODEM_CARD=none - the tray is read and said, ABSENT goes on, and the card reads are skipped; a run that says neither word stops at check 1, naming it.
//! Stock Android's radio state (dumpsys telephony.registry, the airplane setting) is read over adb before the boot and after the way back, nothing set there (android-radio-before.txt, android-radio-after.txt, private).
//!   WALLEYE_MODEM_CARD=required|none procedures/modem-boot-on-the-pixel-2.rs [--dry-run] [--log FILE]   (its values: device.toml [procedures.modem-boot-on-the-pixel-2], [images.modem-defconfig]; the word: steps/src/sim_tray.rs `choice` - a real run without it stops at check 1)
//!   WALLEYE_MODEM_CARD=required|none WALLEYE_BOOT_IMAGE=NAME procedures/modem-boot-on-the-pixel-2.rs   (another declared test image of [kernels] test: no hand edit of device.toml; the firmware and rootfs tars are the same)
//!
//! ```cargo
//! [dependencies]
//! walleye-tries = { path = "steps" }
//! ```

use walleye_tries::lpoco_attended::prelude::*;
use walleye_tries::modem_boot::ModemBoot;
use walleye_tries::{boot_image, settings::{Settings, MODEM_BOOT_PROCEDURE}, sim_tray, watch};


fn main() {
    let _run = procedure(MODEM_BOOT_PROCEDURE, "google-walleye");
    let image = boot_image::override_from_process_env("modem-defconfig").unwrap_or_else(|e| panic!("{e}")); // WALLEYE_BOOT_IMAGE names another declared test image
    let card = sim_tray::choice::from_process_env().unwrap_or_else(|e| panic!("{e}")); // WALLEYE_MODEM_CARD: required or none; not said, check 1 stops the run
    let b = ModemBoot::new(Settings::for_modem_boot(image)).expecting(card); // every key from device.toml, read here
    let root = b.shared();
    let args: Vec<String> = std::env::args().skip(1).collect();
    if watch::watches(&args) {
        watch::watch_the_try(b.way_back()); // whatever ends a real run, the way back runs after
    }

    check_from("the SIM tray is read and agrees with WALLEYE_MODEM_CARD: stock Android's gsm.sim.state over adb, nothing set; required - ABSENT stops the run here, before anything else; none - it goes on and the card reads are skipped; no word - the run stops here", "research:modem-run-43-stock-radio", b.the_sim_tray_holds_a_card());
    check_from("the battery is good enough", "research:walleye-rootfs-boots-run-5-passed", root.battery_is_good());
    check_from("the image is the declared modem image and UFS is off in it", "research:walleye-modem-image-built", b.the_image_is_the_declared_ufs_off_image());
    check_from("the firmware tar is the declared one", "research:walleye-modem-image-built", b.the_firmware_is_the_declared_tar());
    check_from("the ModemManager rootfs tar is the declared one", "research:walleye-mm-rootfs-nix-built", b.the_rootfs_is_the_declared_tar());
    check_from("the stored boot chain is whole", "research:walleye-rootfs-boots-run-5-passed", b.the_stored_set_is_good());
    step("say what to expect", b.author_is_told());
    step("the phone is on Android, adbd as root", root.the_phone_is_on_android_as_root());
    check_from("adb reads the slot Android runs from", "research:walleye-rootfs-boots-run-5-passed", b.the_slot_is_read_by_adb());
    check_from("the card is read from Android: its partition tables and the root partition", "research:walleye-stop-stage1-check-17-three-answers", root.the_card_is_read_before());
    check_from("stock Android's radio state is read over adb, nothing set (dumpsys telephony.registry, the airplane setting), kept private", "research:modem-shutting-down-read", b.androids_radio_is_read_before());
    step("take the phone to fastboot", root.phone_is_in_fastboot());
    check_from("the slots' flags are read", "research:walleye-rootfs-boots-run-5-passed", root.the_slot_flags_are_read());
    step(&format!("boot {} once from memory, nothing flashed", b.kernel()), b.boot_the_image());
    check_from("the gadget is up and the shell answers", "research:walleye-modem-image-built", b.the_gadget_is_up());
    check_from("the firmware tar is pushed and the phone unpacked it", "research:walleye-modem-image-built", b.the_firmware_is_pushed());
    check_from("modem-up checks the set and starts qrtr-ns, diag-router, tqftpserv and rmtfs", "research:walleye-modem-image-built", b.the_modem_is_started());
    check_from("inside 12 s of the modem's first up: diag-router's state (syscall, stat, stack), the remoteprocs, the kernel's modem lines and the timed daemon logs are read and kept", "research:modem-run-41-logs-read", b.the_modem_is_read_at_its_first_up());
    check_from("the rootfs tar is pushed and the phone unpacked it", "research:walleye-modem-mm-scripts-fit-the-image", b.the_rootfs_is_pushed());
    check_from("mm-up runs dbus and ModemManager in the rootfs", "research:walleye-modem-mm-runs-where-research", b.the_modemmanager_is_started());
    check_from("ModemManager is asked what it lists (mmcli -L, -m 0), ids masked, and the answer is kept", "research:walleye-mmcli-list-words", b.modemmanager_lists_the_modem());
    check_from("the modem's state is read, nothing set: its operating mode a first time, its bands, capabilities, SIM slots and system info (kept private), and the device tree's /chosen/radio as hex", "research:modem-after-up-read", b.the_modem_state_is_read_and_kept());
    check_from("the operating mode is set once to low-power, then online, qmicli's answer to each and the mode after it kept (private), the outcome (a) to (e) named; not set back, the way back's restart resets it", "research:modem-set-step-built", b.the_operating_mode_is_set_low_power_then_online());
    check_from("the SIM card is read, nothing entered (WALLEYE_MODEM_CARD=none: skipped, nothing read):UIM get-card-status (card absent, present, PIN-locked: its state, PIN1 state and tries left), kept private, the outcome named; with a card in and no PIN asked the network is read a first time (NAS get-serving-system, get-signal-info, get-rf-band-info, mmcli -m 0); a PIN asked stops the reads and the author is asked; no call, no SMS, no data", "research:modem-card-reads-built", b.the_card_is_read_and_the_network_when_one_is_in());
    check_from("once the phone has been up 120 s: the modem's operating mode is asked again, then diag-router's state, the remoteproc states, the kernel's modem lines, the daemons' logs and qrtr-lookup are read again and kept; the modem-operating-mode check judges the mode", "research:modem-run-41-logs-read", b.the_modem_is_read());
    check_from("with a card in and no PIN asked: the network is read again once the phone has been up 140 s, or at once when the init's window does not cover the wait (registered or searching, radio, band, signal, ModemManager's state), kept private", "research:modem-card-reads-built", b.the_network_is_read_again_when_a_card_is_in());
    check_from("the modem is asked its device ids over QRTR, read only, and the answer is kept private (the IMEI never printed)", "research:walleye-modem-to-calls-how-it-stands", b.the_ids_are_read_and_kept_private());
    step("the phone is on Android (the way back, if it is not)", b.way_back());
    check_from("the phone is back on Android", "research:walleye-rootfs-boots-run-5-passed", root.android_is_back());
    step("Android answers as root again", root.the_phone_is_on_android_as_root());
    check_from("the partition tables and the root partition are as before", "research:walleye-stop-stage1-check-17-three-answers", root.the_card_is_as_before());
    check_from("the boot chain read again equals the stored set", "research:walleye-rootfs-boots-run-5-passed", root.the_boot_chain_is_as_stored());
    check_from("both slots' flags are as before", "research:walleye-rootfs-boots-run-5-passed", root.the_slot_flags_are_as_before());
    check_from("stock Android's radio state is read again after the restart, nothing set, kept beside the first", "research:modem-set-step-built", b.androids_radio_is_read_again());
}
