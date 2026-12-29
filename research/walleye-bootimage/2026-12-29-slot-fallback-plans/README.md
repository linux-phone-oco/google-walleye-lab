# The slot fall-back's plan made again, and its dry run run at each landing (2026-12-29)

**The fall-back is a test that writes slot a.** From Android on slot b it writes proven-4-lease's root and boot image to
`system_a` and `boot_a`, makes a active and starts it, then sends nothing and watches Android come back. It is run only under
a go. No go is open for it and nothing was run: no phone was asked.

## What was wrong

`[procedures.slot-fallback-on-the-pixel-2] plan` named the plan osfact packed on 2026-12-20. It names no target slot, so
image-install 0.4.0 and later refuse it (exit 2). Nothing said so: the reviewed dry run beside it was a kept text, and
no check ran the plan.

## What was done

`image-install plan now` (0.8.0, the pin) of main 1cdbde93's device.toml over links to the kept pack's `rootfs.img`,
`boot.img` and `root.tar.gz`, with the image set of 2026-12-29-image-install-080; the scratch path then written as the pack's.
The three plans and their dry runs are in `~/Projects/walleye-build/proven-4-lease/pack/plans-90785297939c` (named by the
first 12 characters of the sha256 of the plans' texts, `install.toml`, `install-steps.toml`, the left-to-itself one, in
that order). No file of the pack was changed. `SHA256SUMS.txt` here holds the folder's sums.

| File | What it is |
|---|---|
| `install-steps-left-to-itself.toml` | the plan device.toml now names (sha256 4bd589f0) |
| `dry-run.txt` | `WALLEYE_SERIAL=dryrun image-install run now --dry-run --plan PLAN`, exit 0; equal to the 080 capture's `dry-run-left-to-itself.txt` |
| `image-set.json.txt` | the image set it was planned from |

## The check

`make land-check` now runs `way-back-dry-runs` (procedures/steps): the procedure's own first step on the declared plan,
held to the device.toml of the tree being landed, with the pinned image-install's dry run compared line by line with the
reviewed one. It asks no phone. It fails when the plan is refused or reads differently, so a pin move or a change of
`[install]` that makes the plan stale stops its own landing until the plans are made again.

The declared way backs with a plan of their own are this one. `[kernels] way_back` is a procedure, not a plan, and a plan
from our root carries its way back inside itself.

Not in it: `[procedures.promote] plan` is a write of slot a, not a way back. The pack it names (self-start 436425bde934) was
made before the battery's floor, and `walleye-proven-image --write-pack` fails it (2026-12-29, image-install 0.8.0: "the
plan's [install] names no `battery`"). A new pack is needed before the promote go.
