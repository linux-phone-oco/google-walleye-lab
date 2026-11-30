#!/bin/sh
# Proves tests/host/dtb-overlay-targets-stubbed.sh on the lab host, on images that ran: the unstubbed panel-series image (f43d8bd5, the one runs 1 to 7 booted) fails on mdss_dsi0 alone,
# the stubbed one (3abf8a3c) and the known-good b-r5-smmu-id pass. The tool's own cases run in its cargo tests, on text captured from these images (tests/fixtures/dtb-text).
set -eu
HERE=$(cd "$(dirname "$0")" && pwd)
B=${BUILD:-$HOME/Projects/walleye-build}
total=0; ran=0
want() { # NAME EXPECTED IMAGE
  [ -r "$3" ] || { echo "skip $1: no file at $3: not known yet"; return 0; }
  ran=$((ran+1))
  got=$(sh "$HERE/dtb-overlay-targets-stubbed.sh" "$3" | tail -1 | cut -d' ' -f1 || true)
  if [ "$got" = "$2" ]; then echo "ok   $1"; else echo "FAIL $1: got $got, want $2"; total=$((total+1)); fi
}
want "the unstubbed panel-series image fails" fail "$B/images-display-panel-series/boot-display-panel-series-f43d8bd5.img"
want "the stubbed panel-series image passes" pass "$B/images-display-panel-series/boot-display-panel-series.img"
want "the known-good image passes" pass "$B/images-display-reset-smmu-id/boot-b-r5-smmu-id.img"
[ $ran -gt 0 ] || { echo "skip dtb-overlay-targets-stubbed-selftest: no image on this host: not known yet"; exit 0; }
[ $total -eq 0 ] || { echo "dtb-overlay-targets-stubbed-selftest: $total failed" >&2; exit 1; }
echo "pass dtb-overlay-targets-stubbed-selftest"
