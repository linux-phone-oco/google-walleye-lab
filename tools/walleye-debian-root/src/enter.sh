#!/bin/sh
# enter.sh ROOT QEMU TARBALL DEB TIMER... - run by walleye-debian-root as root of a new user, mount and pid namespace:
# unpacks TARBALL into ROOT, registers QEMU for aarch64 in this namespace only (binfmt_misc is mounted here, the
# host's is not changed), and runs in-root.sh (beside this file) in the arm64 root. Nothing of the host's environment
# enters. As surya-lab's debian/enter-arm64.sh does it (lab-tools item arm64-debian-root-check-tool will share it).
set -eu
root=$1 qemu=$2 tarball=$3 deb=$4
shift 4
mkdir "$root"
tar -xpf "$tarball" -C "$root"
cp "$deb" "$root/tmp/second.deb"
cp "${0%/*}/in-root.sh" "$root/tmp/in-root.sh"
mount -t binfmt_misc binfmt_misc /proc/sys/fs/binfmt_misc
printf '%s' ':walleye-aarch64:M::\x7fELF\x02\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x02\x00\xb7\x00:\xff\xff\xff\xff\xff\xff\xff\x00\xff\xff\xff\xff\xff\xff\xff\xff\xfe\xff\xff\xff:'"$qemu"':F' >/proc/sys/fs/binfmt_misc/register
mount --bind "$root" "$root"
mount -t proc proc "$root/proc"
mount -t tmpfs tmpfs "$root/run"
# the host's /dev as surya's check binds it: a tmpfs of single bound nodes refuses writes to /dev/null here
mount --rbind /dev "$root/dev"
exec env -i HOME=/root LC_ALL=C.UTF-8 PATH=/usr/sbin:/usr/bin:/sbin:/bin chroot "$root" /bin/sh /tmp/in-root.sh /tmp/second.deb "$@"
