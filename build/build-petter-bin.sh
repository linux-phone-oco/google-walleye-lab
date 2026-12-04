#!/bin/sh
# The lease's watchdog petter for a ramdisk (item walleye-ram-boot-held-by-a-host-lease; decision 2026-12-04-walleye-the-lease-is-an-uptime-deadline-read-by-a-petter-that-enters-the-root):
# tools/walleye-petter built static for aarch64, so it runs in the ramdisk with no libraries and goes on running in the root it enters. The way of build-reboot-bin.sh.
#   build-petter-bin.sh OUT_DIR      writes OUT_DIR/{walleye-petter,SHA256SUMS-petter-bin}; the crate's tests run first (the rule; the hand-over in QEMU where the host has it) and stop the build when one fails
# The std library is built from the toolchain's own source (rust-src) for aarch64-unknown-linux-gnu, linked static against the cross glibc (aarch64-linux-gnu-gcc); paths are remapped, so the same source gives the same bytes.
# Needs: cargo, rust-src, aarch64-linux-gnu-gcc with its static libc. The crates come from the cargo registry (Cargo.lock pins them).
set -eu
OUT=${1:?usage: build-petter-bin.sh OUT_DIR}
HERE=$(cd "$(dirname "$0")/.." && pwd)
C=$HERE/tools/walleye-petter
command -v aarch64-linux-gnu-gcc >/dev/null || { echo "build-petter-bin: no aarch64-linux-gnu-gcc" >&2; exit 1; }
export RUSTC_BOOTSTRAP=1   # build-std is a nightly flag; the stable compiler takes it with this
cargo test --locked --quiet --manifest-path "$C/Cargo.toml" >&2
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
RUSTFLAGS="-C target-feature=+crt-static --remap-path-prefix=$HERE=/src --remap-path-prefix=$T=/target --remap-path-prefix=$HOME/.cargo=/cargo --remap-path-prefix=$(rustc --print sysroot)=/rustc" \
  cargo build --locked --release --manifest-path "$C/Cargo.toml" --target aarch64-unknown-linux-gnu -Zbuild-std=std,panic_abort --target-dir "$T/target" >&2
mkdir -p "$OUT"
cp "$T/target/aarch64-unknown-linux-gnu/release/walleye-petter" "$OUT/walleye-petter"
(cd "$OUT" && sha256sum walleye-petter | tee SHA256SUMS-petter-bin)
