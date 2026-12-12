# The declared steps' plan: what osfact 0.40.0 packs from device.toml once it declares [install.android] (2026-12-12, item walleye-install-android-table)

Made on the lab by walleye-builder; no phone touched, nothing run on one. The plan here was **never run: NOT KNOWN YET** on the phone (osfact's carrying out of it is proven on a stand-in phone only, lab-tools #796).

| File | What it shows |
|---|---|
| pack.sh.txt | how the two packs were made: proven-4-lease's built parts, `--with ufs --image proven-4-lease`, the commons at tag osfact-v0.40.0 |
| pack-before-tail.txt | the pack on main 8895d7b4, without the table: `declared steps plan: none (... no [install.android] ...)` |
| pack-after-tail.txt | the pack with the table: `declared steps plan: .../install-steps.toml` |
| install-steps.toml | the plan as packed: device.toml's `[install.android]`, the two images by sha256, three `[[install.slot_step]]` (rootfs to system_{other} by android-dd, boot to boot_{other} by fastboot, activate {other}), the way back by `fastboot reboot` |
| dry-run.txt | `osfact install now --plan install-steps.toml --dry-run`, status 0: the slot read two ways before any write, each write read back by sha256, the slot set back before the restart |
| SHA256SUMS | the pack's files |

The table landed later the same day, once device.toml's first line named lpoco-lab 0.60.5: 0.60.0 refuses `[install.android]` (`unknown field android`). That line was moved by hand on orchestration's recorded word (docs #1336; rhizoid has no edge for it yet, item device-toml-schema-line-moved-by-rhizoid).

Test: `tools/walleye-proven-image` (src/steps.rs, tests/steps.rs, and its twelfth check through `steps_plan` of tests/host/proven-images.toml) reads both files: but for its two images the plan must be the reviewed plan key for key (src/steps-plan-reviewed.toml, this capture without its images), its table, host commands and steps device.toml's, its boot image `[images.proven-4-lease]`'s (9cc8c10a), and the dry run the reviewed one line for line with the plan's images (src/steps-dry-run-reviewed.txt). Any other partition, slot, command or line is a difference and is refused.

osfact 0.41.0 (main's pin since #1932), packed the same way on the landing branch: the same plan but for the out folder, the same dry run words, boot.img 9cc8c10a and rootfs.img 8b06d486 again. The files here stay 0.40.0's.

## Seen on the way

- **The 2026-12-04 pin file no longer packs.** `--pins ~/Projects/walleye-build/proven-4-lease/pack/packages` is refused by apk: Alpine's repositories moved past its versions (libapk 3.0.11-r0, dbus 1.16.2-r2, mdev-conf 4.10-r0 and more). So rootfs 9693053f cannot be packed again from the repositories; a repack takes today's versions.
- **Two packs minutes apart gave two roots** (before 2fa79876, after 8b06d486; boot.img 9cc8c10a both times): the packages files differ in one line and the roots in usr/bin/console-scale - a package of ours moved between them, not the table. The root step 2 writes is therefore named by the sha of its own pack, with that pack's `packages` kept as its pin file.
- `write_wait = 600` is a bound, not a measurement: how long the 2026-11-22 write took was not kept.
- The dry run's read-back of boot_{other} takes the phone to Android by `fastboot reboot` before the activation; Android then runs from its own slot, as before the step.
