# proven-4-lease's root with charger-online, its pins kept, 2026-12-23

The build half of item walleye-charger-online-on-the-proven-root, now as one change (decision 2026-12-23-walleye-charger-root-waits-for-its-pins;
it supersedes the unpinned pack of research charger-online-root): osfact 0.48.0 packed the root pinned to step 2's packages and from their kept files.

- `pack-charger-kept.sh.txt`: the pack, kept on the lab as ~/Projects/walleye-build/proven-4-lease/pack-charger-kept.sh (osfact 0.48.0, lab-tools at osfact-v0.48.0,
  `--with ufs --image proven-4-lease --pins pack/packages --kept ~/lab-material/walleye/kept-packages/8b06d486`), twice into two fresh folders.
- `SHA256SUMS.charger-kept`: rootfs.img 50fa1f0a, root.tar.gz 1ef88a63, twice equal; boot.img 9cc8c10a is proven-4-lease's own, byte for byte; packages 98bde683 is pack/packages itself.
- `packages-diff.txt`: empty - the 72 packages and versions are root 8b06d486's.
- `root-files-diff.txt`, `root-sums-diff.txt`: the two root.tar.gz compared, every file's mode, owner, size and sha256: one file added
  (usr/lib/lpoco-health/device/base/charger-online.sh, the lab's tests/health/base/charger-online.sh byte for byte) and one changed
  (etc/lpoco-health/health.env: `health-env-diff.txt`, PIECE_FILES names the check). bin/bbsuid (mode 4111) could not be read for its sum in either root; its mode, owner and size are equal.
- `pack-log-lines.txt`: osfact's own lines - 72 pins, 72 kept files each held to its SHA256SUMS, nothing from a repository, built twice: equal.

The plans differ from step 2's only in the root image's path and sha256 (and the boot image's path). Nothing was run on the phone.
Not known yet: whether pmi8998-charger appears on the phone (one keeper root run of this root, with its own go).
