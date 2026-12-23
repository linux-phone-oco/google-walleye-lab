# walleye on osfact 0.54.0, 2026-12-23 (item walleye-osfact-0-54-migration)

Made by walleye-builder on the lab host. Nothing was run on a phone. The pin moved by rhizoid's bump (#2101); this is what the lab's own files needed and what the root does.

## What had to change

- `osfact check` (0.54.0, lab-tools at osfact-v0.54.0) says ok to device.toml, the Alpine distribution and the parts as main had them: the lease is already per image
  (`[install.lease.proven-4-lease]`), so 0.50.0's removal of the whole-device lease touches nothing here.
- `parts/lab/usb-access.toml`: usb0's address is said as `[[network]]` (osfact 0.53.0), no longer as an `etc/network/interfaces` file. On Alpine osfact composes the same
  file, byte for byte; on Debian it composes `etc/systemd/network/50-usb0.network` (asked: `osfact compose --format json`).
- The four host pack scripts give `--image` (item walleye-host-pack-scripts-on-osfact-0-46, folded in here).

## The proof: the proven root from its kept packages

`pack-proof.sh.txt` is the command; `SHA256SUMS.proof` the sums. Each pack: `--pins` the proven pack's packages file, `--kept ~/lab-material/walleye/kept-packages/8b06d486`,
a fresh folder, "built twice: equal", its packages file equal to the proven pack's.

| Pack | Declaration | rootfs.img | Compared with |
|---|---|---|---|
| proof-as-is-old | main before #2020 (63907c77~1), lab/usb-access as it was | 8b06d486 | equal to the proven sum (~/Projects/walleye-build/proven-4-lease/SHA256SUMS, pack/rootfs.img) |
| proof-network | the same, usb0 as `[[network]]` | 8b06d486 | equal to the proven sum |
| proof-main-network | this change (main at 588f2790, usb0 as `[[network]]`) | 50fa1f0a | equal to pack-charger-kept's, made on osfact 0.48.0 (SHA256SUMS.charger-kept; research charger-online-root) |

root.tar.gz and boot.img are equal too in each row (6d8bec42 and 9cc8c10a; 1ef88a63 and 9cc8c10a). Main's own declaration cannot give 8b06d486: since #2020 its
lab/health part carries charger-online.sh, so the first two rows pack the declaration 8b06d486 came from.

## The host pack scripts on 0.54.0

With IMAGE=proven-4-lease, its built files, unpinned as these tests always pack:

- osfact-alpine-profile.sh passes (two packs equal; usb0's file held to what osfact composes), osfact-root-health-read.sh passes, osfact-switch-root-plan.sh passes on its
  capture renewed from 0.54.0's dry run (research/osfact/2026-12-23-switch-root-plan); osfact-health-in-root.sh and osfact-install-from-android.sh pass unchanged.
- One run of osfact-alpine-profile.sh stopped at "the two builds differ": between an unpinned pack's two builds our own repository published lpoco-console-scale 0.62.10
  over 0.62.9 (the two trees' packages files differed in those two lines only). Run again it passed. An unpinned pack can meet this whenever a release lands under it.
- osfact-debian-profile.sh: the host needs no mmdebstrap any more (osfact unpacks a Debian of its own). The pack now stops at
  `osfact: no source gives lpoco-console-scale, lpoco-health, neard` (`debian-pack1.log.txt`): our own packages exist as .apk only, and the .deb parts on the lab are the
  kernel and the boot glue alone (research 2026-12-23-deb-parts). Not known yet: whether the Debian root packs twice equal, and everything the test reads after the pack.
