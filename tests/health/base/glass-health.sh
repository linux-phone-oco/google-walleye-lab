#!/bin/sh
# walleye's own check: the lit glass, as the kernel and the panel answer for it - the vsync rate, DSI errors, underruns and
# the panel's power mode (item walleye-proven-7-glass-health; the attended read of runs 52 and 53). The reading and its
# judgement are walleye-glass-health (tools/walleye-glass-health); here it gets debugfs mounted and the kernel log.
. "${LPOCO_HEALTH_LIB:-/usr/lib/devlab/health/lib.sh}"
command -v walleye-glass-health >/dev/null 2>&1 || { say glass-health display-panel skip "not measured: no walleye-glass-health in this root"; exit 0; }
d=${LPOCO_HEALTH_ROOT:-}/sys/kernel/debug
[ -d "$d/dri" ] || mount -t debugfs none "$d" 2>/dev/null
klog | walleye-glass-health
