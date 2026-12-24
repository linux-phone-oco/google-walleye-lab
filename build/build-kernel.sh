#!/bin/sh
# Build the walleye kernel: kernel.org v7.3 plus linux-phone-oco/linux topic/pmic-wdt-wake-in-suspend (e123d3bff; our dts needs its &pm8998_wdt), arm64 defconfig + kernel/walleye.config, and our
# own dt/msm8998-google-walleye.dts copied into the tree (the tree stays pristine but for one Makefile line and, when it lacks them, the commits of topic/walleye-fuel-gauge-rfc cherry-picked as commits).
#
#   [EXTRA_CONFIG="FRAGMENT ..."] build-kernel.sh KERNEL_TREE OUT_DIR   (EXTRA_CONFIG: config fragments, paths as given - relative to the current directory - merged after walleye.config, e.g. $PWD/kernel/walleye-wdt.config)
#
# Writes OUT_DIR/{Image.gz,msm8998-google-walleye.dtb (UFS off),msm8998-google-walleye-f.dtb,msm8998-google-walleye-ufs.dtb (the UFS-on variant of the z11-z13 experiments, not for any new image),.config}. Same ways as surya's kernel builds:
# a git worktree of the shared kernel clone, out-of-tree O=, clang (LLVM=1). Needs no phone.
set -eu
K=${1:?usage: build-kernel.sh KERNEL_TREE OUT_DIR}
OUT=${2:?usage: build-kernel.sh KERNEL_TREE OUT_DIR}
HERE=$(cd "$(dirname "$0")/.." && pwd)
QCOM=$K/arch/arm64/boot/dts/qcom
cp "$HERE/dt/msm8998-google-walleye-overlay-stubs.dtsi" "$HERE/dt/msm8998-google-walleye.dts" "$HERE/dt/msm8998-google-walleye-f.dts" "$HERE/dt/msm8998-google-walleye-ufs.dts" "$QCOM/"
grep -q 'msm8998-google-walleye.dtb' "$QCOM/Makefile" ||
  sed -i 's/^dtb-\$(CONFIG_ARCH_QCOM)\t+= msm8998-asus-novago-tp370ql.dtb$/&\ndtb-$(CONFIG_ARCH_QCOM)\t+= msm8998-google-walleye.dtb/' "$QCOM/Makefile"
grep -q 'msm8998-google-walleye.dtb' "$QCOM/Makefile" || { echo "build-kernel: Makefile line not added" >&2; exit 1; }
grep -q 'msm8998-google-walleye-f.dtb' "$QCOM/Makefile" ||
  sed -i 's/^dtb-\$(CONFIG_ARCH_QCOM)\t+= msm8998-google-walleye.dtb$/&\ndtb-$(CONFIG_ARCH_QCOM)\t+= msm8998-google-walleye-f.dtb/' "$QCOM/Makefile"
grep -q 'msm8998-google-walleye-f.dtb' "$QCOM/Makefile" || { echo "build-kernel: f Makefile line not added" >&2; exit 1; }
grep -q 'msm8998-google-walleye-ufs.dtb' "$QCOM/Makefile" ||
  sed -i 's/^dtb-\$(CONFIG_ARCH_QCOM)\t+= msm8998-google-walleye-f.dtb$/&\ndtb-$(CONFIG_ARCH_QCOM)\t+= msm8998-google-walleye-ufs.dtb/' "$QCOM/Makefile"
