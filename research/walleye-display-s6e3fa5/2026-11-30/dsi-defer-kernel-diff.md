# Why c994000.dsi defers on the panel-series kernel: the kernel diff, read on the host (2026-11-30)

Item walleye-display-dsi-defer-kernel-diff, decision 2026-11-30-walleye-msm-silent-read-by-dtb-diff-first. Host only, no phone touched.

Compared: int/walleye/display-smmu-id/v7.3/1 (B-r5-smmu-id's kernel, display witnessed) against int/walleye/ufs-off-panel-series/v7.3/2, `git diff --stat` over drivers/gpu/drm/msm, drivers/gpu/drm/panel, drivers/soc/qcom, drivers/base and the display bindings.

Found
- drivers/gpu/drm/msm (all of dsi/, dpu, mdss), drivers/soc/qcom and drivers/base: no difference. The DSI host's code is the same on both.
- The diff is five files: the s6e3fa5 binding, the msm8998-mdss binding (HDMI children), drivers/gpu/drm/panel/{Kconfig,Makefile,panel-samsung-s6e3fa5.c}. So the cause is not a change in the DSI host; it is in what the new panel driver, the board dts or the module set adds to it.
- Where msm's DSI probe can return -EPROBE_DEFER with no line (and so a devices_deferred entry with no reason, as run 2 shows): drivers/gpu/drm/msm/dsi/dsi_host.c msm_dsi_host_init, `devm_regulator_bulk_get_const` (returned raw, no dev_err_probe) for msm8998's "vdd" and "vdda"; a *-supply property whose regulator device is not registered yet gives -EPROBE_DEFER silently (drivers/regulator/of_regulator.c of_regulator_dev_lookup). Every other defer on that path prints: dsi_get_phy (DRM_DEV_ERROR "phy driver is not ready"), dev_err_probe for clocks, OPP, irq, parse_dt.
- The board dts gives the DSI host vdda-supply = vreg_l2a_1p2 only; the known-good dtb also has vdd-supply on dsi@c994000 (dtb diff, research walleye-display-panel-series-dtb-diff). A missing vdd-supply is -ENODEV, then a dummy regulator with a printed warning ("supply vdd not found, using dummy regulator", core.c _regulator_get_common); run 2's dmesg (research walleye-display-panel-series-run-2-dsi-deferred) has no such line and no line of msm's DSI probe at all.
- So the regulator get is either not reached or is where it stops with no line; the host read does not tell which. The panel driver's own supplies (vddio, vci) are a probe of the panel device, which does not exist yet (mipi-dsi bus empty), so they are not what defers c994000.dsi.

Cause: NOT KNOWN YET. Narrowed to: the silent defer in msm_dsi_host_init's regulator get (vdd or vdda), against a vdd-supply the new dts does not give; nothing in the diff of the msm code explains it.

Next (decision 2026-11-30-walleye-msm-silent-read-by-dtb-diff-first, step two): one phone try on the same image reads /sys/kernel/debug/devices_deferred, /sys/class/regulator (is vreg_l2a registered, its supplied_by and whether a "vdd" or dummy is named), /sys/bus/platform/devices/c994000.dsi/ and dyndbg on regulator core. A host try first: add `vdd-supply = <&vreg_l2a_1p2>` is NOT done here (a guess; the known-good dtb's vdd target is read from its dtb first: dtc -I dtb on the appended dtb of boot-b-r5-smmu-id.img).
