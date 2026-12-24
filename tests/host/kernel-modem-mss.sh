#!/bin/sh
# walleye-kernel-modem-mss (items walleye-modem-mss-image, walleye-parts-into-topics), run on the lab host or in CI: does the modem image's config (arm64 defconfig + kernel/walleye.config, no part fragment:
# build/walleye-modem.config retired 2026-12-03) leave the modem subsystem driver and the rmtfs memory driver as defconfig gives them, =m (the ramdisk loads them: tests/host/modem-ramdisk.sh, MODULES=1),
# with the symbols they need =y in walleye.config (QRTR, QRTR_SMD, QCOM_PD_MAPPER, QCOM_SYSMON, RPMSG_QCOM_GLINK_SMEM), and does no fragment name the drivers or take a needed symbol back?
# With a built .config (CONFIG): does it read both =m? With a kernel tree: does defconfig + walleye.config read back both =m and QRTR, QCOM_PD_MAPPER =y?
# Source: tests/fixtures/kernel-text/modem-mss-Kconfig.txt (v7.3's Kconfig blocks; QCOM_Q6V5_MSS depends on `QCOM_SYSMON || =n` and `RPMSG_QCOM_GLINK_SMEM || =n`) and
# tests/fixtures/kernel-text/modem-defconfig-kernel.config (the built config of the image run 22 booted: both drivers =m).
# Usage: kernel-modem-mss.sh [KERNEL_TREE]   Environment: FRAGMENT_DIR (default kernel), CONFIG (a built .config to read back too)
# Prints `pass|fail|skip walleye-kernel-modem-mss host DETAIL`; exit 0 only on pass.
HERE=$(cd "$(dirname "$0")/../.." && pwd)
B=${FRAGMENT_DIR:-$HERE/kernel}
K=${1:-}
say() { echo "$1 walleye-kernel-modem-mss host $2"; [ "$1" = pass ]; exit $?; }
base=$B/walleye.config
[ -r "$base" ] || say fail "no $base"
for s in QRTR QRTR_SMD QCOM_PD_MAPPER QCOM_SYSMON RPMSG_QCOM_GLINK_SMEM; do grep -qx "CONFIG_$s=y" "$base" || say fail "$base does not set CONFIG_$s=y, which the modem needs"; done
for f in "$B"/*.config; do
  if grep -E "^(CONFIG_(QCOM_Q6V5_MSS|QCOM_RMTFS_MEM)=|# CONFIG_(QCOM_Q6V5_MSS|QCOM_RMTFS_MEM) is not set)" "$f" >/dev/null; then say fail "$f names a modem driver, which the image takes =m from defconfig: $(grep -m1 -E '^(# )?CONFIG_(QCOM_Q6V5_MSS|QCOM_RMTFS_MEM)[= ]' "$f")"; fi
  if grep -E "^(CONFIG_(QRTR|QRTR_SMD|QCOM_PD_MAPPER|QCOM_SYSMON|RPMSG_QCOM_GLINK_SMEM)=[mn]|# CONFIG_(QRTR|QRTR_SMD|QCOM_PD_MAPPER|QCOM_SYSMON|RPMSG_QCOM_GLINK_SMEM) is not set)" "$f" >/dev/null; then say fail "$f undoes it: $(grep -m1 -E '^(# )?CONFIG_(QRTR|QRTR_SMD|QCOM_PD_MAPPER|QCOM_SYSMON|RPMSG_QCOM_GLINK_SMEM)([= ].*is not set|=[mn])' "$f")"; fi
done
if [ -n "${CONFIG:-}" ]; then
  [ -r "$CONFIG" ] || say fail "no built config at $CONFIG"
  for s in QCOM_Q6V5_MSS QCOM_RMTFS_MEM; do grep -qx "CONFIG_$s=m" "$CONFIG" || say fail "$CONFIG does not read CONFIG_$s=m"; done
  for s in QRTR QRTR_SMD QCOM_PD_MAPPER QCOM_SYSMON RPMSG_QCOM_GLINK_SMEM; do grep -qx "CONFIG_$s=y" "$CONFIG" || say fail "$CONFIG does not read CONFIG_$s=y, which the modem needs"; done
fi
[ -n "$K" ] || say skip "walleye.config keeps what the drivers need; no kernel tree given, so the merged .config is not read back: not known yet"
command -v "${CROSS_COMPILE:-aarch64-linux-gnu-}gcc" >/dev/null || command -v gcc >/dev/null || say skip "no compiler to run the kernel's kconfig: not known yet"
[ -x "$K/scripts/kconfig/merge_config.sh" ] || say skip "$K is not a kernel tree: not known yet"
T=$(mktemp -d) || say skip "no temp dir"
trap 'rm -r "$T"' EXIT INT TERM
M="make -s -C $K ARCH=arm64 O=$T"
$M defconfig >"$T/log" 2>&1 || say fail "defconfig: $(tail -n1 "$T/log")"
"$K/scripts/kconfig/merge_config.sh" -m -O "$T" "$T/.config" "$base" >/dev/null 2>&1 || say fail "merge_config of the fragment failed"
$M olddefconfig >"$T/log" 2>&1 || say fail "olddefconfig: $(tail -n1 "$T/log")"
for s in QCOM_Q6V5_MSS QCOM_RMTFS_MEM; do grep -qx "CONFIG_$s=m" "$T/.config" || say fail "the merged .config reads $(grep -m1 "CONFIG_${s}[ =]" "$T/.config"), not CONFIG_$s=m"; done
for s in QRTR QCOM_PD_MAPPER; do grep -qx "CONFIG_$s=y" "$T/.config" || say fail "the merged .config reads $(grep -m1 "CONFIG_${s}[ =]" "$T/.config"), not CONFIG_$s=y"; done
say pass "defconfig + walleye.config of $K read back QCOM_Q6V5_MSS and QCOM_RMTFS_MEM =m, QRTR and QCOM_PD_MAPPER =y"
