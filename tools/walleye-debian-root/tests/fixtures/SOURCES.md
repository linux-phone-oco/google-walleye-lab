# Where each captured file comes from

- `rootfs-head.bin`: `head -c 2048` of proven/8's rootfs.img, pack debian-root/root/482274459041 (sha256 76795754baeca8622ef6ef1c4864607f880aa2643608359f7ca3fddb01267ec1), taken 2026-12-27: the empty boot block and the ext4 superblock, label `debian`.
- `own-lease-read.txt`: the lines from `== own-lease` to `== end` of proof.txt of pack debian-root/root/11679622fff7 (debian-6, root.tar.gz sha256 3d3d7a8bac2393f6265b1646ed56232829c9f872ee26bc7c5c7053545036a390), what in-root.sh printed in its arm64 chroot on 2026-12-27.
- `shutdown-bound-read.txt`: the lines from `== shutdown-bound` to `== end` of proof.txt of pack debian-root/root/8bd721c750ec (debian-7, root.tar.gz sha256 9d3413038b290a567cb8b8b47c155f57dd8d9daba7ca1e43528863ac5244dc3c), what `99-shutdown-bound.sh` (lpoco-health 0.66.10) printed in its arm64 chroot on 2026-12-28.
- `door-bin/`: not captures. The door (`lpoco`) and the restart (`systemctl`) as the tests of `src/own_root.rs` stand them up; what the phone in those tests answers is read from the captured files the tests name (`include_str!`).
