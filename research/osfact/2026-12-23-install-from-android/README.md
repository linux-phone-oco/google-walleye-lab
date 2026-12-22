# From Android to fastboot declared, captured again with the pinned osfact (item walleye-osfact-install-from-android-test-follows-the-pin)

Made 2026-12-23 by walleye-builder on the lab host with the osfact that `bin/install-osfact.sh` installs (its release is in checked-with.txt, written by `osfact --version`). Nothing was run on a phone. It renews research/osfact/2026-11-30-install-from-android, whose dry run an earlier release printed.

| File | What it shows |
|---|---|
| install.toml | the plan of the first capture, byte for byte (`cmp` with research/osfact/2026-11-30-install-from-android/install.toml): device.toml's `[install.from_android]` table in a plan |
| dry-run.txt | `osfact install now --plan install.toml --dry-run`, both streams: the first line brings the phone to fastboot before the plan's first step |
| checked-with.txt | `osfact --version` of the program that printed dry-run.txt |
| proof.txt | the test run four ways on the lab host: as it was on main (fails: it demanded the first capture's release), now on the pin (passes), with a made-up other pin (fails, both named), and against the first capture (fails, names the diff) |
| against-the-first-capture.diff | `diff` of the first capture's dry-run.txt and this one: two lines - `switch_root` is sent in the foreground (no `setsid ... &`), and the read over ssh is shown as the one argument ssh gets, quoted for the far shell |

To renew it when the pinned release prints other lines (tests/host/osfact-install-from-android.sh then fails and names the diff): in a new dated folder, copy install.toml, run the two commands above with `$(sh bin/install-osfact.sh)`, read the diff against this folder, record it as a research row that supersedes this one, and point the test's CAP and its tests/host/SOURCES.toml row at it.

`osfact check --device device.toml` with the alpine distribution and parts of lab-tools at the same release's tag says `ok: device.toml`. That osfact brings a real phone to fastboot this way is NOT KNOWN YET: the next keeper run that installs from Android reads it.
