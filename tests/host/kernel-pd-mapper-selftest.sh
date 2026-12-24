#!/bin/sh
# Proof of tests/host/kernel-pd-mapper.sh, no kernel tree: it passes this repository's fragments and fails each way they can lose the symbol.
# Every failing case is an edit of the real kernel/*.config (copied), as the banner selftests edit captured text. Source of what the symbol needs: tests/fixtures/kernel-text/pd-mapper-Kconfig.txt.
HERE=$(cd "$(dirname "$0")/../.." && pwd)
C=$HERE/tests/host/kernel-pd-mapper.sh
T=$(mktemp -d) || exit 1
trap 'rm -r "$T"' EXIT INT TERM
fresh() { rm -rf "$T/b"; mkdir "$T/b"; cp "$HERE"/kernel/*.config "$T/b/"; }
want() { # WHAT EXPECTED-WORD
  out=$(FRAGMENT_DIR=$T/b sh "$C") ; rc=$?
  case "$2:$rc" in pass:0|fail:1|skip:1) ;; *) echo "fail walleye-kernel-pd-mapper-selftest $1: wanted $2, got exit $rc: $out"; exit 1 ;; esac
  case "$out" in "$2 "*|"skip "*) ;; *) echo "fail walleye-kernel-pd-mapper-selftest $1: wanted $2, got: $out"; exit 1 ;; esac
}
fresh; out=$(FRAGMENT_DIR=$T/b sh "$C"); case "$out" in "skip walleye-kernel-pd-mapper host the fragments set it"*) ;; *) echo "fail walleye-kernel-pd-mapper-selftest: $out"; exit 1 ;; esac
fresh; sed -i '/^CONFIG_QCOM_PD_MAPPER=y/d' "$T/b/walleye.config"; want "the symbol missing" fail
fresh; sed -i 's/^CONFIG_QCOM_PD_MAPPER=y/CONFIG_QCOM_PD_MAPPER=m/' "$T/b/walleye.config"; want "the symbol =m" fail
fresh; sed -i 's/^CONFIG_QRTR=y/CONFIG_QRTR=m/' "$T/b/walleye.config"; want "QRTR =m, which would make the symbol =m" fail
fresh; echo "# CONFIG_QCOM_PD_MAPPER is not set" >>"$T/b/walleye-wdt.config"; want "another fragment takes it back" fail
fresh; echo "CONFIG_QCOM_PD_MAPPER=y" >>"$T/b/walleye.config"; want "the symbol set twice" fail
echo "pass walleye-kernel-pd-mapper-selftest the fragments pass and each of five edits fails"
