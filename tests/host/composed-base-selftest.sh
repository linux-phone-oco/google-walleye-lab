#!/bin/sh
# Proves tests/health/base/composed-base.sh against made-up roots (LPOCO_HEALTH_ROOT), never the phone. The suite's
# words come from a two-line stand-in of lab-tools' health/suite/lib.sh (say, check): the check uses only say.
# On the phone the check fails today (no image says its composition): that is the composed-base failing test of
# docs decision 2026-12-01-bringup-on-the-composed-base; this selftest proves how it judges.
set -eu
here=$(cd "$(dirname "$0")/../.." && pwd)
check="$here/tests/health/base/composed-base.sh"
t=$(mktemp -d)
trap 'rm -rf "$t"' EXIT
printf '%s\n' 'say() { printf "%s %s %s %s\n" "$3" "$1" "$2" "$4"; }' > "$t/lib.sh"
export LPOCO_HEALTH_LIB="$t/lib.sh"

# 1. the composed base, every part proven: pass, the parts named
mkdir -p "$t/a/proc/sys/kernel" "$t/a/usr/share/osfact"
echo "7.3.0-proven-2" > "$t/a/proc/sys/kernel/osrelease"
printf 'kernel int/walleye/proven/v7.3/2\npart board 20261130-1200\npart display 20261130-1400\n' > "$t/a/usr/share/osfact/composition"
out=$(LPOCO_HEALTH_ROOT="$t/a" sh "$check")
case "$out" in "pass composed-base kernel "*"parts: board display") ;; *) echo "FAIL 1: $out"; exit 1 ;; esac

# 2. one part brought up on the base: pass, the new part named
cp -r "$t/a" "$t/b"
echo "part touch unproven" >> "$t/b/usr/share/osfact/composition"
out=$(LPOCO_HEALTH_ROOT="$t/b" sh "$check")
case "$out" in "pass composed-base kernel "*"brought up now: touch") ;; *) echo "FAIL 2: $out"; exit 1 ;; esac

# 3. two parts brought up at once: fail, both named
cp -r "$t/b" "$t/c"
echo "part modem unproven" >> "$t/c/usr/share/osfact/composition"
out=$(LPOCO_HEALTH_ROOT="$t/c" sh "$check")
case "$out" in "fail composed-base kernel more than one unproven part on the base: touch modem "*) ;; *) echo "FAIL 3: $out"; exit 1 ;; esac

# 4. an image that says no composition (every image today): fail
mkdir -p "$t/d/proc/sys/kernel"
echo "7.3.0-00011-gb24d9bc68235-dirty" > "$t/d/proc/sys/kernel/osrelease"
out=$(LPOCO_HEALTH_ROOT="$t/d" sh "$check")
case "$out" in "fail composed-base kernel the root says no composition"*) ;; *) echo "FAIL 4: $out"; exit 1 ;; esac

# 5. a per-part kernel under a root that says a composition: fail, the release named
cp -r "$t/a" "$t/e"
echo "7.3.0-00011-gb24d9bc68235-dirty" > "$t/e/proc/sys/kernel/osrelease"
out=$(LPOCO_HEALTH_ROOT="$t/e" sh "$check")
case "$out" in "fail composed-base kernel release 7.3.0-00011-gb24d9bc68235-dirty is not walleye's one kernel"*) ;; *) echo "FAIL 5: $out"; exit 1 ;; esac

# 6. the kernel's N and the root's kernel line differ: fail
cp -r "$t/a" "$t/f"
echo "7.3.0-proven-3" > "$t/f/proc/sys/kernel/osrelease"
out=$(LPOCO_HEALTH_ROOT="$t/f" sh "$check")
case "$out" in "fail composed-base kernel release 7.3.0-proven-3 runs, but the root says it composes kernel int/walleye/proven/v7.3/2") ;; *) echo "FAIL 6: $out"; exit 1 ;; esac

# 7. nothing to read: skip, never fail
mkdir -p "$t/g"
out=$(LPOCO_HEALTH_ROOT="$t/g" sh "$check")
case "$out" in "skip composed-base kernel "*"not known yet"*) ;; *) echo "FAIL 7: $out"; exit 1 ;; esac

echo "composed-base-selftest: 7 of 7 pass"
