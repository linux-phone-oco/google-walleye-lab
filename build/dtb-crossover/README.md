# build/dtb-crossover - the crossover bisect groups

One dtsi per group of the differences between the panel series' dtb (3c5af651) and the known-good dtb of B-r5-smmu-id (c6d840a7), found by research
walleye-display-dsi-whole-tree-dtb-diff. `tools/walleye-dtb-crossover --base DTB --group g3-touch-wdt-fuel-gauge.dtsi --out OUT.dtb` lays one group over a dtb;
the images `display-panel-series-xg1` .. `xg5` of device.toml are the panel series' image with each. `tests/host/dtb-crossover.sh BASE.dtb DONOR.dtb` proves each group
removes only its own differences of the captured diff and adds none (research walleye-display-dsi-crossover-images-built).

Files: g1-panel-sleep-pinctrl, g2-rpm-regulator-constraints, g3-touch-wdt-fuel-gauge, g4-reserved-memory-layout, g5-wahoo-compatible; rails-l6-l28 is included by groups 2 and 3.
Every value is the donor's (its dts, `dtc -I dtb -O dts -s`); nodes are named by the base's labels (`dtc -I dtb -O dts -s BASE` shows them); a new node's label starts `xo_`.
The groups are for the bisect only: they retire with the item (the cause found, the board topic fixed in one change).
