# The switch-root plan's dry run, captured again with the pinned osfact (item walleye-osfact-0-54-migration)

Made 2026-12-23 by walleye-builder on the lab host with the osfact that `bin/install-osfact.sh` installs (its release is in checked-with.txt, written by `osfact --version`), lab-tools at that release's tag, the built files of proven-4-lease (`~/Projects/walleye-build/proven-4-lease/parts`) and `--image proven-4-lease`. Nothing was run on a phone. It renews research/osfact/2026-12-02-root-health-plan/dry-run.txt, which an earlier release printed, as the capture tests/host/osfact-switch-root-plan.sh compares with.

| File | What it shows |
|---|---|
| dry-run.txt | `osfact install now --plan PACK/install.toml --dry-run`, both streams, on the plan `osfact pack now ... --image proven-4-lease` wrote from device.toml (the command is the test's own) |
| checked-with.txt | `osfact --version` of the program that printed dry-run.txt |
| against-the-capture-before.diff | `diff` of the capture before and this one: five lines before "enter root:" are new (the phone brought to fastboot, the boot, the wait, the lease, the push with its sha256), and one line differs from "enter root:" on: `switch_root` is sent in the foreground, no `setsid ... &` (research switch-root-foreground-read) |

The test reads only the lines from "enter root:" to the end. Line 2 names the folder the pack was written in and line 5 that pack's root.tar.gz; no test reads them.

To renew it when the pinned release prints other lines (the test then fails and names the diff): in a new dated folder, run the test with `OSFACT=$(sh bin/install-osfact.sh)`, keep OUT/dry-run.txt, read the diff against this folder, record it as a research row that supersedes this one, and point the test's CAP and its tests/host/SOURCES.toml row at it.

That the phone enters the root by this line is shown by the keeper's runs of proven-4-lease, not here.
