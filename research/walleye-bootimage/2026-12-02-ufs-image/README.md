# The UFS image with no part fragment (2026-12-02, item walleye-ufs-image, the UFS part of walleye-parts-into-topics)

Built on the lab; no phone touched. NEVER TO BOOT before the author's word (decision 2026-11-18-walleye-ufs-wait). Tag `int/walleye/ufs-on-board/v7.3/1` (commit 8d146d13d6c3; recipe unchanged, the tag was made 2026-12-01), topic `topic/walleye-ufs` @ 154117b633db.

- kernel (build-kernel.sh.txt, a transient unit, 14 min): `make defconfig`, `merge_config.sh -m` with build/walleye.config ONLY (build/walleye-ufs-root.config is not an input), `olddefconfig`, `make LLVM=1 DTC_FLAGS=-@ Image.gz modules`. walleye.config redefines SCSI_UFS_QCOM and PHY_QCOM_QMP_UFS from =m to =y (the merge says so). Image.gz 450a6f49.
- dtb (dtb-stubs.sh.txt, then dtb-steps.sh.txt): `msm8998-google-walleye-ufs-base.dts` is the NFC image's wrapper text on the tag's board file (the PCIe and QUP deletions, tps61099 off, ramoops as stock lays it); 126 stubs from dtbo entry 3 of the control's dtbo.img; clock_gcc pointed at the real gcc; the DSI symbol stub laid with tools/walleye-dtb-crossover. dtb d8a4f8c5. No dt/ file is an input.
- ramdisk 37e61b1b: the ufs-match image's, unpacked, byte for byte. Header, size and AVB footer come from the control `nfc-defconfig` (the recipe has no command line of its own: the control gives it, and ufs-match's has dyndbg words the manifest's does not). The image is the same bytes with either control.
- image `ufs-on-board`: `lpoco-bringup image swap`, twice equal: 7b401522 (`image check` 12 ok). `image ensure ufs-on-board --rebuild` (seeded from ~/Projects/walleye-build/ufs-on-board/parts): equal to the declared sha256. In ~/Projects/walleye-build/NOT-TO-BOOT-ufs-on-images-ufs-on-board (mode 700, NOT-TO-BOOT.txt, SHA256SUMS-ufs-on-board, the dtb). It is in no [kernels] test list.
- the proof, run on the lab: tests/host/ufs-off-image.sh REFUSES the image ("UFS is on: phy@1da7000 and ufshc@1da4000 status okay", exit 1); tests/host/ufs-match-android.sh on the tag's tree and the dtb: all checks ok (the quirk, the PHY tables, the purge guard, ufshc and phy okay, reset-gpios 153, l26 always on); overlay-collisions 0, dtbo-overlay-merges, overlay-clock-gcc, adreno-smmu-disabled pass; dtb-overlay-targets-stubbed 64 of 64 stubs, 10 real labels the allow list names.

## Not known yet

That it boots (it must not, until the author's word); dtbs_check (no dtschema on the lab machine). The ufs-sustained-read keeper run waits for the author's word.

## Retirement (not done, waits on the run)

When a UFS run passes on this image: delete build/walleye-ufs-root.config and the dt/ UFS variant (item walleye-parts-into-topics).
