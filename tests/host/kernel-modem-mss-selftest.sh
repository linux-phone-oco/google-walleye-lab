#!/bin/sh
# Proof of tests/host/kernel-modem-mss.sh, no kernel tree: it passes this repository's fragments and the built config of the image that booted, and fails each way they can lose a symbol.
# Every failing case is an edit of the real kernel/*.config (copied) or of the captured built config. Source of what the symbols need: tests/fixtures/kernel-text/modem-mss-Kconfig.txt;
# the built config: tests/fixtures/kernel-text/modem-defconfig-kernel.config.
HERE=$(cd "$(dirname "$0")/../.." && pwd)
C=$HERE/tests/host/kernel-modem-mss.sh
BUILT=$HERE/tests/fixtures/kernel-text/modem-defconfig-kernel.config
T=$(mktemp -d) || exit 1
trap 'rm -r "$T"' EXIT INT TERM
fresh() { rm -rf "$T/b"; mkdir "$T/b"; cp "$HERE"/kernel/*.config "$T/b/"; cp "$BUILT" "$T/built"; }
want() { # WHAT REASON (a substring the failure must carry)
  out=$(FRAGMENT_DIR=$T/b CONFIG=$T/built sh "$C") ; rc=$?
  case "$rc" in 1) ;; *) echo "fail walleye-kernel-modem-mss-selftest $1: wanted $2, got exit $rc: $out"; exit 1 ;; esac
  case "$out" in "fail "*"$2"*) ;; *) echo "fail walleye-kernel-modem-mss-selftest $1: wanted a failure with '$2', got: $out"; exit 1 ;; esac
}
fresh; out=$(FRAGMENT_DIR=$T/b CONFIG=$T/built sh "$C"); case "$out" in "skip walleye-kernel-modem-mss host walleye.config keeps what the drivers need"*) ;; *) echo "fail walleye-kernel-modem-mss-selftest: $out"; exit 1 ;; esac
fresh; echo "CONFIG_QCOM_Q6V5_MSS=y" >"$T/b/walleye-modem.config"; want "a part fragment builds the modem driver in again" "names a modem driver"
fresh; echo "CONFIG_QCOM_RMTFS_MEM=m" >>"$T/b/walleye-wdt.config"; want "another fragment names rmtfs memory" "names a modem driver"
fresh; echo "# CONFIG_QCOM_Q6V5_MSS is not set" >>"$T/b/walleye-wdt.config"; want "another fragment takes the modem driver away" "names a modem driver"
fresh; sed -i 's/^CONFIG_QCOM_SYSMON=y/CONFIG_QCOM_SYSMON=m/' "$T/b/walleye.config"; want "SYSMON =m" "which the modem needs"
fresh; sed -i "/^CONFIG_QRTR_SMD=y/d" "$T/b/walleye.config"; want "QRTR_SMD missing" "which the modem needs"
fresh; sed -i "/^CONFIG_RPMSG_QCOM_GLINK_SMEM=y/d" "$T/b/walleye.config"; want "GLINK_SMEM missing" "which the modem needs"
fresh; echo "CONFIG_QCOM_SYSMON=m" >>"$T/b/walleye-wdt.config"; want "another fragment takes SYSMON back" "undoes it"
fresh; echo "# CONFIG_QRTR is not set" >>"$T/b/walleye-wdt.config"; want "another fragment takes QRTR back" "undoes it"
fresh; rm "$T/b/walleye.config"; want "no base fragment" "no "
fresh; sed -i 's/^CONFIG_QCOM_Q6V5_MSS=m/CONFIG_QCOM_Q6V5_MSS=y/' "$T/built"; want "the built config has the modem driver built in" "does not read CONFIG_QCOM_Q6V5_MSS=m"
fresh; sed -i '/^CONFIG_QCOM_RMTFS_MEM=m/d' "$T/built"; want "the built config has no rmtfs memory" "does not read CONFIG_QCOM_RMTFS_MEM=m"
fresh; sed -i "s/^CONFIG_QCOM_PD_MAPPER=y/CONFIG_QCOM_PD_MAPPER=m/" "$T/built"; want "the built config has the pd-mapper as a module" "does not read CONFIG_QCOM_PD_MAPPER=y"
fresh; rm "$T/built"; want "no built config where one is named" "no built config"
echo "pass walleye-kernel-modem-mss-selftest the fragments and the built config pass and each of thirteen edits fails"
