# UFS step 2's dry run on the pinned osfact 0.42.0 (2026-12-20)

Made 2026-12-20 by walleye-builder on the lab host with `bin/install-osfact.sh`'s osfact (0.42.0, the pin since
#1962). One dry run: nothing was run on a phone (item walleye-step-2-reviewed-dry-run-on-the-pin).

| File | What it is |
|---|---|
| `install-steps.toml` | step 2's plan, a copy of the built pack's `~/Projects/walleye-build/proven-4-lease/pack/install-steps.toml`: byte for byte the one of `../2026-12-13-switch-root-foreground` and `../2026-12-13-step-2-plan` (`cmp`), kept here so the dry run below stands beside its plan, as `tests/host/proven-images.toml` names it |
| `dry-run.txt` | `osfact install now --plan ~/Projects/walleye-build/proven-4-lease/pack/install-steps.toml --dry-run`, exit 0, nothing on stderr, 26 lines. Against `../2026-12-13-switch-root-foreground/dry-run.txt` (osfact 0.41.2, 25 lines) one line more and no other difference (`diff`: `8a9`): line 9, "the tries the bootloader gives {other}, said and never judged: ..." - three `fastboot getvar` reads after the activation's read back (lab-tools #811) |

`tools/walleye-proven-image` holds the pinned osfact's dry run of the built plan to `dry-run.txt` line for line
(`src/steps-dry-run-reviewed.txt`, renewed with that line; `tests/steps.rs` reads these two files and refuses the
older folder's dry run at line 9).
