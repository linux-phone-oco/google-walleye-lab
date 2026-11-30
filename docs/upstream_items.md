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
