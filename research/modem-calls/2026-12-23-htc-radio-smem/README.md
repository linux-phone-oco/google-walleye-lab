# The modem image with the HTC radio item (2026-12-23, item walleye-modem-htc-radio-smem)

Built on the lab host; no phone touched.

- `spec.md`: what stock does, written from its source by a researcher; the driver was written from that page.
- The driver: linux-phone-oco/linux `topic/htc-radio-smem` (20ac475908fb on v7.3; docs upstream item htc-radio-smem):
  a binding for the bootloader's `htc,htc_radio_smem` node and `drivers/soc/qcom/htc_radio_smem.c`
  (QCOM_HTC_RADIO_SMEM). Compiled alone with W=1: no warning; checkpatch --strict on the file: clean; on the two
  commits: the missing Signed-off-by (the sender's to add, as on our other topics), the Co-Authored-By form and the
  MAINTAINERS note. Its comment, Kconfig help and commit message say the modem stays in factory test without the
  item: not shown yet - to be reworded by what the run shows, before any sending; the binding names the subsystem's
  maintainer where the submitter belongs.
  dt_binding_check NOT run (no dtschema on the lab machine).
- `overlay-node.txt`: the phone's own overlay (entry 3 of the control dtbo.img) merged on the host into the modem
  image's dtb adds `htc_radio_smem` under soc@0 - the node the driver binds to. On the phone the same node showed as
  a platform device on z21 (~/lab-material/walleye/z21-try1/platform-devices.txt); NOT read on a modem image run.
- Tag `int/walleye/ufs-off-modem-radio/v7.3/1` (commit d0856a950106): list ufs-off-modem-radio of kernel/topics.toml.
  `git diff` against the modem-part tag: four files (Kconfig, Makefile, the driver, the binding), nothing under arch/,
  so the dtb is [images.modem-defconfig]'s own (38b60632).
- `build-kernel.sh.txt`, `kernel-config-lines.txt`: defconfig + build/walleye.config, 7.3.0-00015-gd0856a950106,
  QCOM_HTC_RADIO_SMEM=y; System.map has htc_radio_smem_probe and modules.builtin names the driver.
- `modules-stage.sh.txt`: the three modules of this kernel (rmtfs_mem, qcom_q6v5_mss, ipa; the old ramdisk's are
  another release's and would not load).
- `swap.sh.txt`, `ramdisk-build.txt` (40 ok), `image-build.txt` (25 ok), `SHA256SUMS.txt`: image af5cbe0d, ramdisk
  cc9ef94d, kernel a8a4d432, firmware tar 9073e47e unchanged. `lpoco bringup image check`: 12 ok.

## Not known yet (one keeper run: WALLEYE_BOOT_IMAGE=modem-radio, procedures/modem-boot-on-the-pixel-2)

That it boots; that dmesg holds `htc-radio-smem soc@0:htc_radio_smem: radio item written: pid 0x1bc, run mode 0`
(the driver's one line; a line `no /chosen/radio`, `unable to ...` or `has N bytes` says why not, and no line at
all says the node did not bind); that the modem's operating mode is no longer factory-test (the modem-operating-mode
check of modem-up, which fails on runs 42 and 44).

## Reading the run beside run 44 (the review's note)

modem-radio differs from modem-defconfig by more than the driver: its kernel was built today with clang 23.1.7 (the
old one with 23.1.5) and from today's build/walleye.config, which no longer has the CONFIG_RMI4_* lines the old
kernel's config had. The reads' dmesg filter now also keeps lines naming htc.radio (procedures/steps/src/modem_reads.rs),
so a run that stops before its last read still shows whether the item was written.
