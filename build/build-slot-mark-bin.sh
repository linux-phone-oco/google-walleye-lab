#!/bin/sh
# The slot-mark program (tools/walleye-slot-mark) built static for aarch64, so it runs on the phone's root with no library of its own.
#   build-slot-mark-bin.sh OUT_DIR      writes OUT_DIR/{walleye-slot-mark,SHA256SUMS-slot-mark-bin}; the self-test runs first and stops the build when one fails
# The std library is built from the toolchain's own source (rust-src) for aarch64-unknown-linux-gnu, linked static against the cross glibc (aarch64-linux-gnu-gcc); paths are remapped, so the same source gives the same bytes.
# The self-test runs again against the built file, under qemu-aarch64 (QEMU_AARCH64, or build/qemu.nix by nix-build).
# Needs: cargo, rust-src, aarch64-linux-gnu-gcc with its static libc, nix or QEMU_AARCH64. The crates come from the cargo registry (Cargo.lock pins them).
set -eu
OUT=${1:?usage: build-slot-mark-bin.sh OUT_DIR}
HERE=$(cd "$(dirname "$0")/.." && pwd)
C=$HERE/tools/walleye-slot-mark
command -v aarch64-linux-gnu-gcc >/dev/null || { echo "build-slot-mark-bin: no aarch64-linux-gnu-gcc" >&2; exit 1; }
export RUSTC_BOOTSTRAP=1   # build-std is a nightly flag; the stable compiler takes it with this
cargo test --locked --quiet --manifest-path "$C/Cargo.toml" >&2
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
RUSTFLAGS="-C target-feature=+crt-static --remap-path-prefix=$HERE=/src --remap-path-prefix=$T=/target --remap-path-prefix=$HOME/.cargo=/cargo --remap-path-prefix=$(rustc --print sysroot)=/rustc" \
  cargo build --locked --release --manifest-path "$C/Cargo.toml" --target aarch64-unknown-linux-gnu -Zbuild-std=std,panic_abort --target-dir "$T/target" >&2
# the same self-test against the very bytes that go to the phone, run by the lab's emulator (build/qemu.nix)
QEMU=${QEMU_AARCH64:-$(nix-build --no-out-link "$HERE/build/qemu.nix")/bin/qemu-aarch64}
WALLEYE_SLOT_MARK_BIN="$T/target/aarch64-unknown-linux-gnu/release/walleye-slot-mark" WALLEYE_SLOT_MARK_RUNNER="$QEMU" \
  cargo test --locked --quiet --manifest-path "$C/Cargo.toml" >&2
mkdir -p "$OUT"
cp "$T/target/aarch64-unknown-linux-gnu/release/walleye-slot-mark" "$OUT/walleye-slot-mark"
(cd "$OUT" && sha256sum walleye-slot-mark | tee SHA256SUMS-slot-mark-bin)
