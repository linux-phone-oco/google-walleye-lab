# The DSI node's vdd-supply, read from the known-good dtb and carried into the panel-series topic (2026-11-30)

Item walleye-display-dsi-vdd-supply. Host only, no phone touched.

Read
- The dtb appended in boot-b-r5-smmu-id.img (display witnessed, research walleye-display-identity-client-list-run-1-witnessed), unpacked with `lpoco-bringup image unpack`, `dtc -I dtb -O dts`: `dsi@c994000` has `vdd-supply = <0x25>` and `vdda-supply = <0x26>`; 0x25 is the node `vreg_l1a_0p875: l1` (0.875 V), 0x26 `vreg_l2a_1p2: l2` (1.2 V). Text: dsi-vdd-supply-good-dsi-node.txt.
- The panel-series board topic had only `vdda-supply = <&vreg_l2a_1p2>` (research walleye-display-panel-series-dtb-diff listed the vdd line as a difference and judged it harmless: a missing supply is a dummy regulator or a printed error; that was a guess about the driver, not a read of a run).

Done
- topic/walleye-panel-s6e3fa5, the board-nodes commit: `vdd-supply = <&vreg_l1a_0p875>;` on &mdss_dsi0, message says it. The commit is the topic's tip, amended: new tip bae99f27cd3b (was 4585483f5e8e, kept as archive/walleye-panel-s6e3fa5-4585483f5, pushed; read back with `git ls-remote`). checkpatch --strict: only the absent Signed-off-by (his to add). The v4 DSI binding (dsi-controller-main.yaml) names vdd-supply; `lpoco-bringup dt-check dtbs` on qcom/msm8998-google-walleye.dtb (image lpoco-dt-check:2026-11-19) names no violation (dsi-vdd-supply-dtbs-check.log).
- Tag int/walleye/ufs-off-panel-series/v7.3/3 by `lpoco bringup kernel assemble`: `git diff int/.../2 int/.../3` is that one line.
- Image display-panel-series rebuilt: the dtb from the /3 worktree (the same three wrapper files as research walleye-display-image-from-tag, clock_gcc named real); against the /2 dtb (71c980fd) `dtc` text differs by exactly `vdd-supply = <0x25>` (dsi-vdd-supply-dtb.diff); new dtb 3c5af651. Kernel and ramdisk as /2's (the code of the two tags is equal). Image swapped twice equal: f43d8bd5 (was 3565f2d8). Checks: `image check` 12 ok; ufs-off-image pass; dtbo-overlay-merges, overlay-collisions (0), overlay-clock-gcc, adreno-smmu-disabled pass on the dtb.

Not known yet: that the supply clears the defer of c994000.dsi (the kernel read did not prove the cause); one keeper run of procedures.display-smmu-on-on-the-pixel-2 on the new image says. If the DSI stays deferred, the phone try of decision 2026-11-30-walleye-msm-silent-read-by-dtb-diff-first step two (devices_deferred, /sys/class/regulator, regulator dyndbg) follows.
