<!-- Written by `ikb compose` from the rows: change those, not this page. -->

# How it stands

## modem-calls (2026-12-23)

The modem is up and stays up (run 42 on: diag-router, rmtfs answering fsg_oem); ModemManager lists it (sim-missing), no SIM in slot 1. The HTC radio SMEM item moved it out of factory-test (run 45, image af5cbe0d): it reads 'shutting-down', its own waiting mode before a client sets one (modem-shutting-down-read). Decision 2026-12-23-walleye-modem-mode-is-ours-to-set: set low-power, then online, once; the run does that now and names outcome a-e, mode not set back since the restart resets it (modem-set-step-built, 31 steps, host-proven only). Next: walleye-modem-set-mode-run on the phone, then a SIM and ModemManager's enable (walleye-modemmanager-reads-mode-5). Calls need QMI signalling, a SIM and in-call audio, which is not mainline (walleye-modem-to-calls-how-it-stands).

## walleye-bootimage (2026-12-29)

2026-12-29: walleye lives on our root. proven/10 (walleye-proven-10-declared, proven-10-run-82) is on slot a, active and marked (first-write-run-83); Android stays in slot b. proven/12 (proven/11 and the phone's seven reserved ranges, kernel /9; walleye-proven-12-declared, walleye-debian-10-run-87) is the newest proven image, from memory only: 30/9/14/0 (pass, known gaps, not measured, fail), the ranges nomap on the phone. proven/11 added the fuel gauge (walleye-proven-11-declared): status Unknown after an hour on a full battery (walleye-fuel-gauge-charger-link). debian-11 (proven/12 and the vibrator, kernel /10) is packed, a candidate not yet started (walleye-debian-11-packed). Next: its try; the write of a later proven root to slot a, its own step with a self-start pack of it. The door's first answer after a pause takes about 11 s, the root user manager's start (walleye-door-answer-time). No charge counter (walleye-fuel-gauge-charge-counter); dtbs_check not clean on the gauge (walleye-fuel-gauge-binding-gap). Not shown: a start of proven/11 or 12 from storage, ARMED/FIRED across the reset, poweroff, a qcom_wdt bite. No registering modem (no SIM).

## walleye-fuel-gauge-board-enable (2026-12-28)

2026-12-28: the gauge is on proven/11 (walleye-proven-11-declared): read in runs 84 and 85 (walleye-debian-8-run-84, walleye-debian-9-run-85), capacity and voltage as expected, status Unknown and never a false Discharging (walleye-fg-discharging, walleye-debian-9-packed). The item stays open: dtbs_check is not clean (walleye-fuel-gauge-binding-gap, the RFC v1's binding). Owed beside it: the charger's status reaching the gauge (walleye-fuel-gauge-charger-link), a charge counter (walleye-fuel-gauge-charge-counter), capacity over a discharge and off the cable not measured.

## walleye-ufs-match-android-z (2026-11-24)

The matched UFS-on image (sha256 4610778...df5) reads the Pixel 2's card on mainline: version 3.1.0, six LUNs, partition tables, no UFS errors, link up at HS gear 1 at idle (walleye-ufs-try1-card-readable, walleye-ufs-why-gear1-ranked); its UFS path was matched to Android's (walleye-ufs-solution-table). Try 2's 'shell silent under sustained read' is not shown to be UFS: in all four runs the load began 175-176 s after boot and the phone left at 180 s, the image's own z14 init rebooting after 90 watchdog beats, with no hold (walleye-ufs-180s-is-the-init-self-reboot). The procedure's idle link read waits 170 s for an HS-G3 that idle never shows. Decided: the procedure fits the image - idle link read once, no hold claim, each ramp step only before the reboot deadline - and the image is not rebuilt (2026-11-24-walleye-ufs-procedure-fits-the-image-not-the-image-the-procedure). Next: build item walleye-ufs-procedure-fits-the-180s (its failing test is in ufs.rs, ignored until then), then the phone run walleye-ufs-silent-ramped-pinned-try under a go on the same sha256. Stage 3 (rw) stays blocked; whether the card is silent under load is NOT KNOWN.

