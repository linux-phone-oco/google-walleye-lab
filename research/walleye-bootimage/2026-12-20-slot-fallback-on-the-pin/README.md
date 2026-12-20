# The slot fall-back on the pinned osfact 0.42.0: what the pin says of today's plan, and of hand_over = false (2026-12-20)

Made 2026-12-20 by walleye-builder on the lab host with ~/.local/share/walleye-lab/bin/osfact-0.42.0 (the pin since #1962)
and lab-tools at tag osfact-v0.42.0. Dry runs and one pack only: nothing was run on a phone.

| File | What it shows |
|---|---|
| stripped-plan.toml.txt | step 2's packed plan (~/Projects/walleye-build/proven-4-lease/pack/install-steps.toml) without [install.lease], [install.root_connection], [install.partition_root] and [install.way_back.to_bootloader], after = "stay": what procedures/steps/src/slot_fallback.rs `fallback_plan` makes, made here by awk and sed |
| dry-run-stripped-plan.txt | `osfact install now --plan stripped-plan.toml.txt --dry-run`, exit 0. Against procedures/steps/fixtures/slot-fallback-dry-run-reviewed.txt it has one line more, line 9: "the tries the bootloader gives {other}, said and never judged: ..." - so the procedure's gate (the dry run line for line) refuses on this pin, before the phone is touched |
| dry-run-hand-over-false-in-the-plan.txt | the same plan with `hand_over = false` added to its start slot step, exit 0: the start line says "with no hand-over", a line "no hand-over (hand_over = false): no lease is kept, no root is entered and nothing is sent to the started image; it is left to itself" follows, and the way back line says the start hands nothing over |
| pack-hand-over-false-in-device-toml.tail.txt | the last lines of `osfact pack now` on this lab's device.toml with `hand_over = false` added to its start step (the rest as on main), exit 2 after 20 s: "[install.partition_root] is declared and the [[install.step]] that starts the device says hand_over = false" (lab-tools osfact/src/pack.rs `started_tables`, which names [install.way_back.to_bootloader] the same way) |

What follows: one declaration gives one start. This lab's device.toml declares step 2's start with its hand-over
([install.partition_root], [install.way_back.to_bootloader]); a plan packed with hand_over = false needs a declaration
without them, so the fall-back's plan cannot be packed from the same device.toml as step 2's. `osfact check --device` and
`osfact pack now --dry-run` both accept the changed device.toml: only the real pack refuses.
