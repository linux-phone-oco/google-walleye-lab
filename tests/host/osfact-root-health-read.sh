#!/bin/sh
# walleye-root-health-suite-reports-on-the-phone, run on the lab host: does device.toml, packed by osfact, give an install run whose ssh check
# reads the root's own health suite once it has run (decision 2026-12-02-walleye-root-suite-read-through-osfact-install)?
# Passes only when `osfact pack now` packs device.toml, `image-install plan now` makes the plan and `image-install run now --dry-run` on it prints an ssh check that
#  (1) is one word for ssh and starts with `test -e /sbin/init` (a bare && reaches test as an argument, run 2026-11-30),
#  (2) puts /sbin and /usr/sbin on PATH (a non-login ssh command may lack them),
#  (3) waits for /var/lib/lpoco-health/latest.jsonl in a loop under 60 s (image-install ends an ssh try at 60 s: lab-tools image-install/src/install.rs root_shell(c, 60); a killed try prints nothing), the plan retrying every second for check_wait >= 180 s (service settle 120 s + the run),
#  (4) prints rc-status -a, `rc-service lpoco-health status`, /var/log/lpoco-health-boot.log and the report /var/lib/lpoco-health/latest.jsonl, and
#  (5) ends in the report's existence test, so a root whose suite never reported fails the check (a read that prints nothing is not a pass),
# (a report full of failing rows still passes the check: it is a read of what the suite said).
# Sources of the expected words: lab-tools health/suite/lpoco-health.initd (the service: `lpoco-health after-boot`, log /var/log/lpoco-health-boot.log, rc-service name lpoco-health),
# health/src/main.rs (OUT /var/lib/lpoco-health, latest.jsonl; BOOT_SETTLE default 120), research walleye-proven-1-health-shell-is-the-ramdisks-root-never-entered (run 25: none of them existed in the ramdisk's shell).
# Read-only on the lab; writes only under OUT. Prints `pass|fail|skip walleye-root-health-suite-reports-on-the-phone plan DETAIL`; exit 0 only on pass.
# Environment: OSFACT (an osfact binary; first run with the release research version-words-moved names, or a later one), IMAGE_INSTALL (an image-install binary: `sh bin/install-image-install.sh` prints the pinned one's path), BUILT (kernel, ramdisk, qcom/msm8998-google-walleye.dtb), LAB_TOOLS (a lab-tools checkout at the tag bin/install-osfact.sh pins: osfact-vVERSION), OUT (a new or empty folder); no defaults.
# IMAGE: the [images.NAME] whose built files BUILT holds (the pinned osfact refuses a pack that names none while device.toml declares a lease: `--image NAME`; research charger-online-root); no default.
HERE=$(cd "$(dirname "$0")/../.." && pwd)
say() { echo "$1 walleye-root-health-suite-reports-on-the-phone plan $2"; [ "$1" = pass ]; exit $?; }
[ -x "${OSFACT:-}" ] && [ -x "${IMAGE_INSTALL:-}" ] && [ -d "${BUILT:-}" ] && [ -d "${LAB_TOOLS:-}" ] && [ -n "${OUT:-}" ] && [ -n "${IMAGE:-}" ] || say skip "need OSFACT=binary, IMAGE_INSTALL=binary, BUILT=folder, LAB_TOOLS=folder, OUT=folder and IMAGE=name: not known yet"
mkdir -p "$OUT" && [ -z "$(ls -A "$OUT")" ] || say fail "OUT must be empty or new"
. "$HERE/tests/host/osfact-pack-env.sh"; osfact_pack_env "$OUT" || say fail "LAB_TOOLS has no osfact/distributions/alpine/distribution.toml and parts/"
"$OSFACT" pack now --device "$HERE/device.toml" --distro "$DISTRO" --commons "$COMMONS" --with "$WITH" --built "$BUILT" --image "$IMAGE" --out "$OUT/pack" > "$OUT/pack.log" 2>&1 || say fail "pack stopped: see $OUT/pack.log"
P=$(osfact_pack_folder "$OUT/pack.log") || say fail "the pack named no folder: see $OUT/pack.log"
"$IMAGE_INSTALL" plan now --device "$HERE/device.toml" --set "$P/image-set.json" > "$OUT/plan.log" 2>&1 || say fail "no plan was made: see $OUT/plan.log"
"$IMAGE_INSTALL" run now --plan "$P/install.toml" --dry-run > "$OUT/dry-run.txt" 2>&1 || say fail "the dry run stopped: see $OUT/dry-run.txt"
grep -E -q '^over ssh to root@172\.16\.43\.1:22: sh -c .*test -e /sbin/init' "$OUT/dry-run.txt" || say fail "the dry run's ssh check does not start with sh -c 'test -e /sbin/init"
CHECK=$(grep -E '^over ssh to root@172\.16\.43\.1:22: ' "$OUT/dry-run.txt" | head -1 | tr -d "'\"" | sed 's/ (tried every second for [0-9]* s)$//')   # the dry run quotes each word for display; ssh gets them joined by spaces
case "$CHECK" in *"PATH=/sbin:/usr/sbin"*) ;; *) say fail "the ssh check does not put /sbin and /usr/sbin on PATH" ;; esac
for w in "rc-status -a" "rc-service lpoco-health status" "cat /var/log/lpoco-health-boot.log" "cat /var/lib/lpoco-health/latest.jsonl"; do
  case "$CHECK" in *"$w"*) ;; *) say fail "the ssh check does not run: $w" ;; esac
done
case "$CHECK" in *"test -s /var/lib/lpoco-health/latest.jsonl; do sleep 1"*) ;; *) say fail "the ssh check does not wait (sleep 1 loop) for /var/lib/lpoco-health/latest.jsonl" ;; esac
case "$CHECK" in *"; test -s /var/lib/lpoco-health/latest.jsonl; }") ;; *) say fail "the ssh check does not end in the report's existence test: a root whose suite never reported must fail" ;; esac
grep -E "^over ssh" "$OUT/dry-run.txt" | head -1 | grep -q -E "[A-Za-z0-9;]\||\|[A-Za-z0-9;]" && say fail "a word of the ssh check holds a | (an alternation loses its quotes when ssh joins the words)"
LIMIT=$(echo "$CHECK" | sed -n 's/.*-lt \([0-9][0-9]*\) .*/\1/p')
[ -n "$LIMIT" ] && [ "$LIMIT" -ge 5 ] && [ "$LIMIT" -lt 60 ] || say fail "the check's own wait (${LIMIT:-none} s) is not under 60 s: image-install ends an ssh try at 60 s (install.rs root_shell(c, 60)) and a killed try prints nothing"
TRIED=$(grep -E '^over ssh to root@172\.16\.43\.1:22: ' "$OUT/dry-run.txt" | head -1 | sed -n 's/.*(tried every second for \([0-9][0-9]*\) s)$/\1/p')
[ -n "$TRIED" ] && [ "$TRIED" -ge 180 ] || say fail "check_wait (${TRIED:-none} s) is under 180 s: sshd at ~41 s, the service settles 120 s after boot, then runs the suite"
say pass "ssh check waits up to $LIMIT s per try (retried for $TRIED s) for the report, prints rc-status -a, the lpoco-health service, its boot log and latest.jsonl, and fails without the report (osfact $("$OSFACT" --version | cut -d' ' -f2), image-install $("$IMAGE_INSTALL" --version | cut -d' ' -f2))"
