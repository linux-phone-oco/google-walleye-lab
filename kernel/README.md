# kernel - what the Pixel 2's kernel is made of

Each series is a branch `topic/ITEM` of linux-phone-oco/linux (the clone `~/Projects/linux-phone-oco/linux`, branches pushed to
the fork), and this folder keeps `topics.toml` - the written list of topics the test kernels `int/walleye/LIST/BASE/N` are
assembled from (decision 2026-11-23-structure-kernel-topics-and-integration) - the series' records, and config fragments.
Builds follow the branch: `build/build-kernel.sh` cherry-picks the fuel gauge topic into a tree that lacks it, `build/build-display*.sh`
read the panel driver from its topic, and `tests/host/audio-adsp-q6-builds.sh` and `drv2624-builds.sh` check the topic out.

The config fragments over arm64 defconfig are the `*.config` files here: `walleye.config`, the base every build merges first
(`build/build-kernel.sh`; `parts/core.toml` and `[layer.kernel] config` name it), and `walleye-wdt.config`, the watchdog
images' `CONFIG_DYNAMIC_DEBUG` (`EXTRA_CONFIG`). The config checks of `tests/host` (kernel-modem-ipa, -modem-mss, -pd-mapper,
-slpi-pas, -touch-f12) read every `*.config` of this folder.

## The series, as branches (2026-11-23: each .patch file proved equal to its branch, then removed)

Proof: `git patch-id --stable` of every commit of `v7.3..BRANCH` equals that of the file of the same number, in order; the panel driver is
byte for byte the file of the branch (`cmp`). The files are in this folder's history before the commit that removed them.

| series | branch | proved equal at | what was in the folder |
|---|---|---|---|
| audio-adsp-q6 | `topic/walleye-audio-adsp-q6` | a8be02235 | 0001-0008: equal to the 8 commits |
| drv2624 | `topic/walleye-drv2624` | 51274968e | 0001-0004: equal to the 4 commits; 0005 (the walleye dts) equals `dt/msm8998-google-walleye.dts`'s own lines (it reverse-applies to it) |
| fuel-gauge-rfc | `topic/walleye-fuel-gauge-rfc` | 064940411 | 0001-0003: equal to the 3 commits |
| display-mdss-reset | `topic/walleye-mdss-reset` | 58d8fd902 | 0001: equal to the commit |
| panel-samsung-s6e3fa5.c | `topic/walleye-panel-s6e3fa5` | db21bdf17 (the driver-only tip, now `archive/walleye-panel-s6e3fa5-db21bdf17`; the topic is remade 2026-11-29, below) | the driver, byte for byte (and `wip/walleye/ufs-root-display` carries the same) |
| tas2557 | `topic/walleye-tas2557-v3` | 4b5ddbd8f821 | born as a branch (2026-11-26): Boiano's v3 binding and driver as FROMLIST on v7.3; no patch files ever; its walleye node is `dt/msm8998-google-walleye-tas2557.dtso` (research walleye-tas2557-v3-builds) |

KEPT, a difference named and judged: `audio-adsp-q6/0009-*.patch` (with its `SHA256SUMS`) is the walleye board dts change, not a commit of
the topic and not yet in `dt/msm8998-google-walleye.dts` (the audio test applies it to `dt/`): it stays until the audio is enabled in the
lab's dts or the board file's change has a topic of its own. The series' `README.md` records stay as they were.

The kernel of image U-d5 (item walleye-install-ufs-root-display-image) is the branch `wip/walleye/ufs-root-display` of the fork (pushed 2026-11-23, ac7eefecb;
a worktree of the clone builds it): `topic/ufs-match-android` plus the commits of `topic/walleye-mdss-reset` and `topic/walleye-panel-s6e3fa5`. It is built by
`build/build-display-late.sh` (retired 2026-11-30, in git history) with `EXTRA_CONFIG="build/walleye-diag.config build/walleye-ufs-root.config" (the fragment retired 2026-12-01, in git history)` and made into the image by `build/build-ufs-root-display-image.sh` (retired 2026-11-25: [images.ufs-root-display.recipe] in device.toml rebuilds it, `lpoco bringup image ensure ufs-root-display`).

## The display kernel with the identity client (2026-11-28)

List `display-smmu-id` of `topics.toml` (tag `int/walleye/display-smmu-id/v7.3/1`): the tree the display images' kernel was built from (v7.3, `archive/pmic-wdt-e123d3bff`, `topic/walleye-fuel-gauge-rfc`; commit 7430c717a94c) and on it
`topic/iommu-arm-smmu-qcom-msm8998-mdss-identity` (one line, upstream item `iommu-arm-smmu-qcom-msm8998-mdss-identity`). Image B-r5-smmu-id takes it; how it was built and proved is research
`walleye-display-identity-client-list-image-built` (material: research/walleye-display-s6e3fa5/2026-11-28-identity-image/).

## The panel series, remade on the board (2026-11-29)

