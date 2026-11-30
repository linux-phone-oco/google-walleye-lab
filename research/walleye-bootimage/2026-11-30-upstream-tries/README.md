# The upstream tries: the series found, carried and built (2026-11-30, item walleye-upstream-tries-image)

## The lore search (what was asked, what answered)

lore.kernel.org's search (`?q=`) answers 403 from the lab machine (curl, any agent string); a thread by message-id (`/all/MSGID/t.mbox.gz`) answers 200, and so does `b4 shazam`.
So the message-ids were found on patchwork (`https://patchwork.kernel.org/api/1.2/series/?project=PROJECT&q=WORDS`, the submitter's series by `&submitter=ID`), which lists the cover letter's message-id.

| series | version | message-id | list (X-Mailing-List) | patches | on v7.3 |
|---|---|---|---|---|---|
| Baryshkov, interconnect: qcom: implement support for MSM8998 (with Konrad Dybcio's patches) | v1, 2026-10-19 | 20261019-msm8998-icc-v1-0-c2da3934b6c8@oss.qualcomm.com | linux-pm | 8 | applies, builds only with the prerequisite below |
| Baryshkov, clk: qcom: several fixes for stability on MSM8996/98 platforms | v1, 2026-10-19 | 20261019-msm8998-fix-clocks-v1-0-370949e4d8a0@oss.qualcomm.com | linux-clk | 10 (3 for MSM8998, 7 for MSM8996/Pro) | applies |
| Packett, ASoC: qcom: qdsp6: q6afe: fix clk vote response type mismatch | [RESEND,v2], 2026-10-16 | 20261016063536.598610-1-val@packett.cool | linux-sound | 1 | applies |
| Dybcio, Assorted fixes for icc-rpm (found while building: the prerequisite) | v1, 2026-09-09 | 20260909-topic-icc_rpm_smd_qol-v1-0-6dc5b5e97626@oss.qualcomm.com | linux-pm | 6 | applies with `b4 shazam -H --merge-base v7.3` (b4 guessed v7.2) |

No newer version of any of the four was on patchwork on 2026-11-30 (Baryshkov's list since 2026-09-01 read in full).

## The prerequisite, found by the build, not by reading

`b4 shazam` applied the interconnect series on v7.3 with no complaint, and the kernel build then stopped: `drivers/interconnect/qcom/msm8998.c:718: field designator 'aux_qos_port' does not refer to any field in type 'struct qcom_icc_qos'`.
The field is added by patch 4 of Dybcio's series above (its base-commit is in next, not in v7.3). A series that applies is not a series that builds.

## The topics (tree equal to the shazam, each)

`topic/ITEM` on v7.3, ITEM the upstream-item id (the record check wants it so); each commit's subject tagged `FROMLIST(ITEM): ` and ending `(am from LORE-URL)`; the tree of each equals the one `b4 shazam -H` made (`git diff` empty against the kept tag tmp-*-shazam).

| topic | tip | tag |
|---|---|---|
| topic/icc-rpm-fixes-dybcio | 766cd8670932 | FROMLIST(icc-rpm-fixes-dybcio) x 6 |
| topic/msm8998-icc-baryshkov | 75986b577bb3 | FROMLIST(msm8998-icc-baryshkov) x 8 |
| topic/msm8998-clock-fixes-baryshkov | 70412544c76d | FROMLIST(msm8998-clock-fixes-baryshkov) x 10 |
| topic/q6afe-clk-vote-packett | 355b7ba00fde | FROMLIST(q6afe-clk-vote-packett) x 1 |

Pushed to the fork and read back with `git ls-remote origin refs/heads/topic/...`: the four tips equal the local ones. Upstream-item rows: icc-rpm-fixes-dybcio, msm8998-icc-baryshkov, msm8998-clock-fixes-baryshkov, q6afe-clk-vote-packett (`tad q carried` lists them with tag FROMLIST).
b4 shazam is `b4 shazam -H [--merge-base v7.3] MSGID`, then the commits rewritten with `git filter-branch --msg-filter` (subject tag and the `(am from URL)` line); the trees are unchanged.

## The test kernel

List `ufs-off-upstream-tries` of kernel/topics.toml: the panel series' set (board, panel series, mdss-reset, identity) and, in this order, clock-fixes, icc-rpm-fixes, msm8998-icc, q6afe-clk-vote. `lpoco bringup kernel assemble` merged all eight topics with no conflict: tag `int/walleye/ufs-off-upstream-tries/v7.3/1` (commit accb71eadac6), published and read back from the fork (tag object 4f05920d, peeled accb71ea).
(The record check reads the upstream-item rows of the docs base; docs does not have these rows yet, so the assemble ran against a throwaway docs worktree holding the same rows, never landed.)

Build: `build-kernel.sh.txt` here (defconfig, merge_config.sh of build/walleye.config, build/walleye-display-late.config and the new build/walleye-upstream-tries.config, olddefconfig, a grep that stops the job unless CONFIG_INTERCONNECT_QCOM_MSM8998=y, then `make LLVM=1 DTC_FLAGS=-@ Image.gz modules qcom/msm8998-google-walleye.dtb`), run as a transient unit; 7.3.0-00041-gaccb71eadac6. A first build of the tag without the prerequisite stopped at msm8998.c (above).

## The image

- dtb: `msm8998-google-walleye-tries-base.dts` (the display image's wrapper, same text) and `-tries-stubs.dtsi` (build/gen-overlay-stubs.sh: 126 stubs, 11 labels ours: the stub text equals the display image's below its header, so the interconnect nodes took no label the overlay targets), `clock_gcc` pointed at the real gcc with fdtput, then build/dtb-crossover/s1-dsi-symbol-stub.dtsi laid with tools/walleye-dtb-crossover: dtb da1e7188 (91278 bytes). The dtb has the 7 interconnect provider nodes.
- modules: `modules_install` (INSTALL_MOD_STRIP=1), the same 12 display modules in the same order as the display image's list (`modprobe --show-depends msm`, the panel), depmod; ramdisk 8371eceb from display-panel-series' files with those modules (`lpoco-bringup initramfs build --codec xz`); init, busybox, walleye-stripes, udhcpd.conf and display-delay equal the control's byte for byte (cmp).
- image d26c5f62: `lpoco-bringup image swap` on display-panel-series, twice equal; `image ensure upstream-tries --seed` builds it from the recipe in the store, equal to the declared sha256. Variant 6fbeaca9 (`upstream-tries-noclkignore`): the same without clk_ignore_unused, 103 bytes of command line.
- checks (run on the lab, 2026-11-30): ufs-off-image pass (both images), dtb-overlay-targets-stubbed pass (64 of 64 targets name an empty stub, 10 name a real node the allow list names), dtbo-overlay-merges pass, overlay-collisions pass (0), overlay-clock-gcc pass on the dtb (the script reads DTB, not the image), adreno-smmu-disabled pass; `image check`: 12 ok for the first image, 11 ok and 1 expected difference (the command line, as for the dyndbg variants) for the variant.

NEVER BOOTED: NOT KNOWN YET.

## What each series proves on the phone (the outcomes the keeper run reads; written before the run)

1. Dybcio's icc-rpm fixes + Baryshkov's interconnect provider (image upstream-tries). Pass: the boot reaches the gadget shell and the display as the display image does (display-boot-clean), and dmesg has no probe error from the NoC providers (`qcom,msm8998-*noc*`/`bimc` nodes) and no deferral of `c900000` (MDSS, interconnect MASTER_MDP_P0) or of the USB controller (MASTER_USB3); `/sys/kernel/debug/interconnect/interconnect_summary` (debugfs is mounted by the procedure, but it reads neither this nor clk_summary: the keeper reads them by hand over the gadget shell and writes the lines into the run report) lists the providers' nodes. Fail: a provider's probe error, an MDSS or USB probe that stays deferred on the icc path, an oops or a reset. Proves only: the providers probe and the MDSS and USB paths resolve. Does NOT prove bandwidth scaling is right (no load is run), nor the providers' own state (UFS, GPU, Venus stay off, so sync_state need not fire).
2. Baryshkov's clock fixes (image upstream-tries-noclkignore, second). Pass: the boot stays up at least 90 s past the gating of unused clocks (about 30 s after the late initcalls) and answers over the gadget; `clk_summary` no longer lists gcc_gpu_bimc_gfx_src_clk, gcc_gpu_snoc_dvm_gfx_clk and gcc_mmss_qm_core_clk (the series stops registering them and enables them at probe) and the SoC is still alive. Fail: the SoC resets shortly after the unused clocks are turned off (the series' own failure mode; the first image's reads stand). Proves only: this tree survives the gating of unused clocks with the series in; there is no control boot of the base kernel without clk_ignore_unused, so a pass does not show the series fixed anything (a fail is real). Also gcc_mmss_qm_ahb_clk is no longer registered. NOT exercised: the 7 MSM8996 patches, patch 02's modem-start reset (no modem here), patches 03 and 04 (need the GPU).
3. Packett's q6afe fix. NOT exercised by this image: the board file has no audio nodes (the audio topic is not in the list) and the ramdisk carries only the display modules; q6afe.ko is built (kernel/sound/soc/qcom/qdsp6/q6afe.ko). Outcome: builds (done); on the phone: not known yet. A run of it waits for the audio topic and the ADSP.
