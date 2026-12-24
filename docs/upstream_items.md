<!-- Generated from data/ by tad. Do not edit by hand. -->

# Upstream Items

<a id="walleye-charger-supplier-node"></a>
### walleye: model the charger's supplier (tps61099 boost converter) as a regulator so fw_devlink needs no permissive

Upstream
: linux-arm-msm

Form
: patch

State
: draft

From work
: 2026-11-18-walleye-charger-supplier-permissive-then-modelled

Domain
: devicetree

About
: walleye-first-fastboot-boot

Waits
: the proof that the charger probes (c3 with fw_devlink=permissive), then the modelled fixed regulator in our dts; upstream only if walleye's dts goes upstream

Note
: stands in for fw_devlink=permissive on the kernel command line: that is the workaround, marked WORKAROUND(walleye-charger-supplier-node) where it is set; the item ends when the dts models the supplier

Last update
: 2026-11-18


<a id="pmic-wdt-s2-type"></a>
### watchdog: pm8916_wdt: take the S2 reset type from qcom,s2-type

Upstream
: linux-watchdog

Form
: patch

State
: draft

From work
: walleye-wdt-s2-type-topic-branch

Domain
: watchdog

Tags
: kernel,pm8916_wdt,pm8998

About
: walleye-pmic-wdt-v1-image

Local ref
: linux-phone-oco/linux topic/pmic-wdt-s2-type (tip cbdaf1c7791e)

Waits
: the four bites (walleye-wdt-bite-pon-reasons-read) say whether a warm type is wanted; the binding patch (walleye-wdt-s2-binding-patch); the author's word and sign-off

Note
: A try, not sent: stacked on the series' patch 1 (reset type with S2 disabled), on v7.3; built W=1 clean, reviewed, never booted.

Last update
: 2026-11-27


<a id="tas2557-v3-boiano"></a>
### TAS2557 smart amplifier binding and driver (Gianluca Boiano, v3), carried as topic/walleye-tas2557-v3

Upstream
: linux-sound

Form
: patch

State
: under-review

From work
: walleye-carried-series-by-message-id

Domain
: audio

Tags
: kernel,tas2557

About
: walleye-tas2557-driver

Local ref
: linux-phone-oco/linux topic/walleye-tas2557-v3 (tip 4b5ddbd8f821)

Bug
: https://lore.kernel.org/linux-sound/20260717233402.414326-1-morf3089@gmail.com/

Version
: v3

Carried in
: fork-linux/topic/walleye-tas2557-v3

Note
: Not ours: Boiano's. b4 shazam -H -v 3 20260717233402.414326-1-morf3089@gmail.com on v7.3 gives the topic's tree (tree a5ca773bcaa4, git diff empty), read 2026-11-30. A v4 is on lore (uses tas2781-comlib); to rebase onto it is the item walleye-tas2557-v4. A new version remakes the topic.

Last update
: 2026-11-30


<a id="fuel-gauge-rfc-heidelberg"></a>
### Qualcomm PMI8998 fuel gauge: binding, driver and pmi8998 node (RFC 1-3 of 8, David Heidelberg for Joel Selvaraj), carried as topic/walleye-fuel-gauge-rfc

Upstream
: linux-pm

Form
: patch

State
: under-review

From work
: walleye-carried-series-by-message-id

Domain
: power

Tags
: kernel,fuel-gauge,pmi8998

About
: walleye-bootimage

Local ref
: linux-phone-oco/linux topic/walleye-fuel-gauge-rfc (tip f77c77d5d24d)

Bug
: https://lore.kernel.org/all/20251124-pmi8998_fuel_gauge-v1-0-dd3791f61478@ixit.cz/

Version
: RFC v1

Carried in
: fork-linux/topic/walleye-fuel-gauge-rfc

Note
: Not ours: patches 1-3 of 8 (the other five enable it on other boards). b4 shazam -H -P 1-3 20251124-pmi8998_fuel_gauge-v1-0-dd3791f61478@ixit.cz on v7.3 gives the topic's tree (61a6231c4e26, git diff empty), read 2026-11-30; the commits are subject-tagged OURS(walleye-fuel-gauge-rfc), to be FROMLIST. A new version remakes the topic.

Last update
: 2026-11-30


<a id="msm8998-icc-baryshkov"></a>
### MSM8998 interconnect provider: binding, driver, icc-rpm changes and dts (Dmitry Baryshkov and Konrad Dybcio, v1, 8 patches), carried as topic/msm8998-icc-baryshkov

Upstream
: linux-pm

