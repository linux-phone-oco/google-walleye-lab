#!/bin/sh
# walleye's own check: the running kernel is walleye's one kernel - built from a tag int/walleye/proven/v7.3/N of the list
# proven in kernel/topics.toml (every proven part's topic, the board dts and defconfig inside them), so its release ends
# in -proven-N (LOCALVERSION). Fails on every per-part kernel (7.3.0-00011-gb24d9bc68235-dirty on 2026-11-28) until
# item walleye-proven-list is done (decision 2026-11-29-walleye-kernel-work-in-topics-one-proven-list, in docs).
. /usr/lib/devlab/health/lib.sh
rel=$(cat /proc/sys/kernel/osrelease 2>/dev/null)
if [ -z "$rel" ]; then
	say kernel-from-proven-list kernel skip "no /proc/sys/kernel/osrelease to read (not known yet)"
	exit 0
fi
ok=
case "$rel" in
*-proven-[0-9]*) ok=true ;;
esac
check kernel-from-proven-list kernel "$ok" "release $rel (wanted: ...-proven-N, from int/walleye/proven/v7.3/N)"
