# charger-online in the root of proven-4-lease, 2026-12-22

The build half of item walleye-charger-online-on-the-proven-root (decision 2026-12-20-walleye-charger-stays-built-in-the-root-carries-its-check):
parts/lab/health.toml carries tests/health/base/charger-online.sh, and the root for the newest proven image (proven-4-lease) was packed with it.

- `pack-charger.sh.txt`: the pack (osfact 0.46.0, lab-tools at osfact-v0.46.0, --with ufs --image proven-4-lease), kept on the lab as ~/Projects/walleye-build/proven-4-lease/pack-charger.sh.
- First tried pinned to step 2's packages (pack/packages): osfact stopped, apk "unable to select packages" - Alpine v3.24 serves busybox 1.37.0-r35, apk-tools/libapk 3.0.14-r0
  and mdev-conf 4.10-r2 only, not the pinned r32, 3.0.12 and 4.10-r1. So step 2's root 8b06d486 cannot be packed again with one part changed.
- Packed unpinned, twice equal: `SHA256SUMS.charger` (rootfs.img 8be70f14, root.tar.gz ba5d6f16; boot.img 9cc8c10a, proven-4-lease's own, byte for byte).
- `packages-diff.txt`: what the root holds beside the lab's part, against step 2's root: busybox (5 packages) and ssl_client r32 -> r35, apk-tools and libapk 3.0.12 -> 3.0.14,
  mdev-conf r1 -> r2, lpoco-health, lpoco-health-openrc, lpoco-console-scale, -openrc 0.60.5 -> 0.61.6.
- `root-device-checks.txt`: the root's device checks; charger-online.sh is tests/health/base/charger-online.sh byte for byte, and health.env's PIECE_FILES names it.
- `osfact-health-in-root.txt`: tests/host/osfact-health-in-root.sh on proven-4-lease's built files (unpinned, as the test always packs), pass with 3 device checks.

Not known yet: whether pmi8998-charger appears on the phone (one keeper root run of this root).
