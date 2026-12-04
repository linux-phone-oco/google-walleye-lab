# The proven-4-lease image: proven-4 held by a host lease (2026-12-04, item walleye-ram-boot-held-by-a-host-lease)

Built on the lab; no phone touched. **NEVER BOOTED: NOT KNOWN YET.** UFS is on in it, as in proven-4: it boots only through an install plan, under the author's stage go.

What it is: proven-4 (run 35) with one change, the ramdisk's petter (decision 2026-12-04-walleye-the-lease-is-an-uptime-deadline-read-by-a-petter-that-enters-the-root).

- **kernel, dtb**: proven-4's files (Image.gz 90c13323, dtb 1755e49b; tag int/walleye/proven/v7.3/4). Nothing was built.
- **petter** 6bd4cc9a: tools/walleye-petter static for arm64 (`build/build-petter-bin.sh`, two builds equal). It was never run: the lab host has no arm64 emulator. Its rule and the hand-over are proven on the host's own build in QEMU (`tools/walleye-petter/tests/handover.rs`), now on this image's own init line.
- **init**: `build/initramfs-osfact-lease/init`, the composed init with its petter subshell replaced by one line: `walleye-petter --window 180 --hard-limit 900 --lease-ahead 120 --root /mm`, followed on the same line by the old block's restart (`reboot -f`, sysrq b behind it) for a petter that ends without restarting - one that could not start, above all. Without that tail a ramdisk whose petter did not run would stay up with no deadman (the watchdog is only armed by its first open).
- **ramdisk** 956283cf (ramdisk-steps.sh.txt, ramdisk.spec): proven-4's files, the init and the petter. Control: proven-4's unpacked files and spec pack to proven-4's ramdisk again (80c1b7b6). Read back: `/init` equals the lab's file, `/bin/walleye-petter` is 6bd4cc9a, and nothing else differs from proven-4's ramdisk.
- **root**: `osfact pack now` 0.38.0, `--with ufs`, parts at tag osfact-v0.38.0, twice equal (pack.sh.txt, pack.log.txt, SHA256SUMS): boot.img 9cc8c10a, rootfs.img 9693053f, root.tar.gz 01a95242. Against proven-4's root: the composition file is word for word the same; of the packages only ours moved (lpoco-health 0.59.40 to 0.59.42, lpoco-console-scale 0.59.13 to 0.59.42). `pack/packages` (418190c8) is the pin file for a later pack.
- **the declaration**: device.toml `[install.lease]` path /run/walleye/lease, reach 90, period 30, hard_limit 900. osfact refuses a reach not past two periods and 10 s, and a plan whose waits sum past the hard limit; `procedures/steps/src/reboot_hold.rs` ties path, hard limit, reach and the root's folder to the init's line, asked of the petter's own declaration.
- **the run's plan**: install-lease.toml is the pack's install.toml with `after = "stay"` and a check that passes only once the root's uptime is 240 s or more (past the 180 s window), then prints the lease, the petter's kernel lines, rc-status, the health report, dmesg's tail (the keys: `osfact schema --kind install`). At its end osfact stops renewing; the phone falls back by itself within the reach. dry-run.txt is `osfact install now --plan ... --dry-run` (status 0, nothing run).
- **proof on the host**: `tools/walleye-proven-image --image proven-4-lease --strict` passes its 11 checks; `tools/walleye-images-complete --images-dir` passes (the image's SHA256SUMS line); the steps crate's tests pass, five of them new and seen failing (a reach of 130, a stray line in the init, the petter line moved behind PID 1's loop); the hand-over test fails when the init line's own restart is taken out. A programmer review of the first cut found the init test passed a petter line moved after PID 1's loop, with another beat and watchdog: the line is now one exact form at its place, and its restart comes before any sync.

## Why these bounds

- window 180: unchanged, so a boot with no lease ends as every composed image's does.
- lease-ahead 120, reach 90, period 30: one lost write still leaves a lease (90 > 2 x 30 + 10); a quiet host is followed by the fall back within 90 s and one beat.
- hard limit 900: the first image with a lease is held a quarter of an hour at most; the plan's declared waits sum to 480 s. A longer hold is a new init line (a new ramdisk), by choice.

## Not known yet

- That the static petter runs on the phone, opens the SoC watchdog and enters /mm; that the lease's writes land over telnet and then ssh; where the hand-over falls against the 180 s window (no write lands during it).
- What the fall back was on the roots so far (research walleye-petter-is-stranded-after-switch-root): the run that lets the lease lapse reads the boot reason.
- The run reads the health suite again, with the UFS read check and no deadline of its own in it (item walleye-ufs-sustained-read-has-a-deadline).

## Gaps met

- `[install.lease]` is one table for the device, while only this image's init reads a lease: a plan packed for proven-1..4 would carry it and their boots would still end at 180 s. osfact has no per-image lease.
- The device manifest has no key for an image's hard limit or reach beside self_reboot_window: they are read from the init's line by the lab's test.
- tests/host/osfact-install-from-android.sh demands osfact 0.18.1 and fails on any other (also on 0.31.0, the pin before this change); tests/host/osfact-debian-profile.sh stops at the pack (no mmdebstrap on the lab host). Neither is from this change.

## 2026-12-04, later: the lease is this image's (osfact 0.39.0)

lab-tools #771 (osfact 0.39.0, lpoco-lab 0.60.0; docs decision 2026-12-04-a-boot-lease-is-one-image-s-install-lease-image) closes the first gap above: device.toml's table is `[install.lease.proven-4-lease]` and a pack names its image. Packed again with osfact 0.39.0, `--image proven-4-lease`, the commons at tag osfact-v0.39.0, `--pins` the first pack's packages file, the same parts (pack-osfact-0.39.0.log.txt): boot.img 9cc8c10a, rootfs.img 9693053f, root.tar.gz 01a95242 - each equal to the 0.38.0 pack - and install.toml equal line for line but for the out folder, `[install.lease]` in it (a plan is one image's; install-lease.toml here stays as it is and osfact 0.39.0's `check --plan` reads it). The same parts packed with `--image proven-4`: a plan with no `[install.lease]`. With no `--image` osfact refuses the pack and names the image that declares a lease. The declared image's files in ~/Projects/walleye-build/proven-4-lease were not replaced.
