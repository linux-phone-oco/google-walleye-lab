#!/bin/sh
# Proof of tests/host/kernel-touch-f12.sh: it fails on the captured RMI4 lines of tag /1's .config (the run-19 image, F12 not set), passes on tag /2's captured lines, fails each other loss,
# and fails when a fragment of kernel/ names an RMI4 symbol (set or unset) while this repository's fragments pass.
# Source: tests/fixtures/kernel-text/touch-defconfig-1-rmi4.txt (captured from the built .config of de62d24f) and touch-defconfig-2-rmi4.txt (from the built .config of 4176b4eb, tag /2); research walleye-touch-run-19-no-f12.
HERE=$(cd "$(dirname "$0")/../.." && pwd)
C=$HERE/tests/host/kernel-touch-f12.sh
F=$HERE/tests/fixtures/kernel-text/touch-defconfig-1-rmi4.txt
G=$HERE/tests/fixtures/kernel-text/touch-defconfig-2-rmi4.txt
T=$(mktemp -d) || exit 1
trap 'rm -r "$T"' EXIT INT TERM
want() { # CONFIGFILE REASON
  out=$(sh "$C" "$1"); rc=$?
  [ "$rc" = 1 ] || { echo "fail walleye-kernel-touch-f12-selftest: wanted exit 1 with '$2', got $rc: $out"; exit 1; }
  case "$out" in "fail "*"$2"*) ;; *) echo "fail walleye-kernel-touch-f12-selftest: wanted '$2', got: $out"; exit 1 ;; esac
}
want "$F" "CONFIG_RMI4_F12=y (it reads: # CONFIG_RMI4_F12 is not set)"
out=$(sh "$C" "$G") || { echo "fail walleye-kernel-touch-f12-selftest: this repository's fragments with the captured /2 lines failed: $out"; exit 1; }
sed 's/^CONFIG_RMI4_I2C=m/# CONFIG_RMI4_I2C is not set/' "$G" >"$T/noi2c"; want "$T/noi2c" "CONFIG_RMI4_I2C=m"
sed 's/^CONFIG_RMI4_CORE=m/CONFIG_RMI4_CORE=y/' "$G" >"$T/corey"; want "$T/corey" "CONFIG_RMI4_CORE=m"
out=$(sh "$C" "$T/none"); case "$out" in "skip "*) ;; *) echo "fail walleye-kernel-touch-f12-selftest: no file: $out"; exit 1 ;; esac
fresh() { rm -rf "$T/b"; mkdir "$T/b"; cp "$HERE"/kernel/*.config "$T/b/"; }
frag() { # REASON: the check on the fragments of $T/b with the good config
  out=$(FRAGMENT_DIR=$T/b sh "$C" "$G"); rc=$?
  [ "$rc" = 1 ] || { echo "fail walleye-kernel-touch-f12-selftest: wanted exit 1 with '$1', got $rc: $out"; exit 1; }
  case "$out" in "fail "*"$1"*) ;; *) echo "fail walleye-kernel-touch-f12-selftest: wanted '$1', got: $out"; exit 1 ;; esac
}
fresh; echo "CONFIG_RMI4_I2C=y" >>"$T/b/walleye.config"; frag "names an RMI4 symbol"
fresh; echo "# CONFIG_RMI4_F12 is not set" >>"$T/b/walleye-wdt.config"; frag "names an RMI4 symbol"
fresh; rm "$T/b/walleye.config"; frag "no $T/b/walleye.config"
echo "pass walleye-kernel-touch-f12-selftest the captured /1 lines fail, the captured /2 lines pass, each of two losses fails, a missing config skips, a fragment naming an RMI4 symbol (set or unset) fails"
