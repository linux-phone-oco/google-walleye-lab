# The proven/1 image (2026-12-02, item walleye-proven-1-image)

Built on the lab; no phone touched. Decision 2026-12-01-bringup-on-the-composed-base (point 1) and 2026-11-29-walleye-kernel-work-in-topics-one-proven-list.

- tag: `lpoco bringup kernel assemble proven --lists $PWD/kernel/topics.toml --repo ~/Projects/linux-phone-oco/linux --records DOCS` (DOCS a docs worktree at main; the lists file needs an absolute path, rhizoid runs in the repo) merged the six entries of [lists.proven] without a conflict: `int/walleye/proven/v7.3/1`, commit 20c66a9f6063. Its tree (82f52ba8c116) equals `int/walleye/ufs-off-display-touch/v7.3/1`'s, as the item said. Not published yet: the keeper's run is first (`lpoco bringup kernel publish` when the tag is named by a passing image).
- kernel (build-kernel.sh.txt): as touch-composed, with `LOCALVERSION=-proven-1`. Release `7.3.0-proven-1-00023-g20c66a9f6063`. **The release does not end in -proven-1**: scripts/setlocalversion prints `VERSION + file + CONFIG_LOCALVERSION + $LOCALVERSION + scm_version`, the commit after it. Kept (the commit stays readable); `kernel-from-proven-list.sh` reads `*-proven-[0-9]*` and the glob matches; the host test reads `7.3.0-proven-1-`. Image.gz 879ea94f.
- **A trap found**: any later `make` in that tree without LOCALVERSION (the dtb's `make qcom/...dtb`, `modules_install`) rewrites include/config/kernel.release to `7.3.0-00023-g...`, and `modules_install` then names the folder without -proven-1 while the modules' vermagic says proven-1 - the kernel would not find them. First pass of the ramdisk had that; every step script now exports LOCALVERSION. The ramdisk holds /lib/modules/7.3.0-proven-1-00023-g20c66a9f6063 only.
- dtb 5d1d1d01 (equal to touch-composed's: same tree, same steps), ramdisk 2f037c1e (17 modules), root: `osfact pack now` 0.18.1, rootfs.img cb61c5a8 and root.tar.gz 8300aa5f - the same bytes as touch-composed's root, boot.img 77976778. A second pack agrees on all three; pack.log says `built twice: equal`. Everything in ~/Projects/walleye-build/proven-1 (SHA256SUMS, pack.sh); the image is images-proven-1/boot-proven-1.img, declared as [images.proven-1].
- proof: tests/host/proven-1-image.sh, seen failing first (no image declared), passes now; on touch-composed's folder it fails (its boot.img is not the declared sha). It reads each [lists.proven] tested_commit as an ancestor of the tag in the kernel clone.
- The nfcrd folder the ramdisk step copies (the osfact display-and-NFC ramdisk's files) was taken from touch-composed's build cache, not re-extracted.

## Not known yet

That it boots; that kernel-from-proven-list passes on the phone (its glob matches the release text here, `/proc` not read). The tag is not published.
