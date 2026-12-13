# UFS step 2's enter, run in QEMU (2026-12-13)

What two runs of `tools/walleye-enter-qemu` left on the lab host, no phone touched (research row
step-2-enter-in-qemu; item walleye-step-2-mount-proven-in-qemu). Both booted boot.img 9cc8c10a - its own
kernel 7.3.0-proven-4 and ramdisk - on QEMU 11.1.2's aarch64 `virt` board (`build/qemu.nix`), with rootfs.img
8b06d486 as the GPT partition `system_b` of a writable virtio disk, and sent the lines osfact 0.41.0's dry run
of `~/Projects/walleye-build/proven-4-lease/pack/install-steps.toml` (sha256 aa3fc813) names for the enter
over the ramdisk's telnet.

| Folder | The run | Verdict |
|---|---|---|
| `pass/` | the lines as osfact sends them | pass, 4 of 4 checks |
| `made-up-option/` | `,walleye-made-up` added to the overlay line's options (`--overlay-option-added`) | fail: that line ended 255, `mount: mounting overlay on /mm failed: Invalid argument`; nothing after it was sent |

Each folder: `sent.txt` (every line in the order sent: the lease, the enter's lines, and before the
hand-over the tool's own two reads - the node that carries the partition's name, and `cat /proc/mounts`), `telnet.txt` (the shell's text, telnet's own bytes and carriage
returns taken out; `walleye-enter-end N` is the tool's end word with the line's exit status), `console.txt`
(QEMU's serial console), `partition.txt` (the partition's sha256 over its range of the disk before the
machine started and after it was ended, which is when the root's init has said its first line: what the
root does later is not in it).

The tool's tests (`tools/walleye-enter-qemu/tests/judge.rs`) judge these files.
