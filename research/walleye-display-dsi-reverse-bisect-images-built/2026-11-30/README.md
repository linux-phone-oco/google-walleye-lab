# The reverse bisect images, and a symbol the crossover could not see (2026-11-30)

Item walleye-display-dsi-reverse-bisect-images; decision 2026-11-30-walleye-dsi-defer-halved-by-crossover. Host only, no phone touched.

## Method

- Base ("donor" in the tool's words): the known-good dtb c6d840a7 (appended in boot-display-panel-series-xdtb.img, `lpoco-bringup image unpack`). Panel series' dtb 3c5af651 (display-panel-series/parts/qcom/msm8998-google-walleye-panel.dtb) is the other side.
- Each reverse group is a dtsi of build/dtb-crossover (r1..r6) laid over the known-good dtb by tools/walleye-dtb-crossover: the nodes and properties of group N go back to the panel series' value (its dts, `dtc -I dtb -O dts -s`).
  r1 panel pinctrl (no sleep state, panel-*-state names), r2 rpm constraints (allow-set-load l14/l22, voltages l6/l28), r3 touchscreen, touch-power regulator, pins, watchdog, fuel gauge (the rails keep their voltages: they are r2's),
  r4 mainline's reserved-memory layout (consumers re-pointed, no wifi memory-region), r5 root compatible without google,wahoo, r6 the fuel gauge's power-supplies cell only.
- Proof (tests/host/dtb-crossover-reverse.sh, which also fails on a symbol that takes a value the panel series does not have and on a missing or extra group;, output dtb-crossover-reverse-test.txt): by the research's own normaliser each group's dtb changes only lines of the 120-line captured whole-tree.norm.diff (25, 6, 56, 29, 2, 1) and none of another group
  (r6's one line is inside r3's), together every line but the mmcc clocks pair, twice equal. Seen failing (run by hand on copies of the groups, not captured as files; the messages: "changes a line the captured difference does not name", "both change", "not the dtbs it read", "names a node that is gone", "not a stub", "symbol ... which the base does not have", "the reverse groups are [...]"): a mistyped compatible in r5 (a line the diff does not name), an extra property in r5, r1 appended to r5 (both change a line), the dtbs swapped (not the dtbs the research read),
  a group without its __symbols__ lines (below), and s1 with a wrong symbol.
- Images: `lpoco-bringup image swap` on the control display-panel-series (tag v7.3/3: kernel, ramdisk, header, command line) with each dtb, twice equal; declared in device.toml [images.display-panel-series-xrN] with recipe (control, dtb sha256) and listed in [kernels] test;
  `image ensure` with the dtbs as seed built each equal to the declared sha256, `--rebuild` again equal. Gates ufs-off-image, image-ramoops-stock-layout, image-without-iommu-passthrough and image-recipe pass for all seven.

| image | dtb = the known-good dtb minus | differences changed of 120 | dtb sha256 | image sha256 |
|---|---|---|---|---|
| display-panel-series-xr1 | group 1, panel pinctrl sleep state | 25 | e3301269... | b1d7fdbd... |
| display-panel-series-xr2 | group 2, rpm constraints and rails | 6 | 89ecaab6... | b3ae3bec... |
| display-panel-series-xr3 | group 3, touchscreen, watchdog, fuel gauge | 56 | 6d83ca2e... | d48dfe51... |
| display-panel-series-xr4 | group 4, reserved-memory layout | 29 | 24140987... | 231f1530... |
| display-panel-series-xr5 | group 5, google,wahoo | 2 | 3706b336... | 5db7565d... |
| display-panel-series-xr6 | the fuel gauge's power-supplies cell | 1 | 8d421bfc... | 79a787d4... |
| display-panel-series-xstub | (the PANEL series' dtb with mdss_dsi0 naming a stub, below) | 0 by meaning | fb5ed14e... | 3abf8a3c... |

(Full hashes in device.toml.) 25 + 6 + 56 + 29 + 2 = 118 (r6's one line is inside r3's 56), + the 2 mmcc clocks lines = 120. The test pins these counts (typed from this build) and the file set r1..r6.

## The exemptions of the forward test, and what is left of them

The item named two: the mmcc `clocks` list and the fuel gauge's `power-supplies` cell. The mmcc list names the same three phys in the same order in both dtbs (the phandle numbers differ: 0x8a 0x8b 0x8c in the good, 0x89 0x8a 0x8b in the panel series, the null phandle between);
a number is no value the kernel reads, and setting the panel series' numbers in the good dtb would point the clocks at other nodes (0x89 there is a pinctrl state), so no image carries that half: it is equal by meaning, nothing to set (r6's comment). The cell: the panel series has no fuel gauge, its value there is none, so r6 drops the property.

## Found beyond the groups: __symbols__

Two things the groups' first build showed, both outside the normaliser's sight (it drops `phandle` and /__symbols__, so an empty stub node is no line):

1. A group that deletes a node must also take its labels out of the explicit `__symbols__` node of the decompiled source (dtc keeps that text and the generated entries do not replace it): r1 and r3 first built images whose UFS-off gate failed with `FDT_ERR_NOTFOUND`
   (the phone's dtbo entry 3 resolves symbols such as mdss_dsi_active and pmi8998_fg to a path that was gone). Each group now fixes its symbols (stubs under /vendor-overlay-stubs where the panel series has stubs, none where it has none) and the test fails on a symbol naming a gone node.
2. The symbol mdss_dsi0 names the real dsi@c994000 in the panel series' dtb and an empty stub (/vendor-overlay-stubs/mdss_dsi0) in the known-good one (symbols-good-vs-panel.diff, the whole list). The phone's own dtbo entry 3 has fragments targeting mdss_dsi0 (fragment@38, @89: the same text as
   research walleye-display-s6e3fa5, dsi-defer-pinctrl-stubs.txt). `fdtoverlay` of dtbo entry 3 onto each dtb, the node read back (dsi-node-overlay-merge-panel-series.diff): onto the panel series' dtb it ADDS to c994000.dsi `pinctrl-0/-1` (phandles of the empty stubs mdss_dsi_active, mdss_te_active, ...), `pinctrl-names = "mdss_default", "mdss_sleep"`,
   `lab-supply`, `ibb-supply` (empty), `vci-supply`, `wqhd-vddio-supply`, `qcom,platform-reset-gpio`, `-te-gpio`, `-err_fg-gpio`, `qcom,dsi-pref-prim-pan`; onto the known-good dtb it changes nothing of the node (the stub takes them). A pinctrl state whose node is an empty stub
   is a silent -EPROBE_DEFER in the driver core's pinctrl bind, which matches the run-3 trace (76 microseconds, no line from dsi*.c, regulator/core.c or dd.c, empty reason in devices_deferred): READ in the kernel source of the tag in an earlier research, NOT measured on the phone.
   It also explains xg1: group 1's new states carried no symbols, so no crossover image touched this.

So xdtb binds because the overlay lands on a stub, not (or not only) because of any of the five groups' values. The image `display-panel-series-xstub` tests exactly that: the panel series' dtb, one change, the symbol mdss_dsi0 naming a stub (build/dtb-crossover/s1-dsi-symbol-stub.dtsi laid over the PANEL series' dtb;
the test proves it changes no property by meaning and leaves no dead symbol; the merge of dtbo entry 3 onto it leaves the node as the panel series' dtb has it before any merge: dsi-node-overlay-merge-xstub.diff). The dtbo entry is the control's (control/dtbo.img, entry 3, sha256 fb09009b...; the entry extracted by tests/host/ufs-off-image.sh).

## Not known yet

NEVER BOOTED, NOT KNOWN YET: whether the bootloader merges entry 3 onto an image of ours this way on the phone (the UFS-off gate's own assumption, decision 2026-11-19-walleye-ufs-off-by-a-gate; a keeper run can read /proc/device-tree/soc@0/display-subsystem@c900000/dsi@c994000 for pinctrl-0), and whether xstub binds c994000.dsi.
If xstub binds, the cause is the symbol and the six xrN are not needed (the board topic or the image wrapper's stub generation is fixed, not a group). If it does not bind, the six xrN run one after another: the one that loses the bind names a necessary piece.

Side effects, named: groups r4 and s1 add labels r4_* and s1_mdss_dsi0 (extra symbols no overlay targets); r2 and r3 leave the symbols vreg_l6a_1p8 and vreg_l28_3p0 in place (nodes exist in both dtbs). xr6 is a strict subset of xr3 and carries only half of the item's two exemptions (the mmcc list is equal by meaning). The merge of dtbo entry 3 onto the known-good dtb leaves its real dsi node as it is (dsi-node-overlay-merge-good.diff).
