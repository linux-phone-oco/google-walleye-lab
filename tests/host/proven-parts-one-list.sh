#!/bin/sh
# walleye-proven-parts-name-their-runs (was walleye-proven-2-repack-awake-and-mark), run on the lab host: does the newest proven image's root compose exactly the parts device.toml's [[composition]] declares, each naming its run?
# Passes only when the newest proven image - the N of device.toml's [layer.kernel] tag int/walleye/proven/v7.3/N, built in WALLEYE_BUILD/proven-N - has
#   1. a pack.log whose line "image: alpine parts: ..." is, word for word, the line `osfact pack now --dry-run` prints from device.toml alone (the [[composition]] of distribution alpine is
#      the one place the parts of a proven image are named, each with its run; no --with, no pack.sh of a proven image types its own),
#   2. a root whose usr/share/osfact/composition has one "part NAME RUN" line for each of those parts, no other, RUN the run below (a run for every part, none "unproven"), and no nfc, modem or qcom/modem-userland (they come back one at a time, each when its run proves it), and
#   3. a health.env in that root whose COMPOSED_KERNEL_MARK is device.toml's [health] composed_kernel_mark (lpoco-health's 96-composed-base.sh reads it), with walleye's own
#      composed-base.sh gone (no tests/health/base/composed-base.sh, no copy in parts/lab/health.toml).
# Sources: the item's proof (data/backlog.json walleye-proven-2-repack-awake-and-mark); run 28 (proven/2's pack typed its own --with and lacked health/awake; research walleye-run-27-composed-base-reads-the-scm-suffix);
# the dry run's line from osfact pack (captured text: ~/Projects/walleye-build/proven-2/pack.log, line 2); lab-tools health/suite/checks/base/96-composed-base.sh (the mark's reader).
# Environment: OSFACT (an osfact that reads [[composition]]; the first release that did: research version-words-moved), LAB_TOOLS (a lab-tools checkout whose parts/ holds console/readable and health/awake), WALLEYE_BUILD (default ~/Projects/walleye-build), OUT (a new or empty folder).
# Prints `pass|fail|skip walleye-proven-parts-one-list host DETAIL`; exit 0 only on pass. Read-only on the lab; writes only under OUT.
HERE=$(cd "$(dirname "$0")/../.." && pwd)
say() { echo "$1 walleye-proven-parts-one-list host $2"; [ "$1" = pass ]; exit $?; }
[ -x "${OSFACT:-}" ] && [ -d "${LAB_TOOLS:-}" ] && [ -n "${OUT:-}" ] || say skip "need OSFACT=binary, LAB_TOOLS=folder and OUT=folder: not known yet"
. "$HERE/tests/host/osfact-pack-env.sh"
mkdir -p "$OUT" && [ -z "$(ls -A "$OUT")" ] || say fail "OUT must be empty or new"
osfact_pack_env || say fail "LAB_TOOLS has no osfact/distributions/alpine/distribution.toml and parts/"
n=$(awk '/^\[/{e=($0=="[layer.kernel]")} e&&$1=="tag"{gsub(/"/,"",$3);print $3}' "$HERE/device.toml" | sed -n 's#^int/walleye/proven/v7\.3/\([0-9][0-9]*\)$#\1#p')
[ -n "$n" ] || say fail "device.toml's [layer.kernel] tag is not int/walleye/proven/v7.3/N"
D=${WALLEYE_BUILD:-$HOME/Projects/walleye-build}/proven-$n
# the ONE part the newest image brings up, when it brings one (device.toml [images.proven-N] unproven_part, read by tools/walleye-proven-image too: docs decision 2026-12-01-bringup-on-the-composed-base point 1): named to the pack with --with, and its composition line says unproven
up=$(awk -v t="[images.proven-$n]" '/^\[/{e=($0==t)} e&&$1=="unproven_part"{gsub(/"/,"",$3);print $3}' "$HERE/device.toml")
[ -r "$D/pack.log" ] && [ -r "$D/pack/root.tar.gz" ] || say skip "no pack.log and pack/root.tar.gz in $D (the newest proven image is not built on this machine): not known yet"
"$OSFACT" pack now --dry-run --device "$HERE/device.toml" --distro "$DISTRO" --commons "$COMMONS" --built "$D/parts" ${up:+--with "$up"} --out "$OUT/dry" > "$OUT/dry.log" 2>&1 || say fail "the dry run of the proven list stopped: see $OUT/dry.log"
want=$(grep '^image: ' "$OUT/dry.log")
[ -n "$want" ] || say fail "the dry run printed no 'image:' line: see $OUT/dry.log"
have=$(grep '^image: ' "$D/pack.log")
[ "$have" = "$want" ] || say fail "proven/$n's pack.log says '$have'; device.toml composes '$want'"
mkdir "$OUT/x" && tar -xzf "$D/pack/root.tar.gz" -C "$OUT/x" ./usr/share/osfact/composition ./etc/lpoco-health/health.env || say fail "root.tar.gz has no composition or health.env"
got=$(grep '^part ' "$OUT/x/usr/share/osfact/composition" | sort | tr '\n' ';')
# the runs: the item's proof (run 26 proved core, lab/usb-access, health/suite and lab/health; run 29 health/awake and console/readable), nfc, modem and qcom/modem-userland not on the base yet
exp="part console/readable 29;part core 26;part health/awake 29;part health/suite 26;part lab/health 26;part lab/usb-access 26;"
[ "$got" = "$exp${up:+part $up unproven;}" ] || say fail "proven/$n's composition says '$got', the declaration gives each part its run: '$exp'${up:+ and $up is the one unproven}"
decl=$(awk '/^\[/ && $0!="[[composition.part]]"{e=0} /^distribution = "alpine"/{e=1} e&&$1=="name"{gsub(/"/,"",$3);n=$3} e&&$1=="run"{gsub(/"/,"",$3);print "part " n " " $3 ";"}' "$HERE/device.toml" | sort | tr -d '\n')
[ "$decl" = "$exp" ] || say fail "device.toml's [[composition]] says '$decl', the item's proof gives '$exp' (osfact's dry run prints no runs yet: a gap for lab-tools)"
mark=$(awk '/^\[/{h=($0=="[health]")} h&&$1=="composed_kernel_mark"{gsub(/"/,"",$3);print $3}' "$HERE/device.toml")
[ -n "$mark" ] || say fail "device.toml's [health] has no composed_kernel_mark"
grep -qxF "COMPOSED_KERNEL_MARK='$mark'" "$OUT/x/etc/lpoco-health/health.env" || say fail "the root's health.env lacks COMPOSED_KERNEL_MARK='$mark' (device.toml's [health] composed_kernel_mark)"
[ ! -e "$HERE/tests/health/base/composed-base.sh" ] || say fail "tests/health/base/composed-base.sh is still here: lpoco-health's 96-composed-base.sh replaces it"
! grep -q 'device/base/composed-base.sh' "$HERE/parts/lab/health.toml" || say fail "parts/lab/health.toml still carries composed-base.sh"
say pass "proven/$n composes '$exp' (device.toml's [[composition]]), health.env carries COMPOSED_KERNEL_MARK='$mark', no walleye copy of composed-base.sh"
