# The display image whose panel answers (2026-12-23, item walleye-panel-power-mode-read)

Built on the lab; no phone touched. Nothing here was measured on a phone: whether a DSI read returns on our host is not known yet.

## The kernel change

- `topic/walleye-panel-s6e3fa5` 635fe258b944 -> f2ea0c8d8aa3, one commit: `drm/panel: samsung-s6e3fa5: Check the power mode after display on`.
  After the on sequence, in prepare, `mipi_dsi_dcs_get_power_mode`; `Panel does not show after display on: power mode 0x%02x` (dev_err) when display-on (bit 2)
  or sleep-out (bit 4) is not set; `Failed to read the power mode: %d` (dev_warn) when the read fails. Prepare does not fail on either. The driver has no enable
  callback: display on is the last write of prepare, so the read stands there.
- `topic/panel-power-mode-debugfs` 48fd46906737, one commit on the panel topic, carried (upstream item panel-power-mode-debugfs, held): the debugfs file
  `power_mode` in the connector's `panel` folder (`/sys/kernel/debug/dri/0/DSI-1/panel/power_mode`, read in source; asked of one DRM folder, since dri/0 is a link to the device's named folder and a glob over both prints it twice - found by the review), one line
  `panel=prepared|unprepared rc=N power_mode=0xNN|unread`. A mutex keeps the read apart from prepare and unprepare; an unprepared panel is not asked.
- Both: `checkpatch --strict` clean but for the sign-off (his to add), W=1 compile clean, pushed and read back with `git ls-remote`.
- The DSI host's own error status is not reachable from a panel driver: under our kernel it is the log's `dsi_err_worker: status=%x` line (dsi_host.c:1575),
  which the glass read already counts; beside the value the file gives the read's own return code.

## The tag and the image

- List `ufs-off-panel-series` gained the carried topic after the panel topic: tag `int/walleye/ufs-off-panel-series/v7.3/5` (tag object 2173d175, commit
  bf5376d0f5e9, version 7.3.0-00016-gbf5376d0f5e9), published.
- Kernel: as the 2026-11-30 image (build-kernel.sh.txt): `make defconfig`, `merge_config.sh -m` with build/walleye.config only, `olddefconfig`,
  `make LLVM=1 DTC_FLAGS=-@ Image.gz modules qcom/msm8998-google-walleye.dtb` (clang 23.1.7; the control was built with 23.1.5). Image.gz 5f79a401.
- Modules: `modules_install` (INSTALL_MOD_STRIP=1), `modprobe --show-depends` of msm and panel-samsung-s6e3fa5: the same 15 in the control's order
  (display-modules.list); depmod run on those 15.
- Ramdisk 486a0e0a (ramdisk.spec, `lpoco bringup initramfs build --codec xz`, twice equal): the control's init, display-delay, busybox, walleye-stripes and
  udhcpd.conf (each `cmp` equal), the new list and modules.
- Image a76e7d74: `lpoco bringup image swap` on display-panel-series-defconfig (f954ffb3), twice equal; `image check` 12 ok; its dtb and header words equal
  the control's (`cmp`, `diff` of boot.toml); `image ensure display-panel-power-mode --seed`: built from its recipe, equal to its declared sha256.
  Parts: ~/Projects/walleye-build/display-power-mode (SHA256SUMS-parts.txt here).

## The host's checks

- `cargo run --example panel_holds_power_mode_read -- IMAGE` (procedures/steps): passes the new image, fails display-panel-series-defconfig
  ("no mipi_dsi_dcs_get_power_mode, no panel=prepared rc=0 power_mode=0x%02x").
- The glass read asks the file in each reading and says four signs: panel_prepared, panel_power_mode, panel_display_on, panel_sleep_out; an image without
  the file says "not known yet" with the shell's words and the reading goes on. Rehearsal against the fake phone: lit 0x9c (stock Android's answer, research
  walleye-glass-android-ref), blanked "not known yet (the panel is not prepared)". Dry run with WALLEYE_BOOT_IMAGE=display-panel-power-mode: 19 of 19 steps.

## Not known yet

That the image boots as its control did; that a DSI read returns on our host (a -110 shows as `rc=-110 power_mode=unread` and a warning in the log);
what the S6E3FA5 answers under our kernel; that blanked through fb0/blank the panel is unprepared (read in source). One keeper run:
`WALLEYE_BOOT_IMAGE=display-panel-power-mode procedures/glass-read-on-the-pixel-2.rs`.
