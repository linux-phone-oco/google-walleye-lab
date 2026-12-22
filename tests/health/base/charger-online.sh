#!/bin/sh
# walleye's own check: the PMI8998 charger is bound and sees the cable - /sys/class/power_supply holds the supply pmi8998-charger (the name in both captures,
# registered by drivers/power/supply/qcom_smbx.c when its probe ends well), of type USB, with online 1. What the phone printed for it is
# tests/fixtures/phone-text/power-supply-facts-ufs-root-20261125-043720.cap (type=USB, online=1); a phone whose charger never probed has no
# power_supply class at all (c2, research walleye-c2-tried). online 0 is a skip, not a fail: whether a cable is in is not known on the phone
# (nothing a phone printed says it a second way yet), and a skip is never a pass for `kernel propose --health`.
# Every proven kernel builds the charger in: CHARGER_QCOM_SMB2=y and QCOM_SPMI_RRADC=y (build/walleye.config lines 29-30, merged by each proven build; research
# charger-built-in), so a fail on a proven root is the driver not probing, not a config it lacks. The root carries it in parts/lab/health.toml
# (decision 2026-12-20-walleye-charger-stays-built-in-the-root-carries-its-check).
# A bound charger whose type or online file cannot be read is a fail (the driver registers both), not a skip. Longer than the 700 characters the
# proven-health procedure sends as one line: it runs as a file of the root's suite, never typed into an image's shell.
# The on-phone form of tests/host/charger-check.sh (docs decision 2026-12-01-bringup-on-the-composed-base, point 6).
. "${LPOCO_HEALTH_LIB:-/usr/lib/devlab/health/lib.sh}"
cls="${LPOCO_HEALTH_ROOT:-}/sys/class"
if [ ! -d "$cls" ]; then
	say charger-online battery skip "no /sys/class to read (not known yet)"
	exit 0
fi
d="$cls/power_supply/pmi8998-charger"
if [ ! -d "$d" ]; then
	say charger-online battery fail "no pmi8998-charger power supply (supplies: $(ls "$cls/power_supply" 2>/dev/null | tr '\n' ' '))"
	exit 0
fi
name=${d##*/}
type=$(cat "$d/type" 2>/dev/null)
online=$(cat "$d/online" 2>/dev/null)
if [ "$type" != USB ]; then
	say charger-online battery fail "$name type is '$type', want USB"
elif [ "$online" = 1 ]; then
	say charger-online battery pass "$name: type USB, online 1 (a cable is in)"
elif [ "$online" = 0 ]; then
	say charger-online battery skip "$name: type USB, online 0 - whether a cable is in is not known on the phone"
else
	say charger-online battery fail "$name online reads '$online', want 0 or 1"
fi
