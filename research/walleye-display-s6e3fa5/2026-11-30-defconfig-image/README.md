# The display image with no part fragment (2026-11-30, item walleye-parts-into-topics, the display part)

Built on the lab; no phone touched.

## What the defconfig lacked (read, not guessed)

`make defconfig` of the tag's tree (kernel 7.3, clang) against build/walleye-display-late.config, symbol by symbol:
`DRM`, `DRM_MSM`, `DRM_MSM_DPU`, `DRM_MSM_DSI`, `DRM_MSM_DSI_10NM_PHY`, `DRM_FBDEV_EMULATION`, `FRAMEBUFFER_CONSOLE`, `QCOM_AOSS_QMP`, `QCOM_SMEM`, `MODULES` are already in arm64 defconfig as the fragment has them.
Only `DRM_PANEL_SAMSUNG_S6E3FA5` is missing (`# is not set`), and it is the one line a defconfig commit needs. The fragment's other differences are not the display part:
`BACKLIGHT_CLASS_DEVICE`, `QCOM_LLCC`, `QCOM_OCMEM` (=y there, =m in defconfig: the display set loads them as modules, three more in the ramdisk) and `NETCONSOLE`, `NETCONSOLE_DYNAMIC`, `DYNAMIC_DEBUG` (diagnostics of the late probe, not a part).
`QCOM_MDT_LOADER=y` comes from build/walleye.config (the slpi/PAS lines), not from the display fragment.

## The change

Kernel clone, branch `topic/walleye-panel-s6e3fa5` (bae99f27cd3b -> 635fe258b944, pushed and read back with `git ls-remote`): one commit, `OURS(walleye-panel-s6e3fa5): arm64: defconfig: Enable the Samsung S6E3FA5 panel`, one line, `CONFIG_DRM_PANEL_SAMSUNG_S6E3FA5=m` after SAMSUNG_ATNA33XC20. No Signed-off-by (his to add).
List `ufs-off-panel-series` assembled: tag `int/walleye/ufs-off-panel-series/v7.3/4` (tag object d883f011, commit 2fec0ce5d135, version 7.3.0-00013-g2fec0ce5d135), published; /3's four topics merged unchanged.

## The image

- kernel: `make defconfig`, `merge_config.sh -m` with build/walleye.config ONLY, `olddefconfig`; the grep of the resulting .config: DRM=m, DRM_MSM=m, DRM_PANEL_SAMSUNG_S6E3FA5=m, BACKLIGHT_CLASS_DEVICE=m, QCOM_LLCC=m, QCOM_MDT_LOADER=y. `make LLVM=1 DTC_FLAGS=-@ Image.gz modules qcom/msm8998-google-walleye.dtb` as a transient unit (13.5 min wall): Image.gz a7a8c11b.
- modules: `modules_install` (INSTALL_MOD_STRIP=1), then `modprobe --show-depends msm` and `panel-samsung-s6e3fa5`: 15 modules (the /3 image's 12 plus backlight, ocmem, llcc-qcom), depmod run.
- ramdisk 6522e290: display-panel-series' init, display-delay, busybox, walleye-stripes and udhcpd.conf (copied from its unpacked ramdisk; init byte for byte), new display-modules.list and lib/modules, `lpoco bringup initramfs build --codec xz` from a spec.
- image: `lpoco bringup image swap` on display-panel-series (3abf8a3c) with the new kernel and ramdisk, twice equal: f954ffb3. Its dtb is the control's (the board topic is unchanged between /3 and /4), so the stubbed dtb, header words and command line are the control's. `image check`: 12 ok.
  `image ensure display-panel-series-defconfig --seed` built it from the recipe, equal to the declared sha256.
- host checks: ufs-off-image pass; dtb-overlay-targets-stubbed pass (64 of 64 empty stubs, the 10 allowed real labels); overlay-collisions skipped here (needs its DTBO/DTB env; the dtb is the control's bytes).

## Not known yet

That it boots, that the panel binds, display-boot-clean. One keeper run: `WALLEYE_BOOT_IMAGE=display-panel-series-defconfig procedures/display-smmu-on-on-the-pixel-2.rs`.
That the display set loads in order with llcc-qcom, ocmem and backlight as modules (modprobe's order is dependency order; the run shows it).
The run waits also on the DSI defer still open in the bisect (display-panel-series-xg1..xg5): if /3's kernel does not bind c994000.dsi, neither will this one; its pass compares to the control's result, not to a bound panel by itself.

## Retirement (not done, waits on the run)

When this image passes display-boot-clean: delete dt/msm8998-google-walleye-display.dts, build/walleye-display.config, build/walleye-display-late.config and build-display-late.sh with its users (the NFC ramdisk build, kernel/README.md), in the same change. NFC, modem, touch and UFS the same way.
Parts: ~/Projects/walleye-build/display-defconfig (SHA256SUMS there; kernel.config).
