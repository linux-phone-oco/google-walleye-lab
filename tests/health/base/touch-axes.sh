#!/bin/sh
# walleye's own check: the touchscreen is bound with its multi-touch axes - /proc/bus/input/devices lists the Synaptics touchscreen with EV_ABS
# (EV bit 3) and ABS_MT_POSITION_X and _Y (ABS bits 53 and 54, linux/input-event-codes.h), which the driver's F12 function registers. Run 19's tree bound it
# with EV=1 and no axes, and gave no events; run 21's has EV=b, ABS=6f3800001000003 and gave 351 events (tests/fixtures/phone-text/touch-axes-run*-input-devices.cap).
# The F12 line of the decision is not asked of dmesg: run 21's kernel log has no F12 line (mainline's rmi_f12 prints none), so the axes are what shows F12.
# Kept short on purpose: the proven-health procedure sends each check as one line of at most 700 characters to the image's shell.
# Decision 2026-12-02-walleye-proven-touch-is-an-unattended-axes-check. A person's guided test stays for a touch change.
. "${LPOCO_HEALTH_LIB:-/usr/lib/devlab/health/lib.sh}"
list="${LPOCO_HEALTH_ROOT:-}/proc/bus/input/devices"
if [ ! -r "$list" ]; then
	say touch-axes touch skip "no input list to read (not known yet)"
	exit 0
fi
blk=$(sed -n '/^N: Name="Synaptics/,/^$/{p;/^$/q}' "$list")
if [ -z "$blk" ]; then
	say touch-axes touch fail "no Synaptics touchscreen bound"
	exit 0
fi
ev=$(echo "$blk" | sed -n 's/^B: EV=//p')
abs=$(echo "$blk" | sed -n 's/^B: ABS=//p')
abs=${abs##* }
ok=
if [ -n "$ev" ] && [ -n "$abs" ] && [ $((0x$ev & 8)) -ne 0 ] && [ $(((0x$abs >> 53) & 3)) -eq 3 ]; then
	ok=true
fi
check touch-axes touch "$ok" "EV=$ev ABS=$abs (wanted EV_ABS, ABS_MT_POSITION_X/Y)"
