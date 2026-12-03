#!/bin/sh
# Proves tests/health/base/charger-online.sh on roots made from text our phone printed (tests/fixtures/phone-text/power-supply-facts-*.cap, by
# power-supply-root.sh), never touching the phone: the ufs-root and fg1 reads (pmi8998-charger, type USB, online 1) pass; Android's supplies
# (battery, bms, usb: no pmi8998-charger) and a root with no power_supply class at all (constructed, not captured: research walleye-c2-tried says in
# words that c2, its charger deferred, had none)
# fail; no /sys/class skips (not known yet). Derived from the ufs-root read, one thing broken each: another type and no online file fail,
# online 0 skips (whether a cable is in is not known on the phone).
set -eu
here=$(cd "$(dirname "$0")/../.." && pwd)
check="$here/tests/health/base/charger-online.sh"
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
ufs="$fx/power-supply-facts-ufs-root-20261125-043720.cap"
supply_root "$ufs" "$t/ufs"
want "the ufs-root read" ufs "pass charger-online battery pmi8998-charger*online 1*"
supply_root "$fx/power-supply-facts-fg1-2026-11-19.cap" "$t/fg1"
want "the fg1 read" fg1 "pass charger-online battery pmi8998-charger*"
supply_root "$fx/power-supply-facts-android-b-2026-11-25.cap" "$t/android"
want "Android's supplies" android "fail charger-online battery no pmi8998-charger power supply*battery*usb*"
mkdir -p "$t/c2/sys/class"
want "no power_supply class (c2)" c2 "fail charger-online battery no pmi8998-charger power supply*"
mkdir -p "$t/none"
want "no /sys/class" none "skip charger-online battery *not known yet*"
p=sys/class/power_supply/pmi8998-charger
supply_root "$ufs" "$t/mains"; echo Mains > "$t/mains/$p/type"
want "another type" mains "fail charger-online battery *type is 'Mains'*"
supply_root "$ufs" "$t/out"; echo 0 > "$t/out/$p/online"
want "online 0" out "skip charger-online battery *online 0*not known*"
supply_root "$ufs" "$t/noonline"; rm "$t/noonline/$p/online"
want "no online file" noonline "fail charger-online battery *online reads ''*"
[ "$n" -eq 8 ] || { echo "FAIL: $n of 8 cases ran"; exit 1; }
echo "charger-online-selftest: $n of 8 pass"
