# The slot fall-back's plan as osfact packs it: the start left to itself (2026-12-20)

Made 2026-12-20 by walleye-builder on the lab host with `bin/install-osfact.sh`'s osfact (`made-with.txt`; the pin since
#1983) and lab-tools at that release's tag. One pack, made twice, and one dry run: nothing was run on a phone (item
walleye-slot-fallback-takes-the-hand-over-false-plan).

device.toml's start step now says `also_left_to_itself = true`. `osfact pack now` of that one declaration writes two
plans into `~/Projects/walleye-build/proven-4-lease/pack`: `install-steps.toml`, UFS step 2's, and
`install-steps-left-to-itself.toml`, the same steps with the start handing nothing over.

| File | What it is |
|---|---|
| `install-steps-left-to-itself.toml` | a copy of the built pack's file (sha256 84f60a07, `SHA256SUMS.txt`). Against step 2's plan: no `after`, no `[install.root_connection]`, `[install.lease]`, `[install.partition_root]`, `[install.way_back.to_bootloader]`, and `hand_over = false` on the start step; nothing else differs (`diff`). Against the plan run 39 took (`../2026-12-20-slot-fallback-on-the-pin/stripped-plan.toml.txt`, cut by hand): the start's `hand_over = false` more, and no `after = "stay"` written out |
| `dry-run.txt` | `osfact install now --plan ~/Projects/walleye-build/proven-4-lease/pack/install-steps-left-to-itself.toml --dry-run`, exit 0, 17 lines. Against the dry run reviewed before (`../2026-12-20-slot-fallback-on-the-pin/dry-run-stripped-plan.txt`, 16 lines): line 10 says the start "with no hand-over", line 12 is new ("no hand-over (hand_over = false): no lease is kept, no root is entered and nothing is sent to the started image; it is left to itself"), and line 13 gives that as why nothing is sent on the way back; the other 14 lines are equal |
| `pack-log-plans.txt` | the pack log's lines that name the two plans |
| `pack.sh.txt` | the pack's script (`~/Projects/walleye-build/proven-4-lease/pack.sh`): the packages pinned to the 2026-12-13 pack's, both packs compared with each other and with that pack |
| `SHA256SUMS.txt` | the built folder's sums after the repack: boot.img 9cc8c10a, rootfs.img 8b06d486, root.tar.gz 6d8bec42, packages 98bde683 and install-steps.toml aa3fc813 are the 2026-12-13 pack's (run 38's, run 39's); the new line is the second plan's |
| `osfact-says-the-tries.txt` | quoted from lab-tools at the release's tag: how osfact says a slot's retry count, unbootable and successful after its `set_active` (`flags_said`), and the two lines its own tests hold a run to. `procedures/steps/src/slot_fallback.rs` `tries_said` reads the count from that line |
| `made-with.txt` | `osfact --version` of the program that packed and printed the above |

The 2026-12-13 pack is kept beside the new one (`pack-2026-12-13`, `pack2-2026-12-13`, their logs, `pack-2026-12-13.sh`,
`SHA256SUMS.2026-12-13`); the new `pack/` has no `work/` folder (the build's scratch, removed after the comparison).

Not known yet: osfact's line for the tries in a phone's own run - no run was made on this release. A run whose output
does not say the count stops at the step that reads it, before the wait; the phone's own fall-back is then waited for
by the way back.
