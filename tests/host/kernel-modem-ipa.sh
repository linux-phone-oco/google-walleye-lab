#!/bin/sh
# walleye-kernel-modem-ipa (items walleye-modem-net-port-ipa-node, walleye-parts-into-topics), run on the lab host or in CI: does the modem image's config (arm64 defconfig + kernel/walleye.config, no part fragment:
# build/walleye-modem.config retired 2026-12-03) leave CONFIG_QCOM_IPA as defconfig gives it, =m (the ramdisk loads ipa.ko: tests/host/modem-ramdisk.sh, MODULES=1), and does no fragment name it?
# With a built .config (CONFIG): does it read QCOM_IPA=m? With a kernel tree: does defconfig + walleye.config read back QCOM_IPA=m and what it selects =y?
# Source: tests/fixtures/kernel-text/ipa-Kconfig.txt (QCOM_IPA defaults =m in defconfig; depends on NET, QCOM_SMEM, INTERCONNECT, QCOM_RPROC_COMMON, QCOM_AOSS_QMP || =n; selects QCOM_MDT_LOADER, QCOM_PAS, QCOM_QMI_HELPERS)
# and tests/fixtures/kernel-text/modem-defconfig-kernel.config (the built config of the image run 22 booted: QCOM_IPA=m, the three selected =y).
# Usage: kernel-modem-ipa.sh [KERNEL_TREE]   Environment: FRAGMENT_DIR (default kernel), CONFIG (a built .config to read back too). Prints `pass|fail|skip walleye-kernel-modem-ipa host DETAIL`; exit 0 only on pass.
HERE=$(cd "$(dirname "$0")/../.." && pwd)
B=${FRAGMENT_DIR:-$HERE/kernel}
K=${1:-}
say() { echo "$1 walleye-kernel-modem-ipa host $2"; [ "$1" = pass ]; exit $?; }
[ -r "$B/walleye.config" ] || say fail "no $B/walleye.config"
for f in "$B"/*.config; do
  if grep -E "^(CONFIG_QCOM_IPA=|# CONFIG_QCOM_IPA is not set)" "$f" >/dev/null; then say fail "$f names QCOM_IPA, which the image takes =m from defconfig: $(grep -m1 -E '^(# )?CONFIG_QCOM_IPA[= ]' "$f")"; fi
done
if [ -n "${CONFIG:-}" ]; then
  [ -r "$CONFIG" ] || say fail "no built config at $CONFIG"
  grep -qx "CONFIG_QCOM_IPA=m" "$CONFIG" || say fail "$CONFIG does not read CONFIG_QCOM_IPA=m"
  for s in QCOM_PAS QCOM_MDT_LOADER QCOM_QMI_HELPERS; do grep -qx "CONFIG_$s=y" "$CONFIG" || say fail "$CONFIG does not read CONFIG_$s=y, which QCOM_IPA selects"; done
fi
[ -n "$K" ] || say skip "no fragment names it; no kernel tree given, so the merged .config is not read back: not known yet"
command -v "${CROSS_COMPILE:-aarch64-linux-gnu-}gcc" >/dev/null || command -v gcc >/dev/null || say skip "no compiler to run the kernel's kconfig: not known yet"
[ -x "$K/scripts/kconfig/merge_config.sh" ] || say skip "$K is not a kernel tree: not known yet"
T=$(mktemp -d) || say skip "no temp dir"
trap 'rm -r "$T"' EXIT INT TERM
M="make -s -C $K ARCH=arm64 O=$T"
$M defconfig >"$T/log" 2>&1 || say fail "defconfig: $(tail -n1 "$T/log")"
"$K/scripts/kconfig/merge_config.sh" -m -O "$T" "$T/.config" "$B/walleye.config" >/dev/null 2>&1 || say fail "merge_config of the fragment failed"
$M olddefconfig >"$T/log" 2>&1 || say fail "olddefconfig: $(tail -n1 "$T/log")"
grep -qx "CONFIG_QCOM_IPA=m" "$T/.config" || say fail "the merged .config reads $(grep -m1 "CONFIG_QCOM_IPA[ =]" "$T/.config"), not CONFIG_QCOM_IPA=m"
for s in QCOM_PAS QCOM_MDT_LOADER QCOM_QMI_HELPERS; do grep -qx "CONFIG_$s=y" "$T/.config" || say fail "the merged .config reads $(grep -m1 "CONFIG_${s}[ =]" "$T/.config"), not CONFIG_$s=y"; done
say pass "defconfig + walleye.config of $K read back QCOM_IPA =m, QCOM_PAS, QCOM_MDT_LOADER and QCOM_QMI_HELPERS =y"
