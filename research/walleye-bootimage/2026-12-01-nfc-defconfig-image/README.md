# The NFC image with no part fragment (2026-12-01, item walleye-parts-into-topics, the NFC part)

Built on the lab; no phone touched.

## The change in the kernel clone

- `topic/walleye-nfc` @ 6a1c4ab66a4c (pushed, read back with `git ls-remote`): one commit on `topic/walleye-board`, `OURS(walleye-nfc): arm64: dts: qcom: msm8998-google-walleye: Add the NFC controller`: the PN553 at 0x28 on `blsp2_i2c2`, interrupt gpio92 (level high), enable gpio116, the two pin states (pull-up), in the OnePlus 5's form. Every value is the one of dt/msm8998-google-walleye.dts (its comment names research walleye-nfc-android-dtb-read and walleye-nfc-clock-and-minus-121). No Signed-off-by (his to add).
- arm64 defconfig already has `CONFIG_NFC=m`, `NFC_NCI=m`, `NFC_NXP_NCI=m`, `NFC_NXP_NCI_I2C=m` (read in the topic's tree), so there is no defconfig commit, unlike the display part. `build/walleye-nfc.config` made them `=y` and RFKILL `=y` only so the old ramdisk needed no modules.
- The dtb builds (`make LLVM=1 qcom/msm8998-google-walleye.dtb`). `dtbs_check` was NOT run: the lab machine has no dtschema; NOT KNOWN YET.
- Upstream item `walleye-nfc` (docs PR 1106); list `ufs-off-nfc` in kernel/topics.toml (the board, the watchdog as list ufs-off, the NFC topic); tag `int/walleye/ufs-off-nfc/v7.3/1` (tag object 0553e192, commit 551243abf00a, 7.3.0-00012-g551243abf00a), published.

## The image

- kernel: `make defconfig`, `merge_config.sh -m` with build/walleye.config ONLY, `olddefconfig` (build-kernel.sh.txt here); the grep of the built .config: RFKILL=m, NFC=m, NFC_NCI=m, NFC_NXP_NCI=m, NFC_NXP_NCI_I2C=m, QCOM_MDT_LOADER=y. `make LLVM=1 DTC_FLAGS=-@ Image.gz modules` as a transient unit: Image.gz 3a81a3b6.
- dtb: `msm8998-google-walleye-nfc-base.dts` (the upstream-tries wrapper, same text), `-nfc-stubs.dtsi` (build/gen-overlay-stubs.sh from dtbo entry 3 of the control's dtbo.img, 126 stubs, dtb-stubs.sh.txt here), `clock_gcc` pointed at /soc@0/clock-controller@100000 with fdtput, then build/dtb-crossover/s1-dsi-symbol-stub.dtsi laid with tools/walleye-dtb-crossover (without it dtb-overlay-targets-stubbed fails: mdss_dsi0 names the real DSI host): 05299974.
  The nfc@28 node reads back from the dtb (`nxp,pn553 nxp,nxp-nci-i2c`), tps61099 is disabled.
- ramdisk 6506c0a4 (first built 89644aee): the nfc image's files (init, busybox, walleye-nfc-up, udhcpd.conf, each equal to the control's, net 43) with the five modules the NFC set needs, in `modprobe --show-depends nxp-nci_i2c` order (rfkill, nfc, nci, nxp-nci, nxp-nci_i2c) in /modules.list, which the roof's init insmods before the gadget (ramdisk.spec, modules.list here), depmod files, `lpoco bringup initramfs build --codec xz --net 43`.
- image `nfc-defconfig`: `lpoco bringup image swap` on `nfc` (header, command line, size and AVB footer are nfc's), twice equal: e2d2ec2b (first built 673a4ca3: see the correction below). `image ensure nfc-defconfig --seed` and `--rebuild`: built from the recipe, equal to the declared sha256. Parts in ~/Projects/walleye-build/nfc-defconfig (SHA256SUMS, kernel.config).
- host checks (run on the lab): `image check` 12 ok; ufs-off-image pass; dtb-overlay-targets-stubbed pass; dtbo-overlay-merges pass; overlay-collisions pass (0 collisions); overlay-clock-gcc pass; adreno-smmu-disabled pass.

## Not known yet

That it boots, that nxp-nci probes, nfc-present. That the five modules load in order before the gadget (the run shows the init's "insmod ... failed" lines if not). One keeper run of the NFC procedure with this image: its entry boots `[images.nfc]` by a constant, so it first needs to take an image key like the display procedure (item walleye-nfc-procedure-takes-an-image-key).

## Retirement (not done, waits on the run)

When this image passes nfc-present: delete build/walleye-nfc.config, dt/msm8998-google-walleye-nfc.dtso, and the nfc rows' consumers (tests/host/osfact-nfc-ramdisk.sh and osfact-display-nfc-ramdisk.sh read built bytes of the old images and stay while those rows do), in the same change. Modem, touch and UFS the same way.

## Correction (2026-12-01, item walleye-nfc-init-insmod-errno): the first ramdisk had no module files

The first run (research walleye-nfc-defconfig-image-run-insmod-fails) loaded none of the five modules, silently. The archive's own listing (`xz -dc ramdisk | cpio -t` on the image 673a4ca3) shows why: `ramdisk.spec` wrote `dir /lib/modules` AFTER `dir /lib/modules/7.3.0-.../kernel/...` and the `.ko` files. The kernel unpacks one entry at a time with a plain mkdir (init/initramfs.c, `do_name`), never the parents, so every entry under /lib/modules was skipped, and the init's `insmod` found no file (ENOENT). busybox prints that to the console only, which nobody read.
`dir /lib/modules` now comes before its children; the same files, rebuilt with `lpoco bringup initramfs build --codec xz --net 43`: ramdisk 6506c0a4 (the old spec through the same command gives 89644aee again), image e2d2ec2b (the same swap with the old ramdisk gives 673a4ca3 again), `image ensure nfc-defconfig --seed` then `--rebuild` equal to the declared sha256. Host check: procedures/steps `ramdisk_spec` (a file before its folder fails; it failed on the old spec; it covers every ramdisk spec of the lab). NOT KNOWN YET: that the modules then load and nxp-nci probes (one keeper run).
