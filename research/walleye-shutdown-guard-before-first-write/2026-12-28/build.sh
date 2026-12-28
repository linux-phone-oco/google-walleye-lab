#!/bin/sh
# build.sh LINUX_CLONE OUT_DIR: lpoco_hang_shutdown.ko for the kernel of int/walleye/proven/v7.3/6, out of tree,
# with that kernel's own .config and clang 23.1.7, stripped of debug sections as the root's own modules are.
# OUT_DIR is a build folder of the caller's (about 2 GB), never walleye-build. Needs no phone.
set -eu
linux=${1:?usage: build.sh LINUX_CLONE OUT_DIR}
out=${2:?usage: build.sh LINUX_CLONE OUT_DIR}
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$out/src" "$out/o" "$out/mod"
git -C "$linux" archive int/walleye/proven/v7.3/6 | tar -x -C "$out/src"
cp "$HOME/Projects/walleye-build/debian-4/kernel/026386a16a95/kernel.config" "$out/o/.config"
make -C "$out/src" ARCH=arm64 LLVM=1 O="$out/o" olddefconfig
make -C "$out/src" ARCH=arm64 LLVM=1 O="$out/o" -j"$(nproc)" modules_prepare
cp "$here/lpoco_hang_shutdown.c" "$here/Kbuild" "$out/mod/"
# No Module.symvers without a whole kernel build: modpost only warns, and the symbols are checked against System.map.
make -C "$out/src" ARCH=arm64 LLVM=1 O="$out/o" M="$out/mod" KBUILD_MODPOST_WARN=1 modules
llvm-strip --strip-debug "$out/mod/lpoco_hang_shutdown.ko"
sha256sum "$out/mod/lpoco_hang_shutdown.ko"
