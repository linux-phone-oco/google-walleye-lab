# Why the board boot's charger and tps61099 regulator stay deferred (2026-11-29, walleye-board-tps61099-vbus-deferral)

Read on the lab, no phone touched, from the board boot's kept dmesg (`board-dmesg-excerpt.txt`), the image's own dtb decompiled
(`board-dtb-regulator.txt`), the board topic's file (`topic/walleye-board` 08305777) and `dt/msm8998-google-walleye.dts`.

Two deferrals, two causes:

1. **The charger waits on `/soc@0/tps61099/ti,tps61099`** (dmesg line 327). That node is not in the board file or in the image's dtb: the stock
   bootloader merges the vendor dtbo overlay (entry 3), which adds `/soc@0/tps61099` and points the charger's external-vbus-supply at its child.
   `dt/` marks that node `status = "disabled"` (`&soc { tps61099 { ... } }`, with the reason in its comment: fw_devlink waits on no supplier
   whose node is unavailable). The board topic is the upstream-clean file and rightly lacks it; the image's wrapper
   (`../../walleye-board-image-from-tag/2026-11-29/msm8998-google-walleye-board-base.dts`) did not add it. So the fix belongs in the lab's wrapper, not in the topic.
2. **The regulator cannot get its GPIO** (dmesg line 326): `gpios = <&pm8998_gpios 5 ...>` resolves in the image's dtb to `pmic@0/gpio@c000`
   (phandle 0x5b), the same node and pin as `dt/`. The kernel has CONFIG_PINCTRL_QCOM_SPMI_PMIC=y (arm64 defconfig of the tag, line 701), and
   the dt/ boots with spmi-gpio debug lines show `qcom-spmi-gpio ...pmic@0:gpio@c000: try to register 26 pins`. The board boot has no such line
   (no dyndbg words in its command line, by design), so whether the gpio chip registered and the regulator then failed, or the chip never
   registered, is **not known yet**: the board boot has no read that says it. Not settled by source.

Next, written as a backlog item: the wrapper disables `/soc@0/tps61099`; one board image variant carries z21's gpio dyndbg words (as `build/build-z20.sh`)
so the keeper's boot says which of the two it is. Not done here: the image rebuild (dtb with `-@`, stubs, fdtput, swap) is its own item.
