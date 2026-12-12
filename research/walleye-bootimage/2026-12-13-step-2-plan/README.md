# UFS step 2's plan: proven-4-lease repacked and the declared steps packed whole by osfact 0.41.0 (2026-12-13, item walleye-step-2-declared)

Made on the lab by walleye-builder; no phone touched, nothing run on one. **NEVER RUN: NOT KNOWN YET** on the phone - the run is item walleye-ufs-step-2-prepared, the keeper's, under the author's stage go.

| File | What it shows |
|---|---|
| pack.sh.txt | how it was packed: proven-4-lease's built parts unchanged, `--with ufs --image proven-4-lease`, the commons at tag osfact-v0.41.0, into `~/Projects/walleye-build/proven-4-lease/pack`; packed a second time with `--pins pack/packages` (pack2), equal |
| pack-log-tail.txt, pack2-log-lines.txt | the pack's own last lines; the second pack's pins and sums |
| install-steps.toml | the plan as packed (the file a run takes: `pack/install-steps.toml`, the same bytes): four slot steps - rootfs to system_{other} by android-dd, boot to boot_{other} by fastboot, activate {other}, start {other} -, the connection, the lease, `[install.partition_root]`, the way back with `[install.way_back.to_bootloader]` |
| dry-run.txt | `osfact install now --plan ... --dry-run`, status 0, 25 lines: the slot read two ways before a write, each write read back by sha256, the start, the lease from the connection's answer, the partition found by PARTNAME and mounted `-o ro` at /mm.lower, a 400 MiB tmpfs overlay, switch-root, the health check over ssh, then the way back: walleye-reboot sent and checked by sha256, `--command bootloader`, Android's slot set back, `fastboot reboot`, adb answering |
| packages | the pack's package versions: the pin file that packs this root again (`--pins`) |
| SHA256SUMS | the built folder's sums: boot.img 9cc8c10a (the declared `[images.proven-4-lease]`), rootfs.img 8b06d486, root.tar.gz 6d8bec42, packages 98bde683, install-steps.toml aa3fc813 |

The root: proven-4-lease's composition repacked, so its `/usr/lib/lpoco-health/device/base/ufs-sustained-read.sh` is the lab's deadlined check of today, byte for byte (decision 2026-12-12-ufs-step-2-root-repacked-with-the-deadlined-check). Its sum is named in tests/host/proven-images.toml (`steps_rootfs_sha256`), since the device manifest has no key for a root's sum.

Test: `tools/walleye-proven-image --image proven-4-lease --strict` (12 of 12 on the lab) and its tests/steps.rs. But for its two images the plan must be the reviewed plan key for key and device.toml's tables for this image; the boot image the declared one, the root the named one, the way back's tool `[images.walleye-reboot]`; the dry run the reviewed one line for line; and where the image is built, the pack's own plan must be this file and its three files of the sums it names.

## What changed on the lab beside the repository

`~/Projects/walleye-build/proven-4-lease/pack` and `pack2` are now this pack. The 2026-12-04 pack (run 36's root 9693053f, root.tar.gz 01a95242) was **kept, not replaced**: `pack-2026-12-04`, `pack2-2026-12-04`, their logs, `pack-2026-12-04.sh`, `SHA256SUMS.2026-12-04` (its lines hold). The lease run's plan, research/walleye-bootimage/2026-12-04-proven-4-lease/install-lease.toml, still names `pack/root.tar.gz` with the old sum: run again as it is, osfact would find another file there and stop; a rerun of that plan names `pack-2026-12-04/`.

## Not known yet

- Everything the phone would show: that proven-4-lease's image, started from the slot, answers on 172.16.43.1:23; that the ramdisk's busybox mount takes the overlay's options; that the petter's lease holds across this hand-over; that the suite reports from the partition root; that walleye-reboot, sent by osfact, reaches the bootloader.
- lab-tools' own gaps stand (the item's note): a failed mount or an sshd that never answers ends in the hand step; nothing proves from the image which slot it started from.
- `write_wait = 600` is a bound, not a measurement.

## After the second programmer review (the same day)

The tool no longer passes this check where it read no built image: not built is `skip`, which `--strict` takes for a failure. Where the image is built, the plan's two files must be the built folder's own `pack/rootfs.img` and `pack/boot.img` (a plan naming files elsewhere is refused, whatever their sums), each summed, as is the way back's tool; and the tool asks the pinned osfact for its dry run of the built plan (`install now --plan ... --dry-run`, which runs and writes nothing) and holds that output to the reviewed text, so dry-run.txt here is no longer the only witness. Line ends count (a carriage return or a missing last newline is a difference), and an image file is one plain absolute path of letters, digits and `._/+-`.

Left open by that review, not done here: `steps_rootfs_sha256` and the plan land in one commit, so the root's sum is tied to the lab's own word and to the built file, not to anything outside the lab - the device manifest has no key for a root's sum (a gap for lab-tools).
