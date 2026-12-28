<!-- Written by `ikb compose` from the rows: change those, not this page. -->

# How it stands

## modem-calls (2026-12-23)

The modem is up and stays up (run 42 on: diag-router, rmtfs answering fsg_oem); ModemManager lists it (sim-missing), no SIM in slot 1. The HTC radio SMEM item moved it out of factory-test (run 45, image af5cbe0d): it reads 'shutting-down', its own waiting mode before a client sets one (modem-shutting-down-read). Decision 2026-12-23-walleye-modem-mode-is-ours-to-set: set low-power, then online, once; the run does that now and names outcome a-e, mode not set back since the restart resets it (modem-set-step-built, 31 steps, host-proven only). Next: walleye-modem-set-mode-run on the phone, then a SIM and ModemManager's enable (walleye-modemmanager-reads-mode-5). Calls need QMI signalling, a SIM and in-call audio, which is not mainline (walleye-modem-to-calls-how-it-stands).

## walleye-bootimage (2026-12-28)

2026-12-28: walleye lives on our root. proven/10 (proven/9 and the shutdown guard shutdown-ends/sysrq, kernel int/walleye/proven/v7.3/6, walleye-proven-10-declared; runs 80-82 healthy, proven-10-run-82) is written to slot a, active and marked (first-write-run-83): it comes up by itself, a restart needs no bootloader visit; Android stays in slot b. Started from flashed boot_a the command line is whole (cmdline-whole-slot-start). Its root cannot see its battery: power_supply holds the charger only. Next: debian-8, candidate of proven/11 = proven/10 and the fuel gauge alone (kernel /7: the RFC v1 driver and our board node; walleye-debian-8-packed, with the expected outcomes of its try from memory), packed and not yet on the phone; the newer gen3 series is not taken, it writes the gauge's SRAM (walleye-fg-gen3-series-read); no charge counter (item walleye-fuel-gauge-charge-counter). Not shown: ARMED/FIRED across the reset, poweroff, a qcom_wdt bite. No registering modem (no SIM).

## walleye-fuel-gauge-board-enable (2026-12-28)

2026-12-28: the gauge is read on the phone (run 84, debian-8 from RAM, research walleye-debian-8-run-84: capacity 99, voltage as fastboot's, health 30 pass), but its status said Discharging with the cable in. Cause: a rule of the RFC driver, not the board node (research walleye-fg-discharging). Fix topic/walleye-fuel-gauge-status; candidate debian-9 on kernel /8 is packed, not yet through the gate and not tried (research walleye-debian-9-packed; its go: three starts from memory, the hour, health). debian-8 is not declared proven. Open: the gauge asking the charger when asked; dtbs_check not clean (the RFC's binding); charge counter (walleye-fuel-gauge-charge-counter).

## walleye-ufs-match-android-z (2026-11-24)

The matched UFS-on image (sha256 4610778...df5) reads the Pixel 2's card on mainline: version 3.1.0, six LUNs, partition tables, no UFS errors, link up at HS gear 1 at idle (walleye-ufs-try1-card-readable, walleye-ufs-why-gear1-ranked); its UFS path was matched to Android's (walleye-ufs-solution-table). Try 2's 'shell silent under sustained read' is not shown to be UFS: in all four runs the load began 175-176 s after boot and the phone left at 180 s, the image's own z14 init rebooting after 90 watchdog beats, with no hold (walleye-ufs-180s-is-the-init-self-reboot). The procedure's idle link read waits 170 s for an HS-G3 that idle never shows. Decided: the procedure fits the image - idle link read once, no hold claim, each ramp step only before the reboot deadline - and the image is not rebuilt (2026-11-24-walleye-ufs-procedure-fits-the-image-not-the-image-the-procedure). Next: build item walleye-ufs-procedure-fits-the-180s (its failing test is in ufs.rs, ignored until then), then the phone run walleye-ufs-silent-ramped-pinned-try under a go on the same sha256. Stage 3 (rw) stays blocked; whether the card is silent under load is NOT KNOWN.

