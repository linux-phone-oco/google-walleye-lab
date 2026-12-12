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

**The table and the test are not on main yet**: device.toml's first line pins lpoco-lab 0.60.0, which refuses `[install.android]` (`unknown field android`; 0.60.5 reads the file), so they wait on branch `builder/install-android-table` for the mover's bump.

Test (on that branch): `tools/walleye-proven-image` (tests/steps.rs, and its twelfth check through `steps_plan` of tests/host/proven-images.toml) reads both files: the steps are exactly the three declared, the plan's table and steps are device.toml's, its boot image is `[images.proven-4-lease]`'s (9cc8c10a), every adb and fastboot command of the dry run is one of an allow-list, and no line erases, formats or marks a slot successful.

## Seen on the way

- **The 2026-12-04 pin file no longer packs.** `--pins ~/Projects/walleye-build/proven-4-lease/pack/packages` is refused by apk: Alpine's repositories moved past its versions (libapk 3.0.11-r0, dbus 1.16.2-r2, mdev-conf 4.10-r0 and more). So rootfs 9693053f cannot be packed again from the repositories; a repack takes today's versions.
- **Two packs minutes apart gave two roots** (before 2fa79876, after 8b06d486; boot.img 9cc8c10a both times): the packages files differ in one line and the roots in usr/bin/console-scale - a package of ours moved between them, not the table. The root step 2 writes is therefore named by the sha of its own pack, with that pack's `packages` kept as its pin file.
- `write_wait = 600` is a bound, not a measurement: how long the 2026-11-22 write took was not kept.
- The dry run's read-back of boot_{other} takes the phone to Android by `fastboot reboot` before the activation; Android then runs from its own slot, as before the step.
