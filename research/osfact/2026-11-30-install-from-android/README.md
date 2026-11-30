# From Android to fastboot declared: osfact 0.12.0's dry run on a plan that holds device.toml's `[install.from_android]` (item walleye-install-from-android)

Made 2026-11-30 by walleye-builder with osfact 0.12.0 (lab-tools osfact-v0.12.0, #587), installed by bin/install-osfact.sh. Nothing was run on a phone.

| File | What it shows |
|---|---|
| install.toml | the plan of research/osfact/2026-11-30-after-way-back (a pack of device.toml by osfact 0.10.0, `after = "way-back"` included) with the `[install.from_android]` table of device.toml appended by hand: `osfact pack now` cannot be run on this device.toml yet (osfact 0.12.0: "the profile has no [[emulator]] for aarch64", item walleye-profile-drops-script-glue) |
| dry-run.txt | `osfact install now --plan install.toml --dry-run`: its first line is `bring the phone to fastboot: if adb -s {serial} get-state ends with status 0 (in Android) run adb -s {serial} reboot bootloader, then wait for fastboot -s {serial} getvar product ...`, before the first step's `fastboot ... boot`; every other line is the after-way-back dry run's |

`osfact check --device device.toml` says `ok: device.toml` with 0.12.0. `wait = 60`: the phone was listed in fastboot 13 s after `adb reboot bootloader` (research/walleye-bootimage/2026-11-26/transport.txt).
That osfact brings a real phone to fastboot this way is NOT KNOWN YET: the next keeper run that installs from Android reads it. Test: tests/host/osfact-install-from-android.sh.
