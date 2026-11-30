# The way back declared: osfact 0.10.0's pack and dry run from device.toml's `[install] after = "way-back"` (item walleye-osfact-declare-after-way-back)

Made 2026-11-30 by walleye-builder with osfact 0.10.0 (lab-tools osfact-v0.10.0, #572), parts of an older osfact display pack (only the plan is read; no image is run).

| File | What it shows |
|---|---|
| dry-run.txt | `osfact install now --plan install.toml --dry-run` on the plan `osfact pack now` wrote from device.toml: after the root's ssh check it prints `after the last step: the way back below is run (after = "way-back")`, then the way back (shell, over ssh once the root has taken over) and `back_on` |
| install.toml | the plan pack wrote: `after = "way-back"` (0.9.0 wrote `after = "stay"` and refused `[install] after` in the declaration) |

The ssh check line is printed as one `sh -c '...'` string by 0.10.0; 0.8.0/0.9.0 printed it as separate quoted words, so tests/host/osfact-switch-root-plan.sh now compares against this capture (the older one stays in research/osfact/2026-11-30-services-read/).

Not measured: that the phone returns to Android on a keeper run (`back_on` answering); the first run with this plan reads it.
