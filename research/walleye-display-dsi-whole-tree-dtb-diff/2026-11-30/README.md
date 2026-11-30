# Whole-tree dtb diff: panel-series against B-r5-smmu-id's, for the c994000.dsi defer (2026-11-30)

Item walleye-display-dsi-whole-tree-dtb-diff; decision 2026-11-30-walleye-dsi-defer-halved-by-crossover. Host only, no phone touched.

## Inputs (both read from the images the runs booted)

- known good: the dtb appended in boot-display-panel-series-xdtb.img (sha256 05aeb536...), `lpoco-bringup image unpack`; appended.dtb sha256 c6d840a7... (run 6, c994000.dsi bound).
- panel-series: display-panel-series/parts/qcom/msm8998-google-walleye-panel.dtb sha256 3c5af651..., also the dtb appended in boot-display-panel-series.img (f43d8bd5, tag /3; runs 3, 4, 5, c994000.dsi deferred).
- Kernel and ramdisk: the two images carry the same bare kernel (15713796 bytes before the dtb in both) and the same ramdisk (sha256 8f0bbeba...); header and command line equal. The dtb is the only difference between run 5 and run 6.
- Method: `dtc -I dtb -O dts -s`, then `gawk -f build/dts-norm.awk X.dts X.dts` (phandle cells resolved to node paths by the provider's #*-cells, so renumbered phandles compare by meaning), labels stripped from the paths, sorted. Every property of the tree, not the display subtree only. Files here: known-good.norm.txt, panel-series.norm.txt, whole-tree.norm.diff. Parsing is whole: the only lines of either dts that are not a property or a node line are blank; the one unresolved value is the mmcc `clocks` list, renumbered (0x8a/0x8b/0x8c in the good, 0x89/0x8a/0x8b in the new: dsi0 phy, dsi1 phy, hdmi phy in the same order in both, checked by their phandle lines).

## Found

The DSI host's whole dependency chain is equal in both dtbs by meaning: c994000.dsi (every property), its phy c994400 and dsi1, the mmcc and its parent-clock list, rpmpd and the dsi opp table, vdd-supply (l1) and vdda-supply (l2) with their parents (s7, s3, vph-pwr), the ports and endpoints, the dpu and its graph, the HDMI children, /chosen, aliases and the smem node. What differs, whole list (whole-tree.norm.diff):

1. Panel pinctrl: the good has pinctrl-1 "sleep" (mdss-dsi-suspend-state, mdss-te-state) and names `mdss-dsi-active-state`/`mdss-te-state`; the new has only "default", states named `panel-active-state`/`panel-te-state` (same pins, same functions).
2. rpm regulators: `regulator-allow-set-load` on l14 and l22 (the panel's vddio and vci supplies) only in the good; min/max microvolt on l6 and l28 only in the good (the touchscreen's rails).
3. Nodes only in the good: the Synaptics touchscreen on qup@c179000 with its regulator-touch-power, pm8998 wdt, pmi8998 fuel-gauge.
4. reserved-memory: the good has the stock Android layout (venus 94400000, mba 94900000, slpi 94b00000 size 0x700000, ipa_fw_mem, ipa_gsi_mem, gpu_mem 95600000, wlan_msa 95700000); the new has mainline's (mba 94500000, venus 94700000, slpi 94c00000 size 0xf00000, ipa_gpu 95b00000).
5. Root compatible: the good adds "google,wahoo".

So the earlier reads (#1550, #1554) did not miss a display-subtree difference: there is none besides item 1; they compared the display subtree and the aliases only, and the cause is not in that subtree.

## What the runs say about where it defers

- run 3 (091835, dyndbg for dsi*.c, regulator/core.c, dd.c): c994000.dsi is matched at 6.177 and added to the deferred list with no really_probe (a supplier link not ready), is retried at 6.195 after msm_dpu bound, runs `really_probe` at 6.201853 and is added to the deferred list again at 6.201929: 76 microseconds, no line from dsi*.c, regulator/core.c or dd.c between. devices_deferred names c994000.dsi with an empty reason column in runs 2-5: no dev_err_probe(-EPROBE_DEFER) ran.
- Read in the tag's source (int/walleye/ufs-off-panel-series/v7.3/3, read not run): in dsi_dev_probe's path the silent -EPROBE_DEFER returns are the regulator lookups (`devm_regulator_bulk_get_const` for vdd and vdda, regulator core's parent-bound check at drivers/regulator/core.c:2250-2260 and the coupling check at :2490-2502) and dsi_get_phy (which prints). dsi_clk_init, the OPP table and host init print through dev_err_probe or DRM_DEV_ERROR and would have a reason.
- The dtb diff does not show a reason for the regulator lookup to fail on one and not the other: vdd and vdda, their parents and every property of those rpm regulators match. What differs by behaviour in the dmesgs (dmesg-run5-vs-run6.diff): the good boots with the stock reserved-memory layout, l6 and l28 brought to their voltages, the touchscreen probed, and msm binds the dsi; the new does not.

## Not known yet

Which of the five groups keeps the DSI host deferred is NOT KNOWN YET: the host cannot decide it, the dependency chain being equal. Next step (queued, needs the phone): a bisect by crossover, built on the host from the panel-series dtb, one image per group added from the good dtb, a keeper run each, run in this order of likelihood given the empty-reason silent defer through a regulator lookup: group 2 (regulator constraints, with 3 for the rails' consumers), group 4 (reserved-memory), group 1, group 5. The first image that binds c994000.dsi names the group; one more halving names the node; then the board topic is fixed in the same change and the tag reassembled.
