#!/bin/sh
# SPDX-License-Identifier: MIT OR Apache-2.0
# walleye-osfact-install-from-android, run on the lab host: does device.toml declare [install.from_android] as osfact 0.12.0 reads it (item walleye-install-from-android)?
# Passes only when (1) `osfact check` accepts device.toml, (2) device.toml's [install.from_android] table is, line for line, the table of the captured plan
# research/osfact/2026-11-30-install-from-android/install.toml, and (3) `osfact install now --dry-run` on that plan prints exactly the captured dry run's lines, the
# first of which brings the phone to fastboot before the plan's first step. Read-only; writes only under OUT.
# Prints `pass|fail|skip walleye-osfact-install-from-android plan DETAIL`; exit 0 only on pass.
# Environment: OSFACT (osfact 0.17.0: the dry run is compared to the wording captured with 0.12.0, which 0.17.0 keeps), BUILT (kernel, ramdisk, qcom/msm8998-google-walleye.dtb; only their names are read), LAB_TOOLS (a lab-tools checkout at tag osfact-v0.17.0), OUT (a new or empty folder); no defaults.
HERE=$(cd "$(dirname "$0")/../.." && pwd)
say() { echo "$1 walleye-osfact-install-from-android plan $2"; [ "$1" = pass ]; exit $?; }
[ -x "${OSFACT:-}" ] && [ -d "${BUILT:-}" ] && [ -d "${LAB_TOOLS:-}" ] && [ -n "${OUT:-}" ] || say skip "need OSFACT=binary, BUILT=folder, LAB_TOOLS=folder and OUT=folder: not known yet"
CAP="$HERE/research/osfact/2026-11-30-install-from-android"
[ "$("$OSFACT" --version)" = "osfact 0.17.0" ] || say fail "OSFACT is not osfact 0.17.0"
mkdir -p "$OUT" && [ -z "$(ls -A "$OUT")" ] || say fail "OUT must be empty or new"
. "$HERE/tests/host/osfact-pack-env.sh"; osfact_pack_env "$OUT" || say fail "LAB_TOOLS has no osfact/distributions/alpine/distribution.toml and parts/"
"$OSFACT" check --device "$HERE/device.toml" --distro "$DISTRO" --commons "$COMMONS" --built "$BUILT" > "$OUT/check.log" 2>&1 || say fail "osfact check stopped: see $OUT/check.log"
table() { awk -v h="$2" '/^\[/{s=$0; next} s==h && $0!~/^[ \t]*(#|$)/{sub(/[ \t]+#.*$/,""); print}' "$1"; }
table "$HERE/device.toml" "[install.from_android]" > "$OUT/declared"
table "$CAP/install.toml" "[install.from_android]" > "$OUT/captured"
[ -s "$OUT/declared" ] || say fail "device.toml has no [install.from_android]"
cmp -s "$OUT/declared" "$OUT/captured" || say fail "device.toml's [install.from_android] differs from the captured plan's: diff $OUT/declared $OUT/captured"
"$OSFACT" install now --plan "$CAP/install.toml" --dry-run > "$OUT/dry-run.txt" 2>&1 || say fail "the dry run stopped: see $OUT/dry-run.txt"
cmp -s "$OUT/dry-run.txt" "$CAP/dry-run.txt" || say fail "the dry run differs from the captured one: diff $OUT/dry-run.txt $CAP/dry-run.txt"
head -n 1 "$OUT/dry-run.txt" | grep -q '^bring the phone to fastboot: ' || say fail "the dry run's first line does not bring the phone to fastboot"
say pass "device.toml's [install.from_android] is the captured plan's; the dry run brings the phone to fastboot before step 1"
