# Panel-series display dtb against B-r5-smmu-id's, read on the host (2026-11-30)

Item walleye-display-panel-series-dtb-diff, decision 2026-11-30-walleye-msm-silent-read-by-dtb-diff-first. No phone touched.

Inputs
- known good: the dtb appended in boot-b-r5-smmu-id.img (sha256 840755cf...; `lpoco-bringup image unpack`, appended.dtb 91764 bytes), witnessed display (research walleye-display-identity-client-list-run-1-witnessed).
- new: display-panel-series/parts/qcom/msm8998-google-walleye-panel.dtb (sha256 71c980fd...), kernel 7.3.0-00012-g73131617b63e (tag int/walleye/ufs-off-panel-series/v7.3/2).
- both `dtc -I dtb -O dts`; the display subtree (display-subsystem@c900000 and its children) cut out, phandle numbers masked (they renumber between the files); `display-subtree.diff` is the diff of the two masked subtrees.
- msm.ko of that tag (`modinfo -F alias`): the OF aliases.

Found
- Compatibles, status, reg, clock-names, interrupts, port/endpoint graph, iommus, power-domains, HDMI children: the same in both. The whole subtree differs only in: `resets` placed elsewhere (same value), the dsi0 label `mdss_dsi0`, endpoint order, `vdd-supply` absent on dsi@c994000 in the new, and the panel's pinctrl `sleep` state absent in the new. None of these is a reason for a driver never to probe (a missing supply is a dummy regulator or a printed -ENODEV, a missing pinctrl state is optional).
- msm.ko carries an alias for every compatible of the nodes: qcom,msm8998-mdss, qcom,msm8998-dpu, qcom,mdss-dsi-ctrl, qcom,dsi-phy-10nm-8998, qcom,hdmi-tx-8998, qcom,hdmi-phy-8998 (the panel's samsung,s6e3fa5 is panel-samsung-s6e3fa5.ko's).
- smem node, its hwlock and CONFIG_QCOM_SMEM=y are the same in both dtbs and the kernel config.
- Both kernels are 7.3 (the known good 7.3.0-00011-gb24d9bc68235-dirty): the dtb is not the difference.

So the dtb diff does not name the cause: NOT KNOWN YET.

Where a silent failure can come from (read in the tag's source, not run): drivers/gpu/drm/msm/msm_mdss.c:380 calls qcom_ubwc_config_get_data(), which returns -EPROBE_DEFER without a line when qcom_smem_is_available() is false (drivers/soc/qcom/ubwc_config.c). A deferred probe prints nothing in dmesg; the run's logs have no sysfs deferred list. Candidate, not proven; the decision's second step reads it: one phone try that reads /sys/kernel/debug/devices_deferred and /sys/bus/platform/devices/c900000.display-subsystem/ (driver link), with drm.debug and fw_devlink's dyndbg.
