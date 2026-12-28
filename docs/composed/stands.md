<!-- Written by `ikb compose` from the rows: change those, not this page. -->

# How it stands

## modem-calls (2026-12-23)

The modem is up and stays up (run 42 on: diag-router, rmtfs answering fsg_oem); ModemManager lists it (sim-missing), no SIM in slot 1. The HTC radio SMEM item moved it out of factory-test (run 45, image af5cbe0d): it reads 'shutting-down', its own waiting mode before a client sets one (modem-shutting-down-read). Decision 2026-12-23-walleye-modem-mode-is-ours-to-set: set low-power, then online, once; the run does that now and names outcome a-e, mode not set back since the restart resets it (modem-set-step-built, 31 steps, host-proven only). Next: walleye-modem-set-mode-run on the phone, then a SIM and ModemManager's enable (walleye-modemmanager-reads-mode-5). Calls need QMI signalling, a SIM and in-call audio, which is not mainline (walleye-modem-to-calls-how-it-stands).

## walleye-bootimage (2026-12-28)

2026-12-28: proven/10 is declared (research walleye-proven-10-declared): proven/9 and one change, shutdown-ends/sysrq, the sysrq bound of a hung shutdown, on kernel tag int/walleye/proven/v7.3/6; runs 80 and 81 (research debian-7-run-80, debian-7-run-81): healthy 0 fail, a healthy reboot D 3.861 s, a hang in device_shutdown ended at D 24.330 s. Not shown: ARMED/FIRED across the reset, poweroff, a qcom_wdt bite (item walleye-qcom-wdt-bite-resets), the start from system_a; the hour and the lapse are proven/9's, not run again. A restart with the modem live still removes ipa under it (item walleye-ipa-shutdown-with-modem-live). Next, the default in slot a from proven/10 (item walleye-default-enters-system-a): build the self-start pack from it. No registering modem (no SIM). The first write to our slot waits on the quality gate (docs decision 2026-12-23-the-gate-to-the-first-write-is-quality). Before it: proven/9, proven/8, proven/7 and proven/6, the Debian base.

## walleye-ufs-match-android-z (2026-11-24)

The matched UFS-on image (sha256 4610778...df5) reads the Pixel 2's card on mainline: version 3.1.0, six LUNs, partition tables, no UFS errors, link up at HS gear 1 at idle (walleye-ufs-try1-card-readable, walleye-ufs-why-gear1-ranked); its UFS path was matched to Android's (walleye-ufs-solution-table). Try 2's 'shell silent under sustained read' is not shown to be UFS: in all four runs the load began 175-176 s after boot and the phone left at 180 s, the image's own z14 init rebooting after 90 watchdog beats, with no hold (walleye-ufs-180s-is-the-init-self-reboot). The procedure's idle link read waits 170 s for an HS-G3 that idle never shows. Decided: the procedure fits the image - idle link read once, no hold claim, each ramp step only before the reboot deadline - and the image is not rebuilt (2026-11-24-walleye-ufs-procedure-fits-the-image-not-the-image-the-procedure). Next: build item walleye-ufs-procedure-fits-the-180s (its failing test is in ufs.rs, ignored until then), then the phone run walleye-ufs-silent-ramped-pinned-try under a go on the same sha256. Stage 3 (rw) stays blocked; whether the card is silent under load is NOT KNOWN.