grep -q 'msm8998-google-walleye-ufs.dtb' "$QCOM/Makefile" || { echo "build-kernel: ufs Makefile line not added" >&2; exit 1; }
grep -q pm8998_wdt "$QCOM/pm8998.dtsi" || { echo "build-kernel: the tree lacks the pmic-wdt series (no pm8998_wdt in pm8998.dtsi)" >&2; exit 1; }
mkdir -p "$OUT/b"
# our dts enables &pmi8998_fg, a label of the fuel gauge RFC (item walleye-fuel-gauge): a tree without it gets the commits of its topic branch (FUEL_GAUGE_TOPIC, default topic/walleye-fuel-gauge-rfc; the tree is a worktree of the kernel clone, which holds the branch), never a half-built dts
if ! grep -q 'pmi8998_fg:' "$QCOM/pmi8998.dtsi"; then
  FG=${FUEL_GAUGE_TOPIC:-topic/walleye-fuel-gauge-rfc}
  git -C "$K" rev-parse --verify -q "$FG^{commit}" >/dev/null || { echo "build-kernel: $K has no branch $FG (a worktree of ~/Projects/linux-phone-oco/linux sees it)" >&2; exit 1; }
  [ "$(git -C "$K" rev-list --count "v7.3..$FG")" = 3 ] || { echo "build-kernel: $FG is not the three fuel gauge commits any more; a changed series is a new image, say so here" >&2; exit 1; }
  git -C "$K" cherry-pick $(git -C "$K" rev-list --reverse "v7.3..$FG") >/dev/null || { git -C "$K" cherry-pick --abort >/dev/null 2>&1; echo "build-kernel: the commits of $FG did not apply to $K" >&2; exit 1; }
fi
grep -q 'pmi8998_fg:' "$QCOM/pmi8998.dtsi" || { echo "build-kernel: the tree lacks the fuel gauge node (pmi8998_fg in pmi8998.dtsi)" >&2; exit 1; }
# WORKAROUND(msm-headers-hash-order): the display driver writes its register headers in the order of Python's hash of names, so msm.ko's build id differs from one build to the next; a fixed seed makes it one.
export PYTHONHASHSEED=0
M="make -C $K ARCH=arm64 LLVM=1 O=$OUT/b"
$M defconfig >/dev/null
"$K/scripts/kconfig/merge_config.sh" -m -O "$OUT/b" "$OUT/b/.config" "$HERE/kernel/walleye.config" ${EXTRA_CONFIG:-} >/dev/null
$M olddefconfig >/dev/null
# the initramfs carries no modules: what the gadget, the charger and the watchdog stand on must be built in
for s in QCOM_WDT USB_CONFIGFS_MASS_STORAGE RD_XZ PHY_QCOM_QUSB2 USB_DWC3_QCOM USB_CONFIGFS USB_CONFIGFS_ACM USB_CONFIGFS_ECM USB_CONFIGFS_RNDIS PSTORE_RAM PINCTRL_MSM8998 MSM_GCC_8998 MSM_GPUCC_8998 SERIAL_MSM QCOM_SPMI_RRADC CHARGER_QCOM_SMB2 PM8916_WATCHDOG POWER_RESET_QCOM_PON SCSI_UFSHCD_PLATFORM SCSI_UFS_QCOM PHY_QCOM_QMP_UFS BLK_DEV_SD EFI_PARTITION; do
  grep -q "^CONFIG_$s=y" "$OUT/b/.config" || { echo "build-kernel: CONFIG_$s is not =y" >&2; exit 1; }
done
# -@: our dtb carries /__symbols__ and the stub nodes, so the bootloader's dtbo overlay merge can succeed (build/gen-overlay-stubs.sh)
DTC_FLAGS=-@ $M -j"$(nproc)" Image.gz qcom/msm8998-google-walleye.dtb qcom/msm8998-google-walleye-f.dtb qcom/msm8998-google-walleye-ufs.dtb
cp "$OUT/b/arch/arm64/boot/Image.gz" "$OUT/b/arch/arm64/boot/dts/qcom/msm8998-google-walleye.dtb" "$OUT/b/arch/arm64/boot/dts/qcom/msm8998-google-walleye-f.dtb" "$OUT/b/arch/arm64/boot/dts/qcom/msm8998-google-walleye-ufs.dtb" "$OUT/b/.config" "$OUT/"
ls -l "$OUT/Image.gz" "$OUT/msm8998-google-walleye.dtb"
