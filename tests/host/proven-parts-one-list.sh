#!/bin/sh
# walleye-proven-2-repack-awake-and-mark, run on the lab host: does the newest proven image's root compose exactly the parts of the lab's one proven list?
# Passes only when the newest proven image - the N of device.toml's [layer.kernel] tag int/walleye/proven/v7.3/N, built in WALLEYE_BUILD/proven-N - has
#   1. a pack.log whose line "image: alpine parts: ..." is, word for word, the line `osfact pack now --dry-run --with PROVEN_WITH` prints (PROVEN_WITH: tests/host/osfact-pack-env.sh,
#      the one place the parts of a proven image are named; no pack.sh of a proven image types its own),
#   2. a root whose usr/share/osfact/composition has one "part NAME" line for each of those parts, no other, and
#   3. a health.env in that root whose COMPOSED_KERNEL_MARK is device.toml's [health] composed_kernel_mark (lpoco-health's 96-composed-base.sh reads it), with walleye's own
#      composed-base.sh gone (no tests/health/base/composed-base.sh, no copy in parts/lab/health.toml).
# Sources: the item's proof (data/backlog.json walleye-proven-2-repack-awake-and-mark); run 28 (proven/2's pack typed its own --with and lacked health/awake; research walleye-run-27-composed-base-reads-the-scm-suffix);
# the dry run's line from osfact 0.26.4 pack (captured text: ~/Projects/walleye-build/proven-2/pack.log, line 2); lab-tools health/suite/checks/base/96-composed-base.sh (the mark's reader).
# Environment: OSFACT (osfact 0.26.4), LAB_TOOLS (a lab-tools checkout whose parts/ holds console/readable and health/awake), WALLEYE_BUILD (default ~/Projects/walleye-build), OUT (a new or empty folder).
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
[ -r "$D/pack.log" ] && [ -r "$D/pack/root.tar.gz" ] || say skip "no pack.log and pack/root.tar.gz in $D (the newest proven image is not built on this machine): not known yet"
PROVEN_WITH=$(osfact_proven_with) || say fail "tests/host/osfact-pack-env.sh names no proven list"
"$OSFACT" pack now --dry-run --device "$HERE/device.toml" --distro "$DISTRO" --commons "$COMMONS" --with "$PROVEN_WITH" --built "$D/parts" --out "$OUT/dry" > "$OUT/dry.log" 2>&1 || say fail "the dry run of the proven list stopped: see $OUT/dry.log"
want=$(grep '^image: ' "$OUT/dry.log")
[ -n "$want" ] || say fail "the dry run printed no 'image:' line: see $OUT/dry.log"
have=$(grep '^image: ' "$D/pack.log")
[ "$have" = "$want" ] || say fail "proven/$n's pack.log says '$have'; the proven list ($PROVEN_WITH) composes '$want'"
mkdir "$OUT/x" && tar -xzf "$D/pack/root.tar.gz" -C "$OUT/x" ./usr/share/osfact/composition ./etc/lpoco-health/health.env || say fail "root.tar.gz has no composition or health.env"
got=$(grep '^part ' "$OUT/x/usr/share/osfact/composition" | cut -d' ' -f2 | sort | tr '\n' ' ')
exp=$(echo "${want#image: alpine parts: }" | tr -d ',' | tr ' ' '\n' | sort | tr '\n' ' ')
[ "$got" = "$exp" ] || say fail "proven/$n's composition names the parts '$got', the proven list composes '$exp'"
mark=$(awk '/^\[/{h=($0=="[health]")} h&&$1=="composed_kernel_mark"{gsub(/"/,"",$3);print $3}' "$HERE/device.toml")
[ -n "$mark" ] || say fail "device.toml's [health] has no composed_kernel_mark"
grep -qxF "COMPOSED_KERNEL_MARK='$mark'" "$OUT/x/etc/lpoco-health/health.env" || say fail "the root's health.env lacks COMPOSED_KERNEL_MARK='$mark' (device.toml's [health] composed_kernel_mark)"
[ ! -e "$HERE/tests/health/base/composed-base.sh" ] || say fail "tests/health/base/composed-base.sh is still here: lpoco-health's 96-composed-base.sh replaces it"
! grep -q 'device/base/composed-base.sh' "$HERE/parts/lab/health.toml" || say fail "parts/lab/health.toml still carries composed-base.sh"
say pass "proven/$n composes '$exp' (the proven list), health.env carries COMPOSED_KERNEL_MARK='$mark', no walleye copy of composed-base.sh"
