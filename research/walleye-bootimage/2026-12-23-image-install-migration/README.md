# walleye on image-install 0.1.0, 2026-12-23 (item walleye-image-install-migration)

Made by walleye-builder on the lab host. Nothing was run on a phone. The pins moved by rhizoid's three bumps (osfact 0.54.0 -> 0.61.0, lpoco-bringup and
lpoco-lab 0.62.8 -> 0.65.1, the commits of rhizoid/bump/walleye-image-install-migration); this is what the lab's own files needed, by the table
"Coming from osfact's install" of lab-tools image-install/README.md. device.toml is as it was.

## What changed

- `bin/install-image-install.sh` declares image-install 0.1.0 as `bin/install-osfact.sh` declares osfact (its proof tests/ci/install-image-install.sh, a CI job).
  The pin has no rhizoid edge yet: that is orchestration's graph.
- Who ran `osfact install now --plan` runs the pinned `image-install run now --plan`: the slot fall-back (procedures/steps/src/slot_fallback.rs),
  tools/walleye-proven-image and tools/walleye-enter-qemu. The host tests that pack make the plans with `image-install plan now --device device.toml --set
  OUT/image-set.json` after the pack (osfact-switch-root-plan.sh, osfact-root-health-read.sh); osfact-install-from-android.sh asks `image-install check` too.

## The proof

| What | Result |
|---|---|
| Root 8b06d486 from its kept packages (`--pins` the proven pack's packages, `--kept ~/lab-material/walleye/kept-packages/8b06d486`, a fresh folder), osfact 0.61.0, lab-tools at osfact-v0.61.0, the declaration it was packed from (63907c77~1 with usb0 as `[[network]]`, as in 2026-12-23-osfact-0-54-migration) | "built twice: equal"; rootfs.img 8b06d486, root.tar.gz 6d8bec42, boot.img 9cc8c10a, packages equal to the proven pack's (SHA256SUMS.proof) |
| The plans `image-install plan now` makes from main's device.toml and that pack's image-set.json | install.toml, install-steps.toml and install-steps-left-to-itself.toml equal the proven pack's byte for byte but for the pack's folder in the paths |
| Dry runs of the proven pack's three plans, `osfact 0.54.0 install now --dry-run` against `image-install 0.1.0 run now --dry-run` | equal: 17, 27 and 17 lines |
| The charger plan (proven-4-lease/pack-charger-kept, root 50fa1f0a), its three plans the same way | equal: 17, 27 and 17 lines (charger-plan-dry-run.txt is install.toml's) |
| `bin/attended run modem-boot-on-the-pixel-2 --dry-run`, WALLEYE_BOOT_IMAGE=modem-radio, WALLEYE_MODEM_CARD=none, main 9cb154da against this change | equal: 34 steps (modem-boot-modem-radio-dry-run.txt) |
| `bin/attended run slot-fallback-on-the-pixel-2 --dry-run`, main against this change | the same 12 steps; four step texts name image-install where they named osfact (the two files here) |
| Host tests on osfact 0.61.0 and image-install 0.1.0 with the proven-4-lease parts | osfact-switch-root-plan.sh, osfact-root-health-read.sh, osfact-install-from-android.sh and osfact-handover.sh pass, no capture renewed; walleye-enter-qemu's QEMU test passes |

## Found, not from this change

`walleye-proven-image --image proven-4-lease` fails 1 of 12 checks on the real pack, on main as on this branch: the dry run of install-steps.toml has a line
("the slot the started image started from is not asked (not known) ... started_slot") that tools/walleye-proven-image/src/steps-dry-run-reviewed.txt lacks;
osfact 0.54.0 prints the same line. The capture was not renewed here: it is a reviewed text, and whether walleye declares `started_slot` is the lane's choice.

## Not known yet

That a run on the phone goes as before: one keeper run from RAM, writing nothing, under the coordinator's go.
