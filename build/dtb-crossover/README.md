# build/dtb-crossover - the crossover bisect groups

One dtsi per group of the differences between the panel series' dtb (3c5af651) and the known-good dtb of B-r5-smmu-id (c6d840a7), found by research
walleye-display-dsi-whole-tree-dtb-diff. `tools/walleye-dtb-crossover --base DTB --group g3-touch-wdt-fuel-gauge.dtsi --out OUT.dtb` lays one group over a dtb;
the images `display-panel-series-xg1` .. `xg5` of device.toml are the panel series' image with each. `tests/host/dtb-crossover.sh BASE.dtb DONOR.dtb` proves each group
removes only its own differences of the captured diff and adds none (research walleye-display-dsi-crossover-images-built).

Files: g1-panel-sleep-pinctrl, g2-rpm-regulator-constraints, g3-touch-wdt-fuel-gauge, g4-reserved-memory-layout, g5-wahoo-compatible; rails-l6-l28 is included by groups 2 and 3; r1..r6 and s1: below.
Every value is the donor's (its dts, `dtc -I dtb -O dts -s`); nodes are named by the base's labels (`dtc -I dtb -O dts -s BASE` shows them); a new node's label starts `xo_` (`r4_` and `s1_` in the reverse groups).
The groups are for the bisect only: they retire with the item (the cause found, the board topic fixed in one change).

## The reverse groups and the symbol

`r1`..`r6` are laid over the KNOWN-GOOD dtb (c6d840a7) and take group N back to the panel series' value: the images `display-panel-series-xr1` .. `xr6` (item walleye-display-dsi-reverse-bisect-images, research
walleye-display-dsi-reverse-bisect-images-built); `tests/host/dtb-crossover-reverse.sh BASE.dtb DONOR.dtb` proves each changes only its own differences of the captured diff (r6 sits inside r3). A group that deletes a node takes the node's labels out of
`__symbols__` too (the decompiled text keeps them, the phone's dtbo resolves them), and the test fails on a symbol naming a gone node. `s1-dsi-symbol-stub.dtsi` is laid over the PANEL series' dtb: its symbol mdss_dsi0 names an empty stub, as the known-good
dtb has it: the image `display-panel-series-xstub`. Like the forward groups, all of these retire with the item.
