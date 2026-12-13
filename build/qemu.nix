# The QEMU that tools/walleye-enter-qemu runs an image in (qemu-system-aarch64: the lab host has only the
# x86 ones), from the lab's one nixpkgs pin:
#   nix-build --no-out-link build/qemu.nix     prints its store path; the program is bin/qemu-system-aarch64
(import ./nixpkgs-pin.nix { }).qemu
