#!/bin/sh
# Proof of tests/host/kernel-modem-ipa.sh, no kernel tree: it passes this repository's fragments and the built config of the image that booted, and fails each way they can lose the symbol.
# Every failing case is an edit of the real kernel/*.config (copied) or of the captured built config. Source of what the symbol needs: tests/fixtures/kernel-text/ipa-Kconfig.txt;
# the built config: tests/fixtures/kernel-text/modem-defconfig-kernel.config.
HERE=$(cd "$(dirname "$0")/../.." && pwd)
C=$HERE/tests/host/kernel-modem-ipa.sh
BUILT=$HERE/tests/fixtures/kernel-text/modem-defconfig-kernel.config
T=$(mktemp -d) || exit 1
trap 'rm -r "$T"' EXIT INT TERM
fresh() { rm -rf "$T/b"; mkdir "$T/b"; cp "$HERE"/kernel/*.config "$T/b/"; cp "$BUILT" "$T/built"; }
want() { out=$(FRAGMENT_DIR=$T/b CONFIG=$T/built sh "$C"); rc=$?
  [ "$rc" = 1 ] || { echo "fail walleye-kernel-modem-ipa-selftest $1: wanted $2, got exit $rc: $out"; exit 1; }
  case "$out" in "fail "*"$2"*) ;; *) echo "fail walleye-kernel-modem-ipa-selftest $1: wanted a failure with '$2', got: $out"; exit 1 ;; esac
}
fresh; out=$(FRAGMENT_DIR=$T/b CONFIG=$T/built sh "$C"); case "$out" in "skip walleye-kernel-modem-ipa host no fragment names it"*) ;; *) echo "fail walleye-kernel-modem-ipa-selftest: $out"; exit 1 ;; esac
fresh; echo "CONFIG_QCOM_IPA=y" >"$T/b/walleye-modem.config"; want "a part fragment builds ipa in again" "names QCOM_IPA"
fresh; echo "CONFIG_QCOM_IPA=m" >>"$T/b/walleye-wdt.config"; want "another fragment names it" "names QCOM_IPA"
fresh; echo "# CONFIG_QCOM_IPA is not set" >>"$T/b/walleye-wdt.config"; want "another fragment takes it away" "names QCOM_IPA"
fresh; rm "$T/b/walleye.config"; want "no base fragment" "no "
fresh; sed -i 's/^CONFIG_QCOM_IPA=m/CONFIG_QCOM_IPA=y/' "$T/built"; want "the built config has ipa built in" "does not read CONFIG_QCOM_IPA=m"
fresh; sed -i '/^CONFIG_QCOM_QMI_HELPERS=y/d' "$T/built"; want "the built config lacks the QMI helpers" "which QCOM_IPA selects"
fresh; rm "$T/built"; want "no built config where one is named" "no built config"
echo "pass walleye-kernel-modem-ipa-selftest the fragments and the built config pass and each of seven edits fails"