Form
: patch

State
: under-review

From work
: walleye-upstream-tries-image

Domain
: interconnect

Tags
: kernel,interconnect,msm8998

About
: walleye-bootimage

Local ref
: linux-phone-oco/linux topic/msm8998-icc-baryshkov (tip 75986b577bb3)

Bug
: https://lore.kernel.org/linux-pm/20261019-msm8998-icc-v1-0-c2da3934b6c8@oss.qualcomm.com/

Version
: v1

Carried in
: fork-linux/topic/msm8998-icc-baryshkov

Waits
: needs icc-rpm-fixes-dybcio (aux_qos_port, in struct qcom_icc_qos) merged before it

Note
: Not ours: Baryshkov and Dybcio. b4 shazam -H 20261019-msm8998-icc-v1-0-c2da3934b6c8@oss.qualcomm.com on v7.3 applies all 8 and builds only with icc-rpm-fixes-dybcio; topic tree equal to the shazam, read 2026-11-30. Commits tagged FROMLIST. On the phone it shows the providers probing and the MDSS and USB paths resolving (dtb has interconnects on mdss, usb3, gpu, sdhc, ufs, venus; none on ipa).

Last update
: 2026-11-30


<a id="q6afe-clk-vote-packett"></a>
### ASoC qdsp6 q6afe: fix clk vote response type mismatch (Val Packett, [RESEND,v2], 1 patch), carried as topic/q6afe-clk-vote-packett

Upstream
: linux-sound

Form
: patch

State
: under-review

From work
: walleye-upstream-tries-image

Domain
: audio

Tags
: kernel,audio,q6afe

About
: walleye-bootimage

Local ref
: linux-phone-oco/linux topic/q6afe-clk-vote-packett (tip 355b7ba00fde)

Bug
: https://lore.kernel.org/linux-sound/20261016063536.598610-1-val@packett.cool/

Version
: v2

Carried in
: fork-linux/topic/q6afe-clk-vote-packett

Note
: Not ours: Packett. b4 shazam -H -v 2 20261016063536.598610-1-val@packett.cool on v7.3 applies (blob guess failed, HEAD used); topic tree equal to the shazam, read 2026-11-30. Commit tagged FROMLIST with an (am from) line.

Last update
: 2026-11-30


<a id="msm8998-clock-fixes-baryshkov"></a>
### Clock fixes for stability on MSM8996/98 (Dmitry Baryshkov, v1, 10 patches), carried as topic/msm8998-clock-fixes-baryshkov

Upstream
: linux-clk

Form
: patch

State
: under-review

From work
: walleye-upstream-tries-image

Domain
: clock

Tags
: kernel,clock,msm8998

About
: walleye-bootimage

Local ref
: linux-phone-oco/linux topic/msm8998-clock-fixes-baryshkov (tip 70412544c76d)

Bug
: https://lore.kernel.org/linux-clk/20261019-msm8998-fix-clocks-v1-0-370949e4d8a0@oss.qualcomm.com/

Version
: v1

Carried in
: fork-linux/topic/msm8998-clock-fixes-baryshkov

Note
: Not ours: Baryshkov. b4 shazam -H 20261019-msm8998-fix-clocks-v1-0-370949e4d8a0@oss.qualcomm.com on v7.3 applies all 10 (3 are MSM8998: gcc BIMC/SNOC DVM and MMSS QM clocks left on, gpucc droop bit; the rest MSM8996/Pro); topic tree equal to the shazam, read 2026-11-30. Commits tagged FROMLIST with an (am from) line.

Last update
: 2026-11-30


<a id="icc-rpm-fixes-dybcio"></a>
### Assorted fixes for icc-rpm (Konrad Dybcio, v1, 6 patches), carried as topic/icc-rpm-fixes-dybcio

Upstream
: linux-pm

Form
: patch

State
: under-review

From work
: walleye-upstream-tries-image

Domain
: interconnect

Tags
: kernel,interconnect,icc-rpm

About
: walleye-bootimage

Local ref
: linux-phone-oco/linux topic/icc-rpm-fixes-dybcio (tip 766cd8670932)

Bug
: https://lore.kernel.org/linux-pm/20260909-topic-icc_rpm_smd_qol-v1-0-6dc5b5e97626@oss.qualcomm.com/

Version
: v1

Carried in
: fork-linux/topic/icc-rpm-fixes-dybcio

