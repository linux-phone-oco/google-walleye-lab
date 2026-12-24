#!/bin/sh
# walleye-touch-topic-enables-rmi4-f12 (items walleye-touch-image, walleye-parts-into-topics), run on the lab host or in CI: does the touch image's kernel config build the 2D touch function, so the Synaptics S3708AR
# reports a touchscreen and not only a device with EV=1 - and does no fragment of kernel/ name an RMI4 symbol, so the image takes them from the touch topic's defconfig commit alone
# (kernel/walleye.config's three RMI4 =y lines retired 2026-12-03; a fragment's line would override the topic's)?
# Sources: research walleye-touch-run-19-no-f12 (the tag's .config said '# CONFIG_RMI4_F12 is not set'; dmesg showed no F12 line; input-devices.txt EV=1, no ABS axes);
# drivers/input/rmi4/Kconfig (RMI4_F12 is a bool, so it can only be =y, inside rmi_core which RMI4_CORE=m builds); tests/fixtures/kernel-text/touch-defconfig-1-rmi4.txt is the RMI4 lines of tag /1's built .config
# (the run-19 image), touch-defconfig-2-rmi4.txt those of tag /2's (the image whose kernel config the proven images share), both captured;
# research/walleye-bootimage/2026-12-02-touch-image/README.md (the fragment's lines 'would override the topic's defconfig commit').
# Usage: kernel-touch-f12.sh [CONFIG]   Environment: FRAGMENT_DIR (default kernel), WALLEYE_BUILD (default ~/Projects/walleye-build; the image's kernel.config is WALLEYE_BUILD/touch-defconfig/kernel.config)
# Prints `pass|fail|skip walleye-kernel-touch-f12 host DETAIL`; exit 0 only on pass.
HERE=$(cd "$(dirname "$0")/../.." && pwd)
B=${FRAGMENT_DIR:-$HERE/kernel}
C=${1:-${WALLEYE_BUILD:-$HOME/Projects/walleye-build}/touch-defconfig/kernel.config}
say() { echo "$1 walleye-kernel-touch-f12 host $2"; [ "$1" = pass ]; exit $?; }
[ -r "$B/walleye.config" ] || say fail "no $B/walleye.config"
for f in "$B"/*.config; do
  l=$(grep -m1 -E '^(# )?CONFIG_RMI4_[A-Z0-9_]+[= ]' "$f") && say fail "$f names an RMI4 symbol, which the image takes from the touch topic's defconfig: $l"
done
[ -r "$C" ] || say skip "no fragment names an RMI4 symbol; no $C (the touch image's built config is not on this machine): not known yet"
for l in CONFIG_RMI4_CORE=m CONFIG_RMI4_I2C=m CONFIG_RMI4_F12=y; do
  grep -qx "$l" "$C" || say fail "$C does not read $l (it reads: $(grep -m1 "$(echo "${l%%=*}" | sed 's/^CONFIG_//')[ =]" "$C"))"
done
say pass "no fragment names an RMI4 symbol; $C reads RMI4_CORE=m, RMI4_I2C=m and RMI4_F12=y"