`topic/walleye-panel-s6e3fa5` @ 4585483f5e8e is four commits on `topic/walleye-board` (item walleye-dsi-panel-graph-endpoint): the panel's binding
(`samsung,s6e3fa5.yaml`, with the MAINTAINERS entry), the HDMI children of `qcom,msm8998-mdss.yaml` (the SoC dtsi has them, the binding did not),
the driver (the old tip, its long lines wrapped and its Kconfig help completed), and the board's MDSS, DSI and panel nodes with the graph endpoint
the v4 DSI binding requires (lore `20261114-display-msm-of-graph-v4-0-b8de044c6c1b@oss.qualcomm.com`). The old driver-only tip is kept at
`archive/walleye-panel-s6e3fa5-db21bdf17`, which `build/build-display-late.sh` (retired 2026-11-30, in git history) read (it pins the driver's sha256). The board topic itself needs no
endpoint: its DSI is disabled and dtschema skips disabled nodes. List `ufs-off-panel-series` assembles the two; it is not to boot (no
`topic/walleye-mdss-reset`, no identity topic). The checks are in research/walleye-display-s6e3fa5/2026-11-29-dsi-graph/.

## The upstream tries (2026-11-30)

List `ufs-off-upstream-tries` (tag `int/walleye/ufs-off-upstream-tries/v7.3/1`, 7.3.0-00041-gaccb71eadac6): the panel series' set and four series of others', each a topic made by `b4 shazam -H [--merge-base v7.3] MSGID` with its commits tagged `FROMLIST(ITEM)` and its tree equal to the shazam's:
`topic/icc-rpm-fixes-dybcio` (Dybcio, v1: the auxiliary QoS port field the interconnect driver sets), `topic/msm8998-icc-baryshkov` (v1), `topic/msm8998-clock-fixes-baryshkov` (v1) and `topic/q6afe-clk-vote-packett` ([RESEND,v2]); message-ids and the build that found the prerequisite in research `walleye-upstream-tries-image-built`.
Both images booted on the phone (research `walleye-upstream-tries-phone-run-both-images-boot`); their rows in device.toml and the one config fragment (INTERCONNECT_QCOM_MSM8998=y) went with walleye-lab-cleanup, git keeps them.

## The display set in the defconfig (2026-11-30)

`topic/walleye-panel-s6e3fa5` @ 635fe258b944 gains one commit, `arm64: defconfig: Enable the Samsung S6E3FA5 panel` (`CONFIG_DRM_PANEL_SAMSUNG_S6E3FA5=m`, the only display symbol arm64 defconfig lacked); list `ufs-off-panel-series` is tag `/4`.
Image `display-panel-series-defconfig` builds its kernel from defconfig and `kernel/walleye.config` alone (no `walleye-display*.config`); research `walleye-display-defconfig-image-built`. The run passed display-boot-clean (research `walleye-display-defconfig-image-run-2-display-boot-clean`), so the display part retired in one change (2026-11-30): `build/walleye-display.config`, `build/walleye-display-late.config`, `build/build-display-late.sh`, `dt/msm8998-google-walleye-display.dts` and its splash variant, and the two scripts that only consumed its output (`build-osfact-display-nfc-ramdisk.sh`, `build-display-any-order-images.sh`) are in git history; the recorded images stay as device.toml rows. NFC, modem, touch and UFS follow (item `walleye-parts-into-topics`).

## The NFC set in its topic (2026-12-01)

`topic/walleye-nfc` @ 6a1c4ab66a4c is one commit on `topic/walleye-board`: the board's NFC node (the PN553 on `blsp2_i2c2`, its two pin states). arm64 defconfig already builds the NFC drivers as modules, so there is no defconfig commit; list `ufs-off-nfc` (the board, the watchdog, the NFC topic) is tag `int/walleye/ufs-off-nfc/v7.3/1`.
Image `nfc-defconfig` builds its kernel from defconfig and `kernel/walleye.config` alone (no `walleye-nfc.config`) and loads rfkill, nfc, nci, nxp-nci and nxp-nci_i2c from `/modules.list`; research `walleye-nfc-defconfig-image-built`. `build/walleye-nfc.config` and `dt/msm8998-google-walleye-nfc.dtso` stay until that image passes nfc-present (item `walleye-nfc-defconfig-image-run`, after `walleye-nfc-procedure-takes-an-image-key`).

## The panel says whether it shows (2026-12-23)

`topic/walleye-panel-s6e3fa5` @ f2ea0c8d8aa3 gains one commit: after display on the driver reads DCS 0x0A and says a panel that has not both sleep out and display on set (a failed read is a warning; prepare never fails on it).
`topic/panel-power-mode-debugfs` @ 48fd46906737 is one carried commit on it (upstream item `panel-power-mode-debugfs`, held; decision `2026-12-23-the-panel-s-on-demand-power-mode-read-is-a`): the debugfs file `DSI-N/panel/power_mode`, one line `panel=prepared|unprepared rc=N power_mode=0xNN|unread`, which the glass read asks (`procedures/steps/src/panel_power_mode.rs`).
List `ufs-off-panel-series` holds both: tag `/5`, image `display-panel-power-mode` (research `walleye-panel-power-mode-image-built`). Not booted: whether a DSI read returns on our host is not known yet.

## The vibrator's board half (2026-12-28)

`topic/walleye-drv2624-board` @ b73342b6dee4 is two commits on `topic/walleye-board` (item walleye-haptics-on-the-base): the board's vibrator node (`vibrator@5a` on `blsp1_i2c6`, reset GPIO 95, the actuator's values from the phone's own dtbo and the wahoo GPL tree)
and `CONFIG_INPUT_DRV2624_HAPTICS=y` in the defconfig. The driver is `topic/walleye-drv2624` (its record: kernel/drv2624/README.md); neither builds without the other. Built in, as the fuel gauge's: the ramdisk's module list stays as it was.
