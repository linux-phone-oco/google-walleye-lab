# walleye's slot plans and dry runs under image-install 0.4.0 (2026-12-28)

Made on the lab host with no phone. Every command ran in `bwrap --unshare-all` with the packs' files bound read-only, so no pack was written to and no adb or fastboot could reach a device.
**None of these plans is for a run.** A run takes a plan that stands in its own pack.

image-install is the pinned release (`bin/install-image-install.sh`). Each plan is `plan now --device FILE --set IMAGE-SET` of a pack as it was kept, and each dry run is
`WALLEYE_SERIAL=dryrun image-install run now --plan PLAN --dry-run`, exit 0 unless said.

| File | What it is |
|---|---|
| `install-steps.toml`, `dry-run.txt` | UFS step 2, from `~/Projects/walleye-build/proven-4-lease/pack` and this change's `device.toml`. The reviewed plan and dry run of `tools/walleye-proven-image` |
| `install-steps-left-to-itself.toml`, `dry-run-left-to-itself.txt` | the same `plan now`'s second plan, the start left to itself: the slot fall-back's reviewed dry run (`procedures/steps`) |
| `image-set.json.txt` | the image set of those two (`image-set.json` when planned), written by hand from the kept pack's files (that pack was made before a pack wrote one) |
| `write-plan-device.toml.txt` | the first write's declaration, as `tools/walleye-debian-root` prints it from this change's `device.toml` |
| `write-install-steps.toml`, `write-dry-run.txt` | the first write planned from that declaration and the image set of `debian-root/self-start/f6860ef2c2fa`: what a self-start pack made now holds. It writes `system_{other}` and `boot_{other}`, names slot a as the target and slot b as kept |
| `proven-5-install-steps.toml`, `proven-5-dry-run.txt` | the declared steps' plan from `proven-5/pack` |
| `debian-6-install-steps.toml`, `debian-6-dry-run.txt` | the declared steps' plan from `debian-root/root/11679622fff7` (no lease) |
| `dry-run-of-the-0.1.0-plan.txt` | the plan of `../2026-12-24-step-2-dry-run-on-image-install` as it is, given to 0.4.0's dry run: exit 2, the refusal and then what it would have done |

## The dry run against 0.1.0's, same plan made again

`dry-run.txt` against `../2026-12-24-step-2-dry-run-on-image-install/dry-run.txt`, 29 lines against 27:

| Line | What is new | What it means |
|---|---|---|
| 2, the slot read | "the plan's target is slot a: refused where the device runs from it; slot b is kept: refused where {other} is it" | `{other}` can only be a: `system_a` and `boot_a` are the only partitions written, and only while the phone runs from b |
| 3, new | every image is held to its partition's size before the first write | an image that does not fit writes nothing |
| write of rootfs | only once `blockdev --getsize64 .../system_{other}` says a size no smaller than the image's | a read more, before the push |
| write of boot | only once `fastboot getvar partition-size:boot_{other}` says so | a read more. walleye answers as `(bootloader) NAME: 0x...` in `getvar all`, which 0.4.0 reads |
| the root on the partition | `blockdev --setro` and `mount -t ext4 -o ro,noload`, where it was `mount -o ro` | the mount replays no journal, so nothing is written by looking |
| last, new | "declaration: PATH reads as when the plan was made" | a `device.toml` changed since the plan refuses the run |

The left-to-itself dry run changes the same way, 19 lines against 17, with no root to mount.

The plan itself gains `target_slot = "a"`, `kept_slot = "b"` and `[install.declaration]` (the file and a sum of its values), and its schema line names 0.4.0.

## What it means for the plans already packed

Every plan packed before this names no target slot, and 0.4.0 refuses it in a run and in `--dry-run`. `tools/walleye-proven-image` fails such a plan and says why. A run of one of those images, the slot
fall-back's included, takes a pack made anew in a new folder.
