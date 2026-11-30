# The crossover bisect images: five groups of the dtbs' differences, one image each (2026-11-30)

Item walleye-display-dsi-crossover-bisect-images; decision 2026-11-30-walleye-dsi-defer-halved-by-crossover. Host only, no phone touched.

## Method

- Base: the panel series' dtb (3c5af651, display-panel-series/parts/qcom/msm8998-google-walleye-panel.dtb). Donor: the known-good dtb c6d840a7 (appended in boot-display-panel-series-xdtb.img, `lpoco-bringup image unpack`).
- Each group of research walleye-display-dsi-whole-tree-dtb-diff is a dtsi of build/dtb-crossover (the nodes and properties of the donor, named by the base's labels); tools/walleye-dtb-crossover decompiles the base with its labels (dtc -I dtb -O dts -s, the labels coming from __symbols__; the round trip of the base alone changes only the order of two labels), appends the dtsi and compiles with symbols (dtc -@). dtc merges a node defined twice, replaces a property set twice and deletes what /delete-node/ names.
- Proof (tests/host/dtb-crossover.sh, output in dtb-crossover-test.txt): by the research's own normaliser (labels stripped, build/dts-norm.awk, sorted) the base against the donor is the 120 lines of its captured whole-tree.norm.diff, equal; each group's dtb removes only lines of that diff and adds none of its own, twice equal; together the groups remove every line but the mmcc clocks list (renumbered phandles: the research's own reading) and the fuel gauge's power-supplies cell (a raw phandle number the normaliser cannot name; it is the charger's phandle, checked). Seen failing: with the base as donor ("not the dtbs it read"), and with "google,wahoo" mistyped in group 5 ("adds a difference of its own").
- Images: `lpoco-bringup image swap` on the control display-panel-series (tag v7.3/3: kernel, ramdisk, header and command line the control's) with the group's dtb, twice equal; declared in device.toml [images.display-panel-series-xgN] with the recipe (control, dtb sha256); `image ensure` with the dtbs as seed built each from its recipe equal to the declared sha256, `--rebuild` again equal.

## Found

| image | group | the differences it removes of 120 | dtb sha256 | image sha256 |
|---|---|---|---|---|
| display-panel-series-xg1 | panel pinctrl sleep state, state names | 25 | 3fab8de8f5a18ccec13d197e40535d5b3de80b18edf00939d0ec0db0a9986a21 | 1dfb17ec200e3988d36d27ee825842543cd115bd89eeaea538bcad36df00920a |
| display-panel-series-xg2 | rpm regulator constraints: allow-set-load l14 and l22, rails l6 and l28 | 6 | 8a08c8c2e2b26018011d59ea4cf3913b44017d0d6bbee706d216e025ddb08fd3 | 76c60f8830c67600dd0c95f1594ccf9d9b3ab563fc3ec7bc3ab879d179b638c6 |
| display-panel-series-xg3 | touchscreen, touch-power regulator and pins, pm8998 watchdog, pmi8998 fuel gauge (with the rails l6 and l28 its supplies need) | 59 | 9cff252b4be1cfb0aa62a60b6bcd4e2bef3fb752d85f9185363e176dcfe27139 | 18e4e8592afa1ba61cfe3d564819db138ddb03e6df81d9ea1780d4f053cba7ff |
| display-panel-series-xg4 | stock reserved-memory layout, consumers pointed at it | 29 | 8ec9ffe67b7d3dce634cdc9cc42ac6a75509e5a338c6124b6af9634c863a2a14 | 7ea74b4351bb3838b9d90af6a99beba9e9849159dcdc38448286596b7c3f59d6 |
| display-panel-series-xg5 | root compatible adds google,wahoo | 2 | d02f8ef51e3b93c14bd9d5b026ad468f28f80899c8400c1c839dbcfd5bd023c6 | c0fc9a23983f23c941777aed07929f5b8f50582f81b5af46672a61caf8ef1ce2 |

(25 + 6 + 59 + 29 + 2 = 121, 117 of them different: groups 2 and 3 both remove the four voltage lines of the rails l6 and l28; the other 3 of the 120 are the mmcc clocks pair and the fuel gauge's power-supplies cell, which stay by renumbering.) Every image passes the gates ufs-off-image, image-ramoops-stock-layout, image-without-iommu-passthrough and image-recipe; image-header-equals-recipe does not apply (these recipes have no cmdline, as xdtb's).

Group 3 carries the rails l6 and l28 because the touchscreen's supplies point at them: if xg3 binds c994000.dsi and xg2 does not, the nodes bind it, not the voltages; if both bind, the rails.

## Not known yet

Whether any of the five binds c994000.dsi: NEVER BOOTED, NOT KNOWN YET. One keeper session boots them one after another with the display procedure (WALLEYE_BOOT_IMAGE=display-panel-series-xgN, item walleye-display-panel-series-boot) and records bound or deferred per image. The group whose image binds names the cause; one halving of that group names the node, and the board topic is then fixed in the same change.

## Review (programmer, 2026-11-30)

Fixed: groups' scopes are checked disjoint (but groups 2 and 3's four rail voltage lines; seen failing with group 1 appended to group 5); the include is the group's absolute path and the scratch source is kept and named when dtc fails; the dtc status of the normaliser is read. Left, named: the mmcc clocks and fuel-gauge power-supplies exemptions are typed in the test (both explained above; the awk normaliser giving up on null phandles is lab-tools-free work for a later item); the test runs on the lab host, not in CI (the dtbs are not in the repository); the command line's required flags are checked by hand in main.rs.
