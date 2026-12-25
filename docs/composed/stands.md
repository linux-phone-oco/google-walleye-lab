<!-- Written by `ikb compose` from the rows: change those, not this page. -->

# How it stands

## modem-calls (2026-12-23)

The modem is up and stays up (run 42 on: diag-router, rmtfs answering fsg_oem); ModemManager lists it (sim-missing), no SIM in slot 1. The HTC radio SMEM item moved it out of factory-test (run 45, image af5cbe0d): it reads 'shutting-down', its own waiting mode before a client sets one (modem-shutting-down-read). Decision 2026-12-23-walleye-modem-mode-is-ours-to-set: set low-power, then online, once; the run does that now and names outcome a-e, mode not set back since the restart resets it (modem-set-step-built, 31 steps, host-proven only). Next: walleye-modem-set-mode-run on the phone, then a SIM and ModemManager's enable (walleye-modemmanager-reads-mode-5). Calls need QMI signalling, a SIM and in-call audio, which is not mainline (walleye-modem-to-calls-how-it-stands).

## walleye-bootimage (2026-12-25)

2026-12-25 04:30: proven/6 is the Debian base (research walleye-proven-6-declared, walleye-debian-run-61): debian-1, proven-4's kernel and the Debian trixie root, three starts from RAM and the hour (runs 59, 60, 61), each healthy 23 pass, 9 known gaps, 0 fail against proven/5's Alpine 22 (research walleye-proven-5-run-58). proven/7's candidate is packed, never booted (research walleye-proven-7-built, images.debian-2): proven/6 with one line, dnsmasq dhcp-authoritative, so the host's cable lease is renewed past 3600 s (research cable-lease-nak); it waits on a go for one run past 3700 s. Then proven/8, the modem (walleye-modem-debian-plan). The ramdisk's udhcpd lease stays 3600 s for now (lab-tools' dhcp_lease changes the ramdisk). The first write to our slot waits on the quality gate (docs decision 2026-12-23-the-gate-to-the-first-write-is-quality); the Debian steps plan is read by the proven-image check and never run. SIM: surya's card, walleye first (#2170).

## walleye-ufs-match-android-z (2026-11-24)

The matched UFS-on image (sha256 4610778...df5) reads the Pixel 2's card on mainline: version 3.1.0, six LUNs, partition tables, no UFS errors, link up at HS gear 1 at idle (walleye-ufs-try1-card-readable, walleye-ufs-why-gear1-ranked); its UFS path was matched to Android's (walleye-ufs-solution-table). Try 2's 'shell silent under sustained read' is not shown to be UFS: in all four runs the load began 175-176 s after boot and the phone left at 180 s, the image's own z14 init rebooting after 90 watchdog beats, with no hold (walleye-ufs-180s-is-the-init-self-reboot). The procedure's idle link read waits 170 s for an HS-G3 that idle never shows. Decided: the procedure fits the image - idle link read once, no hold claim, each ramp step only before the reboot deadline - and the image is not rebuilt (2026-11-24-walleye-ufs-procedure-fits-the-image-not-the-image-the-procedure). Next: build item walleye-ufs-procedure-fits-the-180s (its failing test is in ufs.rs, ignored until then), then the phone run walleye-ufs-silent-ramped-pinned-try under a go on the same sha256. Stage 3 (rw) stays blocked; whether the card is silent under load is NOT KNOWN.

