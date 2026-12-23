#!/bin/sh
# walleye-osfact-install-from-android, run on the lab host: does device.toml declare [install.from_android] as the PINNED osfact reads it (items walleye-install-from-android, walleye-osfact-install-from-android-test-follows-the-pin)?
# Passes only when (0) OSFACT is the release bin/install-osfact.sh pins - the number is asked of the installer (`sh bin/install-osfact.sh pin`), no release is named here and no line of it is read as text -, (1) `osfact check` accepts device.toml,
# (2) device.toml's [install.from_android] table is, line for line, the table of the captured plan research/osfact/2026-12-23-install-from-android/install.toml, and
# (3) `osfact install now --dry-run` on that plan prints exactly the captured dry run's lines, the first of which brings the phone to fastboot before the plan's first step.
# The capture was printed by the release its checked-with.txt names; a later pin that prints the same lines needs nothing, one that prints others fails (3) with both releases named, and the capture's README says how to renew it.
# Read-only; writes only under OUT. Prints `pass|fail|skip walleye-osfact-install-from-android plan DETAIL`; exit 0 only on pass.
# Environment: OSFACT (the pinned release: `sh bin/install-osfact.sh` prints its path), BUILT (kernel, ramdisk, qcom/msm8998-google-walleye.dtb; only their names are read), LAB_TOOLS (a lab-tools checkout at that release's tag), OUT (a new or empty folder); no defaults.
# INSTALL_OSFACT (default bin/install-osfact.sh): the installer the pin is asked of; for the known bad case hand it a copy with another number (no selftest runs that: the four runs are kept in research/osfact/2026-12-23-install-from-android/proof.txt).
HERE=$(cd "$(dirname "$0")/../.." && pwd)
say() { echo "$1 walleye-osfact-install-from-android plan $2"; [ "$1" = pass ]; exit $?; }
[ -x "${OSFACT:-}" ] && [ -d "${BUILT:-}" ] && [ -d "${LAB_TOOLS:-}" ] && [ -n "${OUT:-}" ] || say skip "need OSFACT=binary, BUILT=folder, LAB_TOOLS=folder and OUT=folder: not known yet"
CAP="$HERE/research/osfact/2026-12-23-install-from-android"
PINNED_IN=${INSTALL_OSFACT:-$HERE/bin/install-osfact.sh}
PIN=$(env -u OSFACT_VERSION sh "$PINNED_IN" pin) || PIN=
[ -n "$PIN" ] || say fail "$PINNED_IN pin answered nothing: the pin is not known"
IS=$("$OSFACT" --version)
[ "$IS" = "osfact $PIN" ] || say fail "OSFACT is $IS and $PINNED_IN pins osfact $PIN"
CAPTURED_WITH=$(cat "$CAP/checked-with.txt") || say fail "no $CAP/checked-with.txt: the release that printed this capture"
mkdir -p "$OUT" && [ -z "$(ls -A "$OUT")" ] || say fail "OUT must be empty or new"
. "$HERE/tests/host/osfact-pack-env.sh"; osfact_pack_env "$OUT" || say fail "LAB_TOOLS has no osfact/distributions/alpine/distribution.toml and parts/"
"$OSFACT" check --device "$HERE/device.toml" --distro "$DISTRO" --commons "$COMMONS" --built "$BUILT" > "$OUT/check.log" 2>&1 || say fail "osfact check stopped: see $OUT/check.log"
table() { awk -v h="$2" '/^\[/{s=$0; next} s==h && $0!~/^[ \t]*(#|$)/{sub(/[ \t]+#.*$/,""); print}' "$1"; }
table "$HERE/device.toml" "[install.from_android]" > "$OUT/declared"
table "$CAP/install.toml" "[install.from_android]" > "$OUT/captured"
[ -s "$OUT/declared" ] || say fail "device.toml has no [install.from_android]"
cmp -s "$OUT/declared" "$OUT/captured" || say fail "device.toml's [install.from_android] differs from the captured plan's: diff $OUT/declared $OUT/captured"
"$OSFACT" install now --plan "$CAP/install.toml" --dry-run > "$OUT/dry-run.txt" 2>&1 || say fail "the dry run stopped: see $OUT/dry-run.txt"
cmp -s "$OUT/dry-run.txt" "$CAP/dry-run.txt" || say fail "the dry run of $IS differs from the one $CAPTURED_WITH printed: diff $OUT/dry-run.txt $CAP/dry-run.txt (read it, then renew the capture: $CAP/README.md)"
head -n 1 "$OUT/dry-run.txt" | grep -q '^bring the phone to fastboot: ' || say fail "the dry run's first line does not bring the phone to fastboot"
say pass "OSFACT is the pinned $IS; device.toml's [install.from_android] is the captured plan's; the dry run brings the phone to fastboot before step 1"
