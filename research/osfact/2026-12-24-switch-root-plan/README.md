# The switch-root plan's dry run, captured again: the root check judges the health verdict (item walleye-proven-5-charger)

Made 2026-12-24 on the lab host as `../2026-12-23-switch-root-plan/README.md` says: `tests/host/osfact-switch-root-plan.sh` with the pinned osfact (checked-with.txt) and image-install 0.1.0, lab-tools at osfact's tag, the built files of proven-4-lease and `--image proven-4-lease`; OUT/dry-run.txt kept. Nothing was run on a phone.

| File | What it shows |
|---|---|
| dry-run.txt | the dry run of the plan made from device.toml as it now is; tests/host/osfact-switch-root-plan.sh compares with it |
| checked-with.txt | `osfact --version` of the program that packed it |
| against-the-capture-before.diff | `diff` of the capture before and this one. From "enter root:" on (what the test reads) one line differs: `[install.root] check` now ends 1 unless the boot log's last verdict says healthy with 0 fail. The two other lines name the folder and the root.tar.gz of this pack |

Recorded as research switch-root-plan-judges, which supersedes switch-root-plan-on-pin.
