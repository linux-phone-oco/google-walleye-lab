#!/bin/sh
# walleye's own check: the PMI8998 fuel gauge is bound and reads the battery - /sys/class/power_supply/qcom-battery (registered by the carried
# drivers/power/supply/pmi8998_fg.c, topic/walleye-fuel-gauge-rfc) is of type Battery, its capacity is a whole number 0..100 and its voltage_now
# is a cell's voltage. What the phone printed for it is tests/fixtures/phone-text/power-supply-facts-fg1-2026-11-19.cap (capacity=99,
# voltage_now=4374500, equal to fastboot's 4374 mV in that run: research walleye-fg1-tried-capacity-matches).
# The voltage's bounds are the cell's design limits in the board dts, voltage-min-design-microvolt 3400000 and voltage-max-design-microvolt
# 4400000 (topic/walleye-board 083057777db5, msm8998-google-walleye.dts, node battery), widened by the 100 mV the host check allowed against
# fastboot: the phone has no second reading of its own to compare with, so this says the value is a cell's, not that it is exact.
# Fails on the proven kernel until the fuel gauge's topic, its board enable and BATTERY_PMI8998_FG are on [lists.proven]
# (research walleye-charger-fg-not-on-the-base-yet). A bound gauge whose file cannot be read is a fail, not a skip. Longer than the 700 characters
# the proven-health procedure sends as one line: it runs as a file of the root's suite. The on-phone form of tests/host/fuel-gauge-check.sh (docs decision
# 2026-12-01-bringup-on-the-composed-base, point 6).
. "${LPOCO_HEALTH_LIB:-/usr/lib/devlab/health/lib.sh}"
cls="${LPOCO_HEALTH_ROOT:-}/sys/class"
if [ ! -d "$cls" ]; then
	say battery-capacity battery skip "no /sys/class to read (not known yet)"
	exit 0
fi
d="$cls/power_supply/qcom-battery"
if [ ! -d "$d" ]; then
	say battery-capacity battery fail "no qcom-battery power supply (supplies: $(ls "$cls/power_supply" 2>/dev/null | tr '\n' ' '))"
	exit 0
fi
type=$(cat "$d/type" 2>/dev/null)
cap=$(cat "$d/capacity" 2>/dev/null)
uv=$(cat "$d/voltage_now" 2>/dev/null)
case "$cap" in '' | *[!0-9]* | ????*) cap_ok= ;; *) cap_ok=true; [ "$cap" -le 100 ] || cap_ok= ;; esac
case "$uv" in '' | *[!0-9]* | ??????????*) uv_ok= ;; *) uv_ok=true ;; esac
if [ "$type" != Battery ]; then
	say battery-capacity battery fail "qcom-battery type is '$type', want Battery"
elif [ -z "$cap_ok" ]; then
	say battery-capacity battery fail "qcom-battery capacity reads '$cap', want a whole number 0..100"
elif [ -z "$uv_ok" ]; then
	say battery-capacity battery fail "qcom-battery voltage_now reads '$uv', not a number of microvolts (at most 9 digits)"
else
	uv=${uv#"${uv%%[!0]*}"}
	mv=$((${uv:-0} / 1000))
	ok=
	[ "$mv" -ge 3300 ] && [ "$mv" -le 4500 ] && ok=true
	check battery-capacity battery "$ok" "qcom-battery: capacity $cap %, voltage_now $mv mV (a cell's: 3300..4500 mV)"
fi
