# Walleye's root with lpoco-health 0.65.4, replayed on the host (2026-12-24, item walleye-root-says-healthy)

Made by walleye-builder on the lab host. Nothing was run on a phone. Pins on main: osfact 0.61.1, lpoco-bringup and lpoco-lab 0.65.4, image-install 0.1.0.

## The root

lpoco-health comes into walleye's root as it always did: a pinned version in the pack's packages file and its .apk among the kept package files.
- pins: the proven pack's packages with two lines moved, lpoco-health and lpoco-health-openrc 0.60.5-r0 -> 0.65.4-r0 (packages.diff); the other 70 as root 8b06d486's.
- kept files: ~/lab-material/walleye/kept-packages/fa0bd96f - 8b06d486's 72 files with those two replaced by the ones our signed repository serves
  (linux-phone-oco.github.io/lab-tools/alpine/v3.24/lab-tools/aarch64; sha256 fe052e9b and 0e736a37 in its SHA256SUMS). osfact holds each to the keys the distribution trusts.
- pack: osfact 0.61.1, lab-tools at osfact-v0.61.1, main's device.toml (the gaps of #2183), `--with ufs --image proven-4-lease`, "built twice: equal":
  rootfs.img fa0bd96f, root.tar.gz f20bcf21, boot.img 9cc8c10a (the proven one). Kept: ~/Projects/walleye-build/proven-4-lease/pack-gaps-health-0-65-4, its plans by
  image-install 0.1.0 (SHA256SUMS.gaps-health-0-65-4; install.toml b15178b8).
- against pack-gaps-kept's tree (3981a59f) only lpoco-health's own files, the apk database and usr/share/osfact/packages differ (tree-differences.txt).
- dry run of install.toml: 17 lines, run 54's steps with this root's sum (dry-run.txt).

## The replay

lpoco-health 0.65.4 built for the host from tag lpoco-health-v0.65.4, in a sandbox with this root's health.env. Its checks: run 54's lines as the phone said them, the three
storage lines left out (run-54-without-storage.sh.txt), and the package's own checks/base/10-storage.sh (equal to the tag's file) run for real, with findmnt and blockdev
absent as on the root.

| df in the sandbox | Verdict | root-has-room |
|---|---|---|
| the phone's ramdisk busybox (1.36.1, aarch64 under qemu-user; df-wrapper.sh.txt) | `healthy: 22 pass, 9 in known gaps, 11 not measured, 0 fail` | pass, "/ is 0% full" - the sandbox's own /, not the phone's |
| a df that gives no number | `healthy: 21 pass, 9 in known gaps, 12 not measured, 0 fail` | skip, "not known: df -Pk / gave no number" |

## 8b06d486 on these pins

Packed again by osfact 0.61.1 from its own declaration and kept packages (as in 2026-12-23-image-install-migration): "built twice: equal", rootfs.img 8b06d486,
root.tar.gz 6d8bec42, boot.img 9cc8c10a, packages equal (SHA256SUMS.8b06d486-on-0.61.1).

## Not known yet

What the phone says: the number root-has-room reads there; and whether the other checks 0.65.4 changed since 0.60.5 (50-wifi, 60-modem, 70-bluetooth, 80-display-input,
85-components, 87-sensors, 93-awake, 94-lab-pieces, lib.sh, a new condition 05-declaration) say on the phone what 0.60.5 said in run 54 - the replay gives them run 54's
lines, it does not run them. One keeper run from RAM of pack-gaps-health-0-65-4/install.toml.
