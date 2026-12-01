#!/bin/sh
# Proof of tests/host/kernel-touch-f12.sh: it fails on the captured RMI4 lines of tag /1's .config (the run-19 image, F12 not set), passes once F12 is =y, fails each other loss.
# Source: tests/fixtures/kernel-text/touch-defconfig-1-rmi4.txt (captured from the built .config of de62d24f); research walleye-touch-run-19-no-f12.
HERE=$(cd "$(dirname "$0")/../.." && pwd)
C=$HERE/tests/host/kernel-touch-f12.sh
F=$HERE/tests/fixtures/kernel-text/touch-defconfig-1-rmi4.txt
T=$(mktemp -d) || exit 1
trap 'rm -r "$T"' EXIT INT TERM
want() { # CONFIGFILE REASON
  out=$(sh "$C" "$1"); rc=$?
  [ "$rc" = 1 ] || { echo "fail walleye-kernel-touch-f12-selftest: wanted exit 1 with '$2', got $rc: $out"; exit 1; }
  case "$out" in "fail "*"$2"*) ;; *) echo "fail walleye-kernel-touch-f12-selftest: wanted '$2', got: $out"; exit 1 ;; esac
}
want "$F" "CONFIG_RMI4_F12=y (it reads: # CONFIG_RMI4_F12 is not set)"
sed 's/^# CONFIG_RMI4_F12 is not set/CONFIG_RMI4_F12=y/' "$F" >"$T/ok"
out=$(sh "$C" "$T/ok") || { echo "fail walleye-kernel-touch-f12-selftest: the good config failed: $out"; exit 1; }
sed 's/^CONFIG_RMI4_I2C=m/# CONFIG_RMI4_I2C is not set/' "$T/ok" >"$T/noi2c"; want "$T/noi2c" "CONFIG_RMI4_I2C=m"
sed 's/^CONFIG_RMI4_CORE=m/CONFIG_RMI4_CORE=y/' "$T/ok" >"$T/corey"; want "$T/corey" "CONFIG_RMI4_CORE=m"
out=$(sh "$C" "$T/none"); case "$out" in "skip "*) ;; *) echo "fail walleye-kernel-touch-f12-selftest: no file: $out"; exit 1 ;; esac
echo "pass walleye-kernel-touch-f12-selftest the captured /1 lines fail, F12=y passes, each of three losses fails, a missing config skips"
