#!/bin/sh
# shell-logic: phone-side
# walleye's own check: the DRV2624 vibrator driver is bound and has its input device - the i2c device at 0x5a on blsp1_i2c6, its driver drv2624
# and the input device drv2624:haptics (topic/walleye-drv2624, drivers/input/misc/drv2624.c; the node from topic/walleye-drv2624-board).
# What the phone printed for it is tests/fixtures/phone-text/haptics-facts-drv1-2026-11-19.cap. A fail names the first cause found, so
# that a try tells them apart: no node in the device tree, no i2c device, no driver in the kernel, a probe that failed (the driver's last
# message), a bound driver without its input. It says that the driver is bound, not that the motor moves: that a force-feedback device
# exists is the suite's vibrator check, and that the phone vibrates needs a person (item walleye-haptics-felt).
# Longer than the 700 characters the proven-health procedure sends as one line: it runs as a file of the root's suite.
. "${LPOCO_HEALTH_LIB:-/usr/lib/devlab/health/lib.sh}"
root="${LPOCO_HEALTH_ROOT:-}"
i2c="$root/sys/bus/i2c"
if [ ! -d "$i2c" ]; then
	say haptics-driver-bound haptics skip "no /sys/bus/i2c to read (not known yet)"
	exit 0
fi
node=soc@0/i2c@c17a000/vibrator@5a
dev=
for d in "$i2c"/devices/*-005a; do
	[ -e "$d" ] && dev=$d && break
done
addr=${dev##*/}
if [ -z "$dev" ]; then
	if [ -d "$root/proc/device-tree/$node" ]; then
		say haptics-driver-bound haptics fail "the node is there ($node) but no i2c device at 0x5a: the bus did not come up (read /sys/kernel/debug/devices_deferred and dmesg)"
	else
		say haptics-driver-bound haptics fail "no vibrator node in the device tree ($node): this dtb is not the haptics kernel's"
	fi
elif [ ! -e "$dev/driver" ]; then
	if [ ! -d "$i2c/drivers/drv2624" ]; then
		say haptics-driver-bound haptics fail "no drv2624 driver in this kernel (CONFIG_INPUT_DRV2624_HAPTICS)"
	else
		# the driver core's own "probe with driver ... failed" follows the driver's message and would hide the cause
		last=$(klog | grep -F 'drv2624 ' | grep -vF 'probe with driver' | tail -n1)
		[ -n "$last" ] || last=$(klog | grep -F 'drv2624 ' | tail -n1)
		say haptics-driver-bound haptics fail "probe failed for $addr: ${last:-no drv2624 line in the kernel log (deferred: read /sys/kernel/debug/devices_deferred)}"
	fi
else
	input=
	for f in "$dev"/input/input*/name; do
		[ -r "$f" ] && [ "$(cat "$f")" = drv2624:haptics ] && input=drv2624:haptics
	done
	if [ -z "$input" ]; then
		say haptics-driver-bound haptics fail "$addr is bound but has no input device drv2624:haptics"
	else
		say haptics-driver-bound haptics pass "$input on $addr, driver bound"
	fi
fi
