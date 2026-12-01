#!/bin/sh
# walleye-nfc-neard-procedure, run on the lab host: does device.toml, packed by osfact 0.18.1, give ONE switch_root run that boots the osfact image from RAM, reads over ssh
# in the root that neard started and polls nfc0 with nfctool, and returns to Android (item walleye-nfc-neard-procedure)?
# Passes only when (1) the root.tar.gz holds neard (/usr/libexec/nfc/neard), nfctool (/usr/bin/nfctool) and the neard runlevel link, (2) `osfact install now --dry-run` on the plan prints
# an ssh check that still starts `sh -c 'test -e /sbin/init` and, in this order, reads nfc-present (/sys/class/nfc/nfc0, the check of tests/health/base/nfc-present.sh), `rc-service neard status`
# and `nfctool -d nfc0 -p` BOUNDED by timeout (nfctool's poll runs its main loop until a target is found or it is signalled: neard tools/nfctool/main.c, nfctool_main_loop_start and nfctool_poll_cb,
# so with no tag in the lab an unbounded poll never ends), and ends in `true` (a read does not decide the check), and (3) the dry run ends with the way back (after = way-back).
# Source of the nfctool arguments: neard tools/nfctool/main.c (-d, --device nfcX; -p, --poll). The pass is the plan, not the phone: whether neard starts and the poll answers is NOT KNOWN YET (the keeper's run reads it).
# Read-only on the lab; writes only under OUT. Prints `pass|fail|skip walleye-nfc-neard-procedure plan DETAIL`; exit 0 only on pass.
# Environment: OSFACT (osfact 0.18.1), BUILT (kernel, ramdisk, qcom/msm8998-google-walleye.dtb), LAB_TOOLS (a checkout at tag osfact-v0.18.1), OUT (a new or empty folder); no defaults.
HERE=$(cd "$(dirname "$0")/../.." && pwd)
say() { echo "$1 walleye-nfc-neard-procedure plan $2"; [ "$1" = pass ]; exit $?; }
[ -x "${OSFACT:-}" ] && [ -d "${BUILT:-}" ] && [ -d "${LAB_TOOLS:-}" ] && [ -n "${OUT:-}" ] || say skip "need OSFACT=binary, BUILT=folder, LAB_TOOLS=folder and OUT=folder: not known yet"
mkdir -p "$OUT" && [ -z "$(ls -A "$OUT")" ] || say fail "OUT must be empty or new"
. "$HERE/tests/host/osfact-pack-env.sh"; osfact_pack_env "$OUT" || say fail "LAB_TOOLS has no osfact/distributions/alpine/distribution.toml and parts/"
"$OSFACT" pack now --device "$HERE/device.toml" --distro "$DISTRO" --commons "$COMMONS" --with "$WITH" --built "$BUILT" --out "$OUT/pack" > "$OUT/pack.log" 2>&1 || say fail "pack stopped: see $OUT/pack.log"
tar -tzf "$OUT/pack/root.tar.gz" > "$OUT/root.list" 2>/dev/null || say fail "root.tar.gz does not list"
for f in usr/libexec/nfc/neard usr/bin/nfctool; do
  grep -q -E "^\.?/?$f\$" "$OUT/root.list" || say fail "the root has no /$f"
done
grep -q -E '^\.?/?etc/runlevels/[a-z]+/neard$' "$OUT/root.list" || say fail "the root has no runlevel link for neard"
"$OSFACT" install now --plan "$OUT/pack/install.toml" --dry-run > "$OUT/dry-run.txt" 2>&1 || say fail "the dry run stopped: see $OUT/dry-run.txt"
grep -E -q '^over ssh to root@172\.16\.43\.1:22: sh -c .test -e /sbin/init' "$OUT/dry-run.txt" || say fail "the dry run's ssh check does not start with sh -c 'test -e /sbin/init"
CHECK=$(grep -E '^over ssh to root@172\.16\.43\.1:22: ' "$OUT/dry-run.txt" | head -1 | tr -d "'" | sed 's/ (tried every second for [0-9]* s)$//')
# each read, in this order: the position of its text in the check must rise
last=0
for want in "/sys/class/nfc/nfc0" "rc-service neard status" "nfctool -l" "timeout" "nfctool -d nfc0 -p"; do
  rest=${CHECK#*"$want"}
  [ "$rest" != "$CHECK" ] || say fail "the ssh check does not hold: $want"
  here=$((${#CHECK} - ${#rest}))
  [ "$here" -gt "$last" ] || say fail "the ssh check holds '$want' out of order"
  last=$here
done
case "$CHECK" in *"timeout "[0-9]*" nfctool -d nfc0 -p"*) ;; *) say fail "nfctool's poll is not bounded by timeout SECONDS (it blocks until a target is found)" ;; esac
case "$CHECK" in *"PATH=/sbin:/usr/sbin"*) ;; *) say fail "the ssh check does not put /sbin and /usr/sbin on PATH" ;; esac
case "$CHECK" in *"; true; }") ;; *) say fail "the ssh check does not end in true: a read must not decide the check" ;; esac
grep -q "^after the last step: the way back below is run (after = \"way-back\")" "$OUT/dry-run.txt" || say fail "the dry run does not end with the way back (after = way-back)"
say pass "ssh check reads nfc0, rc-service neard status and a bounded nfctool poll, ends in true; the root holds neard and nfctool; the way back follows (osfact $("$OSFACT" --version | cut -d' ' -f2))"