Note
: Not ours: Dybcio. The prerequisite of msm8998-icc-baryshkov: its driver sets .qos.aux_qos_port, a field patch 4 of this series adds (found 2026-11-30: the icc series applies on v7.3 but msm8998.c does not build without it). b4 shazam -H --merge-base v7.3 20260909-topic-icc_rpm_smd_qol-v1-0-6dc5b5e97626@oss.qualcomm.com (b4 guessed v7.2 as base); topic tree equal to the shazam. Only v1 on patchwork 2026-11-30.

Last update
: 2026-11-30


<a id="tested-by-msm8998-icc-baryshkov"></a>
### Tested-by reply: MSM8998 interconnect series (Baryshkov, v1, 8 patches) on the Pixel 2

Upstream
: linux-pm

Form
: information

State
: sent

From work
: walleye-upstream-tested-by-drafts

About
: walleye-bootimage

Sent on
: 2026-11-30

Forwarded
: https://lore.kernel.org/all/20261130170855.3784416-2-grenudi@gmail.com/

Bug
: https://lore.kernel.org/linux-pm/20261019-msm8998-icc-v1-0-c2da3934b6c8@oss.qualcomm.com/

Note
: Sent by the author 2026-11-30 18:08 +0100 through Gmail (250). On lore under its thread (checked 2026-11-30, the thread 20261019-msm8998-icc-v1-0-c2da3934b6c8@oss.qualcomm.com lists it at 17:08 UTC). Next: replies, followed by the lore watch.

Last update
: 2026-11-30


<a id="tested-by-msm8998-clock-fixes-baryshkov"></a>
### Tested-by reply: MSM8996/98 clock fixes (Baryshkov, v1, 10 patches) on the Pixel 2

Upstream
: linux-clk

Form
: information

State
: sent

From work
: walleye-upstream-tested-by-drafts

About
: walleye-bootimage

Sent on
: 2026-11-30

Forwarded
: https://lore.kernel.org/all/20261130170855.3784416-1-grenudi@gmail.com/

Bug
: https://lore.kernel.org/linux-clk/20261019-msm8998-fix-clocks-v1-0-370949e4d8a0@oss.qualcomm.com/

Note
: Sent by the author 2026-11-30 18:08 +0100 through Gmail (250). On lore under its thread (checked 2026-11-30, the thread 20261019-msm8998-fix-clocks-v1-0-370949e4d8a0@oss.qualcomm.com lists it at 17:08 UTC). Next: replies, followed by the lore watch.

Last update
: 2026-11-30


<a id="tested-by-icc-rpm-fixes-dybcio"></a>
### Tested-by reply: Assorted fixes for icc-rpm (Dybcio, v1, 6 patches) on the Pixel 2

Upstream
: linux-pm

Form
: information

State
: sent

From work
: walleye-upstream-tested-by-drafts

About
: walleye-bootimage

Sent on
: 2026-11-30

Forwarded
: https://lore.kernel.org/all/20261130170855.3784416-3-grenudi@gmail.com/

Bug
: https://lore.kernel.org/linux-pm/20260909-topic-icc_rpm_smd_qol-v1-0-6dc5b5e97626@oss.qualcomm.com/

Note
: Sent by the author 2026-11-30 18:08 +0100 through Gmail (250). On lore under its thread (checked 2026-11-30, the thread 20260909-topic-icc_rpm_smd_qol-v1-0-6dc5b5e97626@oss.qualcomm.com lists it at 17:08 UTC). Konrad Dybcio already had a private copy at 17:59 +0100 (<20261130165946.3774451-1-grenudi@gmail.com>) from a self-test that kept the file's To:. Next: replies, followed by the lore watch.

Last update
: 2026-11-30


<a id="walleye-charger-defconfig"></a>
### arm64: defconfig: Enable the PMI8998 charger and its RRADC (CONFIG_CHARGER_QCOM_SMB2, CONFIG_QCOM_SPMI_RRADC as modules)

Upstream
: linux-arm-msm

Form
: patch

State
: held

From work
: walleye-charger-defconfig-topic

Domain
: defconfig

Tags
: kernel,defconfig,charger

About
: walleye-bootimage

Local ref
: linux-phone-oco/linux topic/walleye-charger-defconfig on v7.3

Carried in
: fork-linux/topic/walleye-charger-defconfig

Waits
: kernel/walleye.config's two =y lines (CHARGER_QCOM_SMB2, QCOM_SPMI_RRADC) retiring with the parts-into-topics work; until then the proven kernels build the charger in (decision 2026-12-20-walleye-charger-stays-built-in-the-root-carries-its-check)

