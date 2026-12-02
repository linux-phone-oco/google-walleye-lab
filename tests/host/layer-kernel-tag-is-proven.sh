#!/bin/sh
# walleye-proven-1-root-names-the-wrong-kernel-topic: the tag device.toml's [layer.kernel] declares is the kernel osfact writes into the root's composition
# ("kernel TAG", lab-tools osfact/src/pack.rs add_composition), and composed-base.sh fails the root unless that tag ends in the N of the running release (...-proven-N).
# So [layer.kernel] tag must be the tag of the newest proven image: int/walleye/proven/v7.3/N, N the highest of the [images.proven-N] kernel_tag.
# Source of what is expected: research walleye-proven-1-root-suite-reports-unhealthy-14-of-41 (run 26: release 7.3.0-proven-1-00023-g20c66a9f6063 runs, the root says
# "kernel topic/pmic-wdt-wake-in-suspend", composed-base fails; captured text research/walleye-bootimage/2026-12-02-root-health-suite-run/root.txt).
# Usage: layer-kernel-tag-is-proven.sh [DEVICE_TOML]   Prints `pass|fail walleye-layer-kernel-tag-is-proven host DETAIL`; exit 0 only on pass. Read-only.
HERE=$(cd "$(dirname "$0")/../.." && pwd)
f=${1:-$HERE/device.toml}
say() { echo "$1 walleye-layer-kernel-tag-is-proven host $2"; [ "$1" = pass ]; exit $?; }
have=$(awk '/^\[/{e=($0=="[layer.kernel]")} e&&$1=="tag"{gsub(/"/,"",$3);print $3}' "$f")
[ -n "$have" ] || say fail "$f has no [layer.kernel] tag"
want=$(awk '/^\[images\.proven-[0-9]+\]/{e=1;next} /^\[/{e=0} e&&$1=="kernel_tag"{gsub(/"/,"",$3);print $3}' "$f" | sort -t/ -k5 -n | tail -n1)
[ -n "$want" ] || say fail "$f declares no [images.proven-N] with a kernel_tag"
[ "$have" = "$want" ] || say fail "[layer.kernel] tag is $have; the newest proven image's kernel_tag is $want (the root's composition would name $have)"
say pass "[layer.kernel] tag is $have, the newest proven image's kernel_tag"
