# build/dtb-crossover - the stub DSI symbol

`s1-dsi-symbol-stub.dtsi` is laid over the decompiled dtb of a tag's board file: its symbol mdss_dsi0 then names an empty stub under
`/vendor-overlay-stubs`, so the bootloader's merge of the phone's dtbo entry 3 leaves the real DSI host alone (research
walleye-display-panel-series-xstub-binds; decision 2026-11-30-walleye-vendor-overlay-targets-resolve-to-stubs). The dtbs of the kept display,
NFC, touch and modem images were made with it: `tools/walleye-dtb-crossover --base DTB --group s1-dsi-symbol-stub.dtsi --out OUT.dtb`.
`tests/host/dtb-overlay-targets-stubbed.sh` reads each image's dtb for the stub.

The bisect groups that stood beside it (the DSI defer's crossover and reverse images) are in git history; their results are research
walleye-display-dsi-crossover-xg1-xg5-all-deferred and walleye-display-panel-series-xstub-binds.
