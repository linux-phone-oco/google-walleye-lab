<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# The touch-axes health check (2026-12-02, item walleye-touch-axes-health-check)

- check: tests/health/base/touch-axes.sh; proof: tests/host/touch-axes-selftest.sh, seen failing first (the check absent), then 5 of 5.
- fixtures: the two /proc/bus/input/devices texts the phone printed, tests/fixtures/phone-text/touch-axes-run19-input-devices.cap (EV=1, no ABS: no events)
  and -run21- (EV=b, ABS=6f3800001000003: 351 events). Copied whole from ~/lab-material/walleye/touch-20261201-132400 and touch-guided-20261201-195317; they hold no IMEI or private data (input names and sysfs paths).
- the decision names "its rmi4 F12 line" in dmesg: run 21's dmesg.txt has none (only rmi4_f01 "found RMI device" and the input line; mainline's rmi_f12 prints nothing at default level), so the check
  reads what F12 makes - EV_ABS and ABS_MT_POSITION_X/Y - which run 19 (no F12) lacked. A dmesg line is not asked for what no phone printed.
- ABS bits 53 and 54 are ABS_MT_POSITION_X and _Y (linux/input-event-codes.h); 0x06f3800001000003 has both. EV bit 3 is EV_ABS.
- the root carries it: parts/lab/health.toml; tests/host/osfact-health-in-root.sh passes on osfact 0.26.4 (3 device checks equal to tests/health/base). proven-1's root repacked: boot.img unchanged
  77976778, rootfs.img 0cfa806e, root.tar.gz 6adeeb31 (two packs equal), tests/host/proven-1-image.sh passes.
- the procedure runs it as the third check (CHECKS in procedures/steps/src/proven_health.rs); "no check yet for touch" is gone from the verdict. The root's own report was already read until 150 s (root_slack 30 of the 180 s window).
- NOT KNOWN YET: that the check prints its line on the phone's busybox shell - the next keeper run is the capture.
