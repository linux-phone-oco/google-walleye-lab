#!/bin/sh
# walleye-osfact-services-read, run on the lab host: does device.toml, packed by osfact 0.10.0, give a switch_root run that reads, over ssh once the root has taken
# over, why its services did not start (item walleye-alpine-profile-enables-services)?
# Passes only when `osfact pack now` takes device.toml and `osfact install now --dry-run` on the plan prints (1) the ssh check starting with the old check,
# `test -e /sbin/init`, (2) in that same command `rc-status -a`, and for EACH service the captured run shows not started (read from
# research/osfact/2026-11-30-switch-root-handover-run/phone-after-handover.txt: a default-runlevel line that is `[ failed ]` or `[  stopped  ]`) its
# `rc-service NAME status` and `cat /etc/init.d/NAME`, (3) the check ending in `true` (a read that prints nothing or fails is not a failed check).
# (`after` is not asked here: tests/host/osfact-switch-root-plan.sh asks it). Read-only on the lab; writes only under OUT.
# Prints `pass|fail|skip walleye-osfact-services-read plan DETAIL`; exit 0 only on pass.
# Environment: OSFACT (osfact 0.9.0 or later), BUILT (kernel, ramdisk, qcom/msm8998-google-walleye.dtb), LAB_TOOLS (a lab-tools checkout at tag osfact-v0.17.0: the Alpine distribution and the commons parts), OUT (a new or empty folder); no defaults.
HERE=$(cd "$(dirname "$0")/../.." && pwd)
say() { echo "$1 walleye-osfact-services-read plan $2"; [ "$1" = pass ]; exit $?; }
[ -x "${OSFACT:-}" ] && [ -d "${BUILT:-}" ] && [ -d "${LAB_TOOLS:-}" ] && [ -n "${OUT:-}" ] || say skip "need OSFACT=binary, BUILT=folder, LAB_TOOLS=folder and OUT=folder: not known yet"
CAP="$HERE/research/osfact/2026-11-30-switch-root-handover-run/phone-after-handover.txt"
[ -s "$CAP" ] || say fail "the captured run $CAP is missing"
mkdir -p "$OUT" && [ -z "$(ls -A "$OUT")" ] || say fail "OUT must be empty or new"
. "$HERE/tests/host/osfact-pack-env.sh"; osfact_pack_env "$OUT" || say fail "LAB_TOOLS has no osfact/distributions/alpine/distribution.toml and parts/"
"$OSFACT" pack now --device "$HERE/device.toml" --distro "$DISTRO" --commons "$COMMONS" --with "$WITH" --built "$BUILT" --out "$OUT/pack" > "$OUT/pack.log" 2>&1 || say fail "pack stopped: see $OUT/pack.log"
"$OSFACT" install now --plan "$OUT/pack/install.toml" --dry-run > "$OUT/dry-run.txt" 2>&1 || say fail "the dry run stopped: see $OUT/dry-run.txt"
grep -E -q '^over ssh to root@172\.16\.43\.1:22: sh -c .test -e /sbin/init' "$OUT/dry-run.txt" || say fail "the dry run's ssh check does not start with sh -c 'test -e /sbin/init (one word for ssh: a bare && reaches test as an argument, run 2026-11-30)"
CHECK=$(grep -E '^over ssh to root@172\.16\.43\.1:22: ' "$OUT/dry-run.txt" | head -1 | tr -d "'" | sed 's/ (tried every second for [0-9]* s)$//')   # the dry run quotes each word for display; ssh gets them joined by spaces
case "$CHECK" in *"rc-status -a"*) ;; *) say fail "the ssh check does not run rc-status -a" ;; esac
# the services the captured run shows not started: the default runlevel's lines ending [ failed ] or [  stopped  ]
sed -n '/^Runlevel: default/,/^Runlevel: boot/p' "$CAP" | grep -E '\[ +(failed|stopped) +\]' | awk '{print $1}' | sort -u > "$OUT/not-started"
[ "$(wc -l < "$OUT/not-started")" -ge 3 ] || say fail "the captured run names fewer than three services not started: $(cat "$OUT/not-started" | tr '\n' ' ')"
for s in $(cat "$OUT/not-started"); do
  case "$CHECK" in *"rc-service $s status"*) ;; *) say fail "the ssh check does not read rc-service $s status" ;; esac
  case "$CHECK" in *"/etc/init.d/$s"*) ;; *) say fail "the ssh check does not read /etc/init.d/$s" ;; esac
done
grep -E "^over ssh" "$OUT/dry-run.txt" | head -1 | grep -q -E "[A-Za-z0-9;]\||\|[A-Za-z0-9;]" && say fail "a word of the ssh check holds a | (an alternation loses its quotes when ssh joins the words, and becomes a pipeline: use grep -e A -e B)"
case "$CHECK" in *"PATH=/sbin:/usr/sbin"*) ;; *) say fail "the ssh check does not put /sbin and /usr/sbin on PATH (a non-login ssh command may lack them)" ;; esac
case "$CHECK" in *"; true; }") ;; *) say fail "the ssh check does not end in true: a read must not decide the check" ;; esac
say pass "ssh check = test -e /sbin/init, rc-status -a, rc-service status and the init script of $(tr '\n' ' ' < "$OUT/not-started")ending in true (osfact $("$OSFACT" --version | cut -d' ' -f2))"
