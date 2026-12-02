#!/bin/sh
# Proves tests/health/base/touch-axes.sh against the /proc/bus/input/devices text the phone printed (never a typed stand-in):
# run 19's (the touchscreen bound without F12: EV=1, no axes, gave no events) must fail it, run 21's (EV=b, ABS bits, 351 events)
# must pass it, a list with no touchscreen must fail it, no list at all must skip it (not known yet), never fail.
# Sources: tests/fixtures/phone-text/touch-axes-run19-input-devices.cap and -run21-; the words come from the suite's lib.sh (say, check), a two-line stand-in here.
set -eu
here=$(cd "$(dirname "$0")/../.." && pwd)
check="$here/tests/health/base/touch-axes.sh"
fx="$here/tests/fixtures/phone-text"
t=$(mktemp -d)
trap 'rm -rf "$t"' EXIT
printf '%s\n' 'say() { printf "%s %s %s %s\n" "$3" "$1" "$2" "$4"; }' 'check() { if [ "$3" = true ]; then say "$1" "$2" pass "$4"; else say "$1" "$2" fail "$4"; fi; }' > "$t/lib.sh"
export LPOCO_HEALTH_LIB="$t/lib.sh"
root() { mkdir -p "$t/$1/proc/bus/input"; cp "$2" "$t/$1/proc/bus/input/devices"; }
[ -f "$check" ] || { echo "FAIL: $check is not there"; exit 1; }

# 1. run 21's list (EV=b, ABS=6f3800001000003): pass, the axes named
root a "$fx/touch-axes-run21-input-devices.cap"
out=$(LPOCO_HEALTH_ROOT="$t/a" sh "$check")
case "$out" in "pass touch-axes touch "*"ABS_MT_POSITION_X/Y"*) ;; *) echo "FAIL 1: $out"; exit 1 ;; esac

# 2. run 19's list (EV=1, no axes): fail, the missing axes named
root b "$fx/touch-axes-run19-input-devices.cap"
out=$(LPOCO_HEALTH_ROOT="$t/b" sh "$check")
case "$out" in "fail touch-axes touch "*"EV=1"*) ;; *) echo "FAIL 2: $out"; exit 1 ;; esac

# 3. run 21's list with the touchscreen's block cut out: fail, no touchscreen named
sed '/^I: Bus=001d/,$d' "$fx/touch-axes-run21-input-devices.cap" > "$t/none.cap"
root c "$t/none.cap"
out=$(LPOCO_HEALTH_ROOT="$t/c" sh "$check")
case "$out" in "fail touch-axes touch "*"no Synaptics touchscreen"*) ;; *) echo "FAIL 3: $out"; exit 1 ;; esac

# 4. the touchscreen's block is the last one in run 21's text: its trailing blank line absent still passes
sed '${/^$/d;}' "$fx/touch-axes-run21-input-devices.cap" > "$t/notail.cap"
root d "$t/notail.cap"
out=$(LPOCO_HEALTH_ROOT="$t/d" sh "$check")
case "$out" in "pass touch-axes touch "*) ;; *) echo "FAIL 4: $out"; exit 1 ;; esac

# 5. no list to read: skip, never fail
mkdir -p "$t/e"
out=$(LPOCO_HEALTH_ROOT="$t/e" sh "$check")
case "$out" in "skip touch-axes touch "*"not known yet"*) ;; *) echo "FAIL 5: $out"; exit 1 ;; esac

# 6. derived from run 21's text, each breaks one thing the check reads
f21="$fx/touch-axes-run21-input-devices.cap"
variant() { sed "s/^B: $1=.*/B: $1=$2/" "$f21" > "$t/$3.cap"; root "$3" "$t/$3.cap"; LPOCO_HEALTH_ROOT="$t/$3" sh "$check"; }
out=$(variant ABS 20000001000003 xonly);  case "$out" in "fail touch-axes"*) ;; *) echo "FAIL 6a: $out"; exit 1 ;; esac
out=$(variant ABS 40000001000003 yonly);  case "$out" in "fail touch-axes"*) ;; *) echo "FAIL 6b: $out"; exit 1 ;; esac
out=$(variant ABS 90000001000003 wrongbits); case "$out" in "fail touch-axes"*) ;; *) echo "FAIL 6c: $out"; exit 1 ;; esac
out=$(variant EV 3 noabsev);  case "$out" in "fail touch-axes"*) ;; *) echo "FAIL 6d: $out"; exit 1 ;; esac
out=$(variant ABS "0 6f3800001000003" twowords); case "$out" in "pass touch-axes"*) ;; *) echo "FAIL 6e: $out"; exit 1 ;; esac
out=$(variant ABS 60000001000003 exact); case "$out" in "pass touch-axes"*) ;; *) echo "FAIL 6g: $out"; exit 1 ;; esac
cat "$f21" "$f21" > "$t/twice.cap"; root twice "$t/twice.cap"
out=$(LPOCO_HEALTH_ROOT="$t/twice" sh "$check"); case "$out" in "pass touch-axes"*) ;; *) echo "FAIL 6f: $out"; exit 1 ;; esac

echo "touch-axes-selftest: 12 of 12 pass"
