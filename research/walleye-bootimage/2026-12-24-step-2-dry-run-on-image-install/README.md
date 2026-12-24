# UFS step 2's dry run on the pinned image-install 0.1.0 (2026-12-24)

Made on the lab host: one dry run, nothing was run on a phone (item walleye-proven-image-lease-dry-run-text).

| File | What it is |
|---|---|
| `install-steps.toml` | step 2's plan, the built pack's `~/Projects/walleye-build/proven-4-lease/pack/install-steps.toml` with its schema's line: the plan of `../2026-12-13-step-2-plan`, kept here so the dry run below stands beside its plan, as `tests/host/proven-images.toml` names it |
| `dry-run.txt` | `WALLEYE_SERIAL=dryrun "$(sh bin/install-image-install.sh)" run now --plan ~/Projects/walleye-build/proven-4-lease/pack/install-steps.toml --dry-run`, exit 0, nothing on stderr, 27 lines. Against `../2026-12-20-step-2-on-the-pin/dry-run.txt` (osfact 0.42.0, 26 lines) one line more and no other difference (`diff`: `12a13`) |

The new line, 13: "the slot the started image started from is not asked (not known): no [install.connection]
started_slot is declared, so a bootloader that started another slot than {other} is not seen before the root is
entered". image-install says it after the lease of a start that hands over (lab-tools tag `image-install-v0.1.0`,
`image-install/src/slot_start.rs` `started_slot_said`). The line that would ask is `[install.connection]
started_slot`; `device.toml` declares none, so which slot the answering image started from is not known.

`tools/walleye-proven-image` holds the pinned image-install's dry run of a built plan to
`src/steps-dry-run-reviewed.txt` line for line, and `tests/steps.rs` holds that text to the two files here.