Note
: One commit on v7.3, 443eac32cb60, pushed and read back: CONFIG_CHARGER_QCOM_SMB2=m and CONFIG_QCOM_SPMI_RRADC=m in arm64 defconfig at the places savedefconfig gives them; checkpatch --strict clean but for the sign-off. OURS(walleye-charger-defconfig). In no list: the proven kernels build both in (=y) through the lab's fragment (research charger-built-in), so the topic changes no build until those lines retire.

Last update
: 2026-12-22


<a id="rmtfs-fsg-oem-for-wahoo"></a>
### rmtfs answers /boot/modem_fsg_oem_1 and _2 from fsg, so the MSM8998 Pixel 2's modem stays up (no DOG_HB)

Upstream
: linux-msm-rmtfs

Form
: patch

State
: draft

From work
: modem-run-42-stays-up

Domain
: modem

Tags
: modem,rmtfs,msm8998

About
: modem-calls

Local ref
: google-walleye-lab #2025 (build/modem-tools.nix: rmtfs storage.c patch)

Waits
: the author's word: sending is his (decision 2026-12-22-walleye-modem-fsg-oem-and-timed-logs, outcome 1: the rmtfs entry goes upstream through the coordinator)

Note
: Measured by walleye's run 42 (#2029, research modem-run-42-stays-up): with the entries the modem stays up past 120 s; without them (runs 40, 41) it died on DOG_HB 16 s after up. The same cure as a Mi 6 port's (research modem-run-41-logs-read). Next: shape the patch against rmtfs's main (it is a nix patch today), then the author's word.

Last update
: 2026-12-23


<a id="smbx-typec-role-mask"></a>
### power: supply: qcom_smbx: smb_init_seq clears all of TYPEC_POWER_ROLE_CMD_MASK while its comment says it configures an upstream facing port (UFP_EN_CMD_BIT is never set)

Upstream
: linux-pm

Form
: finding

State
: draft

From work
: walleye-charger-init-bisect

Domain
: power-supply

About
: walleye-charger-smb2

Waits
: a reading of what the cleared role bits do on PMI8998 (the downstream driver and its register docs), then the author's word; nothing is posted without him

Note
: FOUND, not measured on the phone (state draft: found and not yet checked by a run). Checked against the newest mainline 2026-12-23: torvalds/linux master be3ef4e8a41c, drivers/power/supply/qcom_smbx.c - smb_init_seq's TYPE_C_INTRPT_ENB_SOFTWARE_CTRL entry has mask TYPEC_POWER_ROLE_CMD_MASK | VCONN_EN_SRC_BIT | VCONN_EN_VALUE_BIT and val VCONN_EN_SRC_BIT, under the comment 'By default configure us as an upstream facing port / FIXME: This will be handled by the type-c driver'; UFP_EN_CMD_BIT (BIT 2 of the mask) is cleared, so the comment and the value disagree. Not known yet: whether clearing all three role bits leaves the hardware's own dual-role default (which may be what was meant), and what the downstream driver writes. From the dropped item walleye-charger-init-bisect (lab cleanup, landing 6). Next: read the downstream smb2 init and the register's meaning; then either a one-line comment fix or a value fix, as a patch, and the author's word.

Last update
: 2026-12-23


<a id="panel-power-mode-debugfs"></a>
### drm/panel: samsung-s6e3fa5: a debugfs power_mode file that reads DCS 0x0A on demand (carried for the lab's glass read, not for upstream)

Upstream
: fork-linux

Form
: patch

State
: held

From work
: walleye-panel-power-mode-read

Domain
: display

Tags
: kernel,panel,debugfs

About
: walleye-display-s6e3fa5

Local ref
: linux-phone-oco/linux topic/panel-power-mode-debugfs, one commit on topic/walleye-panel-s6e3fa5

Carried in
: fork-linux/topic/panel-power-mode-debugfs

Note
: One commit, 48fd46906737, on topic/walleye-panel-s6e3fa5 @ f2ea0c8d8aa3 (which gained the upstreamable half: the read after display on, an error line when display-on or sleep-out is not set). Held: a per-driver debugfs register read is the lab's tool, kept out of the panel series so send-back drafts only what goes upstream. The file is power_mode in the panel's debugfs folder (drm_panel_funcs.debugfs_init, under the panel bridge's 'panel' folder: drivers/gpu/drm/bridge/panel.c panel_bridge_debugfs_init); its one line is 'panel=prepared|unprepared rc=N power_mode=0xNN|unread'. checkpatch --strict clean but for the sign-off; W=1 compile clean. Pushed and read back with git ls-remote.

Last update
: 2026-12-23
