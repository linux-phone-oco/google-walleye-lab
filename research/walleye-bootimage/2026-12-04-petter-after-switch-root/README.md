# What a process the ramdisk started sees after switch_root (2026-12-04, walleye-builder; no phone touched)

Run on the lab host in QEMU (qemu-system-x86_64, KVM, the host's kernel 7.3.4-1-cachyos) with the recorded busybox built for the
host (`~/Projects/walleye-build/busybox-x86_64`, the source of the ramdisk's arm64 one).

| File | What |
|---|---|
| `probe-init.txt` | the probe's init: a subshell started before the switch (as the composed images' petter is) prints every 2 s what it can read; the init then mounts a tmpfs root, moves /proc, /sys, /dev into it and execs `busybox switch_root` |
| `probe-console.txt` | what the probe printed: before the switch it reads /tmp/lease and /proc/uptime; after it, `cat`, `cut` and `reboot` are not found, /proc is empty (the `echo b > /proc/sysrq-trigger` made a plain file: rc 0, no restart), only ash's built-in `sleep` still works |
| `petter-*-console.txt` | tools/walleye-petter's six runs across the lab's real walleye-switch-root and walleye-handover (tools/walleye-petter/tests/handover.rs), kernel log lines |

Not known yet: the same on the phone (arm64 busybox, the qcom watchdog). What the phone's own restart at about 180 s on a composed root
was - the petter's `reboot -f`, or the watchdog's bite after the petter's subshell ended - is read at the next keeper run from the
boot reason Android reports.
