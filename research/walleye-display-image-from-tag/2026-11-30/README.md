# The display image from the panel series' tag (2026-11-30, item walleye-parts-into-topics, the display part)

Built on the lab, no phone touched. The image's kernel, modules and dtb come from the tag `int/walleye/ufs-off-panel-series/v7.3/2` (commit 73131617b); no `dt/` file and no panel build/ fragment is an input.

Commands, in order (shell glue; a worktree of the tag at `$AGENT_BUILD/linux-panel-series`, output in `$AGENT_BUILD/out-panel-series`):
- `make ... defconfig`, `merge_config.sh` with build/walleye.config then build/walleye-display-late.config, `olddefconfig`, `make LLVM=1 DTC_FLAGS=-@ Image.gz modules qcom/msm8998-google-walleye.dtb` (clang 23.1.5): version `7.3.0-00012-g73131617b63e`.
- dtb: `-panel-base.dts` includes the tag's unedited board file and adds what an image of ours needs (as research/walleye-board-image-from-tag/2026-11-29/): the two overlay-collision deletions, tps61099 disabled, ramoops as stock Android lays it. `build/gen-overlay-stubs.sh` makes the same 126 stubs as the board image's (the stub text is equal below its header), `-panel.dts` is base plus stubs, `clock_gcc` in /__symbols__ pointed at the real gcc with fdtput: dtb 71c980fd. Host checks on it pass: ufs-off-image, dtbo-overlay-merges, overlay-collisions (0), overlay-clock-gcc, adreno-smmu-disabled.
- modules: `modules_install`, then `modprobe --show-depends msm` and `panel-samsung-s6e3fa5` give the display set: 12 modules (b-r5-smmu-id's list had 13; `mdt_loader` is built in on this tree, CONFIG_QCOM_MDT_LOADER=y), depmod run.
- ramdisk 8f0bbeba: b-r5-smmu-id's (its init, busybox, walleye-stripes, delay 5) with the new modules (`lpoco-bringup initramfs build --codec xz`); the files other than the modules are equal to the control's (init compared byte for byte).
- image: `lpoco-bringup image swap` on b-r5-smmu-id's image with the Image.gz (6358e84a), the dtb and the ramdisk, the control's command line (no iommu.passthrough), twice: 3565f2d8, equal. `image check`: 12 ok; ufs-off-image: pass. `image ensure display-panel-series --seed` takes it into the store.

What differs between this dtb and the display images' (c6d840a7) is NOT known to matter yet: the board topic's reserved-memory map (venus, mba, slpi, no ipa/gpu/wlan blocks) is not the old dt/ file's; the display boot does not use those blocks. One keeper run says (procedures.display-smmu-on-on-the-pixel-2, now naming this image, 12 modules).
Not known yet: that it boots, that the panel binds, display-boot-clean. Kernel and ramdisk are seeds (a rebuild of the kernel is not proved equal).
Retiring dt/msm8998-google-walleye-display*.dts and build/walleye-display*.config waits on that run, in the same change as its pass.
