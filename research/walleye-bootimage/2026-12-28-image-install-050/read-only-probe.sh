#!/bin/sh
# NOT RUN ON A PHONE. For walleye's keeper under a go: WALLEYE_SERIAL=... sh -x read-only-probe.sh
# Reads system_a while Android runs from slot b; writes nothing on the phone. Needs adbd as root (adb root),
# given back however it ends. No room on /data. What it asks: android-write-constructs.txt beside it.
# Ends in the PASS line, or stops at the first line that does not hold (sh -x shows which).
set -eu
cd "$(dirname "$0")"
s=${WALLEYE_SERIAL:?set WALLEYE_SERIAL}
w=$(mktemp -d)
trap 'timeout 60 adb -s "$s" unroot || true; rm -r "$w"' EXIT
trap 'exit 1' INT TERM HUP

[ "$(timeout 60 adb -s "$s" shell getprop ro.boot.slot_suffix)" = _b ]
timeout 60 adb -s "$s" root
timeout 60 adb -s "$s" wait-for-device
[ "$(timeout 60 adb -s "$s" shell id -u)" = 0 ]
# shellcheck disable=SC2016  # $KSH_VERSION is the phone's
timeout 60 adb -s "$s" shell 'uname -r; getprop ro.build.id; toybox --version; echo "$KSH_VERSION"'
# 2684354560: system_a's size (device.toml, [install.android]'s comment)
[ "$(timeout 60 adb -s "$s" shell blockdev --getsize64 /dev/block/by-name/system_a)" = 2684354560 ]

# image-install's read-back script over 512 MiB of system_a: 32 pieces, then the sum; nothing on stderr
timeout 180 adb -s "$s" shell "$(cat read-back-system_a.device.txt)" >"$w/pieces" 2>"$w/err"
[ ! -s "$w/err" ]
[ "$(grep -c '^PIECE$' "$w/pieces")" = 32 ]
one=$(timeout 180 adb -s "$s" shell 'dd if=/dev/block/by-name/system_a bs=4096 count=131072 2>/dev/null | sha256sum | cut -d" " -f1')
[ "$(tail -n 1 "$w/pieces")" = "$one" ]

# the same sum taken inside $( ), as the write takes the staged copy's: PIECE gets out, the sum alone is kept
timeout 180 adb -s "$s" shell "$(cat sum-in-substitution-system_a.device.txt)" >"$w/inside" 2>"$w/err"
[ ! -s "$w/err" ]
[ "$(grep -c '^PIECE$' "$w/inside")" = 32 ]
[ "$(tail -n 1 "$w/inside")" = "got $one" ]

# a script that refuses comes back as status 1, with its words
status=0
timeout 60 adb -s "$s" shell 'set -e; [ -e /dev/block/by-name/no_such ] || { echo refused >&2; exit 1; }; echo on' >"$w/out" 2>"$w/err" || status=$?
[ "$status" = 1 ]
[ "$(cat "$w/err")" = refused ]
[ ! -s "$w/out" ]

echo "PASS read-only probe: system_a's first 512 MiB $one, the same in 32 pieces, inside \$( ) and in one dd"
