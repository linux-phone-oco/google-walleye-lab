# Does `fastboot boot` touch slot state on the Pixel 2? (2026-12-23)

Material of research row `fastboot-boot-slot-state` (item walleye-fastboot-boot-touches-slot-state). Nothing was run
on the phone for it: kept readings and published source only.

## Measured: the kept readings

`pairs.txt`: every run folder of `~/lab-material/walleye` that keeps both `slots-before.txt` and `slots-after.txt`
(fastboot's slot lines, read in the bootloader before the run's first command and after its way back), compared.
52 pairs; 51 the same; the one that differs is run 39 (slot-fallback-20261214-001713), which wrote and started slot a.
A rehearsal sends nothing, so it is no evidence. Counted as RAM boots are only the 22 runs that keep our own kernel's
dmesg.txt beside the pair (2026-11-24 to 2026-12-23: 19 modem-boot, 1 slpi-boot, 2 ufs); all 22 the same:

| current slot (Android, b) | the other slot (a) | pairs |
|---|---|---|
| successful, retry 0 | not successful, retry 1, bootable (a try left) | 14 |
| successful, retry 0 | not successful, retry 0, unbootable | 6 |
| successful, retry 0 | not successful, retry 0, bootable | 2 |

The 14 other real runs with a pair (rootfs-boots, rw-write, wdt0-state, fastboot-reboot-twice) are the same too, and
five of them had slot a successful; whether each sent a boot is not read here.
Earlier, in git: research/walleye-first-fastboot-boot/2026-11-17-*: 7 devlab tries, before and after equal (b current,
a unbootable and successful).

The one change after a RAM boot: 2026-11-17, try b (research/walleye-first-fastboot-boot/2026-11-17/README.md). Before:
current a, a bootable. An image that did not start was sent; after: current b, a unbootable yes, a successful still
yes, Android up on b. No write command was sent. Read only after the second of two tries, so which try did it is not
known.

## Read: Qualcomm's published ABL

Google published no source of walleye's bootloader; the nearest is Qualcomm's edk2 ABL,
https://git.codelinaro.org/clo/la/abl/tianocore/edk2 , read at branch uefi.lnx.2.0 head 07555f47 (2022) and at 6f5d094c
(2017-11-08), by a researcher, three lines read again by this session. Whether walleye's binary shares it is not
known; it differs at least in the tries (set_active and flash give 1 here, 7 in the source).

- `CmdBoot` (QcomModulePkg/Library/FastbootLib/FastbootCmds.c L2445-2513): marks the image as a boot-device image,
  clears the unbootable flag of the active slot (`ClearUnbootable ()`), then `LoadImageAndAuth`, `BootLinux`.
- `FindBootableSlot` (Library/BootLib/PartitionTableUpdate.c L1626-1647), reached from it: a successful bootable slot
  is not written; an unsuccessful one with tries left is decremented only `!IsBootDevImage ()`, so not by fastboot
  boot; an unsuccessful one with no tries left goes to `HandleActiveSlotUnbootable`.
- A sent image that fails to load or verify (Library/avb/VerifiedBoot.c, `LoadImageAndAuthVB2`, label `out:`) calls
  `HandleActiveSlotUnbootable`: sets unbootable, leaves successful (L1465), and if the other slot is successful and
  bootable makes it active and resets. This is 2026-11-17's change bit for bit.
- Nothing in ABL sets successful. `set_active` and a flash of boot_x clear successful and unbootable and give the tries.
- AOSP, https://source.android.com/docs/core/architecture/bootloader/updating : the bootloader never marks a slot
  successful; nothing on fastboot boot.

## Not measured

- A RAM boot while the current slot is unsuccessful with tries left (the state between set_active and the mark). The
  source says the try is not consumed. No read-only run can make this state: set_active is a write.
- A RAM boot while the current slot is unbootable (the source clears the flag).
