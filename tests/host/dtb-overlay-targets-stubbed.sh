#!/bin/sh
# walleye-dtb-overlay-targets-stubbed, run on the lab host (item walleye-vendor-overlay-targets-stubbed; decision 2026-11-30-walleye-vendor-overlay-targets-resolve-to-stubs):
# does every label the phone's dtbo entry 3 targets name an empty stub in the dtb of each image, but the labels tests/host/dtb-overlay-targets-stubbed.allow names?
# The reading is tools/walleye-dtb-overlay-targets (Rust, tested on text captured from the lab's dtbo and images: tests/fixtures/dtb-text); this script only finds the dtbs.
# Usage: dtb-overlay-targets-stubbed.sh [IMAGE-OR-DTB ...]; with none, the images of device.toml's [kernels] test list that exist on this host (one that does not is listed as not known yet).
# Environment: DTBO (default the lab's control/dtbo.img), DEVICE_TOML, BUILD (the lab's build folder, default ~/Projects/walleye-build).
# Prints one line per image `pass|fail|skip walleye-dtb-overlay-targets-stubbed DETAIL` and a last line of the count; exit 0 only when no image failed and at least one passed.
HERE=$(cd "$(dirname "$0")" && pwd); LAB=$HERE/../..
BUILD=${BUILD:-$HOME/Projects/walleye-build}
DTBO=${DTBO:-$BUILD/control/dtbo.img}
DEV=${DEVICE_TOML:-$LAB/device.toml}
say() { echo "$1 walleye-dtb-overlay-targets-stubbed $2"; [ "$1" = pass ]; exit $?; }
for c in dtc lpoco-bringup cargo; do command -v "$c" >/dev/null || say skip "$c not installed: not known yet"; done
[ -r "$DTBO" ] || say skip "no dtbo at $DTBO: not known yet"
tool() { if [ -n "${WALLEYE_OVERLAY_TARGETS:-}" ]; then "$WALLEYE_OVERLAY_TARGETS" "$@"; else cargo run --locked -q --manifest-path "$LAB/tools/walleye-dtb-overlay-targets/Cargo.toml" -- "$@"; fi; }
T=$(mktemp -d) || say skip "no temp dir"; trap 'rm -rf "$T"' EXIT
if [ $# -eq 0 ]; then
  names=$(awk '/^\[kernels\]/ {f=1; next} /^\[/ {f=0} f && /^test *=/ { sub(/#.*/, ""); gsub(/[^A-Za-z0-9_-]+/, " "); sub(/^ *test */, ""); print; exit }' "$DEV")
  [ -n "$names" ] || say fail "no [kernels] test list in $DEV"
  for x in $(grep -v "^#" "$HERE/dtb-overlay-targets-stubbed.exempt" | cut -d" " -f1); do case " $names " in *" $x "*) ;; *) say fail "exempt image $x is not in the [kernels] test list: remove its line";; esac; done
  set --
  for n in $names; do
    p=$(awk -v n="$n" '$0 == "[images." n "]" {f=1; next} /^\[/ {f=0} f && /^path *=/ { gsub(/^path *= *"|".*$/, ""); print; exit }' "$DEV")
    set -- "$@" "$n=$p"
  done
fi
fail=0; ok=0; skipped=0
for a in "$@"; do
  case $a in *=*) label=${a%%=*}; in=$BUILD/${a#*=};; *) label=$a; in=$a;; esac
  if grep -q "^$label " "$HERE/dtb-overlay-targets-stubbed.exempt"; then echo "skip walleye-dtb-overlay-targets-stubbed $label: exempt ($(grep "^$label " "$HERE/dtb-overlay-targets-stubbed.exempt" | cut -d" " -f2- | cut -c1-70)...): not known yet"; skipped=$((skipped+1)); continue; fi
  [ -f "$in" ] || { echo "skip walleye-dtb-overlay-targets-stubbed $label: no file at $in: not known yet"; skipped=$((skipped+1)); continue; }
  if [ "$(head -c 8 "$in" | tr -d '\000')" = "ANDROID!" ]; then
    lpoco-bringup image unpack "$in" --device "$DEV" --out "$T/$label" >/dev/null 2>&1 || { echo "fail walleye-dtb-overlay-targets-stubbed $label: lpoco-bringup cannot unpack $in"; fail=$((fail+1)); continue; }
    dtb=$T/$label/appended.dtb
  else dtb=$in; fi
  if out=$(tool --dtb "$dtb" --dtbo "$DTBO" --allow "$HERE/dtb-overlay-targets-stubbed.allow"); then ok=$((ok+1)); else fail=$((fail+1)); fi
  echo "$label $out"
  rm -rf "${T:?}/$label"
done
[ "$fail" -eq 0 ] && [ "$ok" -gt 0 ] || say fail "$ok image(s) pass, $fail fail, $skipped not known yet"
say pass "$ok image(s) pass, $skipped not known yet (exempt or absent)"
