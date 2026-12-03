#!/bin/sh
# Proves tests/health/base/battery-capacity.sh on roots made from text our phone printed (tests/fixtures/phone-text/power-supply-facts-*.cap, by
# power-supply-root.sh), never touching the phone: the fg1 read (qcom-battery, type Battery, capacity 99, voltage_now 4374500) passes; the
# ufs-root read (a charger, no qcom-battery) and Android's (its supply is named battery) fail; no /sys/class skips (not known yet). Derived from
# the fg1 read, one thing broken each: another type, capacity 101, no capacity file, voltage_now 0 (what the phone's charger prints for its own)
# a missing or non-numeric voltage, a negative or twenty-digit capacity fail; the voltage bounds are pinned on both sides (3299/3300, 4500/4501 mV).
set -eu
here=$(cd "$(dirname "$0")/../.." && pwd)
check="$here/tests/health/base/battery-capacity.sh"
fx="$here/tests/fixtures/phone-text"
. "$here/tests/host/power-supply-root.sh"
t=$(mktemp -d)
trap 'rm -rf "$t"' EXIT
health_words "$t/lib.sh"
export LPOCO_HEALTH_LIB="$t/lib.sh"
[ -f "$check" ] || { echo "FAIL: $check is not there"; exit 1; }
n=0
want() { # NAME ROOT PATTERN
	out=$(LPOCO_HEALTH_ROOT="$t/$2" sh "$check")
	case "$out" in $3) n=$((n+1)) ;; *) echo "FAIL $1: $out"; exit 1 ;; esac
}
fg1="$fx/power-supply-facts-fg1-2026-11-19.cap"
supply_root "$fg1" "$t/fg1"
want "the fg1 read" fg1 "pass battery-capacity battery *capacity 99 %*4374 mV*"
supply_root "$fx/power-supply-facts-ufs-root-20261125-043720.cap" "$t/ufs"
want "the ufs-root read" ufs "fail battery-capacity battery no qcom-battery power supply*pmi8998-charger*"
supply_root "$fx/power-supply-facts-android-b-2026-11-25.cap" "$t/android"
want "Android's supplies" android "fail battery-capacity battery no qcom-battery power supply*"
mkdir -p "$t/none"
want "no /sys/class" none "skip battery-capacity battery *not known yet*"
p=sys/class/power_supply/qcom-battery
supply_root "$fg1" "$t/type"; echo USB > "$t/type/$p/type"
want "another type" type "fail battery-capacity battery *type is 'USB'*"
supply_root "$fg1" "$t/over"; echo 101 > "$t/over/$p/capacity"
want "capacity 101" over "fail battery-capacity battery *capacity reads '101'*"
supply_root "$fg1" "$t/nocap"; rm "$t/nocap/$p/capacity"
want "no capacity file" nocap "fail battery-capacity battery *capacity reads ''*"
supply_root "$fg1" "$t/zero"; echo 0 > "$t/zero/$p/voltage_now"
want "voltage_now 0" zero "fail battery-capacity battery *voltage_now 0 mV*"
supply_root "$fg1" "$t/high"; echo 4600000 > "$t/high/$p/voltage_now"
want "voltage above the design maximum" high "fail battery-capacity battery *voltage_now 4600 mV*"
volt() { supply_root "$fg1" "$t/v$1"; echo "$1" > "$t/v$1/$p/voltage_now"; want "voltage_now $1" "v$1" "$2"; }
volt 3299000 "fail battery-capacity battery *voltage_now 3299 mV*"
volt 3300000 "pass battery-capacity battery *voltage_now 3300 mV*"
volt 4500000 "pass battery-capacity battery *voltage_now 4500 mV*"
volt 4501000 "fail battery-capacity battery *voltage_now 4501 mV*"
volt 04374500 "pass battery-capacity battery *voltage_now 4374 mV*"
volt 4374500000 "fail battery-capacity battery *not a number of microvolts*"
volt 4.37 "fail battery-capacity battery *not a number of microvolts*"
supply_root "$fg1" "$t/novolt"; rm "$t/novolt/$p/voltage_now"
want "no voltage_now file" novolt "fail battery-capacity battery *voltage_now reads ''*"
supply_root "$fg1" "$t/neg"; echo -1 > "$t/neg/$p/capacity"
want "capacity -1" neg "fail battery-capacity battery *capacity reads '-1'*"
supply_root "$fg1" "$t/long"; echo 99999999999999999999 > "$t/long/$p/capacity"
want "a capacity of twenty digits" long "fail battery-capacity battery *capacity reads*"
[ "$n" -eq 19 ] || { echo "FAIL: $n of 19 cases ran"; exit 1; }
echo "battery-capacity-selftest: $n of 19 pass"
