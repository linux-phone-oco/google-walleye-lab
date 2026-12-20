<!-- Generated from data/ by tad. Do not edit by hand. -->

# Research

<a id="google-walleye-bootloader-first-look"></a>
### google-walleye-bootloader-first-look

Date
: 2026-11-17

Brief
: Pixel 2 in fastboot, read only: unlocked, A/B both slots successful, stock A/B layout, old bootloader with no fastbootd; which Android sits on it is not known yet

Question
: What does the Pixel 2's bootloader say about the phone, and does Android still sit on it, judged from read-only variables only?

Found
: Measured with `fastboot getvar all` (nothing flashed, booted or set): product walleye, hw-revision MP1, boot-mode FASTBOOT, unlocked yes, secure yes, kernel uefi, bootloader mw8998-003.0085.00, baseband g8998-00034-2006052136, slot-count 2, current-slot a, both slots successful=yes unbootable=no retry-count 0, max-download-size 512 MiB, avb 1.0.0 with user-settable key set, battery 4344 mV. Partitions listed with a size: boot_a/b 32 MiB raw, system_a/b 2560 MiB ext4, vendor_a/b 500 MiB ext4, userdata about 53 GiB ext4. is-userspace, slot-suffixes, snapshot-update-status and the sizes of vbmeta, dtbo and modem are not offered: an old bootloader, no fastbootd.
Inference: both slots carry the flags Android's boot control leaves after a good boot, and the partition table is the stock A/B layout, so an Android has run on each slot; userdata of 53 GiB fits the 64 GB model. Which Android, whether it still boots and whether userdata holds data is not known yet - the bootloader cannot say.
Not known yet: whether `fastboot boot` accepts a kernel built by us, and what it does afterwards; every Android reference measurement (sleep current, audio levels, sensors, boot time), backlog google-walleye-lab/android-reference-walleye - it needs the author to boot slot a, enable USB debugging and say when the phone is at the home screen; the paragraph is in the material README.
Next: a first `fastboot boot` try needs a kernel from the research sessions and devlab's fastboot mode (backlog lab-tools/devlab-fastboot-mode). The IMEI the bootloader prints was left out of the kept output.

Material
: research/google-walleye/2026-11-17/


<a id="android-reference-walleye-measured"></a>
### android-reference-walleye-measured

Date
: 2026-11-17

Brief
: Android on the Pixel 2, read only: LineageOS 15 on stock vendor, 37 sensors, 12 s to system ready; sleep current and audio levels not known yet

Question
: What does Android do on the Pixel 2 as the author left it - build, sensors, battery, boot time, audio - measured read-only, with nothing installed or changed?

Found
: Measured with plain adb reads, then back to fastboot with the slot flags unchanged: LineageOS 15 (Android 15, userdebug, built 2025-12-05, patch 2025-11-01) on a stock Android 11 Pixel 2 vendor image, kernel 4.4.302, MSM8998 (8 cores), 3.7 GB RAM, 51 GB data, 1080x1920. Sensorservice lists 37 sensors (LSM6DSM, AK09915, TMx490x, BMP280, AK8789, Elmyra, camera sync). Battery learned 2709 mAh of 2805 mAh design (96.6 %), 922 cycles. Boot, from the phone's own event log: system server at 8.3 s, package manager ready 10.1 s, ams_ready 12.0 s, boot animation done 17.8 s (kernel start to there; the bootloader stage is not counted). Audio config: stereo speaker output at 48 kHz.
Not known yet: sleep current (the phone was charging on USB, Wi-Fi was on, no meter; batterystats' long-run counters contradict themselves so no figure is given), audio levels (no tone source, no microphone), boot time from power-on, thermal limits, the real partition table. Needs next: a USB power meter or the battery path to measure standby with radios as stated, and a tone source plus a lab microphone.
Lesson for the keeper: adb authorization on this phone was lost at reboot until the author tapped Allow again, and the lab's adb server had to be restarted to see it; no reboot should be planned before "Always allow" is confirmed.

Sources
: google-walleye-bootloader-first-look

Material
: research/android-reference/2026-11-17/


<a id="walleye-control-e-f-tries"></a>
### walleye-control-e-f-tries

Date
: 2026-11-17

Brief
: Control (LineageOS walleye boot.img) and our e, f all refused with Load Error on slot b: the cause is the phone's state, not our image

Question
: Does a real stock-format walleye image boot by fastboot boot where ours is refused?

Found
: No. The LineageOS 22.2 boot.img, boot-e and boot-f each got Load Error ('Failed to load/authenticate boot image') within a second of the transfer; the phone stayed in fastboot (18d1:4ee0 in all 90 polls each); slot flags unchanged. Files: research/walleye-first-fastboot-boot/2026-11-17-control-e-f. So our images are not the (only) cause; open: dtbo/vbmeta/slot a flags, all writes or the author's.


<a id="walleye-bootstrap-method-how-it-stands"></a>
### walleye-bootstrap-method-how-it-stands

Date
: 2026-11-17

Brief
: Best-known bootstrap: feedback channel first, vendor kernel as known-good, then mainline by fastboot boot; lk2nd is not for MSM8998/ABL; walleye skipped the vendor-kernel step

Question
: What is the best-known way to bootstrap an Android phone to mainline almost from zero (pmOS, Mobian/Halium, sdm845/sm8150 communities, MSM8998 siblings), and how does the walleye lane's work compare?

Found
: THE METHOD, in order (pmOS Porting/Mainlining guides, Qualcomm mainline porting, Halium early-init, MSM8998 pages): 1 unlock, keep the stock boot.img and a way back to Android; read offsets/ids from it. 2 Get a feedback channel BEFORE mainline: UART first, then simple-framebuffer, ramoops last (pmOS order); for a no-display phone the USB gadget shell is the channel. 3 Vendor kernel first as a known-good: Halium/UBports/Droidian boot the vendor kernel with their own initramfs (telnet 192.168.2.15, break= levels) - it proves image format, offsets, cmdline, gadget, and shows ids, rails, reserved memory. pmOS recommends a downstream port as the base but no MSM8998 sibling did it; they went straight to mainline. 4 Board dts from msm8998-mtp: fix model/compatible/board-id, delete CoreSight nodes, match regulators, clk_ignore_unused (still the normal first flag, Dybcio 2025). 5 Image.gz + dtb appended, mkbootimg base 0 page 4096, initramfs with debug-shell and USB gadget; fastboot boot (OnePlus 5, Mi 6, Pixel 3 XL with a stub dtbo; OnePlus 5T OxygenOS 9 cannot fastboot boot - flash instead). 6 First shell over USB peripheral (QMP + QUSB2 PHY, dr_mode peripheral); Pixel 2 XL reached exactly this, black screen. 7 Then UFS (not on Sony), display, touch, radios; upstream with b4.
LK2ND: not a route. Its device list stops at msm8996, msm8998 is '?' in targets.md, no Pixel, and it is an LK fork loaded by LK-based aboot; Pixel 2 runs a Qualcomm ABL/UEFI-derived bootloader. Pixel 3/sdm845 recipe is plain fastboot boot plus a stub dtbo, not lk2nd. U-Boot as second stage under ABL exists for sdm845 (FOSDEM 2024), not known for msm8998. Whether an LK image could run under ABL is not known yet.
WALLEYE LANE vs THE METHOD: done - stock ids and header read from the public LineageOS image, boot images a-f (17 checks), gadget initramfs proven in QEMU, minimal dts, control test, and the finding that Load Error follows the slot's successful flag (control accepted only from the first state). Gaps: (a) step 3 never done - no image has run a kernel on this phone, so cmdline, ids, rails, ramoops address, and the gadget on real hardware are unseen; (b) step 2 - no feedback channel chosen: UART needs a cable and an oem decision, ramoops address unverified, simplefb unlikely (command-mode DSC panel); (c) the order: the lane went to its own mainline image before any known-good boot. The control (LineageOS boot.img, vendor 4.4 kernel) is accepted from the first state but then left USB with no sign for 6+ min, so even a stock image gives no feedback on this phone yet.
NOT KNOWN YET: whether the vendor kernel in the control reaches a configfs gadget (LineageOS kernels normally do for adb); whether fastboot oem uart enable persists; walleye's dtbo overlay id; first-shell method on taimen (flash vs fastboot boot); sm8150 practice and the FOSDEM 2024 slides were not read. pmOS wiki now at wiki.nura.eco behind a bot wall; read as raw wikitext.

Sources
: pmos-porting-new-device,pmos-mainlining-guide,pmos-qualcomm-mainline-porting,pmos-msm8998,oneplus5-mainline-jamikettunen,pmos-mi6-sagit,lk2nd-devices,pmaports-crosshatch-153,halium-early-init,ramoops-doc,android-debug-cable-howto,dybcio-ignore-unused,kcxt-dtbo-wahoo,xda-fastboot-boot-ab-psa


<a id="walleye-first-fastboot-boot-tries"></a>
### walleye-first-fastboot-boot-tries

Date
: 2026-11-17

Brief
: First fastboot boot tries on the Pixel 2: try a stayed in fastboot, try b left it and Android came back on slot b with slot a flagged unbootable; our kernel's life is not known yet

Question
: What did the Pixel 2 do when given the builder's first boot images with fastboot boot, and what did it leave behind?

Found
: Try a (boot-a.img, taimen offsets): sent, the phone stayed in fastboot, no USB event on the host for 60 s. Try b (boot-b.img, LineageOS offsets): image accepted, "Booting" then the phone left USB at once; 20 s later it was Android's adb gadget (18d1:4ee7), Android on slot b (an older LineageOS build than slot a's), boot reason reboot,ota. Nothing of ours answered: no serial port, no RNDIS/ECM, 172.16.42.1 silent, pstore empty. Whether our kernel ran is not known yet.
The bootloader's A/B logic changed the state, with no write command from us: after try b the phone reports current-slot b and slot a unbootable = yes (first look: slot a current, unbootable no). Slot a's Android is presumably intact; restoring the flags is `set_active a`, a write that needs a recorded decision and the author's word. devlab called try b "refused", though the host log shows the phone left fastboot; it should read slot flags before and after a try and say what changed. Until the author decides about the slot flags no further try should be made.

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-17/


<a id="walleye-slot-flip-why"></a>
### walleye-slot-flip-why

Date
: 2026-11-17

Brief
: Why a failed fastboot boot flipped the Pixel 2's slots, how to restore, how to keep tries from flipping them

Question
: Why did two fastboot boot tries change the A/B state, how do we restore it, how do we keep tries from flipping it, and should tries run on slot b?

Found
: Probable, not proven: the Pixel 2's bootloader is Qualcomm-derived ABL (Google's build is not public). In Qualcomm's ABL source (CAF pie mirror, QcomModulePkg FastbootCmds.c, PartitionTableUpdate.c, avb/VerifiedBoot.c), `fastboot boot` runs LoadImageAndAuth on the active slot; when that fails, HandleActiveSlotUnbootable sets slot a's unbootable flag (leaving successful set - the odd pair we saw), makes b active because b is successful, and cold-resets before the reply (our "Status read failed"). So our kernel probably never ran, and panic=10 is not the cause. `fastboot boot` does not decrement retry-count; a kernel crash falls back to a normal boot of the stock boot partition; a slot that is successful=yes is never counted down.
set_active X (ABL source): makes the slot active at priority 3, retry 7, clears unbootable and successful; swaps the a/b partition-type GUIDs and switches the UFS boot LUN: metadata only, undone by set_active back. a stays successful=no until Android on a marks itself good. `--slot` is ignored by `boot`.
Pixel 2 reports: loops end in "Slot Unbootable: Load Error", fixed by set_active (UBports forum 5639); after 7 unsuccessful boots the bootloader switches slot (pmaports MR 3190); the Pixel 2 XL bootloader refuses a kernel unless dtbo holds overlay id 2704 (kcxt dtbo README) - the likely real cause of the failed authentication, unconfirmed for walleye.
Not known yet: the real failure point; why try a stayed in fastboot and whether it changed flags; why b shows retry 0 after the switch; whether Google's ABL matches Qualcomm's.
Ways: leave flags and try on b (no write; if b is flagged too, set_active is the way out); set_active a now (a stays successful=no, the next failed try flips again); set_active before each try (a write per try); flash a stub dtbo to the active slot (a write, no known way back: the stock dtbo cannot be read back by fastboot); image changes (os_version 0 in our header untested).

Sources
: https://github.com/tadiphone-caf/bootable_bootloader_edk2/tree/pie/QcomModulePkg, https://android.googlesource.com/platform/system/core/+/refs/heads/main/fastboot/fastboot.cpp, https://source.android.com/docs/core/ota/ab/ab_implement, https://android.googlesource.com/platform/hardware/qcom/bootctrl/+/refs/heads/main/boot_control.cpp, https://gitlab.com/postmarketOS/pmaports/-/merge_requests/3190, https://forums.ubports.com/topic/5639/no-luck-installing-on-my-pixel-2-walleye/8, https://gitlab.com/kcxt/dtbo-google-wahoo-mainline

About
: walleye-first-fastboot-boot


<a id="walleye-bootimage-header-public"></a>
### walleye-bootimage-header-public

Date
: 2026-11-17

Brief
: Public sources: walleye/taimen boot.img is header v0, base 0, page 4096; no dtb/dtbo fields in v0; os_version is set by the AOSP build, not by porthole's deviceinfo

Question
: What do LineageOS's wahoo build and porthole's mkbootimg inputs say about header version, page size, base and os_version, and does a v0 header fit walleye?

Found
: LineageOS wahoo (lineage-15.1 BoardConfig.mk): BOARD_KERNEL_BASE 0, PAGESIZE 4096, default kernel offset, tags 0x01E00000 and ramdisk 0x02000000 for walleye and muskie (0x80000/0x02500000/0x02700000 only for the kasan builds), no header-version, dtb or recovery_dtbo argument: header v0; BOARD_USES_RECOVERY_AS_BOOT and system-as-root, dtbo in its own partition. Porthole's taimen deviceinfo: header v0, base 0, kernel 0x8000, ramdisk 0x1000000, tags 0x100, pagesize 4096 'verified against the stock taimen boot.img', kernel with the dtb appended, dtbo flashed to its own partition, no os_version set. A v0 header has no dt size or recovery_dtbo field (those arrive with v1/v2), so v0 fits walleye as far as public sources say; walleye's own stock header is still not read. The two offset sets are the two publics': taimen's stock (a) and LineageOS's (b), and try a, with the stock offsets, did not leave fastboot while b did. os_version/patch level: the AOSP build writes them into every boot.img (PLATFORM_VERSION, PLATFORM_SECURITY_PATCH); no public source for walleye gives the value, so variants c and d use 8.1.0 / 2020-01 (a pick). Not known: whether ABL reads them, and whether the dtbo overlay id (backlog walleye-dtbo-overlay-id) or the signature/AVB footer decides instead; porthole flashes a stub dtbo, which we have not.

Sources
: lineageos-kernel-google-wahoo,porthole-pmaports

About
: walleye-bootimage


<a id="walleye-first-fastboot-boot-tries-on-b"></a>
### walleye-first-fastboot-boot-tries-on-b

Date
: 2026-11-17

Brief
: Second tries on slot b: boot-a accepted (Booting OKAY) but not started, boot-b refused (Load Error); slot flags did not change; our kernel still not seen

Question
: What do boot-a.img and boot-b.img do with slot b active, with devlab's before/after slot report?

Found
: With b active (a unbootable, as left): try a - fastboot "Booting OKAY [0.052s]", the phone stays in fastboot, no USB event, nothing answers. Try b - "Booting FAILED (remote: 'Failed to load/authenticate boot image: Load Error')", stays in fastboot. Slot flags before and after were identical both times (current b; a unbootable yes, successful yes; b unbootable no, successful yes; retry-counts 0), so set-active was not needed and was not used; nothing written.
The first try b (17:37, slot a active) behaved differently: the phone left USB and Android came up on b with a flagged unbootable. Same image, so what decided is not known yet (the active slot, or something that changed in between). Our kernel has not been seen to start at all. Next: the builder's variant with os_version and patch level set; a dtbo stub stays the author's decision.

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-17-on-b/

Supersedes
: walleye-first-fastboot-boot-tries


<a id="walleye-first-fastboot-boot-tries-c-d"></a>
### walleye-first-fastboot-boot-tries-c-d

Date
: 2026-11-17

Brief
: boot-c and boot-d (os_version and patch level set): both refused with Load Error, phone stays in fastboot, no USB event, flags unchanged; no image has started our kernel

Question
: Does setting os_version and patch level in the header make the bootloader start our boot image?

Found
: Try c (boot-a plus the header os word) and try d (boot-b plus it), on slot b with devlab's before/after report: both fastboot "Booting FAILED (remote: 'Failed to load/authenticate boot image: Load Error')" after the 0.368 s transfer. The phone stayed in fastboot: 18d1:4ee0 in all 90 one-second lsusb polls after each, nothing new on USB (no Linux gadget, no serial port), host kernel log empty. Slot flags identical before and after (current b, a unbootable). No write, no set-active.
So the os_version/patch level word does not make the bootloader accept our images, and it turned boot-a's silent "Booting OKAY" into a Load Error. No image has started our kernel; what the loader dislikes (header, kernel format, dtb, missing dtbo) is not known yet. Open: a dtbo stub is a write and stays the author's decision; the builder may try other header fields or a kernel with the dtb as Android expects.

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-17-c-d/


<a id="walleye-stock-ids-recorded"></a>
### walleye-stock-ids-recorded

Date
: 2026-11-17

Brief
: Walleye's stock boot.img (LineageOS 22.2 20261113): header v0, offsets as our image a, one dtb with msm-id 0x124/0x20001 and no board-id/pmic-id; ids are in the dtbo table

Question
: What do walleye's stock boot header and dtb carry (page size, offsets, cmdline, os word, qcom,msm-id/board-id/pmic-id), and is a dtbo present?

Found
: Source: LineageOS official walleye boot.img, build 20261113, https://mirrorbits.lineageos.org/full/walleye/20261113/boot.img, 33554432 bytes, sha256 48dbc55c76ee47840e645707b6bf3ac322099c06358178ad8ddf2c6a53c17468 (equals the site's published value; kept at ~/Projects/walleye-build/control/boot.img, data only, never run on the host). download.lineageos.org publishes no recovery.img for walleye; on A/B the recovery is in boot. unpack_bootimg: header v0; page size 4096; kernel load 0x8000; ramdisk 0x1000000; second size 0 and address 0; tags 0x100 (base 0: taimen/blueline offsets, the same as our image a); os_version 15.0.0, os_patch_level 2026-11 (a nonzero os word; ours are 0, or 8.1.0/2020-01 in c,d); product name empty; cmdline: androidboot.hardware=walleye androidboot.console=ttyMSM0 lpm_levels.sleep_disabled=1 user_debug=31 msm_rtb.filter=0x37 ehci-hcd.park=3 service_locator.enable=1 swiotlb=2048 firmware_class.path=/vendor/firmware loop.max_part=7 raid=noautodetect usbcore.autosuspend=7 androidboot.dtbo_idx=3. Kernel: lz4 (sha256 0256983d1002752214fde5035f78ce07e088d167bad993f3f16e1e9f78162872), Linux 4.4.302 arm64, with ONE dtb appended at byte 17613814 (376259 bytes, sha256 37dd8612cab84bd96025bd5831eac194fcf1f10bc8f8f08ea6ff72717a8f5751): model 'Qualcomm Technologies, Inc. MSM8998 v2.1', compatible qcom,msm8998-mtp / qcom,msm8998 / qcom,mtp, qcom,msm-id <0x124 0x20001>; NO qcom,board-id and NO qcom,pmic-id at the root. Ramdisk is xz (sha256 a0d50bc3063f3fd60e93c067ca9b54d16e670b6171eb498decc294d658f5dcbf). So the stock dtb is matched on msm-id alone, as ours is. The board identity is in the dtbo: dtbo.img of the same build (8388608 bytes, sha256 fb09009b7946bf33d860ee94cadfabdfcf3cf63a872314bc650d9220486bb8f6, equals the site's) holds a DT table of 13 entries, ids 0x1bc (revs 0-4 and 0x80), 0x190, 0x490, 0x590, 0x690 and more; androidboot.dtbo_idx=3 names the one merged; the overlays carry no qcom,board-id. So variant f's premise (stock board-id/pmic-id to copy) does not hold: f adds qcom,board-id <8 0> only (what qcom,mtp means), a guess, no pmic-id.

Sources
: aosp-dto-multiple,inoki-abl-dt-selection

About
: walleye-loaderror-stock-ids


<a id="walleye-control-on-slot-a-try"></a>
### walleye-control-on-slot-a-try

Date
: 2026-11-17

Brief
: Control boot.img on slot a: Load Error again; the slot state is not the cause. Phone back on b, fastboot reachable

Question
: Does the LineageOS control boot.img boot by fastboot boot with slot a active (the state of the very first tries)?

Found
: No. Per decision walleye-slot-set-active-a-once: devlab fastboot set-active now a (before: current b, a unbootable yes/successful yes/retry 0, b unbootable no/successful yes/retry 0; after: current a, a unbootable no/successful no/retry 1). devlab fastboot boot now control/boot.img (sha256 48dbc55c..., LineageOS 22.2 20261113): 'Sending boot.img OKAY', then 'Booting FAILED (remote: Failed to load/authenticate boot image: Load Error)'; still in fastboot after a minute; the try changed no flags. So the refusal is not caused by slot b being active or by a being flagged unbootable: the same stock image is refused on a too. Open causes: dtbo/vbmeta state (a write, the author's or coordinator's call), or fastboot boot on this bootloader never takes an image of this kind. Restored with set-active now b: current b, a unbootable no/successful no/retry 1, b unbootable no/successful no/retry 1 (set-active resets b's successful flag; both slots bootable, retry counts 1); fastboot reachable, nothing written.

About
: walleye-first-fastboot-boot


<a id="walleye-boot-refused-why-how-it-stands"></a>
### walleye-boot-refused-why-how-it-stands

Date
: 2026-11-17

Brief
: Load Error is not the slot flags (control refused on a too); the one accepted try came with healthy Android on a, so the next test restores that state, then cold restart, host checks, UART

Question
: Why does the Pixel 2's bootloader refuse even LineageOS's official boot.img by fastboot boot (Load Error), and what makes fastboot boot work on it?

Found
: What is: the control (LineageOS 22.2 20261113 boot.img, stock header, AVB footer, own dtb) is refused with "Failed to load/authenticate boot image: Load Error" on slot b and, per walleye-control-on-slot-a-try, on slot a too; so are our b-f. Seen to be accepted: our boot-b on the very first try (slot a active, phone entered fastboot from healthy Android): the phone left USB, Android came up on b, a flagged unbootable; and boot-a, "Booting OKAY" with nothing starting, on slot b. The same image was refused later. So the refusal is not the image's format and, after the slot-a try, not the active slot or the unbootable flag alone. The same string and A/B flip are reported for walleye since 2017 (XDA PSA); on other Qualcomm ABL phones it comes "randomly" and goes with a restart, another port or cable, set_active or a stock reflash.

Ranked causes now (each by what it predicts):
1. State left by the first tries that set_active does not undo. The one accepted try came from a phone booted into Android on a, with a successful=yes (Android marks it when boot completes). Now a is successful=no, retry 1, and b's flag was reset by our set-active (b successful no). Predicts: after Android boots on a to completion (marks it successful) and the phone is put into the bootloader from that Android, the control is accepted again. Cheapest and reversible; it is the exact first state. Not tested.
2. A bootloader that has stayed up since a failed boot (the 'restart cures it' reports). Predicts: a cold power-off and start into the bootloader, then the same try, is accepted. Not tested; also covered by 1, which reboots the phone.
3. dtbo (or vbmeta) of the active slot. The bootloader picks overlays from dtbo by id and rev and refuses if none fits (AOSP DTO; the taimen bootloader wants id 2704, kcxt). Slot b's is an older Lineage build's and a's is current, yet both refuse, so a mismatch with the new dtb is unlikely; a cause only if 1 and 2 fail. A write; stays named, with no way back for the stock dtbo (fastboot cannot read it back).
4. Host: old fastboot, USB port, cable. The transfer succeeds and the refusal comes back at "booting", so least likely; recorded with each try (fastboot --version).
5. AVB and lock state: the phone reports unlocked yes, where verification errors are warnings; not measured.

Not known yet: the bootloader's own reason. Google's ABL is not public (the CAF Qualcomm ABL only shows the shape) and fastboot has no read-only oem command that prints it. The way to see it is the serial log over the Pixel 2's Android Debug Cable (Nura wiki), which needs the author's hardware.

Vector chosen: restore the first state, since it is the only state in which an image was accepted: set-active a, boot Android on a normally to completion (a's own Android, nothing written), adb reboot bootloader, the control once; then, if still refused, cold power-off start and host checks; then UART; a write last.

Sources
: xda-fastboot-boot-ab-psa,xda-load-error-restart,kcxt-dtbo-wahoo,nura-taimen-wiki,aosp-dto-compile

About
: walleye-first-fastboot-boot


<a id="walleye-first-state-control-accepted"></a>
### walleye-first-state-control-accepted

Date
: 2026-11-17

Brief
: First state restored: control ACCEPTED by fastboot boot after Android completed on a; phone then left USB entirely (no adb/fastboot) - needs a hand power-cycle

Question
: Does restoring the first state (Android completed on slot a, adb reboot bootloader) make the bootloader accept the control boot.img?

Found
: Yes. set-active a, fastboot reboot, Android up on a (sys.boot_completed 1, slot _a). After adb reboot bootloader: current-slot a, a unbootable no/successful yes/retry 0, b unbootable no/successful no/retry 1. devlab fastboot boot now control/boot.img: left fastboot after 12 s. devlab's 'came back as Linux, USB network answering' is a false match: the 18d1:d001 gadget (Qualcomm SM7150, serial postmarketOS) on the bus is the surya phone; walleye FA81N1A00790 was on no USB, no adb, no fastboot for 6+ min. So cause 1 (state left by the first tries) is confirmed: Load Error follows the slot's successful flag, not the image. Nothing written. The lab has no power control for walleye, so it is not back in fastboot: a hand hold of power 10-30 s is needed (slot a is successful, so it boots Android on a; then adb reboot bootloader). Next: boot-b/e from the same first state; fix devlab's came-back check to match the manifest serial.

About
: walleye-first-fastboot-boot


<a id="walleye-own-images-e-b-first-state"></a>
### walleye-own-images-e-b-first-state

Date
: 2026-11-17

Brief
: e and b accepted from the first state, neither started: no USB device, flags unchanged, phone stays in fastboot

Question
: Does fastboot boot of our images e and b start from the restored first state?

Found
: Both ACCEPTED (Booting OKAY) but not started: 90 s watch by serial, phone stays in fastboot, no new USB device, no 172.16.42.1 (172.16.42.2 is surya's), slot flags unchanged; acceptance is not the cause of silence

About
: walleye-first-fastboot-boot


<a id="walleye-try-s1-s2-s3"></a>
### walleye-try-s1-s2-s3

Date
: 2026-11-17

Brief
: s1 (our gadget ramdisk), s2 (our kernel), s3 (our dtb) tried from the first state: none started; s1 and s2 fell back to stock Android on a, s3 accepted but stayed in fastboot

Question
: Which stock part, swapped for ours, makes walleye's bootloader stop starting the image?

Found
: From the first state (current-slot a, a successful, b unbootable), no writes. s1: left fastboot after 12 s, Android on slot _a kernel 4.4.302 after 75 s, no 172.16.43.1, no new USB device (only the stock adb): our gadget did NOT come up; stock vendor kernel/dtb/cmdline with our ramdisk did not start (a stock boot of slot a is what ran). s2: same shape (12 s, Android on a, 4.4.302 after 72 s). s3: 'Booting OKAY' then stayed in fastboot, no USB event. Flags unchanged each time (a successful, b unbootable). Together with s0n (no start) and s0 (stock with AVB footer, accepted earlier): every image that differs from the stock footer-carrying boot.img, even ramdisk only, fails to start; s0n shows the footer or padding alone may be enough. Next: rebuild s1 with the AVB footer (algorithm NONE, padded to 32 MiB like s0) and try it.

About
: walleye-first-fastboot-boot


<a id="walleye-try-s1-gadget-up"></a>
### walleye-try-s1-gadget-up

Date
: 2026-11-17

Brief
: s1 = vendor-gadget image (footer, 32 MiB) refused with Load Error on slot a twice; gadget-up fails; earlier s1/s2 'left fastboot' were fallbacks to stock a

Question
: Does the stock kernel with our gadget initramfs (s1, AVB footer present, size 33554432 checked) start from the first state, and does 172.16.43.1 answer?

Found
: Checked: boot-s0/s1/s2/s3 are 33554432 bytes and end in AVBf; s0n is 26472448 without. Then, current-slot a (a successful, b unbootable yes retry 1): devlab fastboot boot now boot-s1.img -> 'Failed to load/authenticate boot image: Load Error', flags unchanged; again with images/vendor-gadget.img (same bytes) while GADGET_WAIT=90 gadget-up.sh (from the builder's worktree wt-walleye-builder-lab, not yet landed in the lab) ran: same Load Error, gadget-up: fail, no USB device with our strings, 2 google devices (the phone in fastboot and surya?). The earlier s1/s2 runs this session (left fastboot after 12 s, Android on a 4.4.302) were therefore fallbacks to stock, not starts; my earlier suggestion to rebuild s1 with the footer was wrong - it has it. Earlier research showed Load Error followed the slot state; b is unbootable now and tries have been run with a active this time, so the open question is whether the state (b unbootable, active a) or the image causes it. No write.

About
: walleye-first-fastboot-boot


<a id="walleye-vendor-kernel-facts-s1-panic"></a>
### walleye-vendor-kernel-facts-s1-panic

Date
: 2026-11-17

Brief
: s1 boots the stock kernel (bootreason kernel_panic, back on a after 75 s); the vendor kernel has no ACM/ECM/RNDIS, only NCM and FunctionFS, no devtmpfs - our gadget init cannot show up on it

Question
: What did the s1 try do, and what does the running vendor kernel offer our gadget init?

Found
: Bootloader first: after the earlier Load Errors both slots ended unbootable (a: unbootable yes, retry 0) and the phone stayed in fastboot after a reboot; one metadata-only 'devlab fastboot set-active now a' cleared a (unbootable no, successful no, retry 1) and Android completed on a (successful yes again). s1 re-run from that healthy first state: left fastboot after 12 s, Android on a after 75 s, ro.boot.bootreason=kernel_panic - so the stock kernel DID start with our ramdisk and panicked, then the bootloader fell back to a. (Load Error appeared only when run from the state after several refusals.) Facts, read-only from the vendor kernel 4.4.302 (adb root, debuggable): UDC a800000.dwc3. Config: USB_CONFIGFS=y, F_FS, NCM, MASS_STORAGE, MTP, PTP, ACC, AUDIO_SRC, MIDI, HID, DIAG, GSI, CDEV, QDSS = y; ACM, SERIAL, OBEX, ECM, RNDIS, EEM are NOT set; DEVTMPFS not set; PSTORE, PSTORE_CONSOLE, PSTORE_PMSG, PSTORE_RAM, ACCESS_RAMOOPS = y. Our gadget init (ACM + RNDIS/ECM) therefore could not bring up a gadget on this kernel even if init ran; it needs NCM (host sees a cdc_ncm interface) and, with no devtmpfs, mounting devtmpfs fails - our init must mknod or use mdev. Ramoops: ramoops_region reg 0xa1100000 size 0x200000; alt_ramoops_region 0xa3800000 size 0x200000; meta region 0xaffff000 size 0x1000; params record 524288, console 262144? (from /sys/module/ramoops: mem_size 2097152, record 524288, console 131072 order as listed). The pstore is encrypted by vendor ramoops (init.ramoops.sh: ramoops -D after the user unlocks, files appear in /data/vendor_ce/0/ramoops, absent here), so the s1 panic text is NOT readable from Android; /sys/fs/pstore empty. Cmdline of the vendor boot: androidboot.hardware=walleye console=ttyMSM0 ... root=PARTUUID, androidboot.dtbo_idx=3, panel mdss_dsi_samsung_s6e3fa5_1080p_cmd, serial redacted. Next: rebuild s1's init for NCM (+ mknod, no devtmpfs), keep the panic hunt by making init print to /dev/kmsg-less console only if needed; or make our init never exit (sleep loop) to see if the panic was init exiting.

About
: walleye-first-fastboot-boot


<a id="walleye-try-s0-control-healthy-state"></a>
### walleye-try-s0-control-healthy-state

Date
: 2026-11-17

Brief
: s0 control from the healthy state (a active+successful, b unbootable): accepted, left fastboot after 12 s, phone then gone from USB - needs a hand power hold

Question
: Is the footer-carrying stock control s0 accepted from the healthy state, and what does it do?

Found
: Same state as the s1 panic try. s0: left fastboot after 12 s and then no adb, no fastboot, nothing on its USB port for 3+ min (as the earlier control-accepted try). So s0 differs from s1: the stock image runs (no fallback to Android a, no panic reboot visible) but the phone then sits off USB - a hang or the vendor kernel with no adb (control cmdline and ramdisk are stock, so Android should have come up: more likely it shut off or hung). Needs hands: hold Power 10-30 s; slot a is successful so it then boots Android on a. Nothing written. Contrast: s1 (our ramdisk) panics and falls back in 75 s, s0 does not fall back.

About
: walleye-first-fastboot-boot


<a id="walleye-vendor-gadget-v1-gzip-cause"></a>
### walleye-vendor-gadget-v1-gzip-cause

Date
: 2026-11-17

Brief
: v1 vendor-gadget panicked because the stock kernel has no RD_GZIP: only an xz ramdisk unpacks

Question
: Why did s1 / vendor-gadget.img panic the stock kernel?

Found
: IKCFG data in the control's Image.raw (offset 19381680): CONFIG_RD_GZIP not set, RD_XZ=y, DEVTMPFS not set, UNIX98_PTYS y, USB_CONFIGFS_NCM y. Our v1 ramdisk was gzip, so the kernel could not unpack it, found no /init and panicked (kernel_panic bootreason). The stock ramdisk is xz CRC32. Also fixed in v2, as it would have failed next: a tmpfs mounted over /dev hid /dev/console (exec to it ends init), ACM/ECM/RNDIS absent (NCM used), init exiting. Not run on arm64 (no qemu-aarch64 installed): checked by unpack, file, sh -n, applets present.

About
: walleye-first-fastboot-boot

Supersedes
: walleye-vendor-kernel-facts-s1-panic


<a id="walleye-try-s0n-no-footer"></a>
### walleye-try-s0n-no-footer

Date
: 2026-11-17

Brief
: s0n (stock parts, no AVB footer) from the healthy state: accepted, left fastboot after 12 s, phone then off USB - same as s0, so the footer is not what matters; needs a hand power hold

Question
: Does the stock control without its AVB footer (s0n, the shape of our own images) behave as s0?

Found
: From the healthy state (a active+successful, b unbootable, retry 1) devlab fastboot boot now boot-s0n.img (sha 46b575c7...) was accepted; left fastboot after 12 s; then no adb, no fastboot, nothing on its USB port for 3+ min - exactly as s0 (walleye-try-s0-control-healthy-state). Footer and 32 MiB padding therefore do not decide whether the stock kernel starts and goes quiet on USB; the shape of our images (a-i) is not what Load Error rested on. Remaining differences to ours are the parts (s1 ramdisk panics, s2 kernel and s3 dtb refused or fall back). Phone needs hands: hold Power 10-30 s; slot a is successful so it then boots Android on a. Nothing written; slot flags not readable until it is back in fastboot.

About
: walleye-first-fastboot-boot


<a id="walleye-gadget3-third-try"></a>
### walleye-gadget3-third-try

Date
: 2026-11-17

Brief
: vendor-gadget3, third try with the watcher alive 130 s: no USB device with our strings ever; kernel_panic, Android on a after 74 s

Question
: Does vendor-gadget3 enumerate our gadget (serial walleye-first-boot) when the watcher is kept alive for the whole window?

Found
: From the first state (a active+successful, b unbootable), fastboot boot of vendor-gadget3.img: left fastboot after 12 s, Android on a after 74 s (Pixel 2 strings at t=68 s). A 1 s watcher over 130 s (its own setsid job) listed every USB device each second: port 3-2 showed only fastboot, then Android; no device with serial walleye-first-boot or product 'Pixel 2 walleye (mainline)'. The 18d1:d001 devices seen all sit on port 3-1 with serial postmarketOS = surya, not ours. ro.boot.bootreason=kernel_panic; no pstore readable without root. So the panic comes before any gadget strings, and the 240 s timer never runs. Next: an init that only writes to /dev/kmsg, to separate ramdisk unpack from gadget bring-up.

About
: walleye-first-fastboot-boot


<a id="walleye-panic-60s-how-it-stands"></a>
### walleye-panic-60s-how-it-stands

Date
: 2026-11-17

Brief
: The 60 s panic: check the system-as-root cmdline (free, read-only) first, then the panic time, then ramoops after the author's unlock; UART is the sure route

Question
: Why does the vendor 4.4.302 kernel panic about 60 s after fastboot boot with our ramdisk, and how can the panic text be read?

Found
: WHAT IS (lab base): the vendor 4.4.302 kernel started with our swapped ramdisk (xz, so not the gzip fault) and panics before any gadget: bootreason kernel_panic, USB gone at ~12 s, Android back on a at 68-74 s; the true panic time is NOT measured (the host sees USB only, and the fallback Android boot itself takes tens of seconds, so the panic may be at ~30-60 s, not 60). Stock-kernel pstore is empty from Android (vendor ramoops -D encrypts after unlock). CAUSES, ranked by what the facts support, each with the one cheap try that tells it apart. (1) Our ramdisk is not what runs: Pixel 2 is system-as-root (A/B, recovery in boot; LineageOS flashes recovery into boot), and a system-as-root cmdline is ro root=/dev/dm-0 rootwait skip_initramfs init=/init - the kernel then ignores the boot ramdisk and runs /init from the system partition (src-android-system-as-root); a bootloader can add skip_initramfs itself (src-magisk-skip-initramfs). Then our /init never ran, which fits no gadget ever, and the later panic is Android first-stage failing on a half-set-up boot. Told apart by two READ-ONLY facts: the full /proc/cmdline and /proc/device-tree/chosen/bootargs of the running Android (skip_initramfs, root=, dm=), and the control image header cmdline (host, from the file). Needs no try. If skip_initramfs is there, gadget4 (idle init) is moot for the panic and the way is an image whose cmdline/ABL path honours our ramdisk, or the system partition route; this goes first because it is free. (2) A kernel-side failure independent of userspace: a peripheral (modem/adsp/slpi via PIL) crashing or timing out with restart level SYSTEM prints subsys-restart ... Resetting the SoC and panics (src-qcom-log-analysis); the user-mode firmware fallback waits 60 s by default (src-kernel-firmware-fallback), so a missing userspace ueventd can turn into a panic about a minute in. Told apart by gadget4 (idle init that survives): the same gap with an idle init means kernel-side; the cheaper first step is to measure the panic time (see below). (3) Our init exiting or crashing: ruled out in time by gadget3 (240 s timer, no early exit seen), and gadget4 tests it again. (4) MSM apps watchdog: pet by the kernel, not userspace, so unlikely; reads as watchdog bark/bite in the text. HOW TO READ THE PANIC TEXT, cheapest first: (a) Measure the time instead of reading the text: a 1 s USB watcher over a plain adb reboot gives T_android (USB loss to Android on USB); the panic try gives the gap; panic time = gap - T_android. This needs no write. 60 s plus ~12 s would point at the firmware fallback; ~25-45 s at an early kernel fault. (b) Previous boot text in ramoops: region 0xa1100000 2 MiB is reserved, so the panic text survives the warm reset (src-kernel-ramoops-doc) but the vendor init consumes and encrypts it into /data/vendor_ce/0/ramoops once the user unlocks; so after a panic try, boot Android on a, have the author unlock the phone once (credential is the author, not ours), and read the ramoops files as root - UNKNOWN whether the file appears for a non-user-initiated reboot: one try shows it. The phone must not be rebooted again before reading, or the next boot overwrites the buffer. (c) Our own ramdisk as reader: only if (1) is false - a second try image whose init mounts pstore and only prints to a path we can read; no channel exists, so not first. (d) UART: the Android Debug Cable (USB-C passthrough breakout + FT232 TTL, a purchase of a few euros for the author, src-pixel-uart-cable) works on walleye (src-nura-serial-pixel2); fastboot oem uart enable needs the unlocked bootloader (it is) and is a bootloader setting that persists until fastboot oem uart disable - a write with a way back; the 1.8 V line needs the board to be right. It gives the bootloader log AND the kernel console to the end of the panic, so it answers causes 1-4 at once and also the Load Error question; it is the sure route, kept second only because it costs a purchase and a hand. (e) /proc/last_kmsg: not in 4.4 Android (moved to console-ramoops, Android 6+). (f) Not now: kernel rebuild with the earlycon/pstore console to the cmdline, a dtbo write.

Sources
: src-kernel-ramoops-doc,src-kernel-firmware-fallback,src-android-system-as-root,src-magisk-skip-initramfs,src-qcom-log-analysis,src-pixel-uart-cable,src-nura-serial-pixel2,src-android-wahoo-kernel

About
: walleye-first-fastboot-boot

Supersedes
: walleye-vendor-kernel-facts-s1-panic


<a id="2026-11-17-walleye-gadget4-idle-init-returns"></a>
### 2026-11-17-walleye-gadget4-idle-init-returns

Date
: 2026-11-17

Brief
: vendor-gadget4 (idle init, no gadget): back on Android a at 156 s, bootreason reboot, not kernel_panic - the panic is in the gadget bring-up

Question
: Does the panic of gadget2/3 happen without our gadget code (idle init only)?

Found
: From the first state, fastboot boot of vendor-gadget4.img: left fastboot after 15 s, back on Android a (adb) after 156 s; ro.boot.bootreason=reboot (gadget3 gave kernel_panic at ~75 s), sys.boot_completed=1, slot a active/successful, b unbootable retry 1 as before (flags unchanged). So the vendor kernel boots and our init runs to its own reboot at ~120 s; the gadget bring-up of gadget2/3 is what panics. Our init's /dev/kmsg marker is not readable from Android.

About
: walleye-first-fastboot-boot


<a id="2026-11-17-walleye-vendor-gadget5-bisect"></a>
### 2026-11-17-walleye-vendor-gadget5-bisect

Date
: 2026-11-17

Brief
: vendor-gadget5a returns at 156 s (reboot); 5b panics at 75 s (kernel_panic): the ncm function or its config symlink panics, configfs and the gadget dir do not

Question
: Which step of the gadget bring-up panics the vendor kernel: configfs+gadget dir (5a), +ncm function and config (5b), +UDC bind/network (5c)?

Found
: From the first state (Android on a successful, b unbootable retry 1), fastboot boot of each image, nothing flashed. 5a: left fastboot 12 s, Android on a at 156 s, bootreason reboot, boot_completed 1 (init ran to its own reboot at ~120 s). 5b: left fastboot 12 s, Android on a at 75 s, bootreason kernel_panic. Stopped at the first panic, so 5c not tried. Culprit: the step 5b adds over 5a: creating the ncm function and/or the config with its symlink (f_ncm in the vendor 4.4 kernel, or configfs usb_gadget function handling). UDC bind is not the cause. Slot flags before and after each try identical: a current/successful, b unbootable retry 1; phone left in fastboot. gadget-up.sh not run: it is only for a 5c that does not panic. Next: split 5b (function dir only; ncm without config; other function type such as rndis/acm) - builder.

About
: walleye-first-fastboot-boot


<a id="walleye-ncm-panic-why-how-it-stands"></a>
### walleye-ncm-panic-why-how-it-stands

Date
: 2026-11-17

Brief
: ncm panic: our init writes dev_addr/host_addr on the ncm function while opts->net is still NULL (net is made at UDC bind); mkdir and symlink are not the cause

Question
: Why does the ncm function (or its config symlink) panic the vendor msm-4.4 kernel, and which function is safe and gives a channel?

Found
: Ranked causes. 1 (source-proven, not yet counted on the phone): the two `echo > functions/ncm.usb0/{dev_addr,host_addr}` lines in every gadget init (vendor, 3, 5b, 5c). In the wahoo 4.4 tree ncm_alloc_inst leaves opts->net NULL (the net_device is made in ncm_bind at UDC bind) and refcnt is 0 until the symlink, so the attribute store calls gether_set_dev_addr(NULL,...): NULL deref, oops, panic. After the symlink the store returns -EBUSY, so no write is ever valid here. Fits all facts: 5a (no function) and gadget4 return; 5b and gadget2/3 panic; mkdir and symlink alone do not touch net (ncm_alloc only refcnt++). 2: the UDC bind (ncm_bind -> gether_register_netdev, dwc3 endpoints) could panic in 5c; unknowable until 1 is removed (Android never uses ncm: its stack is gsi/ffs, so the vendor never exercised this path). 3: the symlink itself: no code path touches net; unlikely. Safe alternatives, with the image that tells: (a) ncm WITHOUT any attribute write (random MACs; set the device side later with ip link set usb0 address): image ncm-noattr = 5c minus the two echo lines; returns at 120 s with no panic and the host sees our strings = confirmed. (b) ffs with a tiny static aarch64 helper: more work, no gain if (a) works; the fallback. (c) gsi.rndis/rmnet: need IPA driver and firmware at early init, not a first channel. (d) mass_storage read-only image: host sees a disk, no log stream; crude fallback. (e) mtp/ptp/acc: need a userspace daemon; no. Caveat: the source is the public android11 branch of the wahoo 4.4 line; the phone runs 4.4.302, the exact build is not public, so the image is the proof.

Sources
: src-wahoo-44-f-ncm,src-wahoo-44-u-ether-configfs,src-wahoo-init-hardware-usb-rc,src-kernel-gadget-configfs-doc

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-17-ncm-panic/


<a id="2026-11-17-walleye-ncm-split-b2-panics"></a>
### 2026-11-17-walleye-ncm-split-b2-panics

Date
: 2026-11-17

Brief
: ncm split: b1 (mkdir ncm.usb0 only) returns at 156 s, reboot; b2 (+ dev_addr, host_addr writes) panics at 75 s: the prediction holds

Question
: Which step of the ncm function bring-up panics the vendor msm-4.4.302 kernel (b1..b4 from the first state, stop at the first panic)?

Found
: From the first state (Android booted on a, slot a active+successful, b unbootable retry 1) by devlab fastboot boot now: vendor-gadget5b1 left fastboot after 12 s, Android back at 156 s, ro.boot.bootreason=reboot. vendor-gadget5b2 left fastboot after 12 s, back at 75 s, bootreason kernel_panic. b2 differs from b1 only by the dev_addr and host_addr writes into functions/ncm.usb0, so creating the ncm function is safe and the attribute writes panic - as predicted (walleye-ncm-panic-why). b3, b4 not tried (stop rule). Flags unchanged afterwards; phone in fastboot on a, nothing flashed.

About
: walleye-first-fastboot-boot


<a id="walleye-ncm-noattr-n1-n2"></a>
### walleye-ncm-noattr-n1-n2

Date
: 2026-11-17

Brief
: ncm-noattr: n1 returns (156 s, reboot); n2 PANICS NOT: our gadget enumerates (1d6b:0104, our strings) after 18 s, but host cdc_ncm bind fails: no MAC string

Question
: Does the ncm gadget without any attribute write bind without a panic, and does the host get a network device?

Found
: From the first state (Android on a, adb reboot bootloader), 2026-11-17: n1 (mkdir function, config, symlink, no bind): left fastboot after 12 s, Android on a at 156 s, bootreason reboot - as predicted. n2 (+ UDC bind): left fastboot after 12 s, host saw USB 1d6b:0104 after 18 s with manufacturer linux-phone-oco, product 'Pixel 2 walleye (mainline)', serial walleye-first-boot - the FIRST time our own kernel strings reach the host; no panic at bind, Android back on a at ~2 min (bootreason reboot via the init's 120 s reboot -f). So the attribute writes were the panic cause (walleye-ncm-panic-why holds). But no network device on the host: dmesg 'cdc_ncm 3-2:1.0: failed to get mac address / bind() failure'; lsusb -v shows the CDC Ethernet descriptor iMacAddress 6 (??): string 6 is not served, so the host cannot read the MAC, usb0 on the phone is unreachable, telnetd 172.16.43.1 not reachable. In the wahoo 4.4 f_ncm.c the MAC string is the static ncm_string_defs[STRING_MAC_IDX].s set in ncm_alloc to the instance's ethaddr (filled at ncm_bind from the net device) - why it is not served is not known yet. After: back in fastboot, slot a active+successful, b unbootable retry 1, nothing flashed.

Sources
: src-wahoo-44-f-ncm

About
: walleye-first-fastboot-boot


<a id="walleye-ffs-acm-helper-how-it-stands"></a>
### walleye-ffs-acm-helper-how-it-stands

Date
: 2026-11-17

Brief
: FunctionFS cannot carry CDC functional descriptors, but cdc_acm binds one class-2 interface with 3 endpoints: the helper declares that, writes ep0 before the UDC bind, bridges to a pty shell

Question
: How can FunctionFS give the host a /dev/ttyACM0 with a shell, on the vendor 4.4.302 kernel (ACM/SERIAL/ECM/RNDIS off, F_FS on, no devtmpfs), from a tiny static aarch64 C helper?

Found
: What is: the running kernel is the stock 4.4.302 with our ramdisk (research walleye-vendor-kernel-facts-s1-panic): USB_CONFIGFS and F_FS =y, ACM/SERIAL/ECM/RNDIS not set, no devtmpfs, UDC a800000.dwc3. Android itself uses ffs.adb in configfs group g1 on this phone (src-wahoo-init-hardware-usb-rc), so F_FS is exercised by the stock stack.

Finding 1 (the trap): f_fs's descriptor parser (v4.4.302 and v7.3 alike) rejects any descriptor type outside interface, endpoint, HID, OTG, interface-association and SS-companion; CS_INTERFACE (0x24, the CDC header/call-management/ACM/union descriptors) falls to default -> -EINVAL. The queued idea of declaring the full CDC functional descriptors would make the write to ep0 fail.

Finding 2 (the way): cdc_acm's probe, with no union descriptor and a class 2 / subclass 2 / protocol 1 interface with exactly three endpoints, assumes a single combined interface and picks interrupt-in, bulk-in, bulk-out with usb_find_common_endpoints. So ONE interface (class 0x02, sub 0x02, proto 0x01) with interrupt-in (10 bytes, interval 9), bulk-out and bulk-in (512 HS/SS, 64 FS) plus SS companion descriptors is enough; the host gives /dev/ttyACM0. Line coding / control-line-state are best-effort for the host.

Design: (1) init: mount configfs; gadget with ids and strings as n2; functions/ffs.acm, configs/c.1 symlink; mkdir /dev/ffs; mount -t functionfs acm /dev/ffs (no devtmpfs: nodes by cpio; ep0 appears in the ffs mount, ep1..3 after the descriptors are written; /dev/ptmx a cpio node, mount devpts). (2) helper (C, static aarch64, clang, GPL base ffs-test.c, libc only): open /dev/ffs/ep0; write the V2 descriptors blob (flags FS|HS|SS), then the strings blob (lang 0x0409); only then write the UDC name (before that the configfs bind returns -ENODEV: f_fs desc_ready). (3) ep0 loop: on ENABLE open ep1..ep3 (names follow descriptor order) and fork a pty shell (posix_openpt, /bin/sh as session leader); on DISABLE/UNBIND close and kill; answer class SETUP events (SET_LINE_CODING 0x20, GET_LINE_CODING 0x21, SET_CONTROL_LINE_STATE 0x22) with a zero-length ack or canned 115200 8N1 so cdc_acm sees no stall; any other setup gets a stall. (4) bridge: poll pty master and ep2 (bulk-out) -> ep3 (bulk-in); ep1 opened and idle. A bulk-in write blocks until the host reads, so use a thread or timeout so a missing host never hangs the shell; log to /dev/kmsg only on state changes. (5) the mass-storage log window stays the second channel.

Failure modes and how each looks: UDC write ENODEV (descriptors not written first, or parse -EINVAL: helper reports errno on /dev/kmsg and the mass-storage window); enumerates but no ttyACM (host cdc_acm rejected: host dmesg); enumerates then drops (ep0 events unanswered: host reset); panic (as 5b, an unwritten function attribute: this design writes no function attribute, only ep0 data) - the bootloader falls back to slot a as before.

Not measured yet: whether the vendor's f_fs (Android common 4.4 plus patches) behaves like stock 4.4.302 here (read, not run); the host side of the ACM bind.

Sources
: src-linux-f-fs-c,src-linux-cdc-acm-c,src-linux-ffs-test-c,src-wahoo-init-hardware-usb-rc

About
: walleye-first-fastboot-boot


<a id="walleye-n3-try-gadget-up-host-lacks-cdc-acm"></a>
### walleye-n3-try-gadget-up-host-lacks-cdc-acm

Date
: 2026-11-17

Brief
: n3 (FunctionFS ACM helper) enumerates as 1d6b:0104 after 18 s with a class-2 interface, but the host has no cdc_acm module for its running kernel 7.3.3

Question
: Does image n3 give a ttyACM and a shell answer on the host (ffs-acm-up.sh)?

Found
: devlab fastboot boot now n3 (sha 6672eb84...): left fastboot 12 s, came back as 1d6b:0104 on 3-2 after 18 s; lsusb shows iProduct 'Pixel 2 walleye (mainline)', iSerial walleye-first-boot, bInterfaceClass 2; no panic. ffs-acm-up.sh (ACM_WAIT=30) fails: interface 3-2:1.0 has no driver. The host runs 7.3.3-1-cachyos but /lib/modules holds only 7.3.4 and 6.18 lts, so modinfo cdc_acm finds nothing; cdc_acm cannot load until the host reboots into 7.3.4 (same wait as try-massstorage's usb_storage). The init's self-reboot returned the phone to Android on a after ~4 min; adb reboot bootloader; fastboot state: a current, successful, not unbootable; b unbootable, retry 1, as before the try. Nothing flashed.

About
: walleye-first-fastboot-boot


<a id="walleye-m1-retry-enumerates-unreadable"></a>
### walleye-m1-retry-enumerates-unreadable

Date
: 2026-11-17

Brief
: m1 on host 7.3.4: enumerates 1d6b:0104, usb_storage binds /dev/sda (2 MiB LUN), but root:disk 0660 and the lab user has no disk group or sudo, so the window is unread

Question
: With the host on 7.3.4, does m1's mass-storage LUN show up and can its first text be read?

Found
: Fastboot boot of vendor-gadget-m1 (sha a3cf08d3...) from slot a good/b unbootable: left fastboot 12 s, enumerated 1d6b:0104 at 18 s, usb-storage bound without modprobe, /dev/sda size 4096 sectors. massstorage-read.sh gave skip: /dev/sda is root:disk rw-rw----, user mll in wheel only, sudo needs a password. The phone fell back by itself to Android on slot a (adb up, boot completed); adb reboot bootloader returned it to fastboot, flags unchanged (a ok/successful, b unbootable retry 1). m1 is the first walleye image of ours proven to run and reach the host; only the host read is missing.

About
: walleye-first-fastboot-boot


<a id="walleye-dtbo-overlay-merge-why-how-it-stands"></a>
### walleye-dtbo-overlay-merge-why-how-it-stands

Date
: 2026-11-17

Brief
: Our dtb has no __symbols__; the dtbo overlay (idx 3) needs 137 labels, so it cannot merge: fdtoverlay fails on ours, passes on stock. Fits s3 'Booting OKAY' then fastboot.

Question
: Does the bootloader's dtbo overlay merge need __symbols__ and the nodes the overlays patch, and is that why our dtb is never started?

Found
: What is: androidboot.dtbo_idx=3 (set by the bootloader) = dtbo.img entry 3 (id 0x1bc rev 3), 147 fragments, label-targeted, __fixups__ naming 137 labels of the base dtb (cci, tlmm, soc, mdss_mdp, pm8998_gpios...). No msm-id/board-id in the overlays; the entry is picked by id/rev, then merged into the dtb of the boot image.
Measured on the host (material: dtbo-measurements.md): fdtoverlay merges entry 3 into the stock dtb (986 symbols, all 137 present) and FAILS on ours: no /__symbols__ node. AOSP's libufdt, the reference for Android's overlay merge, treats that as an error (aosp-libufdt-overlay). Even compiled with -@, our dtb would carry about 14 of the 137 labels (mainline names), and its soc is soc@0, so the fixups would still not resolve.
Fits the bisect: s0n/s0 (stock dtb) start; s2 (our kernel, stock dtb) starts the kernel and falls back; s3 (our dtb, stock kernel) alone reaches 'Booting OKAY' then stays in fastboot - the only variant whose dtb cannot take the overlay. So the dtbo merge is the likeliest cause of s3, and one that outlives every later fix: the vendor ABL will overlay any dtb we hand it. Not known yet: what Google's ABL does on a failed merge (its source is not public; libufdt returns an error, ABL may refuse or continue) - the one cheap image tells.
Does not explain the Load Error of the control (stock dtb merges fine): that stays on research walleye-boot-refused-why-how-it-stands.
Ways: (a) give our dtb the symbols: a compatibility dtsi with stub nodes for the ~123 missing labels, built with -@ - host-testable by fdtoverlay, but adds vendor stubs the mainline kernel ignores; (b) boot the stock dtb for first light and move to ours later - the kernel then runs on the vendor dtb, wrong for mainline drivers; (c) patch the stock dtb: replace its nodes with ours - same merge-safety, much larger; (d) remove the overlay from the path: only by writing dtbo (a write, not proposed); (e) ask the bootloader to skip it: no known way (androidboot.dtbo_idx is its output, not input).
Chosen: (a), narrowed: generate the stub label set from the overlay's own __fixups__ (the 137 names, each with the path it has in the stock dtb's __symbols__), build with -@, prove with tests/host/dtbo-overlay-merges.sh on the host first, then one image on the phone.

Sources
: aosp-libufdt-overlay,aosp-dto-compile,kcxt-dtbo-wahoo

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-17/


<a id="walleye-s4-overlay-symbols-try"></a>
### walleye-s4-overlay-symbols-try

Date
: 2026-11-17

Brief
: s4 (stock kernel + our dtb with overlay symbols): left fastboot at 12 s, Android on a at 36 s, bootreason reboot: the overlay merge was the s3 cause, our dtb is now taken

Question
: Does the control image with only our dtb swapped (-@, __symbols__, 130 overlay stubs) get past the bootloader's overlay merge, unlike s3?

Found
: boot-s3o.img sha256 f61e5e8c... fastboot boot once. Before: slot a active/successful, b unbootable retry 1. Result: left fastboot after 12 s (s3 stayed in fastboot), Android a with adb after 36 s, uptime 0 min, bootreason reboot, current slot a. After: adb reboot bootloader, fastboot, flags identical (a successful, b unbootable retry 1), nothing written. So the bootloader now accepts and starts the image; the s3 hang was the overlay merge. Android on a at 36 s (vs 156 s for a panic return) suggests an early reset of the started kernel with our dtb, cause not yet read; next: bring our kernel with this dtb, or read the reset reason (pstore/last_kmsg after unlock).

About
: walleye-first-fastboot-boot


<a id="walleye-ml1-ml2-no-light"></a>
### walleye-ml1-ml2-no-light

Date
: 2026-11-17

Brief
: ml1 and ml2 from the first state: accepted, left fastboot at 12-15 s, no USB device with our strings in 150 s, Android on a at 69-72 s, bootreason reboot

Question
: Does our mainline kernel start (first light: serial walleye-first-boot, product 'Pixel 2 walleye (mainline)') from boot-ml1.img (Image.gz) and boot-ml2.img (lz4)?

Found
: Both images (sha256 41d8efc0..., 63b2977f...) booted once each from the first state (a current+successful, b unbootable, fastboot). ml1: left fastboot after 15 s, Android adb back after 72 s. ml2: left after 12 s, back after 69 s. mainline-light-up.sh watched 150 s per try: fail both, no device with our strings. Return at ~70 s with bootreason reboot (not kernel_panic), the same time as the vendor-kernel panic fallback: either the panic=5/watchdog path or the bootloader fallback; which is not told by what we can read. Slot flags unchanged after both (a current, successful=yes, b unbootable, retry 1); phone left in fastboot on a. Nothing flashed. Reading it needs ramoops (author unlock) or the UART cable, per decision walleye-panic-read-order; the watchdog node address is still the unmeasured downstream value.

About
: walleye-first-fastboot-boot


<a id="2026-11-17-walleye-m1-window-read"></a>
### 2026-11-17-walleye-m1-window-read

Date
: 2026-11-17

Brief
: m1 on host 7.3.4: the window is read: vendor kernel 4.4.302 runs our init, mass_storage bound, heartbeat grows every 5 s; lpoco-host acceptance passes

Question
: With usb_storage and the uaccess rule in place, what does the phone's first written text show?

Found
: Fastboot booted vendor-gadget-m1 (sha a3cf08d3...) from slot a (a active+successful, b unbootable retry 1): left fastboot 12 s, enumerated 1d6b:0104 after 18 s. tests/host/massstorage-read.sh (LUN_WAIT=60 LUN_WATCH=20) PASSED as the lab user, no sudo: /dev/sda read O_DIRECT, 'WALLEYE-LOG m1 beat=0..4 up=1.3..21.3s', the heartbeat grows every 5 s. Window: uname Linux 4.4.302-gddfd598aee10 (the vendor kernel, our init as pid 1); cmdline is the control's (androidboot.*, verifiedbootstate=orange, dtbo_idx=3, root=PARTUUID, lpm_levels.sleep_disabled=1); mounts rootfs/proc/sys/configfs; udc a800000.dwc3; dmesg tail shows our init steps through 'gadget bound to a800000.dwc3' and configfs-gadget high-speed config #1 CONFIGURED at 3.4 s. No panic in the mass_storage path. Phone returned by itself to Android on a, then adb reboot bootloader: fastboot, flags as before (a active+successful, b unbootable retry 1); nothing flashed. lpoco-host acceptance: pass (70-lpoco-google-walleye.rules uaccess, usb_storage loaded). Full window in the material folder.

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-17/


<a id="walleye-ml3-pstore-empty"></a>
### walleye-ml3-pstore-empty

Date
: 2026-11-17

Brief
: ml3 tried once: Android back on a at 72 s, bootreason reboot, /sys/fs/pstore empty though ramoops sits at 0xa1100000 - no console of ours survived

Question
: Does the stock Android's pstore hold our mainline kernel's console after ml3 (ramoops at the phone's own region)?

Found
: boot-ml3.img (sha256 5c257470...) booted from the first state with fastboot boot: left fastboot after 15 s, USB light never (no walleye-first-boot device), Android on slot a after 72 s, androidboot.bootreason=reboot. adb root works (Lineage-like build). Android's ramoops is at mem_address 2702180352 = 0xa1100000, size 2 MiB, record 524288, console 131072, pmsg 0 - it matches our node. /sys/fs/pstore has 0 files, no 'no valid data' line; /data/vendor_ce/0/ramoops holds only pub/priv pem. So no console record of ours: either our kernel dies before the pstore console registers, or the reset clears DDR (a bootloader/PMIC reset, not a warm one - bootreason is plain reboot, not kernel_panic/watchdog). Together with ml1/ml2 the 7.3 image has never shown a sign of life.

About
: walleye-first-fastboot-boot


<a id="walleye-ml4-built"></a>
### walleye-ml4-built

Date
: 2026-11-17

Brief
: ml4 built: ml3 with only /init changed (timing channel); kernel, dtb, header bytes equal ml3's; AVB footer verifies; rebuild is byte-identical

Question
: Is ml4 built so only the ramdisk differs from ml3?

Found
: build/build-ml4.sh unpacks ml3, builds the ramdisk from build/initramfs-mainline/init-ml4, repacks with ml3's header fields and AVB footer; 10 checks ok; rebuilt twice with the same hashes. boot-ml4.img sha256 105364591ce1f46a2a828caf1f80c851399487ab4a59bd777210a9a72e13ea84; initramfs-ml4.cpio.xz sha256 da11b5e005dbe541db83ba9c286e91bfbb44db1058df65bc6e920b12c61dfd19; in ~/Projects/walleye-build/images-ml4/ (SHA256SUMS there). Decision of the build: the init pets the watchdog once a second during its bounded sleep (up to 35 s at score 7) so the SoC watchdog (~30 s) does not cut the delay; before the sleep it is open and unpetted, so a hang there still resets by itself. Bin table: tests/host/ml4-bin-table.sh.

About
: walleye-first-fastboot-boot


<a id="2026-11-17-walleye-cdc-acm-needs-functional-descriptors"></a>
### 2026-11-17-walleye-cdc-acm-needs-functional-descriptors

Date
: 2026-11-17

Brief
: n3r enumerates, cdc_acm refuses it: 'Zero length descriptor references' (-22); cdc_acm needs at least one class-specific descriptor on the interface

Question
: Why does the host not bind cdc_acm to the FunctionFS single-interface console of n3r?

Found
: n3r tried once on slot b (set-active b, fastboot boot): the gadget came up as 1d6b:0104 'Pixel 2 walleye (mainline)' serial walleye-first-boot, one class-2 interface. Host dmesg: 'cdc_acm 3-2:1.0: Zero length descriptor references; probe failed with error -22'. In acm_probe the interface extra bytes (and the first endpoint's extra) are empty, so it returns -EINVAL before the union-descriptor fallback ('castrated device') is reached; that fallback only works when some extra descriptor exists. Fix to try: write a CDC header functional descriptor (plus call-management and ACM, no union required) after the interface descriptor in the FunctionFS descriptors. Contradicts the wording of decision walleye-ffs-acm-single-interface (no CDC functional descriptors), so it goes to the coordinator.

Sources
: src-linux-cdc-acm-c

About
: walleye-first-fastboot-boot


<a id="2026-11-17-walleye-ml4-two-tries"></a>
### 2026-11-17-walleye-ml4-two-tries

Date
: 2026-11-17

Brief
: ml4 twice: Android back at 75 s and 76 s; the bin table reads score 7, but the watchdog's own 69-75 s return cannot be told apart; pstore empty

Question
: Does boot-ml4.img's init run its checklist and reset itself at a score-dependent time?

Found
: boot-ml4.img (sha256 105364591ce1...ea84) fastboot-booted twice on slot b, nothing flashed: fastboot left after 15 s, adb back after 75 s (t0 23:42:58) and 76 s (t0 23:44:40). ml4-bin-table.sh reads 75 s and 76 s as delay 33/34 s = score 7 (all six checks held, including the UFS host device the dts was expected not to give). BUT the safety-watchdog return is not clearly separate: ml1/ml2/ml3 (no timing init) came back at 69-72 s, ml4 only 3-4 s later, inside one 5 s bin; so 75/76 s may equally be the watchdog firing (init not run or hung) - the two readings are not told apart. Android bootreason 'reboot'; /sys/fs/pstore empty and /data/vendor_ce/0/ramoops absent after both, no kernel log of ours survived. Slots after both: current b, a and b successful, not unbootable. Next to tell them apart: an ml5 whose init sleeps a score-independent long time (e.g. a fixed 20 s, and a score 0 variant), so a return near 72 s plus the sleep cannot be the watchdog; not decided here.

About
: walleye-first-fastboot-boot


<a id="walleye-ml5-built"></a>
### walleye-ml5-built

Date
: 2026-11-17

Brief
: ml5a (reboot at once) and ml5b (3 s per point, max 21 s) built: ml3 with only /init changed, hashes in SHA256SUMS

Question
: Can timing bins finish before the ~33 s dead-kernel reset?

Found
: ml5a and ml5b built from ml3 with only the ramdisk /init changed (build/build-ml5.sh; kernel, dtb and header bytes equal ml3's; AVB footer verifies; 20 checks ok; rebuild byte-identical). ml5a: mount proc/sys, kmsg marker, reboot -f at once (sysrq b fallback), no watchdog. ml5b: ml4's checklist with 3 s per point (max 21 s, under the ~33 s dead-kernel reset), watchdog petting kept. Bin table in tests/host/ml5-bin-table.sh: ml5a returns at BASE (expected ~40 s if init ran, ~70 s if the kernel never reached it); ml5b returns at BASE + 3*score. Images in ~/Projects/walleye-build/images-ml5/. sha256: boot-ml5a.img b937e8fba212c08db3343ada25fcfa6045f7ce903e4a5e44ea3c095e782b461e; boot-ml5b.img a0fe6f0bb02484c08a7eb0f74f095e59f12c03aba6b071c62caac4d1ae3d8ed8; initramfs-ml5a.cpio.xz 56d1f4ce247f903f2f23984b25d743f6acaea2182bb0d495a0ae611938af1ee6; initramfs-ml5b.cpio.xz 3357b2b63cdbf91337573359ca9010d221fcba84f3ba1f4e1d352569e2886b89.

About
: walleye-first-fastboot-boot


<a id="walleye-pk1-pk2-built"></a>
### walleye-pk1-pk2-built

Date
: 2026-11-17

Brief
: pk1/pk2 built: porthole's v7.2.2 + 262 patches kernel (taimen / walleye dtb) in ml5a's image, only the kernel blob differs; 21 checks ok, rebuild identical

Question
: Can porthole's known-good mainline kernel be put in our ml5a image (immediate-reboot init) for the phone?

Found
: Built from kernel.org v7.2.2 (sha512 checked) + the 262 numbered patches + config of porthole-dev/pmaports taimen-bringup @ 0d62af2 (every patch and the config checked against the APKBUILD sums; the series has no 0236). clang build of Image.gz (9.9 MB) and the taimen and walleye dtbs with -@. pk1 = taimen dtb; pk2 = walleye dtb (their patch 0029) plus qcom,msm-id <0x124 0x20001> added by us (their walleye file has none). Both dtbs carry the stub nodes for the vendor overlay's labels, and the stock dtbo entry 3 merges into each (fdtoverlay). Images = ml5a with only the kernel blob changed: header, command line (earlycon clk_ignore_unused ignore_loglevel panic=5 androidboot.*), ramdisk (init-ml5a) and AVB footer equal ml5a's, 32 MiB, footer verifies. The porthole cmdline words (qcom_wdt.arm_on_probe, watchdog.open_timeout, reboot=w) are NOT used, so that only kernel and dtb differ from ml5a. Hashes: Image.gz 852f82dc, pk1.dtb b6996001, pk2.dtb fe6bf56b, boot-pk1.img b35aab07, boot-pk2.img 9fab400f (full in SHA256SUMS). Expected: init ran = Android back at ~36-45 s; kernel never reached init = ~70-78 s (ml5a 75/75 s). pk1 back at ~40 s while ml5 was ~75 s would put the cause in our dts/config; pk1 and pk2 both ~75 s would put it in the phone, bootloader path or image.

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-18-pk/


<a id="walleye-pk3-ml6a-built"></a>
### walleye-pk3-ml6a-built

Date
: 2026-11-18

Brief
: pk3/ml6a built: pk1 and ml5a with only earlycon removed from the command line; 22 checks ok, rebuild identical

Question
: Can pk1 and ml5a be built without earlycon on the (possibly gated) debug UART, everything else byte-equal?

Found
: build/build-nocon.sh unpacks pk1 and ml5a, drops earlycon=msm_serial_dm,0xc1b0000 (the only earlycon/console= word; androidboot.console=ttyMSM0 is stock and stays), repacks with mkbootimg and the source's AVB footer props and salt. Checks per image: kernel blob (Image.gz+dtb), ramdisk and every header word but the command line equal the source's; the cmdline differs, has no earlycon or console=, keeps clk_ignore_unused ignore_loglevel panic=5 and all androidboot.* words; size 32 MiB as the source; AVB footer verifies. Rebuild byte-identical. Now: clk_ignore_unused ignore_loglevel panic=5 androidboot.hardware=walleye androidboot.console=ttyMSM0 androidboot.dtbo_idx=3. sha256: boot-pk3.img 7f92abee656bbf3ed3637df8c7b08a7b047db21caa70c341675bf8e631f4f523; boot-ml6a.img aceb7e7a47abcf0713f2708a8f1b6a4dfa2828acb78e7ef618922437022aa02f. Images in ~/Projects/walleye-build/images-nocon. Expected: init ran = Android back at ~36-45 s; ~70-78 s = earlycon was not the hang.

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-18-nocon/


<a id="walleye-nocon-four-returns"></a>
### walleye-nocon-four-returns

Date
: 2026-11-17

Brief
: pk3 back as Android at 63 s and 48 s, ml6a at 75 s and 75 s; slot flags unchanged; pk3 is not the no-init 75 s pattern

Question
: Without earlycon, does init run: pk3 twice, ml6a twice from the first state, return times?

Found
: Images images-nocon on slot b via devlab fastboot boot. pk3: left fastboot 12 s, Android adb back after 63 s then 48 s. ml6a: left after 15 s, Android back after 75 s and 75 s (the no-init watchdog pattern of ml5a, pk1, pk2). Flags after each: a and b successful, unbootable no, retry 0. Reading: ml6a still shows no init; pk3 returns faster than 75 s but slower and more varied than stock 36-45 s, so it is unproven that init ran - needs a log channel (ramoops/UART) to settle. No hands used; one pk3 try was lost to adb not ready (rerun).

About
: walleye-first-fastboot-boot


<a id="walleye-pk456-built"></a>
### walleye-pk456-built

Date
: 2026-11-17

Brief
: pk4/pk5/pk6 built: one swap each between porthole's kernel+dtb (pk3) and ours (ml6a), no earlycon; 31 checks ok, rebuild identical

Question
: Can porthole's kernel and ours be bisected one part at a time, all without earlycon, everything else byte-equal?

Found
: build/build-pk456.sh unpacks pk3, ml6a and ml5b and repacks with pk3's header, earlycon-free command line and AVB footer props/salt. pk4 = pk3's Image.gz + ml6a's dtb (ours, -@ with overlay stubs, init-ml5a). pk5 = ml6a's Image.gz + pk3's taimen dtb (init-ml5a). pk6 = pk3 with ml5b's ramdisk (timing init). Checks: header words, no earlycon/console=, 32 MiB size, AVB footer verifies, dtb reads and has __symbols__, each part equals the named source's and differs from the other's, three images differ. sha256: boot-pk4.img 71f199ce9bfa2bf25107a0b1991e11aeb885ac3b5674e34f6fb30d42307a656b; boot-pk5.img 6ad5ff369d0c0bc57be1dd01d2db5b675964934845def22ce1154fc95ee31327; boot-pk6.img 0c1b341e47e9624dcd0aae22bce60a94a79f9dc778e7c336e095ec30248f2c13. Images in ~/Projects/walleye-build/images-pk456. Expected: init ran (reboot at once) = Android back at about 40-65 s, no init = about 75 s; pk6 = pk3's time + 3 s per score if init ran.

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-18-pk456/


<a id="walleye-pk-bisect-returns"></a>
### walleye-pk-bisect-returns

Date
: 2026-11-17

Brief
: pk bisect: pk3 48 s, pk5 (our kernel + porthole dtb) 42/42 s = init ran; pk4 (porthole kernel + our dtb) 75/69 s = no init: our dtb is the fault

Question
: From slot b, with no earlycon, which swap of kernel/dtb between porthole's (pk3) and ours (ml6a) stops init: return times of pk3 once, pk4/pk5/pk6 twice?

Found
: Via devlab fastboot boot, slot b, no writes. Return as Android (adb): pk3 48 s; pk4 75, 69 s; pk5 42, 42 s; pk6 66, 42 s. Bootreason reboot each, /sys/fs/pstore empty after each (shell has no su, so /data/vendor_ce/0/ramoops unread). Reading: pk5 = our Image.gz with porthole's taimen dtb returns at stock speed, so init ran and our kernel is fine; pk4 = porthole kernel with our dtb gives the no-init 70-75 s pattern, so our dtb is what stops boot. pk6 (pk3 + timing init) 66 then 42 s does not show the 3 s per point; noisy, no conclusion from it. Slot flags unchanged at the end (a,b successful, retry 0), phone left in fastboot on slot b. Next: diff our dtb against porthole's taimen/walleye dtb (memory, ramoops, reserved regions, console/uart nodes) and bisect nodes.

About
: walleye-first-fastboot-boot


<a id="walleye-dtb-bisect-built"></a>
### walleye-dtb-bisect-built

Date
: 2026-11-18

Brief
: d1..d6 built: pk4 (porthole's kernel + our dtb) with one node group removed from our dtb each; 90 checks ok, rebuild identical

Question
: Which node of OUR dtb stops boot with a kernel that reaches init with porthole's dtb?

Found
: Diff of our dtb against porthole's taimen dtb (dtc -I dtb, symbols and the vendor stubs left out): ours is the smaller (4148 vs 7206 lines). Nodes only in ours: watchdog@17817000 (porthole has the same address, compatible apss-wdt-msm8998 plus kpss-wdt and timeout-sec 30), reserved-memory ramoops@a1100000 (theirs 0xb0000000, no-map) and memory@94b00000 slpi 0x700000 (theirs 0x95800000, 0xf00000), RPM regulators-0/-1 (porthole has pm8998-regulators and pmi8998-regulators), qusb2 phy c012000 and the sleep-state pinctrl nodes. Present only in porthole's: aliases, gpio-keys, sound, fingerprint, camera/panel regulators, cpu/cpr opp tables, battery, skin thermal, zap shader region. Our gpu_mem lacks compatible shared-dma-pool. build/build-dtb-bisect.sh removes with fdtput -r from our dtb in pk4's bytes: d1 watchdog; d2 ramoops; d3 slpi carve-out; d4 RPM regulators; d5 usb@a8f8800 + phy@c012000; d6 = d1+d2+d3. spmi is not a group (the dtbo overlay needs it: it would not merge). Per image: header, command line (no earlycon), ramdisk, Image.gz equal pk4's, dtb differs and is the one written, 32 MiB, AVB footer verifies, dtb reads and has __symbols__, stock dtbo entry 3 merges. 90 checks ok, rebuild identical. sha256 in SHA256SUMS: boot-d1 b446afcc, d2 c1b89833, d3 a74f9f4d, d4 9defe73d, d5 d61531c8, d6 8da77454. Expected: init ran = Android back at about 40-65 s, no init about 75 s.

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-18-dtb-bisect/


<a id="walleye-pk5l-built"></a>
### walleye-pk5l-built

Date
: 2026-11-18

Brief
: pk5l built: pk5 (our kernel + porthole's dtb) with a gadget init, ACM shell on ttyGS0 and the mass_storage window; 39 checks ok, rebuild identical

Question
: Can pk5 carry a first mainline userspace with a console and a log window, all else byte-equal?

Found
: build/build-pk5l.sh repacks pk5 with only the ramdisk changed (init-pk5l, busybox arm64 static). Checks: kernel+dtb bytes, header, no earlycon/console=, 32 MiB, AVB footer verifies, init in ramdisk equals source and has no bashisms, the busybox config has every applet it uses, our kernel config has USB_GADGET, CONFIGFS_ACM, CONFIGFS_MASS_STORAGE, DWC3 (+QCOM, DUAL_ROLE), QUSB2 phy, QCOM_WDT, CONFIGFS_FS, DEVTMPFS, PSTORE_RAM; porthole's dtb carries dwc3 peripheral high-speed with the qusb2 phy. The init binds one gadget with acm.GS0 and mass_storage.0, a respawned ash on /dev/ttyGS0, a 5 s log window, and pets the watchdog for 180 s (longer while /tmp/hold), then reboot -f. sha256: boot-pk5l.img a313a0c3fe927a4c6980cc320800baeb99b48ec3bd8f593de99394289e74469c; initramfs-pk5l.cpio.xz 9ab2f0945ccb9e288da45ee63f185934a4f2047d8dcd583facad62550c23cc5f. Host test tests/host/mainline-acm-up.sh. Not run on the phone.

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-18-pk5l/


<a id="walleye-pk5l-tried"></a>
### walleye-pk5l-tried

Date
: 2026-11-18

Brief
: pk5l booted twice from fastboot: no ACM gadget ever enumerated; the phone came back as Android (adb) after 57 s and 42 s

Question
: Does pk5l (our kernel, porthole's dtb, gadget init) bring up the ACM console and the mass_storage window?

Found
: Two tries from the first state (slot b current, a and b successful). Each: left fastboot after 15 s; ACM_WAIT 60 and 40 s: no walleye-first-boot gadget, no ttyACM, no 18d1 device but fastboot; then Android adb gadget at 57 s / 42 s (the bootloader fell back to slot b's Android, i.e. the init never held 180 s nor showed a gadget). Window not read. Slot flags unchanged after (b current, both successful, retry 0). Return to fastboot by adb reboot bootloader. Suite latest not run: no devlab password (fastboot-only phone). Next: the dtb diff/bisect (walleye-try-dtb-bisect).

About
: walleye-first-fastboot-boot


<a id="walleye-pk5l2-built"></a>
### walleye-pk5l2-built

Date
: 2026-11-18

Brief
: pk5l2 built: pk5l with only the dtb's ramoops node moved to the phone's own region 0xa1100000; 20 checks ok, rebuild identical

Question
: Can pk5l's early end be read from Android's pstore: an image that differs from pk5l only in the ramoops node?

Found
: boot-pk5l2.img (sha256 222c6196...b5fd): fdtput on porthole's dtb in the kernel blob, reg 0xa1100000/2 MiB, record 0x80000, console 0x20000, pmsg 0; same dtb size, only that node differs, no overlap, kernel config has PSTORE_CONSOLE and PSTORE_RAM; kernel, ramdisk, header, cmdline, footer are pk5l's.

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-18-pk5l2/


<a id="walleye-dtb-bisect-tried"></a>
### walleye-dtb-bisect-tried

Date
: 2026-11-18

Brief
: pk4 and d1..d6 (twice each): all 13 returned to Android at 75 s, the dead-kernel path; no group removal made init run

Question
: Which node group of our dtb stops init (d1 watchdog, d2 ramoops, d3 slpi, d4 RPM regulators, d5 usb+qusb2, d6 = d1+d2+d3)?

Found
: 13 boots from fastboot, each left fastboot after 12 s and came back as Android after 75 s (the no-init time; init would be 40-65 s). No image differed, d6 included. So none of the removed groups alone or d1+d2+d3 together is the cause. pstore not read (needs root). Slots unchanged after: b current, a and b successful. Next: diff our dtb against porthole's taimen dtb for other nodes and build d7+.

About
: walleye-first-fastboot-boot


<a id="walleye-pk5l2-tried"></a>
### walleye-pk5l2-tried

Date
: 2026-11-18

Brief
: pk5l2 booted twice from fastboot: no mainline text in pstore either time; try 1 left only the stock Android kernel's own panic (ramoops reader)

Question
: Does pk5l2 (ramoops in the phone's own region 0xa1100000) leave a mainline panic or console text in Android's pstore?

Found
: Both tries: fastboot boot, phone back as Android after 60 s and 42 s, adb root. Try 1: pstore held only the stock 4.4.302 Android kernel's boot; it itself oopsed at 17.9 s in init (persistent_ram_save_old -> __memcpy_fromio, paging fault at ffffff8009c60000, Kernel panic - not syncing: Fatal exception), rebooted, bootreason kernel_panic; no Linux version 5-9 anywhere. Try 2: pstore empty, no panic, stable 3+ min. So the mainline kernel wrote nothing Android can read at 0xa1100000: it dies before ramoops probes, or the region differs. The Android oops suggests its mapping of the old region is itself fragile (excerpt in material).

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-18-pk5l2-tried/


<a id="walleye-overlay-enables-what-result"></a>
### walleye-overlay-enables-what-result

Date
: 2026-11-18

Brief
: The walleye dtbo overlay does less on our dtb than on the working taimen dtb; the difference is node status in the base dtb, not the overlay

Question
: What does the stock dtbo overlay (entry 3) switch on in OUR dtb that it does not in porthole's taimen dtb?

Found
: fdtoverlay merges entry 3 into pk5's taimen dtb and into ours; the merged dtbs were flattened and diffed. Of the 137 labels the overlay names, 7 are real nodes in ours (mdss_dsi0, mdss_dsi1, mdss_mdp, pcie0, soc, spmi_bus, tlmm), 130 land on empty stubs the kernel ignores; the taimen dtb has all 137 real. On existing nodes the overlay changes in ours: i2c@c179000 (disabled to okay, compatible qcom,i2c-msm-v2, no mainline driver: inert), pcie and dsi properties (nodes stay disabled: inert), one display-controller property. Everything it adds under real parents (gpio_keys, serial@0c16f000, bt_wcn3990, tps61099, panel nodes, pmic nodes) it adds to the taimen dtb too: ours' added node set is a subset of pk5's (232 against 269). The overlay hypothesis is falsified; a label-neutralizing bisect would test almost nothing. What differs between the alive taimen dtb and the dead walleye dtbs (porthole's pk2 too, same kernel) is the base: the walleye dtbs leave 15 nodes disabled that taimen enables (camss, cci, dma-controller@17184000, iommu@5100000, video-codec, slim-ngd, five i2c masters, pcie and its phy, pon resin, pmic@3 led-controller) and lack ~100 nodes taimen has (fingerprint, gpio-keys, cam regulators, sound, skin thermal, i2c children, pin states). Ranked suspects: dma/iommu group, pcie, i2c, camera, removed nodes. Next: images w1..w5, wr, wa from pk5 (research walleye-taimen-walleye-built).

About
: walleye-first-fastboot-boot


<a id="walleye-taimen-walleye-built"></a>
### walleye-taimen-walleye-built

Date
: 2026-11-18

Brief
: w1..w5, wr, wa built: pk5 (alive) with the walleye dtb's differences put in group by group; 399 checks ok, rebuild identical

Question
: Which difference between the alive taimen dtb and the dead walleye dtbs stops init?

Found
: build-taimen-walleye.sh builds seven images from pk5 (our kernel + porthole's taimen dtb, init 42 s): w1 camera, w2 dma/iommu/codec/slim, w3 i2c, w4 pcie, w5 pmic key/led (each: status disabled, children removed), wr nodes only taimen has removed (dangling references left on purpose), wa all of them: node set and every status equal pk2's. Header, command line, ramdisk (reboot at once), Image.gz, AVB props are pk5's; the stock overlay still merges in all. Bisect plan: wa twice first (~42 s init ran, ~75 s dead): wa alive means the cause is a property, stop; wa dead then w1..w5 and wr twice each, the dead ones hold it, halve inside.

About
: walleye-first-fastboot-boot


<a id="walleye-wa-tried"></a>
### walleye-wa-tried

Date
: 2026-11-18

Brief
: wa (all walleye dtb differences on pk5) tried 3 times: returned at 42, 63, 63 s - not the 42 s alive, not the 75 s dead

Question
: Does wa (taimen dtb with every walleye difference) run init (~42 s) or die (~75 s)?

Found
: Three tries of boot-wa.img from fastboot on slot b, nothing flashed: back as Android after 42 s, 63 s, 63 s (devlab's measure, includes the 15 s in fastboot). Slots' flags unchanged (a and b successful, none unbootable). The plan's rule (alive ~42 means a property) is not met cleanly: one alive-looking, two between. 63 s twice may be a third path (kernel ran longer before reset) or timing noise; unresolved. w1..w5 and wr not tried yet. Note devlab phone needs the missing password file; plain adb used to return to fastboot.

About
: walleye-first-fastboot-boot


<a id="walleye-w1-w5-wr-tried"></a>
### walleye-w1-w5-wr-tried

Date
: 2026-11-18

Brief
: w1..w5 and wr twice each: all 12 returned at 42-63 s, ALIVE by the 66 s rule; no group of walleye dtb differences kills init

Question
: Which walleye dtb difference group, put into the alive taimen dtb, stops init?

Found
: Return times (s): w1 48,63; w2 42,63; w3 42,42; w4 63,42; w5 42,42; wr 42,42. Slot b, nothing flashed, flags unchanged. Rule from the coordinator: up to ~66 s alive, 69+ dead (all earlier dead images 69-78). With wa (42,63,63) also alive, every taimen-based image is alive, though pk2 (same nodes/statuses, porthole's walleye dtb) is dead: the cause is a property, not a node or group.

About
: walleye-first-fastboot-boot


<a id="walleye-property-diff"></a>
### walleye-property-diff

Date
: 2026-11-18

Brief
: wa and pk2 differ in only five property groups; memory, reserved-memory, chosen, cpus, timer and psci are identical

Question
: Which properties differ between wa (alive taimen-based dtb with the walleye node set and statuses) and pk2 (porthole's walleye dtb, dead)?

Found
: Decompiled both (dtc -I dtb -O dts -s), phandles resolved to node paths (build/dts-norm.awk): 31 changed property lines (12 in wa only, 13 in pk2 only, 6 raw renumbered). Groups: root compatible+model; battery capacity (0x35b600 vs 0x2932e0, two properties); panel@0 has no compatible in pk2 (wa lg,sw43402); qcom,protection-domain avs/audio + msm/adsp/audio_pd on seven apr services only in pk2; leftovers in nodes disabled in both (camss supplies, pcie reg/ranges/supply, resin linux,code). Nothing in /memory, reserved-memory, chosen, cpus, timer, psci. Not property-level: phandle numbering, node order, dtb size (wa 132369 B, pk2 128809 B) - if the all-groups image wpa lives, the cause is there, not in a property.

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-18-property-diff/


<a id="walleye-property-bisect-built"></a>
### walleye-property-bisect-built

Date
: 2026-11-18

Brief
: wp1..wp5 and wpa built: wa with one group of pk2's property differences each; 68 checks ok, rebuild identical

Question
: Images for the property-level bisect between wa (alive) and pk2 (dead)

Found
: build/build-property-bisect.sh: six boot images, all of wa's header, command line, ramdisk, Image.gz and AVB footer, only the dtb changed by fdtput; each image changes exactly its group's property lines (checked on the normalized diff); wpa equals pk2's properties; the stock dtbo overlay merges in all; hashes in the material folder. Plan for the phone: wpa twice first (alive <=66 s means the cause is not a property: stop, look at phandle order/size); dead: wp1..wp5 twice each, the dead ones hold it, halve inside. Expected: wp4 and wp3 likeliest.

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-18-property-diff/


<a id="walleye-wpa-tried"></a>
### walleye-wpa-tried

Date
: 2026-11-18

Brief
: wpa (taimen dtb + all property groups) booted twice from fastboot: back as Android at 60 s and 60 s, the alive class

Question
: Does adding all walleye property groups to the taimen dtb (wpa) make the boot die (>=69 s) or stay alive (<=66 s)?

Found
: wpa returned at 60 s both times (alive class, <=66 s). So no property group causes the dead boot; wp1..wp5 were not tried, being unneeded. Remaining suspects: phandle order or dtb size. Nothing flashed; slot b current, a and b successful, phone in fastboot.

About
: walleye-first-fastboot-boot


<a id="walleye-pk5g-built"></a>
### walleye-pk5g-built

Date
: 2026-11-18

Brief
: g1..g3 built: pk5 (alive) with one gadget step per ramdisk (dir+strings; +mass_storage; +UDC bind), each holds 60 s; 58 checks ok, rebuild identical

Question
: Can the mainline gadget be staged on the alive base so each image adds one step and alive and dead are 30+ s apart?

Found
: g1, g2, g3 are pk5's kernel, dtb, cmdline, header and size byte for byte; only the ramdisk differs, and the three ramdisks differ in /stage alone (one init, init-pk5g). Each pets the watchdog every second, holds 60 s, then reboot -f. No ACM, no shell loop. 58 checks ok (kernel config has the gadget, configfs, dwc3, qusb2, wdt options; AVB footer verifies), rebuild byte-identical. Not run on the phone.

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-18-pk5g/


<a id="walleye-pstore-warm-reset-how-it-stands"></a>
### walleye-pstore-warm-reset-how-it-stands

Date
: 2026-11-18

Brief
: Empty pstore after mainline tries is not yet evidence of a cold reset: no try showed a kernel alive; and mainline never asks the PMIC for a warm reset the way the vendor kernel does

Question
: Why does our mainline kernel's console never survive in pstore, and how does an MSM8998 kernel ask for a warm reset so ramoops at 0xa1100000 keeps its text?

Found
: READ FROM SOURCE. (1) Vendor wahoo 4.4 msm_restart_prepare: the PMIC reset type is set explicitly before every restart; WARM only if download mode is on (in_panic turns it on) or the reboot command is non-empty ('reboot recovery'); a plain reboot is a PMIC HARD reset ('unless memory contents must be maintained'). It then de-asserts PS_HOLD through TZ. So on the phone, only panics and 'reboot <arg>' keep DDR; this is why stock Android's console-ramoops survives a panic but not a plain reboot. (2) Mainline: reboot=w sets REBOOT_WARM, but psci_sys_reset uses SYSTEM_RESET2 only if PSCI is 1.1+; otherwise plain SYSTEM_RESET (notifier priority 129, before qcom-wdt's 128, so the watchdog restart is never reached). The pm8998-pon driver only registers reboot-mode (soft spare reason) and never programs the PS_HOLD warm/hard reset type. Nothing in mainline does what msm_restart_prepare does; panic=5 and sysrq c therefore end in the same plain reset, whatever the PMIC default is (set by SBL/XBL: not known yet). (3) The lab's tries (ml1-ml5, pk*) never showed a kernel alive (no USB, no earlycon on the host), so an empty pstore says nothing yet about warm or cold: ramoops registers at postcore, so a kernel that dies earlier, or never starts, leaves nothing. RANKED CAUSES: (A) no kernel code ran far enough to write (most likely for ml*; test: any sign of life first, e.g. the m1 mass-storage log); (B) plain reset = PMIC hard reset, DDR lost (certain to matter once A is cleared; mainline sets no reset type); (C) the reader: stock 4.4 ramoops layout/ECC/zone count differs from the 7.x writer's, or Android init consumes the files (read with adb root right after boot; compare the 4.4 and 7.x zone maths before trusting an empty read; the clean control is the SAME kernel reading its own region after a warm reset); (D) bootloader zeroes the region on a path other than a warm reset (not shown by anything; Pixel stock Android relies on survival after panic, so XBL/ABL keep DDR on the warm path). NOT TESTED: all of it; nothing here ran on the phone. CHEAP IMAGE CHANGES, each one image, expected pstore: (T1) init marker to /dev/kmsg, 20 s wait, 'echo c > /proc/sysrq-trigger' with panic=5: console/dmesg-ramoops present only if the reset kept DDR; expected ABSENT (cause B). (T2) same, cmdline reboot=w added: expected the same, because PSCI on MSM8998 TZ is 1.0 as far as known (dmesg 'PSCIv' line to confirm) so no RESET2. (T3) init opens /dev/watchdog (kpss-wdt, already in the dts) with a short timeout and never pets it: a bite is a SoC watchdog reset which the vendor treats as a dump-capable warm path; expected console-ramoops PRESENT; this is the one image change with real hope and needs no kernel patch. (T4) kernel patch: a reboot notifier writing the PON PS_HOLD reset-type register to WARM (SPMI regmap of the pm8998 pon node; register and values to be read from the vendor qpnp-power-on source and header before writing) and arming it in the notifier; a patch worth sending upstream if T3 does not hold. READ-BACK WITHOUT PSTORE: after any return the PMIC's own record (PON_ON_REASON 0x40 = warm sequence, PON_WARM_RESET_REASON) tells which reset ran; stock Android exposes it in bootreason and in /sys/class/power_supply or qpnp pon sysfs; the live mass-storage log of init-pk5l (rewritten every 5 s) already gives the console without any pstore once a kernel is alive.

Sources
: src-wahoo-msm-poweroff,src-linux-psci-sys-reset,src-linux-qcom-pon,src-qcom-pon-reset-status,src-linux-qcom-wdt,src-openwrt-ramoops-warm,src-kernel-ramoops-doc

About
: walleye-first-fastboot-boot


<a id="walleye-pk5-stages-tried"></a>
### walleye-pk5-stages-tried

Date
: 2026-11-18

Brief
: g1, g2, g3 (pk5 + gadget steps) twice each: all back as Android; g1 42-43 s, g2 138 s, g3 42-48 s; no 1d6b gadget enumerated in 100 s, even by g3; pstore empty

Question
: Which gadget step on pk5 (dir+strings; +mass_storage; +UDC bind) first kills init, and does g3 enumerate?

Found
: Each of g1,g2,g3 booted twice from fastboot (slot b, nothing flashed), lsusb polled each second for 100 s, pstore read after each via adb root. Left fastboot at 15 s every time. Back as Android: g1 43 s,42 s; g2 138 s,138 s; g3 48 s,42 s. USB showed only fastboot then Android's 18d1:4ee7: no 1d6b device ever, so g3 (UDC bind) did not enumerate as the item expected (~25 s). pstore empty in the tries read (g1 try 1 not read). g2 returns at 138 s, outside the 42-63 alive and 75 dead classes. Battery 4377 mV read after the tries (the battery rule landed during the run).

About
: walleye-first-fastboot-boot


<a id="walleye-t1-built"></a>
### walleye-t1-built

Date
: 2026-11-18

Brief
: T1 built: pk5 with ramoops at 0xa1100000 and an init that marks /dev/kmsg, waits 20 s, sysrq c (panic=5); checks ok, rebuild identical

Question
: Can the sysrq-c try be one image that differs from pk5 only in the ramoops node and the ramdisk?

Found
: boot-t1.img sha256 435ec18473e74a95cfcb64ef6e9990400e1b073500373e60ca7bfe684d0f078d (initramfs-t1.cpio.xz f75c8c02...7720): pk5's Image.gz, header and size; only the ramoops node differs in the dtb (reg 0xa1100000/2 MiB, console 0x20000, same size, no overlap); command line has panic=5, no earlycon/console=; config has MAGIC_SYSRQ, PSTORE_CONSOLE, PSTORE_RAM, QCOM_WDT; AVB footer verifies; checks ok, rebuild identical; the init and reader share one marker (checked). Reader tests/host/pstore-t1-read.sh exits 2 (not measured) without a rooted adb, so an unrooted read is not taken for cause B. Reviewed by the programmer subagent (5 findings fixed). Not run on the phone.

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-18-t1/


<a id="walleye-g1-tried"></a>
### walleye-g1-tried

Date
: 2026-11-18

Brief
: g1 twice from the first state (slot b, a and b successful): back as Android at ~108 s and 64 s; no 1d6b:0104 and no pstore either time

Question
: Does pk5g's first stage (gadget dir+strings) keep init alive and show a USB gadget?

Found
: Start state read first: fastboot, current slot b, both slots successful, none unbootable; the earlier keeper left no record but the state was clean. g1 try 1: left USB at ~15 s, back as adb at ~108 s (alive class), pstore empty, bootreason reboot. g1 try 2: left at 14 s, back at 64 s (neither 108 alive nor 75 dead). Neither showed a 1d6b:0104 device. Slot flags unchanged.

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-18-pk5g-tried/


<a id="walleye-g2-try1"></a>
### walleye-g2-try1

Date
: 2026-11-18

Brief
: g2 (+mass_storage) try 1 from the first state: left USB at 15 s, back as Android at 138 s; no 1d6b:0104 seen

Question
: Does pk5g's second stage show a USB gadget?

Found
: g2 try 1: fastboot boot accepted, left USB at 15 s, no 1d6b:0104 in the per-second lsusb log (g2-try1-usb.log), back as adb at 138 s: later than the 108 s alive and 75 s dead classes. Slot flags unchanged (b current, a and b successful). Second g2 try and g3 still to run.

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-18-pk5g-tried/


<a id="walleye-t3-built"></a>
### walleye-t3-built

Date
: 2026-11-18

Brief
: T3 built: pk5 with ramoops at 0xa1100000 and an init that opens the kpss-wdt with a 10 s timeout, pets once, never again; checks ok, rebuild identical

Question
: Can the unpetted-watchdog bite try be one image that differs from T1 only in the init?

Found
: boot-t3.img sha256 9ccc6e2787f8a7bcc7ba9cf54ce0ab3423dd18bfc9061ea49fff636a9ff88993 (initramfs-t3.cpio.xz 991cc9cd75c4a395...): same kernel, header, size and dtb edit as T1; the init writes marker walleye-t3-marker-5c1e to /dev/kmsg, then runs busybox 'watchdog -T 10 -t 3600 -F /dev/watchdog' (one ping, timeout 10 s, next ping an hour away), logs ticks for 45 s, and has no sysrq c, so a return before 45 s can only be the bite. pk5's dtb already carries watchdog@17817000 (apss-wdt-msm8998, kpss-wdt, timeout-sec 30), so the node needs no measuring to be tried: the try itself measures it (no node response = no bite = return at the 45 s reboot -f). 43 checks ok (ramoops node, no overlap, dtb differs only there, wdt node present, panic=5, config has QCOM_WDT and PSTORE_RAM, busybox has the watchdog applet, AVB footer verifies), rebuild identical. Reader tests/host/pstore-t3-read.sh passes only with the marker, a last tick under 15 and no no-bite line (a marker without a bite fails); exits 2 (not measured) without a rooted adb. Not run on the phone.

Sources
: src-linux-qcom-wdt

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-18-t3/


<a id="walleye-t3-tried"></a>
### walleye-t3-tried

Date
: 2026-11-18

Brief
: T3 (pk5 + ramoops 0xa1100000 + unpetted kpss-wdt, bite at ~10 s) tried once: back as Android at 42 s (alive class), pstore holds no T3 marker

Question
: Does a hardware watchdog bite leave our console in ramoops?

Found
: boot-t3.img (sha 9ccc6e27...) from fastboot on slot b; left fastboot 15 s, adb back at 42 s, same as other alive-class images; pstore-t3-read: fail, 0 console-ramoops in /sys/fs/pstore and vendor_ce, bootreason reboot. Dtb carries watchdog@17817000 and QCOM_WDT=y. Not separated: bite never happened vs bite without surviving ramoops vs init never ran; no UART/serial console.

About
: walleye-first-fastboot-boot


<a id="walleye-vf1-built"></a>
### walleye-vf1-built

Date
: 2026-11-18

Brief
: vf1 built: the control's kernel with an init that dumps the running hardware's facts into an 8 MiB read-only window; 23 checks ok, rebuild identical, reader selftest 9 ok

Question
: Can the vendor kernel be made to hand the running hardware's facts to the host through the m1 window?

Found
: boot-vf1.img (sha256 af1ca884...fffe in images-vf1/SHA256SUMS-vf1): header, kernel, footer as m1's; ramdisk init-vf1 mounts proc/sys/configfs/debugfs, binds m1's mass_storage gadget with an 8 MiB LUN, and every 10 s for 90 s rebuilds a gzipped tar (device tree per property, clk/regulator/pinctrl/gpio/usb/dwc3 debugfs, interrupts, iomem, ioports, udc, dmesg) written as 64-byte header then body, then reboot -f. Redaction in the init (no mac-address/bdaddr/serial-number/imei properties, no raw fdt, no /sys/class/net, serialno/IMEI/MAC blanked) and again in the host reader, which deletes a dump that fails. Programmer review found 1 build-failing check, the raw fdt leak, a 64-byte O_DIRECT read, a leftover raw copy and an over-broad name filter; all fixed. Not yet run on the phone.

About
: walleye-first-fastboot-boot


<a id="walleye-vf1-tried-twice"></a>
### walleye-vf1-tried-twice

Date
: 2026-11-18

Brief
: vf1 twice from the first state (slot b): gadget 1d6b:0104 up at 18 s, LUN /dev/sda readable, header never WALLEYE-VF1; no facts read

Question
: Does vf1 write the vendor-facts blob into its mass_storage window, readable on the host?

Found
: Host now on 7.3.4 with usb_storage, so the earlier module block is gone. Two tries (battery 4378 mV, slots a and b successful, boot from fastboot on b, nothing flashed): left fastboot at 12 s, enumerated 1d6b:0104 with our strings at 18 s, /dev/sda read by the reader, but the 64-byte header was empty (not WALLEYE-VF1) over 12 reads in try 1 and the full LUN_WAIT=60 VF_TRIES=60 run in try 2. Phone then left USB and came back as Android on b, flags unchanged, fastboot reachable. Not told apart: init never wrote a blob (dump step failing), host read of the LUN cached or empty, or the vendor kernel dying before the first round. Next, by the coordinator: read the vf1 init's dump step for what it writes before the first round, or add a marker round written at once; a UART remains the sure witness.

About
: walleye-first-fastboot-boot


<a id="walleye-vf2-built"></a>
### walleye-vf2-built

Date
: 2026-11-18

Brief
: vf2 built: vf1's dump with the marker at once, a 2 s beat, and a status line per step in a 64 KiB text region; 29 checks ok, rebuild identical, selftest 25 ok, reviewed

Question
: How can the window tell an empty header from a dead init?

Found
: boot-vf2.img = the control's kernel with init-vf2: the window file and the WALLEYE-VF2 BEAT marker are written before any mount and before the gadget; a beat repaints every 2 s under flock; every step goes through stp (start line before, rc=X and stderr after; a step with failed grabs gets a non-zero rc); applet list written at start; blob at offset 65536 with its own magic. The reader prints the step lines first, retries while the beat lives, and says ALIVE or DEAD/hung. sha256 boot-vf2.img 75723a23acf85e18... (full in images-vf2/SHA256SUMS-vf2 on the lab). Programmer review found 5 issues (stale overwrite between painters, marker order, rc=0 on failed grabs, reader retries, selftest beat); all fixed. Not tried on the phone.

About
: walleye-first-fastboot-boot


<a id="walleye-vf2-tried-twice"></a>
### walleye-vf2-tried-twice

Date
: 2026-11-18

Brief
: vf2 twice from the first state (slot b): init ALIVE (beat ticking 2 s, steps 0-4 ended rc=0, applets ok, step 5 g-idVendor reached by 43 s); blob not read, reader unreliable

Question
: Does the vf2 init run, and how far does it get?

Found
: Try 1: gadget 1d6b:0104 at 18 s, reader found no marker/empty text on its re-reads (phone gone from USB before any manual read). Try 2: polling the LUN every 2 s from 15 s showed WALLEYE-VF2 BEAT=2..22 (UP 3.4..43.5 s), 'start 0 init (kernel 4.4.302-...)', 21 applets ok, steps mount-sysfs/configfs/debugfs/g-mkdir rc=0, 'start 5 g-idVendor' at 43 s; my capture cut at 600 bytes so later steps and any blob header unseen; then the phone left USB. Back as Android on b both tries, left in fastboot, slots a and b successful. So the earlier empty header meant the first dump round had not been written yet, not a dead init. The init runs the VENDOR kernel 4.4.302 inside (the instrument). Reader: reads of the 64 KiB text region came back empty at times (O_DIRECT while the init rewrites every 2 s?); a plain dd poll worked.

About
: walleye-first-fastboot-boot


<a id="walleye-vf3-built"></a>
### walleye-vf3-built

Date
: 2026-11-18

Brief
: vf3 built: gadget bound first, the dump appended progressively as framed text blocks in a 4 MiB window, a host poller; 24 checks ok, rebuild identical, selftests ok, reviewed

Question
: How does the window keep what the phone shows before it leaves USB at ~45-60 s?

Found
: boot-vf3.img = the control's kernel with init-vf3: window file + WALLEYE-VF3 beat block 0 (2 s), proc/sysfs/configfs, gadget bound, THEN one source at a time (cmdline, version, udc, iomem, interrupts, clk/regulator/gpio/pinctrl, usb/dwc3, ioports, devices, applets, dmesg head/tail, device tree one node per block) framed BEGIN/END rc=N, appended from the last 4096-byte boundary and synced, ending in DONE; nothing to the console; stream budget 3.8 MB. tests/host/vendor-facts-poll.sh (start BEFORE the boot, own job): finds the LUN by our strings, copies the used part every 2 s (numbered copies, last-complete), fetches each finished block once as a flat file, stops at DONE or 150 s, refuses and deletes on a MAC/15-digit/serialno. Programmer review: nested names aborted the fetch (fixed: flat dt%a%b names), torn reads could glue across a hole (fixed: contiguous prefix, torn last line dropped), leak check now on the whole copy before any save, budget line once. sha256 boot-vf3.img cb5c7ad9bad50d80... (full in images-vf3/SHA256SUMS-vf3 on the lab). Selftest poll 25 ok, reader 25 ok.

About
: walleye-first-fastboot-boot


<a id="walleye-vf3-tried-twice"></a>
### walleye-vf3-tried-twice

Date
: 2026-11-18

Brief
: vf3 twice from the first state (slot b), poller started first: no gadget (no walleye-first-boot / Pixel 2 walleye strings) ever on the host; phone back as Android at 78 s both times

Question
: Does vf3 (gadget bound first, dump appended after) show its window and facts?

Found
: Both tries: poller (150 s, own job) saw no USB device with our strings; usb log of try 2 (1 s): fastboot until left at 12 s, then nothing on USB for ~64 s, then Android adb (18d1:4ee7) at 78 s. vf2 had the gadget up at 18 s on the same host. So vf3's reordered init did not reach the gadget (or crashed before it): the 78 s return is the dead-init class, not alive. Nothing flashed; phone left in fastboot on b, flags a and b successful, battery 4376 mV.

About
: walleye-first-fastboot-boot


<a id="walleye-vf4-built"></a>
### walleye-vf4-built

Date
: 2026-11-18

Brief
: vf4 built: vf2's init byte for byte to the gadget bind (first 86 lines), then vf3's progressive dump after it; 27 checks ok, rebuild identical, selftests ok

Question
: Which change between vf2 (alive) and vf3 (dead before the bind, twice) killed vf3, and what is the smallest step from vf2 toward a readable dump?

Found
: Diff vf2->vf3 BEFORE the bind (what vf3 did that vf2 did not, or not as vf2 did): (1) no 'say' to /dev/console and /dev/kmsg per step - vf2 wrote the console twice per step, and its gadget bind came only at 43 s; vf3 bound within seconds of boot; (2) no debugfs mount before the bind (vf2 mounted debugfs before); (3) no applet loop, no flock'd 64 KiB text region, no per-step start/step lines; (4) window 4 MiB with a 4096-byte beat block instead of 8 MiB with a 64 KiB text region. Likely cause (a hypothesis, not measured): the bind itself came too EARLY - vf2's slow console writes put it after the kernel's late unused clock/regulator cleanup (~30 s), vf3's bind ran before it, and the UDC/PHY went down or the phone reset; vf4 keeps vf2's timing so a dead vf4 would speak against this, an alive one for it. Not excluded: the missing debugfs mount or the window size. vf4 = vf2's init lines 1-86 unchanged (up to and including the 'gadget' call = UDC bind; diff vf2->vf4 first hunk at line 87, md5 of the 86 lines equal, checked by the build), then vf3's stream appended from byte 65536 of vf2's 8 MiB window (framed BEGIN/END blocks, flushed from the last 4096-byte boundary and synced, a 'chunk NAME' step line first so a hang shows in the text region, timeout 5 on debugfs reads, 3.8 MB budget, DONE, hold to 90 s then reboot -f). Poller of vf3 reused with VF_MARK=WALLEYE-VF2 VF_HEAD=16 VF_BLOCKS=1040 (reads 4259840 bytes; also keeps the 64 KiB text region as steps.txt, leak-checked). sha256 (first 16) 6184dbdc240ead5c 681b5d0858cde6e1  full in ~/Projects/walleye-build/images-vf4/SHA256SUMS-vf4 on the lab. Selftests: poll 25 ok (vf3 layout unchanged), vf4 13 ok. Programmer review (no defect on the first read) led to: POLL_MAX=400 (the dump needs more than 150 s after a 43 s bind), the gadget step lines copied into the stream as block gadget-steps, dmesg and udc before the clk/regulator/gpio reads (a wedged read cannot hide them), dbg-usb no longer a duplicate of usb. Not measured yet: the phone.

About
: walleye-first-fastboot-boot


<a id="walleye-vf4-tried-twice"></a>
### walleye-vf4-tried-twice

Date
: 2026-11-18

Brief
: vf4 twice from the first state (slot b), poller started first: no gadget ever seen, 0 blocks fetched, empty beat log; phone back as Android at 78 s both times

Question
: Does vf4 (vf2's init to the gadget bind, then the progressive dump) show the gadget, and what facts stream?

Found
: Both tries: battery 4377 mV, poller (POLL_MAX=400) started first, boot-vf4.img by devlab fastboot boot; left fastboot after 12 s, back as Android (adb) after 78 s. Poller fetched 0 blocks, no DONE, beat.log empty (0 bytes), no win copies, no steps.txt: no walleye-first-boot / Pixel 2 walleye (mainline) device ever on the host. Same as vf3 (78 s, no gadget), unlike vf2 (gadget at ~43 s). Flags not re-read after (phone left in Android on b; fastboot state was a/b successful before both). The 78 s return is the dead-kernel class. vf4 differs from vf2 only after the bind, yet no gadget: vf2's gadget may have depended on something other than the init (timing, or a first-boot-after-flash state) - not shown by these tries.

About
: walleye-first-fastboot-boot


<a id="walleye-vf-control-tried"></a>
### walleye-vf-control-tried

Date
: 2026-11-18

Brief
: vf control, no poller: vf2 gadget up twice (18-20 s, gone by 70-72 s, header empty or gone); vf4 dead twice (back as Android at 78 s, no gadget): the image, not the poller

Question
: Does vf2 repeat, and does vf4 behave like vf2 when watched the same way (no poller, no lsusb -v, LUN read only at 70 s)?

Found
: Four tries from slot b (a and b successful), no poller, plain lsusb 1 s, one LUN read at >=70 s. vf2 try1: gadget 1d6b:0104 at 20 s (counted from the boot command), gone before 70 s (read: no device), Android at 125 s. vf2 try2: gadget at 20 s, LUN /dev/sda readable at 70 s, header empty (no WALLEYE-LOG), gone at 72 s, Android at 127 s. vf4 tries 1 and 2: no gadget at all, Android back at 78-80 s (the dead path), nothing readable. So vf2 repeats (alive, gadget up ~50 s, window empty again); vf4 is dead unwatched too, though its init equals vf2's byte for byte up to the bind: the poller is cleared; what differs is vf4's later part (the progressive dump after the bind) or the image's size/layout. Note: tries 1 (vf2) and the vf2 try 1 first run (read missed by a loop timing slip, re-run as try 1b) began from fastboot after an earlier tool slip, not from Android; slot flags unchanged all along, phone back as Android on b.

About
: walleye-first-fastboot-boot


<a id="walleye-vfx-built"></a>
### walleye-vfx-built

Date
: 2026-11-18

Brief
: vfa..vfd built: m1's structure (alive) plus ONE source each put in its 2 MiB window before the bind; 23 checks each ok, rebuild identical, selftest 18 ok, reviewed

Question
: Which hardware source, read alone on m1's proven structure, works and which kills the vendor kernel (vf3/vf4's progressive dump died)?

Found
: build/initramfs-vendor5/init-vfx is m1's init line for line from the first command to the gadget bind (checked by the build), plus one block before the bind: the payload named by /etc/walleye-vf. vfa = /sys/firmware/fdt (binary, merged running tree) + /proc/iomem + /proc/interrupts + /proc/cmdline (redacted); vfb = debugfs clk_summary; vfc = debugfs regulator_summary; vfd = debugfs usb/ and the dwc3 directories. Each source is read by timeout 5 cat into the ramdisk, then put in the window file m1 makes (2 MiB): bytes 0-511 a plain header 'WALLEYE-VFx LEN= PARTS= TRUNC=' and a PART line per source (name, length, rc), the plain bytes from 512 (no tar, no gzip), a payload over the room cut with TRUNC=1; a first header with no part is written before the first read, so a kernel killed in a read shows as a header with PARTS=0. After the bind no payload write: only a 4 KiB beat block at the window's end every 5 s (m1 wrote 64 KiB every 5 s), 180 s then reboot -f. The four ramdisks differ in /etc/walleye-vf alone; header, kernel, busybox, file list and AVB footer equal m1's. Reader tests/host/window-payload-read.sh: one dd of the LUN by the header's length, parts cut out (fdt as fdt.dtb and fdt.dts through dtc), refuses an identifying string; selftest tests/host/window-payload-selftest.sh 18 ok (all four letters, truncation, missing source, killed first read, foreign window, redaction). sha256 (first 16) boot-vfa 2bb9f7214f2eef89, vfb fd90dd4d57665103, vfc dabf900a7f3bd962, vfd e8d4badc52e47908; full in ~/Projects/walleye-build/images-vfx/SHA256SUMS-vfx on the lab. Programmer review (no defect that stops a build or a good read) led to: a 200 s reboot watchdog started before anything is read (a hang before the bind used to end in no reboot), the usb dump to three levels and 64 KiB per file, the reader no longer lets one redacted MAC hide a leftover serial, a bounded LEN, stale files ignored, the fdt.dts (the serial sits in /chosen/bootargs) kept in the lab material directory and not judged. Not measured yet: the phone.

About
: walleye-first-fastboot-boot


<a id="walleye-vfx-tried"></a>
### walleye-vfx-tried

Date
: 2026-11-18

Brief
: vfa twice read (fdt, iomem, interrupts, cmdline); vfb alive but clk_summary rc=1; vfc read regulator_summary; vfd killed the init twice (no gadget)

Question
: Which single hardware source can the vendor-kernel init read into the window, and which kills it?

Found
: From the first state (slot b, a and b successful, battery 4.38 V), no poller, read at ~68 s and again near the end. vfa: gadget up at 18 s, header ours, 4 parts rc=0 (fdt 466569 B, iomem, interrupts, cmdline), both tries; the live fdt differs between tries only in 7 bytes of bootargs boottime; Android back at ~165-220 s. vfb: init alive (beat 11 at 52 s, 24 at 117 s), part clk_summary LEN=0 rc=1 - read failed, did not kill; one try. vfc: pass, regulator_summary 22515 B rc=0; one try. vfd (usb/dwc3 debugfs): no gadget ever, Android back at 87 s (try 1) and by ~136 s (try 2) - the dead path; killed twice. Flags and slot unchanged: b active, a and b successful. Material (never in git): ~/Projects/walleye-build/material/vf/2026-11-18-vfx-vf{a,b,c,d}-try*. Side finding: the fdt bootargs hold the phone's own serial unredacted, so the fdt stays in the material path only. Also: tests/host/battery-ok.sh hangs while the phone is in Android (fastboot getvar waits for a device); wrap it in timeout.

About
: walleye-first-fastboot-boot


<a id="walleye-fdt-compare"></a>
### walleye-fdt-compare

Date
: 2026-11-18

Brief
: Ours lacks, against both alive trees: restart@10ac000 (pshold), the apps watchdog, gpio-reserved-ranges; ramoops in the rtel region; the okay hardware

Question
: What does the phone's running fdt add to or need from a tree, and what do the alive taimen dtb and the running fdt have that our dtb lacks?

Found
: Three trees compared (ours 581 nodes, alive 953, running vendor tree 2284). The bootloader adds chosen bootargs/initrd, fills /memory, and rewrites reserved-memory (pil regions at other addresses than their names, bootloader log 0xa1300000, rtel 0xa1800000+32 MiB, ramoops 0xa1100000). Ours lacks restart@10ac000 qcom,pshold and the apps watchdog (in both alive trees and the running fdt), gpio-reserved-ranges <0 4>,<81 4> (both alive trees), has ramoops inside the bootloader's rtel region, and leaves display, gpu, ufshc, remoteprocs, serial and wifi disabled. 288 nodes only wpa has, 22 only ours, 45 differing and 126 only-wpa properties. The USB nodes of the running fdt equal what ours already carries; no new node is proposed.

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-18-fdt-compare/


<a id="walleye-fdt-bisect-x-built"></a>
### walleye-fdt-bisect-x-built

Date
: 2026-11-18

Brief
: x1..x7 and xa built: wpa (alive) with one disjoint group of the differences to our dtb made equal to ours; 114 checks ok, rebuild identical

Question
: Which group of the differences between the alive dtb and ours makes init die?

Found
: build/build-fdt-bisect.sh builds boot-x1..x7 and boot-xa from boot-wpa.img and our dtb: x1 gpio-reserved-ranges, x2 chosen+reserved-memory, x3 cpu scaling, x4 restart+watchdog+imem+pmu, x5 interconnects, x6 statuses, x7 what x1..x6 leave, xa all. Only the dtb differs from wpa's image; the stock dtbo overlay still merges in each (overlay targets are emptied, not removed); the groups change disjoint lines (checked pairwise); xa differs from ours in exactly 82 pinned lines (ours-only regulators, stubs, phandle renumbering). Reviewed by the programmer subagent; its findings (x7 overlap, a hiding skip list, stale output on abort, phandle constants) fixed. Expected returns alive <= 66 s, dead >= 69 s; try order x4 x1 x2 x6 x5 x3 x7 xa, twice each.

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-18-fdt-compare/


<a id="walleye-fdt-bisect-x-tried"></a>
### walleye-fdt-bisect-x-tried

Date
: 2026-11-18

Brief
: x1..x7, xa twice each: only x1 (gpio-reserved-ranges made ours) and xa are dead, both times; x2-x7 alive

Question
: Which disjoint group of dtb differences from the alive wpa to ours makes init die?

Found
: Returns (s), try 1/2: x4 61/64, x1 79/78, x2 43/43, x6 37/37, x5 64/64, x3 64/64, x7 64/49, xa 78/76. Alive <=66, dead >=69. x1 dead twice alone, so pinctrl@3400000 missing gpio-reserved-ranges <0 4>,<81 4> is a cause. xa dead as expected; other groups alone alive. Slot b, flags a and b successful before each; nothing flashed.

About
: walleye-first-fastboot-boot


<a id="walleye-y-built"></a>
### walleye-y-built

Date
: 2026-11-18

Brief
: y1 and y2 built: ml6a's kernel with OUR dtb now carrying gpio-reserved-ranges <0 4>, <81 4>; 49 checks ok, rebuild identical

Question
: Does our own dtb, given the property whose absence killed every dtb of ours, boot to init (y1) and to a USB gadget (y2)?

Found
: build/build-y.sh compiles dt/msm8998-google-walleye.dts (with the new &tlmm gpio-reserved-ranges = <0 4>, <81 4>) and puts it under ml6a's Image.gz with ml6a's header and command line (no earlycon). y1 carries ml5a's ramdisk (reboot at once); y2 pk5l's gadget init (ACM shell + mass_storage window). The dtb differs from ml6a's in that one property line only; the stock dtbo overlay merges into it; AVB footers verify; sizes are ml6a's. Expected: y1 alive (<= 66 s), y2 shows 1d6b:0104 on the host within ~25 s. Not measured yet: the phone; the cheap extra items of the fdt compare (restart@10ac000, the apps watchdog) are left out on purpose, the finding does not say they matter (x4 was alive), and one change keeps the effect attributable.

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-18-y-built/


<a id="walleye-y-tried"></a>
### walleye-y-tried

Date
: 2026-11-18

Brief
: y1 twice alive (Android back at 36 s both); y2 twice: gadget 1d6b:0104 at 18 s, ttyACM0 appears; gpio-reserved-ranges in our dtb is enough

Question
: Does our own dtb with gpio-reserved-ranges <0 4>,<81 4> boot to init (y1) and to a USB gadget (y2)?

Found
: From slot b (a and b successful), battery 4379 mV. y1: left fastboot at 15 s, back as Android 36 s after the jump, both tries (alive class, <=66 s). y2: left fastboot at 15 s, 1d6b:0104 (serial walleye-first-boot, 'Pixel 2 walleye (mainline)') enumerated 18 s after the jump on both tries, /dev/ttyACM0 appeared on the host; back as Android after the init's 180 s reboot. tests/host/gadget-up.sh fails only at its ping step: y2 is ACM + mass_storage, no network function, so no ping is expected. Our own dtb now gives the first mainline USB gadget on walleye: the missing gpio-reserved-ranges property was the cause of every dead dtb of ours (x1/xa, d1..d6). Not read: ACM shell content, mass_storage window. Phone left Android on slot b, stock kernel, nothing flashed.

About
: walleye-first-fastboot-boot


<a id="2026-11-18-walleye-first-mainline-shell-map"></a>
### 2026-11-18-walleye-first-mainline-shell-map

Date
: 2026-11-18

Brief
: First mainline shell read: Linux 7.3.0 boots to init; USB udc, regulators, input, SPMI nodes present; no drm, no power_supply, arm-smmu 5040000 probe timeout

Question
: What does the dmesg of our own mainline kernel (y2) show works and what fails?

Found
: y2 booted from fastboot on slot b (nothing flashed), tty read by tests/host/mainline-shell-read.sh: dmesg 336 lines, kernel 7.3.0-dirty. Present: a800000.usb (udc), 3400000.pinctrl, 800f000.spmi, rpm regulators/clocks, ramoops, watchdog, qfprom, remoteproc nodes, event0 input, ~12 regulators. Absent: /sys/class/drm, power_supply (no charger/fuel gauge), debugfs devices_deferred (debugfs not mounted). Faults: psci PC mode -3 (firmware bug msg); spmi pm8998@0 and pmi8998@3 'does not have reg property' (-22), so PMIC children (charger, gpio, rtc) probably not bound; arm-smmu 5040000 deferred probe timeout -110; c16f000.serial waits on supplier /vendor-overlay-stubs/clock_gcc; OF: i2c@c179000 phandle not found. Next parts: PMIC reg/spmi nodes, then charger, display, UFS. Raw material in ~/lab-material/walleye/mainline-shell-20261118-082300 (redacted, not in git). Phone back via reboot -f, left in fastboot, slot b current, a and b successful.

About
: walleye-first-fastboot-boot


<a id="walleye-bringup-order-plan-made"></a>
### walleye-bringup-order-plan-made

Date
: 2026-11-18

Brief
: Walleye bring-up order: PMIC, clean probes, charger, UFS first; UFS does not wait on SPMI; fuel gauge, panel, DRV2624, TAS2557 are upstream candidates

Question
: In what order should the Pixel 2's parts come up on mainline, what does each unlock and prove, and what has mainline for these chips?

Found
: From the first mainline dmesg (y2) and the vendor tree's facts: the order is 1 PMIC on SPMI (the reg-property fault), 2 clean probes (arm-smmu timeout, serial supplier, i2c phandle), 3 charger (qcom_smbx is in mainline: a dts node and a monitored battery of 2700 mAh/4.4 V, no new driver), 4 UFS read-only (its rails L20, L26, S4 are RPM regulators already present, so it does not wait for SPMI), then USB networking, fuel gauge, touch, display, Wi-Fi/BT, audio and haptics; modem, sensors, camera, NFC, fingerprint and deep sleep get research items. Needing new drivers (upstream candidates): the S6E3FA5 panel, the PMI8998 fuel gauge (an RFC series of 2025-11-24, to test and review), DRV2624 haptics, TAS2557 amps. Has mainline: smb2 charger, rradc, UFS, DPU/DSI, RMI4 touch, WCD934x, ath10k WCN3990. Each part has its proof in the material's table; the 21 docs components map to three phases (reachable, usable, a phone); the jack is absent by hardware. Not known yet: UFS vs smmu order, the MP1 touch wiring.

Sources
: lwn-pmi8998-fg-rfc,kernel-qcom-smbx-charger,linux-msm-mainline-status

About
: walleye-first-fastboot-boot

Material
: research/walleye-bringup-order-plan/2026-11-18/


<a id="walleye-z1-built"></a>
### walleye-z1-built

Date
: 2026-11-18

Brief
: z1 built: y2 with only the dtb replaced by ours with mainline's pm8998/pmi8998 SPMI nodes; 16 checks ok, rebuild identical; the two reg-less nodes come from the dtbo overlay

Question
: How does our dtb give the SPMI bus pm8998 and pmi8998 with their children, and what is z1?

Found
: The 'does not have reg property' of the first dmesg is not our dtb: the stock dtbo overlay (idx 3, merged by the bootloader) adds qcom,pm8998@0 and qcom,pmi8998@3 under spmi@800f000 in downstream style (no reg, no compatible), while our dtb had no PMIC node at all. Mainline's OnePlus 5(T), Sony Yoshino and Mi 6 boards all include pm8998.dtsi (pmic@0, pmic@1) and pmi8998.dtsi (pmic@2, pmic@3), reg <usid SPMI_USID>; dt/msm8998-google-walleye.dts now does the same, two lines. Five overlay stub labels (pm8998_adc_tm, pm8998_gpios, pmi8998_charger, pmi8998_gpios, pmi8998_wled) are now real nodes and left the stubs (125 stubs, 12 labels ours); the overlay still merges into the new dtb (fdtoverlay pass). build/build-z.sh: y2's Image.gz, ramdisk (gadget init), header, command line and AVB footer byte for byte, only the dtb replaced; 16 checks ok, rebuild byte-identical. boot-z1.img sha256 4abbac7db9047103b93e30c79ab840c8f1772479c0ed230b7d687c259954fa2a, dtb 33fb9762d0d6c381b9a5b399ef8bdc1faf7ae20b66cd4103e96ca1b0a3895c6b (lab: ~/Projects/walleye-build/images-z). The two overlay nodes keep printing reg-less lines (no board file can remove them); tests/host/pmic-dmesg-check.sh tolerates exactly those two and demands spmi devices 0-00 0-01 0-02 0-03 registered and no probe of them failed (selftest 12 ok; a programmer review tightened it). Not known yet: whether the PMIC children bind on the phone; what the bootloader's overlay merge adds inside the live mainline PMIC nodes (the booted dtb differs from the built one); whether charger and fuel gauge defer for want of more nodes.

About
: walleye-first-fastboot-boot


<a id="walleye-z1-tried-reader-denied"></a>
### walleye-z1-tried-reader-denied

Date
: 2026-11-18

Brief
: z1 once from slot b: gadget 1d6b:0104 and ttyACM0 up at 18 s, but the reader got Permission denied on /dev/ttyACM0; no dmesg read, PMIC result unknown

Question
: Does z1 (our dtb with mainline pm8998/pmi8998 SPMI nodes) show the PMIC devices and no failed probe?

Found
: Battery 4376 mV (pass). devlab fastboot boot z1: left fastboot at 15 s, 1d6b:0104 'Pixel 2 walleye (mainline)' at 18 s, cdc_acm bound ttyACM0 (host log 08:36:39), gadget gone 08:39:35, phone back in Android (adb up), slot b, nothing flashed. mainline-shell-read.sh: Permission denied on /dev/ttyACM0; every answer empty (outputs under ~/lab-material/walleye/z1-20261118-083622, not in git); pmic-dmesg-check.sh says skip: no dmesg. So the kernel with z1's dtb is alive, but the PMIC question is unanswered. The cause (tty access from this unattended session; the uaccess tag of 70-lpoco-google-walleye.rules reaches only a seat user) must be fixed before the next z1 try.

About
: walleye-first-fastboot-boot


<a id="walleye-smmu-timeout-gpucc-module"></a>
### walleye-smmu-timeout-gpucc-module

Date
: 2026-11-18

Brief
: arm-smmu 5040000 times out because gpucc is =m in a kernel whose initramfs has no modules

Question
: Why does arm-smmu 5040000 fail with -110 on our mainline kernel?

Found
: Mainline msm8998.dtsi gives adreno_smmu (iommu@5040000) power-domains = gpucc GPU_GX_GDSC; gpucc is node clock-controller@5065000. The kernel's .config has CONFIG_MSM_GPUCC_8998=m (Kconfig: default m), our initramfs carries no modules, so no driver ever binds gpucc, the GDSC never registers, and the smmu defers until the 11 s deferred-probe timeout (-110). The gcc line 'sync_state() pending due to 5040000.iommu and 5065000.clock-controller' in the first dmesg says the same. Not yet measured on the phone: image z2 (gpucc =y) is built to test it. The two other faults (serial@c16f000 waiting on the overlay stub clock_gcc, the overlay's four phandle lines) belong to nodes the stock dtbo overlay adds, not to our dts; they are the next images.

Sources
: research 2026-11-18-walleye-first-mainline-shell-map; linux v7.3 arch/arm64/boot/dts/qcom/msm8998.dtsi and drivers/clk/qcom/Kconfig (MSM_GPUCC_8998)

About
: walleye-first-fastboot-boot


<a id="walleye-z1-tried-silent-tty"></a>
### walleye-z1-tried-silent-tty

Date
: 2026-11-18

Brief
: z1 twice from slot b: gadget 1d6b:0104 + ttyACM0 up at 18 s, tty readable (ACL held 100 s), but the shell never answered; phone fell back at ~3 min

Question
: Does z1 (our dtb + mainline PMIC nodes) show the SPMI PMICs registered?

Found
: Try 1 (reader started first): gadget at 18 s, 7 of 16 answers empty-file, dmesg empty; reader's last write got Permission denied after the phone dropped the tty. Try 2 (ACL watcher, then reader at ~110 s): getfacl showed user:mll:rw- on /dev/ttyACM0 from first appearance to 100 s, open succeeded each 2 s; reader had the tty writable yet all 16 answers were empty; tty vanished ~09:25:39, Android back on slot b by ~09:27 (a,b successful). So the earlier EACCES was the tty vanishing, not a missing ACL; the real problem is no shell answering on ttyACM0 (the ACM function opens but the init's shell is not reading it, or the kernel dies about 3 min in). PMIC result still unknown. The uaccess rule and the retry are fine; do not chase ACLs again.

About
: walleye-first-fastboot-boot


<a id="walleye-y2-z1-control-both-silent"></a>
### walleye-y2-z1-control-both-silent

Date
: 2026-11-18

Brief
: Control: y2 and z1 from slot b, same reader, same day: both enumerate at 18 s, ttyACM0 appears, reader gets 0 bytes from either; z1's silence is not the new dtb

Question
: Is z1's silent ttyACM0 the new dtb (PMIC nodes) or the reader?

Found
: y2 once (09:29) and z1 once (09:33), battery 100%, slot b, reader mainline-shell-read.sh started before each boot. Both: left fastboot at 15 s, 1d6b:0104 at 18 s (CDC ACM, CDC data, mass storage; product 'Pixel 2 walleye (mainline)'), ttyACM0 created, every command unanswered (dmesg/uname/cmdline files empty), then Permission denied on the tty near the end as the phone left. Both phones back as Android on slot b, flags a/b successful, nothing flashed. So the PMIC dtb does not silence the shell; the reader or the init's tty does. Not measured: raw bytes (the reader does not log them), host dmesg lines. Files on the lab host: ~/lab-material/walleye/y2ctl-092945 and z1ctl-093341.

About
: walleye-first-fastboot-boot


<a id="walleye-clock-gcc-stub-no-cells"></a>
### walleye-clock-gcc-stub-no-cells

Date
: 2026-11-18

Brief
: The serial wait and the four 'could not find phandle' lines have one cause: the clock_gcc stub has no #clock-cells, so the kernel reads each clock ID as a phandle

Question
: Why does c16f000.serial wait on /vendor-overlay-stubs/clock_gcc, and what are the four OF: could not find phandle lines of the first mainline dmesg?

Found
: Raw dmesg (lab material mainline-shell-20261118-082300, lines 169-173): phandle numbers -1934992561 (i2c@c179000), -1480237014 (bt_wcn3990), -943313008 (serial@c16f000), -130129017 (mnh-sm) are the vendor clock ID words (0x8caa5b4f ...) of 'clocks = <&clock_gcc ID ...>' from the stock dtbo overlay entry 3 (its __fixups__ clock_gcc names those four users). Our stub clock_gcc is an empty node: no #clock-cells, so the kernel takes the ID cell as a phandle. The serial's supplier is the stub, which never probes. Pointing /__symbols__/clock_gcc at /soc@0/clock-controller@100000 (gcc, #clock-cells 1) makes the merge write gcc's phandle (37) into all four; tests/host/overlay-clock-gcc.sh was seen failing on z2's dtb (306, the stub) and passes on z3's.

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-18-clock-gcc-stub/


<a id="walleye-y2-old-reader-tried"></a>
### walleye-y2-old-reader-tried

Date
: 2026-11-18

Brief
: y2 with the old reader (733052d): 0 answers, but the phone's echo of one command reached the host, so the host reads; the shell does not answer

Question
: y2 with PR 155's exact reader: is the silence the reader change or the host?

Found
: Battery 4376 mV. adb reboot bootloader (devlab fastboot reboot --bootloader refused from Android), old reader started first, devlab fastboot boot y2 (sha 0579fcf4...). Left fastboot 15 s, back as 1d6b:0104 after 18 s, /dev/ttyACM0 up (ACL user:mll:rw). Old reader: every answer empty, no 'Linux version'; only devices-deferred.txt held 171 bytes, the echoed command line (tty echo, not output). So bytes do travel phone->host; the reader change is not the cause (diff 733052d..main: one added ask line); the host is not deaf; the y2 init's shell does not answer, or its output path is dead. Host: stty raw -echo 115200, fuser only the reader, ModemManager inactive, kernel log only enumeration + cdc_acm ttyACM0. The reader's last write got Permission denied (node re-created after the phone's reboot, before the ACL applied: see walleye-reader-eacces-retry). Android back on slot b, adb up, nothing flashed.

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-18-y2-old-reader/


<a id="walleye-c1-built"></a>
### walleye-c1-built

Date
: 2026-11-18

Brief
: c1 built: z3 plus the SMB2 charger and RRADC built in and pmi8998's charger enabled with a 2700 mAh / 4.4 V simple-battery; 27 checks ok, rebuild identical

Question
: Can mainline's pmi8998 charger be switched on for walleye with no new driver, and what is the image?

Found
: Mainline v7.3 has qcom_smbx (CHARGER_QCOM_SMB2) and the rradc driver (QCOM_SPMI_RRADC), both off in defconfig; pmi8998.dtsi has the charger (disabled) and rradc nodes with the interrupts and io-channels. The driver refuses to probe without a monitored-battery and sets the float voltage from voltage-max-design, so the battery node carries the vendor GPL tree's cell facts: 2700 mAh, 4.4 V max, 3.4 V min, 50 mA termination; JEITA stays the PMIC's own. c1 = z3's ramdisk, header, command line and AVB footer with the new kernel (the two lines built in; config differs from z2's in those only) and our dtb (charger okay, battery, clock_gcc symbol on the real gcc as z3). Image ~/Projects/walleye-build/images-c1/boot-c1.img sha256 ddae19b523f2a68d902755f0e57d53c3b98c74b9b146d372bc40ea307aaee0c0, dtb dfb66904...06e3ea. Checks: build/build-c1.sh 27 ok, rebuild identical; tests/host/charger-selftest.sh 8 ok. Not measured: whether the charger probes or the cable shows online: that is the try.

Sources
: kernel-qcom-smbx-charger

About
: walleye-charger-smb2


<a id="walleye-banner-built"></a>
### walleye-banner-built

Date
: 2026-11-18

Brief
: banner built: y2 with only the ramdisk changed, an init that writes a banner to ttyGS0 every 2 s and a kmsg marker per step; 40 checks ok, rebuild identical, reviewed

Question
: Can y2's kernel and dtb carry an init whose only job is to be heard on ttyGS0, so a plain cat tells which side is silent?

Found
: images-banner/boot-banner.img sha256 3d9320f01567a9824f1371a218fa397cbedc4eb996e9409b613a458878a4a081; initramfs-banner.cpio.xz sha256 d73a17d74e1163613006aa4a0318f7e2d34db445adb9812cf9bf05f8990669ac. Kernel, dtb, header, command line, AVB footer are y2's (checked byte for byte); the ramdisk is the one change. init-banner: one acm.GS0 function, a writer subshell started before the bind that writes WALLEYE-BANNER beat=N up= steps= last=[..] every ~2 s once /dev/ttyGS0 exists, a kmsg line per step before the step, a watchdog petter subshell that reboots -f after ~180 s. The programmer review found a failed exec redirect could end init, no pet during the UDC wait, the writer started after the bind, wrong redirect order, config check accepting =m: all fixed before the build. Host check: tests/host/banner-check.sh CAPTURE (3+ banner lines with rising beats), banner-selftest.sh 7 ok. Not run on the phone.

Sources
: none

About
: walleye-first-fastboot-boot


<a id="2026-11-18-walleye-banner-seen-needs-root-on-ttyacm"></a>
### 2026-11-18-walleye-banner-seen-needs-root-on-ttyacm

Date
: 2026-11-18

Brief
: Banner image tried once from b: banner bytes ARE on the host; plain-user cat of /dev/ttyACM0 is denied (root:uucp 0660, mll not in uucp)

Question
: Banner once from slot b, plain cat of ttyACM0: are the banner bytes on the host?

Found
: boot-banner.img (sha 3d9320f0...) booted from fastboot at 10:06:35; gadget 1d6b:0104 at 18 s; ModemManager inactive; /dev/ttyACM0 crw-rw---- root:uucp, user mll groups lack uucp, so stty and cat as mll fail Permission denied (zero bytes). Read as root via lab-agent root-exec for 15 s: 7 WALLEYE-BANNER lines, beats 11..17 at up 53.9..66s, steps=8 last=[step 8 gadget bound to a800000.usb]; banner-check.sh pass. Phone reset itself ~180 s, back as Android on slot b, adb up. So the earlier empty reads were most likely the host permission (not the phone silent); kernel and gadget run 65 s+. Nothing flashed, host unchanged.

About
: walleye-first-fastboot-boot


<a id="walleye-banner2-built"></a>
### walleye-banner2-built

Date
: 2026-11-18

Brief
: banner2 built: boot-banner.img with only init-banner's USB serial changed to walleye-first-boot; 41 checks ok, rebuild identical, reviewed

Question
: Can the banner image carry the serial the host's udev rule knows, with nothing else changed?

Found
: images-banner2/boot-banner2.img sha256 680c0aa730d294e3d9c23a23c3abc4db993cfaff059e805229e4af6244ce9888 (initramfs-banner2.cpio.xz 502b1142f58bf022d24cd385acaa07f4c2bae0282e5920173ad818eaa24c9dcb). Kernel bytes equal boot-banner.img's; the ramdisk differs in one init line (serialnumber). build/check-init-serials.sh reads every init under build/initramfs*/init* (23 serial lines, all walleye-first-boot) and fails on another serial or a serialnumber line of a form it cannot read; build-banner.sh runs it (BANNER_NAME names outputs, SHA256SUMS-NAME). Seen failing first with the old serial. Programmer review applied: no silently skipped forms, plain initramfs/ included, name validated.

About
: walleye-first-fastboot-boot


<a id="walleye-banner2-tried"></a>
### walleye-banner2-tried

Date
: 2026-11-18

Brief
: banner2 once from slot b: lab-user cat of ttyACM0 got 29 banner lines, beats increasing, init alive to beat 31 (64 s); banner-check passes

Question
: Do banner bytes reach a plain lab-user cat of /dev/ttyACM0 with banner2?

Found
: Yes. fastboot boot of banner2 from slot b: left fastboot 15 s, 1d6b:0104 at 18 s, ttyACM0 root:users 0660 (uaccess ACL), cat as lab user read 2805 bytes, 29 WALLEYE-BANNER lines, beat=31 up=63.88s step 8 gadget bound to a800000.usb. Serial walleye-first-boot fixes the permission. Phone fell back to Android (adb up) by ~4 min; nothing flashed. The reader channel now works, so the z3 and c1 tries can use it.

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-18/


<a id="walleye-z3-try1-reader-job-not-picked-up"></a>
### walleye-z3-try1-reader-job-not-picked-up

Date
: 2026-11-18

Brief
: z3 once from slot b: gadget 1d6b:0104 at 18 s, back as Android; the reader job was never picked up by lab-agent in 600 s, so no dmesg: not a z3 result

Question
: Is z3's dmesg clean (reader as a lab job, per decision 2026-11-19-walleye-reader-runs-as-a-lab-job)?

Found
: battery-ok pass 4385 mV; z3 sha256 verified; submitted job 1794997309-walleye-z3-read1 BEFORE the boot; fastboot boot now: left fastboot 15 s, gadget 1d6b:0104 at 18 s; lab-agent wait: 'not picked up within 600s - is the agent running?' (service active since 11-17 22:18, but jobs/logs --remote show the job nowhere). The 17 zero-byte files in ~/lab-material/walleye/z3-try1 are unexplained (mtime 11:12, dmesg 0 lines): not a reading. Phone back as Android (adb) on slot b, nothing flashed. Nothing is known yet about z3's dmesg.

About
: walleye-first-fastboot-boot


<a id="walleye-z3-ttyacm-not-a-permission-problem"></a>
### walleye-z3-ttyacm-not-a-permission-problem

Date
: 2026-11-18

Brief
: z3 try 3: ttyACM0 was readable (root:users 0660 + uaccess ACL for mll, open ok each second); reader got silence for 3 min; 'Permission denied' came at the end, from the vanished node

Question
: Why did the shell reader fail on z3 with 'Permission denied' at line 50 - the node's owner, mode or ACL?

Found
: Third boot of boot-z3 (sha 9bc4ec19..) from slot b at 10:44Z, battery 4377 mV, slots b/a successful before; 1d6b:0104 at 18 s; back to Android (adb) at ~10:47:12Z, nothing flashed. Coordinator's watcher (z3-ttywatch-20261118-1042/watch.log, logs changes only): /dev/ttyACM0 first seen 10:44:15Z as crw-rw----+ root:users, ACL user:mll:rw-, open test (exec 3<>) ok on every line to the last at 10:47:12Z; udev: serial walleye-first-boot, 1d6b:0104. The reader (path used: plain) made its OUT dir at 10:44:16Z, ran each ask to its timeout, saved 16 of 17 answers EMPTY (devices-deferred holds only our own command echo); dmesg.txt empty. At 10:47:12Z the node vanished with the phone's return; the final twrite 'reboot -f' did '> /dev/ttyACM0' on a missing node and the shell printed 'Permission denied' (mll cannot create files in /dev; 2>/dev/null comes after the redirect, so the error shows). So: not a permission problem; no udev rule or group needed. The real question is why the phone answers nothing on the ACM: z3's init may run no shell on ttyGS0, or on another tty. dmesg-clean-check: skip, no dmesg.

About
: walleye-first-fastboot-boot


<a id="walleye-z4-tried-once"></a>
### walleye-z4-tried-once

Date
: 2026-11-18

Brief
: z4 once from slot b: gadget 1d6b:0104 at 18 s, one-fd reader held the port, but no shell answer (dmesg empty, 16 of 17 answers empty); phone back as Android

Question
: Does z4's ACM shell answer, with the port held open on one fd, and is the dmesg clean?

Found
: 2026-11-18 11:50Z: battery 4377 mV pass, boot-z4.img sha256 4115db3e verified, reader started first as a plain background process, slots a/b successful before; fastboot boot now left fastboot at 15 s, 1d6b:0104 at 18 s; ttyACM0 opened by the reader (path plain) but every ask returned empty (only devices-deferred kept its own command echo, 169 bytes); dmesg.txt 0 bytes, no 'Linux version'; later writes failed with Input/output error (the port went away as the phone returned). Phone back as Android (adb) on slot b by 11:53:33Z, nothing flashed. Not shown: whether init-z4's console block ran (no kmsg line read; pstore not readable by the shell user). z4 does not fix the silent shell. Proof walleye-dmesg-clean NOT passed; item stays open. Raw output: ~/lab-material/walleye/z4-try1 (not in git).

About
: walleye-first-fastboot-boot


<a id="walleye-z5-built"></a>
### walleye-z5-built

Date
: 2026-11-18

Brief
: z5 built: z4 with only the init changed to banner2's banner + z4's console + the shell's state in the banner; 49 checks ok, rebuild identical, reviewed

Question
: Can the proven banner channel report why z4's ACM shell is silent?

Found
: boot-z5.img sha256 fee768d62219fd08ce1e90618ea5a7977dd3ca1c762b6a4563f9ca92dfcc8dd9 (images-z5 on the lab). init-z5 = init-banner + z4's console block; banner line ends shell=[started n pid alive rc probe err], WALLEYE-BANNER-INFO every 10th beat from beat 3 (busybox applets, ash/sh/cttyhack/setsid/stty, tty echo/icanon/hupcl). Host checks: banner-shell-check.sh (pass = last line live shell, start count steady over 3 lines), banner-shell-selftest.sh, z5-console-selftest.sh (busybox ash, /dev/null and a pty). Programmer review found: respawn throttle was 0.2 s not 20 s (fixed), banner lines glued to the prompt (each line now starts with a newline), pass could not see a flapping shell (fixed), selftest process leak (fixed). Not fixed: the kept fd 4 means lines before the host opens the port queue and arrive stale (unlike banner2); applets are checked from the build .config, not the packed binary. Deviation from the item: the info line repeats every 10th beat so a late reader sees it.

About
: walleye-first-fastboot-boot


<a id="walleye-z5-tried"></a>
### walleye-z5-tried

Date
: 2026-11-18

Brief
: z5 once from slot b: banner says shell started, alive, probe=0, no error; the tty is full of '> ' prompts and 'ash: /: Permission denied' lines

Question
: Why is the z5 shell silent: what does a plain 60 s cat of the banner say?

Found
: boot-z5.img (sha fee768d6...) via lpoco lab fastboot boot now from slot b, battery 4376 mV: gadget 1d6b:0104 at 18 s, ttyACM0 readable by the lab user; banner-shell-check passes, last line beat=31 up=64.48s steps=8 shell=[started=yes n=1 pid=153 alive=yes rc=- probe=0 err=[none]]. The 60 s capture is 1.38 MB, 192k lines; besides banner lines: '> ' continuation prompts (79k), '~ # ' (11k), 'ash: /: Permission denied' (6k), 'ash: ash:: not found' (3.8k). Measured: the shell runs and writes prompts and errors to the tty. Hypothesis, not measured: the tty echoes the banner into the shell, which runs its own lines as commands. Head of the capture: z5-capture-head.txt in the material folder. Phone back as Android on slot b, stock kernel, nothing flashed.

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-18/


<a id="walleye-z5b-try-no-reader"></a>
### walleye-z5b-try-no-reader

Date
: 2026-11-18

Brief
: z5b once from slot b: gadget 1d6b:0104 up at 18 s, but the reader job was never run (lab-agent polls 401), so no tty result

Question
: Is the shell drowned by the host's echo of the banner (z5 with the host tty raw/-echo from first appearance)?

Found
: boot-z5.img (sha fee768d6...) booted via lpoco lab fastboot boot now from slot b, battery 4376 mV; gadget 1d6b:0104 at 18 s; phone came back as Android on b (adb), nothing flashed. The reader was submitted first as lab-agent job 1795004341-job (stty raw -echo -hupcl on appearance, 30 s cat, then mainline-shell-read.sh), but lab-agent's journal shows 'poll error: listing grenudi/lab-agent-jobs ... status code 401' every 5 s: the job was never picked up (lab-agent jobs does not list it). So NOT a z5b result: (a) (b) (c) unanswered. The keeper's own sandbox denies the tty open (decision 2026-11-19-walleye-reader-runs-as-a-lab-job), so there is no other sanctioned route. Needs the author's hands: renew lab-agent's GitHub token (lab-agent connect).

About
: walleye-first-fastboot-boot


<a id="walleye-z5b-tried-raw-tty"></a>
### walleye-z5b-tried-raw-tty

Date
: 2026-11-18

Brief
: z5b once from slot b, host tty raw -echo: 0 '> ' and 0 'Permission denied' in a 30 s banner capture, but the shell still answers no command

Question
: Is the shell drowned by the host's echo of the banner (z5 had '> ' prompts and 'ash: /: Permission denied' lines)?

Found
: stty raw -echo -hupcl succeeded at the first poll after the node appeared (159 polls of 0.1 s); banner capture 2332 bytes, 32 lines, 0 lines '> ', 0 'Permission denied'; banner shows tty=[echo=off,icanon=off,hupcl=off], shell started alive pid=152 probe=0 err none. So the host's echo explains the prompt/error noise. But the one-fd reader got 13 non-empty answers that are all banner beats, never a command's output (no 'Linux version'; uname answer is banner lines); one '> ' prompt appeared once the reader began writing. The banner written to ttyGS0 every 2 s shares the line with any answer, and the shell still gives no command output. Next: z6 stops the banner beats once the shell is up (or sends them to kmsg only) so the shell's answers are alone on ttyGS0. Phone back as Android on slot b (flags a and b successful, none unbootable), nothing flashed.

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-18-z5b-try2/


<a id="walleye-z6-built"></a>
### walleye-z6-built

Date
: 2026-11-18

Brief
: z6 built: z5 with the console block replaced by a plain read/exec command loop on ttyGS0; checks ok, rebuild identical, pty selftest measures a line in gets an answer out

Question
: Can the silent interactive ash be replaced by a loop that needs no job control, no prompt and no controlling terminal, and is that shown before the phone?

Found
: init-z6 = init-z5 with only the console block replaced: fd 4 opened once on ttyGS0 (raw -echo -hupcl), then read a line, run it with sh -c (stdin /dev/null, output to /tmp/out), cat /tmp/out to fd 4; no end marker of its own - the host reader's command carries its own (CMD; echo wmsr-PID-N-END), so tests/host/mainline-shell-read.sh works with one change: banner lines (WALLEYE-BANNER) are left out of each answer. The banner keeps running and ends with loop=[started starts cmds last rc err]; a running command shows rc=running. tests/host/z6-loop-selftest.sh runs the loop under busybox ash on a real pty (script): 7 commands, answers, stderr, CRLF, marker order, rc and last command in the state; 13 of its checks fail on init-z5. banner-loop-check.sh and its selftest judge a capture. build-z6.sh: checks ok incl. the busybox options the loop uses, rebuild identical. Programmer review: no blocking bug; fixed: state before the command runs, selftest under busybox ash, config checks. Not fixed, known: a banner line can land inside an answer over 4 KB (reader drops it); a lost tty is noticed after ~10 s; each line is its own sh -c. Hashes: 71e240da2c5093092907ffd94bd831045a85b08dac33de25e67ff65566d34099  initramfs-z6.cpio.xz;7f8af938a4a5c07197f81d306e4f7122f358a6fd657db6b53898bd8bbe94a97a  boot-z6.img;

About
: walleye-first-fastboot-boot


<a id="walleye-z6-tried"></a>
### walleye-z6-tried

Date
: 2026-11-18

Brief
: z6 once from slot b: the command loop answers - dmesg in full (590 lines, Linux 7.3.0), 15 answers; banner says loop started=yes; SPMI 0-00..0-03 present

Question
: Do commands answer on z6's plain read/exec loop, and what does the first full dmesg say (PMIC)?

Found
: z6 (boot-z6.img sha256 7f8af938...) from slot b, host stty loop raw -echo -hupcl, plain background reader (decision 2026-11-19-walleye-reader-plain-background-process): gadget 1d6b:0104 at 18 s, node after 19 s; banner capture 20 s passes banner-loop-check (loop=[started=yes starts=1 cmds=1 rc=127], start count steady); the reader passed: 15 answers, dmesg 590 lines starting Linux version 7.3.0-dirty. FIRST working mainline shell on walleye. Facts: /sys/bus/spmi/devices 0-00 0-01 0-02 0-03 (pm8998, pmi8998) present; pmic-dmesg-check passes (only the overlay's 2 reg-less nodes noted); no drm, no power_supply class, no devices_deferred (no debugfs); regulators 0-11 and input0 present; udc a800000.usb; arm-smmu 5040000.iommu line in the platform list; 14 dmesg lines match deferred/fail/unknown-symbol patterns (to read next); psci Firmware Bug 'failed to set PC mode: -3'. Battery 4376 mV before, 4381 mV after. Phone back as Android on slot b by itself after the hold (adb up), then adb reboot bootloader showed flags a and b successful, none unbootable, current-slot b; left via fastboot reboot to Android. Nothing flashed.

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-19-z6-try1/


<a id="walleye-z6-dmesg-mapped"></a>
### walleye-z6-dmesg-mapped

Date
: 2026-11-18

Brief
: z6 dmesg read in full: five distinct faults (gpu_gx GDSC stuck via adreno_smmu, vendor-overlay clock ids, psci, misaligned image, reg-less nodes); PMIC, RPM, USB, wdt, ramoops work

Question
: What does every warning, deferral and failure in the z6 dmesg (590 lines) mean, and in what order do we fix them?

Found
: Full map in the material (map.md). Works by lines: SPMI arbiter v3 with 0-00..0-03, RPM clock/power/regulators-0/-1 (12 regulators), USB udc and gadget bound at 1.17 s, kpss watchdog, ramoops/pstore, gpio_keys, three arm-smmu (1680000, 16c0000, cd00000) probe fine.
Faults: G1 gpu_gx GDSC "status stuck at 'off'" (six WARNs): 5040000.iommu (adreno_smmu) lists power-domains GPU_GX_GDSC, whose collapse switch needs the GFX rail nothing in our dts powers (which rail: not known yet); the smmu defers for ever ("reason unknown") and holds gcc and gpucc sync_state; the old backlog line "arm-smmu 5040000 timeout" is this. Smallest fix: our dts disables adreno_smmu until GPU work. G2 serial@c16f000 probe error -2, "qcom_cc_clk_hw_get: invalid index": a node of the vendor dtbo overlay whose clock ids are the vendor's; with c179000.i2c, bt_wcn3990 and mnh-sm it keeps gcc sync_state pending; we cannot edit the overlay, harmless with clk_ignore_unused; gone only if the bootloader merge is avoided (item walleye-dtbo-overlay-id). G3 psci "failed to set PC mode: -3": firmware does not support it, kernel falls back, harmless. G4 "Kernel image misaligned at boot": bootloader loads Image off a 2 MiB boundary, harmless. G5 two reg-less pm8998@0/pmi8998@3 nodes from the overlay; ours bind.
Not in the dmesg because not in the dtb or config yet: UFS (no node, no driver), charger (z6's dtb is z3's; main's dts has it, c1 carries it), display, touch, sensors, fuel gauge, remoteprocs. debugfs is not mounted so devices_deferred was unreadable.

Sources
: linux-gpucc-msm8998-gx

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-18-z6-dmesg-map/


<a id="walleye-z7-built"></a>
### walleye-z7-built

Date
: 2026-11-18

Brief
: z7 built: z6 with only the dtb changed, adreno_smmu disabled; 13 checks ok, rebuild identical, proof test seen failing on z6's dtb first

Question
: Can the GPU smmu's gpu_gx GDSC fault (G1 of the z6 dmesg map) be removed by one dtb change, shown before the phone?

Found
: images-z7/boot-z7.img (sha256 2dc6ff0e13dc042086ee2f46be91afc35944ae87c4a242e36cda28934d107b30) = z6 with only /soc@0/iommu@5040000 given status disabled (fdtput on z6's dtb, which is z3's, so a dtb of an older dts); Image.gz, ramdisk (init-z6), header, command line and AVB footer are z6's byte for byte; the dtbo overlay still merges. dt/msm8998-google-walleye.dts carries the same line (&adreno_smmu disabled) for later builds. tests/host/adreno-smmu-disabled.sh fails on z6's dtb and passes on z7's; dmesg-clean-check.sh now also counts gpu_gx stuck WARNs and tolerates only the known overlay deferrals. Not measured on the phone yet.

Sources
: linux-gpucc-msm8998-gx

About
: walleye-first-fastboot-boot


<a id="walleye-z7-tried"></a>
### walleye-z7-tried

Date
: 2026-11-18

Brief
: z7 once from slot b: dmesg-clean-check passes - no gpu_gx WARN, no smmu deferral, no phandle line; dmesg 323 lines (z6: 590)

Question
: Is the z7 dmesg (adreno_smmu disabled) free of the gpu_gx WARN and the 5040000 smmu deferral?

Found
: z7 (boot-z7.img sha256 2dc6ff0e...) once from slot b, z6 recipe (host stty loop, banner capture 20 s, plain background reader): gadget 1d6b:0104 at 18 s; banner-loop-check passes (loop started=yes starts=1); reader 15 answers, dmesg 323 lines; dmesg-clean-check pass (devices_deferred only known overlay nodes, no gpu_gx WARN, no -110, no phandle line); pmic-dmesg-check pass (spmi 0-00..0-03). Still: psci 'failed to set PC mode: -3', misaligned image Firmware Bug; no drm, no power_supply class (no debugfs, so devices_deferred was the reader's can't-open fallback). Battery 4376 mV before, 4385 mV after. Phone back as Android on slot b by itself; adb reboot bootloader showed flags a and b successful, none unbootable; left via fastboot reboot. Nothing flashed.

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-19-z7-try1/


<a id="walleye-c2-built"></a>
### walleye-c2-built

Date
: 2026-11-18

Brief
: c2 built: z7 with the charger kernel (SMB2 charger, rradc built in) and the dtb with charger + 2700 mAh/4.4 V battery nodes; 29 checks ok, rebuild identical

Question
: Can the charger work of c1 be put on the z7 base, so its try is read through the command loop?

Found
: build/build-c2.sh takes z7's image (z6 command-loop ramdisk, header, cmdline, AVB footer) and changes only the kernel Image.gz (c1's: CHARGER_QCOM_SMB2=y, QCOM_SPMI_RRADC=y, config otherwise z2's) and the dtb (current dts: adreno_smmu off, charger okay, simple-battery 2700 mAh / 3.4-4.4 V / 50 mA, clock_gcc symbol on the real gcc). A check counts that the dtb differs from z7's only by the charger status, monitored-battery and the battery node. Failing first on a kernel dir without the charger (z2's out). boot-c2.img sha256 262d6a2c69658ff9167e710a61adc624a5aec7752a8b46ad68a1af6417d6d86c; dtb 40d19254033856de5af6c2289e2c927b9139baec6eafa4769e828cb9d55ed39e; rebuilt byte for byte; AVB verifies.

About
: walleye-first-fastboot-boot


<a id="walleye-c2-tried"></a>
### walleye-c2-tried

Date
: 2026-11-18

Brief
: c2 once from slot b: command loop up, dmesg 324 lines; charger@1000 deferred - supplier tps61099 has no driver; no power_supply class; charger-check fails

Question
: Does pmi8998's charger probe on c2, and is online 1 with the cable in?

Found
: c2 (boot-c2.img sha256 262d6a2c...) once from slot b via fastboot boot, z7 recipe (host stty loop, 20 s banner capture, plain background reader): gadget 1d6b:0104 at 18 s, banner-loop-check passes (starts=1), reader 15 answers. charger-check.sh FAILS: no power_supply class at all. dmesg: 'platform 800f000.spmi:pmic@2:charger@1000: deferred probe pending: platform: wait for supplier /soc@0/tps61099/ti,tps61099' - the dtb's supply link to the TPS61099 boost node (added by the stock overlay) has no driver, so the SMB2 driver never probes; rradc not checked separately. Battery 4376 mV before and after (Android). Phone back as Android on slot b by itself (adb up); fastboot showed flags a and b successful, none unbootable, current-slot b; left via fastboot reboot. Nothing flashed. Next: charger's dts must not wait on tps61099 (drop or stub the supply link / fw_devlink) - a dts choice for the coordinator, then c3.

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-19-c2-try1/


<a id="walleye-c3-built"></a>
### walleye-c3-built

Date
: 2026-11-18

Brief
: c3 built: c2 with only the command line changed (fw_devlink=permissive added); 8 checks ok, rebuild identical

Question
: Can c3 be made from c2 changing nothing but the command line?

Found
: build/build-c3.sh unpacks c2, repacks with the same kernel blob, ramdisk, header fields and size, cmdline = c2's + ' fw_devlink=permissive', and the AVB footer with c2's salt and props. Checks count: kernel and ramdisk equal c2's byte for byte, header equal but the cmdline, AVB info equal but digest and sizes, footer verifies. Built through lpoco-lab job start, log read. boot-c3.img sha256 d8d975650bc570833f21989b584feda4eac5bca387972c456fb52e541011a401; rebuilt byte for byte.

About
: walleye-first-fastboot-boot


<a id="walleye-z8-tried-no-pmic-wdt"></a>
### walleye-z8-tried-no-pmic-wdt

Date
: 2026-11-18

Brief
: z8 once from slot b: command loop up, but no PMIC watchdog device: only the apps wdt 17817000 exists; pm8998 pon never bound (qcom-pon is =m, ramdisk has no modules)

Question
: Does z8's pm8998 PMIC watchdog bite unpetted (item walleye-pmic-wdt-proof)?

Found
: z8 (sha 797778f2...) booted from memory on slot b. /sys/class/watchdog has only watchdog0 = 17817000.watchdog (qcom_wdt). DT has pon@800/watchdog okay + wakeup-source; pm8916-wdt driver registered (=y) but the pon parent has no driver bound: CONFIG_POWER_RESET_QCOM_PON=m and qcom-pon.c populates its children. Fix =y (z9). Nothing armed or flashed.

About
: deep-sleep


<a id="walleye-z9-built"></a>
### walleye-z9-built

Date
: 2026-11-18

Brief
: z9 built: z8 with CONFIG_POWER_RESET_QCOM_PON=y (qcom-pon populates the PMIC watchdog child); 28 checks ok; sha256 de051922...

Question
: Why was no PMIC watchdog on z8, and what image has one?

Found
: build-kernel.sh and walleye.config now require POWER_RESET_QCOM_PON=y; build/build-z9.sh = build-z8.sh with the config-diff check allowing that line; images-z9/boot-z9.img sha256 de051922417e4f039fda4fb82ce1d9de485116f323f6009fe879ff7fbfdfe521.

About
: deep-sleep


<a id="walleye-z9-tried-pmic-wdt-bites"></a>
### walleye-z9-tried-pmic-wdt-bites

Date
: 2026-11-18

Brief
: z9 from slot b: PMIC watchdog (watchdog1, pon@800 child) bit unpetted, phone gone 20 s after arming for 20 s - but it did not come back on USB afterwards (needs hands)

Question
: Does pm8998's PMIC watchdog bite unpetted (test pmic-wdt-bites)?

Found
: tests/host/pmic-wdt-bites.sh: dry run pass (watchdog1 under spmi; kernel exposes no identity/pretimeout/bootstatus attributes, so found by sysfs path). First armed run failed (busybox watchdog without -F forks and keeps petting: no bite in 60 s, the test seen failing); with -F: pass, gone 20 s after arming for 20 s. Afterwards no USB device at port 3-2 for 10+ minutes (non-bite tries return to Android in ~75 s): the bite left the phone off or hung; fastboot and adb absent. Needs the author's hands: hold power ~15 s.

About
: deep-sleep


<a id="walleye-dtbo-overlay-id-how-it-stands"></a>
### walleye-dtbo-overlay-id-how-it-stands

Date
: 2026-11-18

Brief
: Walleye's bootloader selects dtbo entry 3 (id 0x1bc rev 3, MP1) itself; taimen's 2704 is not walleye's; whether a missing id refuses a boot is not known yet

Question
: Which dtbo overlay id does walleye's bootloader need before a mainline kernel boots, and can the vendor-overlay nodes be dropped?

Found
: Every walleye boot (control and our dtbs z6, c2, z7) carries androidboot.dtbo_idx=3 set by the bootloader: id 0x1bc rev 3, from hw-revision MP1. Taimen's 2704 (0xa90) is entry 12, another board's. Our dtb boots with that overlay merged, so the id is known and present. Not measured: boot with the id absent; only a dtbo write tests it, and the stock image is kept for restore. Vendor-overlay nodes in the dmesg go only with a replacement dtbo holding one empty 0x1bc rev 3 overlay: a keeper try.

Sources
: kcxt-dtbo-wahoo-mainline

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-19-dtbo-id/


<a id="walleye-c3-tried"></a>
### walleye-c3-tried

Date
: 2026-11-18

Brief
: c3 once from slot b: charger probed with fw_devlink=permissive, type USB, online 1 (charger-check pass); then the phone stayed in c3, silent, after the reader's reboot -f

Question
: Does pmi8998's charger probe on c3 (c2 + fw_devlink=permissive), and does the phone return by itself?

Found
: c3 (sha256 d8d97565...) booted from fastboot at 15:12, gadget 1d6b:0104 at 18 s, reader passed (16 answers, dmesg 319 lines, kept outside git in ~/lab-material/walleye/c3-try1). tests/host/charger-check.sh: pass walleye-charger-smb2 - charger probed, type USB, online 1 (one cable state only; follows-the-cable not shown). So fw_devlink=permissive is enough to probe it; next c4 (tps61099 as a fixed regulator, item walleye-charger-supplier). But the phone did not return as Android: after the reader's final reboot -f and the init's own 180 s self-reboot it was still on USB as 1d6b:0104 at 15:26, shell silent to a written command, no adb. c2 returned by itself. Nothing flashed, slot b active. Not known whether it recovers slowly (compare the z9 bite: back after more than 10 minutes) or needs the author's power hold.

About
: walleye-first-fastboot-boot


<a id="walleye-pmic-bite-reset-type-how-it-stands"></a>
### walleye-pmic-bite-reset-type-how-it-stands

Date
: 2026-11-18

Brief
: PMIC bite power-off: qcom-pon is not the cause; vendor never sets the WD S2 type; only a register read settles which of three causes

Question
: What reset type does the PM8998 watchdog bite perform and why did z9's bite power the phone off?

Found
: Question: what reset type does the PM8998 S2 stage (the watchdog's bite) perform, and why did z9's bite power the phone off?
Read from sources (no phone touched):
1. Hypothesis (b) of the coordinator, "qcom-pon overwrote the type", is ruled out: mainline qcom-pon.c v7.3 writes only 0x8f (soft reboot spare) and populates children; it never writes 0x56, 0x5a, 0x5b or 0x57.
2. The series writes S2_CTL (0x56) = 0x07 (HARD) at probe, plain write. The vendor kernel (walleye's own GPL driver) never writes 0x56 at all: it toggles only the WD enable bit in S2_CTL2 (0x57). The vendor's reset type for PS_HOLD goes through 0x5A (type) / 0x5B (enable, on gen2) with enable cleared first and a 500 us wait, no SEC_ACCESS unlock. So the vendor leaves the WD S2 type to the PMIC default / the bootloader (PBS/SBL): what it is on walleye is not in any source, only in the register.
3. Type encodings agree: WARM 0x01, SHUTDOWN 0x04, HARD 0x07 (vendor header), same as the series' constants. HARD "resets the MSM and all PMIC peripherals", WARM "the MSM but not all PMIC peripherals". Whether a HARD reset ends in a restart on PM8998 depends on a power-on trigger after the rail cycle; the sources do not say, so a HARD type that powers the phone off with nothing to turn it back on is plausible (a hard reset is a power-off followed by a re-trigger; the 'z9 off the bus' fits a PMIC that cycled and did not re-trigger, but also fits one that restarted into a boot that never enumerated USB).
4. 'Off the USB bus' is not 'powered off': the record has no current, LED or screen evidence. The second boot the phone made (if any) would show as an slot change or a POFF reason; only a register read settles which.
So: three causes stay open (write did not take or read back wrong; HARD does not self-restart on this PMIC; it restarted into a boot with no USB). One cheap, safe phone read separates them and no bite is needed: read 0x56,0x57,0x5a,0x5b,0xc5 (and 0x54,0x55) before arming (the spmi regmap debugfs, if z9 has it, else a readback in the ramdisk's command loop). The reading also shows what the bootloader set before the series wrote 0x07 (read before the driver probes is impossible from Linux; read the value in an image without the series' write, i.e. z8's dtb with the wdt node disabled, or note that the probe write comes first).
Not proven by the bite: the series bites (it does: pmic-wdt-bites, 20 s); its reset type is a board/PMIC setting the series sets to HARD as its own default for pm8916 - the 'power off' is not the series' fault, but the series' hard-coded HARD is a board choice that should become a property (qcom,s2-reset-type style) or stay for pm8916 only: an upstream question once measured.

Sources
: lineage-wahoo-qpnp-power-on,lineage-wahoo-qpnp-power-on-h,pmic-wdt-series-pm8916-wdt,mainline-qcom-pon-v7-3

About
: deep-sleep


<a id="walleye-c4-built"></a>
### walleye-c4-built

Date
: 2026-11-18

Brief
: c4 built: c2 with only the dtb changed - the TPS61099 boost as a fixed regulator on pm8998 gpio 5, the overlay's driverless /soc@0/tps61099 disabled; default fw_devlink; 26 checks ok, rebuilt same

Question
: Can the charger's supplier link be met in our dts, without fw_devlink=permissive, from the facts of the phone's running fdt?

Found
: Facts (vfa try fdt + the dtbo entry 3, read with dtc): the vendor overlay (fragment 111) adds /soc@0/tps61099 {compatible ti,tps61099; enable-gpios = pm8998_gpios 5 0; child ti,tps61099 regulator-name tps61099-vbus} and fragment 112 points the charger's external-vbus-supply at that child. The overlay merge overwrites a compatible we set on that node, so the regulator cannot sit at /soc@0/tps61099. Our dts therefore has a regulator-fixed of its own at /regulator-tps61099-vbus (gpios pm8998 5 active high, no boot-on: driven low at probe) and marks /soc@0/tps61099 status disabled (the overlay sets none); kernel drivers/of/property.c of_link_to_phandle adds no fwnode link when the supplier or an ancestor without a device is unavailable, so the charger's wait is DROPPED, not met; the charger's external-vbus-supply still names the overlay's child and qcom_smbx asks for no regulator, so the new regulator has no consumer yet. The merged dtb (fdtoverlay with the dtbo entry) keeps both. build/build-c4.sh (run by build/job-c4.sh through lpoco-lab job start, log read from the journal): c2's image with Image.gz, ramdisk, header (command line without fw_devlink), size and AVB footer equal, only the dtb changed; the dtb is built in the pristine v7.3 tree from our dts without the PMIC-watchdog block (z8's change, not c2's); 26 checks ok, the dtb diff against c2's counted to the regulator and the disabled node. boot-c4.img sha256 773fa74d4a6acd8f5c3f4518b44e254ad01f926f43877cdc141dd3d614429692; dtb 3ef2a2108b608c16d276ef60c474b2c0b4c95ea56cf2b7eb0499473160839b9c; rebuilt byte for byte (first build of the gpio spelling's twin). programmer review: claims hold; gpio spelling changed to gpios. Not shown yet: that the charger probes on it (the try).

About
: walleye-first-fastboot-boot


<a id="walleye-c3-hang-how-it-stands"></a>
### walleye-c3-hang-how-it-stands

Date
: 2026-11-18

Brief
: c3 hang: the SoC never left the USB bus, so no reset ran; the only visible change from c2 is the charger probe; the way back is a restart gate and a PMIC-side deadman

Question
: Why does c3 (c2 + fw_devlink=permissive, charger probed) not restart where c2 did, and what restart path must be proved before an image that probes the charger is used for a long try?

Found
: READ from the host journal, the c2 and c3 materials and Linux v7.3 source; nothing ran on the phone. MATERIAL: c2-host-journal.txt, c3-host-journal.txt (host `journalctl -k`, CET = Z+1).
FACTS. (1) c2 control: gadget 1d6b:0104 enumerated 14:40:17, USB disconnect 14:43:17 = exactly 180 s later (the init's own self-reboot: 90 beats of 2 s), Android (18d1:4ee7) back at 14:43:37. The same init (init-z6) and the same psci SYSTEM_RESET therefore work when the charger is deferred. (2) c3: enumerated 15:13:50, NO disconnect and no re-enumeration up to 15:42 (28+ min, device 65 still on the bus): the SoC never reset. So it is not a reboot loop (a loop shows disconnects), not a slow recovery like z9, and not 'a reset that came back wrong': nothing shows a reset was carried out. The init's 180 s self-reboot (due ~15:16:50) and the reader's reboot -f left no trace. The host's descriptors are cached, so the bus entry proves only that the USB pull-up is still on, not that the kernel answers. (3) The init is not the cause: the self-reboot is its own subshell, independent of the tty, and the identical init restarted c2. (4) c2 to c3 differs by (a) the charger probing, (b) fw_devlink=permissive. The dmesg diff (c2 vs c3) shows no new driver probe line besides the charger path (the rest is order, and the four 'sync_state() pending' lines of gcc that c3 lacks because no consumer is deferred any more); so (a) is the only visible change. (5) The smbx driver at probe (qcom_smbx.c smb_init_seq) writes: Type-C software control (the power-role mask is cleared although its comment says 'upstream facing port': UFP_EN_CMD is not set, so all role bits are 0), OTG_CFG, CHARGING_ENABLE_CMD, CHGR_CFG2, USBIN ICL options (USB51), AICL options (SUSPEND_ON_COLLAPSE cleared), pre/fast charge current (1 A cap), and its own watchdog off. It has no .shutdown, no .remove and no reboot notifier: nothing in the driver touches the reset path. c3's readings: type USB, online 1, status Full, voltage_now 0, current_now 0 (rradc gave no numbers). (6) Every reset this phone has is TZ's: psci 1.0 gives only SYSTEM_RESET (no RESET2); panic=5, reboot -f and sysrq b all end in that SMC; the kpss apps watchdog's bite is a secure-side path too and was never shown to restart this phone on its own (T3 came back as Android at 42 s, class 'alive', no marker; z9's PMIC watchdog bit and powered the phone OFF, needing hands). 'The watchdog did not bite' is therefore weak evidence: the apps wdt's bite is not proven to work here.
RANKED CAUSES (none tried). (A) The reset request stalls in TZ or the PMIC: the one thing that differs with the charger probed is the PMIC's own state (USBIN present; Type-C and charge registers written); TZ's SYSTEM_RESET programs the PMIC PON reset type over its own SPMI channel and de-asserts PS_HOLD; a wait there freezes the CPU in the SMC and, with the other CPUs stopped by the restart, leaves the USB pull-up on and the host with a silent device - exactly what is seen, and why neither watchdog helped. Needs a PMIC-side exit (hold Power ~15 s, the KPDPWR S3 reset: hands). (B) A kernel crash or hang in the charger IRQ or rradc path before the reset request, then panic=5 into the same stalled SMC; the reader's 16 answers were fine, so a late event (cable state change, AICL, bark IRQ) would be needed; open. (C) One of the Type-C role / OTG / ICL writes changes the PMIC so that a PS_HOLD reset is refused or held (charger-triggered power-on logic with an open role); a sub-case of A that the register bisect separates. REJECTED by the facts: the init blocked on a tty write (c2 same init), a slow z9-like recovery (z9 left the bus), a reboot loop (no disconnect), fw_devlink=permissive itself (no probe other than the charger appeared).
THE PSTORE can give nothing likely: a hang writes no record, and the author's power hold is a PMIC hard reset which loses DDR (research walleye-pstore-warm-reset-how-it-stands). Ask the keeper for `ls /sys/fs/pstore` once, free, but do not wait on it.
THE WAY BACK, in the order it can be proved (decision 2026-11-18-walleye-restart-gate-before-charger-try): (1) tests/host/restart-check.sh (new, host-side, from the host journal) is the gate: an image passes when the gadget leaves the bus within 200 s of enumerating; restart-selftest.sh proves it on the recorded c2 (pass) and c3 (fail) journals. (2) c5 = c4's dtb with the charger driver built as a module and NOT loaded: the control - proves c4's dtb change (tps61099 fixed regulator, pm8998 gpio 5) restarts; gate pass expected. (3) c6 = the same, the init loads the module 40 s after enumeration and the self-reboot stays at 180 s: if the gate fails here and (2) passed, the driver's probe is the cause (A or C); hands needed once. (4) only then bisect inside the driver by a module option that skips one smb_init_seq group at a time (Type-C, OTG, charging, ICL/AICL), each image gated. (5) The deadman that needs no TZ is the PMIC watchdog with S2 type HARD RESET (items walleye-pmic-bite-reset-type, walleye-pmic-wdt-readback-image, subject deep-sleep): proved on a charger-less kernel first, then armed in every charger-probing image. Until z10 reads the type, treat a bite as a power-off (z9). NOT KNOWN YET: whether TZ or the PMIC stalls; whether the kernel still answers on the bus (a root read of the usbfs control endpoint on the host, with the author's go, would tell); what the PON reason registers say after the power cycle (readable only from a kernel with the pon node bound - the z9/z10 line).

Sources
: mainline-qcom-smbx-v7-3,src-wahoo-msm-poweroff,mainline-qcom-pon-v7-3

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-18-c3-hang/


<a id="walleye-c3-hang-unproven"></a>
### walleye-c3-hang-unproven

Date
: 2026-11-18

Brief
: The c3 'hang' is unproven: one witness (lsusb) kept a stale gadget while Android may have been up

Question
: Did the Pixel 2 hang in c3 for 44 minutes, or did the host keep a stale enumeration of our gadget?

Found
: Correction of lab research walleye-c3-hang-why (PR 250) and of the keeper's 'hung' call (PR 246). Facts from the host journal and sysfs: the c3 gadget (dev 65, serial walleye-first-boot) enumerated at 15:13:50 (local) and stayed on the bus until 15:57:09; Android (18d1:4ee7, dev 66, adb 'device product:lineage_walleye') enumerated at 15:57:12, 3 s later; the author says he did not reboot it and saw LineageOS on the screen throughout. Three seconds is far too short for a boot into Android, so either the phone had been in Android for some time with the host keeping a stale enumeration of our gadget (a USB host only drops a device when it sees the disconnect; a device that stops answering without releasing its pull-up stays listed), or the phone restarted much earlier and Android sat in a state the host did not list until something (a touch, a mode change of the USB configuration) made it re-enumerate. The record 'c3 never left the bus for 28+ min, so the SoC never reset' is therefore NOT PROVEN: it rests on lsusb alone, one witness. What the lane knows: the gadget stayed listed 44 minutes; adb never listed the phone in that time; the author saw Android on the screen (a command-mode panel also keeps its last frame, so the screen alone proves nothing either); the phone is in Android now. What the lane does not know: when the phone left c3 and whether the reset worked at 180 s as c2's did. The restart gate (decision 2026-11-18-walleye-restart-gate-before-charger-try) stays as a cheap check but its premise 'c3 hangs the phone' is withdrawn until the gate itself (restart-check.sh reading adb, fastboot and the tty beat, not lsusb alone) measures it. Also: 18d1:d001 'Nexus 4 (fastboot)' on bus 3 port 3-1 is NOT unknown: sysfs says product 'Qualcomm SM7150 Device', serial postmarketOS - it is surya's gadget (the other lab phone, on its own lease), listed under the generic vendor id's name.

About
: walleye-first-fastboot-boot


<a id="walleye-c5-built"></a>
### walleye-c5-built

Date
: 2026-11-18

Brief
: c5/c6 built: c4 with the charger as a module (qcom_smbx.ko in the ramdisk), loaded only when the command line says walleye.charger_after=SECONDS (1..120); 40 checks ok, rebuild identical, reviewed

Question
: Can one image serve as c5 (module never loaded) and c6 (module loaded 40 s after the gadget bound), the command line deciding, so a gate fail isolates the charger probe?

Found
: build/build-c5.sh takes c4's image (dtb, header, size, AVB footer) and changes only the kernel (c2's config with CONFIG_CHARGER_QCOM_SMB2=m, built by job-c5.sh in the pristine v7.3 tree; rradc stays =y), the ramdisk (z6's packing, byte-equal to c4's with init-z6; plus /lib/modules/qcom_smbx.ko and init-c5) and, for c6 only, the command line + walleye.charger_after=40. init-c5 = init-z6 plus one block right after the bind line (checked by diff hunk): it loads the module only with the argument (1..120 s: the bind waits at most 30 s and the self-reboot is at 180 s) and only when the gadget is bound; tests/host/c5-loader-selftest.sh measures that on the host. Checks count: config differs from c2's in one line; module vermagic equals the kernel release (7.3.0-dirty), no module dependencies; Image.gz without the charger string; c5 and c6 equal but the command line; AVB verifies. boot-c5.img sha256 5a566d70b2646b9fb3a2527768b8ebbd7193ce3dea92fe15e61838f4056bd520; boot-c6.img 774b20f0ee0374bf3c7e2874067f4958442a8c8fc891356825529cbb429f334b; both rebuilt byte for byte; in ~/Projects/walleye-build/images-c5. c5's command line is c4's (no argument), so c5 differs from c4 in kernel config and ramdisk only. Reviewed by the programmer subagent: the placement check, test /tmp use and the 150 s cap were its findings, fixed.

About
: walleye-first-fastboot-boot


<a id="walleye-c5-tried"></a>
### walleye-c5-tried

Date
: 2026-11-18

Brief
: c5 once from slot b (module not loaded): gadget 1d6b:0104 up at 18 s, left the bus at exactly 180 s, Android back; restart-check passes

Question
: Does c4's dtb alone restart the phone (c5: charger module not loaded)?

Found
: boot-c5.img booted from memory from slot b, battery 4376 mV. Enumerated 1d6b:0104 (walleye-first-boot) 18 s after the boot; the init's 180 s self-reboot took the phone off the bus at 16:04:32+180 s and it returned as Android (slot b, a and b successful, nothing flashed, 4378 mV). tests/host/restart-check.sh on the host journal: pass, 180 s. So the c4 dtb (tps61099 modelled as a fixed regulator) restarts: the restart gate is met for the no-charger-probe image; c3's hang came from the charger probe. Next: c6 (module loaded 40 s after enumeration) is the step that isolates the probe.

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-18/


<a id="2026-11-18-walleye-phone-state-three-real-outputs"></a>
### 2026-11-18-walleye-phone-state-three-real-outputs

Date
: 2026-11-18

Brief
: phone-state.sh on the real phone: android (adb device, usb 18d1:4ee7), fastboot (listed, 18d1:4ee0), mainline-answering (banner2 gadget 1d6b:0104, tty banner)

Question
: What does phone-state.sh print on the real walleye in Android, fastboot and our gadget?

Found
: Android: witness adb device, fastboot none, usb pixel:18d1:4ee7, tty n/a -> verdict android. Fastboot (after adb reboot bootloader): adb none, fastboot listed, usb pixel:18d1:4ee0 -> verdict fastboot; slots a,b both successful, unbootable no, retry 0, current b, unlocked. Mainline (fastboot boot now of images-banner2/boot-banner2.img from slot b, nothing written): left fastboot after 15 s, back as USB 1d6b:0104 after 18 s; usb gadget, tty banner -> verdict mainline-answering. Read only on the phone.

About
: walleye-first-fastboot-boot


<a id="walleye-z10-built"></a>
### walleye-z10-built

Date
: 2026-11-18

Brief
: z10 built: z9 plus an init that reads the PON registers into the banner and a command (reads only); 27 checks ok; sha256 3485e89b...

Question
: How can the PON watchdog registers reach the log channel that works, when the debugfs reads through the command loop came back blank?

Found
: The z9 test guessed the regmap name (pmic-spmi, dir 0-00) and scanned nothing it could name; z10's init lists every regmap, reads the seven registers of each that has them, one fixed-width line each through the registers file (the kernel reads only from the file position), and prints them where the banner already works (WALLEYE-BANNER-PON beat=N [pon-regs 0x54=.. 0x55=.. 0x56=.. 0x57=.. 0x5a=.. 0x5b=.. 0xc5=.. src=[REGMAP]]), also on the command pon-regs; when none has them it says pon-regs none regmaps=[names] dbgfs=[yes|no], so a miss names the maps. Reviewed by the programmer subagent: a full 65536-register scan per poll was replaced by one-line reads, an all-XX map stopped counting as read, a stacked debugfs mount guarded. Not tried on the phone: the keeper's item walleye-pmic-wdt-z10-read-pon-regs.

Sources
: pmic-wdt-series-pm8916-wdt,lineage-wahoo-qpnp-power-on

About
: deep-sleep


<a id="walleye-z10-tried-pon-regs-not-read"></a>
### walleye-z10-tried-pon-regs-not-read

Date
: 2026-11-18

Brief
: z10 once from slot b: booted, command loop up, but banner stayed 'pon-regs not read yet' for 60+ s; test failed, nothing armed

Question
: What do the PON S2 registers read, from z10's banner?

Found
: z10 booted from memory (fastboot boot now), ttyACM0 came up, banner beats to 25 (up 60 s) all said 'WALLEYE-BANNER-PON [pon-regs not read yet]'. The test script ran only after the boot, 40 s listen, no line with registers: fail. A hand-typed pon-regs on the tty was garbled by banner output (WALLpon-regs), so the command's answer is untried. Phone fell back to Android on slot b by itself (init reboots at 180 s), adb up, flags unchanged. Nothing armed, nothing flashed. Next: find why init-z10 does not read (regmaps? read happens at which step?) - read the init's step list; run the test script in parallel with the boot, with the command sent as one write.

About
: deep-sleep


<a id="walleye-z11-built"></a>
### walleye-z11-built

Date
: 2026-11-18

Brief
: z11 built: z10 with UFS host and QMP phy built in, ufshc/ufsphy okay (l20/l26/s4 rails), init-z11 lists the LUNs and reads the boot header; reads only

Question
: Can the init list the UFS LUNs and partitions of the Pixel 2 and read its own boot.img header without a write, from one image?

Found
: Built, not tried. images-z11/boot-z11.img sha256 1d84e4675cc7e3b86b7683561c37b2a987cc98de32988838ffa439401e8aba7d (initramfs-z11.cpio.xz ead154de..., dtb 76403f05...). Kernel: v7.3 + pmic-wdt series (tree wt-k-z8), config + SCSI_UFS_QCOM=y, PHY_QCOM_QMP=y, PHY_QCOM_QMP_UFS=y (defconfig has them =m, the initramfs has no modules). Dts: rails l20 2.96 V (vcc), l26 1.2 V (vccq, hba, phy pll l2), s4 1.8 V (vccq2), phy l1 - values of mainline's OnePlus 5 file, same SoC and RPM regulators. Ramdisk init-z11 = init-z10 + /bin/ufs-lsblk (hosts, LUN vendor/model/rev, partition GPT names and sizes from sysfs) and /bin/ufs-hdr NAME (one dd of 48 bytes, the Android header fields), both banner (WALLEYE-BANNER-UFS) and commands. The init also sets every disk read-only in the kernel (blockdev --setro) and keeps refreshing the list until it is stable. Header, command line, AVB footer, size 32 MiB are z10's; ramdisk packing proved equal to z10's. 60+ build checks ok, host selftest ufs-lsblk-selftest ok. Not known yet: which UFS card the phone holds; Sony's yoshino keeps UFS off for a card that needs quirks before probe (bootloader erased after probe) - for the Pixel 2 only the wahoo GPL tree (kcxt, 5.17) is known to have used UFS; that is inference, not measured here.

Sources
: linux-msm-mainline-status

About
: walleye-first-fastboot-boot


<a id="walleye-ufs-hazard-verdict"></a>
### walleye-ufs-hazard-verdict

Date
: 2026-11-18

Brief
: Pixel 2 UFS is Hynix 64GB, the maker Sony's quirks single out; mechanism of the yoshino erase unpublished; no way back if the bootloader goes; z11 needs the author's word

Question
: Can probing the Pixel 2's UFS damage the bootloader (the Sony yoshino failure)?

Found
: Android says 64GB Hynix (model/fw unreadable without root). Sony yoshino: probe without quirks erased the bootloader; the downstream fix is NO_PURGE (two Hynix models, one Samsung), EXTEND_SYNC_LENGTH (all Hynix), AVAILTXDATALANES=1; nobody published why. Our 7.3 tree applies only HOST_PA_SAVECONFIGTIME and DELAY_BEFORE_LPM for Hynix; nothing in the driver sends purge by itself (only ufs_bsg), the probe sends reset, link startup, NOP, fDeviceInit, descriptor reads, power-mode change, SCSI scan. OnePlus 5 proves MSM8998 UFS on mainline for its card. Failure mode: bootloader gone, EDL not known reachable; a Google bootloader.img helps only while fastboot lives. Chance: not zero, unknown; not measured.

Sources
: src-sony-ufs-quirks-forward-port,src-yoshino-dtsi-ufs-disabled,src-sony-bugtracker-799,src-oneplus5-ufs-mainline,src-kumano-ufs-quirks-thread

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-18-ufs-hazard/


<a id="walleye-z12-built"></a>
### walleye-z12-built

Date
: 2026-11-18

Brief
: z12 built: z11 with only the kernel changed (Hynix UFS quirks); sha256 f959c448; not tried; review found the purge guard misses ufs_bsg

Question
: Can our 7.3 kernel carry Sony's Hynix UFS quirks, in a z11-identical image?

Found
: Kernel topic/ufs-hynix-quirks 12dca401a on e123d3bff: NO_PURGE, EXTEND_SYNC_LENGTH (G1-3 = 0x48), ONE_TX_LANE on SKHYNIX ANY_MODEL in ufs_qcom_dev_fixups. z12 = z11 with only Image.gz changed (build-z12.sh, checks ok); images-z12/boot-z12.img sha256 f959c44868200c9a4056e5f6ffa56679e42b24a98f64f8337c87b8f791c74f41; never run. Programmer review: (1) the purge guard sits in ufshcd_query_flag, but nothing in the tree sends fPurgeEnable except raw UPIU from userspace via ufs_bsg, which bypasses it - the guard protects nothing yet; (2) blanket for every Hynix on every ufs-qcom SoC; (3) one lane cuts TX only, link ends asymmetric, Sony's behaviour unverified; (4) PA_AVAILTXDATALANES is read-only per spec, likely a no-op, return values dropped; (5) header comment states the mechanism as fact; (6) build script greps the working tree, no check tying the Image to the commit. Lane and sync-length order is right (apply_dev_quirks runs before the power-mode change; lane_tx override takes effect).

Sources
: src-sony-ufs-quirks-forward-port

About
: walleye-first-fastboot-boot


<a id="walleye-ufs-card-identity-2026-11-18"></a>
### walleye-ufs-card-identity-2026-11-18

Date
: 2026-11-18

Brief
: Walleye UFS card: vendor Hynix known; model and firmware not obtainable without root (shell-user routes tried)

Question
: What are the model and firmware revision of walleye's UFS card, without probing it from our kernel?

Found
: ro.boot.hardware.ufs=64GB,Hynix is all a non-root read gives; sysfs scsi attrs, /proc/scsi, ufshc sysfs and dmesg are denied; no public page names the card; Google bootloader.img carries no inquiry data. Left to the keeper: fastboot getvar, or a root shell in recovery reading /sys/block/sda/device/{model,rev}. Hynix vendor alone is enough to apply Sony's Hynix quirks (sync length) first.

About
: walleye-ufs-card-identity

Material
: research/walleye-ufs-card-identity/2026-11-18/


<a id="walleye-ufs-card-identity-not-readable-stock"></a>
### walleye-ufs-card-identity-not-readable-stock

Date
: 2026-11-18

Brief
: UFS card model/firmware is not readable from stock Android shell or fastboot getvar all; only ro.boot.hardware.ufs=64GB,Hynix; needs recovery root

Question
: Can the UFS card's model and firmware be read without our kernel probing it?

Found
: Android shell (uid shell, no su): /sys/block/sda/device/{model,rev,vendor} permission denied, /proc/scsi/scsi denied, ufshc sysfs path absent; props give only ro.boot.hardware.ufs=64GB,Hynix and bootdevice 1da4000.ufshc. Fastboot (bootloader mw8998-003.0085.00) getvar all lists partitions, slots, battery, avb - no UFS model, vendor or firmware variable. Phone returned to Android slot b, nothing flashed. Remaining way: a root shell in recovery, which needs a recovery image we do not have; ask coordinator.

About
: walleye-first-fastboot-boot


<a id="walleye-z13-built"></a>
### walleye-z13-built

Date
: 2026-11-18

Brief
: z13 built: z11 with only the kernel changed (Hynix quirks, review fixes: purge refused at the UPIU send); sha256 b8348e40; not tried; programmer review done

Question
: Do the review findings of walleye-z12-built (purge guard misses ufs_bsg, unchecked writes, comments as fact, no tie to the commit) hold fixed in a z13?

Found
: Kernel topic/ufs-hynix-quirks d49d54405 (on 12dca401a): one helper ufshcd_purge_refused refuses set/clear/toggle of fPurgeEnable on ufshcd_query_flag and in ufshcd_issue_devman_upiu_cmd, judged by the UPIU's own transaction code (the programmer review showed that keying on ufs_bsg's msgcode is bypassable by NOP_OUT msgcode with a query header). Sync-length write failures are logged; the read-only PA_AVAILTXDATALANES write is dropped (lane_tx=1 in the power-mode change does it); ratelimited warning; comments say reported. build-z13.sh ties the Image to the commit (banner g d49d54405f11, -dirty only from our dts Makefile lines, ufs files clean and no untracked) and counts the guard in the source; all checks ok. images-z13/boot-z13.img sha256 b8348e40182e93f1f6c575abdcf586fc6ff91ebaed68bd0a9ecf51f2522cb89f; never run. Not measured: the guard's behaviour (checks count source text; no test calls the raw path); advanced RPMB purge (UFS_RPMB_PURGE_ENABLE) is not covered and not known to matter; blanket for every Hynix on every ufs-qcom SoC (finding 2) and Sony's lane behaviour (3) stay open; the fixup commit should be squashed into 12dca401a before any upstream.

Sources
: src-sony-ufs-quirks-forward-port

About
: walleye-first-fastboot-boot

Supersedes
: walleye-z12-built


<a id="walleye-ufs-card-identity-root"></a>
### walleye-ufs-card-identity-root

Date
: 2026-11-18

Brief
: Pixel 2 UFS card is SK hynix H28U74301AMR fw D003, 64 GB, spec 0x1002, HS-G3 2 lanes; health descriptor reads zeros

Question
: Which UFS card and firmware does the Pixel 2 carry, read-only with adb root?

Found
: sysfs: vendor SKhynix, model H28U74301AMR, rev D003; 6 LUNs (LUN0 124674048 sectors, about 64 GB; bBootEnable=1) plus 3 well-known LUNs. Device descriptor (debugfs ufshcd0/dump_device_desc): wSpecVersion 0x1002, wManufactureID 0xad01 (SK hynix), wManufactureDate 0x170a, bNumberLU 6, bNumberWLU 4. Host: ufshcd-qcom 1da4000.ufshc, QC ICE 3.0.65; vendor kernel links PWM G1 1 lane then FAST G3 2 lanes rate B; host_regs VER 0x210 (UFSHCI 2.1). Health descriptor dump read zeros (not exposed), so wear is unknown. Boot arg androidboot.hardware.ufs=64GB,Hynix. Nothing written; serial omitted. Fits decision 2026-11-18-walleye-hynix-quirks-in-the-fixups-table. The UFS-probe decision is not made here: it goes to the top coordinator via the walleye coordinator.

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-19/


<a id="walleye-z14-built"></a>
### walleye-z14-built

Date
: 2026-11-18

Brief
: z14 built: z7 with only the ramdisk changed: ECM beside the ACM console, usb0 172.16.43.1, DHCP lease, telnetd; sha256 c2e616f8; reviewed; not tried

Question
: Can the proven z7 image carry USB networking (ECM) without touching the ACM console, built and checked before a try?

Found
: z14 = z7's boot image with only the ramdisk changed (kernel+dtb, header, command line, AVB footer z7's byte for byte; z7's kernel has the CDC ECM function). init-z14 = init-z6 plus an ecm.usb0 function in the ACM configuration (dev_addr/host_addr written before the bind, the mainline way), then in a subshell: usb0 172.16.43.1, udhcpd (one lease, 172.16.43.2), telnetd bound to 172.16.43.1. The ACM console and command loop are untouched, so a network failure leaves z6's shell. 28 checks ok, programmer review done (devpts mount added), rebuild identical; sha256 boot-z14.img c2e616f872328b1a28df9ff37903796579e078a7a7ea2f66195a928beee64238, initramfs-z14.cpio.xz 37e61b1b4e16ba7801d8cbb1ae6ed188e9671485bb5c770d1c558c3a664bc2d4 (~/Projects/walleye-build/images-z14). Built only, not tried. The proof walleye-gadget-up pings and talks telnet (tests/host/gadget-up.sh), not ssh: the initramfs has no sshd and no key; ssh waits for the real system.

About
: walleye-first-fastboot-boot


<a id="2026-11-18-walleye-edl-way-back"></a>
### 2026-11-18-walleye-edl-way-back

Date
: 2026-11-18

Brief
: No known way back from an erased Pixel 2 bootloader: EDL appears when the chain breaks, but no Google-signed MSM8998 firehose programmer is public

Question
: Is there a known way back from an erased bootloader on the Pixel 2 (EDL, test points, recovery)?

Found
: EDL 9008 is reached by Pixel 2s with a broken chain (several reports, Sahara HWID 0x0005e0e1, PK hash 7489217...), but recovery needs a firehose programmer signed to that hash; bkerler (2021): none released or leaked for Pixels; ~200-loader survey lists none; threads 2018-2025 end without a fix; Google's repair tool is Pixel 3+; no public test points for walleye. Verdict: no known way back, fairly sure. Preparable at no risk: read-back of xbl_a/b (4,149,248 B each, boot LUNs) and the rest of the boot chain as mode-600 files with sha256.

Sources
: src-bkerler-edl-204,src-xda-pixel2-hardbrick-3920807,src-hovatek-pixel2-26042,src-xda-edl-loaders-4525079,src-androidse-sailfish-225868,src-pixelrepair-withgoogle,src-passware-qc-testpoints,src-aleph-qualcomm-edl-2

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-18-edl-way-back/


<a id="walleye-z9-recovery-unproven"></a>
### walleye-z9-recovery-unproven

Date
: 2026-11-18

Brief
: z9's recovery after the PMIC bite is unproven as 'by itself' (the author's hold is a confound)

Question
: Did the phone come back by itself after the z9 PMIC bite?

Found
: Two rows of the lab say different things about the phone after the z9 PMIC bite: the z9 row says it did not come back by itself; the c3 try row (walleye-c3-tried) says z9 came back after about 10 minutes. The facts: after the z9 bite (14:54 local) the phone was off the USB bus; the keeper (session 348f6c2b) reported later that fastboot (18d1:4ee0, slot b current, successful) appeared 'a few minutes' after its last message, '>10 min', while the author held Power about 15 s in that same window (the coordinator's relay, 14:08-14:11Z, then Android 18d1:4ee7 with adb). The record does not tell which of the two recovered the phone. So the right wording for both rows: the recovery after a PMIC bite is UNPROVEN as 'by itself'; it is known only that the phone reappeared within about 15 minutes with the author's hold in the window. This research row corrects the c3 wording: wherever a row says 'z9 recovered by itself after 10 minutes', read: not proven (the hold is a confound).

About
: walleye-first-fastboot-boot


<a id="walleye-z14-tried"></a>
### walleye-z14-tried

Date
: 2026-11-18

Brief
: z14 once from slot b: gadget up at 18 s, ECM usb0 172.16.43.1 pings, telnet answers; walleye-gadget-up passes

Question
: Does z14 bring up USB networking (ECM+telnet) beside the ACM console?

Found
: boot-z14.img sha256 c2e616f8 booted from fastboot (left fastboot 15 s, gadget 1d6b:0104 at 18 s). Host got enp10s0f3u2i2 172.16.43.2; 172.16.43.1 pings; telnet 23 gives a root shell: uname 7.3.0-dirty, usb0 up, udc a800000.usb, dmesg 329 lines, no power_supply. Banner on ttyACM0 shows step 11 telnetd. First gadget-up.sh run failed only because the lab host has no nc; the script now falls back to telnet and passes. Nothing flashed; phone returned to Android.

About
: walleye-first-fastboot-boot


<a id="walleye-ufs-android-live-readback"></a>
### walleye-ufs-android-live-readback

Date
: 2026-11-18

Brief
: Android's own UFS bring-up on walleye read-only: gear 1 slow-auto at 1.82s, then HS G3 2-lane rate B at 2.05s; Hynix H28U74301AMR D003

Question
: How does Android's vendor 4.4.302 kernel bring this UFS card up (dmesg, debugfs, sysfs, DT, config, regulators)?

Found
: Host 1da4000.ufshc/phy 1da7000/ice 1db0000. dmesg: ufs_qcom_parse_reg_info warns vddp-ref-clk absent (assumed enabled); scsi host0 at 1.786; first link gear1 SLOWAUTO, then gear3 2 lanes FAST rate B at 2.051; LUNs 0-5 plus 3 well-known, SKhynix H28U74301AMR D003. rpm_lvl 3 (SLEEP/HIBERN8). Regulators: ufshc 1800/2960/1200 mV, phy 880/1200 mV, gdsc_ufs on. Vendor config UFSHCD_QCOM+ICE built in. Health desc dump reads zeros; no quirks printed by the driver. Raw files in the material folder, serial redacted.

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-18/


<a id="walleye-z15-built"></a>
### walleye-z15-built

Date
: 2026-11-18

Brief
: z15 built: z14 with kernel (RMI4 touch built in) and dtb (touch on blsp1_i2c5) changed; sha256 a675080f; 33 checks ok, rebuild identical, reviewed; not tried

Question
: Can the Pixel 2's Synaptics RMI4 touch controller be brought up with mainline's rmi_i2c, built and checked before a try?

Found
: z15 = z14's boot image with only kernel Image.gz and dtb replaced (header, command line, ramdisk with init-z14's ACM+ECM+telnet, AVB footer z14's). Kernel: v7.3 + pmic-wdt series, RMI4_CORE/I2C/F12 =y (F01 is in the core). Dtb: touchscreen@20 (syna,rmi4-i2c) on blsp1_i2c5, irq gpio125 falling, reset gpio89, vdd=pm8998 l28 3.008 V (from bob), vio=l6 1.808 V (from s5), values of mainline's OnePlus 5 and the wahoo GPL tree. Which board revision the lab phone is (xd adds a pmi8998 power gpio) is not known yet: if the probe times out at 0x20, look there first. Panel size not set. Test: tests/host/touch-read.sh (telnet, a person touches the panel, dmesg+input devices+od of the event node) then touch-check.sh (selftest 9 ok; no touch = skip, never fail). Programmer review done: regex anchored, no-dmesg is its own fail, zero events is skip, rpm supply wiring checked. Image sha256 a675080f42a29c25e50937da3d9ee124a387c0b7f0fe52110424c85c14f66a79 at ~/Projects/walleye-build/images-z15.

About
: walleye-first-fastboot-boot


<a id="walleye-z15-part1-tried"></a>
### walleye-z15-part1-tried

Date
: 2026-11-18

Brief
: z15 once from slot b: gadget/telnet up at 18 s, but no RMI4 touch device: i2c@c179000 has compatible qcom,i2c-msm-v2 (downstream), so no mainline driver binds

Question
: Does the RMI4 controller probe on z15 (part 1, no touch)?

Found
: z15 booted once from slot b via lpoco lab fastboot boot; walleye-gadget-up passes (ping+telnet). Absent: no rmi4/synaptics dmesg line, /sys/class/input has only pm8941_pwrkey and gpio_keys, /sys/bus/i2c/devices empty, no touch irq. rmi4_i2c driver is registered (RMI4_CORE/I2C/F12 =y, I2C_QUP=y). Cause: platform device c179000.i2c has no driver; its of_node compatible is qcom,i2c-msm-v2 (the downstream name), which mainline i2c_qup does not match, so blsp1_i2c5 never probes. Suppliers (gcc, tlmm, rpm) report available; gcc sync_state stays pending due to c179000.i2c. Next: z16 with the i2c node compatible set to mainline's qcom,i2c-qup-v2.2.1 (check the controller version) and the clocks/properties it needs. Phone returned to Android on slot b, nothing flashed. Material: ~/lab-material/walleye/z15-part1 (outside the repo).

Sources
: none

About
: walleye-first-fastboot-boot


<a id="walleye-z16-built"></a>
### walleye-z16-built

Date
: 2026-11-18

Brief
: z16 built: z15 with the QUP i2c node renamed qup@c179000 so the vendor overlay no longer overwrites its compatible; sha256 05849ba7; 26 checks ok, rebuild identical

Question
: How does z16 get the mainline i2c-qup driver onto the touch controller's bus?

Found
: z15's dtb already had compatible qcom,i2c-qup-v2.2.1 at 0xc179000; the bootloader's overlay (dtbo entry 3, fragment@142) merges its own i2c@c179000 by name into it and overwrites compatible (qcom,i2c-msm-v2), clocks, clock-names, interrupts, dmas and pinctrl (fdtoverlay on z15: merged compatible qcom,i2c-msm-v2). So changing the compatible in our dtb, as the backlog item said, would have changed nothing on the phone. z16 = z15 with the node name i2c -> qup (same length; node plus the two /__symbols__ paths blsp1_i2c5 and rmi4_f12; 9 bytes differ); the overlay then adds its own driverless i2c@c179000 beside ours, and fragment@143 lands on the vendor stub i2c_5, so touchscreen@20 stays under ours. Proof: tests/host/i2c-qup-after-merge.sh fails on z15's dtb, passes on z16's (after fdtoverlay with dtbo entry 3); build/build-z16.sh 26 checks ok, rebuild identical; boot-z16.img sha256 05849ba71282898c3fc5c77c7fa4b34ffdf64504ea1014edfd809f020c358aaa, dtb fed46c5b12110838e88c7499613d12b4f622d3cab8172955407abd4c75dc6f8f; not tried on the phone.

About
: walleye-first-fastboot-boot


<a id="walleye-z16-part1-tried"></a>
### walleye-z16-part1-tried

Date
: 2026-11-18

Brief
: z16 once from slot b: i2c bus 0 and rmi4_i2c at 0-0020 appear, but probe fails -5 (set page select failed): the controller does not answer

Question
: Does the RMI4 controller probe on z16 (part 1, nobody touching)?

Found
: z16 booted once from slot b via lpoco lab fastboot boot; gadget-up passes (gadget at 18 s). Progress over z15: i2c bus i2c-0 (c179000.qup) and device 0-0020 now exist; i2c_qup irq 70 registered; rmi4_i2c bound and ran. dmesg: 'rmi_set_page: set page failed: -5', 'Failed to set page select to 0', 'probe with driver rmi4_i2c failed with error -5' (1.09 s). So no input device from touch (only event0/1, pwrkey and gpio keys). -EIO on first read means the bus works but the chip is silent: likely unpowered or held in reset (supply regulators for the touch vdd/vio, reset gpio89, or a needed delay) - the dtb's touchscreen@20 properties not yet checked against the vendor tree. Proof of walleye-try-z16-part1 not met (rmi4 lines yes, 'no failures' no). Phone returned to Android on slot b, stock kernel, nothing flashed, slots a and b successful, fastboot reachable. Material ~/lab-material/walleye/z16-part1 (dmesg.txt, probe.txt).

About
: walleye-first-fastboot-boot


<a id="walleye-ufs-android-way-compared"></a>
### walleye-ufs-android-way-compared

Date
: 2026-11-18

Brief
: Android resets the card's RST_n and runs it with one quirk and 2 lanes; z13 never resets it and adds 4 Hynix flags (1 TX lane): not a match; abl hand-over and HW version unread

Question
: How does Android bring up this exact UFS card (vendor GPL kernel + live), and does our z13 path match it? Is a probe safe enough to take back to the author?

Found
: Read: Google kernel/msm android-msm-wahoo-4.4-android11 @52750b8f (the phone runs a LineageOS 4.4.302 fork, its UFS files not read), the keeper's live readings, ours at d49d54405 (z13). Compared with scripts (PHY tables as sorted lists, quirk tables, dts props live fdt vs our dtb) and by hand (reset, power-up, link startup, power mode). Rerun: material scripts/run-all.sh.
Android: host full reset, then a hardware RST_n pulse on the card (pinctrl ufs_reset low/high 10-15 us), then HCE: PHY reset 1 ms, tables, release, serdes start, PCS ready; link startup (G1 slow-auto, RX linecfg on, core clk 150, hw clock gating, LCC 0, REG1 mask); for THIS card (H28U74301AMR) only the quirk HOST_PA_SAVECONFIGTIME applies (vendor Hynix model entries are prefixes hB8aL1.. and do not match); HS-G3, rate B, 2 lanes each way; purge never sent (live: only fDeviceInit set).
Ours differs: (1) no card reset at all: no reset-gpios, and pinctrl-msm8998 ngpios=150 while UFS_RESET is pin 153, so it cannot be described; (2) z13 adds DELAY_BEFORE_LPM, EXTEND_SYNC_LENGTH, NO_PURGE (guard), ONE_TX_LANE: Sony's workarounds for other cards (hB8aL1/hC8aL1 D001) that Android proves this card does not need; one TX lane is a link Android never ran; (3) PHY: mainline msm8998 uses the sdm845 tables; vs vendor 3.1.0 table 10 differing lines (PLL_IVCO 0x0f vs 0x07, RX_EQU_ADAPTOR_CNTRL4 0x1d vs 0x1b, ours-only TX_RES_CODE_LANE_OFFSET and RX_MODE_00), vs 3.0.0 35 lines; which table Android ran is not known yet (HW version register unread); (4) no ICE, no phy/pll loads, plain clocks instead of hw_ctl ones, no bus votes/pm-qos, extra caps (clk scaling, WB, rpm autosuspend).
Sony's three fixes appear nowhere in the vendor sequence for this card; the erase mechanism stays unpublished, so nothing shows our path safe.
Verdict: z13 does not match Android and its extra Hynix flags move it away. Matching = SAVECONFIGTIME only (keep the NO_PURGE guard), the right PHY table, ICE/loads, and a card RST_n pulse (needs a kernel change: widen tlmm gpios or pinctrl states). Even matched, the probe is not safe enough to take to the author: abl's hand-over state is unread, the erase cause unknown, no way back (EDL). Provable before any try without our UFS: on live Android with root read UFS_HW_VERSION (0xe0), the full host regs and the PHY regs, and the ufs_reset pad state. Not known yet: abl hand-over, HW version, Lineage-fork differences.

Sources
: src-google-wahoo-msm44-android11,src-kumano-ufs-quirks-thread

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-18-ufs-android-way/


<a id="walleye-ufs-android-regs-read"></a>
### walleye-ufs-android-regs-read

Date
: 2026-11-18

Brief
: Live Android UFS read (read-only): UFSHCI 2.1, HS G3 2-lane rate B, Hynix 64GB; HW_VERSION and PHY regs NOT readable (no /dev/mem)

Question
: Which UFS HW version and PHY table did Android run on the Pixel 2, and what is the reset pad state?

Found
: Read as adb root on Lineage userdebug 4.4.302, phone left in Android, nothing written, no reset, no fstrim.
Read: debugfs ufshcd0/host_regs 0x00-0x9f: CAP 0x1587001f, VER(0x08) 0x00000210 (UFSHCI 2.1), HCS 0x01000000/0x00010217 region, UTRLBA 0xf5c6d000, UTMRLBA 0xf5c7a000, UTRLRDY/UTMRLRDY set. show_hba: nutrs 32, nutmrs 8, ufs_version 0x210, no errors. power_mode: gear 3/3, lanes 2/2, FAST MODE both, rate B. dmesg: init at gear 1 SLOWAUTO, then gear 3 x2 FAST rate 2 (B) at 2.3 s. Card 64GB Hynix (androidboot.hardware.ufs), bNumberLU 6, wSpecVersion 0x1002 (UFS 2.1), wManufactureID 0xad01. ICE 3.0.65. Pin 153 UFS_RESET is MUX/GPIO UNCLAIMED in pinctrl (so the pad is left to the UFS block, not driven as a gpio).
NOT answered: UFS_HW_VERSION (3.0.0 vs 3.1.0) and the PHY registers (phy_mem 1da7000-1da7da7): this Android kernel has no /dev/mem, /dev/kmem or /proc/kcore, and its debugfs does not export them; qcom/debug-regs is a driver debug dump, left unread. The proof of walleye-ufs-android-regs is not met; item stays open.
Next: a way to read 0x1da7000.. read-only (a kernel with devmem, or lab-built reader module) - needs a decision, not tried.

About
: walleye-first-fastboot-boot


<a id="walleye-z17-built"></a>
### walleye-z17-built

Date
: 2026-11-18

Brief
: z17 built: z16 with the touch controller's pmi8998 gpio 2 power switch modelled as a fixed regulator (from l28, 20 ms) that the touch vdd-supply takes; sha256 9c272493; 29 checks ok, rebuild identical

Question
: What keeps the RMI4 controller silent on z16 (probe -5 at set_page), and does a z17 that drives its power right build?

Found
: Read from the phone's own dtbo overlay (control/dtbo.img entry 3, fragments 143 and 145): the touch node has synaptics,power-gpio = pmi8998 gpio 2, power-on-state 1 (active high), reset gpio89 active low (1 ms, then 20 ms), irq gpio125, and a switch-gpio (tlmm gpio 75) whose job is not known yet. z16 powered only the rails l28 and l6; the pmi8998 gpio 2 was never driven, so the chip had no supply and answered -EIO at set_page (research walleye-z16-part1-tried). Mainline's rmi_i2c has no power or reset gpio, so the gpio becomes a regulator-fixed (pmi8998 gpio 2 active high, vin l28, startup-delay-us 20000) that the touch node's vdd-supply takes; reset stays pulled up. z17 = z16 plus that node, its symbol and one vdd-supply line; kernel, ramdisk, header, command line, AVB footer are z16's byte for byte. build/build-z17.sh: checks ok, rebuild identical; tests/host/touch-power-after-merge.sh fails on z16's dtb, passes on z17's after the overlay merge; programmer review done, findings fixed. dts source carries the same node (not compiled against a current kernel tree here). Next look if still silent: the pin's power-source/strength (spmi-gpio leaves the bootloader default), switch-gpio 75, a reset pulse.

About
: walleye-first-fastboot-boot


<a id="walleye-z17-part1-tried"></a>
### walleye-z17-part1-tried

Date
: 2026-11-18

Brief
: z17 once from slot b: gadget up at 18 s, touch still not probed: rmi4 0-0020 defers on regulator-touch-power; spmi pmi8998@3 has no reg, so no pmi8998 gpio exists

Question
: Does the RMI4 controller answer on z17 (pmi8998 gpio 2 power switch as fixed regulator), part 1, nobody touching?

Found
: z17 booted once from slot b via lpoco lab fastboot boot now; gadget 1d6b:0104 at 18 s. dmesg: 'i2c 0-0020: deferred probe pending: i2c: supplier regulator-touch-power not ready' and 'spmi spmi-0: node /soc@0/spmi@800f000/qcom,pmi8998@3 err (-22) does not have reg property'. So the fixed regulator never registers because its gpio (pmi8998 gpio controller) never exists: the pmi8998@3 node lacks its reg (SPMI usid 3 sub-address). No rmi4 probe, no input device from touch, so proof not met (nothing failed, nothing bound). Next: give pmi8998@3 a proper reg (<0x3 SPMI_USID>) in the dts so the pmi8998 gpio probes, then retry. Phone returned to Android slot b via telnet reboot -f, then adb reboot bootloader, state read (slots a,b successful, none unbootable, current b), fastboot reboot; stock kernel, nothing flashed. Material ~/lab-material/walleye/z17-part1 (dmesg.txt, input-devices.txt).

About
: walleye-first-fastboot-boot


<a id="walleye-z18-premise-falsified"></a>
### walleye-z18-premise-falsified

Date
: 2026-11-18

Brief
: z18 'give pmi8998@3 a reg' would change nothing: the reg-less node is the overlay's, the spmi core skips it; our pmic@3 and pmic@2 have reg. Why the pmi8998 gpio is absent is not known yet

Question
: Does giving spmi pmi8998@3 a reg make the pmi8998 gpio probe (backlog walleye-build-z18-pmi8998-reg)?

Found
: Read, not run. (1) z17's own dtb has pmic@2 (pmi8998_lsid0, holds gpio@c000) and pmic@3, both with reg <usid 0>; the two 'does not have reg' lines of the z17 dmesg name qcom,pm8998@0 and qcom,pmi8998@3, which the stock dtbo entry 3 adds in downstream style (fragments under spmi_bus; already known from the z1 build; tests/host/pmic-dmesg-check.sh tolerates exactly them). (2) Linux v7.3 drivers/spmi/spmi.c of_spmi_register_devices: a child without reg logs the error and 'continue's, so it blocks no other child; pm8998's pon/pwrkey (pmic@0) did probe in the same dmesg. (3) The kernel config of z15 and on has PINCTRL_QCOM_SPMI_PMIC=y, MFD_SPMI_PMIC=y, REGULATOR_FIXED_VOLTAGE=y, GPIOLIB=y. So a reg on the overlay's node cannot make the gpio appear; naming it as ours would add a second device at usid 3 or merge by name into our pmic@3. The z17 dmesg has no line at all from the pmi8998 gpio, charger or rradc, so it is NOT KNOWN YET whether pmic@2's children bound, deferred or failed quietly. Next look: a try of z17's image whose init reads facts (devices_deferred, /sys/bus/spmi/devices, gpiochips, the regulator's deferral reason), nothing in the dtb changed; or loglevel and dyndbg for spmi and pinctrl-spmi-gpio. Item walleye-overlay-collisions (host test of every by-name collision) comes first and may show one under pmic@2. Material: ~/lab-material/walleye/z17-part1/dmesg.txt lines 270-272 and 379.

About
: walleye-first-fastboot-boot


<a id="walleye-z17-spmi-gpio-facts-read"></a>
### walleye-z17-spmi-gpio-facts-read

Date
: 2026-11-18

Brief
: z17 read-only: the pmi8998 gpio chip exists (gpiochip2, 14 GPIOs, phandle matches) yet regulator-touch-power says 'can't get GPIO'

Question
: Why is the pmi8998 gpio chip absent on z17?

Found
: z17 once from slot b (fastboot boot now; gadget 1d6b:0104 at 18 s), read only over the network shell (telnet 172.16.43.1). Nothing written but debugfs mount.
Facts: the pmi8998 gpio chip EXISTS: gpiochip2 = 800f000.spmi:pmic@2:gpio@c000, 14 GPIOs (gpiochip1 = pm8998 pmic@0, 26 GPIOs; gpiochip0 = tlmm 150). spmi devices 0-00..0-03 all bound to pmic-spmi. dmesg: 'qcom,pm8998@0' and 'qcom,pmi8998@3' nodes 'err -22 does not have reg' (stray vendor-style nodes; the real nodes are pmic@N). The touch regulator's gpios = <0x60 2 0>, and phandle 0x60 is pmi8998_gpios (pmic@2 gpio@c000), i.e. the existing chip. Yet devices_deferred says 'regulator-touch-power  reg-fixed-voltage: can't get GPIO' and 'i2c 0-0020: supplier regulator-touch-power not ready'. pmic@2 gpio2 reads in/low/normal (not driven). regulators: l6, l28 disabled; touch-power not registered.
So the premise 'chip absent because pmi8998@3 lacks reg' is wrong (confirms builder's falsified premise). New question: why does gpiod_get fail for a chip that exists - probe order (regulator-fixed probed before gpiochip2 and not retried?), or gpio-ranges/pinctrl-less gpiochip lookup, or line 2 not requestable. dmesg for the gpio probe time was not captured (filter lacked timestamps of pmic@2 gpio probe); next read: full dmesg and 'cat /sys/kernel/debug/gpio' after force re-probe is NOT done (would write).
Phone returned to Android via reboot -f (see material). Material: research/walleye-first-fastboot-boot/2026-11-18/z17-spmi-gpio-facts.

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-18-z17-spmi-gpio-facts/


<a id="walleye-z19-built"></a>
### walleye-z19-built

Date
: 2026-11-18

Brief
: z19 built: z17 with mainline's PCIe host deleted and its label a stub, so the stock dtbo overlay writes nothing of ours by name; sha256 761a3736; rebuild identical

Question
: Which nodes of our dtb does the stock dtbo overlay (entry 3) overwrite by name, and what fixes them all?

Found
: tests/host/overlay-collisions.sh merges the control dtbo's entry 3 into a dtb with fdtoverlay and lists every overwritten property: on z17 two (reg, ranges of /soc@0/pcie@1c00000, via the overlay's pcie0 fragment aimed at our label; disabled node); on a dtb built from the dts at main also i2c@c179000 (z16's rename was a dtb edit, never in the dts): ten collisions on two nodes. Fix in the dts: /delete-node/ &pcie0 with its label a stub, blsp1_i2c5 redefined as qup@c179000; z19 = z17 dtb with the pcie change by fdtput (build/build-z19.sh, rebuild identical; images-z19/boot-z19.img sha256 761a3736 on the lab). Test passes on z19 and the dts-built dtb, fails on z17 and main's old dts. Overlay: the control build's official dtbo.img, not the phone's own. CI runs only the test's selftest (dtbo is proprietary); the dts gate is build-all.sh on the lab. Not covered: same-value writes, fdtoverlay's merge standing in for the bootloader's (the z19 try is that check), vendor properties added to our nodes (164, listed not failed).

About
: walleye-first-fastboot-boot


<a id="walleye-touch-gpio-defer-leaves"></a>
### walleye-touch-gpio-defer-leaves

Date
: 2026-11-19

Brief
: Touch power gpio: our specifier is valid; the failure is a persistent -EPROBE_DEFER at one of two leaves (no gpio device matched, or no pinctrl range), not settled by source alone

Question
: Exactly why does gpiod_get of regulator-touch-power fail although the pmi8998 gpiochip2 (14 GPIOs) exists?

Found
: Read from v7.3 source and the built z17 dtb. (1) The specifier is right: dtb gpios <0x60 2 0>; 0x60 = pmic@2/gpio@c000, compatible qcom,pmi8998-gpio, #gpio-cells 2, gpio-ranges <0x60 0 0 14>; pmic_gpio_of_xlate returns 2-1 = offset 1 (PMIC_GPIO_PHYSICAL_OFFSET 1), below 14; debugfs shows gpiochip2 gpio2 as a normal line. Host proof: tests/host/touch-gpio-specifier.sh passes. So no 1-based/label/ngpios error (the driver table says 14 for pmi8998). (2) The failure is -EPROBE_DEFER (-517): devices_deferred lists only deferred probes; the string is fixed.c's dev_err_probe after gpiod_get_optional; dd.c clears the reason at every retry, so it is the last retry's, which came after pmic@2's gpio probe (late_initcall retry and every later bind): not a mere ordering race. (3) Non-defer errnos (-EINVAL from xlate, -EBUSY, pinmux errors) would not be listed: ruled out. (4) Source leaves that return -EPROBE_DEFER with the chip present: (a) of_find_gpio_device_by_xlate finds no gpio_device (its of_node is not the specifier's node, or xlate fails); (b) pinctrl_get_device_gpio_range finds no range for the line and pinctrl_ready_for_gpio_range is false (gpiochip_generic_request); (c) try_module_get on the owner: impossible, PINCTRL_QCOM_SPMI_PMIC=y. Mainline sdm845 users of the same pmi8998 dtsi work, so the source gives no static reason; which of (a)/(b) is not known yet. (5) No pin config is needed first: the line is muxed by the request itself; the overlay's switch-gpio (tlmm 75) is another pin and not on this path. (6) Our kernel has CONFIG_DYNAMIC_DEBUG off, so the gpio core's dev_dbg lines ('cannot find GPIO chip', 'gpiod_request: status -517') never print: why the z17 dmesg names no leaf. Cheapest settle: read-only z-next reads (per-pinctrl gpio-ranges in debugfs, gpiochip2 of_node vs the regulator's phandle) and a diagnostic kernel with dynamic debug and dyndbg on the command line.

Sources
: linux-v7-3-gpiolib-pinctrl

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-18-z17-spmi-gpio-facts/


<a id="walleye-ufs-android-regs-read2"></a>
### walleye-ufs-android-regs-read2

Date
: 2026-11-18

Brief
: UFS on live Android: ufs_version 0x210, gear 3 two-lane fast rate B, PHY driver qmp_v3; HW_VERSION and PHY registers unreadable without a memory reader

Question
: What are the UFS host and PHY registers and pad state of live Android, read only?

Found
: adb root works. debugfs ufshcd0: host_regs 0x00-0x9c read (CAP 0x1587001f, VER 0x210), power_mode gear 3/3, lanes 2/2, FAST, rate B; show_hba ufs_version 0x210, nutrs 32, nutmrs 8, no auto-hibern8. PHY driver bound: ufs_qcom_phy_qmp_v3 (not v3_660); ICE 3.0.65; rails ufshc 1.8V/2.96V/1.2V, ufsphy 0.88V/1.2V. Pinctrl lists UFS_RESET as pin 153, unclaimed, pad state not shown. qcom/debug-regs reads all zero. No /dev/mem, no /proc/kcore, so UFS_HW_VERSION (0xe0) and the PHY registers cannot be read from Android. Nothing written; dme_local_read not used. A reader needs a kernel module or a boot-from-memory try: an item for the coordinator.

About
: walleye-first-fastboot-boot


<a id="walleye-z20-built"></a>
### walleye-z20-built

Date
: 2026-11-18

Brief
: z20 built: z19 with a diagnostic kernel (dynamic debug, DEBUG_GPIO) and dyndbg for gpiolib, gpiolib-of, pinctrl core and devicetree on the command line; sha256 fe9e0cce; rebuild identical

Question
: Can one boot print which gpio/pinctrl leaf the touch power gpio defers at, and the errno?

Found
: The kernel is z15's tree (linux-phone-oco/linux topic/pmic-wdt-wake-in-suspend e123d3bff) built with build/walleye.config plus build/walleye-diag.config (CONFIG_DYNAMIC_DEBUG=y, CONFIG_DEBUG_GPIO=y; build-kernel.sh takes EXTRA_CONFIG). DEBUG_GPIO also compiles drivers/gpio with -DDEBUG: more boot output from every gpio driver, so z20 differs from z19 in that as well. build/build-z20.sh repacks z19: dtb, ramdisk, header (but sizes and command line) and AVB properties are z19's byte for byte; the command line is z19's plus dyndbg="file drivers/gpio/gpiolib.c +p; file drivers/gpio/gpiolib-of.c +p; file drivers/pinctrl/core.c +p; file drivers/pinctrl/devicetree.c +p; file drivers/pinctrl/qcom/pinctrl-spmi-gpio.c +p". Review finding kept: a dyndbg file query is a whole-string match, so the short path pinctrl/core.c matches nothing - full paths are used and the test checks them. What prints: gpiolib-of prints the errno of a failed gpio lookup (the -517 line); pinctrl core and devicetree print their steps; pinctrl-spmi-gpio has no debug lines (its +p prints nothing) and pinctrl core's defer returns are silent, so if the pinctrl leaf is the suspect and nothing prints, the fallback is the debugfs read (devices_deferred). Test tests/host/gpio-diag-boot.sh fails on z19 and on the first z20 (short paths), passes on this one; build checks ok incl. kernel headroom before the ramdisk; rebuild identical. images-z20/boot-z20.img on the lab. No dts changed. Not covered: the phone's dmesg (the keeper's try).

About
: walleye-first-fastboot-boot


<a id="walleye-z20-tried-touch-gpio-leaf"></a>
### walleye-z20-tried-touch-gpio-leaf

Date
: 2026-11-18

Brief
: z20 once from slot b: touch power defers because its pmi8998 gpio 2 is a shared GPIO served by gpiolib_shared.proxy.0, which never registers as a chip (-EPROBE_DEFER)

Question
: On the diagnostic kernel, which leaf does regulator-touch-power's gpio hit, and with what errno?

Found
: z20 booted once via lpoco lab fastboot boot now; gadget 1d6b:0104 at 18 s; dmesg 803 lines read (material ~/lab-material/walleye/z20-try1). gpiolib-of: parsed 'gpios' of /regulator-touch-power status (0), so the specifier is valid and pmic gpio exists. Then 'gpiolib_shared: Adding machine lookup entry for a shared GPIO for consumer regulator-touch-power, with key gpiolib_shared.proxy.0' and 'cannot find GPIO chip gpiolib_shared.proxy.0, deferring' repeated at every retry (1.04 s to 1.63 s+). The proxy was created at 0.670 for 800f000.spmi:pmic@2:gpio@c000 ('GPIO 2 owned by ... is shared by multiple consumers', after 'GPIO 2 at gpio@c000 is shared by multiple firmware nodes' at 0.0967): the leaf is neither no-gpio-device nor no-pinctrl-range, but a third: pmi8998 gpio 2 is claimed by more than one firmware node, so gpiolib_shared routes the consumer to an auxiliary proxy chip that never registers. Next: find the other consumer(s) of pmi8998 gpio 2 in the dts/dtbo overlay and the proxy driver's probe (gpio-shared-proxy), then remove the second claimant or make it a real shared case. Phone returned to Android slot b by the init's own 180 s fall-back; fastboot state: current b, a and b successful, none unbootable; fastboot reboot to active slot; nothing flashed.

About
: walleye-first-fastboot-boot


<a id="walleye-touch-android-compare-result"></a>
### walleye-touch-android-compare-result

Date
: 2026-11-18

Brief
: Touch, Android vs z20: Android's synaptics node (i2c, power-gpio pmi8998 gpio 2, reset tlmm 89, irq 125) is absent in ours; pmi gpio 2 is out-high on Android, in-low on ours

Question
: What does live Android set for touch that our kernel does not?

Found
: Captured with part-compare.sh (touch list) on live Android (adb root) and on z20 (fe9e0cce, network shell, one try from slot b, fell back to Android b by itself at 180 s; nothing flashed). Material ~/lab-material/walleye/compare-touch-{android-20261119-004949,ours-20261119-005129,diff.txt}, never in git. Findings: (1) Android's i2c bus carries a synaptics_dsx@20 child (irq-gpio tlmm 125, reset-gpio tlmm 89, switch-gpio tlmm 75, power-gpio pmi8998 gpio 2 with power-on-state 1, reset delay 20 ms, two pinctrl states active/suspend); input device synaptics_dsxv26 is up. Ours has no such child and no touch input device (only pwrkey, gpio-keys). (2) Pad state of the power line: Android, the pmi8998 gpio claimed by the touch driver reads out/high; ours pmi8998 gpio2 reads in/low, pull-down (no owner). (3) i2c bus pinctrl differs only in phandle numbers; its gpios (87/88) agree. (4) Regulator and clk diffs are the whole-SoC list, not touch specific; no touch regulator is enabled first on Android (tps61099-vbus disabled on both). Reading: the missing pieces are the node itself and the shared pmi8998 gpio 2 owner (z20's proxy never registers), consistent with research walleye-z20-tried-touch-gpio-leaf. Next: build item walleye-touch-gpio-shared-proxy, then add the synaptics node with these gpios. Phone left on Android slot b; fastboot flags a and b successful.

About
: walleye-first-fastboot-boot


<a id="walleye-z21-built"></a>
### walleye-z21-built

Date
: 2026-11-19

Brief
: Second claimant of pmi8998 gpio 2 found (overlay synaptics_dsx@20 under stub i2c_5); fix = /vendor-overlay-stubs disabled; a UFS-on z21 was built and is NOT to boot

Question
: Who else claims pmi8998 gpio 2 so that gpiolib_shared.proxy.0 is needed, and can our dtb stop it without touching the phone's own overlay?

Found
: After the stock dtbo overlay (entry 3) merges, two nodes name the gpio by a gpio property: our /regulator-touch-power and the overlay's synaptics_dsx@20 (synaptics,power-gpio <pmi8998 gpio 2>), which the overlay puts under the label i2c_5 - an empty stub of ours inside /vendor-overlay-stubs. drivers/gpio/gpiolib-shared.c (gpio_shared_of_traverse) skips a node whose status is not okay together with its children, and makes a gpio shared when two nodes name it; the proxy never registered on z20. The overlay cannot be edited, but its place can: status = disabled on /vendor-overlay-stubs (build/gen-overlay-stubs.sh and the dtsi, landed). tests/host/touch-gpio-single-claimant.sh merges the overlay and counts available claimants: z19/z20 dtb 2 (fail, seen first), with the change 1 (pass). build/build-z21.sh repacks z20 with that one dtb change (all checks ok, rebuild identical, sha256 58994599) - but z20 has UFS on, so that image is moved to NOT-TO-BOOT-ufs-on-images-z21 and never queued. The z21 to try is the one walleye-ufs-off-gate builds (z20 with UFS off) with this stub change in the dtsi. Programmer review: kernel reading correct; test narrowed to the kernel's property names. Not covered: the phone's dmesg.

About
: walleye-first-fastboot-boot


<a id="walleye-ufs-on-by-accident"></a>
### walleye-ufs-on-by-accident

Date
: 2026-11-18

Brief
: UFS was enabled in every image since z11 and probed at least four times against the author's 'Yes, wait'; the card and the bootloader survived

Question
: Did our images probe the UFS card after the author's 'Yes, wait', and what happened to the card?

Found
: Found 2026-11-19 by the upstreams inventory, confirmed read-only: our shared dts (dt/msm8998-google-walleye.dts) has had &ufshc and &ufsphy status = "okay" since the z11 commit (lab PR 274, 'ufs readonly z11'); every image built from main after that carries the UFS host enabled, with the UFS driver built into the kernel. The author's answer 'Yes, wait' (decision 2026-11-18-walleye-ufs-wait) was meant to keep z11 and z13 unrun, and the lane held those two tries: but the same dts line enabled UFS in the later images, which the lane did try (z14, z15, z16, z17, z19?, z20 and the shell captures): the captured dmesgs of z15, z16, z17 and z20 (lab-material z15-part1, z16-part1, z17-part1, z20-try1) show 'scsi host0: ufshcd', the SKhynix H28U74301AMR D003 enumerated (well-known LUN), and for z15/z16/z17 the other LUNs attached as sda..sdf with the partition scans ('Attached SCSI disk' lines): i.e. our kernel brought the link up and READ the card at least four times, unattended, on stock v7.3 quirks only (no z13 backport in those images: z15+ came from the touch lane's kernel; check the exact config per image), against the author's wait. Nothing was written to the card by us (no mount, read-only init), the phone still boots Android from both slots (adb device, a/b successful) and the bootloader is intact: that is REAL EVIDENCE for the risk question (the yoshino erase did not happen on this card with the plain probe: at least 4 captured probes, probably more uncaptured), and not a licence: it does not show the quirk-less probe is safe in every sequence (the erase cause is unpublished). How it happened: the ufs-readonly build item put the enable into the shared dts instead of a z11-only dts, and no check said 'UFS stays off until the author says go'; the keepers booted images by the try items, not by what their dtb enables. The author's 'Yes, wait' is withdrawn from the keepers' hands now: UFS off in every image, a host gate, and the author told plainly. ADDENDUM 2026-11-19 (item walleye-ufs-off-gate; tests/host/ufs-off-inventory.sh over ~/Projects/walleye-build/images*/boot-*.img, 97 images, z21 included): 58 are NOT TO BOOT, each marked by a NOT-TO-BOOT-IMAGE.txt beside it: 49 have UFS on, 9 (images/boot-a..i, built before the dtb carried symbols) cannot be shown off because the phone's overlay does not merge into their dtb. By images directory: images-pk456: pk5 pk6; images-z20: z20; images-z11: z11; images-vfx: vfa vfb vfc vfd; images-z12: z12; images-w: w1 w2 w3 w4 w5 wa wr; images-pk5l: pk5l; images-z13: z13; images-x: x1 x2 x3 x4 x5 x7; images: a b c d e f g h i; images-pk5l2: pk5l2; images-z15: z15; images-z16: z16; images-z17: z17; images-vf1: vf1; images-z19: z19; images-vf2: vf2; images-vf3: vf3; images-t1: t1; images-pk2: pk1 pk2; images-wp: wp1 wp2 wp3 wp4 wp5 wpa; images-vf4: vf4; images-nocon: pk3; images-t3: t3; images-pk: pk1 pk2; images-g: g1 g2 g3;  The stock-kernel vendor images (vf1-vf4, vfa-vfd) are on through the vendor dtb merged with the phone's own overlay; every other UFS-on one carries a mainline-style dtb (/soc@0/ufshc@1da4000) with status okay, from z11's shared dts on. 39 are off, among them the new z21. After this: dt/msm8998-google-walleye.dts has &ufshc and &ufsphy disabled, the z11-z13 experiments take dt/msm8998-google-walleye-ufs.dts, and tests/host/ufs-off-image.sh gates every build script that writes a boot image (a stock-kernel repack fails it by design until it has a UFS-off dtb).

About
: walleye-first-fastboot-boot


<a id="walleye-z21-tried-touch-binds"></a>
### walleye-z21-tried-touch-binds

Date
: 2026-11-19

Brief
: z21 once from slot b: no gpiolib_shared proxy deferral; rmi4 0-0020 binds, Synaptics S3708AR input registered; UFS off; phone back on Android slot b

Question
: With UFS off and the stub container disabled, does regulator-touch-power probe and rmi4 0-0020 bind?

Found
: ufs-off-image.sh passed on boot-z21.img right before the boot (sha256 matched SHA256SUMS-z21); battery 4375 mV. lpoco lab fastboot boot now: left fastboot 15 s, gadget 1d6b:0104 at 18 s, shell read by mainline-shell-read.sh (16 answers, dmesg 622 lines; material ~/lab-material/walleye/z21-try1). dmesg: 0 lines 'cannot find GPIO chip gpiolib_shared'; regulator-touch-power parses gpios status 0 at 1.017; rmi4_i2c 0-0020 registers at 1.206, 'found RMI device, manufacturer: Synaptics, product: S3708AR, fw id: 2520908', input: Synaptics S3708AR as .../0-0020/rmi4-00/input/input1. So the single-claimant fix (stub container disabled) is the cause fix for the touch power defer. Not done: tests/host/part-compare.sh capture touch ours (the reader's reboot -f ended the shell; needs a try with NOREBOOT=1 - a second z21 try, left to the coordinator) and touch-check.sh events (nobody touched the panel; skip). Phone returned to Android slot b by the reader's reboot -f; adb up, 4381 mV, nothing flashed.

About
: walleye-first-fastboot-boot


<a id="walleye-z21-touch-part-compare"></a>
### walleye-z21-touch-part-compare

Date
: 2026-11-19

Brief
: z21 second try: touch part-compare captured on ours (10 answers) and diffed against the Android capture; touch-power regulator enabled 3008 mV; phone back on Android slot b

Question
: On z21, how does the touch part's state differ from live Android?

Found
: z21 booted again from slot b (battery 4385 mV; ufs-off-image.sh passed right before; network shell 172.16.43.1 up, telnet). part-compare.sh capture touch ours: 10 answers in ~/lab-material/walleye/compare-touch-ours-20261119-021653; diff against compare-touch-android-20261119-004949 saved as ~/lab-material/walleye/compare-touch-diff-z21.txt (941 lines; the clk section reports the Android format as unmatched, so its 58 'we have' rows are not a finding). Seen: ours has regulator touch-power enabled at 3008 mV and the rmi4 device bound (previous research walleye-z21-tried-touch-binds). The gpio/pinconf lines for pmi8998 gpio 2 differ between the two captures (ours gpio.txt carries two 'gpio2' rows, in-low and out-high, from different controllers; which is the pmi8998 one is NOT settled here) - read the diff gpio section before drawing a conclusion. Touch events not tested (nobody touched). Phone fell back to Android slot b by the init's own timer; adb up, 4379 mV, nothing flashed.

About
: walleye-first-fastboot-boot


<a id="walleye-z21-touch-events-nobody-swiped"></a>
### walleye-z21-touch-events-nobody-swiped

Date
: 2026-11-19

Brief
: z21 third try: Synaptics up at 107 s, reader ran 20 s, nobody swiped; touch events not known

Question
: On z21, does the RMI4 node give EV_ABS events when a person touches the glass?

Found
: ufs-off gate passed; booted from Android slot b; Synaptics S3708AR (event1) listed at uptime 107 s; init reboots at 180 s. touch-read NOREBOOT=1 read 20 s: 1 line; touch-check skip (not known). My ready line went through SendMessage, which cannot reach another session, so no swipe. Phone back on Android slot b, adb up, nothing flashed. Next: send ready at once via send_message with the author already watching, or SECONDS_TO_READ=40.

About
: walleye-first-fastboot-boot


<a id="walleye-z21-touch-events-window-missed"></a>
### walleye-z21-touch-events-window-missed

Date
: 2026-11-19

Brief
: z21 third try: Synaptics up at 107 s; the author DID swipe but the 20 s reader had closed; touch events not known yet (the window was missed, not failed)

Question
: On z21, does the RMI4 node give EV_ABS events when a person touches the glass?

Found
: ufs-off gate passed; booted from Android slot b; Synaptics S3708AR (event1) listed at uptime 107 s; init reboots at 180 s. touch-read NOREBOOT=1 read 20 s (02:37:20-02:37:44): 1 line; touch-check skip. The keeper's ready reached the coordinator only after the read had closed; the author swiped and tapped the corners when the coordinator relayed READY NOW (his words: i did swiped and tapped corners as i could), so the swipe fell after the reader. The first record said nobody swiped: wrong, corrected here. Result: touch events NOT KNOWN YET, not failed. Retry recipe: start the event reader first (90 s, well past the swipe, or touch /tmp/hold and read 150 s), send ready the moment the device shows, go window of at least 90 minutes, only at the author's next time at the phone. Phone is back on Android slot b, nothing flashed.

About
: walleye-first-fastboot-boot

Supersedes
: walleye-z21-touch-events-nobody-swiped


<a id="walleye-display-s6e3fa5-built"></a>
### walleye-display-s6e3fa5-built

Date
: 2026-11-19

Brief
: Display kernel and image built: the S6E3FA5 driver compiles with the Pixel 2's own init read from the phone's dtbo; boot-display.img passes the UFS-off gate; not lit yet

Question
: Does the S6E3FA5 panel driver with the DPU/DSI path build into a boot image the keeper can try?

Found
: Earlier unlanded driver had lost its reset and on functions. The phone's own dtbo (entry 3, node mdss_dsi_samsung_s6e3fa5_1080p_cmd) gives the facts: on = sleep out, 120 ms, TE on, 0x53=0x20, 0xf0 unlock, 0xbb 54 00 36 20 f3, 0xf0 lock, display on; off = display off, 10 ms, sleep in, 150 ms; reset high 1 ms, low 1 ms, high 10 ms; porches h 18/10/82, v 8/2/16; 62x110 mm; vddio 1.8 V; backlight by 8-bit DCS 0x51. Programmer review: brightness changed to a one-byte write, the 16-bit read dropped, build script paths made absolute; its uncompressed-headroom check rejected (z21 boots at 43.4 MB uncompressed with the ramdisk at 16 MB). build-display.sh builds Image.gz and the display dtb (rc 0); build-display-image.sh puts them into z21's image, every check ok incl. the UFS-off gate. boot-display.img sha256 21a1134ebf99aca90fb77042697e40fa7a7b032734d706b8d2328c5b08bd09b0. NOT lit: untried. The kernel config is walleye.config plus walleye-display.config, not z21's diagnostic fragment.

About
: walleye-first-fastboot-boot


<a id="walleye-pmic-wdt-v1-images-built"></a>
### walleye-pmic-wdt-v1-images-built

Date
: 2026-11-19

Brief
: PMIC watchdog v1 images built: A on next-20261118 + the six v1 patches, B on v7.3 + topic 8b2283da3; init-wdt1 is unarmed at boot, wdt-bite and wdt-reboot arm; UFS off, rebuilds identical

Question
: Can one visit try the PMIC watchdog v1 (bite, stop-on-reboot) with a fallback image, from images that pass the UFS-off gate and arm nothing at boot?

Found
: Two boot images, same ramdisk (init-wdt1), same dtb (A and B build the identical walleye dtb), header, size and AVB footer as z21; only the kernel differs. A = linux-next next-20261118 (e8017d290, fetched here as a shallow tag; the upstreams lane's own tree is not on this machine) with the six patches of docs research/upstream-forks/2026-11-19/pmic-wdt-gen2-v1/ applied by git am, all six applied clean, head a27d60e20: so the mailed series is what boots. B = v7.3 + linux-phone-oco/linux topic/pmic-wdt-wake-in-suspend at 8b2283da3 (patches 1 and 2 = f5bb57d27, 8b2283da3, same code as v1 1 and 2). Both: arm64 defconfig + walleye.config + walleye-wdt.config (CONFIG_DYNAMIC_DEBUG only, no DEBUG_GPIO), our dts with &pm8998_wdt okay, UFS disabled, command line = z21's with its gpio dyndbg replaced by dyndbg=file drivers/watchdog/pm8916_wdt.c +p, so the banner carries the driver's two dev_dbg lines (S2 reset control was X = the firmware's type; POFF reason, printed before the type is set; the PMIC device in sysfs shows the probe passed). Init: z14 (ACM+ECM, usb0 172.16.43.1, DHCP, telnetd, command loop) with the SoC watchdog petter now found by sysfs identity qcom_wdt (never /dev/watchdog, which with the PMIC watchdog on may be the PMIC one and opening it arms it), the 180 s self-reboot now waiting while /tmp/hold exists, WALLEYE-BANNER-PON and WALLEYE-BANNER-WDT lines each beat, and two commands: wdt-bite [TYPE] (busybox watchdog -F -T 20 -t 3600 on the PMIC device: armed, one pet at the arming, then none) and wdt-reboot [TYPE] (same arming, then sync and reboot -f = reboot(2), kernel_restart, the reboot notifiers), both refused unless the PMIC device exists and S2 type reads back as TYPE (default 7). DEVIATION from the item text: the driver (v7.3 topic and v1 alike) always sets RESET_TYPE_HARD 0x07 and the dts has no property to choose a type, so 'warm 0x01 first' cannot be asked of this driver; the guard compares the read-back with 7 (the type the driver sets); a read-back of 1 means the driver did not set it and is refused unless asked for as wdt-bite 1. FINDING for the display image: tests/host/overlay-clock-gcc.sh fails on a dtb straight from build-kernel.sh and on images-display's dtb (the four overlay clock users name the empty stub, clocks[0]=321 want 36): /__symbols__/clock_gcc must be pointed at the real gcc after the build (z3's fdtput); build-pmic-wdt-v1.sh does it and checks, build-display-image.sh does not. Checks (build-pmic-wdt-v1.sh, all ok, nothing written on a FAIL): command line, busybox applets, init syntax, host selftest tests/host/pmic-wdt-v1-init-selftest.sh (seen failing 19 checks on init-z14, passing on init-wdt1), serials, packing equals z21's ramdisk from init-z14, per image 37 checks (87 ok in the whole run, 0 FAIL) (configs, wdt node qcom,pm8998-wdt okay, UFS disabled, kpss-wdt, blob, ramdisk, command line, header fields, size, headroom, AVB verify, the UFS gate build/ufs-gate.sh, and the seven dtb tests touch-gpio-single-claimant, overlay-collisions, dtbo-overlay-merges, overlay-clock-gcc, i2c-qup-after-merge, touch-power-after-merge, adreno-smmu-disabled). Rebuilt a second time: both images byte for byte equal. Not run: a QEMU run of the init (build/selftest-initramfs.sh) and any phone. Images (lab machine, ~/Projects/walleye-build/images-wdt1/, sha256): boot-wdt1-a.img 6c1dc855cc6777abf51a38dbc92dc1279396187a2bbefef42bb904118211acf8; boot-wdt1-b.img 5ff05b4f299c081567d2bc3511c5fbc0692180cb2c5be12430939f4b61f198cb; Image-a.gz 31cecab2abea68a47c0ff25eec59c99d6eac95c3062a6a90f25f2fbaddf16037; Image-b.gz 5fd9772018032bff545a696d6c4926aa940e0c3187c557030aaa7897b734bce3 (SHA256SUMS-wdt1 there). Kernel trees: ~/Projects/walleye-build/wt-k-next (A), wt-k-pmicb (B); outputs out-wdt-a, out-wdt-b. Reproduce: EXTRA_CONFIG=build/walleye-wdt.config build/build-kernel.sh TREE OUT for each, then build/build-pmic-wdt-v1.sh ~/Projects/walleye-build images-z21/boot-z21.img out-wdt-a out-wdt-b images-wdt1.

REVIEW (programmer subagent, 2026-11-19) found and these are fixed in the images above: (1) wdt-arm printed 'armed' without reading it back: now the applet must be alive (read from /proc state, since a dead unreaped child is a zombie that kill -0 still accepts: found by the new test) and S2 must read enabled afterwards, else FAILED, the applet is stopped, and wdt-reboot does not reboot (so a next banner with S2 disabled is a visible change, not an arming that never happened); (2) the 180 s self-reboot could fire between a typed wdt-bite and the bite: wdt-arm sets /tmp/hold for 90 s (only when none is set); (3) the selftest raced a backgrounded fake: now the fake writes before the fake sleep 1 returns, and a hold someone set is tested not to be removed; (4) the petter's choice of the SoC watchdog is now tested by behaviour with the PMIC watchdog at watchdog0 or watchdog1, with the SoC node missing, and with only the PMIC present (5 mutations of the init, each caught); (5) the petter step is logged when the open succeeded, not when it was only meant; (6) wdt-state prints src, the regmap the registers came from; (7) the build script checks the kernels: NOWAYOUT unset, the Linux version line (next-20261118 for A, g8b2283da3 for B), the driver's read-back string and the PM8998 compatible inside the kernel. Also found while fixing: the selftest's first expectation had hidden a bug (the banner-safe tr turned the line's newline into a question mark).
NOT PROVEN: the init's pon-regs reader has never been shown to read on the phone (z10's reader printed 'not read yet' for 60 s, research walleye-z10-tried-pon-regs-not-read; this init carries the rewritten reader of z11, never tried). If the banner shows s2-type unread, wdt-bite and wdt-reboot refuse; wdt-state says whether the PMIC device is registered (the probe passed, so the driver's own read-back equalled 0x07), and 'wdt-bite 7 probe' or 'wdt-reboot 7 probe' arms on that read-back instead, then S2 enabled after the arming cannot be confirmed by the init (it says after=unread).

About
: walleye-pmic-wdt-proof


<a id="walleye-generated-init-gaps"></a>
### walleye-generated-init-gaps

Date
: 2026-11-19

Brief
: lpoco-bringup 0.24.0 generated init (console acm, --net 43) against our z14/wdt1 init: serial, ACM+ECM, usb0, DHCP, telnetd, MACs covered; four things missing

Question
: Does the generated bring-up init cover what our own init (init-z14, init-wdt1) keeps, so the ~20 variants can be retired?

Found
: Generated from device.toml [boot.gadget] with --net 43: COVERED - serial walleye-first-boot from the manifest, configfs ACM + ECM in c.1, ECM MACs 02:42:ac:10:2b:01/02 identical to ours, usb0 172.16.43.1 with DHCP 172.16.43.2, telnetd, UDC wait, self-test. MISSING - (1) the SoC watchdog petter and the 180 s self-reboot (reboot -f, sysrq b) that waits while /tmp/hold exists; (2) the raw command loop on ttyGS0 (generated: an interactive sh respawned on ttyGS0, which research walleye-z5b-tried-raw-tty found silent on the raw tty); (3) the WALLEYE-BANNER lines on ttyGS0 and the step log /tmp/banner-steps; (4) a hook for image-specific additions (wdt-arm, wdt-bite, wdt-reboot are written into the ramdisk by init-wdt1). Decision: keep our own init; [boot.gadget] is declared in device.toml so the tool reads it; the four gaps go to orchestration.

About
: walleye-first-fastboot-boot


<a id="walleye-upstream-dts-series"></a>
### walleye-upstream-dts-series

Date
: 2026-11-19

Brief
: Pixel 2 board dts as a two-patch upstream series on v7.3: dt_binding_check, W=1 dtbs, relaxed style clean; strict 76 findings to 2; checkpatch 0 errors

Question
: Can the candidate dts of docs #573 become a clean upstream series, UFS off, and what is left

Found
: Yes: binding patch plus board dts, reviewed. APSS wdt dropped, adreno_smmu kept disabled, UFS off. Open before mailing: author and SoB, carve-out and ramoops provenance, one boot of this exact dtb.

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-19-upstream-dts/


<a id="walleye-upstream-dts-image-built"></a>
### walleye-upstream-dts-image-built

Date
: 2026-11-19

Brief
: Image of the exact upstream board dts built: z21 with the series' dtb (+ overlay stubs, 2 nodes deleted by a wrapper); gates pass, rebuild identical; not tried

Question
: Can an image be built from the series' msm8998-google-walleye.dts unedited, passing the UFS-off and overlay gates?

Found
: boot-upstream-dts.img = z21 (kernel, ramdisk, header, command line, AVB footer byte for byte) with the dtb of the series' msm8998-google-walleye.dts, unedited, on v7.3. sha256 a8e4364813f3c82a35b9e5edcffb6650eac710e780119b27fa32dc2fa9521377; dtb 76467d10a9f710779f60c47ed93deabb56b07362309f9d25c7068e90fbab7f20; on the lab host in ~/Projects/walleye-build/images-upstream-dts/; built twice, same bytes. Gates pass: ufs-off-image, overlay-collisions, dtbo-overlay-merges, overlay-clock-gcc, adreno-smmu-disabled, AVB verify. Findings for the cover letter: (1) the series' dtb alone does not merge with the phone's dtbo overlay (FDT_ERR_NOTFOUND; 137 labels targeted, the board has 11), so 126 empty stub nodes are added by a wrapper, generated by gen-overlay-stubs.sh; (2) the overlay overwrites two disabled nodes of msm8998.dtsi by name, pcie@1c00000 and i2c@c179000 (11 collisions), the wrapper deletes both as the lab dts does; (3) nothing missing to reach USB: the series has gpio-reserved-ranges, UFS off, uart, ramoops. No touch expected. Not tried.

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-19-upstream-dts-image/


<a id="walleye-upstream-dts-tried-boots"></a>
### walleye-upstream-dts-tried-boots

Date
: 2026-11-19

Brief
: Upstream board dts image tried once from slot b: boots to the usb0 network shell (gadget, ping, telnet witnesses); phone back on Android b

Question
: Does the exact series dtb boot to the network shell?

Found
: boot-upstream-dts.img (sha256 a8e43648...) tried once from slot b by `lpoco lab fastboot boot now` after the UFS-off gate passed (pass) and battery 4373 mV. Booted: left fastboot after 15 s, came back as gadget 1d6b:0104 after 18 s; witnesses: phone-state.sh verdict mainline-answering (usb gadget + tty banner), ping 172.16.43.1 answered, telnet shell gave `uname -a` = Linux 7.3.0-00004-ge123d3bff47d-dirty. dmesg (604 lines, ~/lab-material/walleye/upstream-dts-20261119-081603/dmesg.txt): gadget g1 bound to a800000.usb, ECM MACs set. Only fault-class lines: psci 'failed to set PC mode: -3' (firmware bug note), msm_serial c16f000.serial probe error -2 (the known vendor-overlay serial stub), spmi pm8998@0/pmi8998@3 'does not have reg property' (-22). No -110 timeouts, no phandle errors. No touch (series has none), as expected. Not done: a probe-line diff against z21 - the saved z21 dmesg (compare-touch-ours-20261119-021653) is truncated (10 unique lines), so no diff was drawn; the dmesg-clean-check was not run (needs devices-deferred, not read). Phone fell back to Android slot b by its own 180 s timer; idle-android pass; 4369 mV; nothing flashed.

About
: walleye-upstream-dts-polish


<a id="walleye-boot-image-align-is-the-bootloaders"></a>
### walleye-boot-image-align-is-the-bootloaders

Date
: 2026-11-19

Brief
: Kernel image misaligned warning: every walleye boot image uses the stock kernel offset 0x8000; the bootloader places the Image, not our header - recorded as the bootloader's, not changed

Question
: Is the '[Firmware Bug] Kernel image misaligned at boot' line in z6/z7 dmesg ours to fix through the boot image kernel offset?

Found
: All our boot images (build-bootimg.sh a-i, build-*.sh) set base 0 and kernel_offset 0x8000, the value of taimen's deviceinfo, LineageOS wahoo's default and the stock boot.img (research walleye-bootimage-header-public, how-others-booted-wahoo). The Android bootloader loads the kernel at RAM base + offset = 0x80008000, 32 KiB past a 2 MiB boundary, which arm64 reports once at line 7 of dmesg. The kernel then boots, KASLR is on and nothing downstream warns (z7: dmesg-clean-check passes). A 2 MiB-aligned offset (0x200000) would move the load address on a bootloader that is not read and could overlap the ramdisk at 0x81000000 with a 17 MiB Image: a change that risks the only booting path to silence one cosmetic line. So: recorded as the bootloader's; no image change; if ever wanted it is one keeper try (kernel_offset 0x200000, ramdisk offset moved clear of the Image).

Sources
: walleye-bootimage-header-public

About
: walleye-first-fastboot-boot


<a id="walleye-series-reproduce-the-bisects"></a>
### walleye-series-reproduce-the-bisects

Date
: 2026-11-19

Brief
: lpoco-bringup 0.24.0 image bisect rebuilt all 35 recorded bisect images (s*, pk4-6, d1-6, w*, wp*, x*) byte for byte from six series files

Question
: Can lpoco-bringup image bisect SERIES reproduce walleye's recorded bisect images, so the old shell scripts can go?

Found
: Six series files in build/series (stock-to-ours, pk456, dtb-bisect, taimen-walleye, property-bisect, fdt-bisect) declare the control and one swapped part per image. Run on the lab host, every image's sha256 equals the recorded SHA256SUMS: s0 s0n s1 s2 s3 (5), pk4 pk5 pk6 (3), d1-d6 (6), w1-w5 wr wa (7), wp1-wp5 wpa (6), x1-x7 xa (8): 35 of 35, each counted ok by the command. One slip on the way: lpoco-bringup image unpack leaves the appended dtb inside the kernel file, so a kernel swap needs Image.gz = kernel less appended.dtb (the first pk5 differed until so); the s2 kernel is the raw Image in an lz4 frame. The dtb-making scripts (fdtput node edits) are not swaps and stay.

About
: walleye-first-fastboot-boot


<a id="walleye-fuel-gauge-built"></a>
### walleye-fuel-gauge-built

Date
: 2026-11-19

Brief
: fg1 built: v7.3 + the RFC's binding, driver and pmi8998 node, our dts enabling the node; 37 checks ok, rebuild identical; not tried

Question
: Can the PMI8998 FG gen3 driver of the RFC of 2025-11-24 be built into a gated Pixel 2 image?

Found
: Patches 1-3 of 8 (binding, pmi8998_fg.c, pmi8998.dtsi node) apply cleanly with git am -3 on v7.3 + pmic-wdt topic (e123d3bff); the other five are other boards' dts. Driver reads the gauge's own SOC, voltage, current and temperature (monitored-battery is in the binding, unused by the driver; the vendor's fg-profile-data stays in the PMIC). Probe writes only IMA interface config and clears a DMA error bit. Two things found: our generated overlay-stubs dtsi had an empty pmi8998_fg stub and the build died on a duplicate label - the stub is dropped (the vendor overlay's fragment 137 now merges its qcom,fg-* properties onto the real node; the driver ignores them); the series' soc-delta irq type is 0x3 (rising edge) in the dtsi but 0x4 in the binding example - not ours to settle, to be asked upstream. Image boot-fg1.img sha256 9f6a7033ae13e532b91874bb90e8a08803172ccfa552bbe6eb53d7f07086b99b: z21's ramdisk, header, size and AVB footer, command line with dyndbg for pmi8998_fg.c; AVB, UFS-off gate and the seven dtb tests pass; rebuilt twice, same hash.

Sources
: lwn-pmi8998-fg-rfc

About
: walleye-first-fastboot-boot


<a id="walleye-fg1-tried-capacity-matches"></a>
### walleye-fg1-tried-capacity-matches

Date
: 2026-11-19

Brief
: fg1 once from slot b: pmi8998-fg probes, qcom-battery capacity 99 %, voltage_now 4374 mV = fastboot's 4374 mV; phone back on Android slot b

Question
: Does the RFC's PMI8998 fuel gauge probe on the Pixel 2 and read the battery as fastboot does?

Found
: Battery rule passed (4373 mV adb, 4374 fastboot, cable in both); ufs-off-image.sh passed on boot-fg1.img, sha256 matched SHA256SUMS-fg1. fastboot boot now: left fastboot 15 s, gadget 1d6b:0104 at 18 s, mainline-shell-read.sh NOREBOOT=1 16 answers, dmesg 367 lines (material ~/lab-material/walleye/fg1-try1). fuel-gauge-check.sh: pass, qcom-battery type Battery, capacity 99, voltage_now 4374500 uV, 0 mV from fastboot, status Full, current_now 9765, temp 298. dmesg: pmi8998-fg fuel-gauge@4000 probed, no failures. Same cable state for both readings. Then reboot -f over the tty; Android back on slot b, adb up. Nothing flashed. Noted: online/health/usb_type files absent on qcom-battery (not the gauge's).

About
: walleye-first-fastboot-boot


<a id="walleye-ufs-regs-reader-verdict"></a>
### walleye-ufs-regs-reader-verdict

Date
: 2026-11-19

Brief
: UFS_HW_VERSION is at 0xE4 (not 0xE0), is 3.0.0 or 3.1.0 for certain, and has no read-only path on live Android: no module, read it in our own driver at the matched try

Question
: How do we read UFS_HW_VERSION and the PHY registers on live Android without /dev/mem: debugfs, a read-only module, or skip?

Found
: How to learn the UFS host's hardware version (and so the PHY table) for the Pixel 2 without /dev/mem on its live Android: the options, read from Google's published wahoo 4.4 kernel (branch android-msm-wahoo-4.4-android11, head 52750b8f, facts only, nothing kept). 2026-11-19, walleye-research. Nothing was run on the phone.

## Facts from the vendor source
- **The register is at 0xE4, not 0xE0.** `REG_UFS_HW_VERSION = 0xE4` in the host's vendor block (0xC0-0xFC: SYS1CLK_1US C0, TX_SYMBOL_CLK C4, LOCAL_PORT_ID C8, PA_ERR_CODE CC, RETRY_TIMER D0, PA_LINK_STARTUP_TIMER D8, CFG1 DC, CFG2 E0, HW_VERSION E4, TEST_BUS E8..., UNIPRO_CFG F8, AH8_CFG FC). Earlier rows (walleye-ufs-android-regs-read2, walleye-ufs-android-way-compared, the backlog proof) say 0xe0: that is CFG2. Format: major bits 31:28, minor 27:16, step 15:0.
- **The vendor PHY driver accepts only two versions.** `ufs_qcom_phy_qmp_v3_phy_calibrate` picks the rate-A table by (major, minor, step) = 3.0.0 or 3.1.0; any other value returns -ENODEV ("Unknown UFS-PHY version ... no calibration values") and the UFS would not come up. Live Android's UFS works with `ufs_qcom_phy_qmp_v3` bound, so the host is 3.0.0 or 3.1.0 - known, not guessed. Which one is one word of the register.
- **Where the vendor prints the vendor block.** debugfs `ufshcd0/host_regs` dumps only the UFSHCI space (UFSHCI_REG_SPACE_SIZE, 0x00-0x9c). The vendor block (16 words from 0xC0, so 0xE4 is inside) is dumped by `ufs_qcom_dump_dbg_regs`, called only from `ufshcd_print_host_regs` on error paths (timeouts, resets, fatal errors). `qcom/dbg_regs` (debugfs) prints the HW debug registers, not 0xC0-0xFC (measured: all zero). No debugfs file reads an arbitrary register. `dme_local_read` reads UniPro attributes, not the host block.
- **The only debugfs path that makes the dump appear is `ufshcd0/reset_controller`**: it fakes a fatal error and resets the host controller. That writes, resets the link of the disk Android runs on, and is not read-only.
- The version is not printed at boot (no dev_info), and Lineage's 4.4.302 fork was not read: a Lineage-only knob is not known.
- `androidboot.msm.hw_ver_id=2005E0E1` on the command line is the SoC id, not the UFS host version.
- Addresses from the running fdt: host `ufshc@1da4000`, PHY `phy@1da7000`.

## The options
1. **Vendor debugfs / sysfs knobs** - exhausted. host_regs and qcom/dbg_regs are read (research walleye-ufs-android-regs-read2); neither reaches 0xE4; reset_controller is a write. Result: cannot read the version this way.
2. **A read-only GPL kernel module** (insmod by adb root, ioremap 0x1da4000+0xE4 and a fixed list of PHY offsets, print, rmmod). Reads of the powered, clocked UFS host by software that runs at the same time as Android's own driver are what Android itself does; but the host's clocks are gated when the disk is idle (clock gating with hibern8 is on), and a read of a gated block does not return: the bus hangs and the phone restarts. Writes nothing; the way back is a reboot; bricking is not at stake. Costs: Lineage 4.4.302 source and config matching the running kernel (vermagic, CONFIG_MODULES and module loading unknown - `/proc/config.gz` not read), a toolchain, SELinux for insmod, and keeping the disk busy so clocks are on (or taking the driver's own ufshcd_hold, if exported - not known). Result: possible; a day of build for one word.
3. **The vendor kernel as instrument (vf)** - no: the same /dev/mem gap, and its UFS host is unclocked until its own driver runs.
4. **Skip the read.** What is lost: only which of two PHY rate-A tables to give our driver (3.1.0: 10 lines differ from mainline's; 3.0.0: 35 lines differ). The version is not needed for the erase question (it is not about analog tuning), not for the RST_n or quirk work, and not for the author's "wait".
5. **Read it in our own driver, at the UFS-on try** (new): the vendor reads it in ufs_qcom_init, after clocks are on and before the PHY is initialised; our driver can do the same read at the same place (a pr_info of REG_UFS_HW_VERSION, and the PHY table chosen by it as the vendor does), so the version is read where Android reads it, by the code that needs it, and no separate try. That is the way the matched image (item walleye-ufs-match-android-z) should carry, and it is why nothing needs to be read before the try.

## Verdict
Do not build a module (2) and do not pulse reset_controller: the loss of skipping (4) is small, and (5) closes it inside work that is queued anyway. The unreadable-now facts are bounded: version in {3.0.0, 3.1.0} (certain), the table choice (open, closed by the first read in our driver), the PHY registers after init (unread; they would show whether silicon matches the table, but a wrong table shows as a failed link startup, not an erase). The safe-before-any-try argument of research walleye-ufs-android-way-compared (a read first) stands for what it can read: host registers 0x00-0x9c (done) and pad state; the version moves into the matched image's own boot.

Sources
: src-google-wahoo-msm44-android11

About
: walleye-first-fastboot-boot

Material
: research/walleye-ufs-regs-reader/2026-11-19/


<a id="walleye-ufs-match-built"></a>
### walleye-ufs-match-built

Date
: 2026-11-19

Brief
: Matched UFS image built, never booted: z21 + kernel topic/ufs-match-android + UFS overlay; quirks, PHY table by version, RST_n pin 153; checks ok, rebuild identical, reviewed

Question
: Can a z image carry Android's UFS path for the H28U74301AMR (SAVECONFIGTIME only, version read at 0xE4, table by it, card RST_n pulse), built and reviewed, not tried?

Found
: NOT-TO-BOOT-ufs-on-ufs-match.img (sha256 f8f6215e60787b63cda7f332cc0ca7a6dc8452009a0bc86ddc54351d36aa4f45) = z21's header, command line, ramdisk and AVB footer, z21's dtb plus dt/msm8998-google-walleye-ufs-match.dtso (10 changed lines, checked exactly), and the Image of ~/Projects/walleye-build/wt-k-ufsm (topic/ufs-match-android, v7.3 + pmic wdt + fuel gauge RFC, diag config). Kernel: the SK hynix H28U74301AMR entry carries SAVECONFIGTIME + NO_PURGE only (ONE_TX_LANE, EXTEND_SYNC_LENGTH, DELAY_BEFORE_LPM gone); ufs-qcom prints UFS_HW_VERSION where it reads it (0xE4) and hands it to the QMP PHY by the new phy_configure_opts_ufs at init and before power on; the MSM8998 PHY has the vendor's 3.0.0 (lane 0 only) and 3.1.0 value lists, equal to the research lists by a compile test, and refuses any other version with -ENODEV (probe stops at init); pinctrl-msm8998 ngpios 154 so reset-gpios <tlmm 153> pulses the card (10-15 us, before HCE, as mainline's ufs_qcom_device_reset). Proof: tests/host/ufs-match-android.sh (source and dtb), its selftest (8 mutants fail), build/build-ufs-match.sh (all checks, rebuild byte-identical), and the UFS-off gate FAILS the image by design. Programmer review found 7 points: the refusal was not a stop (fixed: configure at init), the purge guard leaked the only device-management tag (fixed), weak tests (fixed, mutants), a dirty Image could ship (Image strings checked), the image could land where the inventory looks (named NOT-TO-BOOT-, OUT_DIR must be NOT-TO-BOOT-*), and two comment/scope points (order of the pulse differs from Android's; link-startup pre-change, clock scaling and host caps are NOT matched). Not matched: ICE, bus votes, PM-QoS, hw-gated clocks, pad drive/pull of ufs_reset, link-startup pre-change. Not known: whether the host is 3.0.0 or 3.1.0 (first read is in the try), whether the 3.0.0 lane-0-only table leaves lane 1 usable.

Sources
: src-google-wahoo-msm44-android11

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-18-ufs-android-way/


<a id="walleye-display-try1-author-saw"></a>
### walleye-display-try1-author-saw

Date
: 2026-11-19

Brief
: Display try 1, what the author saw: Google logo, then black, then Lineage within a minute; the black says the kernel reached the display handover

Question
: What did the panel do during display try 1, and what does it say about where the kernel stopped?

Found
: The author's words (2026-11-19, relayed by the Top Coordinator, 'i think' his): "google logo then a black screen i think then it rebooted into lineage not more than i minute after". So: logo (the bootloader's splash, shown while fastboot boot loads), then black, no stripes, then Android within a minute (host log: 49 s after leaving fastboot). Reading: the bootloader's splash stays on the panel until something takes the display; a kernel that never reaches a display driver would leave the logo up until the reset. Black before the reset therefore points at the kernel having reached the display handover (DPU/DSI probe, a panel reset or a clock or iommu change that blanks the bootloader's scan-out) and then died or hung before the gadget bound - consistent with a fault in the display path, and not with a kernel that failed earlier. It is one witness's 'i think', and what z21 and upstream-dts showed on the panel in their tries is not recorded, so the contrast is missing: d0 (the display kernel with z21's dtb, no display node) should keep the logo up if this reading holds; d1/d2 say which stage turns it black. Not a proof: black could also be the bootloader turning the panel off at its own reboot.

About
: walleye-display-s6e3fa5


<a id="walleye-display-try1-no-shell-what-is-known"></a>
### walleye-display-try1-no-shell-what-is-known

Date
: 2026-11-19

Brief
: Display try 1: the gadget never enumerated in the 49 s window; the clock_gcc fix IS in the image; the dtb differs from z21 only by the display nodes, the kernel only by DRM

Question
: Why did boot-display.img give no shell (left fastboot 11:40:18, Android back 11:41:07, nothing between)?

Found
: Host kernel log (journalctl -k, host grig): 11:39:26 fastboot 18d1:4ee0; 11:40:18 disconnect (left fastboot); 11:41:07 Android 18d1:4ee7 (49 s later). No USB device between: the gadget (1d6b:0104, z21 and upstream-dts: 18 s after leaving fastboot) never enumerated. The kernel died or hung before the gadget bound. pstore: per the records /sys/fs/pstore was empty after every mainline try (ml3, pk5l2, pk5-stages) and the ramoops file after unlock needs root which stock Android does not give; not re-read for this try (the keeper owns the phone). The mainline shell is telnet 172.16.43.1 with no password: the keeper did not need root or ssh, the shell never came up; no access change is needed. DTB: the dtb INSIDE boot-display.img (extracted at kernel blob offset 15870703, sha256 ed155326...) has clock_gcc on the real gcc (clock-controller@100000); the standalone images-display/msm8998-google-walleye-display.dtb (sha256 84c72763...) is the raw input that build-display-image.sh fixes itself (clock_gcc on /vendor-overlay-stubs/clock_gcc in the raw file, moved to the real gcc by the script; builder, PR 404): not stale, and not what booted. So the clock_gcc rebuild is not the cause. Versus z21's dtb (phandle-blind diff, node paths): only /soc@0/display-subsystem@c900000, its display-controller@c901000, dsi@c994000, phy@c994400 are 'okay' (z21: disabled), plus panel@0 (samsung,s6e3fa5) under the dsi, three pinctrl states (gpio94 x2, gpio10 TE), regulators l14 (1.8 V) and l22 (3.0 V) with vdd_l18_l22-supply; everything else equal. Kernel config versus z21's kernel (out-z20): only DRM, DRM_MSM(_DPU,_DSI,_DSI_10NM_PHY) =y, panel, fbdev/fbcon, backlight, LLCC/OCMEM/AOSS_QMP/MDT_LOADER/SMEM =y, UBWC_CONFIG m->y; the diagnostic fragment (DEBUG_GPIO, DYNAMIC_DEBUG) is dropped. So the cause is in the display path: a built-in driver probe (DRM_MSM, DPU, DSI, panel, or one of the five =y helpers) or the display nodes, seen only by a bisect since no log survives. The author's report of the screen is not in yet.

About
: walleye-display-s6e3fa5


<a id="walleye-display-bisect-d1-loses-the-shell"></a>
### walleye-display-bisect-d1-loses-the-shell

Date
: 2026-11-19

Brief
: Display bisect: d0 (display kernel, z21 dtb) boots a shell, 335 dmesg lines, no drm; d1 (mdss + display controller) loses it: Android back after 57 s

Question
: Which of d0, d1, d2 first loses the mainline shell, from slot b, unattended?

Found
: d0: left fastboot 15 s, gadget 1d6b:0104 at 18 s, reader 16 answers, dmesg 335 lines, class/drm empty (no display nodes, as built); material ~/lab-material/walleye/d0-try1. d1: gate and battery (4376 mV) passed; left fastboot 15 s, no mainline gadget, Android adb back after 57 s (dead-kernel path), reader found no ttyACM0 in 60 s; Android's boot reason property says bootloader (its own last reboot, not informative), pstore not readable without root; material ~/lab-material/walleye/d1-try1. Stopped at d1 as the item says; d2 not tried. So the mdss and display-controller nodes (d1 over d0) are what lose the shell. Slot b, nothing flashed, phone on Android slot b, adb up. The author was not asked to look.

About
: walleye-display-s6e3fa5


<a id="walleye-ufs-version-from-source"></a>
### walleye-ufs-version-from-source

Date
: 2026-11-19

Brief
: UFS host version stays 3.0.0 or 3.1.0 from Android's side; no print, no readable trace; the matched image's own read at ufs_qcom_init settles it

Question
: Can UFS_HW_VERSION (3.0.0 vs 3.1.0) be narrowed from the vendor source, Android's dmesg and the public record, without a register read?

Found
: Verdict: still two (certain: one of 3.0.0, 3.1.0). Evidence checked, 2026-11-19, nothing run on the phone. (1) Vendor selection: ufs_qcom_phy_qmp_v3_phy_calibrate takes (3,0,0) -> rate_A_3_0_0 table, (3,1,0) -> rate_A_3_1_0, else -ENODEV; Android's UFS works, so it is one of them. (2) Nothing prints the version: ufs_qcom_init stores hw_ver and passes it to the PHY, no dev_info; the only differing branch, ufs_qcom_configure_lpm (SVS2 PHY config with a hibern8 round trip), runs only on exactly 3.0.0 and leaves no log line, so Android's dmesg cannot tell the two apart. (3) The live Android dt (research walleye-first-fastboot-boot 2026-11-18-ufs-android-way live-ufs-props) has the same node for either: phy compatible qcom,ufs-phy-qmp-v3, freq table without an SVS2-only entry that could be told apart; not discriminating. (4) Public record: mainline maps qcom,msm8998-qmp-ufs-phy to sdm845_ufsphy_cfg and it is used on MSM8998 hardware; the vendor 3.1.0 table is the one within 10 lines of it (3.0.0: 35), a weak lean to 3.1.0 for a table that works; the vendor comment 'PHY attached to v3.0.0 controller supports SVS2' and v3 first appearing on MSM8998 lean the other way. No public record states MSM8998's HW_VERSION. Both leans are inference, not evidence. What the matched image settles: its pr_info of REG 0xE4 in ufs_qcom_init plus the table chosen by it, before the PHY is initialised; whichever it reads, the image already carries the choice. Nothing further to do from Android's side.

Sources
: wahoo-4-4-ufs-qmp-v3,mainlining-dev-ufs-phy-driver

About
: walleye-ufs-match-android-z


<a id="walleye-ufs-gap-link-startup-read"></a>
### walleye-ufs-gap-link-startup-read

Date
: 2026-11-19

Brief
: Android's link-startup pre-change = timers, RX linecfg on, core clk 150, HW clock gating, LCC off, SAVECONFIGTIME mask; mainline matches all but RX linecfg and the mask: do not carry

Question
: What does the GPL wahoo 4.4 ufs-qcom do before link startup (three Qualcomm-specific steps), what does mainline do for other Qualcomm hosts, and should the matched image carry the difference?

Found
: Read 2026-11-19 from the GPL source (android-msm-wahoo-4.4-android11 ufs-qcom.c, ufs-qcom.h, phy-qcom-ufs-qmp-v3.h) against the local mainline tree (surya-audio/linux, ufs-qcom.c); nothing run on the phone.
Android ufs_qcom_link_startup_pre_change, in order: (0) cfg_timers(G1, SLOWAUTO, link-startup timer) - clock-cycle registers; (1) ufs_qcom_phy_ctrl_rx_linecfg(true): clear bit1 (UFS_PHY_RX_LINECFG_DISABLE_BIT) of UFS_PHY_LINECFG_DISABLE = PHY_OFF(0x130) in the v3 PHY, readl/modify/writel, so RX LineCfg is on; (2) if QUNIPRO: DME_VS_CORE_CLK_CTRL (0xD002): MAX_CORE_CLK_1US_CYCLES (mask 0xFF) = 150, clear CORE_CLK_DIV_EN (bit 8); (3) ufs_qcom_enable_hw_clk_gating: REG_UFS_CFG2 (0xE0) |= bits 0-7 (all CGC_EN), then if QUNIPRO_CLK_GATING (hw major >= 3): DME rmw DL_VS_CLK_CFG (0xA00B) |= 0x3FF, PA_VS_CLK_CFG_REG (0x9004) |= 0x1FF, DME_VS_CORE_CLK_CTRL bit 9 (DME_HW_CGC_EN); (4) PA_LOCAL_TX_LCC_ENABLE (0x155E) = 0 unless UniPro 1.41; (5) if QUNIPRO_CLK_GATING: DME rmw PA_VS_CONFIG_REG1 (0x9000) |= SAVECONFIGTIME_MODE_MASK 0x6000. The 'three steps' of the item are: RX line config (1), the PA_VS_CONFIG_REG1 mask (5), hardware clock gating (3).
Mainline link_startup_notify PRE_CHANGE: cfg_timers; set_core_clk_ctrl (the same 0xD002 cycles/div step, scaled to the core clock rate, not a fixed 150); ufshcd_disable_host_tx_lcc (same as (4)). Hardware clock gating moved to hce_enable_notify POST_CHANGE (ufs_qcom_enable_hw_clk_gating: same CFG2 bits, same three DME rmw, unconditional on version) - before link startup, as before. Mainline has NO RX linecfg write (the v4/v6 PCS headers define LINECFG_DISABLE offsets but no code uses them; grep over drivers/phy/qualcomm and ufs-qcom.c) and NO SAVECONFIGTIME_MODE_MASK write (its PA_VS_CONFIG_REG1 use is a different, quirk-gated bit 12). The MSM8998 PHY compatible maps to sdm845_ufsphy_cfg; that, sdm845, sm8150 and the later hosts bring UFS up on mainline without those two steps.
Findings: (a) clock gating, LCC off and core clock control: the matched image has them through mainline (power and timing, none gates the link). (b) RX linecfg: the only link-relevant difference; vendor comment ties line-cfg trouble to power-mode change on some devices (UniPro 1.41 post-change disable only); whether the bit resets to enabled is not in the sources - an unknown the try can answer by one read of PHY+0x130 and needs no write. (c) PA_VS_CONFIG_REG1 0x6000: a Qualcomm-internal SaveConfigTime mode, power-mode-change time, no effect before the link is up; mainline hosts run without it.
Recommendation: do not carry. The image's mainline path equals Android's for what the link needs; the two missing steps are absent on every mainline Qualcomm host that boots from UFS, and the decision 2026-11-19-walleye-ufs-match-no-ice-no-linkstartup already bars new unreviewed hardware code. If the try's link comes up and a read of PHY+0x130 shows bit1 set, nothing is left; if link startup fails with the line-cfg bit set (disabled), the carry then is one reviewed PHY write - recorded as the fallback, not built now. The programmer's read of this was not taken: the item proof asks for it only on a carry, and the verdict is no carry; if the author wants one, it is a reading of two diffs of about 20 lines.

Sources
: wahoo-4-4-ufs-qcom-c,wahoo-4-4-ufs-qmp-v3,mainlining-dev-ufs-phy-driver

About
: walleye-ufs-match-android-z


<a id="walleye-netconsole-over-the-usb-gadget"></a>
### walleye-netconsole-over-the-usb-gadget

Date
: 2026-11-19

Brief
: netconsole over u_ether: set up works from the shell, and carries messages while the controller runs; whether it carries a hang or panic is not known yet

Question
: Can netconsole send the kernel log over the ECM gadget (usb0) to the host, and what does u_ether lack?

Found
: Read in the v7.3 tree: u_ether.c has no ndo_poll_controller (netpoll only calls one when a driver has it, net/core/netpoll.c:191), so netconsole sends through ndo_start_xmit and does not drain the queue itself. That works while the USB controller's interrupts run (ordinary log lines); a line printed with interrupts off, or a panic, may reach the queue and never the wire. Not known yet: whether the last lines before a dwc3 or display hang arrive. The probe therefore proves each channel with a marker line before loading anything, reports it (carries yes|no), refuses to load when neither carries, and adds the second channel, a TCP stream of /dev/kmsg over the same link; a bus hang can still stop both. Netconsole is built in (NETCONSOLE=y, NETCONSOLE_DYNAMIC=y) and set from the shell by configfs: dev_name, local_ip, remote_ip, remote_mac (the ECM host_addr 02:42:ac:10:2b:02), ports 6665/6666, then enabled=1.

About
: walleye-display-s6e3fa5


<a id="walleye-ufs-ice-verdict"></a>
### walleye-ufs-ice-verdict

Date
: 2026-11-19

Brief
: ICE inits after the PHY and before link startup in Android but cannot touch link or card; mainline without ICE only warns: skip it for the read-only probe

Question
: What does Android's probe do with ICE before the first UFS command, and does the card path need it?

Found
: Android: HCE pre-change = PHY power-up, lane clocks, then ICE init (own block 0x1db0000, 4 clocks, TZ config call, version/fuse/BIST reads, leaves global bypass); per-command key setup only for requests with a key, and returns at once for host major 3. ICE writes no link, PHY, reset or card registers and issues no command. Mainline v7.3: no msm8998 ICE node/compatible; without it ufs_qcom_ice_init warns and returns 0, no ICE access at all. Verdict: skip for a read-only probe; later an upstreamable port only if inline encryption is wanted. Not known yet: UFS_HW_VERSION of this host.

Sources
: src-google-wahoo-msm44-android11,src-mainline-v73-ufs-qcom-ice

About
: walleye-ufs-match-android-z

Material
: research/walleye-first-fastboot-boot/2026-11-19-ufs-ice/


<a id="walleye-display-late-probe-try1-no-gadget"></a>
### walleye-display-late-probe-try1-no-gadget

Date
: 2026-11-19

Brief
: Late-probe image tried once: no gadget at all (no 1d6b:0104), Android back after 57 s; same as d1, so the loss is not the display modules

Question
: Does the display late-probe image (display dtb, DRM/msm/panel as modules) reach the shell so the modules can be loaded by hand with the log streamed?

Found
: Gates passed first: battery 4375 mV, ufs-off-image.sh pass on boot-display-late.img, sha256 ok. adb reboot bootloader, lpoco lab fastboot boot now: left fastboot after 15 s, came back as Android slot b after 57 s. The host kernel log shows only Android's 18d1:4ee0 then 18d1:4ee7 (Pixel 2): no mainline gadget ever enumerated, so the shell, netconsole and TCP stream never existed and display-late-probe.sh could not run; no last-line finding. Same dead-kernel path as d1 (57 s). The modules are not loaded at boot in this image, so the cause lies in what d1 and this image share and d0 lacks: the display nodes (mdss, display controller, panel) in the dtb, or the DRM built-in parts. Nothing flashed; phone on Android slot b, adb up, battery 4384 mV. Item walleye-try-display-late-probe stays open: its proof is not met. Next, for the lane coordinator: a dtb with the display nodes disabled on this kernel with the late-probe ramdisk, to prove dtb nodes and not kernel; or a ramoops read of this death.

About
: walleye-display-s6e3fa5


<a id="walleye-ufs-gap-abl-handover-read"></a>
### walleye-ufs-gap-abl-handover-read

Date
: 2026-11-19

Brief
: The abl leaves the host and card running; our kernel resets the host, and only the matched image also pulses the card: four unpulsed probes read fine

Question
: What state does the bootloader leave the UFS host and card in for a RAM-booted kernel, and what does the matched image's reset and enable path do about it, from the dmesg of z15, z16, z17, z20 and the GPL and mainline sources?

Found
: Read 2026-11-19 from the captured dmesgs of the four images that had UFS on by accident (lab-material walleye z15-part1, z16-part1, z17-part1, z20-try1), the lab's dts history, and mainline's ufshcd.c and ufs-qcom.c (surya-audio/linux, 2e6c6521d); nothing run on the phone.

WHAT THE BOOTLOADER LEFT, as far as the images show. (1) The card was up and in use: the kernel command line the abl hands over carries androidboot.bootdevice=1da4000.ufshc and androidboot.hardware.ufs=64GB,Hynix, and its boottime stages (1BLL, 1BLE, 2BLL, 2BLE) are the abl reading the boot image from this card: the abl had the link up and the card initialised a moment before our kernel started. (2) Our kernel did not trust or use that state. mainline ufshcd_hba_execute_hce stops the host first when it is active (ufshcd_hba_stop, HCE 1->0) and restarts it, so the host controller is reset whatever the abl left; link startup (DME link startup, UniPro) runs from a fresh host. The vendor 4.4 driver does the same (HCE reset in its hba enable), so Android's own path also starts from a reset host. (3) The card side is NOT reset by that. The device reset line (RST_n, pin 153 UFS_RESET) is pulsed only through ufshcd_device_reset (ufshcd_init after the irq request, and link recovery), and ufs_qcom_device_reset returns -EOPNOTSUPP without a reset-gpios property. z20's dyndbg shows exactly that: 'No GPIO consumer reset found' after the failed lookups of reset-gpios and reset-gpio; and the lab's dts history (git log -S reset-gpios -- dt) shows the property first added by the matched image's commit (baa5540, walleye builder/ufs match android, #400), so z15, z16, z17 had none either (their captures have no dyndbg; this is from the dts, not the log). So in the four captured probes the card was NOT pulsed: it stayed in the state the abl left it, and still answered.
(4) What it did with that: no 'link startup failed', no retry, no timeout or UIC error line in any of the four (ignore_loglevel was on, so errors would show); 'scsi host0: ufshcd' to the first well-known LUN took about 250 ms in z15 (1.108 to 1.357 s), z16 (1.129 to 1.370) and z17, and about 207 ms in z20 (1.221 to 1.429); then all six LUNs sda..sdf attached and the partition tables read (45 partitions on sda). The card is the SK hynix H28U74301AMR firmware D003, the same in all four. That is: a host reset plus link startup on a card the abl left running (after the abl's own HS gear, if it used one) worked four times out of four captures, every one with the same outcome.

WHAT THE MATCHED IMAGE DOES DIFFERENTLY. It adds the RST_n pulse (10-15 us low then high, as Android's driver does) before the host starts, so the card is returned to its power-on state and the abl's leftover state is moot: the same sequence Android runs from its own abl, and a step none of the four accidental probes ran. That makes the matched image's state at start closer to Android's, but it is also the one step the evidence in dmesg does not cover: no capture shows a reset-pulsed probe on this card, because the first image with the pin reachable is the matched one. The pulse is short and standard; mainline hosts that boot from UFS use it; but 'worked unpulsed four times' is not 'worked pulsed'.

WHAT IS NOT KNOWN, and the try answers it. (a) The host's own state at handover (HCE, UTRLRDY, link state, power mode of the link, gear): no image printed anything before the HCE reset, and ufshcd reads none of it first; it cannot be read from Android either (research walleye-ufs-version-from-source). The matched image's first print is the version at ufs_qcom_init; a read of REG_CONTROLLER_ENABLE (0x34) and the host status (0x30) in the same place would show whether the abl left the host enabled, at the cost of two more reads in the spot where the version read already stands (whether the clocks are on there I did not check, so the bus-hang risk of these reads is not measured; not added by this research, offered as optional). (b) Whether the card, once pulsed, comes up the same: the try's read of the card identity and LUNs is the answer; failure of link startup after a pulse would show as 'link startup failed' with retries, and falls back on the decision 2026-11-19-walleye-ufs-linkstartup-do-not-carry (one reviewed PHY write).

VERDICT in plain words: the bootloader leaves the host enabled and the card running in whatever mode it read the boot image in; the kernel resets the host, and (matched image only) the card; either way the sequence has no write to the card, and the four unpulsed probes (z15, z16, z17, z20) show the card tolerates a host reset over its running state. The pulse is Android's own step and stands in the matched image. Nothing here asks for a change to it; one optional read-only print is named above. The gap 'abl handover' is closed to the point the sources allow: the rest is the try's to measure.

Sources
: wahoo-4-4-ufs-qcom-c,src-mainline-v73-ufs-qcom-ice

About
: walleye-ufs-match-android-z


<a id="walleye-ufs-gap-lane1"></a>
### walleye-ufs-gap-lane1

Date
: 2026-11-19

Brief
: Vendor 3.0.0 table programs lane 0 only (3.1.0 adds lane 1); Android needs nothing else for lane 1; a down lane 1 leaves link up and reads working, only the 2-lane step fails

Question
: What does the 3.0.0 PHY table program for lane 1 (TX/RX), does Android's HS-G3 two-lane link at version 3.0.0 rely on something outside the table, and what would the matched image show if lane 1 stayed down?

Found
: Read 2026-11-19 from Google's GPL wahoo 4.4 (android-msm-wahoo-4.4-android11, head 52750b8f; fetched with the earlier research's scripts/fetch-vendor.sh; tables counted from its results/phy lists); nothing run on the phone.

TABLE COUNT (entries by block): rate_A_3_0_0 = COM 35, TX0 1, RX0 15, PCS 6, TX1 0, RX1 0. rate_A_3_1_0 = COM 36, TX0 1, RX0 15, RX1 15, TX1 1 (QSERDES_TX1_LANE_MODE_1 = 0x06), PCS 9 (adds UFS_PHY_MULTI_LANE_CTRL1 = 0x02 among them). So the 3.0.0 table writes nothing for lane 1, no TX1 and no RX1; only 3.1.0 does. Rate B table is one entry and lane-free. The table's lane-1 entries are the same values as lane 0's (RX1 SIGDET/UCDR/EQ entries mirror RX0).

DOES ANDROID RELY ON ANYTHING ELSE FOR LANE 1? Outside the table, in the vendor code: (1) ufs_qcom_phy_calibrate only writes tbl_A (plus tbl_B for rate B) - no per-lane code; (2) the v3 PHY's set_tx_lane_enable is an empty function ('v3 PHY does not have TX_LANE_ENABLE register'); (3) the host enables the rx_lane1_sync_clk when the host has two lanes (ufs-qcom.c clock enable; our dtb lists the same clock-names, ours-ufs-props); (4) lanes-per-direction: the base msm8998.dtsi (v1 silicon, msm-id 0x0) says 1, the msm8998-v2.dtsi overlay says 2, and the live fdt reads 2 (live-ufs-props) - Walleye runs the v2/v2.1 description. Nothing else touches lane 1. So under 3.0.0 Android would have run its two-lane HS-G3 link on a PHY whose lane 1 was never programmed: either the hardware defaults suffice, or the host is not 3.0.0. Live: the first link is 'gear 1, 1 lane, SLOWAUTO' (1.82 s) and the power-mode change to 'gear 3, 2 lanes, FAST, rate B' follows at 2.05 s (research walleye-ufs-android-way README) - two lanes did work on this phone under Android's tables, whichever of the two it ran.

WHICH IT IS (still not known): the coherent picture is 3.0.0 table <-> v1 silicon, one lane (the base dtsi's lanes 1 beside a lane-0-only table) and 3.1.0 table <-> v2.x silicon, two lanes (the v2 overlay's lanes 2 beside a table with lane 1). Walleye is v2.1, which leans 3.1.0 - inference only: no public record states MSM8998's UFS_HW_VERSION per silicon revision (a search for one found none), and the vendor comment 'PHY attached to v3.0.0 controller supports SVS2' leans the other way (research walleye-ufs-version-from-source). The matched image's own read settles it.

IF THE VERSION READS 3.0.0 AND LANE 1 STAYS DOWN (expected, not run): the link comes up and reads work. Link startup and the first link run on one lane in PWM-G1 (the live 'gear 1, 1 lane' step), so a down lane 1 cannot stop link startup or the card read; it can only fail the later power-mode change to two lanes. What it would show: the 'power mode change' / 'failed setting power mode' error from ufshcd and a link left at one lane, G1 (debugfs power_mode showing 1 lane), not a hang, no card write. Ours is not Android here: mainline's sdm845 table (what MSM8998 uses) already writes both lanes' entries, so on 3.1.0 nothing differs for lane 1; only a 3.0.0 read uses the lane-0-only table.

ANSWER FOR THE TRY: lane 1 is a risk to speed, not to the card or the bootloader. Fallback if the read says 3.0.0 and the power-mode step fails: carry the 3.1.0 lane-1 entries (TX1_LANE_MODE_1 0x06, the 15 RX1 entries, MULTI_LANE_CTRL1 0x02) as one reviewed table change in a later image - a PHY lane-register write, not a card command; decide only after the try shows the version and the lane count (item backlog walleye-ufs-gap-lane1). Needs no phone work now.

Sources
: src-google-wahoo-msm44-android11,wahoo-4-4-ufs-qmp-v3,mainlining-dev-ufs-phy-driver

About
: walleye-ufs-match-android-z


<a id="walleye-display-dtb-bisect-built"></a>
### walleye-display-dtb-bisect-built

Date
: 2026-11-19

Brief
: f0..f3 built: the late-probe kernel with z21's dtb (control) and with the regulators, the pinctrl states, or mdss/dsi/phy okay alone; checks ok, rebuild identical; not tried

Question
: Which group of the display dtb's additions can be tried alone on the late-probe kernel, and are the images exactly that?

Found
: Four images on the late-probe image's kernel, ramdisk (init-late, module list) and header: f0 z21's dtb byte for byte (control), f1 + vreg_l14a_1p8, vreg_l22a_3p0 and vdd_l18_l22-supply (bob), f2 + the three mdss pinctrl states, f3 + mdss, DSI host and PHY okay (no panel, regulators, pinctrl; mdss_mdp has no status in z21, so its okay is a no-op). Each dtb diff against z21's is a file showing only that group; the added lines are compared exactly. Each image passes tests/host/ufs-off-image.sh, AVB footer, header/ramdisk/size equal to the late-probe image's; a run with z21 as the late image fails 6 checks; rebuild byte-identical; programmer review done. f3 does not carry the display dts's DSI vdda-supply, PHY vdds-supply or output endpoint; f1's regulators have no consumer. Sums: f0 57bf4a96, f1 78aeb579, f2 d9c539cc, f3 1ee2edb0. Not run on any phone.

About
: walleye-display-s6e3fa5


<a id="walleye-ufs-gap-sony-mechanism-public-record"></a>
### walleye-ufs-gap-sony-mechanism-public-record

Date
: 2026-11-19

Brief
: Sony's yoshino/tama UFS bootloader loss: mechanism not published; the SODP view is purge via the PURGE_ENABLE flag; one counter-case probed clean; our probe sends no purge

Question
: Why did Sony's yoshino phone lose its bootloader with a UFS probe lacking quirks, which command, which card, and can the matched image's path send it?

Found
: Verdict: the mechanism is NOT PUBLISHED. No mailing-list post, commit message or forum record names the command that wiped the bootloader. Sources searched this run: Sony bug tracker 799 and 802, the XDA thread asking exactly this question (no answer on record), the yoshino and tama dtsi warnings, the SODP forward-port commit, the postmarketOS wiki warnings; earlier run: the Kumano series author could not ask Sony.

What is said, by whom:
- A SODP contributor (bartcubbins, bug tracker 802): the issue is on all OEMs with similar memory chips; "only one write cycle and your memory will be purged (sort of)"; first places to look are UFS_DEVICE_QUIRK_NO_PURGE and EXTEND_SYNC_LENGTH; the main thing is to keep the driver from handling QUERY_FLAG_IDN_PURGE_ENABLE by any means. The sync-length quirk is "likely" about board or data-line faults, and its absence "might" cause false triggering of the purge flag or corruption. These are his beliefs, stated without a trace or log.
- The quirk list itself (forward port, 2019): NO_PURGE for Hynix hB8aL1/hC8aL1 fw D001, Samsung KLUCG4J1 fw 0101, any card older than UFS 2.1; sync length 0x48 for all Hynix; one TX lane.
- Recovery: a dump cannot be written back (bartcubbins); the SoC is QPROM-locked, EDL needs the xbl that lived in the wiped UFS, a swapped chip has no initialised RPMB (phodina). So: no way back, as the lane already assumed.

Counter-evidence: a yoshino XZ1 (Samsung KLUCG4J1ED-B0C1, UFS 2.1, fw 0200) enabled UFS on a v6.0-based mainline tree, booted several times, mounted rw, nothing erased. The fw 0200 FFU ships in Sony's image, so 0101 may be the affected revision; unproven. That card is Samsung, not our Hynix.

Can the matched image's path send it? The purge flag is set only by the ufs_bsg RPMB purge path, which the matched image never opens; the probe itself sends host reset, link startup, NOP, fDeviceInit, descriptor reads, power-mode change and the SCSI scan (INQUIRY, TUR, READ CAPACITY), no write, unmap or purge (research walleye-ufs-hazard-verdict). That holds if our tree equals mainline's. It does not explain the Sony loss: the loss happened with the same sort of probe, so either something outside the listed commands acts (a card-firmware reaction to the power-mode or sync-length settings, as the SODP contributor guesses, or a flag set by the abl/xbl image), or a Sony-specific path. Not known which.

Open and honest: what we do not know is whether the Pixel 2's Hynix firmware is a purge-on-fault revision; its model and firmware are not readable without root (hazard research). The matched image still lacks Sony's EXTEND_SYNC_LENGTH (all Hynix) and AVAILTXDATALANES; the SODP contributor ties the first to the mechanism.

Plain answer for the go note: unknown 4 stays unknown, counted as a finding. The matched image cannot send a purge on any path we can read, but the one thing that could differ, the sync-length setting for Hynix, is missing.

Sources
: src-sony-ufs-quirks-forward-port,src-yoshino-dtsi-ufs-disabled,src-sony-bugtracker-799,src-sony-bugtracker-802,src-xda-yoshino-ufs-erasure-origin

About
: walleye-ufs-match-android-z


<a id="walleye-display-dtb-bisect-tried"></a>
### walleye-display-dtb-bisect-tried

Date
: 2026-11-19

Brief
: f0, f1, f2 boot a shell (gadget at 18 s, 619-625 dmesg lines); f3 (mdss, display controller, DSI host and PHY okay) loses the gadget: Android back at 54 s

Question
: Which group of the display dtb's additions stops the gadget?

Found
: Each of f0..f3 once from slot b, f0 first, ufs-off gate and battery rule passed each time (4348-4381 mV), nothing flashed. f0 (z21 dtb, control), f1 (regulators only) and f2 (pinctrl states only): left fastboot 15 s, gadget 1d6b:0104 at 18 s, mainline-shell-read 16 answers, dmesg 619, 625, 619 lines, then reboot -f, Android back on slot b. f3 (mdss, display controller, dsi host and phy set okay, no panel node, no regulators, no pinctrl): no gadget, Android back after 54 s, the dead-kernel path. So the loss is the display controller group alone, not the regulators or pinctrl states, and with the display modules not loaded (late-probe kernel): the node enable itself, probed by built-in or early drivers (clocks, power domains, iommu), kills the kernel. Next: split f3 by node (mdss, dpu, dsi, phy), a builder piece. Material ~/lab-material/walleye/display-dtb-bisect-f0..f2 (f3 has none).

About
: walleye-display-s6e3fa5


<a id="walleye-ufs-gap-perf"></a>
### walleye-ufs-gap-perf

Date
: 2026-11-19

Brief
: Bus votes, PM-QoS, hardware clock gating and the ufs_reset pad drive are performance or power only; a read-only probe needs none of them, the pad drive rides with the RST_n pulse

Question
: What do Android's bus votes, PM-QoS groups, hardware-gated clocks and ufs_reset pad drive do, what breaks without them (performance, power or the link), and does a read-only probe need any?

Found
: Read 2026-11-19 from Google's GPL wahoo 4.4 (android-msm-wahoo-4.4-android11, head 52750b8f; fetched with the earlier research's scripts/fetch-vendor.sh into a scratch dir) against Linux v7.3 (drivers/ufs/host/ufs-qcom.c, drivers/pinctrl/qcom/pinctrl-msm8998.c, msm8998.dtsi) and our overlay dt/msm8998-google-walleye-ufs-match.dtso. Nothing run on the phone.

ANSWER FOR A READ-ONLY PROBE: none of the four items is needed. Each is performance or power; none can reach the link startup, the card's identity or a write.

1. BUS VOTES. Vendor: msm_bus client "ufs1" (ufs-qcom.c ufs_qcom_update_bus_bw_vote, set after every power-mode change; dts qcom,msm-bus,vectors-KBps, 22 cases on two paths: 95->512 to DDR, 1->650 config). MIN = no vote; PWM G1 L1 = 922 KB/s; HS G3 RA/RB L1 = 2097152 KB/s DDR + 102400 CNOC; HS G3 L2 = 4194304 + 204800; MAX 7643136 + 307200. The dts comment says why: at HS-G3 UFS runs at nominal voltage corner, so the vote pushes BIMC and CNOC to nominal to reach full throughput. Without a vote: the buses stay at whatever abl/RPM left, so HS-G3 throughput may be capped (a performance loss, not a failure; effect size unmeasured, inference only). Mainline v7.3: ufs_qcom_icc_init gets paths "ufs-ddr" and "cpu-ufs" through devm_of_icc_get; with no interconnects property in the node (msm8998.dtsi has none) of_icc_get returns NULL and icc_set_bw(NULL) returns 0 - no vote, no error; v7.3 has no msm8998 interconnect driver at all. A read-only probe runs the link startup and first link at PWM-G1 one lane (vendor vote 922 KB/s, effectively MIN): needs nothing. Later work, not the probe: HS speed wants an interconnect provider for msm8998 (not in mainline) - a backlog item when HS throughput matters.

2. PM-QOS. Vendor: qcom,pm-qos-cpu-groups <0x0F 0xF0>, latency 70 us, default cpu 0; per request a vote_work does pm_qos_update_request(70 us) on the cpu group of the request and an unvote_work drops it after 10 ms (UFS_QCOM_PM_QOS_UNVOTE_TIMEOUT_US). It keeps the issuing cluster out of deep idle while I/O is in flight, to cut completion-interrupt latency. Performance (I/O latency under cpuidle) only; sysfs pm_qos_enable switches it off. Mainline v7.3 has no such code in ufs-qcom.c and no walleye cpuidle states yet; a probe with a few reads is unaffected. Not carried; no backlog item until cpuidle exists on this lane.

3. HARDWARE-GATED CLOCKS. Vendor ufs_qcom_enable_hw_clk_gating (ufs-qcom.c, after link startup): REG_UFS_CFG2 |= CGC_EN_ALL, then for host version >= 3 the DL_VS/PA_VS clock-config masks and DME_VS_CORE_CLK_CTRL DME_HW_CGC_EN; saves leakage, no function. Mainline v7.3 has ufs_qcom_enable_hw_clk_gating called at hce_enable POST_CHANGE (CGC_EN_ALL, DME_HW_CGC_EN): same register effect, a little earlier. The one real difference (the DL/PA mask writes, with RX line config and the PA_VS_CONFIG_REG1 mask) is decided: research walleye-ufs-gap-link-startup-read and decision 2026-11-19-walleye-ufs-linkstartup-do-not-carry. Power only. Not needed.

4. UFS_RESET PAD DRIVE. Vendor pinctrl states ufs_dev_reset_assert / ufs_dev_reset_deassert (pin ufs_reset): output-low then output-high, 10-15 us each, bias-pull-down, drive-strength 8 (the dts comment: HDRV 3 = 3.1 mA, the power-on value, so the vendor sets the default, not a stronger drive). Mainline pad (UFS_RESET macro: pull_bit 3, drv_bit 0, out_bit 0, no oe, no mux; pin 153 on msm8998, outside ngpios = 150) is reachable only after a kernel change: our overlay sets gpio-ranges to 154 and reset-gpios <&tlmm 153 GPIO_ACTIVE_LOW> - mainline's ufs_qcom_device_reset then pulses the same pin (assert, delay, deassert). It drives the out bit and leaves pull and drive at the power-on value, which is what the vendor ends up with. So the pad drive belongs with the RST_n pulse the image already carries, and needs nothing beyond it. Open, unchanged: the order around the pulse differs (Android: core reset, pulse, host enable; ours: pulse, core reset in the host-enable pre-change, PHY, enable) and its effect on the card is not known (overlay header; walleye-ufs-gap-abl-handover-read).

VERDICT: bus votes - not needed (performance only at HS-G3; no provider exists); PM-QoS - not needed (latency under idle only); hardware-gated clocks - not needed (power only; mainline already enables the same gating, the mask difference is decided elsewhere); ufs_reset pad drive - already carried by the reset-gpios pulse, nothing more to add. The gap list for the solution table (walleye-ufs-solution-extracted) therefore loses these four rows as harmless-judged-and-now-read; the claim stays "read from source", not "proven on the phone": the probe's own read at PWM-G1 is what proves it.

Sources
: src-google-wahoo-msm44-android11,wahoo-4-4-ufs-qcom-c,src-mainline-v73-ufs-qcom-ice

About
: walleye-ufs-match-android-z


<a id="walleye-ufs-hynix-sync-length-verdict"></a>
### walleye-ufs-hynix-sync-length-verdict

Date
: 2026-11-19

Brief
: Android never writes PA_TxHsG1/2/3SyncLength or reads AvailTxDataLanes on the Pixel 2 Hynix card: Sony's 0x48 is not Android's value; verdict do not carry

Question
: What PA_TxHsG1SyncLength does Android use on the Pixel 2 Hynix card (H28U74301AMR fw D003) against Sony's 0x48, and should the matched image carry EXTEND_SYNC_LENGTH and AVAILTXDATALANES?

Found
: Verdict: do not carry either; the matched image stays as built (SAVECONFIGTIME and the NO_PURGE guard only).

Read, from Google's stock wahoo 4.4 tree (android-msm-wahoo-4.4-android11, head 52750b8f) fetched again this run: the vendor UFS driver never writes PA_TxHsG1/G2/G3SyncLength and never reads or writes PA_AvailTxDataLanes. unipro.h defines TX_HS_SYNC_LENGTH and PA_AVAILTXDATALANES, and nothing in ufshcd.c, ufs-qcom.c or the PHY files uses them; the vendor quirk table has no sync-length entry for any vendor (its SK hynix entries are the HS-G1-to-G3 switch for hB8aL1/hC8aL1/hC8aM1/hC8GL1/hC8HL1/hD8aL1/h08aM1, which do not match H28U74301AMR, and HOST_PA_SAVECONFIGTIME for any model). So Android's value on this card is the power-on default of the link, left as the card and host negotiated it, and Android runs the card at HS-G3, two lanes each way, rate B (live dmesg 2026-11-19: gear 3, lane 2/2, FAST, rate 2) with that default. Sony's 0x48 is a value written on top, by Sony's own quirk, for other cards (Hynix hB8aL1/hC8aL1 fw D001); the SODP contributor only believes it relates to the erase (research walleye-ufs-gap-sony-mechanism-public-record). AVAILTXDATALANES = 1 is the same story: Android uses both lanes and never sets it.

Correction to the item's note: "our tree lacks it for Hynix" is true of the matched image (its quirk table and tests/host/ufs-match-android.sh line 33 count zero EXTEND_SYNC_LENGTH and ONE_TX_LANE code in the tree), but the earlier z13 image (topic/ufs-hynix-quirks) carries both: that is the image the Android comparison already moved away from (research walleye-ufs-android-way-compared, difference 2).

Why not carry: the matched image's rule is equal to Android where Android is proven on this card; an added write is a difference from the only proven link, and it is a write whose purpose nobody has published. The proof that it is not carried is already a check (the test above).

Not known yet: the numeric value of the card's and host's sync-length attributes on live Android (no debugfs file shows DME attributes; a read needs a debug build or the vendor-kernel instrument, with its own risk). It would only matter if the try's link fails at HS-G3; then the first thing to read is the link state, not a quirk. The fallback stays decision 2026-11-19-walleye-ufs-linkstartup-do-not-carry (one reviewed PHY write if link fails).

Sources
: src-google-wahoo-msm44-android11,wahoo-4-4-ufs-qcom-c,src-sony-ufs-quirks-forward-port,src-sony-bugtracker-802

About
: walleye-ufs-match-android-z


<a id="walleye-display-f3-split-images-built"></a>
### walleye-display-f3-split-images-built

Date
: 2026-11-19

Brief
: g1, g2, g3 built from f3 (passthrough on the command line; no mdss iommus; mdss alone), all pass the UFS-off gate and AVB; rebuild identical; not tried

Question
: Can f3 be split three ways to test the iommu reading?

Found
: build/series/display-f3-split.toml, build/build-display-f3-split-dtbs.sh, build/check-display-f3-split.sh; images in walleye-build/images-display-f3-split. sha256: boot-g1 b64f487f..., boot-g2 171470d1..., boot-g3 f1d4ee01... (SHA256SUMS-display-f3-split has all six with the diffs against f3). z21's display controller node has no status (absent = enabled), so g3 sets it disabled explicitly. Programmer review: two check defects found and fixed. Not tried on the phone.

About
: walleye-display-s6e3fa5


<a id="walleye-audio-haptics-ways"></a>
### walleye-audio-haptics-ways

Date
: 2026-11-19

Brief
: Walleye audio: no sibling has it working; speaker needs Q6/ADSP + MI2S + new TAS2557 driver, not the WCD934x; haptics needs a new small DRV2624 driver

Question
: What is the way to drivers for the Pixel 2's haptics (DRV2624), speaker amps (TAS2557) and codec (WCD934x)?

Found
: What is (read, nothing changed): mainline 7.1 has no DRV2624 (drv260x/2665/2667 are other register maps) and no TAS2557 (tas2552/2562/2764/2770/2780/2781/2783 and tfa989x are other chips). It has wcd934x.c, but msm8998.dtsi carries no slimbus, lpass, q6 or sound nodes, and no mainline msm8998 phone has audio. The sibling Pixel 2 XL (nura wiki, calebccff linux-wahoo) boots with USB net; audio untested. Sunfish (sm7150) only has `ti,drv2624 haptic@5a` as a comment. So nobody has done either chip.
Hardware (vendor-kernel-hardware-inventory): DRV2624 at 0x5a on i2c_6, LRA, reset gpio95, PMI8998's own haptics disabled. TAS2557 stereo at 0x4c/0x4d on i2c_7, audio over quaternary MI2S (not SLIMbus), reset PM8998 gpio6, IRQs gpio7/8. WCD934x on SLIMbus carries the digital mics; the jack is disabled.
Finding that shapes the order: speaker playback does not need the WCD934x (inferred from the amps' MI2S wiring; the vendor routing read confirms it). It needs the ADSP (remoteproc, firmware from the vendor partition), APR/q6afe/q6asm, the MI2S dai, a machine driver, and a TAS2557 driver. The codec (SLIMbus NGD, mics) is the long part and comes after.
Ways: (1) new clean-room DRV2624 input force-feedback driver, structured like drv2667; (2) TAS2557 driver in bypass mode first (class-D on, DSP SmartAmp off), DSP firmware later; (3) port the vendor tas2557 driver whole with its firmware loader - rejected: large, tied to Android firmware, not upstreamable; (4) the sdm845 route (q6 sound card) as the pattern for ADSP + MI2S + machine driver; (5) wcd934x on SLIMbus: needs an msm8998 NGD node, no sibling has done it.
Unknowns, each settled by reading only: whether TAS2557 makes sound without DSP firmware and its minimum register sequence; the MI2S clock the amp needs; which ADSP firmware loads on mainline remoteproc for msm8998.
Risk to the reference phone: none for reading and drivers; each try is a second boot entry by the keeper.

Sources
: ti-drv2624-datasheet,ti-tas2557-datasheet,aosp-msm-marlin-codecs,nura-taimen-wiki,mainline-7-1-tree-read

About
: walleye-audio-haptics

Material
: research/walleye-audio-haptics/2026-11-19/


<a id="walleye-display-f3-split-tried"></a>
### walleye-display-f3-split-tried

Date
: 2026-11-19

Brief
: g1 (iommu.passthrough=1) and g2 (no mdss iommus) boot a shell; g3 (mdss alone) loses the gadget: the mdss node's iommus through the SMMU kills the boot

Question
: Which of g1, g2, g3 keeps the gadget with the display nodes on, and what does that say about the iommu reading?

Found
: Each once from slot b, g1 first; UFS-off gate and battery (4375-4385 mV) passed, nothing flashed. g1 (f3 + iommu.passthrough=1): left fastboot 15 s, gadget 1d6b:0104 at 18 s, shell read 16 answers, dmesg 624 lines. g2 (f3 without mdss iommus): same, gadget at 18 s, 624 lines. g3 (mdss alone, display controller disabled, iommus kept): no gadget, Android back after 63 s, the dead-kernel path. No mdss/dpu/drm lines and no /sys/class/drm in g1/g2: the display drivers are modules, not loaded. Reading (not yet proven): the death is the mdss iommus property probed early through the SMMU; passthrough or dropping the property avoids it. g3 dying alone says the display controller and DSI are not needed for it. Next: late-probe modules on the g1 or g2 dtb (walleye-try-display-late-probe), then choose passthrough or a fixed iommus entry. Material in ~/lab-material/walleye/display-f3-split-g1 and -g2 (g3 has none).

About
: walleye-display-s6e3fa5


<a id="walleye-audio-haptics-porthole-has-it"></a>
### walleye-audio-haptics-porthole-has-it

Date
: 2026-11-19

Brief
: Porthole's taimen kernel already has DRV2624, TAS2557, ADSP/q6/MI2S, WCD934x mics and voice; TAS2557 cannot be brought up without its firmware, so the bypass-mode plan fails

Question
: Is anyone's audio and haptics for the Pixel 2 (MSM8998, DRV2624, TAS2557, WCD934x) working on mainline, and what does the speaker need?

Found
: Yes: the porthole-dev pmaports tree (the 7.2.2 kernel the lab already boots) carries, for the sibling Pixel 2 XL, a DRV2624 input driver (patch 0018), a TAS2557 ASoC driver (0024, 0162, 0171-0174), ADSP remoteproc, q6 and the sound card (0084, 0085, 0159), SLIMbus NGD and WCD934x microphones (0076-0080, 0083, 0087, 0098-0104), and voice calls (0163-0175); its taimen dts has the drv2624 and tas2557 nodes, and its device package says calls and microphones were measured. So the earlier research row walleye-audio-haptics-ways, that no sibling has either chip, was wrong. Its first unknown is answered by the driver: the TAS2557 cannot be brought up by registers, its PLL setup and DSP program exist only in the firmware blob tas2557s_PG21_uCDSP.bin (loaded as tas2557s_uCDSP.bin), and without it the part stays mute and the sound card defers forever, so a firmware-free bypass driver is not a known way. That blob is a vendor file, shipped in porthole's firmware package from TheMuppets' mirror. Not yet read: whether walleye's amps are the same two as taimen's (same board family wahoo, porthole's own walleye dts has no audio nodes), and the licence of the blob. The porthole drivers are GPL-2.0-only Signed-off-by Giuseppe Maggio marked Assisted-by: LLM, ported from the downstream wahoo driver, so they are not clean-room of the vendor code; the lab's clean-room line for audio must be settled by the author.

Sources
: porthole-pmaports-taimen,ti-tas2557-datasheet

About
: walleye-audio-haptics

Supersedes
: walleye-audio-haptics-ways


<a id="walleye-display-late-probe-l-images-built"></a>
### walleye-display-late-probe-l-images-built

Date
: 2026-11-19

Brief
: L1 and L2 built: the late-probe image with iommu.passthrough=1 (L1) and without the mdss iommus property (L2); checks pass, rebuild identical

Question
: Can the late-probe image carry the g1 and g2 iommu fixes, each with exactly one change?

Found
: boot-l1.img (cmdline + ' iommu.passthrough=1', sha256 7a45100ca471e5406693b366999021afbcf2ed8dc8d4aa55931e8bc76f010171) and boot-l2.img (iommus <142 0> removed from mdss in the late image's full display dtb, sha256 700809f53df331f58566d9f3646514a202b8e4cbf604ddbac1143da81e4b10ba) in ~/Projects/walleye-build/images-display-late-l. Each has the late image's kernel, ramdisk and header words; AVB verifies; ufs-off-image.sh passes; the panel node stays. Scripts: build/build-display-late-l-dtb.sh, build/series/display-late-l.toml, build/check-display-late-l.sh. Note: the late dtb's mdss iommus is 142 0 (f3's is 149 0, different phandle numbering, same property); the late dtb is the full display dtb (panel node, regulators) and lacks z21's touch regulator, as the late image always did.

About
: walleye-display-s6e3fa5


<a id="walleye-z21-init-has-no-hold"></a>
### walleye-z21-init-has-no-hold

Date
: 2026-11-19

Brief
: z21's init does NOT hold on /tmp/hold: it restarts the phone at 180 s of uptime whatever is touched; the touch window is what is left after the device appears

Question
: Does touching /tmp/hold keep z21 up past its 180 s self-reboot, as the retry recipe of walleye-try-z21-touch-events says?

Found
: Unpacked boot-z21.img (unpack_bootimg, ramdisk): its /init is z14's; the petter subshell runs 'while [ $n -lt 90 ]' (90 beats of 2 s) and then reboot -f; there is no test of /tmp/hold in it. The hold lives only in init-late, init-pk5l, init-wdt1 and vendor3 (git grep tmp/hold build). So the recipe's hold step has no effect on z21; with Synaptics seen at 107 s (research walleye-z21-touch-events-window-missed) the reader has about 65 s, not 90. The touch program (tests/attended/touch-try.rs) therefore sets the window to what the restart leaves (180 s less uptime less 8 s) and refuses to ask the author when that is under 40 s.

About
: walleye-first-fastboot-boot


<a id="walleye-display-late-probe-l1-modules-load-no-drm-card"></a>
### walleye-display-late-probe-l1-modules-load-no-drm-card

Date
: 2026-11-19

Brief
: Late-probe L1 (passthrough): shell up at 2 s, all 13 display modules load with the shell alive; msm probes to the dpu mmap then stops; no drm card, no panel line

Question
: With iommu.passthrough=1 (L1), does the late-probe image reach the shell, and where does loading the display modules stop?

Found
: Gates: battery 4376 mV, ufs-off-image pass, sha256 ok. fastboot boot of boot-l1.img (nothing flashed, slot b): gadget 1d6b:0104 after 18 s, shell up 2 s later. display-late-probe.sh: log stream (TCP 6667) carried the marker, netconsole (UDP) did not. Steps 1-6 ran under the script; my own timeout 200 killed the script at step 7 (the phone was fine, held by /tmp/hold), so steps 7-13 were run by hand with the same commands and a fresh stream: all rc=0, shell alive after each, msm.ko and panel-samsung-s6e3fa5.ko with dyndbg=+p. The dmesg after msm shows: msm init, mdp and dsi registered, mdss mapped, DSI PLL0 vco 1577625878 Hz, last line 'dpu_kms_mmap_dpu mapped dpu address space' then mdss_runtime_suspend. No drm card (/sys/class/drm empty, no /dev/dri), no panel probe line, no error. The platform drivers msm_dpu, msm_dsi, msm_mdp, msm-mdss are registered. So with passthrough the dtb display nodes do not kill the boot: the failure is the SMMU path (matches g1/g2 vs g3), and the DRM master does not assemble: the component is waiting on something (panel/bridge/DSI host binding) with nothing logged. Android came back by itself on slot b, adb up, boot_completed 1, battery 4385 mV. L2 not tried (L1 did not fail). Stripes not looked for: no card to draw on. Next: read why the component master does not bind.

About
: walleye-display-s6e3fa5

Material
: research/walleye-display-s6e3fa5/2026-11-19/


<a id="walleye-display-why-dsi-defers-silently"></a>
### walleye-display-why-dsi-defers-silently

Date
: 2026-11-19

Brief
: L1: the DRM master waits for c994000.dsi, deferred with no reason; its node has vdda-supply but no vdd-supply, which msm8998's dsi config needs

Question
: On L1 after the display modules load, what does the msm component master wait on?

Found
: L1 (boot-l1.img, slot b, nothing flashed, gates pass, display-late-probe.sh pass: 13 modules, shell alive) with debugfs mounted by hand. device_component: aggregate c901000.display-controller 'not bound', its one component 'not registered'. devices_deferred: only 'c994000.dsi' with an EMPTY reason (dev_err_probe would have given one). The dsi device has no driver; its suppliers (pinctrl, pmic gpio, clock-controller, display-controller, phy c994400, glink-edge) are all 'available', waiting_for_supplier 0, no 'phy driver is not ready' line; the phy c994400 is bound (msm_dsi_phy). So the defer is a bare return: in msm_dsi_host_init (drivers/gpu/drm/msm/dsi/dsi_host.c) devm_regulator_bulk_get_const returns its error without dev_err_probe, and msm8998_dsi_cfg asks for 'vdd' and 'vdda'. The dsi node on the phone has vdda-supply, vci-supply, wqhd-vddio-supply and NO vdd-supply; a missing supply the core cannot give a dummy for defers silently. The mipi-dsi bus has no device (the panel registers only after the host), which is why no panel line appears. Not proven: the regulator error code was not read; the proof is an image whose dsi node has vdd-supply (the 0.9 V rail; vreg_l1a_0p875 on other msm8998 boards, to be read for the Pixel 2) and a dsi device that binds. Phone back on Android slot b (idle-android pass). Next: builder - L3 with vdd-supply on the dsi node, then walleye-try-display-late-probe again.

About
: walleye-display-s6e3fa5

Material
: research/walleye-display-s6e3fa5/2026-11-19/


<a id="walleye-display-late-probe-l3-built"></a>
### walleye-display-late-probe-l3-built

Date
: 2026-11-19

Brief
: L3 built: L1 plus vdd-supply = vreg_l1a_0p875 on dsi@c994000, nothing else; gate and AVB pass, rebuild identical, reviewed; not tried

Question
: Build the late-probe image L1 plus the vdd-supply on the DSI host node, the rail read from the phone's dtbo

Found
: boot-l3.img (sha256 9360c0579f1350128b8f43573d9900f8c74e08e0dac21e15089a628f20924e08, ~/Projects/walleye-build/images-display-late-l3/) = L1 with only the dtb changed: dsi@c994000 gains vdd-supply = <&vreg_l1a_0p875> (l1a, 0.88 V; diff in l3.diff, one line). Ramdisk, command line (iommu.passthrough=1), header, size and Image.gz are L1's; tests/host/ufs-off-image.sh and the AVB check pass; rebuild identical; the build and check scripts refuse an input that is not L1 (sha256 against SHA256SUMS-display-late-l). Programmer review done: input-identity check added, comment reworded.
THE RAIL IS NOT READ FROM THE PHONE: the dtbo entry 3 (~/Projects/walleye-build/control/dtbo.img) names no DSI core rail; its dsi fragments carry only the panel's vci (l22), wqhd-vddio (l14), pinctrl and gpios. Chosen by analogy: mainline msm8998_dsi_regulators wants vdd 0.9 V and vdda 1.2 V; our dts has vdda = l2a (1.2 V) and the DSI PHY's vdds = l1a (0.88 V). No mainline board in the tree supplies msm8998 DSI vdd. The try proves or refutes it; if the host still defers, other 0.9 V candidates are next.
For the try: tests/host/display-late-probe.sh needs a timeout of 400 s or more (item walleye-try-display-late-probe-l3). Build: build/build-display-late-l3-dtb.sh, build/series/display-late-l3.toml (lpoco-bringup image bisect), build/check-display-late-l3.sh.

About
: walleye-display-s6e3fa5


<a id="walleye-touch-program-unattended-run"></a>
### walleye-touch-program-unattended-run

Date
: 2026-11-19

Brief
: touch-try.rs unattended run: checks 1-9 pass, EVENTS-READY (120 s window), stops at the ask with 'nobody answered'; phone back on Android; program has no step into fastboot

Question
: Do the touch program's unattended parts pass for real, stdin from /dev/null?

Found
: First run stopped at step 4: the phone was on Android, not in fastboot (the program has no adb-reboot-bootloader step; pmic-try has back_to_fastboot). After adb reboot bootloader by the keeper, the rerun passed checks 1-3 (battery, built image, UFS off), boot from memory, shell + dmesg saved, touch controller listed, window 120 s (restart at 180 s), reader started, EVENTS-READY; stopped at ask 10 with 'nobody answered'. Phone restarted by itself; tests/host/idle-android.sh passes. Nothing flashed, slot b. Also: lpoco lab suite latest fails here - no password file ~/.config/devlab/google-walleye/password.

About
: walleye-attend-program-touch


<a id="walleye-display-late-probe-l3-tried-still-defers"></a>
### walleye-display-late-probe-l3-tried-still-defers

Date
: 2026-11-19

Brief
: L3 (vdd-supply = l1a) tried once from slot b: shell up, 13 modules load, shell alive; c994000.dsi still deferred, no DRM card, no panel line

Question
: Does the DSI host bind with vdd-supply = vreg_l1a_0p875, does a DRM card appear, what does the connector say?

Found
: Gates: ufs-off-image pass, battery 4376 mV, sha256 ok. fastboot boot of boot-l3.img (nothing flashed, slot b): gadget 1d6b:0104 after 18 s, shell 2 s later. display-late-probe.sh: all 13 modules loaded, shell alive (stream carried the marker, netconsole did not). Reads: devices_deferred lists only c994000.dsi; msm-mdss, msm_dpu, msm_dsi_phy (c994400.phy) bound; /sys/class/drm has only 'version', no /dev/dri, no panel line; all of dsi's devlink suppliers (pinctrl, pmic gpio, gcc, mdss, dpu, phy, glink) are 'available'. A manual bind of c994000.dsi (dd.c/dsi dyndbg on) shows really_probe, one mdss runtime resume/suspend, then EAGAIN with no message: the defer is silent and comes after the parent's resume, so it is in the host's own gets (regulators, clocks) or the phy/panel lookup. l1a as vdd did NOT clear it (or is not the one missing). No ftrace in this kernel (no tracefs), so the return site is not named. Phone back on Android slot b, idle-android pass. Material: /home/mll/Projects/walleye-build/runs/l3-1795095458. Next: read the dsi host's gets in the msm dsi driver source (msm_dsi_host_init: regulator bulk vdd/vdda, clocks, phy) against our dsi node and name which can defer; candidates: a 0.9 V vdd rail other than l1a, the vdda rail (l2a), a core clock from gcc/mmcc; or add pr_info/dev_err_probe in a try image.

About
: walleye-display-s6e3fa5


<a id="walleye-display-dsi-defer-pinctrl-stubs"></a>
### walleye-display-dsi-defer-pinctrl-stubs

Date
: 2026-11-19

Brief
: The dsi's silent defer is the vendor overlay's pinctrl-0/1 on dsi@c994000 pointing at our /vendor-overlay-stubs, before dsi_dev_probe runs; proven on the host

Question
: Which call in msm's DSI host probe defers silently on L3, against our dsi node and the regulators the kernel has registered?

Found
: Source read of v7.3 (drivers/gpu/drm/msm/dsi/dsi.c, dsi_host.c, dsi_manager.c, drivers/base/dd.c, drivers/pinctrl/devicetree.c) against the L3 dtb merged with the vendor dtbo overlay, and the L3 stream log.
1. The defer is not in the msm DSI driver at all. Every EPROBE_DEFER inside dsi_dev_probe/msm_dsi_host_init either prints (dsi_get_phy, DRM_DEV_ERROR) or goes through dev_err_probe (clocks, parse_dt, ioremap, OPP), which records a reason in devices_deferred; only devm_regulator_bulk_get_const returns bare. And dsi_dev_probe's own DBG("") and dsi_init's DBG("dsi probed=%p") never printed in L3's stream, where msm_dsi_register, mdss_runtime_resume and the PHY's dsi_pll_10nm_init did (same dyndbg, same macro): the driver's probe body never ran.
2. What runs before it, per defer-with-no-message: really_probe -> pinctrl_bind_pins(dev) (dd.c:684) -> then platform_probe: of_clk_set_defaults, dev_pm_domain_attach -> then dsi_dev_probe. The manual-bind read (really_probe, one mdss resume/suspend from pm_runtime_get_suppliers, then EAGAIN) fits a failure at pinctrl_bind_pins, right after the supplier get.
3. Found: the bootloader merges the vendor dtbo overlay 3 into our dtb. Its fragment@89 targets mdss_dsi0 (= our dsi@c994000, same label) and adds pinctrl-names "mdss_default","mdss_sleep", pinctrl-0 = <&mdss_dsi_active>,<&mdss_te_active>, pinctrl-1 = <&mdss_dsi_suspend>,<&mdss_te_suspend> (and lab/ibb/vci/wqhd-vddio supplies, qcom,platform-*-gpio, qcom,dsi-pref-prim-pan). Those four labels are external references (the overlay's __fixups__), resolved against our /__symbols__, where our generated overlay stubs define them as empty nodes under /vendor-overlay-stubs. fdtoverlay of l3.dtb with entry.3 (host, no phone) gives dsi@c994000 pinctrl-0 = <0x15c 0x169>, pinctrl-1 = <0x15d 0x16a>: phandles of /vendor-overlay-stubs/mdss_dsi_active, mdss_dsi_suspend, mdss_te_active, mdss_te_suspend. The phone's own listing of the running dsi node (why-no-drm-reads4.txt) shows those properties on it: pinctrl-0, pinctrl-1, pinctrl-names, lab-supply, ibb-supply, wqhd-vddio-supply, qcom,platform-*-gpio, qcom,dsi-pref-prim-pan.
4. dt_to_map_one_config walks the parents of each pinctrl-N target looking for a pin controller; a stub's parents are /vendor-overlay-stubs and the root, so it returns -ENODEV, turned into -EPROBE_DEFER because CONFIG_MODULES is on ("keep deferring if modules are enabled"). create_pinctrl returns it up through pinctrl_bind_pins; really_probe turns it into a deferral with no dev_err_probe, so devices_deferred has the dsi with an empty reason, forever (a new probe is tried whenever another driver binds, and fails the same way). That is every fact the keeper saw: suppliers 'available', phy bound, empty reason, no card, EAGAIN right after the mdss resume/suspend.
5. L3's vdd-supply = l1a is still needed (msm8998's dsi config lists vdd and vdda) but was never reached; the first defer is pinctrl.
6. Ranked list of what to check first: (1) pinctrl stubs, proven on the host by the merge above and by tests/host/dtb-display-pinctrl-labels.sh, which FAILS today; (2) after it clears, of_clk_set_defaults on assigned-clock-parents from the phy (silent -EPROBE_DEFER if the PHY's clock provider is missing; the PHY bound and printed its PLL, so unlikely); (3) dev_pm_domain_attach for power-domains rpmpd VDDCX (QCOM_RPMPD=y in the kernel config; the DPU and mdss with the same domain bound, unlikely); (4) the regulator gets (vdd now l1a, vdda l2a, both registered; would print a warning if missing); (5) later binds not read yet: dsi_bind's devm_drm_of_get_bridge for the panel endpoint (the panel's own probe), DPU's component. A trace image (the planned L4 function_graph) is not needed for (1).
7. The change for L4, in the display dts (dt/msm8998-google-walleye-display.dts), not the kernel: make the four labels name real tlmm groups instead of stubs. /delete-node/ the four stub labels (or leave them out of the generated stubs: build/gen-overlay-stubs.sh), and put the labels on the real groups: mdss_dsi_active on mdss-dsi-active-state, mdss_dsi_suspend on mdss-dsi-suspend-state, mdss_te_active and mdss_te_suspend on mdss-te-state (one group serves both TE states; a state never selected claims no pin). The overlay names its states mdss_default/mdss_sleep, not 'default', so pinctrl_bind_pins finds no default state and applies nothing: the pins stay with our panel node's own pinctrl, and no pin has two owners. Keep L3's vdd-supply.
8. Not decided by this reading, to read after L4: whether other nodes of ours that the overlay targets carry pinctrl or other phandles into stubs (the same silent defer): the test above is for the dsi only; a generic version walks every overlay fragment whose target is one of our 12 labels.

Sources
: linux-v7-3-pinctrl-devicetree,linux-v7-3-driver-core-dd

About
: walleye-display-s6e3fa5

Material
: research/walleye-display-s6e3fa5/2026-11-19/


<a id="walleye-overlay-stub-refs-other-nodes"></a>
### walleye-overlay-stub-refs-other-nodes

Date
: 2026-11-19

Brief
: Overlay 3 hangs stub references on one of our nodes only (dsi@c994000, dsi@c996000 disabled); the other 10 targets are overlay-made nodes no driver binds

Question
: Does the vendor overlay point pinctrl, supplies, clocks or gpios of any other node of ours at /vendor-overlay-stubs, the same silent defer as the dsi?

Found
: Host only: fdtoverlay of l3.dtb with dtbo entry 3, then every cell of the merged dts equal to a phandle under /vendor-overlay-stubs (list in the material). Before the merge: 0 references. After: 93 raw hits; 40 in phandle-bearing properties (pinctrl-N, *-supply, dmas, memory-region, *-source, extcon, *-gpio); the rest are numbers that equal a phandle (interrupts, opp-level, reg, qcom,smem, one interrupts-extended irq 0x186). 1. Of our nodes (they exist in l3.dtb) only the two dsi hosts carry any: dsi@c994000 pinctrl-0/1 = the four mdss_* stubs (the known defer) and vci-supply, wqhd-vddio-supply = stubs pm8998_l22, pm8998_l14; dsi@c996000 the same, status disabled so nothing binds it. msm's dsi driver asks for vdd and vdda, not vci or wqhd-vddio, so those two supplies defer nothing today; the panel driver will ask for its own. 2. The other 10 nodes with references exist only in the overlay: i2c@c179000 (qcom,i2c-msm-v2, apart from our qup node, tests/host/i2c-qup-after-merge.sh), bt_wcn3990, camera-flash@10, mnh-sm, ptn36241g, access_ramoops@0/1, qcom,ion-heap@30, mi2s-quat, rmtfs_rtel_sharedmem. Their compatibles have no mainline driver in our kernel, so nothing probes them and a stub reference defers nothing; when one of them is wanted (bluetooth wcn3990 supplies pm8998_l7/l17/l25/s3/s5 and pmi8998_bob_pin1; i2c_5 pinctrl) its references must be made real then. 3. So the silent-defer class is closed by L4's four labels: no other node of ours has it. 4. tests/host/dtb-overlay-stub-refs.sh is the generic check: our enabled nodes, pre-probe properties (pinctrl-N, clocks, power-domains, phys, resets, iommus) at stubs fail; supplies are listed as notes. It fails today on l3.dtb (dsi@c994000 four pinctrl, notes vci/wqhd-vddio) and passes once L4's labels name real groups (not run on an L4 dtb yet: not known yet).

Sources
: linux-v7-3-pinctrl-devicetree

About
: walleye-display-s6e3fa5

Material
: research/walleye-display-s6e3fa5/2026-11-19/


<a id="walleye-modem-way"></a>
### walleye-modem-way

Date
: 2026-11-19

Brief
: Modem: mainline has the MSM8998 MSS driver; OnePlus 5 runs it with qrtr/rmtfs/pd-mapper/tqftpserv, calls broken; nobody shows a Pixel 2 modem

Question
: How can the Pixel 2 modem (calls, SMS, data) work on mainline?

Found
: q6v5-mss for msm8998 is upstream (2019). Closest working phone, OnePlus 5 (same SoC): modem up, ModemManager sees it only with the ipa module held back, calls/SMS broken, remoteproc crashes after Wi-Fi disconnects. Vectors: (1) remoteproc-only proof, blobs from the factory image, userspace rmtfs/pd-mapper/tqftpserv/qrtr, ~8 h, proof MSS ready + qrtr-lookup; (2) ModemManager SMS/registration with a SIM, ~10 h; (3) data over IPA by hand, ~15 h, unstable on OnePlus 5; (4) wait for OnePlus 5 fixes. Not known yet: modem partition layout and rmtfs files on walleye, whether the Wi-Fi diag-router workaround is needed, any working Pixel 2 modem. Unread: pmOS walleye wiki (blocked by Anubis), kcxt/linux-wahoo. Chosen: vector 1 then 2, read-only until walleye-ufs-readonly settles.

Sources
: mss-msm8998-driver-1665cbd5,pmaports-oneplus5-mainline-mr3531,modemmanager-issue-386,pmos-msm8998-wiki

About
: modem-calls


<a id="walleye-sensors-way"></a>
### walleye-sensors-way

Date
: 2026-11-19

Brief
: Sensors: all sit behind the SLPI; mainline has remoteproc_slpi for msm8998 (disabled, no fastrpc node); the SDM845 libssc/hexagonrpcd recipe is the way

Question
: How can the Pixel 2 sensors work on mainline when the SLPI owns their buses?

Found
: Our vendor-kernel-hardware-inventory says the AP tree has no sensor chips, so direct i2c drivers are probably not possible (not proven). Mainline msm8998.dtsi has remoteproc_slpi at 5800000, disabled. pmaports MR 4050 gives the SDM845 stack (SLPI remoteproc, FastRPC, hexagonrpcd, libssc, iio-sensor-proxy) with firmware from the user's own phone. Vectors: (1) full stack ~20-40 h; (2) direct i2c, likely blocked; (3) SLPI + qrtr + libssc only, first milestone; (4) defer. Unknowns: SLPI boots under PAS with Pixel firmware; the memory carve-out differs (0x94b00000/7 MiB stock vs 0x94c00000/15 MiB HTC); msm8998 FastRPC node not known yet. Chosen: 3 as the first milestone toward 1.

Sources
: lkml-slpi-msm8998-pas-2019,pmaports-mr4050-sdm845-sensors,pmos-msm8998-wiki

About
: sensors


<a id="walleye-camera-way"></a>
### walleye-camera-way

Date
: 2026-11-19

Brief
: Cameras: mainline camss has no MSM8998, no IMX362/IMX378 driver, no Pixel VCM driver; far from working, sdm660 camss is the base

Question
: How can the Pixel 2 cameras (IMX362 rear, IMX378 front) work on mainline?

Found
: Nothing exists for walleye. Del Regno's SDM630/660 camss (VFE 4.8, CSID 5.0) is said to be 90% reusable for msm8998. The sdm670-mainline Pixel 3a effort has out-of-tree IMX355/363 and is blocked on a VCM driver. Vectors: (1) port msm8998 camss on the sdm660 base plus an IMX362 driver, 40-80 h, one raw frame; (2) rebase sdm670-mainline patches, 30-60 h; (3) front IMX378 only, no VCM/OIS; (4) libhybris, not researched, not upstream. Pixel Visual Core probably not needed for raw capture (inference). Chosen: vector 1 to one raw frame, first step host-only: diff the wahoo downstream camera dtsi against the sdm660 camss tables; it waits behind UFS and modem, sensors.

Sources
: camss-sdm630-660-v2,sdm670-mainline-camera-vcm-issue,imx378-rfc-2020

About
: camera-rear


<a id="walleye-nfc-way"></a>
### walleye-nfc-way

Date
: 2026-11-19

Brief
: NFC: PN553 is a mainline nxp-nci device (nxp,pn553 binding); the work is a dts node from Android's dtb; the PN80T secure element is out of reach

Question
: How can the Pixel 2 NFC work on mainline?

Found
: nxp-nci with nxp,pn553 and enable-gpios is mainline. Vector A (chosen): node with I2C address, enable/IRQ GPIOs and supplies read from the Android dtb on the host, neard/libnfc, proof a tag poll, ~4 h, upstreamable. B: secure element PN80T, closed, rejected. C: skip. Unknown: whether the PN553 needs firmware download.

Sources
: lkml-nxp-pn553-binding

About
: nfc


<a id="walleye-fingerprint-way"></a>
### walleye-fingerprint-way

Date
: 2026-11-19

Brief
: Fingerprint: the sensor model is not confirmed (CrucialTec reported); no libfprint path known; identify it first, then decide

Question
: How can the Pixel 2 fingerprint reader work on mainline?

Found
: Press report says CrucialTec module; Pixel 3 uses FPC1075; not confirmed for walleye. No mainline or libfprint support known; Android's HAL may need a TrustZone trustlet. Vectors: A identify sensor and bus from the vendor dtb, host only, ~1 h, proof a named compatible; B userspace SPI driver with libfprint, protocol probably proprietary and TEE-gated, rejected for now; C defer. Chosen: A then decide.

Sources
: biometricupdate-pixel2-crucialtec

About
: fingerprint


<a id="walleye-deep-sleep-way"></a>
### walleye-deep-sleep-way

Date
: 2026-11-19

Brief
: Deep sleep: msm8998 has PSCI idle states upstream (latency fix v5.16); whether s2idle/RPM sleep reaches deep states is not known; measure Android's suspend current first

Question
: How can the Pixel 2 reach deep sleep and low standby current on mainline?

Found
: Upstream has PSCI cpuidle states for msm8998; pmOS lists CPUidle Partial; a OnePlus 3T write-up found cpuidle-psci disabled in the config. Not known yet: s2idle vs PSCI suspend state, RPM sleep sets and XO shutdown, Android's suspend current. Vectors: A enable PSCI cpuidle + s2idle and read rpm_stats/cpuidle residency, ~6 h, risk of resume hang; B Android baseline suspend current first, needs a meter and the author's hands; C cpuidle only. Chosen: B then A, after the PMIC watchdog proof.

Sources
: lkml-cpuidle-msm8998-latency-fix,hackernoon-oneplus3t-mainline-pm,pmos-msm8998-wiki

About
: deep-sleep


<a id="walleye-display-late-probe-l4-built"></a>
### walleye-display-late-probe-l4-built

Date
: 2026-11-19

Brief
: L4 built: L3 with the four overlay pinctrl labels on real tlmm groups, their stubs removed; test passes (fails on L3), gate and AVB pass, rebuild identical, reviewed; not tried

Question
: Build L3 with mdss_dsi_active, mdss_dsi_suspend, mdss_te_active, mdss_te_suspend naming the real tlmm groups, not stubs

Found
: boot-l4.img sha256 1dfeebe2c1b6867a0f3fb9f18094e3755e9933cee668dbb177d5af27ed1750d9 (~/Projects/walleye-build/images-display-late-l4/) = L3 with only the dtb changed: /__symbols__ of the four labels now point at /soc@0/pinctrl@3400000/mdss-dsi-active-state, mdss-dsi-suspend-state and mdss-te-state (twice), and the four empty stubs under /vendor-overlay-stubs are gone (l4.diff: 4 stub nodes, 3 group lines gain labels, 4 symbol lines). dt/msm8998-google-walleye-display.dts now gives the same on a fresh build (/delete-node/ the four stubs, labels on the groups; compiled against wt-k-fg, same symbols). L3's vdd-supply, ramdisk, command line, size, Image.gz are kept. tests/host/dtb-display-pinctrl-labels.sh fails on L3's dtb and passes on L4's (and on the dtb inside boot-l4.img); dtbo-overlay-merges.sh and touch-gpio-single-claimant.sh pass; UFS-off gate and AVB pass; dtb and image rebuild identical. Programmer review: no blocker; re-diff from the images added to the check. Not checked by the reviewer: that the overlay names its states mdss_default/mdss_sleep (from research walleye-display-dsi-defer-pinctrl-stubs). gen-overlay-stubs.sh needed no change: it makes stubs only for labels our dtb lacks. Build: build/build-display-late-l4-dtb.sh, build/series/display-late-l4.toml (lpoco-bringup image bisect), build/check-display-late-l4.sh. The try is walleye-try-display-late-probe-l4.

About
: walleye-display-s6e3fa5


<a id="walleye-fingerprint-identify-dtb"></a>
### walleye-fingerprint-identify-dtb

Date
: 2026-11-19

Brief
: Fingerprint: vendor dtb names fpc,fpc1020, irq GPIO86, reset GPIO128, vdd_io S4, no SPI node; CrucialTec is the module, FPC the chip

Question
: Which sensor and which bus is the Pixel 2 fingerprint reader, from the vendor dtb?

Found
: Vendor dtbo (all walleye/taimen entries): fp_fpc1020, compatible fpc,fpc1020, irq tlmm86, reset tlmm128, vdd_io-supply pm8998_s4. No SPI bus in the node: the vendor driver (fpc1020_platform_tee.c) only does gpio and wakelock, the data path is a TrustZone trustlet. CrucialTec (press) = module maker, FPC = chip. Exact chip and SPI controller unknown: found by an SPI read of HWID. Precedent: emainline read HWID of an FPC1140C on msm8996 with a small SPI driver. libfprint has no phone-SPI FPC driver. Vectors: A SPI HWID probe from a test kernel (cheap, answers bus + chip + TZ lock); B full userspace driver on libfprint (protocol/image capture proprietary, large, after A); C defer. See research/walleye-fingerprint/2026-11-19/README.md.

Sources
: biometricupdate-pixel2-crucialtec,emainline-fingerprint-p1,fpc1020-tee-android-kernel,libfprint-supported-devices

About
: fingerprint

Material
: research/walleye-fingerprint/2026-11-19/

Supersedes
: walleye-fingerprint-way


<a id="walleye-touch-program-unattended-run-2"></a>
### walleye-touch-program-unattended-run-2

Date
: 2026-11-19

Brief
: touch-try.rs unattended run 2 from Android, no hand step: steps 1-10 pass, EVENTS-READY, stops at ask 11 'nobody answered'; phone back on Android slot b

Question
: Does touch-try.rs now run unattended from Android with the enter-fastboot step in?

Found
: Yes. Checks 1-3, step 4 (enters fastboot itself), step 5 boot from memory, checks 6-8 (window 120 s, restart at 180 s), step 9, check 10 EVENTS-READY all pass; stops at the ask with 'nobody answered'. Nothing flashed, slot b. After the 180 s self-reboot idle-android passes (slot _b, adb up). stdin /dev/null. Note: lpoco lab suite latest still needs ~/.config/devlab/google-walleye/password (absent), so the suite was not read.

About
: walleye-attend-program-touch


<a id="walleye-display-late-probe-l4-tried-dsi-binds-panel-defers-on-reset"></a>
### walleye-display-late-probe-l4-tried-dsi-binds-panel-defers-on-reset

Date
: 2026-11-19

Brief
: L4 tried once from slot b: c994000.dsi now probes and binds; the panel defers on reset-gpios (cannot find GPIO chip gpiolib_shared.proxy.6); no DRM card yet

Question
: With the four overlay pinctrl labels on real tlmm groups (L4), does the dsi probe, does a DRM card appear, does the panel bind?

Found
: Gates: ufs-off-image pass, sha256 ok, battery 4377 mV, slot b. fastboot boot of boot-l4.img (nothing flashed): gadget 1d6b:0104 after 18 s, shell 2 s later; display-late-probe.sh: all 13 modules load, shell alive (stream carried the marker, netconsole did not). dsi_dev_probe ran, 'dsi probed', msm_dsi_host_init 'Dsi Host 0 initialized': the dsi left the deferred list (the pinctrl stubs were the silent defer). Now devices_deferred lists only 'c994000.dsi.0 panel-samsung-s6e3fa5: Failed to get reset-gpios'; dmesg: 'cannot find GPIO chip gpiolib_shared.proxy.6, deferring', then 'No GPIO consumer reset found'. The panel's reset-gpios is tlmm 94 (dt/msm8998-google-walleye-display.dts:88); the shared-GPIO proxy chip it looks up does not exist. /sys/class/drm has only 'version', no /dev/dri, no connector: no 'console and connector read'. Phone back on Android slot b, idle-android pass. Material: /home/mll/Projects/walleye-build/runs/l4-1795098032. Next: find why the proxy for tlmm 94 never registers (another consumer of pin 94 in dtb or overlay, or gpiolib-shared not built) and fix it in an L5; one try.

About
: walleye-display-s6e3fa5


<a id="walleye-z21-touch-events-pass"></a>
### walleye-z21-touch-events-pass

Date
: 2026-11-19

Brief
: z21 touch on a person's swipe: Synaptics S3708AR probed, 3593 EV_ABS events read (4358 lines); phone back on Android

Question
: Does the RMI4 touch device on z21 make EV_ABS events when a person touches the glass?

Found
: Attended run of tests/attended/touch-try.rs once, at the author's Go (relayed by the Top Coordinator, go until 16:18): battery, image and UFS-off checks passed; booted z21 from slot b, reader showed EVENTS-READY for 120 s; the author swiped the whole glass and tapped the corners and said ok (relayed). The reader saw 4358 event lines, touch-check.sh: pass walleye-touch-events, 3593 EV_ABS events from 'Synaptics S3708AR'. Phone returned to Android by itself (adb device). Log: /home/mll/lab-material/walleye/touch-try-1795098876.log (not in git).

About
: walleye-first-fastboot-boot


<a id="walleye-tas2557-v3-vs-porthole"></a>
### walleye-tas2557-v3-vs-porthole

Date
: 2026-11-19

Brief
: Boiano's v3 TAS2557 (binding + driver, on the list) fits walleye's two amps and the same TI firmware format; porthole's port has no binding and a one-node hack, so start from v3

Question
: Which TAS2557 driver should walleye's series start from: Boiano's v3 on linux-sound, or porthole's port (0024, 0162, 0171-0174)?

Found
: Both drive the same part with the same TI uCDSP firmware container (both parse the 'TAS firmware' image; walleye still needs the phone's own tas2557s_PG21_uCDSP.bin, never in git).
v3 (2026-07-17, linux-sound): binding ti,tas2557 with Reviewed-by Krzysztof Kozlowski; one node, reg = <0x4c>, <0x4d> for a stereo pair (DEV_A/DEV_B by reg order), four required supplies (vbat, iovdd, avdd, dvdd), reset-gpios, interrupt, optional firmware-name ('defaults to a name derived from the silicon revision'), ti,imon/vmon-slot-nos. Driver 3067 lines: mono and dual-device stereo, fault-interrupt recovery, word length from the stream. Exercised on Xiaomi Mi A2, Redmi Note 6 Pro, Redmi 5 Plus (mono) and Mi Pad 4 (stereo, SDM660). Mark Brown's review of the driver (07-19) still open: board-specific startup GPIO table, firmware device-count check, PLL index range error, sense mute on suspend, use_pmdown_time. No v4 found by 2026-11-19. Not merged.
Porthole (taimen, 7.2.2): driver 1347 lines (0024) plus control patches, Assisted-by: LLM, no binding, no supplies; its dts describes the pair as ONE node at reg 0x4d with the driver claiming 0x4c itself and reset-gpios on pm8998 gpio index 5; picks the firmware by REV_PGID (0xa0 = PG2.1 -> tas2557s_PG21_uCDSP.bin). Measured on taimen: both addresses ACK, PG2.1.
Fit to walleye: same wahoo board family, so the two-amp pair at 0x4c/0x4d on a shared reset is the likely shape (unread on walleye: its own dts has no audio nodes; the keeper's i2c read, walleye-haptics-i2c-answers sibling, settles it). v3's binding describes that shape properly; porthole's node would not pass dt-binding review.
Unknowns: (1) v3 on the PG2.1 firmware with MI2S quaternary on msm8998 - never run on Qualcomm 8998; its startup table wires ASI2 GPIOs that may not match the pixel; (2) whether v3 selects tas2557s_PG21_uCDSP.bin by itself, or needs firmware-name in the dts; (3) the amps' supplies on walleye (vbat/iovdd/avdd/dvdd) - the vendor dts names them. All three are settled by building v3 and one boot try, none by the phone first.
Licence: v3 is Boiano's own code with a Signed-off-by; porthole's is declared ported from the downstream wahoo driver, so v3 is the cleaner base for the lab's clean-room line.

Sources
: lkml-boiano-tas2557-v3,lkml-broonie-tas2557-v3-review,porthole-pmaports-taimen

About
: walleye-audio-haptics


<a id="walleye-display-late-probe-l5-built"></a>
### walleye-display-late-probe-l5-built

Date
: 2026-11-19

Brief
: L5 built: L4 with label mdss_dsi0 on a disabled stub, so the overlay's reset-gpio <tlmm 94> no longer makes the panel's gpio shared; test fails on L4, passes on L5

Question
: Why is the gpiolib_shared proxy for the panel reset (tlmm 94) missing, and what image fixes it?

Found
: gpiolib-shared.c makes a gpio shared when two available nodes name it; the proxy is a module (GPIO_SHARED_PROXY=m, GPIO_SHARED=y) not loaded in the late-probe image. Claimants of tlmm 94 after the overlay merge on L4: the panel reset-gpios and the vendor overlay's qcom,platform-reset-gpio on dsi@c994000 (fragment 89; dsi1, fragment 90, is disabled so skipped). L5 puts the label mdss_dsi0 on a new stub under the disabled /vendor-overlay-stubs, so the overlay's properties land unscanned (lever of z21). tests/host/display-reset-gpio-single-claimant.sh: 2 claimants on L4, 1 on L5. Programmer review: the overlay's other uses of mdss_dsi0 (fragments 12, 38) are downstream-only and harmless; fixes applied. Proof is host-side fdtoverlay; the bootloader uses libufdt, so the phone try is the witness. Alternative not taken: load gpio-shared-proxy.ko. sha256 boot-l5.img fb813a9a702e11a2b3d6bd0b981dceecfb21fe0ca7947a03ebe45d62ed6c2ef5. The shared dts is not changed (label mdss_dsi0 is the dtsi's); L5 patches L4's dtb like L1..L4.

About
: walleye-display-s6e3fa5


<a id="walleye-display-late-probe-l5-tried-dsi-connected-1080x1920"></a>
### walleye-display-late-probe-l5-tried-dsi-connected-1080x1920

Date
: 2026-11-19

Brief
: L5 tried once from slot b: the panel binds, DRM card0 appears, connector DSI-1 connected 1080x1920; shell alive, 13 modules load

Question
: With the mdss_dsi0 label moved off the dsi node (L5), does the panel's reset gpio resolve, does the panel bind and a DRM card appear?

Found
: Gates: sha256 fb813a9a..., ufs-off-image pass, battery 4376 mV, slot b. fastboot boot of boot-l5.img (nothing flashed): gadget 1d6b:0104 after 18 s, shell 2 s later; display-late-probe.sh pass: all 13 modules load, shell alive; stream carried the marker, netconsole did not. The line 'cannot find GPIO chip gpiolib_shared.proxy' is gone (0 mentions in dmesg). dsi probed, Dsi Host 0 initialized, the panel c994000.dsi.0 found its reset-gpios, msm_dpu bound c994000.dsi, DRM card0 and renderD128 exist (/dev/dri), /sys/class/drm/card0-DSI-1 status connected, modes 1080x1920; the DPU atomic commit for the 1080x1920 mode was in the stream. devices_deferred empty. Not read: whether the glass lit (no eyes; the author not asked), the panel's own init sequence replies. Phone back on Android slot b by itself after /tmp/hold removed; idle-android pass. Material: /home/mll/Projects/walleye-build/runs/l5-1795100051 (not in git). Next: read the panel prepare/enable lines and a modetest or fbcon frame; ask the author to look only once the console and DRM state are read.

About
: walleye-display-s6e3fa5


<a id="walleye-display-stripes-l6-built"></a>
### walleye-display-stripes-l6-built

Date
: 2026-11-19

Brief
: L6 built: L5 plus a static stripe drawer (fbdev write, pan, forced commit); ramdisk control equals L5's, gate and AVB pass, rebuild identical, reviewed; not tried

Question
: Which image draws four stripes on the panel, unattended, with the connector read back?

Found
: L6 = L5 plus /bin/walleye-stripes in the ramdisk; kernel, dtb, command line, header words and size are L5's. The drawer (tools/walleye-stripes, Rust, argenv) writes four stripes (red, green, blue, white) to /dev/fb0 (fbdev emulation of card0), then pans, forces a set_par commit and unblanks (each result logged; a command-mode panel needs a commit), holds --seconds, clears to black (release runs even if the draw failed); log lines at draw and release go to stdout and /dev/kmsg; connector status/enabled/modes and fb0 name/modes are read before and after. Chosen over modetest (no aarch64 build) and a libdrm dumb-buffer program (needs libdrm; fbdev needs only ioctls). Started by tests/host/display-late-probe.sh after the settle (STRIPES_SECONDS, default 20; the try's proof asks for at least 60, so set STRIPES_SECONDS=60); selftest extended (drawer present, absent, 0 s, nonzero exit) and passes. Checks: cargo test (frame; kernel struct sizes 160/80), fmt, clippy clean; drawer rebuilt twice identical; image: ramdisk without the drawer equals L5's byte for byte, file list gains only bin/walleye-stripes, AVB verifies, UFS-off gate and tests pass, image rebuilt identical. Programmer review found a wrong fb_var_screeninfo size (152, not 160: a stack overrun), the unlogged pan, kmsg double writes, a draw left standing on failure: all fixed. Not known: whether the fbdev write reaches the glass; the try says. sha256 boot-l6.img 8ca3af879b4c9d87ff98f8d269282557131ca8eef5d39bc42d5a97eb5e587bad; walleye-stripes 7a4648a96352abf0bff4787c733e5606711e52b8c94fb4555fc999a9677e0f16.

About
: walleye-display-s6e3fa5


<a id="walleye-display-stripes-l6-tried-draw-calls-ok"></a>
### walleye-display-stripes-l6-tried-draw-calls-ok

Date
: 2026-11-19

Brief
: L6 tried once from slot b: fb0 msmdrmfb, connector connected/enabled 1080x1920; pan, commit, unblank return 0; panel init commands sent; whether the glass lit not known

Question
: With L6, unattended, does the stripe drawer draw and hold on the panel, and what does the panel path say?

Found
: Gates: sha256 8ca3af87..., ufs-off pass, battery 4377 mV, slot b. fastboot boot of boot-l6.img (nothing flashed): gadget 1d6b:0104 after 18 s, shell 2 s later. display-late-probe.sh with STRIPES_SECONDS=60 (material /home/mll/Projects/walleye-build/runs/l6-1795102107, not in git): stream carried the marker, netconsole did not. The drawer logged fb0 msmdrmfb 1080x1920 32bpp, connector connected/enabled/1080x1920 before the draw; FBIOPAN_DISPLAY, FBIOPUT_VSCREENINFO (force) and FBIOBLANK (unblank) each returned 0; draw line 'four stripes held 60 s' at kernel 442 s. The stream shows dsi_mgr_bridge_pre_enable, then eight dsi_cmds2buf_tx ret=50 with dsi_host_irq after each (the panel's init commands went out; no error line among them), then DPU commits with vblank counts rising through 500 s. 117 s after the draw began the shell found no walleye-stripes process and the connector still connected/enabled. The host script reported fail 'drawer did not end with 0': its telnet session for the drawer ended before the 60 s hold, so the drawer's exit code and release line were not captured (script flaw to fix: run the drawer detached with its log in a file, read after). Not known: whether the glass lit (author not asked), the drawer's exit code, whether the hold was a full 60 s. Phone back on Android slot b by itself after /tmp/hold removed; idle-android pass, battery 4333 mV. Next: a drawer run detached in the script; the attended look only after that.

About
: walleye-display-s6e3fa5


<a id="walleye-drv2624-image-built"></a>
### walleye-drv2624-image-built

Date
: 2026-11-19

Brief
: drv1 built: z21 with the DRV2624 series (driver built in) and vibrator@5a; 36 checks ok, rebuild identical, reviewed; not tried

Question
: Can the lane's test kernel carry the DRV2624 series in a UFS-off boot image?

Found
: boot-drv1.img sha256 96e85804db5478aae4525266997dfcf65f6990493cbb00ac3398114cc3501e8b: z21's ramdisk/header/size, kernel v7.3 + pmic-wdt + fuel gauge RFC + kernel/drv2624 0001-0004 as commits (tree walleye-build/wt-k-drv), dts vibrator@5a (reset gpio 95, motor values) from dt/. UFS-off gate and AVB pass, rebuild identical, tests/host/drv2624-builds.sh passes with the dtb. Programmer review: added checks for patch 0004 in the kernel and the motor values. Not booted. The keeper reads ls /sys/bus/i2c/devices, the 6-005a driver link and dmesg over the mainline shell.

About
: walleye-audio-haptics


<a id="walleye-drv1-tried-drv2624-probes"></a>
### walleye-drv1-tried-drv2624-probes

Date
: 2026-11-19

Brief
: drv1 once from slot b: DRV2624 answers at 0-005a (c17a000.i2c, i2c-0), id 0x03, input drv2624:haptics registered; phone back on Android slot b

Question
: Does the DRV2624 on the Pixel 2 answer on I2C with the drv1 image, and does the driver bind?

Found
: Gates passed right before (battery 4376 mV, sha256 of boot-drv1.img, ufs-off-image.sh, idle-android). adb reboot bootloader, lpoco lab fastboot boot now: left fastboot 15 s, gadget 1d6b:0104 at 18 s, telnet 172.16.43.1 shell, kernel 7.3.0-00011-g25cc4008afc3-dirty. dmesg: 'drv2624 0-005a: DRV2624 id 0x03' at 1.069 s, then 'input: drv2624:haptics' at .../c17a000.i2c/i2c-0/0-005a/input/input1; Synaptics rmi4 1-0020 also up. So the part is on the bus numbered i2c-0 (the dts label i2c_6 is not the Linux number): the item's 6-005a path does not exist, 0-005a does. Id register reads back 0x03 through the driver's probe. Not read: which rail powers it (the dts reset gpio 95 and the vibrator@5a node are the only supplies named), and no vibration was commanded (no force-feedback effect played). Material ~/lab-material/walleye/drv1-try1 (answers.txt). The init's 180 s timer restarted the phone though /tmp/hold was touched (as z21); Android back on slot b, adb up, 4376 mV, nothing flashed.

About
: walleye-audio-haptics


<a id="walleye-drv2"></a>
### walleye-drv2

Date
: 2026-11-19

Brief
: drv1 again: 0-005a bound to driver drv2624, name drv2624, of_node vibrator@5a, only supplier the pinctrl; no regulator linked; Android back on b

Question
: Is the DRV2624 at 0-005a bound to its driver, and what supplies it?

Found
: Second drv1 try (gates: sha256, ufs-off-image.sh, battery 4377 mV). In the shell: /sys/bus/i2c/devices/0-005a/driver -> drivers/drv2624, name drv2624, of_node soc@0/i2c@c17a000/vibrator@5a, dmesg 'DRV2624 id 0x03' at 1.16 s and input1 drv2624:haptics registered. Supplier links: only platform:3400000.pinctrl; no regulator supplier (the dts names none), so the rail is not known: the chip answers, its power source is read as always-on or shared, not measured. No effect played. Phone back on Android slot b, stock 4.4.302, adb up, 4370 mV after the init's 180 s restart; nothing flashed. Material ~/lab-material/walleye/drv1-try1/answers2.txt.

About
: walleye-audio-haptics


<a id="walleye-display-stripes-l6-tried-2-drawer-held-60s"></a>
### walleye-display-stripes-l6-tried-2-drawer-held-60s

Date
: 2026-11-19

Brief
: L6 tried a second time, drawer detached: exit 0, held 60.3 s, every ioctl 0, connector connected/enabled before and after; whether the glass lit still not known

Question
: With the drawer detached, does it end with 0 and hold the full 60 s on L6, unattended?

Found
: Gates: sha256 8ca3af87 ok, ufs-off pass, battery 4376 mV, slot b. fastboot boot (lpoco lab fastboot boot now, nothing written): gadget 1d6b:0104 after 18 s, shell 2 s later. display-late-probe.sh STRIPES_SECONDS=60 (material /home/mll/Projects/walleye-build/runs/l6b-1795105982, not in git): the script reported fail because its 70 s read came while the drawer still ran; read again ~45 s later the log ends stripes-rc=0-end. Kernel stream: draw line at 441.12 s, release pan at 501.45 s = 60.3 s hold. FBIOPAN_DISPLAY, FBIOPUT_VSCREENINFO (force), FBIOBLANK (unblank) = 0; release clears to black; fb0 msmdrmfb and connector connected/enabled 1080x1920 before and after. Script flaw: the drawer reaches its hold ~12 s after the settle and the fixed sleep of STRIPES_SECONDS+10 leaves too little margin; the read should poll for stripes-rc up to a bound. Netconsole UDP carried no marker again, TCP stream did. /tmp/hold removed, phone back on Android slot b by itself: idle-android pass, battery 4383 mV. Not known: whether the glass lit (author not asked; the attended try's question).

About
: walleye-display-s6e3fa5


<a id="walleye-modem-blobs-found"></a>
### walleye-modem-blobs-found

Date
: 2026-11-19

Brief
: Pixel 2 modem firmware found read-only: modem_b is a FAT image with image/modem.mdt+b00-b27, mba.mbn, qdsp6m.qdb; rmtfs partitions read

Question
: Where are the modem blobs and rmtfs partitions of the Pixel 2, and can they be read without writing the phone?

Found
: With Android on slot b, adb root (Android is throw-away; there is no su), dd of /dev/block/by-name to ~/lab-material/walleye/modem-2026-11-19/ (mode 700, outside git), nothing written to the phone: modem_a and modem_b (80 MiB each, identical sha 4ae0e793), fsg 1.5 MiB, fsc 1 MiB, modemst1 and modemst2 2 MiB each. modem_b is a FAT16 image: /image holds modem.mdt (8348 B) with b00-b27, mba.mbn (234152 B), qdsp6m.qdb, modemr.jsn, version.cfg (2020-06-09 build). So the remoteproc_mss firmware set (mba.mbn + modem.mdt/bNN) is on the phone's own partition and reaches the test ramdisk from ~/lab-material, never git. rmtfs reads modemst1/2, fsg, fsc: keep read-only. Still to do: a kernel image with remoteproc_mss, rmtfs memory and the qcom_q6v5_mss node enabled in the dts (research walleye-modem-way), then one test-ramdisk try.

About
: modem-calls


<a id="walleye-display-stripes-look-result"></a>
### walleye-display-stripes-look-result

Date
: 2026-11-19

Brief
: The author's look at the display procedure: the glass lights on mainline, fbcon text is visible, the stripes flashed briefly but did not hold

Question
: What did the author see on the Pixel 2's glass during the display stripes procedure?

Found
: The author's words, about 17:50 UTC 2026-11-19, relayed by the Top Coordinator, verbatim: "oh whit, i see the console output some persentage, also i saw it brifly blimp with red blue and green". Reading: (1) the glass LIGHTS on mainline, the first picture of ours on this phone; (2) fbcon text is visible on it (the console output, with a percentage, that is the kernel log on the glass); (3) the stripes showed red, blue and green (white not named) only briefly and did not hold for the 60 s the drawer held (exit 0, all ioctls 0). OPEN QUESTION: what took the framebuffer back from the drawer: fbcon repainting the console over fb0, or the drawer's own hold (item walleye-display-stripes-brief). The procedure's 'no answer' (research walleye-display-stripes-try2-no-answer) is a timing fault of the relay, not of the glass or the author: he answered at once, the Top Coordinator's relay sat queued while the keeper was blocked in its wait command and arrived after the timeout.

About
: walleye-display-s6e3fa5


<a id="walleye-display-stripes-try2-no-answer"></a>
### walleye-display-stripes-try2-no-answer

Date
: 2026-11-19

Brief
: Display stripes procedure ran for real, the drawer drew; the author's answer reached it after the timeout, not unmeasured: see walleye-display-stripes-look-result

Question
: Does the Pixel 2 show four vertical stripes (red, green, blue, white) from procedures/display-stripes-on-the-pixel-2.rs?

Found
: 2026-11-19 18:47-18:53: battery 100, image sha b70feabf, UFS-off check ok, fastboot, shell answered, 13 modules loaded, DSI connector connected, drawer drew. LOOK NOW sent to the Top Coordinator (local_12b18c70) at 18:49:30; no relayed answer by the hold plus 30 s, so 'no' was fed per the item's orders. The FAIL therefore means NO ANSWER, not that the author saw dark glass: unmeasured, not broken (measured-not-claimed). Phone back on Android (phone-state android). Log: ~/lab-material/walleye/display-stripes-1795110464.log. CORRECTION 2026-11-19: the look is NOT unmeasured. The author answered at once (about 17:50 UTC); the relay reached the keeper after its timeout because the keeper was blocked in a long wait command and a message reaches a session only at a tool round. His words and the result are in research walleye-display-stripes-look-result: the glass lights, fbcon text visible, the stripes flashed briefly.

About
: walleye-first-fastboot-boot


<a id="walleye-display-stripes-try2-author-saw"></a>
### walleye-display-stripes-try2-author-saw

Date
: 2026-11-19

Brief
: Display try 2: the author saw the console text with a percentage and a brief red, blue, green flash; no steady stripes (relayed late, after the run)

Question
: What did the author see on the glass during the display stripes try of 2026-11-19 18:49?

Found
: The author's words, relayed by the Top Coordinator after the run had ended: 'oh whit, i see the console output some persentage, also i saw it brifly blimp with red blue and green'. So the glass lights (the panel, DSI and fb0 path works) and shows the fbcon text console; the stripes appeared only briefly, not for the 60 s hold. Answer as it would have been fed: not ok - console text with a percentage and a brief flash of red, blue, green, not a steady stripe pattern. Likely cause, from the source and not measured: tools/walleye-stripes writes /dev/fb0 once then sleeps; the kernel has CONFIG_FRAMEBUFFER_CONSOLE=y and DRM_FBDEV_EMULATION=y, ignore_loglevel and dyndbg on the cmdline, and the drawer's own kmsg lines, so fbcon repaints text over the stripes as messages print. The log of this run holds no dmesg from the hold, so fbcon vs pan/unblank is NOT yet read. To measure: bring the stripes up with fbcon unbound (echo 0 > /sys/class/vtconsole/vtcon1/bind, or console loglevel 1 and no kmsg lines during the hold) and capture dmesg during the hold.

About
: walleye-first-fastboot-boot

Supersedes
: walleye-display-stripes-try2-no-answer


<a id="walleye-display-at-boot-b1-built"></a>
### walleye-display-at-boot-b1-built

Date
: 2026-11-19

Brief
: B1 built: L5 with init-display, which loads the 13 display modules itself at boot, no host script; checks pass, rebuild identical, reviewed; not tried

Question
: Can the display come up at boot with no host script?

Found
: B1 = L5's kernel, dtb, command line and modules; only /init differs (init-display = init-late plus a background subshell insmod-ing every line of /display-modules.list, each step to /dev/kmsg, failures logged with rc; a missing list is said). The self-reboot is held 600 s at boot so the glass can be looked at, then released. Gate, AVB, UFS-off tests, reset-gpio single claimant pass; rebuild identical; programmer review done (test made behavioural, missing-list and hold findings fixed). sha256 boot-b1.img 57ab1b69de78a304e0fba1b2576a1781de2b9cbc41a02c2d73b5328c67b8ebd7 in ~/Projects/walleye-build/images-display-at-boot. Kernel unchanged; fbcon takes the early log when msm loads. Not tried.

About
: walleye-display-s6e3fa5


<a id="walleye-display-stripes-brief-fbcon-repaints-the-stripes"></a>
### walleye-display-stripes-brief-fbcon-repaints-the-stripes

Date
: 2026-11-19

Brief
: The drawer's own FBIOPUT_VSCREENINFO makes fbcon repaint the console over the stripes (host, v7.3 source); the commits are not the cause; fix: KD_GRAPHICS while held

Question
: Why did the author see console output and a brief red, blue, green flash, not four held stripes, when the drawer held 60 s with every ioctl 0: fbcon repainting over fb0, a missing vtcon unbind, or the drawer's pan/commit?

Found
: Read from the v7.3 tree the image is built from; nothing tried on the phone. (1) The drawer writes the stripes into fb0 (msm fbdev, deferred damage via the drm fb helper, so the glass gets the stripes at once - the author's red-blue-green blip), then calls FBIOPUT_VSCREENINFO with activate = FB_ACTIVATE_NOW|FORCE (128). fb_set_var_from_user (fbmem.c) then calls fbcon_update_vcs; FORCE is not FB_ACTIVATE_ALL (64), so fbcon_modechanged runs, which ends in update_screen(vc): the whole visible console is drawn again cell by cell, background included, over the stripes. That is the 'console output some percentage': the stripes were wiped by the console within milliseconds of being drawn, by the drawer's own call. (2) Any later console write repaints too (scrolling is a redraw), and FBIOBLANK unblank reaches fbcon_fb_blanked -> do_unblank_screen -> fbcon_blank -> update_screen when the console was blanked; so during the 60 s hold fbcon is a second writer. (3) The pan and the commit are not at fault: every ioctl returned 0 and the blip shows a commit reaches the glass. A vtcon unbind (echo 0 > /sys/class/vtconsole/vtconN/bind, N the one named 'frame buffer device') would also stop it but detaches fbcon from every fb; the standard way is what X and Wayland compositors do: KDSETMODE KD_GRAPHICS on /dev/tty0 for the hold. In KD_GRAPHICS fbcon_modechanged, fbcon_fb_blanked and the vt's console print all return early (vc_mode != KD_TEXT), so fbcon draws nothing; entering runs do_blank_screen(1), which calls fbcon_blank with mode_switch (marks graphics; that it does not blank the panel is not proven here). KD_TEXT afterwards restores the console. The image's console= is ttyGS0 only, so where the glass's console text comes from is not known yet: the try reads /proc/consoles and the vtcon names and binds. Not known: that the glass holds the stripes once fbcon is silenced - only the attended try says.

Sources
: linux-v7-3-fbcon-fbmem

About
: walleye-display-s6e3fa5


<a id="walleye-ufs-solution-table"></a>
### walleye-ufs-solution-table

Date
: 2026-11-19

Brief
: Android's UFS path against the matched image: 7 equal, 1 carried, 7 harmless, 2 unknown (version, the pulse's effect); the erase cause stays unpublished

Question
: Step by step, how does the matched UFS image compare with Android's bring-up of H28U74301AMR after the seven gap items?

Found
: TABLE: Android's UFS bring-up of this card (SK hynix H28U74301AMR) step by step against the matched image (kernel topic/ufs-match-android 3644090c7; image sha256 461077869fb275ab8803b8bb771050d4f19724ccfd62e197dc1f3fe3a6297df5, rebuilt with the prints, identical rebuild, never booted). Read from Google's wahoo 4.4 GPL source (android-msm-wahoo-4.4-android11 @52750b8f), the live dmesg and dt, Linux v7.3 and our tree; nothing run on the phone. Marks: EQUAL / CARRIED (same effect through another route) / HARMLESS (differs, judged harmless, with the source) / UNKNOWN (the question the try answers).

1. Host reset before enable. Android: HCE 1->0 then 1. Image: mainline ufshcd_hba_execute_hce stops an active host and restarts it. EQUAL (research walleye-ufs-gap-abl-handover-read).
2. Card reset pulse, RST_n low then high 10-15 us before the host starts. Android: yes (pinctrl ufs_reset). Image: yes (pin 153 made reachable by the overlay, reset-gpios). EQUAL. UNKNOWN in effect: the one step no capture covers; four accidental unpulsed probes (z15, z16, z17, z20) read the card fine, none was ever pulsed. Pulse is short and standard on mainline UFS-boot hosts.
3. Reset pad drive/pull. Android: bias pull-down, drive 8 = HDRV 3 = the power-on value. Image: rides with the pulse; pad left at its default. HARMLESS (research walleye-ufs-gap-perf).
4. Rails. Android and image: host 1.8/2.96/1.2 V, PHY 0.88/1.2 V, l26 always on. EQUAL.
5. Clocks. Android: hardware-gated clocks. Image: plain clocks. HARMLESS (power only).
6. PHY reset 1 ms, table load, release, serdes start, PCS ready. Android: table 3.0.0 or 3.1.0 by UFS_HW_VERSION. Image: mainline's sdm845 table (what mainline uses for MSM8998; 10 lines differ from the vendor 3.1.0 table, 35 from 3.0.0), the host version read and printed at ufs_qcom_init before PHY init. UNKNOWN: which version; Android's side cannot tell (no print, no readable trace); the image's own print settles it (research walleye-ufs-version-from-source).
7. Lane 1. Android: the 3.0.0 table programs lane 0 only, 3.1.0 adds lane 1; nothing else touches lane 1; the live link reaches gear 3, 2 lanes. Image: mainline table already writes both lanes. HARMLESS: if lane 1 stays down the link still comes up and reads work; only the 2-lane step fails, a risk to speed, not to the card (research walleye-ufs-gap-lane1).
8. ICE. Android: inited after PHY, before link startup; touches no link, PHY, reset or card registers, issues no command. Image: no ICE node; mainline warns and returns. HARMLESS (research walleye-ufs-ice-verdict); an upstreamable port only if inline encryption is ever wanted (item walleye-ice-port).
9. Link-startup pre-change: timers, core clock cycles, LCC off, hardware clock gating. Android: yes. Image: yes through mainline (same registers, a fixed 150 vs scaled to the core clock rate). EQUAL / CARRIED.
10. Link-startup pre-change: RX line config on (PHY+0x130 bit 1) and the PA_VS_CONFIG_REG1 SaveConfigTime mask 0x6000. Android: yes. Image: no, and no mainline Qualcomm host that boots from UFS does either. HARMLESS (decision 2026-11-19-walleye-ufs-linkstartup-do-not-carry). The image now prints PHY+0x130 after PHY init (the value after our init, not an abl leftover) and HCS/HCE; if link startup fails with the bit set to disabled the fallback is one reviewed PHY write.
11. Card quirks. Android: only HOST_PA_SAVECONFIGTIME applies to this model (the vendor Hynix entries are prefixes that do not match). Image: SAVECONFIGTIME plus our purge guard. EQUAL in effect.
12. Sony's quirks (DELAY_BEFORE_LPM, EXTEND_SYNC_LENGTH 0x48, ONE_TX_LANE / AVAILTXDATALANES). Android: never writes or reads them on this card. Image: carries none (a host test counts zero in the tree). EQUAL (decision 2026-11-19-walleye-ufs-no-sync-length-quirk). The old z13 image carried them and was moved away from.
13. Purge. Android: never sent (live: only fDeviceInit set). Image: guard blocks it and the ufs_bsg path that sets the flag is never opened. EQUAL.
14. Link speed. Android: HS gear 3, rate B, 2 lanes each way, after a first link at gear 1 one lane. Image: mainline negotiates the same. EQUAL as far as read; shown only at the try.
15. Bus votes, PM-QoS. Android: yes. Image: no (no msm8998 interconnect provider in mainline, no vote and no error). HARMLESS: performance only; a read-only probe runs at gear 1 one lane (research walleye-ufs-gap-perf).
16. Mainline extras (clock scaling, write booster, runtime autosuspend). Image has them, Android does not. HARMLESS, standard mainline.
17. What the bootloader left. Android and image both reset the host, so the abl's host state is moot; the card was up and in use in all four accidental probes. Image adds the pulse. UNKNOWN only in the sense of item 2.
18. Commands the probe sends: host reset, RST_n pulse, link startup, NOP, fDeviceInit flag set, descriptor reads, power-mode change, SCSI scan (INQUIRY, TEST UNIT READY, READ CAPACITY). No write, unmap or purge. Android sends all of these and more.


COUNT: EQUAL 7 (items 1, 2, 4, 11, 12, 13, 14), CARRIED 1 (9), HARMLESS 7 (3, 5, 7, 8, 10, 15, 16), UNKNOWN 2 (the version, item 6; the pulse's effect on this card, items 2 and 17), 1 item is the commands list (18). The perf research drops four rows from the old gap table (bus votes, PM-QoS, gated clocks, pad drive).

WHAT NO TABLE CAN CLOSE: why Sony's yoshino (a similar Hynix card) lost its bootloader with a probe lacking quirks: the mechanism is not published (research walleye-ufs-gap-sony-mechanism-public-record); our sequence contains none of Sony's fixes because Android's own does not, and cannot send a purge on any path we can read. The Pixel 2's Hynix firmware revision is not readable without root. No EDL way back is known for walleye (research 2026-11-18-walleye-edl-way-back).

Sources
: src-google-wahoo-msm44-android11,wahoo-4-4-ufs-qcom-c,wahoo-4-4-ufs-qmp-v3,src-mainline-v73-ufs-qcom-ice,src-sony-ufs-quirks-forward-port,src-sony-bugtracker-802

About
: walleye-ufs-match-android-z


<a id="walleye-display-at-boot-b1-tried-unattended-ok-backlight-fails"></a>
### walleye-display-at-boot-b1-tried-unattended-ok-backlight-fails

Date
: 2026-11-19

Brief
: B1 tried once from fastboot, nothing flashed: shell up by itself, 13 of 13 modules said ok by the init, card0 DSI-1 connected, fb0 msmdrmfb; backlight enable fails -110; glass not looked at

Question
: Does B1 bring the display up at boot with no host script?

Found
: Unattended run of procedures/display-at-boot-on-the-pixel-2.rs (image sha 57ab1b69, UFS off, battery ok): gadget 1d6b:0104 came up, init held its self-reboot, 'walleye-display: ok' for all 13 modules, card0 and card0-DSI-1 connected, console switched to fb0 135x120. 249 display lines recorded (~/lab-material/walleye/display-at-boot-*.log). Kernel log shows dsi_err_worker status=c and dsi_cmds2buf_tx cmd dma tx failed type=0x15 data0=0x51 ret=-110, so drm_panel_enable 'failed to enable backlight: -110' (the 0x51 brightness write). The run stopped at the author's look (nobody answered); no way back was run, the init's 10-minute deadman restarted the phone and Android is back (adb device). Whether the glass lit is not known yet.

About
: walleye-display-s6e3fa5


<a id="walleye-ufs-card-revision"></a>
### walleye-ufs-card-revision

Date
: 2026-11-19

Brief
: Pixel 2 UFS card: SK hynix H28U74301AMR, firmware rev D003, six LUNs alike; vendor kernel exposes no descriptor files; risk of this revision: not known

Question
: What vendor, model and firmware revision is the Pixel 2's UFS card, and is that revision a risky one (Sony yoshino erasure)?

Found
: Read only on live Android with adb root, 2026-11-19: /sys/block/sda..sdf/device vendor 'SKhynix', model 'H28U74301AMR', rev 'D003' (all six LUNs). The vendor kernel's ufshc sysfs (/sys/devices/soc/1da4000.ufshc) holds only clkgate, rpm/spm_lvl, slowio, latency_hist: no device, string, geometry or health descriptors, no ufs_bsg touched. No writes, resets, fstrim. Raw text in ~/lab-material/walleye/ufs-card-2026-11-19/sysfs.txt (600, never git). Compared with the Sony record (XZ1 Samsung KLUCG4J1 fw 0200 probed without erase; SODP purge-flag suspicion, mechanism unpublished): this is a different maker and revision, and no public report of erasure on SK hynix D003 was found in our records, so it is NOT KNOWN to be risky and NOT KNOWN to be fine; the matched image sends no purge, which is the one mechanism suspected.

About
: walleye-ufs-match-android-z


<a id="walleye-ufs-go-note"></a>
### walleye-ufs-go-note

Date
: 2026-11-19

Brief
: Go note for the author, refreshed after the gaps: 18 steps against Android, 7 equal, 1 carried, 7 harmless, 2 unknown; erase cause unpublished, no EDL; the go is his

Question
: How close is the matched image to Android's bring-up of H28U74301AMR now, what is unknown, what could a failure cost?

Found
: NOTE FOR THE AUTHOR, refreshed 2026-11-19 after the seven gap items (plain words; the go is yours, no session lifts the hold - decision 2026-11-19-walleye-ufs-hold-second-path). The full step table is research walleye-ufs-solution-table.

WHAT THE TRY IS: boot one image (NOT-TO-BOOT-ufs-on-ufs-match.img, sha256 461077869fb2..., rebuilt with read-only prints, identical rebuild, never booted) from slot b whose kernel brings up the phone's UFS card (SK hynix H28U74301AMR, 64 GB). Nothing is written to the card by us. It prints the UFS version, the host state (HCS/HCE) and one PHY register, then reads the card's identity and partitions.

THE ANSWER FROM ANDROID, in 18 steps: 7 equal, 1 carried by mainline with the same effect, 7 differ but are judged harmless (each with its source), 2 unknown.
- Equal to Android: host reset, the card's reset pulse, the voltages, the card quirks (only SAVECONFIGTIME; our purge guard on top), Sony's three erase-related fixes absent (Android never uses them on this card), purge never sent, HS gear 3 / 2 lanes negotiated by mainline.
- Differs, harmless: clocks without hardware gating, no inline encryption (cannot touch link or card), no bus votes or PM-QoS (speed only), Android's RX-line and one timing-mask step at link start (no mainline Qualcomm host that boots from UFS does them), lane 1's table entries (a down lane 1 costs speed, not the card), mainline's extras.
- Unknown 1: the host version (3.0.0 or 3.1.0). Android cannot show it; the image prints it first thing.
- Unknown 2: the card's reset pulse on this card. Four earlier accidental probes read the card fine WITHOUT a pulse; the matched image is the first to pulse it, as Android does. Short, standard on other UFS phones, but not seen here.
So: the image matches everything that touches the card's identity, reset and link rules; it leaves out Android's speed and power tuning on purpose.

STILL NOT KNOWN AND NOT KNOWABLE FROM ANDROID: why Sony's yoshino phone (a similar Hynix card) lost its bootloader with a probe lacking quirks. Nobody has published the mechanism. Our sequence sends no write, no unmap and no purge on any path we can read, and holds none of Sony's fixes because Android's own does not. READ NOW (2026-11-19, read-only on live Android as root, nothing written; research walleye-ufs-card-revision): the card is SK hynix H28U74301AMR, firmware revision D003 on all six units. Whether D003 is a risky revision is NOT KNOWN: Sony's yoshino XZ1 that was probed without an erase carries a different maker and revision (Samsung, 0200), and no public report ties SK hynix D003 to an erase; the matched image sends no purge, the one mechanism suspected.

RISK AND COST: chance not zero, not measured. If the bootloader were erased, fastboot goes with it; no EDL way back for the Pixel 2 is known (research 2026-11-18-walleye-edl-way-back): the phone would be a brick for us and this lane would end. Lowering it: the four accidental probes read the card, nothing written, the phone still boots Android from both slots.

WHAT HAPPENS WHEN YOU SAY GO: one command (item walleye-attend-program-ufs, being made now: read-only, dry-run first) boots the image once, reads the version and the card, and takes the way back. The try itself is item walleye-try-ufs-match.

YOUR OPTIONS: (a) go on the matched image, one try, read-only; (b) wait for an EDL way back first; (c) no go.

About
: walleye-first-fastboot-boot


<a id="walleye-backlight-write-minus-110-source-read"></a>
### walleye-backlight-write-minus-110-source-read

Date
: 2026-11-19

Brief
: The 0x51 brightness write fails because it is the first DSI DMA command sent while the DPU streams; read from source, not yet proven on the phone

Question
: Why does the panel's brightness write fail with -110 on B1, and is the glass affected?

Found
: Source (v7.3) and the keeper's B1 log. (1) 'failed to enable backlight' is drm_panel_enable's backlight_enable() after panel->funcs->enable, an INFO line only: it does not stop the pipe. Our driver registers the backlight in probe (brightness 255) but writes nothing then; the first 0x51 write is this one, after prepare (reset, sleep out, TE on, 0x53=0x20, display on) succeeded with the same host and LPM. (2) -110 is dsi_cmd_dma_tx's 200 ms dma_comp timeout (DMA-done irq never came). (3) dsi_err_worker status=c = FIFO(4)|MDP_FIFO_UNDERFLOW(8): the MDP pixel path was running into the DSI FIFO when the command was sent; the worker's dsi_sw_reset then kills the pending DMA. msm_dsi_host_xfer_prepare carries the upstream TODO 'make sure dsi_cmd_mdp is idle'; DSI 6G >= 1.2 sets BLOCK_DMA_WITHIN_FRAME, so the DMA waits for the frame end, which never comes if the frame waits for a TE that does not arrive. (4) Order: pre_enable (prepare, writes ok, DPU idle), DPU encoder enable starts the first frame, then panel enable and the backlight write hits it. Hand-loaded L6 differs in order or timing (not read yet). Causes, ranked: A the write collides with the first MDP frame; B TE never arrives so the frame and the blocked DMA never end (dtbo TE/mdp_vsync pin, DPU te source); C a DPU underflow from a too-low clock or bandwidth vote. Glass: panel is sleep-out and display-on, but brightness stays at the panel's power-on level (not known; 0x51 matters), so B1's glass may be dark or dim; not known yet whether it lit. Cheapest settling by the keeper, no flash: after boot write /sys/class/backlight/*/brightness (DPU idle) - works means A, -110 again means B or C; read dmesg for dsi_err_worker repeats and DPU pp-done timeouts.

Sources
: linux-v7-3-msm-dsi-host

About
: walleye-display-at-boot


<a id="walleye-ufs-try1-card-readable"></a>
### walleye-ufs-try1-card-readable

Date
: 2026-11-19

Brief
: UFS try 1 on the matched image: the card is readable on mainline: version 3.1.0, six LUNs SKhynix H28U74301AMR D003, partition tables read, no UFS errors; the link idles at HS gear 1 on 2 lanes

Question
: What did the matched image read from the Pixel 2's UFS card, and was anything wrong?

Found
: Read from the keeper's own files (~/lab-material/walleye/ufs-20261119-210513: dmesg.txt, link.txt) by the Top Coordinator and the walleye coordinator, 2026-11-19 about 21:05 CET, one boot of boot image sha256 461077869fb2 from slot b, read only. dmesg: UFS_HW_VERSION 3.1.0 (so the 3.0.0 questions are closed); UFS_HOST_LEFT HCS 0x0000010f HCE 0x00000001 (what the bootloader left); qcom-qmp-ufs-phy: MSM8998 PHY table 3.1.0; UFS_PHY_LINECFG_DISABLE 0x00000000 (the RX line config bit is clear); inline encryption disabled as designed; scsi host0 with the well-known LUNs and six LUNs 0 to 5, each SKhynix H28U74301AMR firmware D003; the partition tables read (sda with 30 or more partitions, sdb to sdf); no UFS error lines. link.txt: gear HS_GEAR1, lanes 2, mode FAST_MODE, rate HS_RATE_B, link_state HIBERN8, dev_pm SLEEP: the link is up and works but idles at gear 1; the power-mode change to HS-G3 (Android's gear) is not seen. The phone is back on Android (adb device) after the try; nothing was written. The procedure marked FAIL only at its check 'the link is HS-G3 on two lanes', which is speed, not a fault of the card (the gap research already said so: research walleye-ufs-gap-lane1). Unknown-1 (host version) and the reset-pulse unknown are closed by this: the version is 3.1.0 and the card answered after the matched image's reset pulse.

About
: walleye-ufs-match-android-z


<a id="walleye-ufs-match-tried-version-ok-link-stays-gear1"></a>
### walleye-ufs-match-tried-version-ok-link-stays-gear1

Date
: 2026-11-19

Brief
: Matched UFS image tried once, read only: UFS_HW_VERSION 3.1.0, PHY table 3.1.0, host enabled; link stays HS_GEAR1 2 lanes HIBERN8 for 170 s, no HS-G3

Question
: Does the matched UFS image read the version, load the PHY table and reach HS-G3 on 2 lanes, probe only?

Found
: One try from slot b, nothing written, go on the item until 21:39. Kernel log: ufshcd-qcom UFS_HW_VERSION 3.1.0, HCS 0x10f HCE 1, qmp-ufs-phy MSM8998 PHY table 3.1.0, LINECFG_DISABLE 0. Check 10 failed after 170 s: gear HS_GEAR1, lanes 2, FAST_MODE, state HIBERN8, so no gear change to G3 yet; LUN listing and purge checks of the PROCEDURE not reached (it stopped at check 10). CORRECTION 2026-11-19 (from dmesg.txt of the try, ~/lab-material/walleye/ufs-20261119-210513): the KERNEL enumerated all six LUNs (sda 15584256 4096-byte blocks, 59.4 GiB, sdb to sdf) as SKhynix H28U74301AMR D003 and read their partition tables by 1.64 s (sda1 to sda22 and beyond, sdb1, sdd1 and on, sdf1 to sdf5); no UFS error line; nothing written; Android booted afterwards. See research walleye-ufs-try1-card-readable. The one try the author's go bought is spent; a second try or anything that writes needs a new go from him. Phone returned to Android (adb up). No retry, no gate edit. Log: ~/lab-material/walleye/ufs-match-try.log

About
: walleye-first-fastboot-boot


<a id="walleye-display-l7-built"></a>
### walleye-display-l7-built

Date
: 2026-11-19

Brief
: Image L7 built: L6 with the KD_GRAPHICS stripe drawer; control L6 rebuilt byte for byte, UFS-off gate and AVB pass, rebuild identical; not tried

Question
: Can the author's look run on the known-good L6 load order with the held-stripes drawer, as one command with a way back after any stop?

Found
: L7 = L6 (modules loaded by the host procedure in order) with /bin/walleye-stripes replaced by B2's drawer (aarch64 static, sha256 ee8ad01e8f62..., built twice identical; KDSETMODE KD_GRAPHICS while held, KD_TEXT after, also after a failed draw). build/build-display-l7-image.sh: 18 checks ok - L6's own sha256, the ramdisk repacked with L6's drawer equals L6's byte for byte (control; LATE_DIR out-display-late, the L4 dir fails the control), kernel/cmdline/header/size/init-late unchanged, file list unchanged, AVB footer verifies, UFS-off gate and tests pass, panel reset gpio one claimant; boot-l7.img sha256 643d1f83c6ae..., rebuilt with the second drawer build into another dir: identical (cmp). Procedure display-stripes-on-the-pixel-2.rs on lpoco-attended 0.35.1: look 1 the kernel log text, look 2 four stripes held; a real run is watched (walleye_tries::watch) so the way back (reboot -f, sysrq b, power-hold sentence) runs after any stop incl. 'nobody answered'; the hold's deadman now outlasts two 600 s answers. 117 crate tests, clippy -D warnings, fmt, lpoco-attended run --dry-run (18 steps) and check --host ok. Never booted: the keeper's unattended run for real is the open proof.

About
: walleye-display-s6e3fa5


<a id="walleye-display-l7-look1-console-seen"></a>
### walleye-display-l7-look1-console-seen

Date
: 2026-11-19

Brief
: L7 look 1: the author sees the console output on the Pixel again, on the watched procedure with the answer file

Question
: Does the author see the kernel log on the Pixel's glass during the L7 look procedure?

Found
: The author, verbatim, about 22:24 CET 2026-11-19, relayed by the Top Coordinator, who wrote 'ok' into ~/.cache/lpoco-attended/google-walleye/answer for prompt id 2717062-0 (the kernel log look): "i see the console output on pixel again". So: the glass lights again on mainline with the L7 image (L6's load order, hand-loaded by the procedure), the kernel log text is visible, and the answer file path works end to end between the Top Coordinator and the procedure. The second look, four stripes held in graphics mode, is answered the same way if he is still at the phone; its result is a separate row. Not yet known: whether the held stripes show.

About
: walleye-display-s6e3fa5


<a id="walleye-display-l7-looks-seen"></a>
### walleye-display-l7-looks-seen

Date
: 2026-11-19

Brief
: L7, both looks seen by the author: the kernel log on the glass and four held vertical stripes: the display passes on mainline

Question
: Does the author see the kernel log and the four stripes on the Pixel's glass through the L7 procedure?

Found
: The author, verbatim, relayed by the Top Coordinator, about 22:24 CET 2026-11-19: look 1 (prompt id 2717062-0): "i see the console output on pixel again"; look 2 (prompt id 2717062-1): "nice, i olso see 4 vertical color stripes !". Both answered by the Top Coordinator writing ok into ~/.cache/lpoco-attended/google-walleye/answer. So with L7 (the late-probe kernel, modules loaded by the procedure in L6's order, the held-stripes drawer in KD_GRAPHICS) the glass shows the kernel log and four vertical colour stripes that HOLD: the console repaint question (research walleye-display-stripes-brief) is answered by the KD_GRAPHICS fix. The first picture of ours on this phone. NOT yet true: the display at boot without a load order (B2 fails: pixel clock rcg warning, DSI -110, SMMU faults; research walleye-display-b2-dsi-clock-warning and item walleye-display-dts-any-order carry it). MORE OF HIS WORDS on the stripes, verbatim, relayed by the Top Coordinator: "they look perfect ! its beautiful !" - the colours and the geometry are right, no tearing or offsets noticed.

About
: walleye-display-s6e3fa5


<a id="walleye-display-b2-dsi-clock-warning"></a>
### walleye-display-b2-dsi-clock-warning

Date
: 2026-11-19

Brief
: B2's early load faults (SMMU, pclk0 rcg, DSI -110) are the bootloader splash still live at 2 s; walleye reserves no splash memory

Question
: Why B2 (display at boot) warns 'pclk0_clk_src: rcg didn't update', times out DSI commands and floods SMMU faults, when hand-loaded L5/L6 do not; and which dts dependency is missing

Found
: What the logs count (4 runs, same kernel, dtb, modules and order): msm loaded at about 2 s after boot (B, B1, B2) always gives 10 SMMU context faults at the splash buffer (iova 0x9d6f1500..0x9d771c00, cb 0, SID 0, linear scan), 4x 'pclk0_clk_src: rcg didn't update' (clk_pixel_set_rate from dsi_link_clk_set_rate_6g, run inside s6e3fa5_probe -> mipi_dsi_attach -> component bind -> first modeset), DSI DMA -110 and 'disable autorefresh failed'; msm loaded at 66 s (L6, by hand) gives none of them. So the fault is not the order of modules but the state the hardware is in at 2 s: the bootloader's display is still live.
Mainline facts (v7.3): msm8998.dtsi describes mdss/dsi/phy completely (iommus on mdss, assigned-clock-parents = phy pixel/byte PLL); OnePlus 5/5T and Fxtec Pro1 reserve the splash memory@9d400000 no-map (OnePlus also a simple-framebuffer with the mmcc clocks + MDSS_GDSC). walleye's dts reserves NOTHING at 0x9d400000, although the faulting iovas lie in it: the kernel may hand that memory out, and nothing tells the clock and SMMU code that the scan-out is in use.
Ranked hypotheses: H1 (most likely, one cause for all three signs) the bootloader's command-mode pingpong autorefresh is still scanning the splash with the SMMU stream in bypass; msm attaching its own paging domain makes every fetch fault, MDP never idles, DSI engine and pclk0 switch (the RCG update needs the running source: the bootloader's PLL is stopped by the phy reset while the rcg still sources it) fail, so DCS commands time out. By 66 s that state is gone (the bootloader's panel/PLL state is lost after the 30 s regulator late cleanup or the unused-genpd cleanup; unmeasured) so the cold start is clean. H2 the failure is only the pixel clock: the rcg is parked on the bootloader's PLL and the phy enable power-cycles it; the faults are a side show. H3 an init ordering problem (module order, phy not loaded yet): excluded by L6, which loads the same 13 modules in the same order. H4 iommu.passthrough hides a missing iommus on the dpu: excluded as the sole cause (L6 has it too and works), kept as a dts check.
Readings that tell them apart: (a) load msm at N s for N = 5, 15, 25, 35, 50 (the flip point names the cleanup that matters: 30 s = regulator_init_complete, 12 s = deferred probe timeout / sync_state, 1.3 s = genpd cleanup); (b) load at 2 s with iommu.passthrough off (faults then at attach or none?); (c) at 2 s, before loading msm, read-only: the mmcc pclk0 and byte0 RCG CFG/status, mdss registers via devmem (a keeper read) to see whether autorefresh is on; (d) the same load at 2 s with the splash region reserved (dts) and a simple-framebuffer taking the clocks.
Mainline-proper answer: the dts change that every board with a live bootloader splash carries: reserved-memory cont_splash_mem memory@9d400000 no-map (size from the vendor dts of wahoo/taimen, GPL), and where the splash must be kept alive until msm takes over, a simple-framebuffer on it with the mmcc clocks and MDSS_GDSC (the OnePlus way), so the handover is by deferred probe in any order: simpledrm/efifb is replaced by msm when it binds. No ordering list needed in init. What dts alone cannot do - a fault-free SMMU handover of an in-flight scan-out on cmd-mode autorefresh - is a driver matter (dpu: disable autorefresh and wait idle before attaching the domain, or arm-smmu keeping the boot stream mapping through reserved-memory iommu-addresses/RMR); to be settled by (a)-(d), then sent upstream as an item.

Sources
: kernel-oneplus-common-dtsi,kernel-msm8998-dtsi-mdss

About
: walleye-display-s6e3fa5

Material
: research/walleye-display-s6e3fa5/2026-11-19/


<a id="walleye-display-l7-unanswered-run-way-back-ok"></a>
### walleye-display-l7-unanswered-run-way-back-ok

Date
: 2026-11-19

Brief
: L7 run with no answer: stops at look 1 'nobody answered' after 120 s; the watcher sends the phone back; Android on slot b up ~24 s later, not the 600 s deadman

Question
: Does the L7 procedure send the phone back by its own way back when nobody answers (the path that failed on B2)?

Found
: Real run 2026-11-19 by walleye-keeper, lpoco-attended 0.37.1, --answer-limit 120, no answer file written (Top Coordinator told). Dry run 18 steps ok first. Checks 1-3 ok, phone to fastboot, L7 booted from memory (nothing flashed), gadget up, 13 modules loaded shell alive, /sys/class/drm/card0-DSI-1 connected enabled, look 1 asked at t+101 s, FAIL 'nobody answered within 120 s' at t+221 s (exit 1), prints 'the phone goes back to Android'. Phone on Android afterwards: slot _b, sys.boot_completed 1, uptime 80 s when read about 100 s after the stop, so it rebooted ~24 s after the stop, far inside the 600 s deadman. adb shows the phone, fastboot reachable. The glass was not looked at (nobody answered).

About
: walleye-display-s6e3fa5


<a id="walleye-ufs-why-gear1-ranked"></a>
### walleye-ufs-why-gear1-ranked

Date
: 2026-11-19

Brief
: Gear 1 at idle is most likely clock-scale-down (legacy path, no OPP table), not a missed G3: the link is already HS rate B, so the power-mode change was made

Question
: Why does the link idle at HS gear 1 and the change to HS-G3 is not seen: clock scaling at idle, the power-mode change not made, or the PHY table?

Found
: From try 1 files (link.txt: dev_pm=SLEEP gear=HS_GEAR1 lane=2 mode=FAST_MODE rate=HS_RATE_B state=HIBERN8; dmesg: PHY table 3.1.0, no UFS error, six LUNs read by 1.64 s) and v7.3 source (wt-k-ufsm). EXCLUDED by the files: 'power-mode change not made'. ufshcd_init_pwr_info leaves PWM G1, 1 lane, SLOWAUTO, hs_rate 0; the try shows FAST_MODE, rate B, 2 lanes, so ufshcd_config_pwr_mode ran and reached HS on both lanes; lane 1 and the PHY table (3.1.0 loaded, link up, partition tables read) are not what holds it. RANKED: (1) clock scale-down at idle, most likely: ufs-qcom sets CAP_CLK_SCALING, msm8998.dtsi has freq-table-hz (50/200 MHz core, 37.5/150 MHz unipro) and no operating-points table, so hba->use_pm_opp is false and ufs_qcom_freq_to_gear_speed returns UFS_HS_DONT_CHANGE (0); ufshcd_scale_gear then takes the legacy path and drops the gear to clk_scaling.min_gear = G1 when devfreq (polling 60 ms, down below load threshold) scales down after the boot-time partition reads; the sysfs gear is hba->pwr_info, which holds the scaled-down value; 170 s idle is long enough. (2) Gear capped below G3 by the host side: ufs_qcom_get_hs_gear returns G3 for host major <4 (3.1.0 here), so no mainline cap; a DT limit would show only if the board file sets a limit property (none seen in the match overlay): unlikely. (3) PHY table 3.1.0 against the vendor's: would show as link or read errors, not a quiet G1; unlikely, and G3 never attempted so also not proven. (4) Reading at hibern8 with dev_pm=SLEEP is only the sampling state, not a fault. Not yet known: clkscale_enable and devfreq state, power_info after a bounded read load, whether a scale-up to G3 happens under load. READ-ONLY readings for try 2: cat clkscale_enable and the devfreq node (cur_freq, available_frequencies, governor) of 1da4000.ufshc; power_info right after dd of the first MiB of sda (O_DIRECT, read only) and again after 2 s idle; a count of ufshcd power-mode / scale lines in dmesg with dyndbg on drivers/ufs/core/ufshcd.c (+p) for the try. If gear reaches 3 under load and falls back at idle: works, as Android does; if it never leaves 1 under load: look at devfreq and a missing opp (a DT operating-points-v2 table with the 150/37.5 MHz pairs mapped to gear in ufs_qcom_freq_to_gear_speed would then be the fix, an upstream-able DT change).

Sources
: src-mainline-v73-ufs-qcom-ice,src-google-wahoo-msm44-android11

About
: walleye-ufs-match-android-z


<a id="walleye-display-delay-bisect-flips-at-25s"></a>
### walleye-display-delay-bisect-flips-at-25s

Date
: 2026-11-19

Brief
: Delay bisect, one unattended run: B2's modules loaded at 5 s and 15 s show the signs; at 25, 35 and 50 s all three are zero and 13 of 13 modules ok

Question
: Between 2 s and 66 s of uptime, where do B2's three signs (SMMU faults, pclk0 rcg warning, DSI -110) stop?

Found
: Five RAM boots (B-d5..B-d50), nothing flashed, phone back on Android each time. Delay 5: SMMU faults 10, rcg 4, DSI -110 5. Delay 15: faults 10, rcg 0, -110 0. Delay 25, 35, 50: all 0. The flip is between 15 s and 25 s, so the splash handover (research walleye-display-b2-dsi-clock-warning) is over by 25 s; the SMMU faults outlast the rcg warning and -110. Table kept in ~/lab-material/walleye/display-delay-20261119-232559/table.txt. Next: narrow 15-25 s, or reserve the splash region with simple-framebuffer in the dts (decision 2026-11-19-walleye-display-early-load-splash-handover).

Sources
: walleye-display-b2-dsi-clock-warning

About
: walleye-display-s6e3fa5


<a id="walleye-display-flip-15-25-read-from-logs"></a>
### walleye-display-flip-15-25-read-from-logs

Date
: 2026-11-19

Brief
: The five delay boots show no kernel event between 12 s and 25 s: the faults are splash scanout at 0x9d6xxxxx through our new SMMU domain; the flip is the bootloader's display going idle

Question
: What happens between 15 s and 25 s that ends the SMMU faults?

Found
: From dmesg-d5/d15/d25 (~/lab-material/walleye/display-delay-20261119-232559): our kernel logs nothing between the 12.0 s sync_state() lines and the display-module load; d15 and d25 reach the same events in the same order, so no kernel event (deferred-probe timeout ~12 s, clk or regulator late init at 1.27-1.39 s, genpd) separates them: the difference is outside the kernel. The 10 faults of d15 come in one burst (15.3125-15.3135 s) right after 'dpu hardware revision' in dpu_kms_hw_init, iova 0x9d608500..0x9d68c200, level-2 translation faults, SID 0 on cd00000.iommu: reads inside the splash region (0x9d400000) by a scanout still running when msm attaches its SMMU domain. d25 binds the same dsi, same dpu init, no fault, fb0 msmdrmfb. The rcg and DSI -110 signs (d5 only) are the bootloader's DSI clocks still driven at 6 s. So two stages: DSI link clocks stop before 15 s, splash scanout before 25 s. Not in the logs: why (fastboot screen idle timeout or panel/DPU idle). Not measured: 17-23 s.

About
: walleye-display-s6e3fa5


<a id="walleye-pmic-wdt-v1-try-result"></a>
### walleye-pmic-wdt-v1-try-result

Date
: 2026-11-19

Brief
: PMIC watchdog v1 try on the Pixel 2: the reboot test passed; the bite reset the phone by itself in 20 s, but it came up in off-mode charging and Android started only after the author's power press

Question
: Does the PMIC watchdog v1 restart the Pixel 2 after a bite, and does the phone come back to Android by itself?

Found
: One real run, 2026-11-20 00:15 to 00:30 CET, procedure pmic-watchdog-v1-on-the-pixel-2 with --answer-limit 300, image A (next-based, the six v1 patches), the author at the phone, his answers written by the Top Coordinator. REBOOT TEST PASS: armed with reset type 0x07 (S2 off before, on after), a clean reboot, Android up and stayed up 180 s, S2 read OFF after it: patch 2 (stop on reboot) works. BITE PASS as a reset: 20 s after arming, unpetted, the shell went quiet and the phone restarted by itself: patch 1 (the reset type set with S2 off, read back) makes the bite a RESTART where z9, before the patch, powered the phone off. NOT as first recorded: the phone did not come back to Android by itself. The author, verbatim, about 00:31 CET: "it did restart into charging, it showed charging icon, now the screen is black", then "i pressed powerbutton, it boots android now". After the bite with the USB cable in, the bootloader boots off-mode charging and Android needs a short power press. The run's own check read the later Android. Open: item walleye-wdt-reset-boots-charger-mode.

About
: walleye-pmic-wdt-v1-image


<a id="walleye-wdt-reset-boots-charger-mode-how-it-stands"></a>
### walleye-wdt-reset-boots-charger-mode-how-it-stands

Date
: 2026-11-19

Brief
: A bite with USB in boots charger mode because the S2 reset type 7 (hard) power-cycles the PMIC and USB then counts as the power-on reason; the S2 type the firmware left (1, warm) is the one to try

Question
: Why does a PMIC-watchdog bite with USB in boot the bootloader's charger screen, and should the PON or the reset type make it warm-boot?

Found
: READ, not measured on the bite: (1) Qualcomm: the PMIC records WHY it powered on in PON_REASON1 (KPDPWR_N, CBLPWR_N cable, USB_CHG, DC_CHG, hard-reset bit) and PON_ON_REASON separates a warm reset (0x40) from a normal power-on (0x80); the vendor says WARM_RESET is for crash dumps, HARD_RESET for restarting the device. (2) Our driver writes S2 type 0x07 (hard): the PMIC then powers its rails down and up like a cold start, so with the cable in the power-on reason is the cable (USB_CHG/CBLPWR_N), not a key press or a warm reset. A bootloader that sees a charger reason and no key press shows its off-mode charging screen: that matches the author's words (charging icon, black screen, Android only after a short power press). (3) The firmware had left S2 at type 0x01 (warm), read by the driver at probe ('S2 reset control was 0x1', booted 2026-11-20 run); mainline's own constants are 0x01 warm, 0x04 shutdown, 0x07 hard. A warm type keeps the PMIC peripherals on and sets the warm-reset bit, which bootloaders of this family read as 'not a cold boot' and do not send to the charger screen (the Qualcomm LK rule, recalled, NOT read: walleye's bootloader is closed and its rule is not confirmed here). (4) Android reported boot reason [reboot] after the later power press: that is Android's reading of the second boot, and says nothing of the bite's reason. NOT KNOWN YET: the PON_REASON/POFF/ON_REASON registers right after the bite (nobody read them before the second boot: the run read them only before arming); why z9 without patch 1 powered off while the firmware type was 1 (maybe the type was never read back there); what stock Android's own watchdog bite does on this phone (stock reset type). OPTIONS: A) arm S2 with warm type 0x01 (the firmware's own): smallest change, the series already has the reset-type hook; risk: the earlier z9 power-off; B) keep hard 0x07 and accept the charger screen when USB is in (the phone does restart; user-visible only with a cable); C) a PON bit or boot-reason handover before the bite (PON_SOFT_RB_SPARE as qcom-pon.c uses for reboot modes): works only if the bootloader reads it, unproven; D) leave it to the user space: nothing. LEAN: A, tried first because it is the firmware's own value, read-only experiment first (item walleye-wdt-bite-pon-reasons-read). Does not block the series: the bite proof stands.

Sources
: qcom-pmic-pon-reset-status,qcom-pmic-boot-guide-reset-types,vendor-qpnp-power-on-c,mainline-pm8916-wdt-c,android-bootstat-reasons

About
: walleye-pmic-wdt-v1-image


<a id="walleye-display-splash-image-built"></a>
### walleye-display-splash-image-built

Date
: 2026-11-19

Brief
: Splash image B-s5 built, never booted: B-d5 plus a no-map reservation at 0x9d400000 and a simple-framebuffer (8 MDSS clocks, MDSS_GDSC) in its dtb; 17 checks ok, rebuild identical

Question
: Can the splash handover be fixed in the dts, as decision 2026-11-19-walleye-display-flip-dts-not-timing says, and built as an image to try at 5 s?

Found
: dt/msm8998-google-walleye-display-splash.dts is the source (values of mainline's OnePlus 5/5T common file and the GPL wahoo dts: 0x9d400000, 0x2400000, 1080x1920 a8r8g8b8). Today's board file does not compile in the display kernel's tree (no fuel-gauge labels), so build/build-display-splash-image.sh makes the same change on B-d5's own dtb, as L4 was made from L3: no line removed, two nodes, three /chosen properties and two symbols added. tests/host/dtb-display-splash.sh fails on B-d5's dtb and passes on the new one; the region overlaps no other reserved one. Kernel, ramdisk (init-display-delay, 5 s), header, cmdline and size are B-d5's; AVB, UFS-off gate, overlay merge, touch and panel gpio claimants pass; rebuilt identical. images-display-splash/boot-b-s5.img sha256 b7c827e9a3f55a7ee6e68752430a19bdad2de3262bc22a5cc0379cd3df80df58. Not tried: whether the faults, rcg warning and DSI -110 vanish at 5 s is the keeper's bisect.

Sources
: kernel-oneplus-common-dtsi

About
: walleye-display-s6e3fa5


<a id="walleye-display-splash-try-signs-stay"></a>
### walleye-display-splash-try-signs-stay

Date
: 2026-11-20

Brief
: B-s5 (splash reserved, simple-framebuffer) at 5 s: all three signs stay, same as B-d5: SMMU faults 10, rcg warnings 4, DSI -110 5; 13 of 13 modules ok

Question
: With the splash region reserved and a simple-framebuffer in the dtb, do the SMMU faults, the pclk0 rcg warning and the DSI -110 vanish at a 5 s load?

Found
: One unattended RAM boot of B-s5 (nothing flashed) by procedures/display-delay-bisect-on-the-pixel-2.rs with delays=5, image_prefix=b-s (device.toml put back after): sha, UFS-off and battery checks ok, 11 steps passed, phone back on Android slot b. Against B-d5 (SMMU 10, rcg 4, -110 5) and B-d25 (all 0): SMMU faults did NOT vanish (10 level-2 context faults, cb 0, iova 0x9d4e1400..0x9d56c000, inside the now-reserved 0x9d400000 region, at 6.19 s); pclk0/byte0 rcg warnings did NOT vanish (4, at 6.22-6.24 s); DSI -110 did NOT vanish (EXIT_SLEEP_MODE and Failed to initialize panel at 6.48 s, the first 0x51 backlog write -110 at 6.69 s, drm_panel_enable failed to enable backlight); fb0 msmdrmfb still registers at 8.57 s. So reserving the region and describing it as simple-framebuffer does not stop the scanout from faulting through msm's new SMMU domain nor the bootloader's DSI clocks from being re-programmed; a simple-framebuffer alone does not hand the splash over. No simple-framebuffer line in the kernel log (grep simple-fb/simplefb: none): whether it bound is not known yet. Table and dmesg kept in ~/lab-material/walleye/display-delay-b-s-20261120-011649/. Next: read whether simple-framebuffer probed (its clocks/GDSC held), then the handover in the driver (disable scanout / stop DSI clocks before msm attaches) or load after 25 s.

Sources
: walleye-display-b2-dsi-clock-warning

About
: walleye-display-s6e3fa5


<a id="walleye-display-handover-how-others-found"></a>
### walleye-display-handover-how-others-found

Date
: 2026-11-20

Brief
: The faults are msm's new SMMU domain meeting a live scan-out; no board hands over cleanly (OnePlus 5, Pixel 3 skip msm); cheapest try: reset MDSS_BCR at mdss probe

Question
: Why did the reserved splash not stop the SMMU faults at 6 s, and how do other msm platforms hand the bootloader's scan-out over?

Found
: (1) Our mmss_smmu (qcom,msm8998-smmu-v2) takes qcom_smmu_cfg_probe: the bootloader's valid SMRs are kept as BYPASS across the SMMU reset. That holds only until a device attaches a translating domain. 'preserved 0 boot mappings' in our log is the ACPI IORT RMR path and means nothing on DT. (2) msm_iommu_new does iommu_paging_domain_alloc + iommu_attach_device: the S2CR of mdss SID 0 moves to a new empty context bank, and the scan-out, still reading physical 0x9d4xxxxx, faults (SID 0x0, cb 0); first fault 5 ms after dpu_kms_hw_init. iommu-addresses direct mappings are applied by the IOMMU core to default domains only (iommu.c ~671, 3186, 3221), so msm's own domain does not get them: the walleye coordinator's lead (2) is right as far as it goes, but its mapping would not reach msm. iommu.passthrough=1 does not help either (msm allocates its own paging domain). No mainline commit found that stops the scan-out before the attach (not proof none exists). (3) B-s5's simple-framebuffer cannot have bound: no SIMPLEDRM, SYSFB_SIMPLEFB or FB_SIMPLE in arm64 defconfig or our fragments; its clocks were never held. The cmdline has clk_ignore_unused ('Not disabling unused clocks' in the log), so clk_disable_unused is not what stops the scan-out near 25 s; the earlier read (no kernel event 12-25 s) points at the bootloader side; genpd and regulator late-off timers are also ruled out for the 16-26 s window (regulators at 30 s; genpd at init, and pd is held by clk/pd state). Not known yet: what stops it. (4) Others: OnePlus 5/5T reserve cont_splash_mem and describe a simplefb but never enable mdss; Pixel 3 crosshatch disables mdss and dispcc 'so simple-framebuffer continues working'; OnePlus 6 enables mdss beside simplefb (fault-free not verified); Fxtec Pro1 reserves only. No board found loads msm over a live splash and says it is clean. The 2019 Andersson/Hugo RFC saw exactly our failure and was not merged. (5) The DSI -110 and pclk0 rcg warnings (DSI/PLL re-programmed under a live bootloader state) are what break the panel, more than the faults, which Hugo calls non-fatal. (6) msm_mdss_reset (assert, 20 ms, deassert) exists but the msm8998 mdss node has no resets property; MDSS_BCR (mmcc 0x2300) is registered and mdss-common.yaml has resets: a dts-only line would make mdss probe reset the whole MDSS block (scan-out, DSI host, pingpong) before msm attaches. Ranked hypotheses: A the bootloader's scan-out and DSI state are live and only a reset or quiesce before attach helps (try: resets = <&mmcc MDSS_BCR>); B the stop at 25 s is something outside the kernel that a read of the DPU registers at 5 s and 30 s will show; C pre-map the region in msm's domain (silences faults, leaves DSI -110: a part, not the way); D disable mdss until late like crosshatch (works, is the delay in the dts); E identity-attach msm (loses isolation, upstream-unfriendly). Material: researcher's survey, kept as this row only.

Sources
: lkml-arm-smmu-qcom-read-back-stream-mappings,lkml-arm-smmu-handoff-smr-rfc,mainline-dts-oneplus5-pixel3-splash,v73-arm-smmu-qcom-msm-iommu-source,walleye-display-splash-try-signs-stay

About
: walleye-display-s6e3fa5


<a id="walleye-pon-reasons-after-a-bite-how-to-read"></a>
### walleye-pon-reasons-after-a-bite-how-to-read

Date
: 2026-11-20

Brief
: After a bite the PON reasons can be read only where the phone first answers; a power press is a power-on that rewrites PON_REASON1, so POFF/WARM_RESET are the ones that can outlive it (not measured)

Question
: How can the PON registers be read after a PMIC watchdog bite on this phone, before anything resets them: the bootloader's charger screen has no adb, and Android's dmesg after the power press is already a second boot?

Found
: READ in this session: the driver's own constants (drivers/watchdog/pm8916_wdt.c): POFF_REASON1 is 0x0c (first generation) and 0xc5 (second generation, PM8998), PMIC_WD is its bit 2; the S2 type is the low nibble of 0x56, S2 enable is bit 7 of 0x57; the ramdisk of image A already reads those through the regmap debugfs (pon-regs). RECALLED from the downstream qpnp-power-on driver, NOT re-read: PON_REASON1 at 0x08, WARM_RESET_REASON1 at 0x0a; the offset of PON_ON_REASON on PM8998 is NOT confirmed, so the procedure reads 0x08..0x0d and 0xc0..0xc7 raw and names only 0x08, 0x0a, 0x0c and 0xc5. WHAT READS WHERE: (1) Android by itself (a warm bite may bring it back without a hand): adb gives ro.boot.bootreason and, if adb may read the kernel log, the PMIC's own reason lines; raw registers need root. (2) The bootloader by itself (fastboot lists the phone): our image booted again from memory reads the reason blocks; fastboot boot is a jump, not a PMIC reset (recalled, not measured). (3) The charger screen or an off phone: nothing answers (no adb, no fastboot), so a reading needs a hand: a power press or power+volume down; either is a power-on from off, which rewrites PON_REASON1 with the key: so for a cable-in hard bite PON_REASON1 cannot show the bite, and only the registers that outlive a power-on (POFF_REASON1 and WARM_RESET_REASON1, recalled to persist until the next power-off or warm reset, NOT measured) can. NOT KNOWN YET: which of these holds on this phone, and the PON_ON_REASON offset: the procedure saves every register raw with the path that read it (Android, our image), so the four bites decide it. DECIDED FROM THIS: the lab reads at the first place the phone answers without a hand; it asks the author only for the physical acts of the paths above, and never before it has said what it could see by itself.

Sources
: qcom-pmic-pon-reset-status,vendor-qpnp-power-on-c,mainline-pm8916-wdt-c,android-bootstat-reasons

About
: walleye-pmic-wdt-v1-image


<a id="walleye-install-stage-how-it-stands"></a>
### walleye-install-stage-how-it-stands

Date
: 2026-11-20

Brief
: Install stage: two stages (rootfs on the unused slot's system partition written from Android, kernel still from RAM; then boot flashed); ~8 build h + ~8 keeper h; no mainline UFS write needed

Question
: How far is Linux installed on the Pixel 2 and booting from its own storage, what does each step cost, what is its way back, and what must the author say yes to?

Found
: WHAT IS (measured, from the lab's own files, nothing written to the phone). UFS LUN layout read back 2026-11-19 (~/lab-material/walleye/bootchain-2026-11-19-2): sda (59.4 GiB) holds BOTH slots' abl, tz, hyp, boot (32 MiB each, sda9 boot_a, sda30 boot_b), dtbo (8 MiB), vbmeta (64 KiB), system (2.5 GiB: system_a sda22, system_b sda43), vendor (500 MiB) and userdata sda45 (53.2 GiB, shared by both slots); xbl_a/b live in the boot LUNs sdb/sdc (4 MiB); persist, misc, frp, modemst in sdd; fsg in sdf; metadata in sde. The boot-chain read-back (32 partitions, abl, xbl, tz, hyp ... ddr, cdt, sha256, twice identical, mode 600, kept off git) is the restore source for those; it does NOT include boot, dtbo, vbmeta, misc, system, vendor of either slot: they are not backed up yet (the control boot.img and dtbo.img sit in ~/Projects/walleye-build/control). Bootloader (getvar all 2026-11-17): unlocked, avb 1.0.0 user-settable key, both slots successful, no fastbootd, max-download 512 MiB; it picks dtbo entry 3 (id 0x1bc rev 3) itself and merges it onto our dtb; the lane's logs say Android runs from slot b, the brief says boot_b with slot a Android: which slot Android sits on must be read (fastboot getvar current-slot) before any write; the rule is: write the slot Android is NOT on. UFS: the matched image read the card (version 3.1.0, six LUNs, partition tables, no errors); the link idles at HS gear 1, 2 lanes; nothing has been written to the card by us. Standing decisions: Android is throw-away, the one hard line is bricking (2026-11-18-walleye-android-disposable-no-bricking: a write to one slot's boot, dtbo or vbmeta with a read-back backup and the other slot intact is the lane's call); no known way back from an erased bootloader (2026-11-18-walleye-edl-no-way-back-wait-holds); the UFS go is the author's.
HOW OTHERS INSTALL. (1) postmarketOS on Pixel A/B phones (crosshatch MR 83): one slot only is flashed; pmbootstrap flasher flash_rootfs to the system partition, or --partition userdata when system is too small, then flash_kernel (boot) and fastboot reboot. (2) The Nura/pmOS wiki for the Pixel 2 XL (taimen, same MSM8998 and UFS family): mainline boots with basic dts and USB network gives a shell; clk_ignore_unused needed; its device package was never added, so no one ships a Pixel 2/XL install; its partition map has our shape (boot_a/b, system_a/b, vendor_a/b, userdata, dtbo, vbmeta). (3) Mobian/Debian on OnePlus 6 (sdm845): fastboot flash boot, fastboot erase userdata, flash userdata (sparse, -S 100M), fastboot erase dtbo, reboot: rootfs on userdata, dtbo erased so the bootloader takes our dtb. (4) OnePlus 5 (msm8998, nearest sibling): a ramdisk mounts a loopback rootfs.img from the userdata partition root; pmaports MR 3531 carries it installed to internal storage on mainline 6.0. (5) AVB: an unlocked bootloader boots an image whose hash does not match vbmeta (orange state, a warning screen); the usual extra step on Pixels is fastboot flash --disable-verity --disable-verification vbmeta, for system/vendor verity, which our kernel does not use. Nobody has published a Pixel 2 (walleye/taimen) rootfs on its own UFS with a mainline kernel; the sibling OnePlus 5 has.
KEY FINDING. Writing the rootfs does not need mainline to write UFS. Android already writes UFS (its own proven stack). So the install splits in stages that each have a way back: STAGE 1 'rootfs on its own storage': while Android runs from slot X, dd a rootfs image onto the OTHER slot's system partition (2.5 GiB, adb root, after reading it back with sha256); boot our kernel from RAM with fastboot boot as now, UFS on, initramfs mounts that partition read-only with a tmpfs overlay: no flash, no set_active, no bootloader-visible change, no mainline UFS write; the phone returns to Android by itself (reboot). That reaches docs step rootfs-boots (root on the storage, ssh over usb-network is the proof). STAGE 2 'boots by itself': read back boot_Y, dtbo_Y, vbmeta_Y, then fastboot flash boot_Y (our image, stock dtbo), set_active Y; boot counting (retry-count) and the power key fall back to the other slot. AVB and the slot rollback are unmeasured for this phone (not known yet): the first flash of boot_Y is the cheap measurement, its way back is the read-back file and the other slot. STAGE 3 mainline UFS WRITE (ext4 rw, a persistent system) is later and the only stage with the Sony-class hazard (purge/erase/unmap): mount nodiscard, no fstrim, the purge guard, and prove after every write run that the bootloader files read back with the same sha256 as the stored set (bootchain-readback-check, twice on the same bytes).
WHERE THE ROOTFS GOES. system_<other> 2.5 GiB (the first image: fits Alpine, pmOS-style, or minimal Debian with systemd and ssh, 0.5-0.8 GiB; a phone-UI image does not, Mobian-size images need userdata). userdata 53 GiB is shared by both slots, so using it ends Android's data and Android boots to setup (disposable by decision; way back = fastboot erase userdata plus Google's public factory image): keep for stage 3. A new partition or a GPT edit is rejected: the bootloader reads the GPT, mainline would write it, no way back known. A loopback rootfs.img in userdata (OnePlus 5 way) is an option later, not now.
THE DISTRO. Postponed by the author (Debian or Nura); the earlier decision rows were not found in this base by search. Costs HERE: Debian minimal: no tooling on this lab machine today (debootstrap, mmdebstrap, qemu-user-static, pmbootstrap are not installed; mkfs.ext4, img2simg, avbtool, fastboot are), so installing them is a yes; we own the initramfs and init (lpoco-bringup generic init, usb gadget already working), so ~3 agent-h to a bootable minimal image with ssh; systemd, glibc; ~0.5 GiB; nothing proprietary in it; firmware, modem and TAS2557 data stay out of git (read from the phone into ~/lab-material, as decided). Nura (pmOS, Alpine, OpenRC, musl): pmbootstrap builds the rootfs and its own initramfs but needs a device package (deviceinfo, our kernel as a package, the dtb, boot.img rules) nobody wrote for walleye or taimen: ~6-8 agent-h and pmbootstrap (chroots, qemu) installed; it brings phone-UI images, upstream packaging and a path to contribute back. Either way the rootfs sits in its own partition and is swappable: the first image does not bind the final distro. Recommendation: Debian minimal first (fewest new moving parts to reach ssh); the author picks the final distro before a phone-UI image.
THE WAY BACK. Stage 1: nothing to undo (the Android slot untouched, reboot returns); restore system_<other> by dd of the read-back file with its sha256 checked. Stage 2: fastboot flash boot_Y from the read-back file, set_active back; retry counter and power key fall back. Not undoable: the bootloader and xbl/abl partitions (never written by us), an erase of either, a purge: no EDL way exists (research 2026-11-18-walleye-edl-way-back); those steps are in no queue.
HONEST DISTANCE. Today Linux is not installed: every boot is from RAM, nothing on the card is ours. Stage 1 = rootfs-boots: UFS-root kernel+initramfs ~4 agent-h, Debian rootfs ~3 agent-h (+tooling yes), read-back ~1 keeper-h, write ~1 keeper-h, 2-3 boot tries ~3 keeper-h: about 7-8 build hours and 5 keeper hours, 2-3 working days of the lane if the display work does not take the keeper. Stage 2 (boots by itself): +3 keeper hours, +1 day. Stage 3 (writable system, gear 3): UFS try 2 (gear, OPP table) is already queued, a write test ~4 keeper-h; ~2 more days. Not known yet: avb behaviour on flash, whether UFS at gear 1 stays stable under load (the gear try is separate), which slot Android sits on, what Android does when userdata is gone. The display does not gate rootfs-boots (ssh over usb is the proof); display-reset-image only gives the installed system a screen.

Sources
: nura-taimen-wiki,src-pmaports-crosshatch-mr83,src-pmbootstrap-install-guide,src-debian-wiki-oneplus6,src-oneplus5-mainline-jami,src-avb-readme,src-pmaports-msm8998-6-0

About
: walleye-display-s6e3fa5


<a id="walleye-install-stock-fstab-wahoo"></a>
### walleye-install-stock-fstab-wahoo

Date
: 2026-11-20

Brief
: Google's wahoo tree (android11-release): stock system is slot-selected with avb, UFS host 1da4000.ufshc, recovery.wipe wipes system/vendor/userdata then boot; supports stage 1; Elixir repartitions

Question
: What do Google's own fstab.hardware and recovery files say about the stock partitions, mounts and A/B layout, for the install stage?

Found
: Read 2026-11-20 from android.googlesource.com device/google/wahoo, branch android11-release (commit 5361539c, 2020-09-16; which Android build the phone runs is not known yet, so the match to the phone's build is not checked). Files that exist there: fstab.hardware, fstab.postinstall, init.recovery.hardware.rc, recovery.wipe, init.hardware.rc, init.insmod.sh and others; no proprietary-files lists.
fstab.hardware: (1) system mounts at / ext4 ro,barrier=1 with fs_mgr flags wait,slotselect,avb: the stock root is the SLOT-SELECTED system partition, checked by AVB, so stage 1's use of system_<other> follows the stock A/B scheme; our rootfs there needs no verity because our initramfs mounts it, not Android's fs_mgr. (2) metadata ext4 noatime,nosuid,nodev,discard,sync formattable. (3) userdata ext4 errors=panic,noatime,nosuid,nodev,barrier=1,noauto_da_alloc, latemount,wait,check,formattable, fileencryption=ice:aes-256-heh (UFS inline crypto), eraseblk=16777216, logicalblk=4096, quota, reservedsize=128M, checkpoint=block: userdata is encrypted by the UFS inline-crypto engine; our image leaves ICE out (decision 2026-11-19-walleye-ufs-match-no-ice-no-linkstartup), so old userdata is unreadable to us and needs no preserving, and the formattable flag means Android re-formats it itself. (4) misc is emmc type, no slot. (5) modem mounts at /firmware vfat ro, slotselect: the modem image is per slot, as our read of modem_b found. (6) The UFS host is soc/1da4000.ufshc, by-name under it: the controller address our dts uses. (7) zram swap 2 GiB, 8 streams. No vendor line: where Android 11 mounts vendor from is not known yet. boot, dtbo and vbmeta are not in the fstab (the bootloader reads them).
init.recovery.hardware.rc: only waits for /dev/block/platform/soc/${ro.boot.bootdevice}, symlinks it as /dev/block/bootdevice and sets sys.usb.configfs 1: nothing about slots.
recovery.wipe: Google's own recovery wipes, in order, system_a, system_b, vendor_a, vendor_b, userdata, then boot_a and boot_b last so that all partitions are wiped correctly even if interrupted: Google itself treats these slot partitions as wipeable, boot last, and the way back is Google's public factory image. This supports stage 1 writing system_<other> and stage 2 writing boot_<slot>, and gives the order to keep: never leave a slot with a new boot and no system.
ELIXIR (ProjectElixir-Devices/device_google_walleye, branch udc, 2024; relayed by the walleye coordinator, its page not read by me): its fstab.hardware and gpt-utils are its own repartitioning; the commit says walleye and taimen require repartitioning and defines product as A/B. That is not the stock layout and not our plan: the stock layout is Google's tree plus our own read-back (walleye-bootchain-readback). REPARTITIONING (a new GPT, a resized userdata or system) is a bigger step than walleye-install-stage-how-it-stands: the bootloader reads the GPT, no way back from a bad table is known, so it needs the author's word, and only then. Its proprietary-firmware.txt lists are for the later firmware step (item walleye-device-config-sources-read). Consequence: the plan is unchanged; stages 1 and 2 stand; a loopback rootfs.img in userdata stays the way to more room without a GPT edit.

Sources
: src-google-device-wahoo,src-projectelixir-device-google-walleye

About
: walleye-display-s6e3fa5


<a id="walleye-display-reset-image-b-r5-tried-signs-vanish"></a>
### walleye-display-reset-image-b-r5-tried-signs-vanish

Date
: 2026-11-20

Brief
: B-r5 (mdss resets = <&mmcc MDSS_BCR>) at 5 s: SMMU faults 0, rcg warnings 0, DSI -110 0; 13 of 13 modules ok; phone back on Android

Question
: Does resetting the MDSS block at mdss probe (B-d5 plus resets) hand the live splash over, so B-d5's three signs (faults 10, rcg 4, DSI -110 5 at 5 s) vanish?

Found
: One unattended RAM try from fastboot on slot b, nothing flashed, procedures/display-delay-bisect-on-the-pixel-2.rs with delays=5 image_prefix=b-r (device.toml put back): reached 5 s, smmu_faults 0, rcg_warnings 0, dsi_110 0, modules_ok 13, verdict clean; phone back on Android (phone-state: android). Host half passed first (tests/host/dtb-display-reset.sh). Table in ~/lab-material/walleye/display-delay-b-r-20261120-230943/table.txt. Image sha256 6dc0239e...; declared as [images.b-r5] in device.toml (the builder had not). Not measured: B-r5 at 2 s (display at boot, any order), and the glass was not looked at. Decision 2026-11-20-walleye-display-handover-reset-first stands: the reset is the handover. Next: the dts for any load order (walleye-display-dts-any-order) can carry the same resets property; the author's look at B2 is walleye-display-look-b2.

About
: walleye-display-s6e3fa5


<a id="walleye-alpine-rootfs-rootless-look-around"></a>
### walleye-alpine-rootfs-rootless-look-around

Date
: 2026-11-20

Brief
: Alpine 3.24 aarch64 rootfs builds rootless (apk.static --usermode --no-scripts, 56 pkgs, 24 MiB); gaps: no pd-mapper package, no aarch64 Rust target for lpoco-health

Question
: Can plain Alpine minimal be built on the lab machine without installing anything, and are all the packages the item names available?

Found
: apk-tools-static 3.0.9 (x86_64, from the Alpine mirror, kept under AGENT_BUILD) installs alpine-base, openssh, agetty, qrtr, rmtfs(+openrc), tqftpserv, e2fsprogs into a directory as the lab user with --usermode --initdb --no-scripts: 56 packages, 22.5 MiB, no root, no qemu. mke2fs -d (host) can make the ext4 image from that directory. Missing: pd-mapper is in no Alpine 3.24 repo (main, community; edge testing also has none) - it is postmarketOS's, build from source (aarch64-linux-gnu-gcc exists, link static); lpoco-health is ours and the host has only the x86_64 Rust std, so an aarch64 build needs a rust-std target installed (a root pacman command - for the author's hands, not done). Scripts skipped without qemu: OpenRC runlevel links, inittab getty lines, the usb gadget unit are written by the build as files.

About
: walleye-display-s6e3fa5


<a id="walleye-install-slot-readback-done-twice-same-bytes"></a>
### walleye-install-slot-readback-done-twice-same-bytes

Date
: 2026-11-20

Brief
: Both slots' boot, dtbo, vbmeta, misc, system, vendor read back over adb root twice: checked at measured sizes, identical sha256; slot b active

Question
: Can the way back of the install (both slots' partitions) be read to files, reproducibly?

Found
: Read 11 partitions (~6.3 GiB) twice via bootchain-readback.sh with LIST=slot-parts.list (reader now honours LIST), ~12 min each, to ~/lab-material/walleye/slot-readback-2026-11-20-1 and -2 (mode 600/700, outside git). slot-readback-check.sh DIR DIR2 passes: measured sizes, sha256 match, both reads the same bytes. Current slot (adb getprop ro.boot.slot_suffix) _b; fastboot getvar not read, to avoid a reboot of a healthy phone. Nothing written to the phone; adbd left as root (resets on reboot).

About
: walleye-display-s6e3fa5


<a id="walleye-alpine-rootfs-v1-built"></a>
### walleye-alpine-rootfs-v1-built

Date
: 2026-11-20

Brief
: Alpine 3.24 aarch64 rootfs v1 built rootless, reproducible, reviewed: 1 GiB sparse ext4, 57 packages, 43 checks ok, sha256 89f543eb; no ssh key yet, no pd-mapper, no lpoco-health

Question
: Does tools/walleye-rootfs build the item's v1 image (login on tty0 and ttyGS0, sshd, usb gadget net, qrtr/rmtfs/tqftpserv installed not started, no phone files, no UI) twice with the same sha256?

Found
: tools/walleye-rootfs --build now: apk.static 3.0.9 --usermode --no-scripts, Alpine keys from alpine-keys, the skipped scripts' work written by the tool (busybox and busybox-extras applet links, OpenRC links from rootfs/runlevels, inittab, the usb-gadget unit = init-z14's gadget with ECM 172.16.43.1 + udhcpd lease .2, root empty password on consoles), a tar under fakeroot, mke2fs -d tarball. Two builds, same sha256 89f543ebd4642c135af3ddcba25f37e1372ef505bb351afd598373fb83b45b54 (a directory source was not reproducible: mke2fs copies ctime). 1 GiB sparse, e2fsck clean, no file under lib/firmware, vendor, modem, no UI package. Programmer review fixed: sshd needs usb-gadget not net (conf.d/sshd), swclock+seedrng in boot, gadget unit checks usb0 and supervises udhcpd, openrc default is ::once, the image is checked before it gets its name and .sha256, an existing .sha256 is compared. NOT fixed (open, in order): ssh key required/validated; apk keys and apk.static pinned by hash, one fetch for both builds; apk db modes/owners (bbsuid is 0111, not 4111) applied; dangling-link and executable checks; started-by-nothing scan of conf.d/inittab; all four 172.16.43.1 places checked against device.toml; host-tool preflight; check logic moved into lib.rs as pure functions; getty on ttyGS0 respawns until the gadget binds. Never booted: the services' start is read from OpenRC's dependency output by the reviewer, not run on aarch64. Found: Alpine's busybox has no udhcpd (busybox-extras added); no ssh key on the lab machine: item walleye-install-rootfs-lab-key. Image ~/Projects/walleye-build/images-rootfs/walleye-alpine.ext4 (+ .sha256, packages.txt). Packages: agetty-2.42.3-r1 agetty-openrc-0.63.2-r0 alpine-baselayout-3.7.2-r1 alpine-baselayout-data-3.7.2-r1 alpine-base-3.24.4-r0 alpine-conf-3.22.0-r0 alpine-keys-2.6-r0 alpine-release-3.24.4-r0 apk-tools-3.0.9-r0 bridge-1.5-r5 busybox-1.37.0-r31 busybox-binsh-1.37.0-r31 busybox-extras-1.37.0-r31 busybox-mdev-openrc-1.37.0-r31 busybox-openrc-1.37.0-r31 busybox-suid-1.37.0-r31 ca-certificates-bundle-20261020-r0 e2fsprogs-1.47.4-r0 e2fsprogs-libs-1.47.4-r0 eudev-libs-3.2.14-r6 ifupdown-ng-0.13.0-r0 libapk-3.0.9-r0 libblkid-2.42.3-r1 libcap2-2.78-r0 libcom_err-1.47.4-r0 libcrypto3-3.5.9-r1 libeconf-0.8.3-r0 libedit-20260508.3.1-r1 libncursesw-6.6_p20260516-r0 libssl3-3.5.9-r1 libuuid-2.42.3-r1 mdev-conf-4.10-r0 musl-1.2.6-r3 musl-utils-1.2.6-r3 ncurses-terminfo-base-6.6_p20260516-r0 openrc-0.63.2-r0 openrc-user-0.63.2-r0 openssh-10.3_p1-r2 openssh-client-common-10.3_p1-r2 openssh-client-default-10.3_p1-r2 openssh-keygen-10.3_p1-r2 openssh-server-10.3_p1-r2 openssh-server-common-10.3_p1-r2 openssh-server-common-openrc-10.3_p1-r2 openssh-sftp-server-10.3_p1-r2 qrtr-1.2-r1 qrtr-libs-1.2-r1 rmtfs-1.3-r0 rmtfs-openrc-1.3-r0 scanelf-1.3.9-r1 skalibs-libs-2.15.0.0-r0 ssl_client-1.37.0-r31 tqftpserv-1.1.1-r0 tqftpserv-openrc-1.1.1-r0 utmps-libs-0.1.3.3-r0 zlib-1.4-r0 zstd-libs-1.5.7-r2 

About
: walleye-display-s6e3fa5


<a id="walleye-install-current-slot-read-b-both"></a>
### walleye-install-current-slot-read-b-both

Date
: 2026-11-20

Brief
: Android runs from slot b (adb ro.boot.slot_suffix _b = fastboot current-slot b); the other slot is a, the one stage 1 writes system_a of

Question
: Which slot does Android run from, and which is the other: adb getprop ro.boot.slot_suffix and fastboot getvar current-slot, equal?

Found
: adb getprop ro.boot.slot_suffix read _b; at a fastboot visit (adb reboot bootloader, lpoco lab fastboot getvar current-slot, reboot now) current-slot read b. The two readings are equal: Android runs from slot b, the other slot is a (stage 1 writes system_a). Nothing written; phone back on Android, slot_suffix _b after the reboot. The slot-readback directories ~/lab-material/walleye/slot-readback-2026-11-20-{1,2} each hold both slots' images named by slot (boot_a/boot_b, system_a/system_b ...), so names match slots. The lane logs (slot b) were right; the Top Coordinator's brief (boot_b, Android slot a) is the one that disagreed.

About
: walleye-display-s6e3fa5


<a id="walleye-alpine-rootfs-v1-hardened"></a>
### walleye-alpine-rootfs-v1-hardened

Date
: 2026-11-20

Brief
: Alpine v1 hardened: pinned apk.static and keys, apk dir/file modes, link/exec/start/address checks; image sha256 57cf5fd1; rootfs-boots needs ssh from the lab, not lpoco-health

Question
: Does the hardened tools/walleye-rootfs rebuild the v1 image twice with one sha256, and does step rootfs-boots need lpoco-health on the phone?

Found
: tools/walleye-rootfs, hardened (all in Rust, argenv). Image built twice, one new sha256 57cf5fd1425787eaa3399484d449e544057cac862308881069581b232fc89939 (v1 first build was 89f543eb; the change is the apk directory modes now applied), declared in device.toml [images.alpine-rootfs] at images-rootfs/walleye-alpine-v1.ext4; 54+ checks ok.
(1) rootfs/pins names apk-tools-static 3.0.9-r0 and alpine-keys 2.6-r0 with their sha256; the build downloads those exact versions once, hashes before unpacking, reuses a cached download only if its hash matches; no APKINDEX trust. (2) apk's installed db applied through fakeroot: files from `a:`, directories from `M:` (the review caught that real apk writes directory modes as M:, e.g. var/empty 555, tmp 1777, root 700); 241 paths; bin/bbsuid 4111 asserted by name from debugfs stat. (3) dangling-symlink check (399 links followed through linked dirs; run-time dirs proc sys run dev tmp allowed) and execute-bit check over bin, sbin, init.d. (4) inittab programs, conf.d needs and init.d command= of the 16 runlevel services must be in the image; start() bodies are NOT read (not known yet). (5) the 172.16.43.x places: usb-gadget and sshd 10-lab.conf must carry device.toml's address, udhcpd.conf its /24; comments are not read; device.toml shell_address = addresses[0]. (6) host-tool preflight names every missing tool. (7) the logic is pure functions in lib.rs (21 tests). (8) inittab must have a respawn getty on tty0 and ttyGS0, so ttyGS0 is retried until the gadget binds (read from the inittab; the retry rate of busybox init when /dev/ttyGS0 is absent is not measured yet).
OPEN QUESTION answered: step rootfs-boots (done_when: a distribution's root boots to its init and ssh answers; proof rootfs-ssh, a host-check) needs no lpoco-health on the phone: the lab runs it over ssh from the host. The phone's own suite is the next step health-suite-runs (proof suite-filed) and waits for item walleye-install-rootfs-health-binary.
The empty root password on tty0 and ttyGS0 is the test layer's, like the earlier test images; ttyGS0 is reachable by anyone with the USB cable. sshd takes a key only and none is in the image yet (waits for the author's yes). Not claimed: the image was never booted. Reproducibility: package versions float with the mirror (names only in rootfs/packages), so the same pins rebuilt later may give another sha; the host tools were mke2fs 1.47.4, fakeroot 1.37.2.

About
: walleye-display-s6e3fa5


<a id="walleye-ufs-root-image-built"></a>
### walleye-ufs-root-image-built

Date
: 2026-11-20

Brief
: UFS-root image built: matched UFS kernel code and dtb, overlayfs built in, our own initramfs; checks pass, rebuild identical, gate refuses it by design

Question
: Can a boot image mount the Alpine system_a read-only with a tmpfs overlay, on what exists, proven without the phone?

Found
: Image sha256 35b60fdaf0764e97e0b6de60cddc9a955a14928ba3577f7f110206387f966474 (~/Projects/walleye-build/NOT-TO-BOOT-ufs-on-images-ufs-root, 32 MiB, AVB footer verifies, header and dtb the matched image's, command line plus walleye.root=system_a, built twice identical). Kernel tree 3644090c7f6d with CONFIG_OVERLAY_FS=y (defconfig =m). tests/host/ufs-root-init.sh (QEMU, loop-made GPT disk, writable disk, sha256 compared after): root is an overlay; card partition ro, norecovery, kernel refuses writes (blockdev --setro); petter outside /run holds /dev/watchdog, survives a tmpfs on /run, the phone resets after the hold; refusals for no partition, running slot, foreign name, no name, dangling /sbin/init. Review (programmer) found: petter under /run (OpenRC remounts it), a test that could not fail (read-only QEMU disk), no kernel-side ro, a symlinked /sbin/init checked in the initramfs, unchecked numeric settings: all fixed. Open: the guard on androidboot.slot_suffix fails open when the bootloader gives none on fastboot boot (read-only mount only); only the real card shows PARTNAME and probe time: the boot try.

About
: walleye-display-s6e3fa5


<a id="walleye-ufs-try-2-built-not-booted"></a>
### walleye-ufs-try-2-built-not-booted

Date
: 2026-11-21

Brief
: UFS try 2 built as one command on lpoco-attended 0.41.0; host-side proofs pass; the UFS-on boot waits for the author's go

Question
: Is UFS try 2 one launch away, tested everywhere but the phone?

Found
: procedures/ufs-matched-image-on-the-pixel-2.rs (23 steps, 51 lines) on lpoco-attended-v0.41.0; walleye-tries: 152 unit tests incl. stand-in phone walkthroughs of the load, GPT and slot steps; clippy -D warnings, fmt clean; --dry-run passes all 23 steps; lpoco-attended check --host ok (devlab, lpoco-lab 0.41.0). NOT run on the phone, NOT booted. Author's go text: 'One command, about 5 minutes: boots the matched UFS-on image once from memory; reads the card (six disks, partition tables); reads sda read-only for at most 4 GiB or 60 s while the link gear and clock are noted; sda's partition table hashed before and after; NOTHING is written to the card; glass stays dark; the phone returns to Android by itself and visits fastboot once more to read the slot flags; if not on Android after 4 minutes, hold power ~15 s. Go covers only the image sha256 the go item names.' Keeper's run of the parts that do not boot UFS-on (dry run, gates, way back from a fake stop) is still to do.

About
: walleye-ufs-match-android-z


<a id="walleye-install-rehearsal-run-passed"></a>
### walleye-install-rehearsal-run-passed

Date
: 2026-11-21

Brief
: The install stage 1 rehearsal ran for real, unattended: 14 of 14 steps pass, slots agree (b running, a target), target equals its backup, nothing written

Question
: Does every step of the install write except the dd work on the real phone, and does the toybox dd proof hold?

Found
: 2026-11-21, procedures/rehearse-install-rootfs-on-the-pixel-2.rs on lpoco-attended 0.41.0, dry run (14 steps) first, then real: battery, backup whole, image is the declared one (sha256 57ea7152...) all pass; one fastboot visit read current-slot, adb root; image staged and its copy hashed; fastboot and adb name the same slot; the target partition read now equals its stored backup (about 5 min of the run); the dd probe file read back equal; staged copy and probe file removed; phone ends on Android slot b (adb ro.boot.slot_suffix _b), /data/local/tmp empty. No partition written. The real write (item walleye-install-write-rootfs) is now one command for the Top Coordinator to bring: procedures/install-rootfs-on-the-pixel-2.rs.

About
: walleye-display-s6e3fa5


<a id="walleye-install-stage2-android-verdict"></a>
### walleye-install-stage2-android-verdict

Date
: 2026-11-22

Brief
: Stage 2 vs Android OTA: flash boot_other plus set_active equals the OTA's own steps in kind, BUT set_active IS a GPT write (attributes, type GUIDs, UFS boot LUN): named difference, coordinator's call

Question
: Does flashing our boot into the slot Android is not on and set_active with boot counting do anything Android's own OTA does not?

Found
: VERDICT: no step of ours is outside what Android's OTA does, with ONE named fact the standing rule must see: fastboot set_active (and the OTA's setActiveBootSlot) is a write to the GPT. (1) OTA: update_engine writes boot_<other> (and the rest of that slot), the HAL then calls setSlotAsUnbootable/setActiveBootSlot; the Qualcomm HAL (hardware/qcom/bootctrl, boot_control.cpp) sets attribute bits in the GPT entries of every A/B partition on every LUN, recomputes the GPT CRCs, and on UFS switches the boot LUN (xbl_a/xbl_b) through gpt_utils_set_xbl_boot_partition; markBootSuccessful sets the successful bit of the running slot, called by Android after a boot completes (update_verifier then the HAL). (2) Fastboot set_active (CAF ABL, CmdSetActive and SwitchPtnSlots, the stand-in for walleye's proprietary ABL): boot_<x> gets active+priority+retry count 7, successful and unbootable cleared; the other slot loses active and priority; SwitchPtnSlots swaps the partition TYPE GUIDS of every _a/_b pair; on UFS it sets the boot LUN; UpdatePartitionAttributes rewrites both GPT headers and entries with CRCs. At boot FindBootableSlot decrements the retry count of an unconfirmed slot and marks it unbootable at zero, then the other slot boots: that is the fall back, and it writes the GPT every boot of a try. (3) So our one command (flash boot_<other>, set_active other) does exactly the OTA's two moves; the way back (set_active <android>) is the same call; the fall back is the bootloader's own. Named difference: the GPT write is done by the bootloader's code, not ours, but it is a GPT write, and the lane's rule says GPT never: the verdict goes to the coordinator, not a go. AVB (item 2): not read from the phone's ABL (proprietary); known from the lane's readings: unlocked, orange state allowed, our boot image carries the AVB footer and passes the lane's AVB check; whether stock vbmeta flags must be disabled is NOT KNOWN yet: read-only check: fastboot getvar slot-successful/unbootable/retry-count for both slots before and after a RAM boot (a RAM boot must change none), and getvar all twice identical. NOT READ: walleye's real ABL (Google build), its HAL build (Lineage wahoo uses qcom-caf bootctrl; stock used a Qualcomm bootctrl of the same family): behaviour measured, not source, is the proof: the ONE cheap check is the slot flags read before and after.

Sources
: src-aosp-qcom-bootctrl,src-caf-abl-partitiontableupdate,src-aosp-ab-bootloader-updating

About
: walleye-display-s6e3fa5


<a id="walleye-rootfs-boots-rehearsal-run-passed"></a>
### walleye-rootfs-boots-rehearsal-run-passed

Date
: 2026-11-22

Brief
: The root boot rehearsal ran for real, unattended: 14 of 14 steps pass; card (6 disks, system_a) and bootchain and slot flags equal before/after; nothing booted or written

Question
: Does every step of the read-only UFS-root boot except the boot itself pass on the real phone?

Found
: procedures/rehearse-rootfs-boots-on-the-pixel-2.rs, 2026-11-22, phone on Android slot b, image names root system_a (sha 35b60fda). Battery, image, stored set and key, adb slot b = fastboot slot, guard, flags read, card GPTs of 6 disks and system_a hash identical before and after, boot chain equals stored set, flags as before. Run takes ~15 min (two hashes of system_a over adb): a first run under a 580 s timeout was killed at step 12 by the keeper, not a failure of the phone. A fresh worktree needs build/images linked to ~/Projects/walleye-build (device.toml says so; git-ignored) or check 2 stops with no file. Phone ended on Android, fastboot not needed.

About
: walleye-display-s6e3fa5


<a id="walleye-install-stage3-android-ufs-comparison-verdict"></a>
### walleye-install-stage3-android-ufs-comparison-verdict

Date
: 2026-11-22

Brief
: VERDICT stage 3: with nodiscard, no fstrim, no mkfs, ufs_bsg unopened and the purge guard, our kernel sends the card no command class Android's did not; named differences are power/speed only

Question
: Does our kernel's write path to the UFS card (SK hynix H28U74301AMR D003) do anything Android's UFS path on this phone does not: UNMAP, purge, erase, quirks, write booster, power?

Found
: VERDICT: our kernel does nothing Android's did not, in command classes. Named differences are power and speed, none a command to the card. Read-only study of Google's wahoo 4.4 (android-msm-wahoo-4.4-android11 @52750b8f, GPL, clean room: facts only) against our v7.3 tree (3644090c7); nothing run on the phone.

(1) COMMAND CLASSES on a plain ext4 rw mount, write and unmount, our options (ro->rw of ONE partition, nodiscard, no fstrim, no mkfs/resize):
- WRITE(10)/READ(10) with FUA and flush: sd layer in both, same; Android's ext4/f2fs on userdata sends them all day.
- SYNCHRONIZE CACHE: from ext4 journal commits (preflush) and sd shutdown; both kernels, same.
- UNMAP: only from the filesystem (mount option discard, fstrim, mkfs, resize). Ours: none of them, the mount is nodiscard (ext4 default is off) and the procedure never runs mkfs or fstrim. Android DID send UNMAP (live counters: one UNMAP in normal operation, research walleye-ufs-android-way), we send none: fewer, not more. WRITE SAME (which could carry UNMAP, used by blkdev zeroout) is switched off by sdev->no_write_same=1 in BOTH ufshcd.c versions.
- PURGE: Android never sets fPurgeEnable (live: flags set fDeviceInit only). Ours: the only setters are the ufs_bsg RPMB purge path and the raw query path; our init never opens ufs_bsg, and both are behind ufshcd_purge_refused (UFS_DEVICE_QUIRK_NO_PURGE on this model, ufshcd.c:3465..3506 and 7692, ufs-qcom.c:1315). Equal in effect, stricter in guard.
- START STOP UNIT: runtime autosuspend of the LUN and system suspend/shutdown; Android sets sdev->autosuspend_delay and runs the same START_STOP to the device WLUN (ufshcd_set_dev_pwr_mode); mainline adds rpm_autosuspend = 1 (cap UFSHCD_CAP_RPM_AUTOSUSPEND). Same command, same card state (SLEEP/ACTIVE), different timing. HARMLESS.
- Background operations: both kernels enable auto-BKOPS only through the UFSHCD_CAP_AUTO_BKOPS_SUSPEND path (bBackgroundOpsEn attribute): same.
- Write booster: our host caps carry WB_EN and WB_WITH_CLK_SCALING, Android's 4.4 has no write-booster code. But ufshcd_wb_probe (ufshcd.c:8551) probes it only for wSpecVersion >= 0x310 or 0x220 or the SUPPORT_EXTENDED_FEATURES quirk; this card is UFS 2.1 (hba->ufs_version 0x210, device spec 0x0210) and has no such quirk (our tables: SAVECONFIGTIME for any Hynix, plus the model entry), so WB is disabled and no WB flag or attribute is ever written. EQUAL by the card's version.
- ERASE / secure erase / DISCARD with secure bit: not in either path; sd only issues it on a filesystem request. None.

(2) QUIRKS and the Sony mechanism: as each kernel applies them, this card gets HOST_PA_SAVECONFIGTIME on both (mainline's core table matches every Hynix; Android's matching entry), and ours adds the NO_PURGE guard. Sony's three quirks (DELAY_BEFORE_LPM, EXTEND_SYNC_LENGTH 0x48, one TX lane) are in neither (decision 2026-11-19-walleye-ufs-no-sync-length-quirk). Sony's mechanism is NOT PUBLISHED (research walleye-ufs-gap-sony-mechanism-public-record): the SODP view (bug 802) ties a loss to fPurgeEnable being set, with the sync-length setting a guess. A Sony-class lockup, as published, needs a purge request; our configuration cannot send one by any path read here (no ufs_bsg open, guard on the query builder, nodiscard, no fstrim, no erase path), and a plain write has no way to set it. Open honestly: the Pixel 2's card firmware D003 may react to something unlisted; Android's own year of writes on the same card with the same link settings is the evidence this is not the case here.

(3) LINK and power: Android reaches HS-G3 2 lanes rate B; mainline negotiates the same as far as read (the read-only try shows it). Android 4.4 also scales gear (ufshcd_scale_gear, ufshcd.c:9651 of the vendor tree) and clocks and has hibern8 and clock gating; ours adds no extra command, only different thresholds (no OPP table in msm8998.dtsi, no bus votes). Whether gear scaling under load behaves is exactly what item walleye-ufs-try-2 measures (power_info and devfreq under a bounded O_DIRECT read). Not known yet: nothing about writes, only speed.

(4) THE ONE TESTED COMMAND (walleye-install-rw-write-test, builder to write, keeper to run): ONE partition (system_a or system_b, the slot Android is not on, named by walleye.root and refused if it is the running slot), blockdev --setrw only that node, mount -t ext4 -o rw,nodiscard,noatime, a bounded write (a few hundred MB through dd conv=fsync and sync), umount, sync, fsck.ext4 -fn clean; the bootchain read-back (bootchain-readback.sh) before and after, bootchain-readback-check.sh must find every sha256 equal; the GPT digests before and after (read by Android and by us). Way back: the partition is rewritten from its verified backup (the install stage 1 dd and read-back); the bootloader files and GPT are never written so they need no way back; if the checks fail the phone is left charging in Android and the Top Coordinator is told. Never: erase, purge, discard, fstrim, mkfs, the GPT, xbl, abl or any bootloader partition.

(5) VERDICT: our kernel does nothing Android's did not, for this step. Named differences (none a storage command): runtime-autosuspend timing, gear-scaling thresholds, no bus votes, ICE absent, PHY table of the sdm845 family; Android sends UNMAP, we do not. NOT KNOWN YET: the Lineage fork's UFS code (the running 4.4.302; Google's stock branch was read, as in the earlier android-way research), the card's own firmware reaction to any command, and discard capability of the LUN as the SCSI layer sees it (not in the saved sysfs). None of these is a command we would send. Stop rule held: no bootloader partition, GPT, erase or purge is needed by the step.

Sources
: wahoo-4-4-ufshcd-c,wahoo-4-4-ufs-qcom-c,src-google-wahoo-msm44-android11,src-mainline-v73-ufshcd,src-sony-bugtracker-802,src-sony-ufs-quirks-forward-port

About
: walleye-display-s6e3fa5


<a id="walleye-rootfs-boots-run-1-slot-suffix-missing"></a>
### walleye-rootfs-boots-run-1-slot-suffix-missing

Date
: 2026-11-22

Brief
: Root boot run 1: UFS-on image booted, usb-network and ssh login ok (checks 13-15); stopped at check 16: bootloader gave the init no androidboot.slot_suffix, guard failed open

Question
: Does the UFS-root image boot from RAM and mount the other slot's system read-only (docs step rootfs-boots)?

Found
: Run 2026-11-22 ~20:00: checks 1-15 passed (1d6b:0104 on bus, ssh as root, kernel 7.3.0-00013-g3644090c7f6d-dirty, network and services up). Check 16 failed: the init saw no androidboot.slot_suffix on the fastboot-from-RAM boot, so its slot guard failed open and the run stopped by itself. Nothing written to the card by design. Phone back on Android slot b by itself. Not rerun, per the item. The image cannot learn the slot from the cmdline; the procedure or init needs another slot witness (e.g. pass androidboot.slot_suffix=_b in the boot cmdline from fastboot, since adb and fastboot agree on the slot).

Sources
: null

About
: walleye-display-s6e3fa5


<a id="walleye-ramroot-b-a5-unattended-run-1"></a>
### walleye-ramroot-b-a5-unattended-run-1

Date
: 2026-11-22

Brief
: B-a5 booted from RAM unattended: checks 1-15 pass (tmpfs root, 13 of 13 display modules at 5 s, three signs zero, fbcon, getty, sshd); stopped at the author's look

Question
: Does the Alpine-in-RAM image B-a5 boot UFS-off and show every readable sign of a login on the glass, before the author looks?

Found
: Run 2026-11-22 by lpoco-attended run ... --until FIRST_PROMPT: battery, sha256, UFS-off, key ok; fastboot boot from memory, usb gadget 1d6b:0104, ssh login as root; kernel 7.3.0-00007-g7430c717a94c-dirty; / is tmpfs, init said handing over to /sbin/init at 6.6 s; modules loaded at 5 s, SMMU faults 0, rcg warnings 0, DSI -110 0, 13 of 13 ok; getty on tty0 and ttyGS0, sshd up; fbcon 135x120 in the kernel log; no purge/oops/panic; deadman held for the look. Phone back on Android (adb device). Not yet known: whether the author sees walleye login: on the glass. Note for fresh worktrees: build/images is git-ignored, link it to ~/Projects/walleye-build.

About
: walleye-display-s6e3fa5


<a id="walleye-ramroot-b-a5-the-look-no-login-prompt"></a>
### walleye-ramroot-b-a5-the-look-no-login-prompt

Date
: 2026-11-22

Brief
: The author's look at B-a5: kernel log and init text on the glass, last lines 'starting sshd', 'starting local', blinking cursor; no 'walleye login:' prompt

Question
: Does Alpine's login prompt show on the Pixel's glass after B-a5 boots from RAM?

Found
: Run 2026-11-22 (log ~/lab-material/walleye/alpine-look-1795374782.log): checks 1-15 passed (ssh, tmpfs root, 13/13 modules, fbcon, no purge/oops), deadman held, the author saw the display up with boot text ending in 'starting sshd', 'starting local' and a blinking cursor, no getty login prompt on tty0. Phone back on Android slot b, nothing flashed. Open: the tty0 getty either is not started by OpenRC's default runlevel on the glass, or its prompt is printed before the later init lines and scrolled; ssh works, so the userland is up. Next: read /etc/inittab and the getty line in the image, and the getty's tty on the ssh side of the next run; not rerun without that fix.

About
: walleye-display-s6e3fa5


<a id="walleye-ramroot-b-a5-getty-tty1-rebuilt"></a>
### walleye-ramroot-b-a5-getty-tty1-rebuilt

Date
: 2026-11-22

Brief
: Rootfs v3 (getty on tty1) and B-a5 rebuilt, reproducible; host proofs pass; the screen check awaits the keeper's run

Question
: Can the lab measure the login prompt on the glass before the author looks, and is the image with tty1 built reproducibly?

Found
: Rootfs v3 sha256 886ef625690b22b1b26a3875753a02aa118e206dbf639dead3c624cfb8bbdfe2 (built twice identical, all checks ok incl. getty on tty1 and ttyGS0); B-a5 rebuilt twice identical sha256 3cb5adb8dfc9c0176e096a0318c113c53a07e00493e1d4b47697f8f5cf68e235 (old image kept as boot-b-a5-tty0.img, 575bbe43...), ramdisk checks all pass, QEMU init proof (x86 stand-in) pass, 212+22+11 unit tests, clippy -D warnings, fmt clean, procedure dry run 22 steps. NOT measured: whether tty1 puts the prompt on the glass - that is the keeper's unattended run's check 15 (needs the phone).

About
: walleye-display-s6e3fa5


<a id="walleye-rootfs-boots-rehearsal-slot-cmdline-run-passed"></a>
### walleye-rootfs-boots-rehearsal-slot-cmdline-run-passed

Date
: 2026-11-22

Brief
: The root boot rehearsal with the slot on the command line ran for real, unattended: 15 of 15 steps pass; run image made, card/bootchain/slot flags equal before/after; nothing booted or written

Question
: Does the rehearsal with the new steps (slot read from adb and fastboot, run image made with androidboot.slot_suffix) pass for real on the phone?

Found
: Image sha256 c3373d71...6c7ba9 (declared at the worktree's main 7fd9b58). Android on slot b; adb and fastboot agree; run image made and checked equal to the declared one in every byte but the command line; 6 disks and system_a hashed equal before and after; boot chain equals stored set; both slots' flags as before. Phone left on Android. Note: a fresh worktree needs the ignored link build/images -> ~/Projects/walleye-build.

About
: walleye-display-s6e3fa5


<a id="walleye-ramroot-b-a5-getty-tty1-prompt-is-mid-screen"></a>
### walleye-ramroot-b-a5-getty-tty1-prompt-is-mid-screen

Date
: 2026-11-22

Brief
: B-a5 run 204417: check 15 passes by substring, but 'walleye login:' sits at screen row 84 with init output after it; the screen ends at 'Starting local', no prompt at the foot

Question
: Is the Alpine login prompt on the glass of the Pixel 2 where the author can use it?

Found
: Keeper's unattended run 2026-11-22 20:44-20:50 of procedures/alpine-login-on-the-glass-on-the-pixel-2.rs on B-a5 3cb5adb8: checks 1-16 pass, so the lab says the prompt is on the screen (/dev/vcs of tty1, 120 rows). But screen.txt (~/lab-material/walleye/alpine-login-20261122-204417) shows 'walleye login:' at row 84 on the same line as the start of ' * Binding the usb gadget ...', after which sshd and local lines print and the rest is blank: the getty wrote its prompt early, init output followed it, and the cursor sits below. That equals the author's look (last lines starting sshd, starting local, blinking cursor). So check 15 is too weak: it should require the prompt on the last non-blank row (the cursor row), not anywhere in the text. This refines item walleye-display-alpine-getty-experiments (the getty is not silent: its prompt is overwritten in order, not missing). Phone back on Android slot b after the run (adb device), nothing written. Worktree note: build/images must link to ~/Projects/walleye-build itself, not its images/ folder.

About
: walleye-display-s6e3fa5


<a id="walleye-rootfs-boots-run-2-init-did-not-hand-over"></a>
### walleye-rootfs-boots-run-2-init-did-not-hand-over

Date
: 2026-11-22

Brief
: Root boot run 2 (slot on cmdline): booted, ssh login ok (checks 13-16); stopped at check 17: init did not hand over to the root's /sbin/init

Question
: Does the UFS-on image with the slot on its command line mount system_a read-only under the overlay and hand over?

Found
: Run 2 on 2026-11-22 (image c3373d71, run image d594dcbe): pre-checks 1-12 pass, boot, usb-network, ssh login as root on kernel 7.3.0-00013-g3644090c7f6d-dirty pass; check 17 failed: the init did not hand over to the root's /sbin/init. The slot fix is in (slot seen by init is the next thing to read). The run stopped by itself and was not rerun; the post-run checks (GPT, boot chain, slot flags equal to before) did not run, so not known yet. Phone is back on Android (adb device). Log: ~/Projects/linux-phone-oco/rootfs-boots-run-2.out. Next: read the init's console/log on the image to see why the switch_root did not happen; coordinator decides.

About
: walleye-display-s6e3fa5

Material
: research/walleye-display-s6e3fa5/2026-11-22/


<a id="walleye-rootfs-boots-run-3-handover-happened-unlogged"></a>
### walleye-rootfs-boots-run-3-handover-happened-unlogged

Date
: 2026-11-23

Brief
: Root boot run 3 stopped at check 17 again, but the evidence shows the hand-over DID happen: its 'handing over' line is lost because say() writes /dev/kmsg after /dev was moved

Question
: Why did check 17 fail again (init did not hand over) on image c3373d71, with the slot on the command line?

Found
: Run 3 (2026-11-23 05:44-06:00, PR 740's evidence read ran): checks 1-16 pass; the init logged start (slot _b seen = adb's) and 'root is /dev/sda22 (PARTNAME=system_a)', mounted it ext4 ro norecovery at /lower. Evidence after the stop: PID 1 is /sbin/init, / is the overlay (lower=/lower, upper tmpfs), /lower is the card ro, /dev /proc /sys moved into the new root, the new root's dirs listed - so switch_root ran. The missing line: build/initramfs-root/init line 94 say 'handing over' comes AFTER mount --move /dev /newroot/dev (line 91); say() writes to /dev/kmsg, which no longer exists in the initramfs's /dev, so the kernel log never gets it and rootfs_boot.rs:320 (handed_over from that line) fails. Cause is in the init's order, not in the hand-over. Fix: say 'handing over' BEFORE the mount --moves (before line 89), rebuild the image (new sha256, new go), or have the check read PID 1 / the overlay root instead. After the stop: GPT of 6 disks, system_a, boot chain and both slots' flags equal before/after (measured); phone on Android b, adb answers. Nothing flashed.

About
: walleye-display-s6e3fa5


<a id="walleye-display-any-order-b-r2-b-rp2-clean"></a>
### walleye-display-any-order-b-r2-b-rp2-clean

Date
: 2026-11-23

Brief
: B-r2 and B-rp2 (mdss reset from the kernel's own dts form) at 2 s, unattended: smmu_faults, rcg_warnings, dsi_110 all 0, 13 of 13 modules ok; phone back on Android

Question
: Does the display come up clean when its modules load at 2 s, in B-r5's order (B-r2) and with the panel before msm (B-rp2), on the dtb with the upstream-form mdss reset?

Found
: Delay bisect, delays=2, image_prefix b-r then b-rp, nothing flashed, phone back on Android slot b each time. Tables in ~/lab-material/walleye/display-delay-b-r-20261123-060903 and display-delay-b-rp-20261123-061013: 2 s reached 2 s, smmu_faults 0, rcg_warnings 0, dsi_110 0, modules_ok 13, clean. dtb test tests/host/dtb-display-reset.sh passes. Remaining for the step display-any-order: modules autoloaded by modalias with no ordering list, three cold boots, the author's look (item walleye-display-look-b2). The builder's note that the dtb also differs from B-r5 (drv2624 node, dsi pinctrl label) did not change the result.

About
: walleye-display-s6e3fa5


<a id="walleye-ramroot-b-a5-v4-prompt-respawned-kernel-noise-follows"></a>
### walleye-ramroot-b-a5-v4-prompt-respawned-kernel-noise-follows

Date
: 2026-11-23

Brief
: B-a5 on rootfs v4: the respawn works (a second 'walleye login:' at screen row 96) but kernel sync_state() lines at 21.7 s print after it; check 15 fails, as it should

Question
: With rootfs v4's local.d respawn of the tty1 getty, is 'walleye login:' the last non-blank row of the glass text?

Found
: Unattended run alpine-login-20261123-061501 (image b-a5 ad91dcd7): checks 1-14 pass; check 15 fails: screen.txt row 84 holds the first prompt (mid-screen, 'Binding the usb gadget' after it), row 96 the respawned prompt, then 4 lines '[ 21.73] gcc-msm8998 100000.clock-controller: sync_state() pending due to ...' (kernel printk at the console loglevel, the 30 s deferred-probe sync_state timeout) below it. So init output no longer follows the prompt; the kernel log does. Not yet tried: the live kill-and-respawn experiment, and lowering the console loglevel (dmesg -n 3, or loglevel= on the command line, a kernel-side header word) in 50-glass-prompt.start before the pkill; sync_state is dev_info (level 6). Phone sent back to Android slot b; nothing flashed.

About
: walleye-display-s6e3fa5


<a id="walleye-rootfs-boots-run-4-check-17-wants-noload-mounts-say-norecovery"></a>
### walleye-rootfs-boots-run-4-check-17-wants-noload-mounts-say-norecovery

Date
: 2026-11-23

Brief
: Root boot run 4: booted, ssh by the lab key, checks 1-16 pass; check 17 failed on a checker bug: /proc/mounts shows the noload option as norecovery (ext4 alias); the mount itself is right

Question
: Does the stage 1 boot (image c3373d71) pass with check 17 reading PID 1 and the overlay?

Found
: Run rootfs-boots-20261123-062054 (PR 749 main): the phone booted, the lab key logged in as root, checks 1-16 pass. Check 17 failed: '/lower is not mounted with noload: /dev/sda22 /lower ext4 ro,relatime,norecovery 0 0'. The card is mounted ro, norecovery (the kernel's /proc/mounts name for noload), under overlay on /: the mount is what the check wants; the check string is wrong (tools/walleye-tries/src/rootfs_boot.rs:380 needs ro and noload; its stand-in MOUNTS line at :1184 uses 'noload', not what the kernel prints). Fix for a builder: accept norecovery (or noload), add the kernel's real line to the stand-in test. After the stop: partition tables and root partition, boot chain, both slots' flags measured equal to before; phone on Android slot b. Nothing flashed or written; no second run without the coordinator.

About
: walleye-display-s6e3fa5


<a id="walleye-ufs-root-display-image-u-d5-built"></a>
### walleye-ufs-root-display-image-u-d5-built

Date
: 2026-11-23

Brief
: U-d5 built: one kernel with UFS on and the display, 13 modules at 5 s, the root read-only under a tmpfs overlay; 42 checks, built twice identical (sha a4558827); never booted

Question
: Can the matched UFS kernel and B-r5's display reset and modules be one image that shows the Alpine root's login on the glass and ssh at once, built and checked on the host?

Found
: Yes, on the host. Kernel = topic/ufs-match-android (3644090c7) + the MDSS reset + the panel driver (local branch wip/walleye/ufs-root-display of ~/Projects/walleye-build/linux-v7.3, ac7eefecb); DRM, DRM_MSM and the panel are 13 modules built for that release, fbcon and the DPU/DSI parts built in; dtb = the display board dtb (reset in the kernel's own dts form, the lab levers) with the matched image's UFS overlay merged: the two dtbs differ in exactly the matched image's 10-line UFS delta, and no /soc@0 child of the matched dtb is lost. Initramfs init = the proven root init plus the display block (delay 5 s, then each module line, ok or FAILED rc=N logged) and 'handing over' said before the moves; its QEMU proof runs every case of the root init's proof on it with a fake display. Image sha256 a45588272b11fed90d7d13e9ed0c3a00d1c2208b9758d01ed968587978582747 at ~/Projects/walleye-build/NOT-TO-BOOT-ufs-on-images-ufs-root-display, 32 MiB as the matched image, AVB verifies, rebuilt identical across runs and under another locale, the UFS-off gate refuses it by design. Not known yet: how the SMMU behaves with UFS on and the display reset together, and the first boot (needs system_a written with rootfs v4 and the author's go naming this sha256).

About
: walleye-display-s6e3fa5


<a id="walleye-ramroot-b-a5-v5-console-loglevel-built"></a>
### walleye-ramroot-b-a5-v5-console-loglevel-built

Date
: 2026-11-23

Brief
: Rootfs v5 (dmesg -n 3 before the getty respawn) and B-a5 83b9c4c6 rebuilt, each identical twice; the keeper's run is what shows check 15 pass

Question
: Can the late kernel sync_state() info lines be kept from printing below the respawned login prompt without touching the kernel or the header?

Found
: Yes by construction, not yet measured on the phone: /etc/local.d/50-glass-prompt.start runs dmesg -n 3 (console shows warnings and worse; the kernel log keeps everything) before the pkill that makes init respawn the tty1 getty. walleye-rootfs checks the line is there and comes before the pkill (a pattern with the loglevel after, absent, or 7 fails) and that dmesg is in the image. Rootfs v5 sha256 e893dbe1eb9f1208c00230514bda6da36a75ea459b67ac241d3df813e5a50bd3; B-a5 83b9c4c644ffb8de03f5b5f1d6eaf8c6fa72ea7121699d0cab1cf2a53034f981 (the old ad91dcd7 was overwritten in images-display-ramroot by the tool's own output: rebuild it from rootfs v4 if it is wanted as history). Not known yet: whether any warning-level line still prints below the prompt (the item walleye-display-alpine-getty-experiments fallback is loglevel= on the command line).

About
: walleye-display-s6e3fa5


<a id="walleye-rootfs-boots-run-5-passed"></a>
### walleye-rootfs-boots-run-5-passed

Date
: 2026-11-23

Brief
: Root boot run 5 (image c3373d71): all 26 steps passed - booted, ssh by the lab key, PID 1 and overlay hand-over proved, root read-only, GPT/boot chain/slot flags equal, phone on Android b

Question
: Does the UFS-root image boot from RAM, hand over to the read-only Alpine root and log in over ssh, with nothing written?

Found
: Rerun 5 on the checker fixed in PRs 749 and 756: the procedure reported all 26 steps passed. Init mounted /dev/sda22 (system_a) with slot suffix _b; checks 14-19 passed; the card's partition tables, root partition, boot chain and both slots' flags read equal after the forced reboot; phone back on Android slot b. Run log in the keeper's AGENT_BUILD rootfs-run5.log.

About
: walleye-display-s6e3fa5


<a id="walleye-install-flash-boot-procedure-built"></a>
### walleye-install-flash-boot-procedure-built

Date
: 2026-11-23

Brief
: Stage 2 as one command and its rehearsal are built and stand-in tested; the stage 1 init refuses the slot it is booted from, so the command's init gate stops a flash today

Question
: Can stage 2 (flash boot_<other>, set_active, observe, set_active back) be one tested command under the verdict's four conditions, without touching the phone?

Found
: Built: procedures/install-boot-on-the-pixel-2.rs and its rehearsal on tools/walleye-tries/src/flash_boot.rs, keys in device.toml [procedures.install-boot-on-the-pixel-2]. In code: the slot read by adb and fastboot (equal); the flash target boot_<other> built from it and flash_allow (never boot_<Android's>, never another name; argv tests); the image's walleye.root must be system_<the flashed slot> (checked before the flash); the go and the image sha256 asked again at the flash; the boot partition read now equals its backup; the flash read back whole (sha256) with no other boot/dtbo/vbmeta partition changed; set_active only after the read-back, only of that slot, only while fastboot's current slot is still Android's; the intent file written first so the watching parent runs the way back; the flags after the switch checked against the bootloader's own (current slot, new slot not successful or unbootable, retry 1-7, nothing else); the GPT of every disk read whole before and after, the checker passing only slot bits (byte 6 of the attributes of A/B entries), pairwise A/B type-GUID swaps in both the primary and the backup copy, and recomputed CRCs (seen failing on a rename, a resize, a one-sided GUID change, a stale CRC, an MBR change, a non-A/B slot bit); the way back reads current-slot first and writes set_active only if it is not Android's, never reboots into the flashed slot after a failed switch back; the boot chain as stored. 244 tests, clippy, fmt, lpoco-attended check; reviewed by the programmer subagent, its findings fixed. TWO FACTS THE HOST SHOWS: (1) the stage 1 root init (and the display one) refuses the slot it is booted from ('the slot Android runs from'), and a boot from the flashed slot's own boot partition gets androidboot.slot_suffix = that slot, so the init gate of the command FAILS on the declared ufs-root image today (checked on the real image); the gate passes only an init that does not refuse and declares 'walleye-init: mounts-the-booted-slot': stage 2 needs that init (item walleye-install-stage2-init-booted-slot). (2) NOT KNOWN YET: whether our kernel can restart into the bootloader for the way back (to_bootloader = reboot bootloader needs a reboot-mode in the pm8998 pon node); when it cannot the run ends with the one hand step and its exact command (hold power and volume-down, then fastboot set_active <Android's slot> && fastboot reboot). Also not known: whether set_active to the slot already active is a no-change write (the rehearsal does not try it).

About
: walleye-display-s6e3fa5


<a id="walleye-ramroot-b-a5-v5-run-prompt-last-row-marker-on-it"></a>
### walleye-ramroot-b-a5-v5-run-prompt-last-row-marker-on-it

Date
: 2026-11-23

Brief
: B-a5 v5 run: the prompt IS the last real row (walleye login: under 'Starting local'), check 15 fails on its own ---end marker printed on the padded last row

Question
: Does B-a5 on rootfs v5 (dmesg -n 3 before the getty respawn) end the glass text in 'walleye login:'?

Found
: Run 2026-11-23 07:28 (image 83b9c4c6, RAM boot from Android b, nothing flashed): checks 1-14 passed; check 15 FAILED, but the screen shown in its own failure text ends ' * Starting local [ ok ] / Welcome to Alpine Linux 3.24 / Kernel 7.3.0 on aarch64 (/dev/tty1) / walleye login:' - no kernel line after the prompt, so v5 works. Cause is the checker: /dev/vcs has no trailing newline, so SCREEN_COMMAND's 'echo ---end' lands at the end of the padded last row, not at a line start; sections() keeps it as a screen row and the last non-blank row is spaces+'---end'. Fix is one 'echo' before '---end' in SCREEN_COMMAND (branch fix by the programmer subagent). Phone sent back to Android (adb device, slot b), nothing written. Not known yet: check 15 passing end to end, checks 16-22 and the author's look. Note: the image is read from build/images (symlink to ~/Projects/walleye-build) in a fresh worktree.

About
: walleye-display-s6e3fa5


<a id="walleye-ramroot-b-a5-v5-run-2-check-15-passes"></a>
### walleye-ramroot-b-a5-v5-run-2-check-15-passes

Date
: 2026-11-23

Brief
: B-a5 83b9c4c6 unattended: checks 1-17 pass, the prompt is the last row of the glass text; it stops at the author's look (ask 18); phone back on Android

Question
: With the end-marker fix, does B-a5 on rootfs v5 pass check 15 and the rest before the look?

Found
: Run 2026-11-23 07:45: steps and checks 1-17 passed (13 of 13 modules, three signs zero, fbcon, getty tty1, check 15 'walleye login:' last non-blank row, kernel log clean, deadman held); ask 18 unanswered after 300 s as designed; phone sent back, Android adb device, slot b, nothing flashed. Two traps met: rust-script served a cached build of the procedure until run with --force (the fixed marker only took effect then); a fresh worktree needs build/images symlinked to ~/Projects/walleye-build. Not known yet: what the author sees on the glass (item walleye-display-look-b2 and the look for this image).

About
: walleye-display-s6e3fa5


<a id="walleye-pon-reboot-mode-already-in-the-board-dtb"></a>
### walleye-pon-reboot-mode-already-in-the-board-dtb

Date
: 2026-11-23

Brief
: The board dtb already holds mode-bootloader = <2> in the pm8998 pon node (mainline's pm8998.dtsi); no dts change is needed, only a test that shows it

Question
: Does our dtb let the kernel ask the bootloader for itself (reboot-mode in the pon node)?

Found
: Mainline v7.3 pm8998.dtsi gives pon@800 (qcom,pm8998-pon) mode-bootloader = <0x2> and mode-recovery = <0x1>; the U-d5 image's dtb has both; CONFIG_POWER_RESET_QCOM_PON=y selects REBOOT_MODE. Older dtbs fail the new test dtb-pon-reboot-mode.sh. Whether the register value reaches the bootloader is NOT shown: the keeper's try, item walleye-reboot-bootloader-from-linux-try.

About
: walleye-display-s6e3fa5


<a id="walleye-install-stage2-rehearsal-stops-at-check-2-no-boot-image"></a>
### walleye-install-stage2-rehearsal-stops-at-check-2-no-boot-image

Date
: 2026-11-23

Brief
: Stage 2 rehearsal, real run: stops at check 2 - the declared image [images.ufs-root] has no boot.img beside it; item walleye-install-stage2-boot-image (build) is still open; the phone was not touched

Question
: Can the stage 2 rehearsal (procedures/rehearse-install-boot-on-the-pixel-2.rs, no go needed) run today, as the first ready item walleye-install-flash-boot asks?

Found
: Dry run passes 17 of 17. Real run: check 1 (battery) passes, check 2 fails: build/images must link to ~/Projects/walleye-build (made in the keeper's worktree), and then the AVB footer check wants NOT-TO-BOOT-ufs-on-images-ufs-root/boot.img, which does not exist (the folder holds only the .img, NOT-TO-BOOT.txt, SHA256SUMS). The stage 2 command takes [images.ufs-root] and the rebuild with the new init (walleye.booted-slot) is item walleye-install-stage2-boot-image, open, build lane, rank 3. Nothing written, phone on Android slot b, fastboot reachable, no go used. Not known yet: checks 3-17 (not reached). Note: the item walleye-install-flash-boot lists blocked_by only rootfs-boots-try and the procedure, so it shows ready while its real predecessor is the image item; the blocker is missing from it.

About
: walleye-display-s6e3fa5


<a id="walleye-ufs-try-2-stopped-at-step-16-gear-g3-under-load"></a>
### walleye-ufs-try-2-stopped-at-step-16-gear-g3-under-load

Date
: 2026-11-23

Brief
: UFS try 2: card readable, UFS_HW_VERSION 3.1.0, 6 disks, GPT hashed; gear HS-G1 idle, HS-G3 2 lanes 200 MHz under load; the sample step timed out at 10 s, run stopped, Android back

Question
: With the matched UFS-on image: which gear does the link reach, before, under load and 2 s after?

Found
: Read only, nothing written. Probe: UFS_HW_VERSION 3.1.0, MSM8998 PHY table 3.1.0. Link at probe HS_GEAR1 2 lanes rate B, HIBERN8. 6 disks (sda-sdf), sda 45 partitions, GPT sha256 2de02f2b...57cb. Before load: HS_GEAR1 2 lanes, clock 50 MHz. Under load (8 samples): HS_GEAR3 2 lanes rate B FAST_MODE, clock 200 MHz. Run stopped at step 16: the sample command (cat /tmp/load.done plus sysfs loop) was not answered within 10 s, so the 2 s-after read, GPT hash-equal and no-purge checks (17-19) did not run; the way back ran, phone on Android (phone-state.sh adb device). GPT unchanged is therefore not yet proven by this run. Not known yet: gear 2 s after load; next step is a longer timeout on the sample step (procedure tweak) and a second run, which needs the coordinator. Log: build ufs-try2.log.

About
: walleye-first-fastboot-boot


<a id="walleye-ufs-try-2-run-1-gpt-equal-result"></a>
### walleye-ufs-try-2-run-1-gpt-equal-result

Date
: 2026-11-23

Brief
: UFS try 2 run 1: EQUAL - sda's GPT hash is 2de02f2b...57cb before (the run) and after (Android), the boot chain reads back the same bytes

Question
: Is the card's GPT unchanged after UFS try 2 run 1, which stopped at step 16 before its own hash-equal check?

Found
: EQUAL. From Android (adb root, read only, nothing written, battery 4376 mV): sha256 of sda's GPT read as rootfs_boot::gpt_command reads it (dd 6 blocks at the start and 5 at the end of /dev/block/sda, 4096 B) = 2de02f2bb790342885ebb3d70683d3db6d0cf70ead73a4b3cf738ca9b4cd57cb; the run's hash was 2de02f2b...57cb. tests/host/bootchain-readback.sh read 32 partitions to ~/lab-material/walleye/bootchain-2026-11-23-gpt-equal; bootchain-readback-check.sh against bootchain-2026-11-19-2: pass, same bytes. Active slot b (ro.boot.slot_suffix); nothing sent that could change the flags (no fastboot, no set_active). Not read this time: the slot flags by getvar (phone stays on Android). So the run harmed nothing the checks can see.

About
: walleye-first-fastboot-boot


<a id="walleye-ufs-try-2-sample-silent-cause"></a>
### walleye-ufs-try-2-sample-silent-cause

Date
: 2026-11-23

Brief
: UFS try 2 sample silent 10 s: one shell carried the load state and the sysfs gear read; the log cannot say which stalled, the step now records each read's time

Question
: Why was the sample command (cat /tmp/load.done plus the power_info and devfreq loop) not answered in 10 s in run 1?

Found
: From run 1's log and saved files: the shell is telnet on the gadget, one command at a time; 8 gear reads answered under load (so the shell was not starved), the 9th, sent together with the read of /tmp/load.done, was silent for over 10 s as the 4 GB read ended (step started 08:11, failed 15 s later). Most likely cause: a sysfs power_info read goes through the UFS host's runtime power management and waits on the link as the load ends; not proven, the log has no timings per read. Fix: the read's state is asked on its own shell with no sysfs; a gear read has gear_wait=30 s (device.toml); an unanswered read is written to gear-load.txt as not known yet and sampling goes on on a fresh shell; every sample carries its time, so run 2 shows whether the stall meets the load's end. Stand-in tests use run 1's printed text, incl. a hung read.

About
: walleye-display-s6e3fa5


<a id="walleye-rootfs-boots-run-6-passed-bootloader-not-reached"></a>
### walleye-rootfs-boots-run-6-passed-bootloader-not-reached

Date
: 2026-11-23

Brief
: Stage 1 rerun 6 (c3373d71): all 26 steps pass, but the bootloader way back was NOT reached: fastboot listed no phone within 60 s after 'reboot bootloader'; forced way back ran, all measures equal

Question
: Does 'reboot bootloader' over ssh from the booted UFS-root image bring the phone to fastboot, so the way back needs no forced reboot?

Found
: No. ssh answered, 'reboot bootloader' was sent, but fastboot listed no phone within 60 s (bootloader-way-back.txt: 'bootloader not reached'); the forced reboot then returned the phone to Android slot b. Booted: init mounted /dev/sda22 (system_a) read-only (ro, norecovery) under the overlay with suffix _b; kernel log clean; 6 disks and system_a hashes, boot chain and slot flags equal before and after. The pon mode-bootloader = <2> is in the dtb (research walleye-pon-reboot-mode-already-in-the-board-dtb), yet the reboot did not reach the bootloader - cause not known yet. Phone left on Android b, fastboot reachable.

About
: walleye-display-s6e3fa5

Material
: research/walleye-display-s6e3fa5/2026-11-23/


<a id="walleye-pd-mapper-static-from-source"></a>
### walleye-pd-mapper-static-from-source

Date
: 2026-11-23

Brief
: pd-mapper builds static for aarch64 from pinned upstream sources (pd-mapper, qrtr, xz) with aarch64-linux-gnu-gcc: 796 KB, reproducible here, BSD-3 and 0BSD

Question
: How does pd-mapper get into the Alpine image, when no Alpine repo has it?

Found
: linux-msm/pd-mapper at 5ecd2fe (BSD-3-Clause) needs libqrtr (linux-msm/qrtr 29e36ae, BSD-3-Clause) and liblzma (xz 5.8.2, 0BSD). All three pinned by archive sha256 in rootfs/pins, compiled by walleye-rootfs with the host's cross gcc and static glibc, stripped: 795656 bytes, binary sha256 9b5331e2...b268 and image sha256 22b4fed2...a73c identical across separate runs. Installed at usr/sbin/pd-mapper, linked into no runlevel; the image check proves a static aarch64 ELF. Limits (programmer review): the toolchain and glibc (LGPL-2.1 relink duty) are the host's and unpinned, so identical here, not proven elsewhere; a github by-commit archive may change gzip bytes and break a pin; a musl build would match the image but needs a musl cross compiler. Not run: needs the remoteproc firmware.

About
: walleye-display-s6e3fa5


<a id="walleye-reboot-reason-bootloader-read-finding"></a>
### walleye-reboot-reason-bootloader-read-finding

Date
: 2026-11-23

Brief
: 'reboot bootloader' never reached the kernel: busybox reboot drops the argument, so no reboot reason was written. The PMIC byte our dtb writes equals Android's; IMEM word and warm reset are unknown

Question
: Why did 'reboot bootloader' over ssh not reach fastboot on our kernel (rerun 6), and what must our kernel write?

Found
: (1) Android (wahoo msm-poweroff.c, msm_restart_prepare): for cmd 'bootloader' it writes PMIC PON 0x800+0x8F bits7:1 = 2 (qpnp_pon_set_restart_reason, PM8998 is gen2: byte 0x04) AND the IMEM word 0x77665500 at 0x146bf000+0x65c (dtsi restart_reason@65c), and any non-empty cmd gives a WARM reset (qpnp_pon_system_pwr_off WARM_RESET) then deasserts PS_HOLD. Which of the two the bootloader reads is NOT KNOWN YET (ABL is closed). (2) Our kernel: restart is PSCI SYSTEM_RESET (cold unless reboot=warm; psci.c), no msm-poweroff, no pshold node; mainline qcom-pon.c with pm8998-pon shift 1 writes the same PMIC byte (mode-bootloader <2> => 2<<1) from a reboot notifier that runs before the restart handler, but ONLY if the kernel receives the string 'bootloader'. (3) The cause found: the image is Alpine with busybox init; busybox 'reboot' ignores its arguments and signals init with SIGTERM, init calls reboot(RB_AUTOBOOT): LINUX_REBOOT_CMD_RESTART with no command. reboot-mode then finds no command and writes nothing, so the PMIC byte was never written in rerun 6 - the dtb and config were never tested by that run. (4) The kept log has one line only (bootloader-way-back.txt); no kernel line from the reboot was kept (the phone has no console on that path): the claim rests on the busybox source, not on a print. (5) Smallest change: send the command string through reboot(2) LINUX_REBOOT_CMD_RESTART2 'bootloader' (a small static tool in the rootfs, no dts change); this exercises the PMIC byte alone. If the bootloader still does not stop: add the IMEM word with a syscon-reboot-mode node (offset 0x65c, mode-bootloader 0x77665500, IMEM 0x146bf000 mapped as syscon) and/or reboot=warm so PSCI uses SYSTEM_RESET2/warm. (6) NOT KNOWN YET: whether PMIC byte alone suffices; whether a cold PSCI reset keeps the PMIC byte (Android used warm); whether IMEM is writable from EL1 under this firmware.

Sources
: src-wahoo-msm-poweroff,src-wahoo-qpnp-power-on,src-wahoo-msm8998-dtsi,src-mainline-qcom-pon,src-mainline-reboot-mode,src-busybox-halt-init

About
: walleye-bootimage


<a id="walleye-ufs-try-2-run-2-stopped-at-step-16-shell-silent-under-load"></a>
### walleye-ufs-try-2-run-2-stopped-at-step-16-shell-silent-under-load

Date
: 2026-11-23

Brief
: UFS try 2 run 2: 3.1.0, PHY table ok, GPT hash 2de02f2b...57cb, HS-G3 2 lanes 200 MHz under load for 8 samples, then the shell stopped answering at step 16; Android back

Question
: With the sample step fixed (PR 778), does the matched UFS image hold HS-G3 under a bounded read and finish the sample step?

Found
: Checks 1-15 pass. UFS_HW_VERSION 3.1.0, PHY table 3.1.0, 6 disks, sda 45 partitions, GPT hash before 2de02f2bb790342885ebb3d70683d3db6d0cf70ead73a4b3cf738ca9b4cd57cb; idle HS-G1 clock 50 MHz, under load HS_GEAR3 2 lanes 200 MHz (8 samples). Then 'cat /tmp/load.done' was not answered within 10 s at step 16 (15 s after step 16 began): the stop moved from the gear reads (run 1) to the shell itself, so the shell/USB gadget goes silent while the 4 GiB read runs, which points at the load starving the gadget or the init, not at a gear fault. The run stopped, the way back ran, phone on Android (adb device). GPT after and slot flags after were NOT read by the procedure (it stopped); not known yet. No third run without the coordinator. Log: ~/.cache/agent-build/86c262/ufs-try2-run2.log

About
: walleye-first-fastboot-boot


<a id="walleye-ufs-try-2-run-2-gpt-equal-result"></a>
### walleye-ufs-try-2-run-2-gpt-equal-result

Date
: 2026-11-23

Brief
: UFS try 2 run 2: EQUAL - sda's GPT hash is 2de02f2b...57cb before (the run) and after (Android), the boot chain reads back the same bytes

Question
: Is the card's GPT unchanged after UFS try 2 run 2, which stopped at step 16 before its own hash-equal check?

Found
: EQUAL. From Android (adb root, read only, nothing written, battery 4376 mV): sha256 of sda's GPT read as rootfs_boot::gpt_command reads it (dd 6 blocks at the start and 5 at the end of /dev/block/sda, 4096 B) = 2de02f2bb790342885ebb3d70683d3db6d0cf70ead73a4b3cf738ca9b4cd57cb; the hash the run took before is the same 2de02f2b...57cb (run 1 too). tests/host/bootchain-readback.sh read 32 partitions to ~/lab-material/walleye/bootchain-2026-11-23-gpt-equal-run2; bootchain-readback-check.sh against bootchain-2026-11-19-2: pass, same bytes. Active slot b (ro.boot.slot_suffix); nothing sent that could change the flags (no fastboot, no set_active). Not read this time: the slot flags by getvar (phone stays on Android). So run 2 harmed nothing the checks can see.

About
: walleye-display-s6e3fa5


<a id="walleye-install-boot-rehearsal-passed"></a>
### walleye-install-boot-rehearsal-passed

Date
: 2026-11-23

Brief
: Stage 2 rehearsal passed, 17 of 17, nothing written: slot b by adb and fastboot, six GPTs read twice and equal, boot chain as stored

Question
: Does every step of the stage 2 command but the flash, set_active and the switch pass on the phone on Android?

Found
: Yes after two checker fixes. Image e337de53 verifies (avbtool 1.4 wants a boot.img name beside the image; the check now links one), names root system_a. adb slot suffix _b, fastboot current-slot b, retry 0, successful yes on both, unbootable no. boot_a equals its backup. The six LUNs carry 48, 4, 4, 20, 8, 8 GPT entries (not 128; the checker reads the count from the header since); each read twice, whole, passing the switch checker unchanged. Boot chain equals the stored set. The flash that would run: fastboot flash boot_a IMAGE. fastboot printed getvar current-slot:b and slot-retry-count/successful/unbootable per slot (slots-before.txt). set_active to the active slot was not tried. Phone stays on Android slot b.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-23/


<a id="walleye-stage2-forced-way-back-argument-finding"></a>
### walleye-stage2-forced-way-back-argument-finding

Date
: 2026-11-23

Brief
: Stage 2 cannot brick, but the forced way back alone leans on an unmeasured count-zero fall back (set_active gives retry 1 here, not 7); a hard hang needs a hand. Not enough to open the go alone

Question
: Can stage 2 (flash boot_a, set_active a) be made safe on the forced way back alone, with the bootloader's A/B boot-count fallback?

Found
: ARGUMENT, from what the lane measured and the sources; nothing was run on the phone for this row. (1) THE FORCED WAY BACK TODAY: from the booted image the lab sends 'reboot -f', then 'echo b > /proc/sysrq-trigger'; in rerun 6 it returned the phone to Android slot b with no hand. That was stage 1 (fastboot boot, slot b still active), so the bootloader picked b. AFTER stage 2 set_active a, a forced reboot lands on a AGAIN, our image, not Android: the forced reboot alone is not the way back; the bootloader's counter is. (2) THE COUNTER, MEASURED ON THIS PHONE: set_active X gives X priority 3, successful no, unbootable no, retry-count 1 (research walleye-first-fastboot-boot, 2026-11-17: 'after: current a, a unbootable no/successful no/retry 1'), NOT the 7 of the Qualcomm source and pmaports MR 3190: Google's ABL differs. A normal boot of an unconfirmed slot decrements it: set-active a then Android on a left a successful yes retry 0, b retry 1. The slot not made active keeps its flags (b successful yes after set-active a, seen in the 2026-11-17 state reads). Expected run: boot 1 of ours (a retry 1 to 0); one forced reboot; boot 2: a is unsuccessful at retry 0, the bootloader marks it unbootable and boots b, Android, no hand and no bootloader mode; a stays unbootable until the next set_active a. NOT MEASURED: what the bootloader does on the boot after retry reaches 0 on a slot that is unsuccessful and loaded fine. Measured only: after Load Errors a showed unbootable yes retry 0 and, with b unsuccessful too, the phone stayed in fastboot (reachable by the lab: set_active b, no hand). (3) BRANCHES. A boot_a written wrong (read-back differs): the procedure stops before set_active; b still active; nothing to undo, boot_a is the unused slot's. B set_active fails: flags read again; if not as before, set_active b by the lab's fastboot; a half-written GPT is the bootloader's atomicity, NOT KNOWN YET, the same risk as every OTA. C image refused (AVB, Load Error): the source marks a unbootable and boots b by cold reset: Android; if both end unbootable the phone waits in fastboot: set_active b by the lab. D kernel boots and panics (panic=10): reboot, counter as in (2): Android on boot 2. E kernel boots, ssh answers, run completes: forced reboot, boot 2 is Android on b; the lab reads the flags (a unbootable, b successful yes); the procedure's explicit 'set_active b from the image' cannot be used because 'reboot bootloader' does not reach fastboot (rerun 6, cause not known yet). F kernel boots but ssh does not answer (network, not a hang): the image's own self-reboot timer (decision on hang outcomes: reboot -f after 240 s unless /tmp/hold) restarts it: boot 2 as in (2); no hand. G hard hang, or reboot -f and sysrq b both ignored (the c3 case): NEEDS A HAND. The PMIC watchdog does not remove it: the v1 bite is a hard reset (type 7) and with the USB cable in the bootloader then shows its charging screen and waits for a short power press (research of the 2026-11-20 bite); warm type 1 may avoid that, unproven. After the press, boot 2 is Android by the counter. (4) NOT KNOWN YET and the smallest try: (a) the flags set_active leaves on b and the retry value on a: the rehearsal item walleye-install-flash-boot-rehearsal reads both slots' slot-retry-count, slot-successful, slot-unbootable before (read only); only the real set_active shows them after; (b) the behaviour at retry 0: only a counted boot shows it, which is stage 2 itself, whose worst case is a hand on the power key, never a state fastboot cannot repair; (c) whether Google's ABL decrements for a slot set by set_active in the same session. (5) RECOMMENDATION: the forced way back alone is NOT enough to open the go. It is safe from a brick (boot_a is the unused slot, Android's b is untouched and successful, fastboot is reachable, no bootloader partition, the GPT written only by the bootloader's own set_active) but it leans on an unmeasured count-zero fall back, and its only no-hand exit is a live kernel. Open the go after the rehearsal has read the flags and the restart2 tool (walleye-reboot-reason-restart2-tool) has been tried once in RAM: if 'reboot bootloader' then reaches fastboot, the way back is the lab's explicit set_active b and the counter is the second path; if not, the go may still be given with the Top Coordinator accepting that the residual cost is a hand on the power key (branch G), not a brick. The go stays CLOSED here.

Sources
: src-aosp-qcom-bootctrl,src-caf-abl-partitiontableupdate,src-aosp-ab-bootloader-updating,src-pmaports-mr3190-slot-switch,src-busybox-halt-init

About
: walleye-bootimage


<a id="walleye-slpi-carveout-answer"></a>
### walleye-slpi-carveout-answer

Date
: 2026-11-23

Brief
: SLPI carve-out: the image needs 15 MiB (relocatable); the phone's layout is 0x94c00000/0xf00000; our 7 MiB node is too small

Question
: Which memory carve-out was the phone's SLPI firmware made for, and what does remoteproc_slpi need in our dtb?

Found
: slpi_v2.mdt: 15 program headers, every LOAD relocatable (flag bit 27), span 0x93800000-0x94700000 = 0xf00000 (15 MiB). Walleye's own dtbo and running fdt put pil_slpi_mem at 0x94c00000/0xf00000 (other dtbo entries 0x94b00000/0xf00000, source dtsi and mainline 0x94300000/0xf00000): the size is 15 MiB everywhere; our dts holds 7 MiB at 0x94b00000, too small by 8 MiB, and the overlay never overwrites it because our pil_slpi_mem is a stub label. The block 0x94c00000-0x95b00000 swallows our inherited ipa_fw/ipa_gsi/gpu/wlan_msa nodes (0x95200000-0x957fffff): delete them, add the running layout's ipa/gpu 0x95b00000/1 MiB, shift mba to 0x94500000 and video to 0x94700000. Vendor SSC node matches mainline's remoteproc_slpi on interrupt 390, pas-id 12, px=lvs2, cx via SSCCX, smp2p pid 3; mainline reg is 0x5800000 where the vendor says 0x5c00000 (NOT KNOWN YET which is right). Firmware: slpi_v2.mdt and .b00-.b14 under /lib/firmware/qcom/msm8998/google/walleye/ from vendor_a, never git. Not known yet: that TZ accepts the image at 0x94c00000 on our boot.

Sources
: vendor-walleye-slpi-firmware-header,vendor-walleye-dtbo-pil-fragments,linux-v7-3-msm8998-dtsi-slpi,lkml-slpi-msm8998-pas-2019

About
: sensors

Material
: research/walleye-slpi-carveout-read/2026-11-23/

Supersedes
: walleye-sensors-way


<a id="walleye-rootfs-boots-run-7-bootloader-reached-android-late"></a>
### walleye-rootfs-boots-run-7-bootloader-reached-android-late

Date
: 2026-11-23

Brief
: Run 7 (RESTART2 way back): checks 1-21 passed, the bootloader WAS reached (fastboot listed the phone, current-slot b = start), but Android was not back within 240 s after fastboot reboot

Question
: Does the static reboot tool pushed to /tmp send the phone to its bootloader (RESTART2), and does the way back then return to Android?

Found
: Image c3373d71 (run image d594dcbe): stage 1 passed through check 19 (init mounted /dev/sda22 system_a ro under the overlay, slot suffix _b, kernel log clean). The way back's bootloader step worked: fastboot listed the phone, current-slot b equalled the slot at the start, fastboot reboot ran at 10:21:16. Check 22 then failed: no Android within 240 s (walleye-idle-android said the phone is in fastboot). The after-stop way back brought Android home (up since about 10:34); GPT of 6 disks and system_a, the boot chain and both slots' flags measured equal after the stop. Nothing flashed, set_active or erased. Not known yet: why fastboot reboot left the phone in fastboot for the 240 s. The tool did run from /tmp (the bootloader was reached).

About
: walleye-display-s6e3fa5

Material
: research/walleye-display-s6e3fa5/2026-11-23/


<a id="walleye-ufs-try-2-run-3-silent-shell-gpt-equal"></a>
### walleye-ufs-try-2-run-3-silent-shell-gpt-equal

Date
: 2026-11-23

Brief
: UFS try 2 run 3: 3.1.0, PHY 3.1.0, HS-G3 2 lanes 200 MHz under load (7 samples), shell silent again at step 16; GPT EQUAL after; Android back

Question
: With the silent shell kept as a reading and the wait run to the limit plus 60 s (PR 812), does the matched UFS image finish the bounded read, the 2 s-after gear and the hash-equal check?

Found
: No. Checks 1-15 pass: UFS_HW_VERSION 3.1.0, PHY table 3.1.0, 6 disks, sda 45 partitions, GPT hash before 2de02f2bb790342885ebb3d70683d3db6d0cf70ead73a4b3cf738ca9b4cd57cb, idle HS_GEAR1 clock 50 MHz, under load HS_GEAR3 2 lanes 200 MHz for 7 samples. Then the shell stopped answering 'cat /tmp/load.done' (10 s each, 6 reads unanswered) and the run stopped at step 16 after the wait to the read's limit plus 60 s: the shell did not come back. Same stop as run 2. Phone-side cause of the silence NOT KNOWN YET. Not reached: gear 2 s after load, GPT-after, no-purge check, slot flags. Way back ran: phone on Android slot b. Read again from Android (adb root, read only): GPT hash 2de02f2b...57cb EQUAL to before; bootchain-readback of 32 partitions, check against bootchain-2026-11-19-2: pass, same bytes. Log kept at ~/lab-material/walleye/ufs-try2-run3.log; no gear-load.txt was kept by the run. Per the run sheet no fourth run without the coordinator, who closes try 2 on the facts.

About
: walleye-first-fastboot-boot


<a id="walleye-install-boot-rehearsal-2-passed"></a>
### walleye-install-boot-rehearsal-2-passed

Date
: 2026-11-23

Brief
: Stage 2 rehearsal 2 after PR 817: 17 of 17 passed, nothing written; slot b, image e337de53 declared, six GPTs equal, boot chain as stored

Question
: Does the stage 2 rehearsal still pass on the code of PR 817 (RESTART2 way back, stored-set reboot tool check)?

Found
: Yes: 17 of 17 steps. Battery good; image e337de53 whole, AVB footer verifies, names system_a; init accepts the booted slot; stored chain, key and reboot tool as declared; adb slot b agrees with fastboot; boot_a equals its backup; six GPTs kept whole, read again equal and through the switch checker; slot flags equal twice; boot chain equals the stored set. The flash command was shown, not run. Phone ends on Android slot b. The run needed build/images linked to ~/Projects/walleye-build in the worktree (untracked).

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-23/


<a id="walleye-ufs-silent-under-load-causes-ranked"></a>
### walleye-ufs-silent-under-load-causes-ranked

Date
: 2026-11-23

Brief
: Why the shell goes silent about 4.5 s into a sustained O_DIRECT read: the first gear switch is cleared; 5 causes ranked, none settled; cause not known yet

Question
: Why do the phone's shell and usb network go silent under a sustained read of sda, after 7-8 answered samples, and what ONE try with no new risk tells the causes apart?

Found
: WHAT THE LOGS COUNT (ufs-20261123-085319 and -105319, ufs-try2-run3.log): the host went to HS_GEAR3 / 200 MHz core clock at the first sample (0.5 s) and held it for every answered sample (run 2: 8 up to 4.6 s; run 3: 7 up to 4.0 s, answered in 0.1 s), 2 lanes, rate B, link ACTIVE; then silence from the 4.6 s read on in both, six reads unanswered over 110 s. Same moment in all runs: a fixed time or volume after the load starts, not chance. Idle the same phone answered for minutes (the link read took 171 s). The first run (080827) had no load samples. After the failure the file shows dev_pm SLEEP, link HIBERN8, gear 1: the card was idle when that last read was made; whether the shell came back is NOT KNOWN YET (the run log only says no answer within limit+60 s). The phone printed nothing after the samples: no kernel text from the stall exists. Runs 1 and 2 logs are not in ~/lab-material (only ufs-try2-run3.log). THE CAUSES, ranked: (1) [cleared as stated] a gear or clock switch hangs: the up-switch at the load start finished (ufs-qcom notify = hibern8 enter, timers, core clk ctrl, hibern8 exit), so only a LATER switch is left: ufshcd's devfreq (100 ms poll, simple_ondemand) may scale down and up again when the queue drains between 1 MiB requests; each switch holds the scaling lock, waits up to 1 s for the doorbell and freezes new requests (ufshcd_clock_scaling_prepare) - a stuck second switch would stall the I/O, but not the usb gadget, unless the stall is a bus hang from touching a register while the clock is off: rank 1 for that form. (2) a stuck-asserted completion interrupt (irq 265 level-high) or a storm: all SPIs default to CPU 0 with the usb gadget's; 1 MiB direct reads give only hundreds of interrupts a second, so only a never-cleared status bit starves CPU 0; rank 2. (3) NEW, not in the item: the missing bus votes. ufshc has no interconnects; Android voted the fabric for the UFS traffic; at gear 3 the unvoted fabric (snoc/bimc left as the bootloader set it) could starve the usb gadget's DMA and the cpu's: slow, deterministic after the buffer-sized time; rank 3 - against it: the OnePlus 5 on mainline uses the same node and the same missing votes and reads its root from UFS (wiki, dts series), so the shared path is not enough to hang and the difference is OURS (the diagnostic kernel config, clk_ignore_unused, the init's watchdog petter and its starvation, the card's quirks, the RST_n pulse). (4) a watchdog bite after our petter starves: the petter is a bounded one in the root init; a starved petter would end in a warm reset and Android back by itself, which is what the phone does; rank 2 or 3 and CHEAP to test by reading the PON reason on the way back. (5) O_DIRECT memory effect (bs=1M pins 1 MiB, nothing grows) and the usb network's own bulk path: lowest; the shell is polled over the same usb that would have to die first, so (d) cannot be told from the rest by the poll alone. WHAT SETTLES WHICH: a log that survives the stall, and one variable at a time. The ramoops chase has not yet shown that a warm reset keeps our kernel's text (walleye-pk5l2-tried; the item walleye-ramoops-after-unlock waits for the author's unlock), so the log is written BEFORE each step to the phone's RAM and read back over the same link only while it answers; a second channel that survives is not known yet.

Sources
: mainline-v612-ufshcd-clk-scaling,oneplus5-mainline-ufs-dts,wahoo-4-4-ufs-qcom-c,src-mainline-v73-ufs-qcom-ice

About
: walleye-ufs-match-android-z


<a id="walleye-stage2-run-1-flash-resets-the-other-slots-flags"></a>
### walleye-stage2-run-1-flash-resets-the-other-slots-flags

Date
: 2026-11-23

Brief
: Stage 2 run 1 stopped at check 18: fastboot flash boot_a itself reset slot a (retry 0->1, successful yes->no); then way back by fastboot reboot, Android on b

Question
: Does the one fastboot flash of boot_a leave the slot flags unchanged (the procedure's check 18)?

Found
: No. Checks 1-17 passed (battery 4376 mV, boot_a read back equal, no other boot/dtbo/vbmeta changed, GPT kept). After the flash, flags read slot-retry-count:a 0->1 and slot-successful:a yes->no; b unchanged; current-slot b. The flash is the writer, not set_active. Command stopped (exit 1), its own way back ran: fastboot reboot, Android slot_suffix _b. No set_active, no second run. Open: the check forbids a change the bootloader makes on any flash; decide whether the check allows exactly this change (a decision for the coordinator).

About
: walleye-display-s6e3fa5


<a id="walleye-stage2-flash-resets-flags-documented"></a>
### walleye-stage2-flash-resets-flags-documented

Date
: 2026-11-23

Brief
: Documented: AOSP's bootloader spec says writing a slot's partition clears successful and resets the retry count; run 1's 0->1 and yes->no match set_active X's state (retry 1, successful no)

Question
: Is it the bootloader's documented behaviour that fastboot flash of a slot's boot partition resets that slot's tries and successful bit? Do rerun 7 and stage 2 run 1 agree?

Found
: DOCUMENTED. AOSP 'Implement OTA updates' (Support for slots) says: 'When modifying a partition that's part of a slot, the bootloader clears successfully booted and resets the retry count for the slot.' set_active (and the HAL's setActiveBootSlot) additionally changes the active slot and clears slot-unbootable (the only way to clear it). So the flash changing the flashed slot's flags is specified behaviour, not an anomaly; check 18, which forbade any flag change, was too strict and should allow exactly: flashed slot successful yes->no and retry reset to a positive value, nothing else (other slot, unbootable, current-slot unchanged). OBSERVED AGREES: stage 2 run 1 after flash of a: retry 0->1, successful yes->no, unbootable no, b unchanged, current b; the first-fastboot-boot material (2026-11-17, quoted in walleye-stage2-forced-way-back-argument-finding) after set_active X: retry 1, successful no, unbootable no (priority 3). Same flags after the flash as after set_active, apart from the active slot, which the flash did not change. The reset value is 1 here, not the spec's 'usually 3' (Google's ABL differs, already noted). NOT SHOWN: priority after the flash (getvar does not print it), so 'same as set_active' holds for retry, successful and unbootable only. Not read: Google's ABL source (not open for walleye) and update_engine's code; the spec page was enough. Plain sentence: documented (AOSP spec), and observed on this phone to match.

Sources
: aosp-bootloader-updating,aosp-ab-system-updates

About
: walleye-bootimage


<a id="walleye-stage2-run-1-gpt-after-flash-finding"></a>
### walleye-stage2-run-1-gpt-after-flash-finding

Date
: 2026-11-23

Brief
: Run 1's flash changed only boot_a's attribute byte (0x72 to 0x3b) and the CRCs it implies, on sda; five other disks byte equal; boot chain as flashed; the run never read the GPT after

Question
: What exactly changed in the GPT when fastboot flash boot_a reset slot a's flags, read again from Android against run 1's gpt-before.txt?

Found
: Read from Android 2026-11-23 (adb root, read only, nothing written, no fastboot verb) the six disks' GPT with the stage 2 dump command, compared with install-boot-20261123-112709/gpt-before.txt by the stage 2 checker (gpt_switch_only, PR 817 code) and byte by byte. sdb to sdf: 0 bytes differ. sda: 18 bytes differ, all classed: primary header CRC (block 1 off 16-19) and entries CRC (off 88-91); the same two CRCs in the backup header (block 10); ONE entry byte in each copy of the entries (block 2 and block 6, offset 1078 = entry 8 boot_a, byte 54, attribute bits 48-55): 0x72 to 0x3b. No other entry's bytes, no type GUID, nothing else. Checker: 1 entries' slot bits and 0 type GUIDs changed, the CRCs are right, nothing else. By the ABL layout the byte reads priority 2 to 3, retry field 6 to 7, successful 1 to 0; fastboot getvar printed retry 0 then 1, successful yes then no, so the retry field's decoding is not known yet; the raw byte is the fact. Verdict: ONLY slot a's attribute bits and the CRCs they imply differ; the Top's STOP condition did not occur. 'GPT kept' meant the table before the flash was kept (gpt-before.txt only): the run's folder has no gpt-after (check 18 stopped it before that read) and the after-flash flags came from fastboot getvar (slots-after-flash.txt). This read is after the run's way back, so it is the net change of the run; boot_b's entry is unchanged. Boot chain: boot_a e337de53 (the flashed image), boot_b, dtbo_a/b, vbmeta_a/b equal to the run's parts-readback.txt. Phone on Android slot b. Material kept in ~/lab-material/walleye/install-boot-20261123-112709/ as gpt-read-after-return.txt and parts-after-return.txt.

About
: walleye-bootimage


<a id="walleye-stage2-rerun-2-stops-at-check-9-boot-a-is-the-image"></a>
### walleye-stage2-rerun-2-stops-at-check-9-boot-a-is-the-image

Date
: 2026-11-23

Brief
: Stage 2 rerun 2 stopped at check 9: boot_a already holds e337de53 (run 1's flash), so the stored backup (2a5cd3b2) no longer equals it; nothing written, phone on Android b

Question
: Does stage 2 rerun 2 pass with boot_a already flashed by run 1?

Found
: Checks 1-8 pass (battery, image, init, chain, go, adb slot _b). Check 9 compares boot_a read now with the stored backup of the stock boot_a: read now e337de53446a, backup 2a5cd3b20ef0; it stops 'the flash could not be undone'. The coordinator allowed reflashing the same image, but check 9 refuses before any flash. No fastboot verb ran, nothing written; phone on Android slot b. Per the rule, no third run. Fix is the coordinator's: check 9 must accept boot_a equal to the declared image when the stock backup is on file from before run 1. Full output in material run.log.

About
: walleye-display-s6e3fa5

Material
: research/walleye-display-s6e3fa5/2026-11-23-stage2-rerun2/


<a id="walleye-install-boot-rehearsal-3-passed"></a>
### walleye-install-boot-rehearsal-3-passed

Date
: 2026-11-23

Brief
: Stage 2 rehearsal 3 on main after PR 841: 17 of 17 passed, nothing written; boot_a holds e337de53, its stock backup on file and hashing to its record

Question
: With check 9 accepting a boot_a that already holds the declared image, does the real rehearsal pass, in particular the boot partition check (backup path, argument order)?

Found
: Yes: 17 of 17. Check 8 (boot partition read now is its backup or the declared image with the backup on file): boot_a holds e337de53, the stock backup is on file and hashes to its record 2a5cd3b2, so the flash can be undone. adb slot b agrees with fastboot; flash target shown (boot_a), not run; six GPTs kept whole, read again equal and through the switch checker; slot flags equal twice; boot chain equals the stored set; phone back on Android slot b, no way-back needed. Log: rehearsal-3.log. Needed build/images linked to ~/Projects/walleye-build in a fresh worktree (untracked).

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-23/


<a id="walleye-stage2-rerun-3-stops-at-check-16-flash-changes-nothing"></a>
### walleye-stage2-rerun-3-stops-at-check-16-flash-changes-nothing

Date
: 2026-11-23

Brief
: Stage 2 rerun 3 stopped at check 16: boot_a already held e337de53, so the flash changed no partition and the check expecting boot_a to change failed; no set_active; phone on Android b

Question
: Does the stage 2 one command pass end to end with boot_a already holding the image, under the go for e337de53?

Found
: Checks 1-15 passed (battery, image sha e337de53 with AVB footer, init accepts slot, stored chain, go recorded, adb slot suffix _b, boot_a already holds the image and the stock backup hashes to its record 2a5cd3b2, 6 GPTs kept, fastboot agrees, flags read, one fastboot flash boot_a, phone back on Android as root). Check 16 failed: 'the partitions that changed with the flash are [], expected only boot_a' - the flash wrote the same bytes, so nothing changed, and the check demands a change. Same class as check 9 in rerun 2: a check assumes boot_a differs from the image before the flash. Nothing past the flash ran: no set_active, no way back needed; the phone is on Android slot b (phone-state.sh: adb device, verdict android). Not run a third time, per the item. Needs the coordinator's amendment of check 16 (accept an unchanged boot_a when it already held the image and reads back as the image), or restoring the stock boot_a first. Log: the run's own log under AGENT_BUILD stage2-run3.log.

About
: walleye-display-s6e3fa5


<a id="walleye-stage2-repeat-audit-29-steps"></a>
### walleye-stage2-repeat-audit-29-steps

Date
: 2026-11-23

Brief
: Of the 29 steps of stage 2, three assumed a first run (9, 16, 18) and are amended; every other step is state-independent or a first-run expectation of the boot itself

Question
: Which steps of the stage 2 command assume the state of a first run, against the phone's state after rerun 3?

Found
: Walked every step: 9 (amended PR 841), 16 (amended now: boot_a reads back as the image, no other partition changed, whether or not boot_a changed) and 18 (amended PR 836) were the only ones comparing against a first-run value; 8, 12-14, 19, 20, 23, 24 walked by a test against stand-in adb and fastboot with the post-run-1 flags and boot_a = image; GPT checks hold no bit value. Steps 21-28 after set_active are first-run expectations of the boot itself, listed with what each expects. What the bootloader leaves after set_active of Android's slot is not known yet.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-23/


<a id="walleye-stage2-run4-stops-at-step-21-no-ssh-from-slot-a"></a>
### walleye-stage2-run4-stops-at-step-21-no-ssh-from-slot-a

Date
: 2026-11-23

Brief
: Stage 2 run 4: steps 1-20 pass (flash was a no-op, set_active a ok, flags as switch); slot a never answered ssh in 170 s; phone fell back to Android b by itself, slot a unbootable

Question
: Does the stage 2 boot image (e337de53) on boot_a, made active by set_active, boot from the card and answer ssh at 172.16.43.1?

Found
: Run 2026-11-23 13:09-13:13, log ~/.local/state/walleye-keeper/stage2-run4.log. Checks 1-20 and steps 5-19 passed: boot_a already held e337de53, boot_a read back as the image, flags changed as the switch describes. Step 21 failed: 'no ssh login within 170 s as root@172.16.43.1: ssh connect to host 172.16.43.1 port 22: Connection timed out'. The way back found Android already running ('phone is on Android already; nothing sent'), then its ask to send /tmp/walleye-reboot failed with the same ssh timeout and printed the manual hint (hold power+vol-down, fastboot set_active b && fastboot reboot). Afterwards adb showed Android slot _b, uptime 4 min, ro.boot.bootreason=watchdog (sys.boot.reason=watchdog): the new slot did not come up and the phone returned to b without our command, via a watchdog reset. fastboot (read via devlab) then: current-slot b; slot a successful no, unbootable YES, retry 0; slot b successful yes, unbootable no, retry 0. Before the run slot a was retry 1, unbootable no. So set_active a spent slot a's tries and the bootloader fell back to b. NOT KNOWN YET: whether the kernel started at all (no console/ssh evidence: usb gadget 172.16.43.1 never answered; the new-slot boot wrote nothing we read) or died before the gadget; the 170 s window may also be shorter than the retries' total. Phone ended on Android slot b, bootable; slot a unbootable (a later set_active a resets it). Not rerun, per the item's rule; lease released.

About
: walleye-display-s6e3fa5


<a id="walleye-stage2-run4-pstore-read-finding"></a>
### walleye-stage2-run4-pstore-read-finding

Date
: 2026-11-23

Brief
: pstore was empty: the phone had rebooted since run 4 (up 10 min), so slot a's console is gone; Android's normal-boot cmdline is the stock header's plus bootloader words

Question
: What did slot a's boot leave in pstore/ramoops, and what does the bootloader add to a normal boot's command line?

Found
: Read from Android b by adb root, nothing written, no reboot. /sys/fs/pstore is empty (dir made 13:13, uptime 10 min): the phone rebooted after run 4, which overwrote the console of slot a's try; nothing says whether our kernel started. /data/vendor_ce/0/ramoops holds only priv.pem/pub.pem (not read); other paths absent. Android's kernel enables pstore (console [pstore0]), so the next try can be read the same way if Android b is not rebooted first. Normal-boot cmdline = the stock boot_a header's cmdline (androidboot.hardware=walleye ... dtbo_idx=3) plus bootloader words: verifiedbootstate=orange, keymaster=1, root=PARTUUID=0000002b-..., bootdevice=1da4000.ufshc, serialno, boottime, mdss_mdp.panel, fpsensor, ddr/ufs, bootloader=mw8998-003.0085.00, bootreason, slot_suffix=_b, want_initramfs rootwait ro init=/init androidboot.force_normal_boot=1. Slot suffix by adb: _b. Phone left as found.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-23/


<a id="walleye-stage2-slot-a-no-ssh-causes-ranked"></a>
### walleye-stage2-slot-a-no-ssh-causes-ranked

Date
: 2026-11-23

Brief
: Why slot a gave no ssh after a normal boot: ranked causes (bootloader-armed watchdog, cold USB, no start at all, init path) and ONE try that tells them apart: set_active a again, read pstore at once

Question
: Why did slot a not answer ssh after a normal boot of image e337de53 when fastboot boot of the same kernel (c3373d71, stage 1) did, in run 4?

Found
: FACTS (read in this lab, no phone): (1) Stage 1 from RAM: ssh login answered about 12 s after the boot started (rootfs-boots-run-7.log 31->32), so the 170 s window is not too short. (2) Same kernel, dtb and init in both; the stage 2 image differs by the word walleye.booted-slot and the bootloader's added words. (3) bootreason=watchdog (AOSP: the bootloader's reading of a hardware watchdog reset) with no panic= on our command line: something bit; a stuck kernel does not reset by itself. (4) A bite with the cable in boots the charger screen in our own earlier PMIC-wdt try (walleye-wdt-reset-boots-charger-mode), here the bootloader fell to b by itself: the fall-back came from the retry counter (slot a retry 1 before set_active, 0 and unbootable after), not a power press. (5) The dts has kpss-wdt (0x17817000) and pm8998_wdt enabled with wakeup-source but our init opens neither (the stage 2 init is the root's OpenRC), so no software of ours arms a watchdog. NOT KNOWN YET: whether our kernel started (pstore empty because the phone rebooted before it was read), when the bite came. RANKING by what each explains and its cost to test: (b-wdt) 1st: the bootloader arms the apps watchdog for a normal boot (it hands it to Android's msm_watchdog, which pets it) and does not for fastboot boot; our kernel never pets it, so it bites after tens of seconds: explains bootreason=watchdog, the fall-back, and why the same kernel is fine from RAM. Also fits a kernel that was running but the gadget never up. Test: pstore console after the next try: our init lines then a cut-off; and the stock fdt's qcom,bark-time and pet-time read from Android b (read-only). (b-usb) 2nd: cold USB: dwc3/qusb2phy from a cold start (in fastboot boot the bootloader's USB is up and handed over; a normal boot has it off). Cannot explain bootreason=watchdog alone (a missing gadget does not reset the phone) unless (b-wdt) also holds, so it ranks with (b-wdt), not above. Test: the same pstore: dwc3/udc lines and the gadget unit's lines after the root mount. (a) 3rd: the words root=PARTUUID, init=/init, want_initramfs, rootwait, ro: with an initramfs the kernel ignores root=, runs /init as the init= word says; our init reads only androidboot.slot_suffix (_a) and walleye.* words, so low. Same pstore shows it (init line mounts-the-booted-slot). (c) 4th: dtbo_idx=3 overlay on a normal boot: the same dtbo stage 1 got from the matched build; whether fastboot boot applies it is not known yet; a missing overlay changes nodes, shows in the kernel log. (d) 5th: AVB orange with algorithm NONE: an unlocked device boots a failed check with a warning (orange); the measured boottime SW:10024 ms in Android's own orange boot is the warning screen wait. A refusal would be Load Error (seen with stage-1-like images: walleye-try-s1-gadget-up) and no reset, so it does not explain the watchdog. (e) init booted-slot path never run on hardware: only a guard that fails closed (refuse), not a reset by itself. TO TELL APART with ONE try and no flash (boot_a already holds e337de53): the keeper makes slot a active again (fastboot set_active a, which gives slot a its tries back), waits for the fall-back to Android b WITHOUT any reboot of b, and reads /sys/fs/pstore/console-ramoops by adb root at once (ramoops 0xa1100000 is in our dts as in the stock one; the kernel prints into it). What it must show: NO file or no kernel lines = the kernel never started or ramoops not kept: candidates (c),(d),(e) or the region not surviving the bite (then the t3 proof walleye-pstore-t3 decides: its marker). Our lines up to the root mount and the usb-gadget unit then a cut-off = our kernel ran: (b-wdt) when the last line time is under about 60 s and no dwc3 error; (b-usb) when dwc3/qusb2 errors or no udc line appear; a refuse line = (e). Read-only, from Android b, before that: the stock fdt's watchdog nodes (/proc/device-tree wdt bark/pet), the stock kernel cmdline above, nothing else. Material: research/walleye-bootimage/2026-11-23/.

Sources
: src-android-boot-reason

About
: walleye-bootimage


<a id="walleye-install-boot-rehearsal-4-passed"></a>
### walleye-install-boot-rehearsal-4-passed

Date
: 2026-11-23

Brief
: Stage 2 rehearsal 4 on main after PR 855: 18 of 18 passed, nothing written; the pstore-first read (check 17) works on Android; pstore empty after the rehearsal's own bootloader excursion

Question
: Does the rehearsal's pstore-first read (check 17), wired for real after PR 855, run on the phone on Android, and what does it read?

Found
: Yes: 18 of 18 (checks renumbered, 18 steps). boot_a holds e337de53, stock backup on file and hashing to its record; slot b by adb and fastboot; flash target shown (boot_a), not run; six GPTs read twice and equal; slot flags equal twice; the failed-boot read ran as root over adb: pstore listing (empty, as the phone had just come back from its adb reboot bootloader excursion), uptime, id, cmdline (androidboot.bootreason=reboot, slot_suffix _b, verifiedbootstate orange), bootreason props (reboot / sys: bootloader); boot chain equals the stored set; phone ends on Android slot b. Reading of the item: its 'NO reboot' was taken as no fastboot reboot verb and no change of slot, since the rehearsal's step 10 (adb reboot bootloader and back, as rehearsals 1 to 3) is how it reads slots in fastboot; the pstore was already empty before. Log: rehearsal-4.log. Needed build/images linked to ~/Projects/walleye-build (the dir itself) in the fresh worktree.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-23/


<a id="walleye-stage2-run5-stops-at-check-18-flash-resets-unbootable-too"></a>
### walleye-stage2-run5-stops-at-check-18-flash-resets-unbootable-too

Date
: 2026-11-23

Brief
: Stage 2 run 5: checks 1-17 pass; check 18 stops it: the no-op flash of boot_a reset slot-unbootable a yes->no and retry 0->1; no set_active; Android b

Question
: Does stage 2 run 5 (pstore-first code, image e337de53) reach slot a's boot?

Found
: Run 5 stopped at check 18 before set_active: with boot_a already holding e337de53 the flash still changed slot a's flags: unbootable yes->no and retry 0->1 (successful stayed no); the check allows only successful and retry count. Phone back on Android b (adb, slot _b, boot completed) by fastboot reboot; no set_active sent; step 21 and the pstore read not reached. Slot flags now: a retry 1, unbootable no, successful no; b successful yes, current. Decide: allow the unbootable bit to clear with the flash (measured here and in run 1). Logs in material.

About
: walleye-display-s6e3fa5

Material
: research/walleye-display-s6e3fa5/2026-11-23/


<a id="walleye-stage2-run-5-gpt-after-flash-finding"></a>
### walleye-stage2-run-5-gpt-after-flash-finding

Date
: 2026-11-23

Brief
: Run 5's flash changed only boot_a's attribute byte (0xb2 to 0x3b: unbootable cleared, retry 6 to 7, priority 2 to 3) and the CRCs it implies, on sda; five other disks byte equal; boot chain as before

Question
: What changed in the six GPTs when run 5's flash cleared slot a's unbootable bit and reset its retry, compared with run 5's own gpt-before?

Found
: Read from Android b (adb root, no reboot, no fastboot verb) the six disks' GPTs whole with gpt_dump_command (6 head + 5 tail blocks), compared byte by byte with install-boot-20261123-140427/gpt-before.txt (cmp -l). sdb to sdf: byte equal. sda differs at 18 bytes: entry 8 (boot_a) attribute byte 54, at 9270 in the primary entries and 25654 in the backup entries, 0xb2 to 0x3b (bits: priority 2 to 3, retry 6 to 7, unbootable 1 to 0, successful 0 and active 0 as before); the primary header CRC (4112-4115) and entries CRC (4184-4187); the backup header CRC (40976-40979) and entries CRC (41048-41051), the same new entries CRC in both. Nothing else: no other entry, no type GUID, no LBA, no boot_b byte. Verdict: ONLY slot a's attribute bits and the CRCs they imply differ, which meets the Top Coordinator's rule for check 18. The new byte 0x3b equals run 1's after-flash byte. Boot chain: sha256 of boot_a/b, dtbo_a/b, vbmeta_a/b equal to run 5's parts-before (boot_a e337de53). Slot b current, Android up 11 min. Phone left as found (adbd stays as root, which the lab sets itself). Pitfall: adb exec-out merges stderr, so hash with 2>/dev/null inside the quoted command.

About
: walleye-bootimage


<a id="walleye-stage2-walk-by-state"></a>
### walleye-stage2-walk-by-state

Date
: 2026-11-23

Brief
: Stage 2's walk passes from all four starting states (stock, after a flash, after a failed boot, after a success); check 18 allows unbootable yes to no

Question
: Does every step of stage 2 hold against each state the command can start from, and what must check 18 allow after a failed boot?

Found
: Stage 2's walk, run in order (steps 8, 9, 12, 13, 14, 16, 18, 19, 20, way back, flags back) against each state the command can start from, with a fake fastboot whose flash also clears the flashed slot's unbootable bit as run 5 printed. State | a's flags before | passes?
(i) stock | retry 0, successful yes, unbootable no, boot_a stock | passes
(ii) after one flash | retry 1, successful no, unbootable no, boot_a the image | passes
(iii) after a failed boot of a | retry 0, successful no, unbootable yes (run 5's printed before-state), boot_a the image | passes only with the amended check 18 (yes to no allowed, never no to yes); failed on the old code
(iv) after a successful stage 2 and its way back | retry 7, successful no, unbootable no, boot_a the image | passes
Check 18 now: successful ends no, retry ends positive, unbootable may stay or go yes to no, never no to yes; slot b, the current slot and the names are equal. Tests: run 5's printed text passes, no-to-yes refused, b's unbootable change refused, successful no-to-yes refused; test the_whole_walk_passes_from_each_state_the_command_can_start_from. 316 tests, clippy 0 warnings, fmt, dry run 29 steps, check --host ok. No phone touched.

About
: walleye-bootimage


<a id="walleye-stage2-run6-stops-at-check-16-adb-read-stalls"></a>
### walleye-stage2-run6-stops-at-check-16-adb-read-stalls

Date
: 2026-11-23

Brief
: Stage 2 run 6: checks 1-15 pass incl. the flash; check 16's adb exec-out dd read of boot_a stalled 25 min (transport), killed by hand; no set_active; Android b

Question
: Does stage 2 run 6 reach slot a's boot?

Found
: Run 6 (image e337de53, started 14:31): checks 1-12 and the flash (step 14) passed, Android back on b. Check 16 reads boot_a back by 'adb exec-out dd | sha256sum' and sat from 14:33 to 14:58 with no output: host adb 3573598 and sha256sum 3573599 waiting; phone dd pid 4166 in wait_woken on a full socket, adbd up, load 3.5, uptime 25 min, shell answered (a transport stall, not a UFS hang; stage2-run6-stall.txt). The coordinator asked to kill the host adb child: done at 14:58, the check failed by itself (SIGTERM), the way back found Android already on b, nothing sent, no set_active. boot_a holds e337de53 again (flash is a no-op). Earlier starts of this session failed on the keeper's own mistakes (cwd; missing build/images link to ~/Projects/walleye-build) before any phone contact. Next: one rerun inside the go to 16:26 if the coordinator records it on the item (its note says no second run); if the same read stalls, the read-back needs a bounded timeout or a chunked read.

About
: walleye-display-s6e3fa5

Material
: research/walleye-display-s6e3fa5/2026-11-23/


<a id="walleye-stage2-run7-stops-at-step-21-no-ssh-watchdog-fallback"></a>
### walleye-stage2-run7-stops-at-step-21-no-ssh-watchdog-fallback

Date
: 2026-11-23

Brief
: Stage 2 run 7 (e337de53): steps 1-20 pass incl. the read-back; slot a gave no ssh in 170 s; phone back on Android b by itself in about 1 min, bootreason watchdog, pstore empty

Question
: Does slot a boot our stage 2 image to ssh in the one rerun after run 6's adb stall?

Found
: Run 7 (15:10 to 15:15, image e337de53, under the go of PR 870): checks 1-20 passed, boot_a read back equal (flash a no-op), set_active a at 15:12:32, flags as the switch. Step 21: no ssh at 172.16.43.1 within 170 s; sending nothing, adb answered at once - Android b was already back (uptime 2 min at 15:15:35, so the reset came about 60 s after set_active). failed-boot-read.txt (whole): bootreason and sys.boot.reason both 'watchdog', slot suffix _b, verifiedbootstate orange, pstore listing EMPTY as root (no console of our kernel in it), cmdline is Android's. As run 4: the bite came about 1 min after set_active; no console recovered. Way back found the phone on Android; nothing sent; no second run.

About
: walleye-display-s6e3fa5

Material
: research/walleye-display-s6e3fa5/2026-11-23/


<a id="walleye-stage2-run7-host-usb-log-no-gadget"></a>
### walleye-stage2-run7-host-usb-log-no-gadget

Date
: 2026-11-23

Brief
: Run 7: the lab host's USB log shows no gadget of ours for 67 s after the reboot into slot a; pstore cannot help (hard reset)

Question
: Did our kernel's USB gadget come up at all during slot a's boot in stage 2 run 7, as seen by the lab host (journalctl -k, usb 3-2)?

Found
: Host kernel log (journalctl -k on the lab machine, usb 3-2) around run 7: 15:12:09 Android b's adb device 18d1:4ee7 appears; 15:12:24 disconnect; 15:12:30 the bootloader's fastboot device 18d1:4ee0 appears (the command reads the flags, set_active a); 15:12:32 disconnect (the phone reboots into slot a); then NOTHING until 15:13:39, when Android b's adb device 18d1:4ee7 appears (Android b up: uptime 2 min at 15:15:35, kernel start about 15:13:35, bootreason watchdog). So for 67 s after the reboot no USB device of ours appeared (stage 1's gadget enumerates about 12 s after kernel start): our kernel did not bring a gadget up, or did not run. The slot a attempt lasted about 35-40 s from the reboot to the reset: a watchdog the bootloader arms (about 30 s after the jump) fits; the second boot was the bootloader's retry-count fall back to b. pstore stays empty because a PMIC watchdog bite is a hard reset (research walleye-pstore-warm-reset-how-it-stands, walleye-ml3-pstore-empty): DDR content is not kept, so more pstore reads will not show our console. NOT KNOWN YET: whether the kernel ran at all (a hang before the gadget), or ran and failed to start its gadget cold, or the init failed before the Alpine root (the gadget is set up by the Alpine rootfs services after switch_root, so an init that cannot mount system_a gives exactly this picture). The host log is a free evidence channel for every try: it timestamps every USB (dis)connect.

About
: walleye-bootimage


<a id="walleye-fastboot-reboot-stays-in-fastboot-causes-ranked"></a>
### walleye-fastboot-reboot-stays-in-fastboot-causes-ranked

Date
: 2026-11-23

Brief
: fastboot reboot stayed in fastboot 240 s: ranked (a) our PMIC reason byte persists, (b) bootloader rule, (c) slot state, (d) USB; smallest try: fastboot reboot twice, timed

Question
: Why did 'fastboot reboot' leave the phone in fastboot for 240 s after our kernel reached the bootloader by RESTART2 (rerun 7), and what is the reliable last leg?

Found
: Kept facts (rerun 7, run log and out): stage 1's kernel took the phone to fastboot by RESTART2 'bootloader'; fastboot listed it, current-slot b = start; `fastboot reboot` was sent (log clock 10:24:36; the row's 10:21:16 is another clock); check 22 failed at 10:28:37, 240 s later, the host saying the phone was in fastboot. Slot flags, GPTs and boot chain equal after. The after-stop way back (lab.rs way_back: in fastboot it sends `fastboot reboot` again, then shell legs) brought Android home; its own lines were not kept, so the number of resets and the time it took are NOT KNOWN YET (the row's 'up about 10:34' is an uptime estimate).
Public source (generic LK, Google/CAF; walleye's bootloader is closed, its being LK-derived is NOT KNOWN YET): fastboot reboot = reboot_device(0), reboot-bootloader = reboot_device(FASTBOOT_MODE), continue is a separate command that boots the active slot without a reset. LK reads the IMEM restart word and zeroes it at once; it reads PON_SOFT_RB_SPARE and scrubs only bits 7:5 (value & 0x1f). Our byte (mode-bootloader 2 at shift 1 = 0x04, bit 2) lies outside bits 7:5, and the PMIC register lives through warm and cold resets; only if walleye's bootloader scrubs it too does it clear.
Ranking: (a) the reason our RESTART2 wrote persists and sends the next reset(s) back to fastboot - FIRST: it explains why the phone was in fastboot after a reset that Android's own reboot would not have sent there, and an LK-style scrub that is one boot late would also explain why a second `fastboot reboot` (after-stop way back) worked; against it: the after-stop count of resets is unmeasured. (b) fastboot reboot re-enters fastboot after a bootloader-requested entry as a bootloader rule - SECOND: indistinguishable from (a) by the rerun alone; the public LK has no such rule. (c) slot or retry state - THIRD, weak: flags equal before and after, b successful yes, and the stage 1 run flashed nothing; but retry 0 is not excluded for the slot the bootloader would pick. (d) USB or timing - LAST: 240 s of the host seeing a listed phone is not a late enumeration.
The tries, each read-only or RAM-only, one phone excursion each: (1) the same excursion, at fastboot send `fastboot continue` instead of `reboot`: Android within 240 s = the last leg that needs no reset, and if it also fails the cause is not the register (b/c/d). (2) the same excursion with `fastboot reboot` twice, each timed: Android only after the second = (a) with a one-boot-late scrub (and the way back's last leg is 'reboot twice'); both stay in fastboot = (b) or (c). (3) read PMIC PON_SOFT_RB_SPARE (0x88F) from our kernel before the RESTART2 and once more on the next boot of our image after a 'fastboot continue'/reboot (regmap read, no write): the byte 0x04 present after the first reset = (a) proved. Order: (2) first: it needs no new tool and its two timings settle (a) vs (b)/(c); then (1). The reliable last leg known to work today: a second `fastboot reboot` (what the after-stop way back did), untimed.

Sources
: src-aosp-lk-aboot,src-lk-qcom-reboot-mode-scrub,src-wahoo-qpnp-power-on,src-mainline-qcom-pon,src-wahoo-msm-poweroff

About
: walleye-bootimage

Material
: research/walleye-display-s6e3fa5/2026-11-23/


<a id="walleye-stage2-watchdog-prechecks-read"></a>
### walleye-stage2-watchdog-prechecks-read

Date
: 2026-11-23

Brief
: Kernel petting is in e337de53 and probes; stock bark 11 s/pet 10 s are Android's, not the bootloader's; our init's first echo ends kernel petting; bootloader timing NOT KNOWN YET

Question
: Does e337de53 already carry kernel-level watchdog petting and why would it fail; what does the stock fdt say; what does qcom-wdt do; how long does a kernel have?

Found
: ANSWERS, each with its line. Host reads and read-only adb on Android b (slot _b, root, nothing written, no reboot).
(1) THE MECHANISM IS IN e337de53. Image sha256 e337de53... (the file in walleye-build, unpacked with unpack_bootimg): its appended dtb has /soc@0/watchdog@17817000 compatible qcom,kpss-wdt, reg <0x17817000 0x1000>, interrupts <0 3 1> (SPI 3, edge rising), a clock (the sleep clock), no status, no timeout-sec. Kernel config of the tree's three .config (walleye-build out-ufsm, out-ufsm2, out-ufsroot; which one built e337de53 is not recorded: NOT KNOWN YET, all three agree): CONFIG_WATCHDOG=y, WATCHDOG_CORE=y, WATCHDOG_HANDLE_BOOT_ENABLED=y (line 5055), # WATCHDOG_NOWAYOUT is not set, QCOM_WDT=y (line 5095). The header's command line has panic=5 (not 'no panic=': the row walleye-stage2-slot-a-no-ssh-causes-ranked says none). PROBES: no kernel log of e337de53 or of stage 1 (c3373d71) keeps a qcom_wdt line (read.txt of rootfs-boots-20261123-101812 has none: NOT KNOWN YET for this image); the SAME driver and node in the earlier images do probe: /proc/iomem '17817000-17817fff : 17817000.watchdog', /proc/interrupts 'GICv3 35 Edge wdt_bark' (SPI 3 = 35), /sys/class/watchdog/watchdog0 under soc@0/17817000.watchdog (research walleye-first-fastboot-boot c2/z6/z7 read/, lab-material pmic-wdt-20261118-*), and dmesg 'watchdog: watchdog0: watchdog did not stop!' every time our init's echo closed /dev/watchdog. So address, clock, irq and probe are not the failure on this phone's kernel line.
(2) STOCK vs OURS (read on Android b: /proc/device-tree/soc/qcom,wdt@17817000): compatible qcom,msm-watchdog; reg 0x17817000 size 0x1000 (reg-names wdt-base); interrupts <0 3 0> and <0 4 0> (SPI 3 bark, SPI 4 bite, type 0); qcom,bark-time 0x2af8 = 11000 ms; qcom,pet-time 0x2710 = 10000 ms; qcom,ipi-ping, qcom,wakeup-enable, qcom,scandump-size 0x40000. Ours: same base and size, bark SPI 3 (type edge rising, as mainline dts use), no bite irq (mainline does not use it), clock sleep_clk (32768 Hz; the stock driver assumes WDT_HZ 32765). Register layout: the stock driver's WDT0_RST 0x04, EN 0x08, STS 0x0C, BARK 0x10, BITE 0x14 equals qcom,kpss-wdt's table (qcom-wdt.c reg_offset_data_kpss), so the layout fits. No field differs in a way that stops the driver.
THE 11 s / 10 s ARE THE ANDROID KERNEL'S, NOT THE BOOTLOADER'S: watchdog_v2.c lines 743-744 write bark = bark-time and bite = bark-time + 3 s (so 11 s / 14 s) and its probe enables the watchdog; the node says nothing about what the bootloader armed. What the bootloader arms before the kernel, and for how long, is NOT KNOWN YET: it is closed, the bootloader_log node (htc,bldr_log, two regions 0xa1300000 and 0xa1380000, 0x80000 each) cannot be read from Android (no /dev/mem). A SECURE watchdog (SCM_SVC_SEC_WDOG_DIS in the stock driver) is a second, separate possibility: the non-secure kernel cannot pet it.
(3) WHAT OUR KERNEL DOES (qcom-wdt.c v7.3, topic tree lines 346-351, 80-86; the coordinator's 331-333 are another tree): probe: if WDT_EN bit 0 is set (is_running) it calls qcom_wdt_start, which stops, then reprograms with OURS: timeout 30 s (min(max,30)), pretimeout 1 (an irq was found): bark 29 s, bite 30 s, enables, and sets WDOG_HW_RUNNING - so a bootloader-armed apps watchdog gets a FRESH 30 s from probe, its own times replaced. The core then pets it (watchdog_need_worker: timeout set, not active, hw_running) every timeout/2 = 15 s, UNTIL userspace activates it. A watchdog the bootloader did NOT arm is never armed by the driver: only an open of /dev/watchdog starts it (then bark 29 / bite 30).
THE CATCH, in our own init (build/initramfs-root/init, lines 57-65 and 86-93): its wait loop does 'echo > /dev/watchdog' once per second ONLY while the partition is not yet found. That echo OPENS the device (the core: activated, kernel petting stops), writes (a pet) and closes without the magic 'V' ('did not stop!' in every log): the watchdog is now ACTIVE with no worker, so from then on only userspace pets, 30 s per pet. The loop ends when the partition appears; between that last pet and the handover the init mounts, builds the overlay and copies busybox; after switch_root the pets exist only if someone runs /.walleye/hold.sh (the init writes it; nothing in this repository starts it: NOT KNOWN YET whether system_a's own init does). If the partition is found on the loop's first pass the device is never opened and the kernel's own petting goes on (if the watchdog was armed at all). So: kernel-level petting is IN the image, probes, and is not what fails; it covers only the time before our init first opens /dev/watchdog; after that the pets are the init's loop and hold.sh.
HOW LONG A KERNEL HAS: if the bootloader armed the apps watchdog: a fresh 30 s from our probe (a few seconds into the boot), then 15 s pets until the init's first open, then 30 s from each of the init's echoes. If it armed none, none until our open, then 30 s from the open. The bootloader's own time before probe: NOT KNOWN YET (bounded below by stage 1, where the same kernel needed about 12 s from the jump to ssh without a bite, and by the T3 try, where an unpetted node left the phone alive-class for 42 s).
FIT WITH RUN 7: reset about 35-40 s after the jump with bootreason watchdog fits 'init opened /dev/watchdog in its wait loop, the last pet came when the partition was found, nothing pets after the handover, bite 30 s later' as well as a bootloader-armed watchdog; but it does not explain why no gadget appeared in the first 12-20 s (stage 1's came about 12 s after the start). Either the kernel did not run well before the bite, or the Alpine side started late; the host's USB log is the only clock and shows nothing. The two readings tell apart by one thing the debug image already queued (walleye-stage2-debug-image) would show: a gadget and a pet from the first instant.
RECOMMENDED FOR THE TRY: (i) make the first act of our init a pet loop that lives for the whole boot (a background petter started before the partition wait, not inside it) and keep kernel petting out of the picture: after our first open the kernel stops anyway; (ii) leave the dts and the driver alone: they probe; (iii) do not assume bark 11 s: it is Android's. The first unknown it does not settle: whether a SECURE or PMIC watchdog bites instead (bootreason 'watchdog' is the bootloader's name for any of them): the debug image's USB and pet loop settle it by its own first 40 s.

Sources
: src-wahoo-msm-watchdog-v2,src-linux-qcom-wdt-v73,src-wahoo-msm8998-dtsi

About
: walleye-bootimage


<a id="walleye-android-b-kernel-build"></a>
### walleye-android-b-kernel-build

Date
: 2026-11-23

Brief
: Android b runs kernel 4.4.302-g113bd1cfa6f5 (Nov 28 2025), Android 11 RP1A.201005.004.A1, patch 2025-11-01, slot _b

Question
: Which exact kernel build does the Pixel 2's running Android b have?

Found
: Read over adb (root, read only, no reboot, nothing written; adbd put back to non-root). /proc/version: 'Linux version 4.4.302-g113bd1cfa6f5 (root@a5cc93997da5) (Android (12701618, +pgo, +bolt, +lto, +mlgo, based on r536225) clang version 19.0.1 (https://android.googlesource.com/toolchain/llvm-project b3a530ec6537146650e42be89f1089e9a3588460)) #1 SMP PREEMPT Fri Nov 28 18:19:37 UTC 2025'. ro.build.fingerprint: google/walleye/walleye:11/RP1A.201005.004.A1/6934943:user/release-keys. ro.build.version.release: 15. ro.build.version.security_patch: 2025-11-01. ro.boot.slot_suffix: _b. uname -a: 'Linux localhost 4.4.302-g113bd1cfa6f5 #1 SMP PREEMPT Fri Nov 28 18:19:37 UTC 2025 aarch64 Toybox'. Note: the fingerprint says Android 11 build RP1A.201005.004.A1 but ro.build.version.release says 15 and the kernel is dated Nov 2025: a custom Android 15 build on the 4.4.302 wahoo kernel, short commit 113bd1cfa6f5; not known yet which tree.

About
: walleye-bootimage


<a id="walleye-install-flash-boot-rehearsal-5-stops-at-check-8"></a>
### walleye-install-flash-boot-rehearsal-5-stops-at-check-8

Date
: 2026-11-23

Brief
: Stage 2 rehearsal 5 (debug image declared) stops at check 8: boot_a holds e337de53, not the stock backup 2a5cd3b2 nor the declared ec741a98; nothing written

Question
: Does the stage 2 rehearsal pass every step on main after PR 881 with ufs-root-booted-slot-debug declared?

Found
: Run twice from Android slot b (adb root, no reboot, nothing written, no flash/set_active/erase/oem). Checks 1-7 pass (battery; image ec741a98 whole, AVB footer verifies, root system_a; init gate accepts the slot; stored boot chain whole; adb slot suffix _b). Check 8 stops: boot_a read now is e337de53446aa98e4795e214648427e22b467b3ab39f2d208e201951ff4098f1 (the earlier stage 2 image, left by run 7), neither the stored stock backup 2a5cd3b20ef0da2b272d2dac460f868d4764d8bdb8cb426d62eee568f1344fb5 nor the declared image ec741a98476c6b59d1e3875d9604ad225ca1cc7c2b9d9a81f320bc5ea556ed5d: 'the flash could not be undone'. Checks 9 onward not reached. Not patched: whether boot_a holding the previous stage 2 image counts as flashable-over (stock backup is on file) is a decision for the coordinator/builder, e.g. accept a declared list of known earlier images, or restore stock to boot_a first (a write, needs its own go). Phone left on Android slot b, adb device.

About
: walleye-bootimage


<a id="walleye-stage2-checks-should-they-exist"></a>
### walleye-stage2-checks-should-they-exist

Date
: 2026-11-23

Brief
: Of stage 2's 29 steps three assertions guard nothing (8 marker, 9 live content, 18 flashed-slot flags); fastboot and update_engine judge a slot by verification and counter, not prior content

Question
: Which of install-boot's 29 steps protect safety, and how do fastboot, update_engine and boot_control write a slot?

Found
: Table in research/walleye-bootimage/2026-11-23/stage2-checks-should-they-exist.md. Invariants: I1 other partitions untouched, I2 GPT only slot bits+CRC, I3 read-back, I4 way back + counter. fastboot flash asserts nothing of the target's old content and does not read back; update_engine marks the target unbootable first (download_action.cc l.199), verifies the target hash, sets active only after success: every flag state of the target is legal before the switch. Verdicts: DROP 8's marker refusal, 9's live-content assertion (keep backup-on-file), 18's flashed-slot flag assertion (keep Android slot's flags unchanged); RELAX 20, 29; the rest KEEP, 12 and 16 hardest. Flags 13/18/20/24 are the GPT bits 10/22/28 read: one nature two routes. Stops let through by asserting values of state the command changes. Not known yet: walleye ABL's vendor boot_control behaviour on set_active; stop 8's text.

Sources
: aosp-fastboot-cpp-android11,aosp-update-engine-download-action,aosp-update-engine-postinstall,aosp-update-engine-boot-control-android,aosp-boot-hal-bootcontrol,aosp-update-engine-fs-verifier,aosp-update-attempter-android

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-23/


<a id="walleye-stage2-state-model-table"></a>
### walleye-stage2-state-model-table

Date
: 2026-11-23

Brief
: Stage 2 state model walked offline over 32 start states after applying the keep/relax/drop table: only a slot Android runs from that is not good stops the command

Question
: Over every start state the command can meet, which steps stop, and is each stop wanted?

Found
: Harness: test the_state_model_walks_every_start_state_and_the_table_is_the_decision (tools/walleye-tries/src/flash_boot.rs) walks steps 8, 9, 12, 13, 14, 16, 18, 19, 20, way back and its flags over boot_a in {stock backup, an earlier image of ours (rehearsal 5's e337de53), declared, unknown bytes} x slot a in {stock, after one flash, after a failed boot (run 5's printed before-state), after a successful stage 2 (retry 7)} x slot b in {successful, not successful}. Flag states are those printed in research walleye-stage2-walk-by-state and run 5; boot_a shas are rehearsal 5's (walleye-install-flash-boot-rehearsal-5-stops-at-check-8). Before (with check 9 amended only for earlier images): 10 unknown-content states stopped at 9; slot b NOT successful passed all 20 (the hole: nothing asked whether the way back is good). Applied from research walleye-stage2-checks-should-they-exist: 8 the host marker is a note, not a stop; 9 records what boot_X holds (backup, declared, other), refuses only a missing or changed backup file; 18 asserts only that Android's slot, the current slot and every other flag are unchanged (the flashed slot's own flags are the bootloader's); 20 asks for current slot = new, new slot not unbootable, retry above 0; rehearsal flags-again is a note. Added: check 13 stops, nothing written, when the slot Android runs from is not successful or is unbootable (the way back; android_slot_is_a_safe_way_back). Now by test: 32 states (4 x 4 x 2); the 16 with b good pass (every boot_a content, unknown included), the 16 with b not good stop at step 13 (asserted). Row 9 also keeps a copy of boot_X when it holds unrecorded content (test unrecorded_boot_a_content_is_copied_before_the_flash_and_recorded_content_is_not). Not done: step 29 folded into 27 (a relax, not a state); steps 1-7, 10-11, 15, 17, 21-29 read no per-state content and are walked online only. Sources of each relaxed check: the research row and the AOSP lines it cites, named in the code comments (no SOURCES.toml format on main yet: item walleye-checks-name-their-sources). 322 tests, clippy 0, fmt, lpoco-attended check, rehearsal dry run 18 steps. No phone.

About
: walleye-bootimage


<a id="walleye-install-flash-boot-rehearsal-5-passed"></a>
### walleye-install-flash-boot-rehearsal-5-passed

Date
: 2026-11-23

Brief
: Stage 2 rehearsal 5 on main after PR 893 with the debug image declared: 18 of 18 passed, nothing written; boot_a holds an earlier image of ours, the stock backup is on file

Question
: Does the stage 2 rehearsal pass every step on main after PR 893 with ufs-root-booted-slot-debug (ec741a98) declared?

Found
: Run from Android slot b (adb root), 2026-11-23 17:07, nothing written (no flash, set_active, erase, oem). All 18 steps pass: image ec741a98 whole with AVB footer verified, init gate accepts the slot, stored boot chain whole; check 8 now says boot_a holds content not recorded here (e337de53, kept as a copy in lab-material) and the stock backup 2a5cd3b2 is on file and hashes to its record: the flash can be undone; 6 GPTs whole; fastboot agrees on slot b, the one flash would be boot_a; flags read twice; check 17 pstore-first read works (pstore empty, cmdline slot _b, bootreason reboot); chain as stored. Phone left on Android slot b, adb device. The stage 2 run (walleye-install-flash-boot-run) can be opened with an OUTCOMES paragraph in its note.

About
: walleye-bootimage


<a id="walleye-android-kernel-reference-matched"></a>
### walleye-android-kernel-reference-matched

Date
: 2026-11-23

Brief
: The phone's kernel 4.4.302-g113bd1cfa6f5 is LineageOS android_kernel_google_wahoo lineage-22.1, held read-only in the linux clone as remote android and a local tag

Question
: Which source tree and commit is the kernel the Pixel 2 runs on Android, and how is it held for reading?

Found
: MISMATCH with the item's text: android.googlesource.com/kernel/msm android-msm-wahoo-4.4-* does NOT hold it (android11 tip 52750b8f, 2020-08-04, SUBLEVEL 223; commit 113bd1cfa6f5 is in neither android10-release nor android11, and a short id cannot be fetched there). Matched how: the commit id in /proc/version (research walleye-android-b-kernel-build: 4.4.302-g113bd1cfa6f5, built Nov 28 2025) was asked of GitHub: LineageOS/android_kernel_google_wahoo commit 113bd1cfa6f5a688e605307df2cb3c0ae49c0b6b (LuK1337, 2025-04-20, 'mm, vmstat: Skip DMA in is_zone_first_populated()') is the HEAD of branches lineage-22.0 and lineage-22.1 (git ls-remote); its Makefile says 4.4 SUBLEVEL 302, as the phone prints. So the phone runs a LineageOS 22 (Android 15) kernel on the wahoo msm-4.4 tree. Held as: remote 'android' = https://github.com/LineageOS/android_kernel_google_wahoo.git in ~/Projects/linux-phone-oco/linux, fetch of ONLY refs/heads/lineage-22.1, tagopt --no-tags, pushurl 'no-push-reference-only' (a push is refused), local tag reference/android-walleye/4.4.302-g113bd1cfa6f5 on that commit; never pushed (ls-remote origin shows no reference/* tag), never merged. Read back: git log -1 on the tag; drivers/soc/qcom/watchdog_v2.c exists (Copyright 2012-2017 The Linux Foundation, GPL version 2 only, no SPDX line); drivers/watchdog/msm_watchdog.c does NOT exist; the walleye dts are under arch/arm64/boot/dts/htc/ (overlay-walleye-xa_xb_xc.dts, overlay-walleye-xd_xe_a.dts, dsi-panel-walleye-s6e3fa5.dtsi, msm8998-touch-walleye-xa/xd.dtsi, batterydata-walleye*.dtsi); 56631 files. Licence: COPYING GPL-2.0; per-file headers decide. RULE: findings cite android:PATH@113bd1cfa6f5, read with git show reference/android-walleye/4.4.302-g113bd1cfa6f5:PATH; nothing is copied without the file's licence read (decision 2026-11-23-walleye-reuse-android-kernel-gpl). Not known yet: whether Google's tree and this one differ in the watchdog driver (Lineage merges stable 4.4.x into Google's).

About
: walleye-bootimage


<a id="walleye-install-flash-boot-rehearsal-6-passed"></a>
### walleye-install-flash-boot-rehearsal-6-passed

Date
: 2026-11-23

Brief
: Stage 2 rehearsal 6 on main (9ec5118): 18 of 18 passed, nothing written; whole stdout and the slot flags kept as a captured fixture

Question
: What do the slot flags, the six GPTs and the init gate print on the phone now, as captured text for the offline walk and the sourced-checks gate?

Found
: 18 of 18 passed in 89 s, nothing written, phone on Android slot b. Flags read twice and equal (steps 12/13, in rehearsal-6-slots-before/again.txt): current b; retry a 0, b 0; successful a no, b yes; unbootable a yes, b no. Six GPTs (4096-byte sectors) equal before and after; entry counts sda 48, sdb 4, sdc 4, sdd 20, sde 8, sdf 8. boot_a holds e337de53 (stock backup 2a5cd3b2 on file, hashes to its record). Debug image's init says: names its root system_a; accepts the slot it is booted from. pstore empty after the excursion (up 0 min), bootreason reboot, sys bootreason bootloader, verifiedbootstate orange. Note: stdout prints no flag text at steps 12/13; the flags are in the kept slots files. Full stdout: rehearsal-6-stdout.txt; fuller material in ~/lab-material/walleye/install-boot-rehearsal-20261123-172447 (GPT dumps 540 kB each).

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-23/


<a id="walleye-stage2-run8-debug-image-kernel-runs-slot-suffix-missing"></a>
### walleye-stage2-run8-debug-image-kernel-runs-slot-suffix-missing

Date
: 2026-11-23

Brief
: Stage 2 run 8 (debug image ec741a98): the kernel RUNS on a normal boot, gadget and telnet up; the root init refuses: the bootloader passes no androidboot.slot_suffix

Question
: Does the debug image boot from the card on a normal boot (the four outcomes)?

Found
: Outcome 2: no ssh, but ping and telnet 172.16.43.1 answered (host saw usb 3-2 'Pixel 2 walleye (stage 2 debug init)' at 17:36:55, petters from 1 s, gadget bound at 1 s). /tmp/walleye-debug.log: walleye-ufs-root start, running slot suffix=[], 'refused: no androidboot.slot_suffix on the command line: the slot Android is on is not known, nothing is mounted'; hold 900 s then the phone resets itself. The bootloader's cmdline (run8-telnet-debug-read.txt) holds no androidboot.slot_suffix, nor any slot arg; androidboot.bootreason=reboot. So run 4 and 7's step 21 failure was the same refusal, not a dead kernel: the next fix is the image's cmdline or init (declare the slot: the flashed slot is the booted one, root=system_a is its own system) and step 3 of the procedure. The phone fell back to Android b by itself after the hold; battery 4375 mV, idle-android pass. watchdog sysfs listings had no identity/state files.

About
: walleye-display-s6e3fa5

Material
: research/walleye-bootimage/2026-11-23/


<a id="walleye-stage2-cmdline-budget-and-slot-sources"></a>
### walleye-stage2-cmdline-budget-and-slot-sources

Date
: 2026-11-23

Brief
: Our header command line is 149 characters now, 126 under the bootloader's cut; the init reads the slot from four sources and fails closed

Question
: How do we keep androidboot.slot_suffix from being cut off, and where else can the init read the slot?

Found
: From run 8's captured /proc/cmdline (1363 characters, ends mid-word) and Android b's line, the bootloader appends about 1087 characters after our header, so the header must stay under about 270; the matched header had dyndbg (200+) and androidboot.console. The new header is 149 characters: margin 126 (build check). Android's fs_mgr reads the slot from the command line, then the device tree (firmware/android/slot_suffix), then bootconfig; the init does the same and takes root=PARTUUID=0000NNNN (partition number to PARTNAME) only as a last resort that must agree. Closed source: the ABL's own cmdline buffer size is not published, so 1363 stays the measured fact. Tested in QEMU: root=PARTUUID alone, agreeing, disagreeing, naming a non-system partition, and bootconfig; the device-tree line against a property file with its NUL. Not tested on a phone.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-23/


<a id="walleye-install-flash-boot-rehearsal-7-passed"></a>
### walleye-install-flash-boot-rehearsal-7-passed

Date
: 2026-11-23

Brief
: Stage 2 rehearsal 7 with the rebuilt debug image a0a55cd0 declared: 18 of 18 passed, nothing written; boot_a holds ec741a98 (run 8's), stock backup on file; phone on Android b

Question
: Does the rebuilt debug image (short header cmdline, slot from four sources) pass every read-only step of stage 2 before the next run?

Found
: 18 of 18 passed in about 90 s on main caafbd7, nothing written, phone on Android slot b (adb _b). Image check 2 and the init gate check 3 pass (names its root system_a). Check 8: boot_a holds ec741a98 (run 8's image, not recorded as backup); stock backup 2a5cd3b2 on file and hashes to its record, so the flash can be undone. Six GPTs read twice, equal, whole. Flash target would be boot_a (command shown, not run). Android's own normal-boot cmdline carries androidboot.slot_suffix=_b plus the bootloader's words, bootreason reboot, sys bootreason bootloader. pstore empty, phone had just come back from the rehearsal's fastboot excursion (up 0 min). Boot chain as stored. Whole stdout kept: ~/lab-material/walleye/install-boot-rehearsal-20261123-190329/stdout.log. NOT the run: the go on walleye-install-flash-boot-run names ec741a98 only; go_decision needs the full sha256 a0a55cd060343d7acc1af07247c48b930789e2318afb77cfe31ea83acba25751 in the item row, so the run would refuse at check 6; not run, the go is the coordinator's.

About
: walleye-bootimage


<a id="walleye-stage2-run9-booted-alpine-cmdline-still-cut-no-slot-suffix"></a>
### walleye-stage2-run9-booted-alpine-cmdline-still-cut-no-slot-suffix

Date
: 2026-11-23

Brief
: Run 9 (a0a55cd0): kernel, init and Alpine root ran (telnet, sda22), but /proc/cmdline ends at androidboot.pk=g-pxl-p: no slot_suffix; step 21 refused

Question
: With the header cmdline shortened to 149 characters, does the bootloader's androidboot.slot_suffix arrive, and does the debug image boot from slot a?

Found
: Run 9, 2026-11-23 19:27-19:31, go open, phone Android slot b. Checks 1-20 passed: boot_a flashed and read back as the image, set_active a made, GPT read. Step 21: USB 19:29:22 'Pixel 2 walleye (stage 2 debug init)' (first boot, gone after 21 s), then 19:30:06 'Pixel 2 walleye (Alpine)'; read over telnet: pid1 /sbin/init, /dev/sda22 ro on /lower with an overlay root, pstore mounted. So kernel, init and root work (outcome 2 of the go note; the slot came from the last-resort root=PARTUUID source, root system_a). But /proc/cmdline is about 1136 characters and ends inside the bootloader's own words at 'androidboot.pk=g-pxl-p'; androidboot.slot_suffix=_a, which Android's own line carries after pk, is missing again. Our header words (149) are not the cause: the cut falls in the bootloader's appended words, so shortening the header cannot bring it. The procedure refused (kernel not booted with slot_suffix=_a) and its way back ran: Android back on slot b (adb ro.boot.slot_suffix _b); flags a retry-count 1 successful no, b successful yes. Nothing else written. Files: ~/lab-material/walleye/install-boot-20261123-192731 (new-slot-read.txt, host-usb-log.txt, gpt-before.txt, slots-*.txt). Next, the coordinator decides: accept the slot from root=PARTUUID or the DT firmware/android node as step 21's proof, or find what cuts the line.

About
: walleye-display-s6e3fa5


<a id="walleye-android-watchdog-read-fix"></a>
### walleye-android-watchdog-read-fix

Date
: 2026-11-23

Brief
: Android's apps watchdog is one non-secure WDT0 armed at pure_initcall with bark 11 s/bite 14 s and pet 10 s; no secure-wdog call at boot; what the bootloader arms is NOT KNOWN YET

Question
: What arms which watchdog in Android's walleye kernel, which bites, and what must a mainline kernel do (reading android:PATH@113bd1cfa6f5, no phone)?

Found
: READ from the local tree (tag reference/android-walleye/4.4.302-g113bd1cfa6f5, GPL-2.0, reuse allowed with authorship kept).
(1) android:drivers/soc/qcom/watchdog_v2.c@113bd1cfa6f5 (Copyright 2012-2017 The Linux Foundation; CONFIG_QCOM_WATCHDOG_V2=y in wahoo_defconfig:673). Registered as pure_initcall, so it runs before every device_initcall. Probe: kthread msm_watchdog (SCHED_FIFO max) created; init_watchdog_data: request bark irq (SPI 3, rising), configure_bark_dump (TZ regsave via SCM_SVC_UTIL SET_REGSAVE only when the dump table major version is 1, else msm_dump entries; its failure only means no register dump), then writes BARK = bark_time*WDT_HZ/1000 (WDT_HZ 32765), BITE = bark + 3*WDT_HZ, EN = BIT(EN) plus UNMASKED_INT_EN when qcom,wakeup-enable, RST = 1. It does NOT stop the watchdog first or read whether the bootloader armed it. Pet: a deferrable timer every pet_time wakes the kthread; with ipi-ping it first pings every other cpu (a cpu that does not answer = no pet = bark, bite 3 s later), then WDT0_RST = 1. A 12 s pet_observer only warns. Bark handler: msm_trigger_wdog_bite (BITE = 1 = immediate bite), panic fallback. Panic notifier: panic_timeout 0 = EN 0 (watchdog OFF), else bark/bite = (panic_timeout+10) s then RST. Suspend (suspend_noirq): RST = 1; with wakeup-enable it leaves EN set (the watchdog keeps running and its bark irq is a wake source), else EN = 0; resume re-enables and pets. The only secure-watchdog call is the sysfs 'disable' file: SCM_SVC_BOOT / SCM_SVC_SEC_WDOG_DIS (id 0x7) then EN = 0, written by userspace only; NOTHING in the boot path calls it and nothing pets any secure watchdog. So Android pets exactly one watchdog, the non-secure apps WDT0 at 0x17817000.
(2) DTS. android:arch/arm/boot/dts/qcom/msm8998.dtsi:2969 qcom,wdt@17817000: compatible qcom,msm-watchdog; reg 0x17817000 0x1000 'wdt-base'; interrupts <0 3 0>,<0 4 0> (bark, bite); bark-time 11000; pet-time 10000; qcom,ipi-ping; qcom,wakeup-enable; scandump-size 0x40000; no wdt-absent-base (so no cluster-1 watchdog disable); no qcom,userspace-watchdog (no user pet file). This equals what the prechecks row read from the live fdt. The walleye dts under arch/arm64/boot/dts/htc/ (overlay-walleye-*, BOARD_MUSKIE; msm8998-htc-common.dtsi, msm8998-htc-pm.dtsi) has NO watchdog node or override. PMIC: msm-pm8998.dtsi qcom,power-on@800 (qpnp-power-on) has pon_1 (power key), pon_2 (resin), pon_3 (kpdpwr+resin reset: s1-timer 6720 ms, s2-timer 2000 ms, s2-type DVDD_HARD_RESET); htc-pm.dtsi sets hard-reset-poweroff-type WARM_RESET and disables pon_1..3 (no key reports); qpnp-power-on.c has no PMIC-watchdog (PBS/PMIC_WD) ARMING code, only reads poff reasons ('Triggered from PMIC_WD', S3_RESET_PBS_WATCHDOG_TO). So in Android the kernel arms no PMIC watchdog; a PMIC watchdog (our pm8998_wdt node) is ours, not a thing Android has.
(3) HOW LONG A KERNEL HAS: the kernel side is 11 s bark / 14 s bite from the moment WDT0 is armed in pure_initcall, 10 s pets thereafter. From the source alone nothing can say what the bootloader armed or how long it gives the kernel: the sbl/xbl/abl code is proprietary and the bootloader_log regions are unreadable from Android. NOT KNOWN YET. Cheapest ways to show it (all read-only or RAM-only, queued for the keeper): read WDT0 EN/STS/BARK/BITE at the first instant of our kernel (earlycon-time register read, or a first-act read in init via /dev/mem if enabled) and compare to 0; on Android a cold boot with the driver's probe moved out is not possible, so the read from our kernel is the one.
(4) OURS AGAINST IT, field by field (our dt/msm8998-google-walleye.dts:96, node kpss-wdt): base/size equal; bark SPI 3 equal (type edge rising vs 0 = 'none'/hw default: the stock GIC takes the type from the driver's request, so rising is equal in effect); bite irq absent in ours (Android has it but its handler is not requested: the bite irq is only read by platform_get_irq, never used; equal); clock sleep_clk at 32768 vs 32765 (0.01%, irrelevant); no wakeup-enable: Android keeps the watchdog counting in suspend and uses the bark as a wake source, mainline qcom_wdt_suspend stops it (so a suspended mainline phone has NO apps watchdog: stricter on safety only if the bootloader's was armed and we stopped it); no ipi-ping (mainline has none; our pets come from the watchdog core's worker, which runs only if a cpu schedules: it covers a stuck scheduler, not a stuck other cpu); timeouts: ours 30 s (bark 29/bite 30, margin 1 s) against stock 11/14 (margin 3 s). Register layout equal (WDT0_RST 0x04, EN 0x08, STS 0x0C, BARK 0x10, BITE 0x14 = qcom_wdt reg_offset_data_kpss). Nothing differs in a way that stops the driver.
(5) THE FIX, as the smallest changes (the cause of the 35-40 s reset of run 7 is NOT proven by this reading, see walleye-stage2-watchdog-prechecks-read; these are what the source shows): (a) FIX-1, dts only: add timeout-sec = <30>; keep the node (already equal to Android in address/irq); no code reuse needed. (b) FIX-2, init: pet from the first instruction, as one process that lives to switch_root and is inherited (Android's equal is the kernel kthread, which does not depend on userspace at all): this is the mainline-faithful move because /dev/watchdog open and no V close arms a no-worker watchdog (prechecks row (3)). (c) FIX-3, optional kernel: the Android model is a kernel-side pet that does not stop when userspace opens: mainline equivalent = CONFIG_WATCHDOG_HANDLE_BOOT_ENABLED plus userspace never opening the device (then the core pets it forever), i.e. do not touch /dev/watchdog in the init at all when the bootloader's watchdog was running; based on android:watchdog_v2.c@113bd1cfa6f5 (idea only, no copy). (d) FIX-4, only if the first read of WDT0 shows it armed: reuse of the stock init sequence is not needed, qcom_wdt_start already rewrites bark/bite. (e) NOT to be reused: the panic notifier setting EN 0 when panic_timeout is 0 (it would hide a stuck boot; ours has panic=5) and the SCM disable (no secure watchdog proven).
(6) NOT KNOWN YET: what the bootloader arms and for how long (a read of WDT0 at the kernel's first instant would show it, no change to the phone); whether any secure watchdog exists (the stock driver's disable path suggests TZ has one, but Android never pets or disables it at boot, so it is either off by default or armed with a long time: it cannot be what bites a kernel in 35-40 s, a reading only, not proven); the first-instant state of the WDT0 EN register under our kernel.

Sources
: android-wahoo-lineage-watchdog-v2

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-23/


<a id="walleye-stage2-step21-slot-source-built"></a>
### walleye-stage2-step21-slot-source-built

Date
: 2026-11-23

Brief
: Step 21 now reads WHICH slot booted: androidboot.slot_suffix, else root=PARTUUID through the root disk's GPT, else the device tree; equal to fastboot's current-slot; run 9's text passes

Question
: Can step 21 accept the booted slot from what the bootloader supplied when the bootloader cuts the command line before androidboot.slot_suffix (run 9)?

Found
: Built in tools/walleye-tries/src/flash_boot.rs (booted_slot, header_has_no_root, the step): every source that answers is read, they must agree and equal the slot the switch made current (fastboot's current-slot in slots-after-switch.txt); none, two that differ, a header command line with root=, a PARTUUID naming no system_a/system_b entry: refused; new-slot-source.txt records which source answered; the GPT is saved before any refusal. Tests from run 9's printed text (fixtures stage2-run9-new-slot-read.txt, -android-gpt-sda.txt, -slots-after-switch.txt; material ~/lab-material/walleye/install-boot-20261123-192731): the step test failed on the old code with run 9's own refusal and passes now; root=PARTUUID 0x16 = entry 22 of sda = system_a. 332 tests, clippy, fmt, lpoco attended check --host, the procedure's --dry-run pass. NOT KNOWN YET: what this phone's /proc/device-tree/firmware/android/slot_suffix prints (the device-tree tests give AOSP's _a as a rule test only); the rehearsal and the run are the keeper's.

About
: walleye-bootimage


<a id="walleye-stage2-walk-step21-table"></a>
### walleye-stage2-walk-step21-table

Date
: 2026-11-23

Brief
: The four-state walk reaches step 21 and the way back: 16 of 32 states pass, 16 stop at step 13; the DT slot_suffix and the new slot's GPT have no captured sample

Question
: Does the offline walk over every start state reach step 21 (run 9's captured text), the new slot's GPT check and the way back, and what in them is not sourced yet?

Found
: The table test (tools/walleye-tries flash_boot.rs, the_state_model_walks_every_start_state_and_the_table_is_the_decision) walks boot_a (stock, earlier image, declared, unknown) x slot a flags (stock, after one flash, after a failed boot, after a successful stage 2) x slot b successful (yes/no) = 32 states, now through step 10 (GPT read), 21 (new slot boots, its slot is read), 22 (GPT changed only by the switch), the way back and its flags.
Result: the 16 states with slot b successful pass; the new slot is read from root=PARTUUID, which names slot a, on run 9 own text (fixtures/stage2-run9-new-slot-read.txt; androidboot.slot_suffix absent). The 16 with slot b not successful stop at step 13, the steps after it unreachable. A mutation of the expected slot (a to b) fails the test, so the answer is read, not assumed.
Not sourced yet, said by tests: (1) this phone /proc/device-tree/firmware/android/slot_suffix is printed nowhere (run 9 read predates the dt-slot section); the walk answers without it and a test fails the day the fixture gains the section. (2) the GPT of the new slot was never read (run 9 stopped at step 21 source check): step 22 is tested on nothing changed against the Android read only. A read-only keeper read of both would source them; not queued here (the item allows either).
Stand-in phone: the repeat harness plus an ssh printing run 9 text and sda GPT, taking the reboot tool and listing the phone in fastboot; fastboot reboot leaves fastboot. Steps from Android back on (partitions, boot chain) need lab scripts and are not in the walk.

About
: walleye-bootimage


<a id="walleye-stage2-run10-step21-passes-check22-cross-disk-xbl"></a>
### walleye-stage2-run10-step21-passes-check22-cross-disk-xbl

Date
: 2026-11-23

Brief
: Run 10 (a0a55cd0): step 21 passes (slot _a from root=PARTUUID = current-slot, ssh as root); check 22 stops: sdb holds only xbl_a, its A/B partner xbl_b is on sdc

Question
: With step 21 taking the slot from root=PARTUUID/DT, does the whole command pass, and is the phone's DT slot_suffix present?

Found
: Run 10, 2026-11-23 20:12-20:17, go open (to 22:07), image a0a55cd0 only. Before: adb root on Android b: /proc/device-tree/firmware/android has no slot_suffix (only compatible, name, phandle, vbmeta/), so on this phone the DT is NOT a slot source; ro.boot.slot_suffix _b. Setup note: build/ artifacts (image, walleye-reboot) are not in a fresh worktree; copied from ~/Projects/walleye-build, sha equal to device.toml's (a0a55cd0..., fd73925b...). Checks 1-20 passed (boot_a already held the image, flash a no-op, set_active a). Step 21: USB 20:14:06 debug init (21 s), 20:14:50 'Pixel 2 walleye (Alpine)'; log: booted slot _a from root=PARTUUID (answered: root=PARTUUID: _a), equal to fastboot's current-slot; /dev/sda22 ro under the overlay; cmdline carries root=PARTUUID=00000016-..., still cut at androidboot.pk=g-pxl-p (no slot_suffix). Check 22 (GPT changed only by the slot switch): sda passes (42 entries' slot bits and type GUIDs, CRCs right); stops at sdb: 'primary: the slot bits of xbl_a changed and it has no A/B partner'. READ: sdb holds only xbl_a and sdc only xbl_b (decoded from gpt-before/new-slot: the type-GUID bytes differ at the same offsets on both disks), so the bootloader's set_active flipped the xbl pair across two disks, which is what an OTA switch does; the checker pairs a/b within one disk, so it refuses the cross-disk pair. Not changed after the stop; the fix is a checker pairing across disks, for the builder, with a test on this captured text. Way back: ran after the stop (RESTART2, fastboot reboot leg 1); phone on Android, ro.boot.slot_suffix _b, boot_completed 1; flags before: a retry 1 successful no, b successful yes. Files: ~/lab-material/walleye/install-boot-20261123-201216 (new-slot-read.txt, new-slot-source.txt, host-usb-log.txt, gpt-before.txt, gpt-new-slot.txt, slots-*.txt); whole stdout in the keeper's build log stage2-run10.log.

About
: walleye-display-s6e3fa5


<a id="walleye-check22-pairs-by-name-across-disks"></a>
### walleye-check22-pairs-by-name-across-disks

Date
: 2026-11-23

Brief
: Check 22 pairs A/B entries by name across the six disks (xbl only across disks); run 10 and all 8 other readable captures pass, one-half and data changes fail

Question
: Does a checker that pairs A/B partitions by name across disks accept run 10's boot-LUN switch and every earlier capture, and refuse a doctored one?

Found
: gpt_switch_only_across pairs by name per copy over all disks; only the xbl_ family may pair over two disks (review: any other name pairs on its own disk). Run 10 passes (44 slot-bit entries, 42 GUID swaps; xbl_a/xbl_b have equal GUIDs and exchange attribute bytes across sdb/sdc). Sweep (check22-sweep.txt): 9 pairs pass, 3 ufs-* folders are not GPT dumps (skipped). Doctored fail: one xbl half alone, an LBA or name byte on sda/sdb/sdc/sdf, reordered or missing disks, a non-xbl pair split over disks. Known and kept: a one-sided slot-bit change of a same-disk pair passes (the 'read after return' capture, 1 entry); review item to decide: refuse duplicated A/B names outright. Boot chain content is check 29's read-back, unchanged. No phone touched.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-23/


<a id="walleye-stage2-run11-all-29-steps-passed"></a>
### walleye-stage2-run11-all-29-steps-passed

Date
: 2026-11-23

Brief
: Stage 2 run 11 (image a0a55cd0): all 29 steps passed - our kernel and Alpine root boot from the phone's own storage on slot a, the way back brings Android b home

Question
: Does the debug image boot from boot_a on the phone's storage, and does the one command return to Android with GPT, flags and boot chain as stored?

Found
: Run 11 under the coordinator's go: checks 1-6 pass; step 21 booted slot _a from root=PARTUUID (equal to fastboot current-slot), /dev/sda22 mounted read-only under the overlay, ssh login; check 22 (PR 930, pairs by name across six disks) passed: 44 entries' slot bits and 42 type GUIDs changed, CRCs right, nothing else; way back by RESTART2 then set_active b; checks 24-29 pass: Android b current, GPT after differs by 0 entries, boot chain read again equals the stored set. Stage 2 is done for the debug image; next is the production init (petter first, no telnet). Two stops before the run, phone untouched: the image and walleye-reboot are untracked build outputs missing from a fresh worktree - linked build/images/ to ~/Projects/walleye-build (check 2/4 verify the hash themselves); a gap for the item that builds the worktree.

About
: walleye-display-s6e3fa5


<a id="walleye-install-flash-boot-rehearsal-8-passed"></a>
### walleye-install-flash-boot-rehearsal-8-passed

Date
: 2026-11-23

Brief
: Stage 2 rehearsal 8 with the production image b74af863 declared: 18 of 18 passed, nothing written; boot_a holds the debug image a0a55cd0, stock backup on file; phone on Android b

Question
: Does the read-only rehearsal pass with the production image declared (init gate, header cmdline under budget, AVB footer, boot_a content, stock backup, GPTs, boot chain)?

Found
: Read only on main c42e8d9 (after PR 938): no flash, set_active, erase or oem verb. All 18 checks passed with [images.ufs-root-booted-slot-production] declared (sha256 b74af863e4b49e2b3ff6e656c2f9ba3b92033b1e0f74063c3c2d47b81c83d570; the file via build/images, a link to ~/Projects/walleye-build, an untracked build output whose sha equals device.toml's). The image names root system_a; the init accepts the slot; adb slot _b; boot_a holds a0a55cd0 (run 11's debug image); stock backup 2a5cd3b2 on file and hashing to its record; 6 disks' GPT read twice and equal; boot chain equals the stored set; the flash would be fastboot flash boot_a with the production image (shown, not run). Phone ends on Android slot b. A first try stopped at check 2 because build/images was linked to walleye-build/images; the right link is ~/Projects/walleye-build itself. Whole stdout in rehearsal-8-stdout.txt.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-23/


<a id="walleye-stage2-run12-production-image-all-29-passed"></a>
### walleye-stage2-run12-production-image-all-29-passed

Date
: 2026-11-23

Brief
: Stage 2 run 12 with the production image b74af863 (petters first, no telnet gadget, short cmdline): all 29 steps passed; ssh answered on the new slot; phone back on Android b, boot chain as stored

Question
: Does the production image, with no debug gadget, boot from the phone's own storage on the new slot and does the way back return to Android b?

Found
: install-boot-on-the-pixel-2.rs under the coordinator's go ran 2026-11-23 22:05-22:2x: 'all 29 steps passed'. Flash of boot_a with b74af863 read back whole (check 16: no other boot/dtbo/vbmeta changed); set_active a gave current slot new with tries left (20); step 21 the new slot booted from the card and the lab logged in by ssh; GPT changed only by the slot switch (22, 28: 0 slot-bit/type-GUID diffs on 6 disks, CRCs right); way back set_active b, Android b current (24, 26); boot chain equals the stored set (29). Phone on Android slot b by adb afterwards. Whole stdout kept in the keeper's build dir run12/stdout.txt.

About
: walleye-bootimage


<a id="walleye-wifi-needs-the-modem"></a>
### walleye-wifi-needs-the-modem

Date
: 2026-11-23

Brief
: Wi-Fi on the WCN3990 is a QMI client of the modem's WLFW service: walleye-wifi-wcn3990 cannot be proven before the modem runs (walleye-modem-mss-proof)

Question
: What must run before ath10k snoc can scan on the Pixel 2, and does walleye-wifi-wcn3990's blocked_by list say so?

Found
: Read in the kernel clone (linux-phone-oco/linux, 2e6c6521df86): msm8998.dtsi wifi@18800000 is qcom,wcn3990-wifi (disabled, memory-region wlan_msa_mem, no-msa-ready-indicator); drivers/net/wireless/ath/ath10k/qmi.c sends QMI_WLFW_MSA_INFO/MSA_READY/BDF_DOWNLOAD requests, so ath10k talks over qrtr to the WLFW service that the modem hosts; snoc.c ath10k_snoc_modem_notify waits for the modem's running event. So the item needs remoteproc_mss running (walleye-modem-mss-image, walleye-modem-mss-proof, both open), qrtr, and the board data file; the 2026-11-23 slpi decision deletes wlan_msa_mem, which this item must restore as the phone's own block. The item's blocked_by (ufs-readonly, dmesg-clean, both done) left out the modem, so the ready query shows it ready though it is not buildable. Not measured: the phone's wlan_msa_mem address and the firmware file names, to read from its own dtbo.

About
: walleye-first-fastboot-boot


<a id="walleye-ufs-try-2-run-4-no-powersave-governor"></a>
### walleye-ufs-try-2-run-4-no-powersave-governor

Date
: 2026-11-23

Brief
: UFS try 2 run 4 (ramped, pinned): stopped at step 16 before any load - devfreq 1da4000.ufshc offers only userspace and simple_ondemand, no powersave; Android b back

Question
: Does the ramped 64/256/1024 MiB read with the devfreq governor pinned to powersave show where the shell goes silent?

Found
: No load ran. Checks 1-15 pass: UFS_HW_VERSION 3.1.0, PHY table 3.1.0, 6 disks, sda 45 partitions, idle HS_GEAR1 2 lanes 50 MHz, GPT hash in the image 6cd7e48c...0174 (differs from runs 1-3's 2de02f2b: the slot switch of stage 2 changed the GPT, to be read again, not a write by this try). Step 16: devfreq node 1da4000.ufshc is there, governors userspace and simple_ondemand only; the run stopped before any load as the item's outcome says. Nothing written. Way back ran, phone on Android slot b by adb. GPT-after not compared: the run stopped before its own check, so not known yet. Next read: the devfreq node's available_frequencies, min_freq and max_freq, to pin low with userspace (set_freq = min) - a procedure change for the coordinator. Log ~/lab-material/walleye/ufs-try2-run4-ramped.out.

About
: walleye-first-fastboot-boot


<a id="walleye-ufs-hold-the-clock-read"></a>
### walleye-ufs-hold-the-clock-read

Date
: 2026-11-23

Brief
: Hold low = devfreq userspace governor + set_freq 50 MHz (or max_freq clamp); clkscale_enable=0 holds HIGH on both; scale-down drops the link to HS-G1

Question
: How is the UFS clock held low on our kernel and on Android's, before the ramped try's pin is amended?

Found
: Our config has userspace and simple_ondemand only (no powersave): step 16 asked for a governor nobody read. clkscale_enable=0 scales UP to max on both mainline v7.3 and Android 4.4.302 (init.walleye.rc writes it 0 at init, 1 at boot_completed): neither has a hold-low switch. Without an OPP table, ufs-qcom freq_to_gear returns DONT_CHANGE so ufshcd takes the legacy path: scale-down sets the link gear to clk_scaling.min_gear = HS-G1 (a power-mode change, core 50 MHz, unipro 37.5 MHz), not 'gear stays 3'. The way: echo userspace > governor; echo 50000000 > userspace/set_freq (or max_freq=50000000 on both trees); read back cur_freq, power_info/gear (3 then 1), dmesg for 'failed to scale'. Amend step 16 so; do not add powersave to the config. Not known yet: whether the HS-G3 to G1 PMC succeeds on this card; the phone's devfreq node and power_info paths; Lineage init.walleye.rc whole. Detail: research/walleye-bootimage/2026-11-23/ufs-hold-the-clock-read.md

Sources
: src-ufs-mainline-v7-3-ufshcd,src-ufs-lineage-wahoo-4-4-302

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-23/


<a id="walleye-cmdline-tail-cut-cause-read"></a>
### walleye-cmdline-tail-cut-cause-read

Date
: 2026-11-23

Brief
: The lost tail is one block of the ABL's code, not a length cut; header root= refuted; cause not known yet; ranked candidates with a RAM-only try

Question
: What cuts the bootloader's command line after androidboot.pk=g-pxl-p, losing slot_suffix, want_initramfs, rootwait, ro, init=/init and force_normal_boot?

Found
: COUNTED from captured text: Android b's line (android-b-cmdline-and-boot-props.txt) puts, after androidboot.pk=g-pxl-p, exactly six words in a fixed order: slot_suffix=_b want_initramfs rootwait ro init=/init androidboot.force_normal_boot=1. Run 8 (header ~377 chars, line 1364) and run 9 (header 149, line ~1136) lose all six, at the same word, though the totals differ by ~228 = the header difference: so it is NOT a buffer or length limit (a limit would cut at the same total, not the same word); everything BEFORE pk (verifiedbootstate=orange, keymaster, root=PARTUUID, bootdevice, serialno, boottime, baseband, panel, ..., pk) is present and equal. FROM SOURCE (CAF ABL UpdateCmdLine.c, generic, not the Pixel's closed build): the slot suffix, the initramfs word (skip_initramfs there; want_initramfs on the Pixel), ' rootwait ro init=/init' and the root path are appended in ONE conditional block after all other words, guarded by multi-slot boot and by NOT finding 'root=' in the header command line; so a block skipped whole gives exactly the symptom (all words after the last unconditional one, gone together). The Pixel's build differs (it puts root=PARTUUID early and force_normal_boot last), so the generic guard is a pointer to the SHAPE, not the proof. REFUTED by reading: (a) 'header contains root=': device.toml:103 header is 'clk_ignore_unused ignore_loglevel panic=5 androidboot.hardware=walleye androidboot.console=ttyMSM0 androidboot.dtbo_idx=3', no root=; the ABL's own root=PARTUUID is in the line (run 10); (b) a size limit (above); (c) a kernel-side cut (arm64 COMMAND_LINE_SIZE 2048, /proc/cmdline 1136). Not read: the Pixel ABL itself (closed), libavb: avb_slot_verify's own appended words (androidboot.vbmeta.*) are absent from Android b's line too (DT vbmeta node instead), so AVB state does not explain the difference by itself. RANKED CANDIDATES for what makes the Pixel's block be skipped: 1. the boot slot's state: Android b is the slot marked successful, ours is slot a just switched to with retry 1 and successful no (runs 8, 9; the slot suffix, initramfs and force_normal_boot words may be added only for a slot the ABL treats as normal); 2. the image: header v0 fields (ramdisk present, dtb appended, os_version, a footer 'algorithm NONE' by avbtool 1.4) vs Android b's boot image; 3. the boot path (a normal boot of a flashed slot, which is all we have tried). SMALLEST CHECKS, no phone change beyond what the procedure already does: (A) READ ONLY: run 10 and run 12 captured the line for slot a after it was marked successful? run 12 ended with ssh on the new slot: read its /proc/cmdline from run12/stdout.txt (keeper's build dir): if the tail is present once the slot is marked successful or the retry count is up, candidate 1 stands; (B) RAM ONLY: fastboot boot of the same production image with Android b's own 299-char header words and no change to flags: tests the header (candidate 2) without flashing; (C) the stock boot_a image booted from slot a with flags as in run 9 (the way back already does the slot switch): a full line there kills candidate 2. Whether image-avb-footer-in-rust is the fix is NOT known yet: no read shows the ABL checks the footer for this block; it is worth building only if (B)/(C) point at the image. Step 21 already accepts the slot from root=PARTUUID, so this item blocks nothing.

Sources
: src-caf-abl-updatecmdline,src-magisk-skip-initramfs,src-avb-readme

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-23/


<a id="walleye-cmdline-tail-cut-candidates"></a>
### walleye-cmdline-tail-cut-candidates

Date
: 2026-11-23

Brief
: The cut is not length, header or footer; it travels with flashed normal boot on slot a (every cut line is slot a, every whole line slot b); three RAM-or-flash checks tell the candidates apart

Question
: What cuts the bootloader's command line after androidboot.pk=g-pxl-p?

Found
: Cause not proven; the bootloader is closed and not read. Counted from captured lines (cmdline-cut-cause-evidence.md): cut lines are 1122 and 1136 characters while whole lines reach 1393 and 1401, so not total length; headers of 135, 149 and 373 characters all cut at the same word, and the bootloader's own words up to pk are 986 characters each time, so not our header; fastboot-boot images carrying the same AVB footer (algorithm NONE, avbtool 1.4) get the whole tail, so not the footer alone. What is left travels together in every capture: flashed normal boot, and slot a (all cut lines slot a, all whole lines slot b; no line with slot_suffix=_a was ever read from any image). Ranked candidates: (1) the normal-boot path on slot a drops the slot words for any image; (2) something in our image (header os version 15 / patch 2026-11 against stock 11 / 2025-11, kernel or ramdisk size, DTB) on the normal path; (3) the AVB-footer-as-fix idea (image-avb-footer-in-rust) is the weakest: the footer is the same on the whole-tail RAM boots. Smallest checks in cmdline-cut-checks.md: C1 fastboot boot with current slot a, C2 stock image on slot a, C3 our image with stock header fields. Consequence meanwhile: step 21 takes the slot from root=PARTUUID (run 12 passed that way); do not wait on slot_suffix.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-23/


<a id="walleye-stop-stage2-check-18-three-answers"></a>
### walleye-stop-stage2-check-18-three-answers

Date
: 2026-11-23

Brief
: Stage 2 check 18 (flags after flash): drop the flashed slot's flag assertion, keep Android's; written from one run's printed flags, no source

Question
: Should check 18 exist, how does Android handle a slot's flags on a flash, what let it through?

Found
: (a) Flashed slot: no (bootloader resets any of its flags; run 5 saw unbootable yes to no, retry 0 to 1); Android's slot and current-slot: yes (way back). (b) fastboot flash asserts nothing, set_active clears unbootable, update_engine marks the target unbootable first and sets active after verifying. (c) An expectation from one run's printed flags with no source; the rehearsal writes nothing; the repeat audit walked a successful repeat, not a failed boot. Table in stops-three-answers.md.

Sources
: aosp-fastboot-cpp-android11,aosp-update-engine-download-action,aosp-update-engine-boot-control-android,aosp-boot-hal-bootcontrol

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-23/


<a id="walleye-stop-stage2-checks-9-and-16-three-answers"></a>
### walleye-stop-stage2-checks-9-and-16-three-answers

Date
: 2026-11-23

Brief
: Stage 2 checks 9 and 16: both assumed a first run's state (boot_a stock, boot_a differs); keep backup-on-file and read-back, never a live-content or changed assertion

Question
: Should checks 9 and 16 exist, how does Android write a slot, what let them through?

Found
: (a) 9: only as backup-on-file hashing to its record; 16: keep read-back equals image and no other boot chain change, never require a change. (b) fastboot reads nothing of the target before and cannot read back; update_engine verifies the target hash after writing. (c) Both assumed the state of a first run; the rehearsal ran on a never-flashed phone; the question that catches them: what does this assert about a state the command did not create.

Sources
: aosp-fastboot-cpp-android11,aosp-update-engine-fs-verifier

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-23/


<a id="walleye-stop-stage1-check-17-three-answers"></a>
### walleye-stop-stage1-check-17-three-answers

Date
: 2026-11-23

Brief
: Stage 1 check 17: ext4 prints norecovery for noload (first spelling in the option table); the log line was lost as /dev moved before say(); stand-in typed, not printed

Question
: Should check 17 exist, how does the kernel print noload, what let both stops through?

Found
: (a) Yes, purpose stands (card ro, no replay, under overlay). (b) Lineage wahoo 4.4 fs/ext4/super.c l.1207-1208 lists norecovery first and token2str (l.1825) prints the first, so /proc/mounts can never say noload; mainline keeps both spellings. The log line stop: say() writes /dev/kmsg after mount --move /dev. (c) The stand-in MOUNTS line was typed from the option's spelling, not a phone's print (rootfs_boot.rs:1184); the log-line check trusted an announcement whose write path the init order cut.

Sources
: src-android-wahoo-kernel-ext4-super

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-23/


<a id="walleye-stop-pstore-reads-runs-4-and-7-three-answers"></a>
### walleye-stop-pstore-reads-runs-4-and-7-three-answers

Date
: 2026-11-23

Brief
: Runs 4 and 7 pstore reads: read yes, as the evidence channel for slot a no; a PMIC watchdog bite is a hard reset, ramoops comes back empty

Question
: Should the pstore read exist, how do Android and upstream use pstore, what let it through?

Found
: (a) The read: yes, free from Android; as the channel for a watchdog-reset slot: no. (b) ramoops survives warm, not cold reset; Android's kernel has PSTORE_RAM and init only mounts it (init.rc l.357-366); whether anything else reads it is not known yet. bootreason=watchdog survived both runs. (c) The decision to read pstore first ranked it without the reset kind measured; run 4's read came after a reboot had overwritten it; the host USB log was the free channel that told more.

Sources
: src-kernel-ramoops-doc,src-openwrt-ramoops-warm,aosp-init-rc-pstore,src-android-boot-reason

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-23/


<a id="walleye-stop-ufs-try-2-step-16-three-answers"></a>
### walleye-stop-ufs-try-2-step-16-three-answers

Date
: 2026-11-23

Brief
: UFS try 2 step 16 silent shell: keep the step, a 10 s silent read is a reading not a fail; nothing read says why the shell starves, not known yet

Question
: Should step 16's shell read fail the run, how do Android and upstream bear on it, what let it through?

Found
: (a) The load step yes; the 10 s state read as FAIL no (decision silent-shell-is-a-reading). (b) Nothing read bears on it; cause not known yet; cheap settle: gear read from a second channel before load, and the banner timestamps. (c) A 10 s timeout chosen with no measured time of the shell's answer under load; runs 1-2 logs kept only procedure lines, not the phone's text.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-23/


<a id="walleye-device-config-firmware"></a>
### walleye-device-config-firmware

Date
: 2026-11-23

Brief
: Firmware part of the wahoo config: modem set is on modem partition, adsp/slpi/venus/wlan/ipa/a540_zap on vendor_a /vendor/firmware; stock cmdline sets firmware_class.path=/vendor/firmware

Question
: Which firmware files do the modem, adsp, slpi, venus, wlan, ipa and GPU zap need, where do they live on the phone, and what do we already hold?

Found
: Read 2026-11-23 from ProjectElixir-Devices/device_google_walleye, branch udc, commit 603421fd (Elixir's tree, not Google's: Google's has no proprietary-*.txt). Read only; nothing copied into git.
1. proprietary-firmware.txt lists 13 A/B partition images from factory image RP1A.201005.004.A1 (Dec 2020): abl, aes, cmnlib, cmnlib64, devcfg, hyp, keymaster, laf, modem, pmic, rpm, tz, xbl. So the modem set (mba.mbn, modem.mdt/bNN) is on the modem partition, as our own dump showed; no adsp, venus or wlan image is a partition.
2. proprietary-files-vendor.txt puts the rest under vendor/firmware/ (the vendor_a partition): adsp.mdt+b00..b11, slpi_v2.mdt+bNN, venus.mdt+bNN+venus.mbn, bdwlan.* and bdwlan.bin, wlanmdsp.mbn, ipa_fws.*, a540_zap.mdt+bNN (GPU secure init), a540_gpmu.fw2, cpe_9340.* (WCD934x codec DSP), cppf.* and widevine.* (not needed), crbtfw21.tlv and crnv21.bin (Bluetooth), tas2557s_PG21_uCDSP.bin and tas2557s_uCDSP.bin (amp), Tfa98xx.cnt, drv2624.bin (haptics), synaptics_0.img and synaptics_1.img (touch).
3. The stock boot cmdline (research/walleye-bootimage/2026-11-23/stock-boot_a-header.txt) has firmware_class.path=/vendor/firmware: the firmware-reachable step is a rootfs that offers /vendor/firmware, or our cmdline naming where the files are.
4. What we hold in ~/lab-material/walleye (outside git): modem-2026-11-19 (modem_a/b, fsg, fsc, modemst1/2; build 2020-06-09), slpi-firmware-20261122, tas2557s_PG21_uCDSP.bin. NOT yet held: adsp, venus, bdwlan/wlanmdsp, ipa_fws, a540_zap, cpe_9340, Bluetooth files.
5. The Elixir list is the factory build of Dec 2020; the phone's own files are the authority for versions (our modem partition is the 2020-06-09 build): extract from the phone, use the list only as the names to look for.
Next: a read-only pull of vendor_a/firmware from the phone (keeper queue item walleye-vendor-firmware-pull). The audio, init.insmod, thermal, touch and Wi-Fi parts stay for their steps.

Sources
: src-projectelixir-device-google-walleye,src-google-device-wahoo

About
: walleye-device-config-sources-read


<a id="walleye-ufs-try-2-run-6-pin-reads-back-100mhz"></a>
### walleye-ufs-try-2-run-6-pin-reads-back-100mhz

Date
: 2026-11-23

Brief
: UFS try 2 run 6 (ramped, pinned): stopped at step 16 before any load - userspace governor set, set_freq 50 MHz read back as 100 MHz (max_freq 200 MHz); nothing written

Question
: Does the userspace governor with set_freq 50000000 hold the UFS host clock at 50 MHz on the matched image (PR 960 pin)?

Found
: Run 6 2026-11-24 00:10, matched image 461077869fb2 (full sha verified), go on walleye-try-ufs-match. Probe: UFS_HW_VERSION 3.1.0, PHY table 3.1.0, 6 disks, sda 45 partitions, GPT hash before 6cd7e48c...0174. Link read at check 11: HS_GEAR1 2 lanes, HIBERN8 (works, slow); check 15: gear HS_GEAR1, ACTIVE, clock 50000000 (the clock already at 50 MHz before the pin). Step 16: governor userspace, but the read-back after the write was clock 100000000 (max_freq 200000000), wanted 50000000: the pin refused BEFORE any load, as designed. Phone back on Android (adb). The GPT-after comparison was not made: the run stopped before load, read only. NOT KNOWN YET: why the clock reads 100 MHz after the write while 50 MHz one check earlier (set_freq not honoured, min_freq above 50 MHz, or devfreq re-evaluated between write and read) - available_frequencies and min_freq were not printed in the stop line; the next run must capture them. Also gear at this boot read HS_GEAR1 already, unlike runs 1-3 (HS-G3).

About
: walleye-first-fastboot-boot


<a id="walleye-ufs-try-2-run-5-pin-did-not-take"></a>
### walleye-ufs-try-2-run-5-pin-did-not-take

Date
: 2026-11-23

Brief
: UFS try 2 run 5: userspace governor set, set_freq 50 MHz did not take (cur_freq 100 MHz, max_freq 200 MHz); step 16 refused before any load; Android back

Question
: Does the userspace governor with set_freq 50000000 hold the UFS devfreq clock low on this kernel?

Found
: Run 5 (ramped, pinned by userspace, go with full sha): 3.1.0, PHY 3.1.0, 6 disks, sda 45 partitions, link HS_GEAR1 2 lanes HIBERN8 idle; before load gear 1 ACTIVE, clock 50000000. Step 16 read back governor userspace, cur_freq 100000000, max_freq 200000000, wanted 50000000: refused, no load ran. So the pin through set_freq does not hold (the clock sat at 100 MHz, not the 50 MHz that check 15 saw before). NOT KNOWN YET: available_frequencies (not in the log) and whether min_freq must be written. sda GPT hash before 6cd7e48c...0174 differs from runs 1-3 (2de02f2b...57cb): the after-hash was not taken (run stopped); read-only run, nothing written, but whether the disk or the hash method changed is not known yet. Phone on Android by adb. No second run without the coordinator.

About
: walleye-first-fastboot-boot


<a id="walleye-sda-gpt-hash-changed-after-stage-2"></a>
### walleye-sda-gpt-hash-changed-after-stage-2

Date
: 2026-11-24

Brief
: The sda GPT hash 6cd7e48c (runs 4, 6, 7) differs from 2de02f2b (runs 1-3, rootfs-boots 11-22): in time order it is stage 2's own change; one read from Android settles it

Question
: UFS run 7's keeper asked: the sda GPT hash before the try is 6cd7e48c...0174, runs 1-3 recorded 2de02f2b...57cb: did the disk or the hashing change?

Found
: COUNTED from the lab files: 2de02f2b is in runs 1-3 (ufs-20261123-080827 to -105319, 08:08-10:53) and the rootfs-boots runs of 2026-11-22; 6cd7e48c is in run 4 (22:46), run 6 (00:07) and run 7 (00:15) of the UFS try: the same value three times, all after stage 2. Stage 2 (install-boot-20261123-112709 to -220443, 11:27-22:04) flashed boot_a and set_active a then b: the bootloader itself changes slot a's attribute bits in sda's GPT (flash resets tries and successful: research walleye-stage2-flash-resets-flags-documented; switch: walleye-stage2-run11-all-29-steps-passed). The hash covers the first 6 and last 5 blocks of 4096 bytes of sda (ufs/load.rs:111), which hold the GPT headers, entries and their CRCs, so a flag change shows. So the change is stage 2's, between run 3 and run 4, and 6cd7e48c is stable after it. NOT counted: the stage 2 files hold raw hex of a different range, so 6cd7e48c was not recomputed from them; the same dd and sha256sum read from Android as root would show whether the debug image reads the disk as Android does. Queued: item walleye-gpt-hash-from-android-read, read only.

About
: walleye-bootimage


<a id="walleye-ufs-pin-100mhz-read"></a>
### walleye-ufs-pin-100mhz-read

Date
: 2026-11-23

Brief
: The pin's 100 MHz is the AXI clock's rounding of 50 MHz (mainline gcc-msm8998 has no 50 MHz entry), reported while clock scaling is idle-suspended; the pin is the low state, not a refusal

Question
: Why does 'userspace + set_freq 50000000' read back cur_freq 100000000 on our v7.3 kernel (runs 6 and 7), what does that mean for the link, and what must step 16 assert?

Found
: Read only, from our tree topic/ufs-match-android 0f3429f65ce4 (v7.3, the matched image's) and the local tag reference/android-walleye/4.4.302-g113bd1cfa6f5; runs 6 and 7 (lab-material ufs-20261124-000728, -001519) both read 'simple_ondemand, clock 50000000' before and 'userspace, clock 100000000' after, gear HS_GEAR1 before. No phone.
(1) The path. set_freq_store sets user_frequency=50000000 and calls update_devfreq -> devfreq_update_target, which only clamps to the node's min/max (50 MHz..200 MHz, the two OPPs ufshcd_devfreq_init adds from core_clk's freq-table-hz, since msm8998 has no operating-points-v2 so use_pm_opp=false): 50 MHz passes. devfreq_set_target calls ufshcd_devfreq_target, which FIRST overrides *freq = clk_round_rate(core_clk, 50 MHz) (ufshcd.c 1609-1612). core_clk is GCC_UFS_AXI_CLK, CLK_SET_RATE_PARENT on ufs_axi_clk_src, whose mainline table is 100/200/240 MHz - no 50 MHz - and rcg2 rounds up: *freq = 100 MHz. Then, if hba->clk_scaling.is_suspended (it is at idle: ufshcd_clk_scaling_suspend_work suspends scaling when a window ends with no requests), it warns 'clock scaling is suspended, skip' and returns 0 with *freq still 100 MHz (1620-1624). devfreq_set_target stores previous_freq = 100 MHz, and cur_freq_show prints previous_freq (ufs-qcom's profile has no get_cur_freq). Nothing in the hardware changed. Had scaling been active, scale_up = (100 MHz == max 200 MHz) is false, *freq = clki->min_freq = 50 MHz, scaling-not-required (already down): previous_freq 50 MHz. So 100 MHz is bookkeeping of the skipped request, not a clock change and not a refusal.
(2) The 50 MHz one check earlier is the same bookkeeping: the last real scale-down (simple_ondemand, scaling active) handed back min_freq. clki->curr_freq is also the requested min_freq, never clk_get_rate. The real core clock at the 'low' OPP on our kernel is 100 MHz always: clk_set_rate(core_clk, 50 MHz) sets the RCG's ceiling entry, 100 MHz. Android's clock-gcc-8998.c table has 50 MHz, so Android's low state runs core_clk at 50 MHz; ours at 100 MHz. A difference from Android, NOT KNOWN YET whether it matters to the silent load (not shown to).
(3) Android 4.4.302, the same two writes: its ufshcd_devfreq_target accepts only 0 (down) or UINT_MAX (up) and returns -EINVAL 'invalid freq' for 50000000; it registers no OPPs. So 'set_freq 50000000' FAILS on Android; the way there is set_freq 0. This corrects research walleye-ufs-hold-the-clock-read §4 ('on both trees'): the 50 MHz write is mainline's way only.
(4) Gear: on the legacy path the gear follows the scale-up/down state, not the number: scale-down sets clk_scaling.min_gear = HS_G1. The read 100 MHz is the low state, HS-G1 on this card (gear-before HS_GEAR1 in runs 6 and 7); it is not G3. Under userspace the governor keeps requesting 50 MHz, so when load resumes scaling (resume_work -> update_devfreq) the target is scale-down again: no scale-up while userspace holds 50 MHz.
What step 16 must assert: NOT cur_freq == 50000000 (it reads 100 MHz at idle by the rounding above, 50 MHz once scaling is active), NOT min_freq (the QoS floor, untouched by the write, proves nothing). Assert the setting that holds and the state it gives: governor reads 'userspace', userspace/set_freq reads 50000000, and power_info gear reads HS_GEAR1; cur_freq is printed and accepted as either the lowest OPP (50000000) or that OPP's rounding by core_clk (100000000), never 200000000. On a node without userspace (max_freq path), max_freq reads back 50000000 and the same gear.
The next run must capture, before the governor write, after it and after set_freq: governor, available_governors, available_frequencies, min_freq, max_freq, cur_freq, userspace/set_freq, trans_stat, power_info gear/mode/lane; dmesg AFTER the write (the 'clock scaling is suspended, skip' line proves this read directly - runs 6 and 7's dmesg.txt was taken at boot, before the write); and /sys/kernel/debug/clk/gcc_ufs_axi_clk/clk_rate where debugfs is mounted (NOT KNOWN YET whether it is in the run's ramdisk), which should read 100000000 at the low state.
NOT KNOWN YET: the warning line itself (not captured); the hardware clk_rate; whether the 100 MHz vs Android's 50 MHz core clock bears on the silence under load.

Sources
: src-mainline-v73-devfreq-core,src-ufs-mainline-v7-3-ufshcd,src-mainline-v73-gcc-msm8998-ufs-axi,src-lineage-wahoo-4-4-302-clock-gcc-8998,src-ufs-lineage-wahoo-4-4-302

About
: walleye-bootimage


<a id="walleye-ufs-try-2-run-8-pin-holds-shell-silent-at-256mib"></a>
### walleye-ufs-try-2-run-8-pin-holds-shell-silent-at-256mib

Date
: 2026-11-24

Brief
: UFS try 2 run 8 (pinned, ramped): step 16 passed (userspace, 100 MHz, HS_GEAR1); 64 MiB read fine, shell silent at 256 MiB, gear then not known yet; GPT before 6cd7e48c; Android back

Question
: Does the PR 975 pin (userspace governor, set_freq 50 MHz, core_clk rounds to 100 MHz) hold the link in HS_GEAR1 under the ramped read, and does the shell stay answering?

Found
: Run 8 of the matched image (sha 46107786...), one run of the go. 3.1.0, PHY table 3.1.0, 6 disks, sda 45 partitions, GPT hash before 6cd7e48c...0174 (as expected). Step 16 PASSED: governor userspace, set_freq 50000000 read back, cur_freq 100000000 (core_clk rounding), gear HS_GEAR1 lanes 2, scaling log 'clock scaling is suspended, skip'; pin-*.txt kept in ~/lab-material/walleye/ufs-20261124-010239. Ramp: step 1 (64 MiB) ended rc=0 in 1.1 s with the shell answering; step 2 (256 MiB): the 1.0 s sample was not answered in 30.3 s and the read did not end; the shell (172.16.43.1:23) then timed out; step 3 (1024) not started. Gear at the silence NOT KNOWN (no gear read was answered after the pin), so the silence is not shown to be the gear going to G3; with the pin holding at rest and scaling suspended, the silence under a larger read is not cured by the pin alone. GPT after and RAM log not known (shell dead); phone went back to Android b by itself. Also: the link read at step 11 took 172 s. Nothing written.

About
: walleye-first-fastboot-boot


<a id="walleye-ufs-try-leaves-the-bus-at-180s-every-run"></a>
### walleye-ufs-try-leaves-the-bus-at-180s-every-run

Date
: 2026-11-24

Brief
: In all four UFS runs the debug image leaves the USB bus exactly 180 s after it appears; run 8's ramp began 3 s before that: the 'silent shell' may be a timer, not UFS

Question
: Is the shell silence under the UFS read a reset caused by the load, or the phone leaving the debug image at a fixed time?

Found
: COUNTED from the lab host's journalctl -k (usb 3-2) and run 8's own files: the walleye banner shell appears and disappears 180 s apart in all four runs: run 1 08:08:59 to 08:11:59, run 2 08:53:50 to 08:56:50, run 3 10:53:49 to 10:56:49, run 8 01:03:10 to 01:06:10; the Android device (18d1:4ee7) follows 20 s after in each. Run 8: kernel uptime 177.3 s at the pin step (pin-scaling-log-after.txt, boot at 01:03:10 = 01:06:07), step 1 (64 MiB) ended in 1.1 s, step 2 (256 MiB) began about 01:06:09, and the phone left the bus at 01:06:10, 180 s after boot and about 1-3 s into step 2: the shell was not silent for 30 s, it was already gone; the link read at step 11 took 172 s, which ate the time. The 180 s is not in the debug init (HOLD_SECONDS=900, build/initramfs-root-debug/init:20) nor in the procedure's deadman (device_wait*3+300, ufs.rs:312): where it comes from is NOT KNOWN yet (the matched image's own init or cmdline, a fuse, the watchdog). Runs 1-3 were read as 'silent under sustained 2-4 GiB read': whether they too ended at 180 s with the read still running is NOT counted yet; the gear under load HS_GEAR3 of run 1-3 is from samples before the end. So the cause of the silence is NOT shown to be UFS, the gear or the clock; a fixed 180 s exit fits all four. Source files: ~/lab-material/walleye/ufs-20261124-010239/{pin-scaling-log-after.txt,ramp-result.txt}, journalctl -k of the host.

About
: walleye-ufs-match-android-z


<a id="walleye-ufs-180s-is-the-init-self-reboot"></a>
### walleye-ufs-180s-is-the-init-self-reboot

Date
: 2026-11-24

Brief
: The UFS runs' 180 s is the matched image's own init (z14's): it reboots after 90 beats of 2 s and has no hold; the 170 s idle link wait left every load 4-5 s before it

Question
: Where does the 180 s at which every UFS run left the bus come from, and what was each run doing at 180 s?

Found
: COUNTED, no phone. (1) The matched image (sha256 4610778...df5) unpacked read-only: its /init is byte-for-byte build/initramfs-mainline/init-z14; a subshell opens /dev/watchdog (qcom_wdt built in, opened in every run: no 'NO /dev/watchdog' line), pets it every 2 s and after 90 beats runs sync; reboot -f. The cmdline has no hold or 180. The init has no hold at all (grep -ci hold = 0): /tmp/hold is honoured only by init-late (decision 2026-11-19-walleye-late-probe-init-hold) and the root-debug init; the UFS procedure's hold-is-42 only proves the file was touched. (2) The petter starts at 1.6-1.7 s uptime in runs 1, 2, 3, 8; the load started 175.4-176.0 s after the gadget appeared in all four, and the bus left 4.0-4.6 s later: the 'silent about 4.5 s into the read' of runs 1-3 (research walleye-ufs-silent-under-load-causes-ranked) is the init's reboot, not shown to be UFS. (3) The link read took 171 s (run 3 log): the_link_is_read waits for HS-G3 up to boot.device_wait = 170 s, and the idle link reads HS_GEAR1 in HIBERN8, so it always waits the whole 170 s. (4) The smallest change is the procedure's, not the image's: read the idle link once, drop the hold claim, read the reboot deadline (petter start + 180 s) and refuse a ramp step that would cross it; the next run must show uptime at the load start against that deadline. Not known: the gadget-bind offset to the tenth of a second; whether the card is silent under load at all - no run has yet loaded it for more than 4.6 s.

Sources
: src-walleye-init-z14,src-walleye-ufs-procedure-link-read

About
: walleye-ufs-match-android-z

Material
: research/walleye-ufs-match-android-z/2026-11-24/


<a id="walleye-ufs-try-2-run-9-ramp-passes-at-hs-gear1"></a>
### walleye-ufs-try-2-run-9-ramp-passes-at-hs-gear1

Date
: 2026-11-24

Brief
: UFS try 2 run 9: pin held (HS_GEAR1, 100 MHz); 64, 256, 1024 MiB reads all rc=0, shell answered every poll, done by uptime 19 s; GPT equal 6cd7e48c; Android b back

Question
: Does the matched UFS image read the card under load, pinned (PR 975), when the procedure fits the image's 180 s self-reboot?

Found
: Run 9 (the one run of the reopened go): idle link read once (HS_GEAR1, 2 lanes); image deadline read 181.7 s; step 16 pin held (userspace, cur_freq 100 MHz, HS_GEAR1); ramp 64/256/1024 MiB every step rc=0, shell answered every poll, load ended at uptime 19 s, far inside the 180 s deadline; gear stayed HS_GEAR1 under load; GPT before and after 6cd7e48c...0174 (equal, nothing written); no purge; phone back on Android slot b, flags as before, PON reason reboot. So the earlier silences were the 170 s idle wait leaving no time before the init's own reboot, not UFS failing under load at this gear. Open: the unpinned load (HS_GEAR3, runs 2-3 silent at step 16) is not shown fine. Output: ufs-try-2-run-9.out.

About
: walleye-first-fastboot-boot

Material
: research/walleye-first-fastboot-boot/2026-11-24/


<a id="walleye-ufs-try-2-run-10-unpinned-ramp-passes-at-hs-gear3"></a>
### walleye-ufs-try-2-run-10-unpinned-ramp-passes-at-hs-gear3

Date
: 2026-11-24

Brief
: UFS run 10 (unpinned): the card chose HS_GEAR3 2 lanes at 200 MHz under load; 64/256/1024/2048 MiB reads all rc=0, shell answered every poll, done by uptime 25.6 s; GPT equal 6cd7e48c

Question
: Does a sustained unpinned read on this card at the gear it chooses work inside the image's 180 s, or does it silence the shell as the pin-less suspicion said?

Found
: Run 10, WALLEYE_UFS_PIN=unpinned, matched image 4610778...df5, 24/24 steps passed. UFS_HW_VERSION 3.1.0, MSM8998 PHY table 3.1.0; idle link HS_GEAR1 2 lanes HS_RATE_B HIBERN8, clock 50 MHz, governor simple_ondemand left as found. Under load the gear read HS_GEAR3 2 lanes HS_RATE_B FAST_MODE, clock 200 MHz, eight samples. Steps 64, 256, 1024 and 2048 MiB ended rc=0, the shell answered every poll, ramp ended at uptime 25.61 s of the image's 181.7 s reboot. After: HS_GEAR3, HIBERN8/SLEEP. GPT hash before and after 6cd7e48c...0174 (equal); both slots' flags as before; Android b back by itself, PON reason reboot. Nothing written. So HS-G3 reads are fine on this card: the silent shell of run 8 was the image's 180 s timer, not the gear. Stage 3's write test is not blocked by reads. The go is used by this run.

About
: walleye-first-fastboot-boot


<a id="walleye-go-row-run5-short-sha"></a>
### walleye-go-row-run5-short-sha

Date
: 2026-11-24

Brief
: The go row run 5 stopped on, as tad q row printed it: its note names the image by 12 hex only; the fixture of go_decision's test

Question
: What exactly did the go row say when run 5 stopped at check 6?

Found
: Row of walleye-try-ufs-match before PR 967 (git data/backlog.json at f6cb47a^), csv form: note has 461077869fb2 (12 hex) once, go_until 2026-11-24T03:00+01:00. go_decision now refuses it with: the go row of ITEM must name the image sha256 (64 hex) of the image to boot in its note: found 461077869fb2 (12 hex).

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-24/


<a id="walleye-image-recipe-z21-rebuilt-equal"></a>
### walleye-image-recipe-z21-rebuilt-equal

Date
: 2026-11-24

Brief
: z21 rebuilt from its recipe (control z20 + its dtb, by sha256) in Nix's sandbox equals the declared sha256 bdc0a891...c7ff

Question
: Does device.toml's [images.z21.recipe] let lpoco bringup image ensure z21 rebuild the image byte for byte?

Found
: Measured 2026-11-23 with a private lpoco-bringup 0.47.1 after deleting z21's store path: built from its recipe, equal to its declared sha256 (text in ensure-z21.txt); 2026-11-24 on the host's lpoco-bringup 0.48.4 the store serves it and the proof test image-recipe.sh z21 passes. z20 (fe9e0cce...) is the control, NOT TO BOOT. Kernel, ramdisk, header and cmdline are z20's: building from the int/ tag is walleye-next-image-from-an-int-tag.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-23/


<a id="walleye-kernel-build-declared-reproduces-itself"></a>
### walleye-kernel-build-declared-reproduces-itself

Date
: 2026-11-24

Brief
: device.toml declares [kernel_builds.walleye-ufs-off]; two Nix builds from the tag give the same bytes (88afb4d7...97ac); a shipped image's kernel cannot be matched

Question
: Can lpoco bringup image ensure build walleye's kernel from its int/ tag, and equal a shipped image's declared kernel?

Found
: Declared: tag int/walleye/ufs-off-e123d3bff/v7.3/1, rev 0e20c7a8, epoch 1795421895 (the tag's time), configs walleye.config (5424de9b), target Image.gz. Build 1 (3000 s cap unit, 12 threads) ended in Nix's hash mismatch giving the hash 88afb4d742ff59a3ad0b8f1cffa8a7709c7e99a0a926dca732cf33c5f90d97ac; build 2 with that hash was built again from the recipe and accepted: equal to its declared sha256 (research/walleye-bootimage/2026-11-24/kernel-ensure-*.log). A SHIPPED kernel cannot be matched: z21's kernel (sha256 bcefb20d...0c25, unpacked with lpoco-bringup image unpack) says 'Linux version 7.3.0-00004-ge123d3bff47d-dirty (mll@grig) (clang version 23.1.5, LLD 23.1.5) #1 SMP PREEMPT Thu Nov 19 00:11:57 CET 2026': a dirty tree, the host's clang, another user, host and date; z20/z21 also carry walleye-diag.config on top. So 'ensure z21 equals the declared sha256' stays the recipe's control-plus-dtb (done in PR 993) and the next images take their kernel from this row. NOT KNOWN YET: the ufs-on lists (fuel-gauge and ufs-match topics are branches, not in a tag of the ufs-off list) and the dtbs as recipe inputs; the Image.gz holds no dtb, so the dtb stays a recipe part by sha256.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-24/


<a id="walleye-rw-write-image-built"></a>
### walleye-rw-write-image-built

Date
: 2026-11-24

Brief
: rw-write image built: the production init plus a walleye.rw switch; QEMU shows rw root + write on the partition, ro overlay without the word; image cb79c975 rebuilt equal by image ensure

Question
: Can the production UFS-root image get a read-write mode behind one word, with the ro image untouched?

Found
: build/initramfs-root-rw-write/init is build/initramfs-root-production/init with RW-WRITE blocks (cut them and the file is the production init, line for line). With walleye.rw, after every guard (named system_a/b, slot from the bootloader's sources, booted-slot rule, exactly one partition of the name) the root is mounted ext4 rw,nodiscard on /newroot: no overlay, mkfs, fsck, discard, remount, ufs_bsg or purge; /run and /.walleye are tmpfs, the card gets one empty dir /.walleye. tests/host/ufs-root-rw-init.sh (QEMU, loop-made rootfs): R1 word -> ROOT-MOUNT /dev/vda2 / ext4 rw, the write read back with debugfs, no busybox on the card, decoy and other disk untouched; R2 no word -> overlay, disk byte-equal; R3 decoy-only, running slot, foreign name, no slot, booted-slot mismatch, no root -> refuse, disk byte-equal; seen failing on the production init and on a copy without the /.walleye tmpfs. Image: control = production b74af863, ramdisk 1734b936 (build/build-ufs-root-rw-write.sh, built twice equal), cmdline = production's + walleye.rw (150 chars, budget 160): sha256 cb79c97535642380d44258931facdaaba97630ea2913e08544a7e37c0531868c; lpoco-bringup 0.49.2 image ensure rebuilds it from the recipe equal to the declared sha256 (seeded control and ramdisk). The hold script of the rw image syncs before its reset; R1 also compares the partition's top-level names before and after (a stray file is seen: tested with a mutant). Never booted.

About
: walleye-bootimage


<a id="walleye-rw-write-plumbing-built"></a>
### walleye-rw-write-plumbing-built

Date
: 2026-11-24

Brief
: rw_write.rs: the gates, the card/mounts/fsck/kernel-log judges and the one bounded write, tested on captured run text; the rw side of /proc/mounts is derived (no rw boot yet)

Question
: What does the rw-write procedure ask of the phone and how does it judge it, testable without a phone?

Found
: tools/walleye-tries/src/rw_write.rs: gates (cmdline_carries_the_word: walleye.rw once and one root, read from the image's real info text; target_is_allowed: only the other slot's system; write_bytes: 1..=64 MiB), commands (one dd of zeros into the fixed file /walleye-rw-write.test with conv=fsync and sync; a read-back of size and non-zero bytes; fsck.ext4 -n on a /dev/sdXN only), judges (mounts_are_read_write; readback_is_whole; fsck_is_clean on e2fsck's line as Android printed it; dmesg_is_clean; card_changed_only_in_the_root). Sources: run 3/4 captured read.txt, card-before/after of run 3 (copied byte for byte to fixtures/), the e2fsck line of research walleye-first-fastboot-boot/2026-11-18/dmesg-ufs.txt, the rw image's info, the init, kernel EXT4-fs error. The write and its read-back are run on the host on a known case (temp file). NOT KNOWN YET: no rw boot has happened, so the rw /proc/mounts is run 4's captured text with its two root lines replaced; run 3's real card read (equal before and after) is refused as 'the write did not reach the card'. Settings: Try::RwWrite, write_mib, [procedures.rw-write-on-the-pixel-2] in device.toml. Not built: the phone-facing steps (ssh, adb, fastboot) and the entry file procedures/rw-write-on-the-pixel-2.rs: item walleye-install-rw-write-procedure.

About
: walleye-bootimage


<a id="walleye-rw-write-procedure-built"></a>
### walleye-rw-write-procedure-built

Date
: 2026-11-24

Brief
: The rw write as one command (30 steps) and its rehearsal (15 steps), the root boot's steps in an rw mode plus the plumbing's; dry run passes, nothing run on the phone

Question
: What does the one-command rw write do, and what must it refuse?

Found
: procedures/rw-write-on-the-pixel-2.rs: the root boot's gates (battery, image sha256, the word walleye.rw once in the image's command line - and the read-only try refuses an image that carries it -, stored boot chain and key, adb/fastboot slot agreement, the other slot's system as root, slot flags), the go on item walleye-rw-write-run naming the image's FULL sha256 (short or none = no go, tested), the boot from memory, the root mounted rw (rw_write judges), ONE bounded write (16 MiB of zeros into /walleye-rw-write.test), read-back, fsck.ext4 -n (answer kept in fsck.txt; its clean line is a finding, NOT KNOWN YET), kernel log, removal and sync, the way back; after: every GPT and the boot chain equal, the root partition CHANGED (RootfsBoot::rw_write mode of the_card_is_as_before). The rehearsal procedures/rehearse-rw-write-on-the-pixel-2.rs does every step before the boot and measures the card EQUAL after; no go read. Both dry runs pass (30 and 15 steps); 3 new tests (image word in the rw and ro tries, the write steps' codes, the go gate); nothing was run on the phone. NOT KNOWN YET, kept as outcomes of the run: the rw lines of /proc/mounts, fsck.ext4 -n on a mounted root.

About
: walleye-bootimage


<a id="walleye-rw-write-run-1-stopped-no-usb-gadget"></a>
### walleye-rw-write-run-1-stopped-no-usb-gadget

Date
: 2026-11-24

Brief
: rw write run 1 (2026-11-24 13:5x): rehearsal 15/15 passed; the run stopped at check 14, USB 1d6b:0104 never on the bus; card, boot chain, flags equal after; nothing written

Question
: Does the rw-write image boot, bring up the Alpine usb gadget, and take the 16 MiB write?

Found
: Rehearsal passed all 15 steps. The run passed checks 1-13 (go names the full sha256 cb79c975...), booted the image from memory (step 13), then stopped at check 14: 1d6b:0104 not on the USB bus (wait_for_gadget 30 x 5). After the stop: partition tables, the root partition, the boot chain and both slots' flags equal, the phone on Android slot b by itself. No go outcome matches this stop: it is before any write, the root was equal. NOT KNOWN YET: whether the image booted to the Alpine root at all, or booted but the OpenRC gadget unit did not come up (the init does no gadget; Alpine's usb gadget unit brings it up), or the 180 s self-reboot raced. Folder kept: $AGENT_BUILD/walleye-rw/run.log and run.out. Per the go: no second try before research reads it.

Sources
: none

About
: walleye-bootimage


<a id="walleye-rw-run-1-refused-by-booted-slot"></a>
### walleye-rw-run-1-refused-by-booted-slot

Date
: 2026-11-24

Brief
: rw run 1 had no gadget because the init refused its own command line: walleye.booted-slot with root system_a while booted from memory on slot b; nothing was mounted

Question
: Why did the rw-write image, booted from memory in run 1, bring up no USB gadget (check 14), and what tells the causes apart before run 2?

Found
: Cause, from the code and a count (not from a hardware capture): the rw-write image cb79c975 was made from the STAGE 2 production image, whose command line carries walleye.booted-slot (read 2026-11-24 from the image's own header: "clk_ignore_unused ignore_loglevel panic=5 androidboot.hardware=walleye androidboot.dtbo_idx=3 walleye.root=system_a walleye.booted-slot walleye.rw"). The rw write boots it the STAGE 1 way: fastboot boot from memory while Android's slot b stays current, root the other slot's system_a, and the run adds androidboot.slot_suffix=_b (rootfs_boot::run_cmdline). The init (build/initramfs-root-rw-write/init lines 131-134) then requires ROOT = system$SLOT under walleye.booted-slot: system_a is not system_b, so it refuses "walleye.booted-slot: system_a is not the system of the booted slot" BEFORE any mount, pauses 30 s petting the watchdog, and does reboot -f. That fits every measure of run 1: no gadget for 145 s, the phone back on Android slot b by itself, the card and boot chain equal. Counted: tests/host/ufs-root-rw-init.sh passes 2026-11-24 (30 s, QEMU); its case R3 "booted-slot with a root that is not the booted slot's" boots exactly run 1's line (walleye.root=system_a androidboot.slot_suffix=_b walleye.rw walleye.booted-slot) and sees that refusal. Its R1 (the rw success case) has no walleye.booted-slot, which is why the QEMU proof passed while the image could not work; the rehearsal never boots, so nothing caught it. The item's candidates (a) rw mount refused, (b) OpenRC or the gadget unit on a rw root, (c) the self-reboot racing a slow boot are not reached: the init stops before the mount. They stay not known until a boot gets past the guard.
NOT captured on hardware: the refusal line was in ramoops after run 1, but Android rebooted since (uptime 664 s at 14:10, read by adb as shell; no root, so pstore was not read). Instrument for run 2: the refusal path is a warm reboot -f, which keeps console-ramoops (research walleye-stop-pstore-reads-runs-4-and-7-three-answers: only a PMIC bite empties it), so a no-gadget stop reads /sys/fs/pstore from Android AT ONCE, before any reboot, and tells apart: a "walleye-ufs-root: refused ..." line (a guard, which one), "handing over to the root's /sbin/init" with no gadget (cause b or c), "mounts-rw" without hand-over (cause a), nothing (no start or a bite).
Failing test: tools/walleye-tries/src/rw_write.rs the_rw_image_command_line_passes_the_inits_slot_guard_when_booted_from_memory (ignored so main stays green; cargo test --lib -- --ignored shows it failing on cb79c975).

About
: walleye-bootimage


<a id="walleye-rw-write-run-2-write-proven-way-back-slow"></a>
### walleye-rw-write-run-2-write-proven-way-back-slow

Date
: 2026-11-24

Brief
: rw write run 2: 16 MiB write read back equal, kernel log clean, tables equal; fsck -n on the mounted root and the first fastboot reboot not known yet

Question
: Does our UFS-on kernel write the Pixel 2's system partition correctly, and does the phone come back?

Found
: Rehearsal 15/15, then the run (folder ~/lab-material/walleye/rw-write-20261124-150514). Checks 1-23 passed: gadget up, init mounted /dev/sda22 (system_a) with suffix _b, ext4 rw no overlay no discard, 16 MiB of zeros written rc=0, read back whole and all zero, kernel log without purge, oops, UFS or EXT4 error (its one error line is msm_serial probe -2, unrelated). fsck.ext4 -n on the MOUNTED root: rc=0 but printed Free blocks count wrong (252516, counted=252497) and Free inodes count wrong (64600, counted=64587), Fix? no: under the go that is errors with the read-back equal, NOT KNOWN YET (a live fs), judged by research, not a stop. After: the tables of 6 disks, the boot chain and both slots flags equal, the root partition changed as expected. Then stopped at check 26: Android not back within 240 s after step 24 (bootloader, fastboot reboot); the way back leg 1 (fastboot reboot) brought it back on slot b, adbd root, boot_completed 1. pstore had no console-ramoops (the gadget came up, so nothing to read).

Sources
: none

About
: walleye-bootimage


<a id="walleye-android-read-visit-2026-11-24"></a>
### walleye-android-read-visit-2026-11-24

Date
: 2026-11-24

Brief
: One read-only Android b visit: GPT hash equals 6cd7e48c; unmounted system_a e2fsck -fn rc 0 but free counts wrong; /vendor/firmware 136 files pulled

Question
: Does Android read sda's GPT like the debug image; is the free-count diff of rw run 2 only a mounted-fsck artefact; pull vendor firmware

Found
: Android slot b, adb root, nothing written, no reboot. (1) GPT hash (first 6 + last 5 blocks of sda) = 6cd7e48c21bc7a1f2cea8c12dc773003ca71a8681f2b3f0c43f428d55d250174, equal to the expected: the debug image and Android read the disk alike. (2) e2fsck -fn on unmounted system_a (sda22, not in mount): rc 0, passes 1-4 clean, pass 5 'Free blocks count wrong (252516, counted=252253)' and 'Free inodes count wrong (64600, counted=64586)'; 936/65536 files, 9628/262144 blocks. So the free-count lines are NOT only a mounted-fsck artefact: they stay on the unmounted partition; the superblock summary counts are stale (run 2's rw mount ended by reboot, not a clean umount; on-disk summary lags, group descriptors and bitmaps are what e2fsck trusts). No structural error. Not proven which write left the stale counts: judge by research. (3) /vendor/firmware pulled whole: 136 files, 68 MB, ~/lab-material/walleye/vendor-firmware-2026-11-24 (mode 700, outside git) with sha256sums; adsp, venus, bdwlan, wlanmdsp, ipa_fws, a540_zap, cpe_9340, crbtfw21/crnv21 BT all present; /vendor/firmware_mnt does not exist.

About
: walleye-bootimage


<a id="walleye-rw-fsck-counts-stale-superblock"></a>
### walleye-rw-fsck-counts-stale-superblock

Date
: 2026-11-24

Brief
: system_a's fsck 'count wrong' lines are superblock totals not written back after run 2's rw boot ended uncleanly; group data clean; built image clean

Question
: Are run 2's and the unmounted e2fsck -fn 'Free blocks/inodes count wrong' lines damage?

Found
: Measured on the host 2026-11-24: the image stage 1 wrote (walleye-alpine-v2-key.ext4) has superblock free blocks 252516, free inodes 64600, and e2fsck -fn on it passes 1-5 clean with no 'wrong' line. The phone's system_a (PR 1021, unmounted, from Android b) still carries those exact superblock totals while its group data counts 252253 free blocks and 64586 free inodes: about 1 MiB and 14 inodes more in use, written while the rw boot ran (the 16 MiB test file was removed). Passes 1-4 clean. The filesystem has no journal, so the superblock totals are written only when the fs is unmounted or remounted read-only cleanly; run 2 left through the bootloader (step 24) without that. e2fsck -p would correct the totals; the kernel recomputes the free counts from the group descriptors at mount. Judgement (coordinator): not damage, stale totals from an unclean end. NOT KNOWN YET: which 14 inodes the boot wrote (OpenRC state, logs, ssh host keys are candidates, not read).

About
: walleye-bootimage


<a id="walleye-rw-write-run-3-30-steps-pass-root-stays-rw"></a>
### walleye-rw-write-run-3-30-steps-pass-root-stays-rw

Date
: 2026-11-24

Brief
: rw write run 3: all 30 steps passed and the way back worked; settle_rw's remount ro failed (Resource busy, 200 files written), e2fsck -fn from Android b still prints one wrong line

Question
: Does run 3 (fastboot reboot sent from the bootloader, clean end settle_rw) pass all 30 steps and leave system_a with no 'wrong' fsck line?

Found
: Folder ~/lab-material/walleye/rw-write-20261124-163645 (kept). Rehearsal 15/15 (one system_a read stalled at 760 s, its own retry passed), run 3 30/30: 16 MiB write read back equal, kernel log clean, tables/chain/flags as before, root partition changed, Android back after the bootloader's fastboot reboot (PR 1024 way back holds). NOT clean end: settle_rw 'mount -o remount,ro /' on /dev/sda22 failed 'Resource busy' rc=255, mount line stayed 'ext4 rw,relatime'; settled.txt lists 200 files from find -newer, mostly /lib, /usr/lib, /usr/sbin files (so find -newer /proc/1 seems to match the image's own files, NOT KNOWN YET why), so it does not name the file held open for writing. fsck.ext4 -n on the mounted root rc=0 (fsck.txt: not cleanly unmounted). e2fsck 1.46.6 -fn from Android b on unmounted system_a: 'Free blocks count wrong (252253, counted=252252)', 950/65536 inodes, 9891/262144 blocks; otherwise clean, one block off. Stop per the go: a boot process holds the root open for writing; research before run 4. No second try.

About
: walleye-bootimage


<a id="walleye-device-config-public-tree"></a>
### walleye-device-config-public-tree

Date
: 2026-11-24

Brief
: Public wahoo tree (0bf3c7b, 2025-02-27) holds none of the item's audio, thermal, touch idc or WCNSS files; init.insmod.sh only reads the vendor image's init.insmod.cfg

Question
: Which of the wahoo config files the item names (mixer_paths_tavil.xml, audio_platform_info_tavil.xml, init.insmod.cfg, thermal-engine.conf, thermal_info_config.json, synaptics_dsxv26.idc, WCNSS_qcom_cfg.ini) are in Google's public device/google/wahoo, and what does the public tree give for parts 2-6?

Found
: Read device/google/wahoo at 0bf3c7b47d87 (Apache 2.0). Its files: init.insmod.sh (reads /vendor/etc/init.insmod.cfg, or init.insmod_charger.cfg when ro.boot.mode=charger; runs insmod lines in order, then sets sys.all.modules.ready), sound_trigger_mixer_paths_wcd9340.xml and sound_trigger_platform_info.xml (sound trigger only), audio_policy_configuration.xml, wpa_supplicant_wcn.conf, wifi_concurrency_cfg.txt, uinput-fpc.idc (fingerprint keys only), ueventd.hardware.rc. NOT in it: mixer_paths_tavil.xml, audio_platform_info_tavil.xml, init.insmod.cfg, thermal-engine.conf, thermal_info_config.json, synaptics_dsxv26.idc, WCNSS_qcom_cfg.ini - those are vendor-image files (proprietary, under /vendor/etc and /vendor/firmware on the phone's own vendor_a) or in Project Elixir's tree. So parts 2-6 of the item read the phone's own vendor partition (read-only extraction) or the Elixir tree, not googlesource. Parts 2-6 stay waiting for their steps; the first to come due is touch (z21), whose idc is on vendor_a.

Sources
: src-google-device-wahoo

About
: walleye-device-config-sources-read


<a id="walleye-rw-clean-end-holders-and-alpine-path"></a>
### walleye-rw-clean-end-holders-and-alpine-path

Date
: 2026-11-24

Brief
: The image's shutdown level has killprocs and savecache but NO mount-ro; remount over a live ssh/syslog session is busy by design; a QEMU test reproduces run 3 and passes with killprocs then mount-ro

Question
: What holds the rw Alpine root open so mount -o remount,ro / says busy, and how does Alpine itself end a rw root?

Found
: (1) rootfs/runlevels: 'shutdown killprocs' and 'shutdown savecache' only; Alpine's own shutdown level also has mount-ro (after killprocs), which is what ends a rw root. (2) The run's end does not use it: settle_rw (tools/walleye-tries/src/rootfs_boot.rs, SETTLE_COMMAND) runs sync and mount -o remount,ro / inside a live ssh session, then walleye-reboot --command bootloader (a reboot syscall, no init shutdown). A remount ro is refused EBUSY while any process has a file of the root open for writing, so the live syslog (/var/log/messages, wtmp from utmps, seedrng, the ssh session) is enough; settled.txt of run 3 shows /var/log/messages and wtmp written. Not captured on the phone: which exact process held it (nothing was changed on the phone). (3) tests/host/rw-root-clean-end.sh (QEMU, rw-write init, writer holding /var/log/messages open, busybox init, the image's own inittab shutdown line, a stub openrc reading the shutdown level of rootfs/runlevels): today it FAILS with e2fsck -fn 'Free blocks count wrong (11490, counted=11488)' and 'skipping journal recovery' - run 3's own signature; with a level of mount-ro alone the remount says 'Device or resource busy'; with killprocs then mount-ro it remounts ro and e2fsck -fn is clean (passes). (4) Hazards seen: killprocs also kills the hold script and the petters (busybox watchdog's SIGTERM writes the magic close, disarming the watchdog), so the end must finish by itself in a reboot; and busybox init's own final reboot is a plain restart, not to the bootloader, so the bootloader step has to be a shutdown service after mount-ro. A stub's own file open on the root (a redirect to /tmp) also made the remount busy: the end's own tools write to /run only.

About
: walleye-bootimage


<a id="walleye-rw-write-run-4-no-gadget-image-carries-booted-slot"></a>
### walleye-rw-write-run-4-no-gadget-image-carries-booted-slot

Date
: 2026-11-24

Brief
: rw write run 4: stopped at check 14, no gadget; the new image 24772768 carries walleye.booted-slot in its header, the word that made run 1's init refuse its own command line; nothing written

Question
: Does run 4 (image 24772768, init ends through Alpine's shutdown level) pass the 30 steps and the e2fsck -fn read?

Found
: Folder ~/lab-material/walleye/rw-write-20261124-180952 (kept). Rehearsal 15/15 on the second try (the first stopped at check 2: ensure's path was stdout, its status line stderr; fixed in PR 1038, tests first). Run: gates, ensure, boot passed; check 14 failed after 145 s, 1d6b:0104 never on the bus. Phone back on Android slot b by itself (up 2 min when read), pstore empty, no pstore-console.txt (NOT KNOWN YET how far the init got). e2fsck -fn not run (nothing was booted that wrote). FOUND, read from the files: run-image.txt of run 4 has the command line 'walleye.root=system_a walleye.booted-slot walleye.rw androidboot.slot_suffix=_b'; run 3's had no walleye.booted-slot. strings of the ensured store image /nix/store/hpy6xxy9...-rw.img show the same header line with walleye.booted-slot, while device.toml's recipe cmdline for [images.ufs-root-booted-slot-production-rw] lacks it. The init (build/initramfs-root-rw-write/init line 83) takes that word as 'booted from the root's own slot' and refuses root system_a on slot b: exactly run 1's cause (research walleye-rw-run-1-refused-by-booted-slot). So the image's header does not equal its recipe's cmdline; why the build/ensure path kept the control's word is NOT KNOWN YET. Not proven that this alone stopped the init (no console). Stop per the go: research before run 5; no second try.

About
: walleye-bootimage


<a id="walleye-rw-image-header-equals-recipe-built"></a>
### walleye-rw-image-header-equals-recipe-built

Date
: 2026-11-24

Brief
: The rw image rebuilt from its recipe, header without walleye.booted-slot: 07df9842...dd8a, equal twice by image ensure; 2477...b54f refused by its header

Question
: Why did run 4 boot an image with walleye.booted-slot, and what is the image built only from its recipe?

Found
: build-ufs-root-rw-write.sh put the control's command line plus walleye.rw on the header (walleye.booted-slot kept); device.toml's sha256 was that output's and image ensure served it from the store, so the recipe (cmdline without the word) was never followed, and check 2 read the sha256 not the header. Now the script takes the recipe's cmdline; sha256 07df9842b0bdd4fe22b1277fff99ca340742ca7ada3d76c260ea6a5a8cc9dd8a (ramdisk 7423aa8d..., control the production image) was built by image ensure from the recipe, equal to the declared sha256, twice (the store path deleted between); tests/host/image-header-equals-recipe.sh fails on 2477 and passes on it; check 2 now refuses a header unequal to the recipe's (rw_write::header_equals_recipe, tested on the unpack_bootimg text of 2477). NOT KNOWN YET: pstore was empty after run 4's self-reboot (unlike stage 2 runs 4 and 7): the pstore instrument is not proven for the rw image.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-24/


<a id="walleye-rw-write-run-5-30-steps-clean-end-fsck-clean"></a>
### walleye-rw-write-run-5-30-steps-clean-end-fsck-clean

Date
: 2026-11-24

Brief
: rw write run 5 (image 07df9842): 30/30 passed, the init's end reached fastboot by itself, e2fsck -fn from Android b prints no 'wrong' line: stage 3 passes

Question
: With the image without walleye.booted-slot and the init ending through Alpine's shutdown level, does the rw write pass and leave system_a clean?

Found
: Folder ~/lab-material/walleye/rw-write-20261124-190730 (kept). Rehearsal 15/15; run 5 30/30: gadget up, init mounted /dev/sda22 (system_a) with slot suffix _b, ext4 rw no overlay no discard, 16 MiB write read back equal, kernel log clean, 'clean end reached: init was asked to end, the shutdown level ran and fastboot lists the phone', then fastboot reboot and Android b back; six tables, boot chain and flags equal, root partition changed. fsck.ext4 -n on the MOUNTED root printed two wrong lines (free blocks 252252/counted 252251, free inodes 64586/counted 64583; expected on a mounted fs). After the clean end, e2fsck 1.46.6 -fn from Android b on the unmounted system_a: passes 1-5 clean, no 'wrong' line, 957/65536 files, 9902/262144 blocks (run 3 had 'Free blocks count wrong (252253, counted=252252)'). No settled.txt this run (the end is the init's). Run 4's no-gadget cause (walleye.booted-slot in the header) is consistent with this: the word was gone and the gadget came up; pstore empty again, so pstore is still not a proven console instrument. NOT KNOWN YET: whether the free-count 'wrong' lines of runs 2-3 return with a longer write.

About
: walleye-bootimage


<a id="walleye-image-recipes-l7-b1-b2-rebuilt-equal"></a>
### walleye-image-recipes-l7-b1-b2-rebuilt-equal

Date
: 2026-11-24

Brief
: l7 (from l6), b1 (from l6) and b2 (from b1), each a ramdisk swapped in, rebuild byte for byte from their recipes

Question
: Do recipes for the display images l7, b1 and b2 rebuild their declared sha256?

Found
: Measured 2026-11-24 with lpoco-bringup 0.51.0, image ensure NAME --rebuild: all three equal (text in ensure-l7-b1-b2.txt). Kernel, dtb, header and cmdline are equal in l6, l7, b1 and b2 (image unpack); only the ramdisk differs, so each recipe is control plus ramdisk sha256. tests/host/image-recipe.sh passes for each.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-24/


<a id="walleye-image-recipes-b-dn-rebuilt-equal"></a>
### walleye-image-recipes-b-dn-rebuilt-equal

Date
: 2026-11-24

Brief
: Recipes for the delay images b-d5 b-d15 b-d25 b-d35 b-d50 (control b2, a ramdisk each) rebuild their declared sha256

Question
: Do recipes for the display-delay images rebuild their declared sha256?

Found
: Measured 2026-11-24 with lpoco-bringup 0.51.0, image ensure NAME --rebuild: all five equal (text in ensure-bd.txt). Kernel, dtb and header equal b2's in each (image unpack); only the ramdisk differs. image-recipe.sh passes for each. wdt1-a and wdt1-b differ from b2 in kernel, dtb and cmdline, so they have no control-plus-ramdisk recipe: they need their own kernel and dtb parts.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-24/


<a id="walleye-image-recipes-b-sqr-rebuilt-equal"></a>
### walleye-image-recipes-b-sqr-rebuilt-equal

Date
: 2026-11-24

Brief
: Recipes for b-s5, b-r5 (control b-d5 plus a dtb) and b-q5 (control b-d5 plus a ramdisk) rebuild their declared sha256

Question
: Do recipes for the splash, reset and registers images rebuild their declared sha256?

Found
: Measured 2026-11-24 with lpoco-bringup 0.51.0, image ensure NAME --rebuild: all three equal (ensure-bsrq.txt); image-recipe.sh passes for each. b-s5 and b-r5 differ from b-d5 only in the appended dtb, b-q5 only in the ramdisk. A recipe giving kernel and dtb both did NOT rebuild equal (b3957dc0, 85cf14c5): the unpacked kernel file already holds its appended dtb, so the dtb part alone is the recipe.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-24/


<a id="walleye-wdt0-read-image-built"></a>
### walleye-wdt0-read-image-built

Date
: 2026-11-24

Brief
: WDT0-read image built: the production init plus a walleye.wdt0 first act that reads EN, STS, BARK_TIME, BITE_TIME with devmem, read only; image 17a9c21d rebuilt equal by image ensure; never booted

Question
: Can the production UFS-root image read WDT0 at its first instant, read only, and keep the four values where the lab reads them over ssh, behind one word, with the ro image untouched?

Found
: build/initramfs-root-wdt0/init is build/initramfs-root-production/init with WDT0 blocks (cut them and the file is the production init, line for line). With walleye.wdt0 the init's FIRST act after /proc, /sys, /dev (before the petters, the command line's other words, the slot and the card) reads 0x17817008 EN, 0x1781700c STS, 0x17817010 BARK_TIME, 0x17817014 BITE_TIME with 'devmem ADDR 32' (two arguments: no value is ever given, no write to any watchdog register); offsets are WDT0_EN 0x08, WDT0_STS 0x0C, WDT0_BARK_TIME 0x10, WDT0_BITE_TIME 0x14 of android:drivers/soc/qcom/watchdog_v2.c@113bd1cfa6f5 lines 39-42 on base 0x17817000. Each value goes to the kernel log as 'walleye-wdt0: NAME ADDR VALUE' (or FAILED and devmem's words, the next register still read) and to /tmp/wdt0.log, which the hand-over copies to /.walleye/wdt0 and /run/walleye/wdt0 of the root (the ro overlay in memory: nothing written to the card). tests/host/wdt0-init.sh (W0-W5) passes on the init, fails on the production init; the root init's whole QEMU proof (ufs-root-init.sh) passes with this init in its place. Image: control production b74af863, ramdisk 17d4286b872e3bbc2c7a5631a09f262eec636a864e085e626988767ba97439d7, cmdline = production's without walleye.booted-slot, plus walleye.wdt0 (the try boots from memory on the other slot): sha256 17a9c21d75ebb046e90abafac322e865d3bcbb7f90a262543e5c6b72a061f642, built twice equal by build/build-ufs-root-wdt0.sh (21 checks) and rebuilt equal from its recipe by lpoco-bringup image ensure (store path deleted between); the header equals the recipe. Never booted. Not known yet: whether our kernel's /dev/mem allows the read at 0x17817000 (a refusal is said as FAILED with devmem's words, not hidden), what the bootloader armed.

Sources
: src-wahoo-msm-watchdog-v2

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-24/


<a id="walleye-wdt0-first-instant-readings"></a>
### walleye-wdt0-first-instant-readings

Date
: 2026-11-25

Brief
: WDT0 at our kernel's first instant (kernel log of run 1): EN 0, STS 0, BARK 0x7FFFF, BITE 0xFFFFF - bootloader leaves it disarmed

Question
: What does the bootloader leave in the apps watchdog WDT0 (0x17817000) when our kernel's init first runs?

Found
: Image 17a9c21d (run image 9f0d485b, slot b on the command line), booted once from fastboot, read only. dmesg walleye-wdt0 lines at uptime 1 s: EN 0x17817008=0x00000000, STS 0x1781700c=0x00000000, BARK_TIME 0x17817010=0x0007FFFF, BITE_TIME 0x17817014=0x000FFFFF. All four read; EN=0 means disarmed at the first instant (BARK/BITE are reset defaults, not a timeout in force). The procedure itself stopped at check 17: /run/walleye/wdt0 was empty after the hand-over to the root's init (init wrote it into the initramfs /run; the root mounts a fresh tmpfs on /run), so wdt0.txt was not kept; the values come from the kernel log the stop printed. Measured once; not repeated (no second boot per the go). Phone back on Android slot b, idle-android pass, battery 4375 mV.

About
: walleye-bootimage


<a id="walleye-android-b-text-captures-2026-11-25"></a>
### walleye-android-b-text-captures-2026-11-25

Date
: 2026-11-25

Brief
: Android b power-supply facts and partition table captured read-only as fixtures with provenance; our kernel's qcom-battery text still needs a stage 2 boot

Question
: Which phone text can be captured read-only now for the host selftests (charger, fuel gauge, boot chain)?

Found
: Android b (adb, no root, nothing written): supplies battery(Full,100,4375232 uV), bms, usb online=1, dc, main, pc_port; /dev/block/by-name 82 links. Android names its gauge battery, not qcom-battery, so fuel-gauge-selftest and charger-selftest still need our kernel's text from a stage 2 read-only image booted from memory (a procedure run under a go, not done here). part-compare and display-late-probe text likewise.

About
: walleye-bootimage

Material
: research/walleye-android-text-captures/2026-11-25/


<a id="walleye-ufs-root-kernel-text-2026-11-25"></a>
### walleye-ufs-root-kernel-text-2026-11-25

Date
: 2026-11-25

Brief
: Stage 2 read-only boot (run 20261125-043720): our kernel's power-supply facts and dmesg captured as fixtures; card, boot chain and flags equal after

Question
: What text does our kernel print on the Pixel 2 UFS-root image that the host selftests need?

Found
: Run of rootfs-boots-on-the-pixel-2 under the go (image c3373d71..., run image d594dcbe...): checks 1-24 passed, kernel 7.3.0-00013-g3644090c7f6d-dirty, system_a mounted ro under overlay with slot suffix _b, nothing flashed. Fixtures power-supply-facts-ufs-root and dmesg-ufs-root written (697 lines dmesg; only pmi8998-charger in power_supply, no qcom-battery). The run was cut at check 25 by exit 143: the keeper's own timeout 580 on the wrapper, not the phone; the stop-handler's own measurement after it found partition tables, system_a, boot chain and slot flags as before, and the phone back on Android b (fastboot reboot, 31 s). Check 25 itself did not finish in the run.

About
: walleye-bootimage

Material
: research/walleye-kernel-text-capture-run/2026-11-25/


<a id="walleye-land-check-rebuilds-touched-images"></a>
### walleye-land-check-rebuilds-touched-images

Date
: 2026-11-25

Brief
: make land-check rebuilds each image a change touches with pinned lpoco-bringup 0.51.1; a z21 sha256 its recipe does not build is refused, an untouched tree passes

Question
: Can walleye's landing refuse a declared sha256 its recipe does not build, with the released tool and not the host binary?

Found
: Yes: lpoco-bringup 0.51.1 image ensure --rebuild --changed-since BASE rebuilds only the images whose sha256 or recipe changed and exits 1 naming both digits (38 s for z21, text in ensure-changed-since-refused.txt); no change: exit 0 at once. bin/install-bringup.sh fetches the release asset checked against its .sha256 into ~/.local/share/walleye-lab/bin; tests/host/land-check-rebuild.sh seen failing without the target, passing with it.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-25/


<a id="walleye-build-scripts-retired-nine-rebuild-equal"></a>
### walleye-build-scripts-retired-nine-rebuild-equal

Date
: 2026-11-25

Brief
: Nine build scripts retired: their images (b1 b2 l7 b-d5..50 b-s5 b-r5 b-q5, rw, wdt0) all rebuild equal by image ensure

Question
: Which build-*.sh may retire, per the rule that an image must rebuild byte for byte first?

Found
: 2026-11-25: lpoco bringup image ensure NAME said equal to the declared sha256 (or in the store from an equal build) for z21 l7 b1 b2 b-d5 b-d15 b-d25 b-d35 b-d50 b-s5 b-r5 b-q5 ufs-root-booted-slot-production-rw and -wdt0. Removed: display-at-boot-image, display-l7-image, display-look-image, display-delay-images, display-splash-image, display-reset-image, display-regs-image, ufs-root-rw-write, ufs-root-wdt0. Nothing ran them but comments (device.toml, build/README.md, a procedure doc line, now reworded). Kept: the 90 others (kernel, dtb, bisect, c1-c5, ml, pk, display-late, any-order and others), no [images.*] rebuild proof yet; each is still to be judged.

About
: walleye-kernel-dts


<a id="walleye-debug-image-recipe-rebuilt-equal"></a>
### walleye-debug-image-recipe-rebuilt-equal

Date
: 2026-11-25

Brief
: The debug image a0a55cd0 rebuilds from a recipe (control ufs-root-booted-slot, its ramdisk, its 149-character cmdline), equal; its busybox carries nc and sha256sum

Question
: Can lpoco bringup image ensure make the C1 run's debug image a0a55cd0 on this machine?

Found
: The image was on disk (walleye-build/NOT-TO-BOOT-ufs-on-images-ufs-root-booted-slot-debug-2, sha256 a0a55cd0), only in no store, cache or seed. image unpack gave its ramdisk (1fe3f95d) and header cmdline; the recipe is control [images.ufs-root-booted-slot] (e337de53, kernel/dtb/AVB footer its own) + that ramdisk + that cmdline. With the control and the ramdisk as one seed, lpoco-bringup 0.52.0 says 'built from its recipe, equal to its declared sha256'; the store then serves a0a55cd0 with no seed and tests/host/image-recipe.sh passes. The ramdisk's busybox applet table lists nc and sha256sum. The control and the ramdisk enter by seed once, as any hand-built part (ensure-debug.txt).

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-25/


<a id="walleye-card-read-adb-stream-suspected"></a>
### walleye-card-read-adb-stream-suspected

Date
: 2026-11-25

Brief
: Suspected: the adb stream's rate varies (8.8 MB/s, a stall on 16 MiB, 120 KB/s) on one card; the digest is now made on the phone

Question
: Why did the adb read of system_a take 760 s+ on 2026-11-25 when rootfs-boots run 7 read it in 306 s?

Found
: Run 7 (research/walleye-display-s6e3fa5/2026-11-23/rootfs-boots-run-7.log): check 7 306 s for 2684354560 bytes = 8.8 MB/s. Stage 2 run 6 (stage2-run6-stall.txt): a read of boot_a (16 MiB) stalled, dd in wait_woken (blocked writing the adb pipe). Keeper 2026-11-25-0830: 120 KB/s, usb 480 Mb/s. Three rates and a stall on one card point at the exec-out stream, but it is a HYPOTHESIS: a phone-side dd to /dev/null and sha256sum timing would split card from stream. Built: dd | sha256sum on the phone, with dd's own status echoed (dd=0 required; exec-out carries no exit status), time-only bound. To confirm on the phone by the keeper: that adb kill after a stall leaves no dd running (ps), and that sha256sum exists on this Android (the GPT read already uses it). The rehearsal's check 7 finishing fast = the stream was slow.

About
: walleye-bootimage

Material
: research/walleye-display-s6e3fa5/2026-11-23/


<a id="walleye-card-read-on-the-phone-12s"></a>
### walleye-card-read-on-the-phone-12s

Date
: 2026-11-25

Brief
: With the root hash made on the phone (PR 1094) check 7 hashed 6 disks and system_a (2.68 GB) in 12 s; the 120 KB/s read was the adb exec-out stream, not the card

Question
: Why did the adb read of system_a take 760 s+ on 2026-11-25 while rootfs-boots run 7 read it in 306 s, and does the phone-side hash finish within its bound?

Found
: Rehearsal rehearse-cmdline-cut-c1-on-the-pixel-2 2026-11-25 08:47-08:48 (unit walleye-keeper-rehearse, no outer timeout): all 14 steps passed. Check 7 (6 disks' tables + system_a hashed on the phone, dd status read) ran 08:46:16 to 08:46:28 = 12 s for 2684354560 bytes (~220 MB/s), check 12 the same way, way back leg 1 brought Android back after 31 s, phone on Android slot b. Earlier: 8.8 MB/s (run 7), a 16 MiB stall (stage 2 run 6), 120 KB/s (keeper 0830), all through the adb stream; on the phone the same card reads in seconds, so the card and the USB link (480 Mb/s) were not the cause; the adb stream's variable rate was. Not measured: why the stream stalls (adbd/host adb server), and a repeat of the stall with the stream - the old path is no longer used by this check.

About
: walleye-bootimage

Supersedes
: walleye-card-read-adb-stream-suspected


<a id="walleye-cmdline-cut-c1-slot-a-cuts"></a>
### walleye-cmdline-cut-c1-slot-a-cuts

Date
: 2026-11-25

Brief
: C1: with slot a current the bootloader cuts the tail at androidboot.pk=g-pxl-p (1141 chars, no slot_suffix) on the RAM-booted debug image: not our header's length (C3 next)

Question
: Does androidboot.slot_suffix=_a arrive on /proc/cmdline when the debug image (a0a55cd0, 149-char header) is fastboot-booted with slot a current?

Found
: Run 20261125-085235 under the go on walleye-cmdline-cut-check-slot-a: Android on b, slot a made current, debug image booted from memory, telnet read /proc/cmdline: 1141 characters, ends at androidboot.pk=g-pxl-p, no androidboot.slot_suffix=. Per the item's outcome the bootloader cuts the tail on slot a whatever our header length (C3 next). Way back: the step-16 send stopped (backgrounded nc stopped 'tty input' by busybox job control, no answer in 5 s); I repeated the same sequence by hand over telnet (tool sha256 fd73925b equal on the phone, chmod, --command bootloader), then lpoco lab fastboot set-active now b and reboot now; Android b back, the rehearsal then read card (6 disks + system_a), boot chain and flags equal to before.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-25-c1-run/


<a id="walleye-fastboot-reboot-twice-android-returns-30s"></a>
### walleye-fastboot-reboot-twice-android-returns-30s

Date
: 2026-11-25

Brief
: Timed fastboot excursion from Android b: fastboot reboot and fastboot continue each brought Android back in 29-32 s; no second reboot needed, nothing stays in fastboot

Question
: Does fastboot reboot from the bootloader, reached by adb reboot bootloader on Android, return to Android (and how fast), or does reboot-reason persistence keep the phone in fastboot?

Found
: Run 2026-11-25 (rehearsal 12/12 first, then the real 15/15): leg 1 fastboot reboot accepted, fastboot 0.050 s, Android answered 32 s later; leg 2 fastboot continue on a second excursion, 0.178 s, Android answered 29 s later. No second reboot was sent: the phone did not list in fastboot after leg 1. Card tables, root partition, boot chain and both slots' flags equal before and after; phone ends on Android slot b. So from Android the bootloader honours reboot and continue; the stays-in-fastboot seen after our kernel's excursions comes from how our kernel sent the reboot (reason persistence), not from the bootloader.

About
: walleye-bootimage


<a id="walleye-phone-text-already-printed-fg1-android-partitions"></a>
### walleye-phone-text-already-printed-fg1-android-partitions

Date
: 2026-11-25

Brief
: Three 'missing' captures already exist as text a phone printed: our kernel's qcom-battery read (fg1, 2026-11-19) and Android's root /proc/partitions (run 2026-11-23); now fixtures with sources

Question
: Does the remaining phone text for the host selftests need a new boot procedure, or is it already in the lab's material?

Found
: ~/lab-material/walleye/fg1-try1 holds power-supply-facts.txt and dmesg.txt of fg1 (our kernel, pmi8998-fg probed: qcom-battery capacity 99, voltage_now 4374500 uV = fastboot 4374 mV); bootchain-2026-11-23-gpt-equal-run3 holds Android's /proc/partitions read as root (159 lines) beside its by-name listing. The 'Permission denied' of 2026-11-25 was one unrooted visit; the reader runs as root. Copied under research/ and cut into fixtures power-supply-facts-fg1-2026-11-19, dmesg-fg1-2026-11-19, proc-partitions-android-b-2026-11-23 with SOURCES rows (sources gate: 18 sourced, 0 refused). fuel-gauge-selftest now passes the fg1 read against fastboot 4374 and fails it against 4574. Not in the material: display-late reader answers as printed, and the part-compare pair's Android half; those need one read each.

About
: walleye-bootimage

Material
: research/walleye-phone-text-from-material/2026-11-25/


<a id="walleye-android-touch-capture-2026-11-25"></a>
### walleye-android-touch-capture-2026-11-25

Date
: 2026-11-25

Brief
: Android b part-compare capture of touch (10 answers, read only): gpio, regulator, dt-i2c kept as fixtures; the selftest reads them

Question
: What does the stock Android b print for the part-compare touch list, as fixture text for part-compare-selftest?

Found
: tests/host/part-compare.sh capture touch android: 10 answers captured, adb root restarted adbd only, nothing written to the phone. Android 4.4.302 names the touch driver synaptics_dsxv26 on i2c 0-0020. gpio, regulator and dt-i2c kept under tests/fixtures/phone-text with SOURCES rows; part-compare-selftest now diffs them against a fake ours and passes.

About
: walleye-bootimage

Material
: research/walleye-android-touch-capture/2026-11-25/


<a id="walleye-ufs-root-recipes-rebuild-equal"></a>
### walleye-ufs-root-recipes-rebuild-equal

Date
: 2026-11-25

Brief
: ufs-root, ufs-root-booted-slot and production rebuild equal from recipes; their two scripts retired

Question
: Do the images of build-ufs-root-image.sh and build-ufs-root-production.sh rebuild byte for byte without them?

Found
: Yes: image ensure --rebuild from recipes (ufs-root: control ufs-match + Image.gz + ramdisk + cmdline; slot: control ufs-root + ramdisk + cmdline; production: control slot + Image.gz + ramdisk + cmdline) equals c3373d71, e337de53, b74af863. Parts are unpacked from the declared images (the kernel part is the unpacked kernel less the 90361-byte appended dtb: with it, swap appends the dtb twice, first try c48381bf). The production image's kernel is still the int/walleye/ufs-on/v7.3/1 tag's by its unpacked Image.gz; ufs-match keeps its script (no recipe: it is the root control).

About
: walleye-kernel-dts


<a id="walleye-slpi-image-kernel-pas"></a>
### walleye-slpi-image-kernel-pas

Date
: 2026-11-25

Brief
: The shipped UFS-off kernel has QCOM_Q6V5_PAS and the MDT loader as modules and the ramdisk has none: the SLPI image needs a kernel config change

Question
: Can the shipped UFS-off kernel start remoteproc_slpi from a ramdisk that carries the firmware?

Found
: No: in every kernel build read (out-z, out-display-late, out-ufsm) QCOM_Q6V5_PAS, QCOM_MDT_LOADER, QCOM_SYSMON, GLINK_SMEM, PDR_HELPERS are =m; walleye.config makes only QRTR, QRTR_SMD, PD_MAPPER =y. The image needs those =y in a new int tag, or modules matching the kernel.

About
: sensors

Material
: research/walleye-slpi-image-kernel-pas/2026-11-25/


<a id="walleye-ufs-on-kernel-build-declared"></a>
### walleye-ufs-on-kernel-build-declared

Date
: 2026-11-25

Brief
: device.toml declares [kernel_builds.walleye-ufs-on]; two Nix builds from int/walleye/ufs-on/v7.3/1 equal, f132e0f2...0baa

Question
: Can lpoco bringup image ensure build the UFS-on kernel (pmic-wdt, fuel-gauge RFC, ufs-match-android) from its tag, twice equal?

Found
: Declared: tag int/walleye/ufs-on/v7.3/1, rev 5caddde2, epoch 1795421025 (the tag's time), configs walleye.config afcb3fe2, walleye-diag.config 10a6010a, walleye-ufs-root.config dd75a730 (the fragments the retired build-ufs-root-production.sh merged), target Image.gz. Build 1 ended in Nix's hash mismatch giving f132e0f2a857f200e1edd70a70bb123caa79c3275c5a5fa634a33e8d4e530baa; build 2 with it was accepted: equal (logs in material). tests/host/kernel-build.sh walleye-ufs-on passes. NOT the shipped production kernel (that one was built by hand: its bytes are not claimed equal). The ufs-off row in research 2026-11-24 names walleye.config 5424de9b, today's file is afcb3fe2: that row's configs need renewing when it is declared. Next image from this kernel: walleye-next-image-from-an-int-tag.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-25/


<a id="walleye-slpi-image-built"></a>
### walleye-slpi-image-built

Date
: 2026-11-25

Brief
: The SLPI image slpi: kernel with PAS built in (built twice equal), dtb with the running layout, ramdisk with slpi_v2.mdt and b00-b14; five proofs pass on the host

Question
: Can a UFS-off image carrying the SLPI start be built reproducibly without a new tag and without firmware in git?

Found
: Yes. The existing tag int/walleye/ufs-off/v7.3/1 already holds the list's one topic at its tip (8b2283da), so no new tag is needed: only walleye.config changed. [kernel_builds.walleye-ufs-off-slpi] (tag 41f3b5fd, configs walleye.config 695954ce) built in Nix twice with cc051a6e30369c0867245af7a1811e0059ebf6832ee2a2c1cba0bb8f823c16b7; the kernel's own IKCFG shows QCOM_Q6V5_PAS, QCOM_SYSMON, RPMSG_QCOM_GLINK_SMEM, QCOM_MDT_LOADER, QRTR, QRTR_SMD, QCOM_PD_MAPPER =y (capture kernel-ikconfig-slpi-options.txt). lpoco bringup kernel assemble ufs-off REFUSES today: six commits of topic/pmic-wdt-wake-in-suspend carry no upstream-item tag, so the live list cannot assemble a NEW tag until the topic's owner tags them (not changed by this builder). dtb 782de8ee... built on a worktree of the tag with dt/ and the fuel gauge RFC commits as build-kernel.sh does: tests/host/dtb-slpi-carveout.sh passes. Ramdisk 348dbd45... (build/initramfs-slpi/README.md), 16 slpi_v2 files, built twice equal. Image slpi 7c7dff61...c6bd: ensure and ensure --rebuild equal, ufs-off-image.sh pass, image check 12 ok, header, size and AVB footer z21's. The ramdisk part enters the Nix store by seed (world-readable on this single-user machine): the phone's firmware is vendor code, not personal data (unlike modem data). Not done: qrtr tools; the dtb itself is a seeded part (its recipe is the commands in this row's material), not a Nix build.

About
: sensors

Material
: research/walleye-slpi-image-kernel-pas/2026-11-25/


<a id="walleye-slpi-qrtr-lookup-in-ramdisk"></a>
### walleye-slpi-qrtr-lookup-in-ramdisk

Date
: 2026-11-25

Brief
: qrtr-lookup is in the SLPI ramdisk: static aarch64 from the pinned qrtr source, built twice equal; ramdisk 59d0cb60, image slpi b9819427 rebuilt equal

Question
: Can the SLPI image carry qrtr-lookup, so a service list can be read, without a new download, a new tag or a system Rust target?

Found
: Yes. rootfs/pins pins qrtr 29e36ae1 (archive sha256 66f846c4, already in the rootfs build's download cache); the host's aarch64-linux-gnu-gcc builds src/lookup.c + lib/{logging,qmi,qrtr}.c static, stripped, with -ffile-prefix-map: twice 409c81c5...ea15 (ELF aarch64, statically linked); tests/host/qrtr-lookup.sh rebuilds it from the pinned archive and fails on a wrong declared sha256 (seen failing before build/initramfs-slpi/qrtr-lookup.sha256 existed). The spec's control (no qrtr line) still gives the old ramdisk 348dbd45; with the line the ramdisk is 59d0cb60 (twice equal) and cpio lists bin/qrtr-lookup. [images.slpi] recipe ramdisk and sha256 moved: image b98194279d75...74365b2, ensure --rebuild twice equal, ufs-off-image pass, image check 12 ok, image-recipe pass; the old image 7c7dff61 is replaced in ~/Projects/walleye-build/images-slpi (SHA256SUMS-slpi). The kernel has QRTR and QRTR_SMD =y, so no module is needed. NOT KNOWN YET: that qrtr-lookup lists services on the phone: that is the procedure's read, not run. The procedure itself (and its rehearse pair) is NOT built in this part.

Sources
: file:rootfs/pins

About
: sensors

Material
: research/walleye-slpi-qrtr-lookup/2026-11-25/


<a id="walleye-slpi-boot-judged-words"></a>
### walleye-slpi-boot-judged-words

Date
: 2026-11-25

Brief
: The words the SLPI boot judges (remoteproc states, name slpi, 'is now up', qrtr-lookup's table) come from kernel and qrtr source lines; no phone text of the SLPI running exists yet

Question
: Which words may the SLPI boot's judging functions rely on before any phone has printed them, and where does each come from?

Found
: Four, each with its source line in source-lines.txt (Linux 7.2.2 tree of the porthole; the lab kernel is v7.3, so a moved word is NOT KNOWN YET): the state files print offline, suspended, running, crashed, deleted, attached, detached, invalid (remoteproc_sysfs.c 166-174); the remoteproc's name is slpi (qcom_q6v5_pas.c 1292, msm8998-slpi-pas takes msm8996_slpi_resource_init, name = sysmon_name at 766); the kernel says 'powering up slpi' and 'remote processor slpi is now up' (remoteproc_core.c 1935, 1308); qrtr-lookup prints a header '  Service Version Instance Node  Port' and one row of five numbers per service (lookup.c 203, 243). The negative case is tested on a captured kernel log of our image (dmesg-ufs-root-20261125-043720.cap: a remoteproc device line, no slpi line). The first real run's read.txt and dmesg.txt are the first captured text; the tests then move onto it. Also seen: the descriptor's firmware_name is slpi.mdt while the image carries slpi_v2.mdt, so the dts firmware-name must say it (not checked here).

About
: sensors

Material
: research/walleye-slpi-boot-judged-words/2026-11-25/


<a id="walleye-slpi-boot-first-text"></a>
### walleye-slpi-boot-first-text

Date
: 2026-11-25

Brief
: The SLPI boots from the phone's own firmware on our kernel: remoteproc slpi running, 'is now up' at 2.18 s, no failure line, qrtr-lookup lists 23 services

Question
: Does remoteproc_slpi come up with slpi_v2.mdt on the SLPI image, and what does qrtr list?

Found
: Run 2026-11-25 (procedures/slpi-boot-on-the-pixel-2.rs, 18 steps passed, phone back on Android slot b, card/boot chain/slot flags as before). remoteproc0 slpi running; dmesg: powering up slpi 1.97 s, now up 2.18 s. qrtr on node 9: service registry locator/notification, subsystem control, test services, 13 services of id 349-362 instance 50 and 5 more (280,263,306,264,347), all unknown to qrtr-lookup. First captured text of the SLPI: research/walleye-slpi-boot-qrtr/ (read.txt, dmesg.txt, verdict.txt). The judge tests can move onto it. Carve-out 0x5800000 not touched; the 15 MiB layout worked.

About
: sensors


<a id="walleye-slpi-qrtr-ids-349-362-not-known"></a>
### walleye-slpi-qrtr-ids-349-362-not-known

Date
: 2026-11-25

Brief
: qrtr ids 349-362 instance 50 on the Pixel 2 SLPI: no open source read names them; not known yet

Question
: Which services are qrtr ids 349-362 (instance 50) that the Pixel 2 SLPI lists as <unknown>, and which is the sensor service?

Found
: Read: the LWN cover letter of the QRTR bus / Sensor Manager series, the postmarketOS SSC wiki page, and the author's blog part 2. They say the MSM8998 SLPI serves a QMI Sensor Manager after the AP provides a Sensor Registry, and that qrtr-lookup lists it, but none gives ids 349-362, instance 50, or the Sensor Manager's id. Capture: research/walleye-slpi-boot-qrtr/read.txt (kept as tests/fixtures/phone-text/slpi-boot-qrtr-read.cap). Not read: the series' sns_smgr.h, the vendor kernel source, Android's own logs. So the names stay not known yet. Effect: slpi-sensor-service.sh skips a table of unnamed services with 'not known yet'. Next: read sns_smgr.h of the series against the ids.

Sources
: src-lwn-qrtr-sensor-manager-2025,src-pmos-wiki-ssc,src-emainline-ssc-p2

About
: sensors


<a id="walleye-image-recipes-b-a5-rebuilt-equal"></a>
### walleye-image-recipes-b-a5-rebuilt-equal

Date
: 2026-11-25

Brief
: A recipe for b-a5 (control b-r5 plus the Alpine-in-RAM ramdisk) rebuilds its declared sha256

Question
: Does b-a5 rebuild equal from b-r5 and its ramdisk part?

Found
: Measured 2026-11-25: image ensure b-a5 --rebuild equal (ensure-ba5.txt); image-recipe.sh b-a5 passes. Kernel and dtb are b-r5s, only the ramdisk differs; the ramdisk enters from the seed like the other ramdisk parts (not proved by a recipe of its own: its build is walleye-ramroot --build now).

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-25-b-a5/


<a id="walleye-image-recipes-wdt1-rebuilt-equal"></a>
### walleye-image-recipes-wdt1-rebuilt-equal

Date
: 2026-11-25

Brief
: wdt1-a and wdt1-b rebuild equal from recipes, but wdt1-a's 168-byte command line is over the 160 budget, so the rows are not declared

Question
: Do the two own-kernel wdt1 images rebuild equal from recipes, and can the recipes land?

Found
: Measured 2026-11-25: image ensure wdt1-b --rebuild builds wdt1-a (control z20, kernel/dtb/ramdisk/cmdline parts) then wdt1-b (control wdt1-a, kernel part), both equal (ensure-wdt1.txt). make land-check refused the rows: header cmdline 168 bytes over 160, and wdt1-a/b are bootable ([kernels] test), so no excuse. The rows and the seed way are in the README. Next: shorter dyndbg (new sha256) or retire the pair.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-25-wdt1/


<a id="walleye-wdt1-shorter-dyndbg-rebuilt-equal"></a>
### walleye-wdt1-shorter-dyndbg-rebuilt-equal

Date
: 2026-11-25

Brief
: wdt1-a with dyndbg by basename (151-byte command line) and wdt1-b rebuild equal twice from recipes; new sha256s 7630009d and 4a4ae255 declared

Question
: Does the wdt1 pair rebuild equal with a command line inside the 160-byte header budget?

Found
: Measured 2026-11-25: wdt1-a's line with dyndbg="file pm8916_wdt.c +p" is 151 bytes (walleye-cmdline-budget pass); image ensure wdt1-b --rebuild, run twice, says built from its recipe equal to the declared sha256 for wdt1-a (7630009d5317...0820) and wdt1-b (4a4ae255e5fe...3c1a); kernel, dtb and ramdisk parts are the shipped pair's (sha256s as before); only the header line and so both images' sha256 changed. dyndbg's file query matches a basename (kbasename in lib/dynamic_debug.c): whether the driver's two dev_dbg lines still print on the phone is not known yet, the pair's first boot rides on the next pmic-watchdog-v1 run.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-25-wdt1/

Supersedes
: walleye-image-recipes-wdt1-rebuilt-equal


<a id="walleye-image-recipes-any-order-rebuilt-equal"></a>
### walleye-image-recipes-any-order-rebuilt-equal

Date
: 2026-11-25

Brief
: b-r2 and b-rp2 rebuild equal from recipes (b-r2: control b-r5 + the any-order dtb + its ramdisk; b-rp2: control b-r2 + its ramdisk)

Question
: Do the any-order images rebuild equal from b-r5 and their own parts?

Found
: Measured 2026-11-25: image ensure b-r2 and b-rp2 with --seed and --rebuild gave 'rebuilt from its recipe, equal to its declared sha256' (ensure-*.txt; the flags are not in the capture); image-recipe.sh passes for both (recipe-*.txt, a dry run, so its store paths differ). Parts as unpacked (unpacked-part-hashes.txt): dtb 1c3b57f0 (any-order.dtb of SHA256SUMS-display-any-order, b-r5's is 95f3a8a0), ramdisks b6ff834e (delay 2) and fcff3297 (panel before msm, b-rp2.diff); both enter from the seed. Not captured: that header and cmdline equal b-r5's - the equal rebuild is the proof. The dtb and ramdisk builds stay build-display-any-order-images.sh's.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-25-b-r2-rp2/


<a id="walleye-image-recipes-remaining-are-seeds"></a>
### walleye-image-recipes-remaining-are-seeds

Date
: 2026-11-25

Brief
: z20, l6 and ufs-match have no control image and no kernel build that matches theirs: they stay seeds; the alpine rootfs and walleye-reboot are not boot images

Question
: Which [images.*] rows still lack a recipe, and can each get one that image ensure proves?

Found
: Read from main 2d2026a. z20, l6, ufs-match: no [images.*] row is their control (z21, l7, b1, ufs-root and others take them as control), so a recipe would need every part (kernel, dtb, ramdisk, cmdline) plus header and AVB footer from nothing; their kernels were built by hand (z20 diagnostic config, dirty tree - research walleye-kernel-build-declared-reproduces-itself: a shipped kernel cannot be matched), so no [kernel_builds] row yields their kernel sha256. lab-tools README: an input with no recipe is a seed, said 'not proved, it has no recipe (a seed)' by ensure --rebuild, not failed. They stay seeds, the roots every recipe chain ends in. alpine-rootfs, -v3, -v4, -v5, -v1-no-key are ext4 files made by tools/walleye-rootfs (twice equal by their own record), and walleye-reboot is a static binary made by build/build-reboot-bin.sh: neither is a boot image, so image swap cannot be their recipe. Not measured: no ensure was run in this look; the finding is read from the manifest and recorded research.

About
: walleye-bootimage


<a id="walleye-build-z21-script-retired"></a>
### walleye-build-z21-script-retired

Date
: 2026-11-26

Brief
: build-z21.sh retired: image z21 rebuilds equal from its recipe (lpoco bringup image ensure z21, sha256 bdc0a891...)

Question
: May build-z21.sh retire under the rule that its image rebuilds byte for byte first?

Found
: 2026-11-26: lpoco bringup image ensure z21 gave /nix/store/6vmx4fp4...-boot-z21.img and sha256sum of it is bdc0a89179d2d7fdb75e729515fcaadb9a501d4c6fdb835dc1fc3cff4639c7ff, the declared one. Script removed; comments in build-pmic-wdt-v1/fuel-gauge/drv2624 now say DTBO as in ufs-gate.sh; the gate selftest no longer excuses it and passes. Not retired, not judged yet: z20 (control, no recipe), l6 (stripes image), ufs-match (control), the z-series, vendor, pk, display experiments.

About
: walleye-kernel-dts


<a id="walleye-transport-serial-check-source"></a>
### walleye-transport-serial-check-source

Date
: 2026-11-26

Brief
: The transport run's serial check comes from the proof of walleye-transport-real-phone-run: the adb serial equals the [fastboot] serial

Question
: What says the adb serial must equal the declared one?

Found
: The proof of backlog item walleye-transport-real-phone-run (docs item transport-real-phone-run), point (4): the adb serial from [fastboot] equals adb's own. adb get-serialno's own text is not captured yet (not known yet); the first run keeps it in transport.txt.

About
: walleye-bootimage


<a id="walleye-transport-real-phone-run-passed"></a>
### walleye-transport-real-phone-run-passed

Date
: 2026-11-26

Brief
: Transport run on the real Pixel 2 (Android b): rehearsal 7/7, real run 12/12; adb serial = [fastboot] serial, reboot bootloader honoured, slot b kept

Question
: Do the declared transports work on the real Pixel 2?

Found
: Rehearsal 7/7, then the real run 12/12 (transport.txt kept): adbd as root, the library's read_slot over [connections.android] read _b, adb's serial equals [fastboot]'s, adb reboot bootloader reached fastboot (13 s) listing current-slot equal to adb's, fastboot reboot returned Android in 36 s, slot b again. Nothing written or flashed; phone ends on Android b.

Sources
: walleye-transport-serial-check-source

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-26/


<a id="walleye-display-at-boot-step-groups-run-passed"></a>
### walleye-display-at-boot-step-groups-run-passed

Date
: 2026-11-26

Brief
: Display at boot on step groups, real Pixel 2 (b2): 13 of 13 modules ok, card0-DSI-1 connected, stop at ask 14 unanswered, way back to Android

Question
: Does display-at-boot-on-the-pixel-2 on the step groups boot b2 with every display module ok and the connector connected, stop at the first look, and leave Android?

Found
: Unattended run 2026-11-26 (answer limit 60): checks 1-3 passed, b2 booted once, back as USB 1d6b:0104 after 18 s, shell answers, 13 of 13 display modules ok, card0 and card0-DSI-1 connected, 88 display lines recorded (walleye-display: ok at 2.5 s), backlight written once through sysfs c994000.dsi.0=127 with 0 backlight lines in the log. Stopped at ask 14 (nobody answered, expected); way_back passed; phone on Android, adb device. The glass was not looked at.

About
: walleye-attend-program-display


<a id="walleye-display-delay-step-groups-run-result"></a>
### walleye-display-delay-step-groups-run-result

Date
: 2026-11-26

Brief
: Display delay bisect on step groups, real Pixel 2: 39/39 steps, 13/13 modules at every delay; clean only at 25 s, signs at 5,15,35,50 - no single flip point

Question
: Where between 2 s and 66 s of uptime do the display signs (SMMU faults, rcg warnings, DSI -110) stop, run on the step groups?

Found
: Table (delay reached smmu rcg dsi110): 5 5 10 4 5; 15 16 10 4 5; 25 25 0 0 0; 35 35 10 0 0; 50 50 10 0 0, all 13 of 13 modules ok. Only 25 s clean; 35 and 50 show SMMU faults again, so the earlier flip at 25 s (walleye-display-delay-bisect-flips-at-25s) does not hold as a threshold: the signs are not monotone in delay. Table kept in ~/lab-material/walleye/display-delay-b-d-20261126-085956/table.txt. Phone back on Android slot b, nothing flashed.

About
: walleye-attend-program-display


<a id="walleye-touch-step-groups-run-result"></a>
### walleye-touch-step-groups-run-result

Date
: 2026-11-26

Brief
: Touch events on z21 on step groups, real Pixel 2: boot, touch controller listed, reader EVENTS-READY, stop at swipe ask unanswered, way back to Android

Question
: Does procedures/touch-events-on-z21.rs run on the library's step groups unattended?

Found
: Run by walleye-keeper 2026-11-26 (bin/attended run touch-events-on-z21 --answer-limit 60). Checks 1-3 passed; step 4 fastboot; group phone_ready booted z21 once (left fastboot 15 s, back as USB 1d6b:0104 after 18 s); checks 6-10 passed (phone and shell answer, dmesg saved, touch controller listed, reader window 120 s); step 11 reader started; check 12 EVENTS-READY. Ask 13 (swipe) stopped: nobody answered within 60 s - the expected stop. Way back via bin/attended run way-back-on-the-pixel-2 passed; phone-state: Android over adb. No go was open; nothing flashed. Nobody touched the glass, so touch events themselves are not known yet.

About
: walleye-attend-program-display


<a id="walleye-pmic-step-groups-run-result"></a>
### walleye-pmic-step-groups-run-result

Date
: 2026-11-26

Brief
: PMIC procedure on step groups, real Pixel 2: wdt1-a boots, watchdog1 probed, S2 type 0x07, stop at ask 10 unanswered, way back to Android

Question
: Does pmic-watchdog-v1-on-the-pixel-2 run unattended on the step groups to its first ask?

Found
: Run 2026-11-26 (run walleye-keeper): checks 1-3 ok, wdt1-a booted once (fastboot left after 15 s, USB 1d6b:0104 after 18 s), phone and shell answered, dmesg saved, watchdog1 probed with S2 type 0x07 (firmware type 0x1), stopped at ask 10 with nobody answered in 60 s, way back passed, phone on Android (phone-state: adb device). Exit 1 is the expected stop. The reboot and bite tests still need the author at the phone.

About
: walleye-attend-program-display


<a id="walleye-adb-root-from-library-run-passed"></a>
### walleye-adb-root-from-library-run-passed

Date
: 2026-11-26

Brief
: Transport run on the real Pixel 2 with adb root left to the library: 12/12, the library's root step the only one, the phone ends on Android b

Question
: Does procedures/transport-on-the-pixel-2.rs pass with no step of its own asking adb root?

Found
: Run by walleye-keeper 2026-11-26 through bin/attended (the pinned runner; the global lpoco-attended 0.45.4 refuses [connections.android] at device.toml line 23 - it is older than the pin 0.46.3). Dry run 12/12, real run 12/12. Only step 3 'the phone is on Android (the library asks adbd for root)' asks root; slot _b read, serial check ok, adb reboot bootloader then fastboot reboot ok, ended on Android slot b. No refusal text printed. Log: $AGENT_BUILD transport-run-1795694575.log (kept off git). transport.txt was not produced by this runner.

About
: walleye-bootimage


<a id="walleye-nfc-android-dtb-read"></a>
### walleye-nfc-android-dtb-read

Date
: 2026-11-26

Brief
: NFC from the live Android dtb: nq-nci at 0x28 on i2c@c1b6000, IRQ gpio92, VEN gpio12, FIRM gpio93, eSE pwr 30, clear_n 29, clkreq PM8998 gpio21, clk BB_CLK3

Question
: Which I2C address, GPIOs, clock and supplies does Android's dtb give the NFC controller of walleye?

Found
: Read as adb root from /proc/device-tree on 2026-11-26 (userdebug, slot b, nothing changed): soc/i2c@c1b6000/nq@28, compatible qcom,nq-nci, reg 0x28, interrupt gpio 0x5c=92 type 4 (level high; interrupt-names nfc_irq), qcom,nq-ven=gpio12, nq-firm=gpio93 (0x5d), nq-clear_n=gpio29, nq-esepwr=gpio30, nq-spi_cs=gpio2 (eSE on spi), nq-clkreq=PM8998 gpio21 (phandle 0x237), clock ref_clk from rpmcc phandle 0x3e id 0xc4de7dad? (qcom,clk-src BBCLK3). Pinctrl nfc_active/nfc_suspend: gpio12 and gpio116 pull-up on active (116 is a second enable-group pin, role not read), gpio92 irq pull-up. Android binds the nq-nci driver to 8-0028 (answers on the bus). Not known yet: which mainline QUP node i2c@c1b6000 is, the supply regulators (none named in the nq node: the controller's VDD is board-fixed or via gpio), whether the PN553 mainline nxp-nci driver accepts the pn553 compatible with nq's pins (needs enable=VEN, firmware=FIRM, irq). The node for mainline: nfc@28 { compatible nxp,pn553 ; reg 0x28; interrupts-extended tlmm 92 level-high? ; enable-gpios tlmm 12; firmware-gpios tlmm 93; pinctrl; } on the QUP for c1b6000.

Sources
: lkml-nxp-pn553-binding

About
: nfc


<a id="walleye-build-scripts-batch-1-retired"></a>
### walleye-build-scripts-batch-1-retired

Date
: 2026-11-26

Brief
: 52 build scripts of finished experiments retired as history (c, vendor, pk, ml, t, y, z, early display); list with last commits in research

Question
: Which build scripts name no image row, procedure, test or open item, so they retire as history (batch b)?

Found
: git grep of each build-*.sh, job-*.sh, pk-kernel.sh over code, tests, tools, procedures, device.toml, kernel/, dt/ and open backlog items: 52 named by none (only by records and build/README history). Removed in one change; git keeps them; retired-scripts.txt lists each with its last commit. Kept: all-banner-bootimg-busybox-initramfs-kernel (the first-image method), series scripts (display bisect/late/dtb), display-any-order-images, reboot-bin, fuel-gauge, taimen-walleye, upstream-dts-image, display-image, ufs-match, z11-z13, z20 (seed), pmic-wdt-v1 (open item walleye-wdt-pon-bites-procedure). tests/host/ufs-off-image-selftest.sh passes. 26 build-*.sh left.

About
: walleye-kernel-dts

Material
: research/walleye-retire-build-scripts/2026-11-26/


<a id="walleye-build-scripts-batch-2-retired"></a>
### walleye-build-scripts-batch-2-retired

Date
: 2026-11-26

Brief
: 5 more build scripts of finished experiments retired as history (fuel-gauge, taimen-walleye, property-bisect, fdt-bisect, dtb-bisect); any-order script stays: its dtb and ramdisk are seeds

Question
: Which of the remaining build-*.sh may retire, per the rule that nothing retires a script whose image has not rebuilt equal from its parts?

Found
: git grep over code, tests, tools, procedures, device.toml, kernel and open backlog items: the five named by none (only history records, build/README, series toml data). fg1's kernel is in the ufs-on list. Checked 2026-11-26: image ensure b-r2 (in the store) and b-rp2 (built from its recipe, equal to its declared sha256) - equal, but their dtb and ramdisk enter by sha256 seed that only build-display-any-order-images.sh makes, so it stays (as the 2026-11-25 session log judged). Left: 24 build-*.sh (counted by ls).

About
: walleye-kernel-dts

Material
: research/walleye-retire-build-scripts/2026-11-26/


<a id="walleye-roof-init-phone-ramdisk-builds"></a>
### walleye-roof-init-phone-ramdisk-builds

Date
: 2026-11-26

Brief
: build-initramfs.sh phone builds the roof's init ramdisk on the lab machine (net 42, serial walleye-first-boot); no bootable image carries it yet: every phone-init image has UFS on

Question
: Can walleye-init-from-roof's proof (a keeper boot showing gadget serial walleye-first-boot) be run now?

Found
: Ramdisk built with GEN from out-display-late and busybox-arm64 (sha256 a3d5dd796596..., not yet declared). The only images with the phone init (images/boot-a..i) carry NOTTO-BOOT: UFS on, decision 2026-11-19-walleye-ufs-off-by-a-gate; no procedure boots a phone-init image. The proof rides on the next image built with the roof init that passes the ufs-off gate (e.g. the NFC test-ramdisk try); nothing booted, nothing flashed.

About
: walleye-bootimage


<a id="walleye-nfc-image-built"></a>
### walleye-nfc-image-built

Date
: 2026-11-26

Brief
: The NFC test image nfc builds: nfc@28 on blsp2_i2c2, NFC built in, UFS-off gate passes, rebuilds equal; no kernel patch was needed

Question
: Can walleye's NFC node and a UFS-off test image with the roof's init be built from the Android dtb's facts, and what stays unknown?

Found
: Mainline's i2c@c1b6000 is blsp2_i2c2 (gpio6/7, blsp_i2c8). dt/msm8998-google-walleye.dts gained nfc@28 (nxp,pn553 then nxp,nxp-nci-i2c; irq tlmm92 level high; enable tlmm12; firmware tlmm93; pinctrl nfc_irq_pins, nfc_ctl_pins: labels renamed once, nfc_int_active and nfc_enable_active are the vendor stubs'). The kernel needed no patch: build/walleye-nfc.config sets RFKILL, NFC, NFC_NCI, NFC_NXP_NCI, NFC_NXP_NCI_I2C =y (NFC stayed =m while RFKILL was =m: the first build had them as modules, a ramdisk with none would never have probed). Built on a worktree of int/walleye/ufs-off/v7.3/1 by build-kernel.sh, so no wip/walleye/nfc branch exists: the proof's branch commit would have carried nothing, the node lives in the lab's dts. dtbs_check (lpoco-dt-check, 14 violations before and after, all touch, vibrator and pmic: none on the node, c1b6000 or nfc). The dtbo overlay (entry 3) lands its nq@28 in the stub i2c_8: our node is intact after fdtoverlay. Image [images.nfc] sha256 3ccc7200...4617: slpi's header and cmdline, the new kernel, dtb and the roof's ramdisk (a3d5dd79..., the same bytes as research walleye-roof-init-phone-ramdisk-builds); ufs-off-image.sh passes; lpoco bringup image ensure nfc rebuilds it equal from the seed. NOT KNOWN YET: the clock (BBCLK3, pm8998 gpio21), drive strengths (2 mA assumed), gpio116, the eSE. If nxp-nci does not probe on the phone, the clock is the first thing to read. The roof's init has no hold, petter or banner (research walleye-generated-init-gaps): the keeper's try reads the serial and nfc0 at once.

Sources
: lkml-nxp-pn553-binding

About
: nfc


<a id="walleye-nfc-image-rebuilt-at-net-43"></a>
### walleye-nfc-image-rebuilt-at-net-43

Date
: 2026-11-26

Brief
: The nfc image's ramdisk is rebuilt at net 43: ramdisk b094adc1, image dab25d7f, rebuilds equal, UFS-off gate passes

Question
: Can [images.nfc] be rebuilt with the roof's init at walleye's net 43, and does the method reproduce the recorded net-42 ramdisk?

Found
: build-initramfs.sh phone now takes its net from device.toml's shell_address (43). Known case first: NET=42 gives a3d5dd79 = the recorded ramdisk, so the method is the one that built it. NET=43 gives b094adc1 twice, equal; recipe ramdisk set to it; lpoco bringup image ensure nfc --rebuild twice makes dab25d7f (old 3ccc7200 was net 42), equal to the declared sha256; tests/host/ufs-off-image.sh passes on it; images-nfc/boot-nfc.img and SHA256SUMS-nfc are the new bytes. Kernel and dtb unchanged (78dbbff6, 67fb13fe). Not run on the phone.

Sources
: walleye-nfc-image-built

About
: nfc


<a id="walleye-nfc-boot-run-1"></a>
### walleye-nfc-boot-run-1

Date
: 2026-11-26

Brief
: nfc image booted once from RAM at net 43: nfc-present passes (nfc0 from nxp-nci), but nxp-nci logged read error -121 at 1.19 s; BBCLK3 enable count 0

Question
: Does nxp-nci probe on the Pixel 2 from the nfc@28 node, and does the controller answer?

Found
: procedures/nfc-boot-on-the-pixel-2.rs ran 2026-11-26 15:21, all 10 steps passed, way back to z21 and Android answered. Gadget walleye-first-boot up at 172.16.43.1 (closes the walleye-init-from-roof first-boot proof for the nfc image). nfc-present passes: nfc0 registered by nxp-nci. dmesg: 'nxp-nci_i2c 1-0028: NFC: Read failed with error -121' (EREMOTEIO: no ack/answer on the read), not deferred; ln_bb_clk3 enable count 0 in clk_summary. So present = node probed and nfc0 exists; works is NOT shown: the controller may not be answering (VEN/clock/firmware mode). Folder ~/lab-material/walleye/nfc-boot-20261126-152142 (read.txt dmesg.txt verdict.txt). Next: read VEN gpio12 / FIRM gpio93 levels and BBCLK3 (pm8998 gpio21 clkreq) in a second short boot; tag poll only once the read error is explained.

About
: nfc


<a id="walleye-nfc-clock-and-minus-121"></a>
### walleye-nfc-clock-and-minus-121

Date
: 2026-11-26

Brief
: nxp-nci-i2c takes no clock in mainline, and its -121 before nfc0 is opened is the driver's own cold-mode message, not an I2C fault; the OnePlus 5 node (same SoC) is the form to copy

Question
: How do mainline Qualcomm boards give an NXP NCI chip its clock, and what does nxp-nci's -121 at 1.19 s mean on walleye?

Found
: The binding nxp,nci.yaml has no clocks property (additionalProperties false). drivers/nfc/nxp-nci/i2c.c gets only the enable gpio (GPIOD_OUT_LOW, l.299) and an optional firmware gpio (l.305). In COLD mode, before nfc0 is opened, the IRQ thread sets -EREMOTEIO itself and prints Read failed (l.224-226), and set_mode clears hard_fault (l.56). So the -121 says only that gpio92 was high while the chip was off. No mainline qcom board models the NFC clock (msm8998-oneplus-common.dtsi:207-218, sdm845-oneplus-common.dtsi:493, sdm845-google-common.dtsi:398, sm8150-sony-xperia-kumano.dtsi:496, sdm632-fairphone-fp3.dts:146); the clock runs on PMIC hardware clkreq. sm7325-nothing-spacewar holds a TLMM clkreq pin by pinctrl. RPM_SMD_LN_BB_CLK3_PIN exists for msm8998 (clk-smd-rpm.c:1015) and is used by no NFC node. The OnePlus 5 (msm8998, the same Android layout: irq 92, pinctrl 12 and 116 pulled up) reads tags with enable-gpios = tlmm 116, no firmware gpio, and pinctrl pull-ups on 12, 116 and 92 (Kettunen 2022, https://lkml.iu.edu/2202.3/02782.html). Tell the causes apart with nfc0 opened (nfctool -d nfc0 -1): no ACK at 0x28 means VEN; an ACK and no NCI reply means the clock; firmware framing means gpio93 polarity. Researcher subagent of the walleye coordinator, 2026-11-26, read against the local 7.3 source.

About
: nfc


<a id="walleye-nfc-oneplus5-image-built"></a>
### walleye-nfc-oneplus5-image-built

Date
: 2026-11-26

Brief
: The nfc image carries the OnePlus 5 form of the node (enable gpio116, pull-ups on 12, 116, 92), rebuilt from its recipe with a new dtb: sha256 bb881ba1, UFS-off gate passes

Question
: Does the nfc test image rebuild equal with the node in the OnePlus 5's form, and can the boot open nfc0 to tell VEN, clock and firmware apart?

Found
: dt/msm8998-google-walleye.dts: nfc@28 has enable-gpios on tlmm 116 and no firmware-gpios; nfc_ctl_pins pulls up gpio12 and gpio116, nfc_irq_pins gpio92 (the form of msm8998-oneplus-common.dtsi, research walleye-nfc-clock-and-minus-121). The dtb was built with build-kernel.sh on a worktree of int/walleye/ufs-off/v7.3/1; the build path was tested on a known case first: the old dts built the same way gives 67fb13fe, the dtb of the old recipe, byte for byte. The new dtb is 86550c1e; the kernel (78dbbff6) and the ramdisk (b094adc1, net 43) are the stored ones, unchanged (the full kernel build of this tree is not byte-equal to the stored Image.gz, e45867fa against 78dbbff6, so it was not used). Image [images.nfc] = slpi control with the new dtb: bb881ba1d52bf39dfe49ec1cfdc86ba98e05921184635ec015a584483422646f; lpoco bringup image ensure nfc --seed (the dtb only) says built from its recipe, equal to its declared sha256; tests/host/ufs-off-image.sh passes. The procedure nfc-boot-on-the-pixel-2 gained a step: it reads gpio12, 116, 92 and 93 before and after the open, opens nfc0 with nfctool -d nfc0 -1, runs i2cdetect on the bus of c1b6000.i2c and reads ln_bb_clk3, and says VEN (no ACK), clock (ACK or UU and a timeout) or gpio93 (firmware framing). NOT KNOWN YET: the ramdisk's busybox has i2cdetect but no tool that opens nfc0 (a netlink NFC_CMD_DEV_UP): without it the step says the cause is not known yet and the run reads only the pins and the bus; the answer texts the judge reads (nfctool's, i2cdetect's) are stand-ins from the tools' sources, not captured from a phone; the pin table is the phone's own format (Android b, 2026-11-25). With the driver bound i2cdetect prints UU at 0x28, so the ACK is told by the open's own answer.

Sources
: lkml-nxp-pn553-binding

About
: nfc


<a id="walleye-nfc-up-opener-built"></a>
### walleye-nfc-up-opener-built

Date
: 2026-11-26

Brief
: walleye-nfc-up opens nfc0 over netlink (NFC_CMD_DEV_UP): static aarch64 04edd61f, the NFC ramdisk 973bcb87 and image 65cef2f5 rebuild equal, UFS-off passes

Question
: Can the NFC ramdisk open nfc0 with a small Rust tool and no libnfc, and does the image still rebuild equal?

Found
: tools/walleye-nfc-up (libc and argenv, no libnfc): looks up the generic netlink family nfc in the controller (CTRL_CMD_GETFAMILY), sends NFC_CMD_DEV_UP with NFC_ATTR_DEVICE_INDEX, prints the kernel's ack or errno as it came (exit 1 on an errno, so the procedure's rc= reads it). Numbers are the v7.3 uapi headers' (nfc.h, genetlink.h, netlink.h), pinned by a test against libc's constants. Tests: 6 unit tests with a stand-in kernel (ack, errno 16/19/132, no family, request layout) and one against this host's real kernel (the controller answers nlctrl = id 16, a missing family = errno 2); the built binary on the host prints the real kernel's answer 'nfc0: NFC_CMD_DEV_UP answered: errno 1 (Operation not permitted)' for an unprivileged user (the host has the nfc family; DEV_UP needs root). build/build-nfc-up-bin.sh builds it static for aarch64-unknown-linux-gnu with the cross glibc, as walleye-reboot is built (no rootless musl target was needed): two builds, 04edd61fe57c; ELF aarch64 static-pie. build-initramfs.sh phone gained EXTRA_BIN (unset: b094adc1 as before, checked); with it the ramdisk is 973bcb87 (two builds equal), the image 65cef2f5 (lpoco-bringup image ensure nfc --rebuild: equal to the declared sha256), tests/host/ufs-off-image.sh passes. The procedure nfc-boot-on-the-pixel-2 now runs walleye-nfc-up --index 0 in place of nfctool; its judge still reads the same words (timed out, remote i/o, no such device), which the kernel's errno texts carry. NOT RUN ON THE PHONE: no qemu-user here, so the aarch64 file has not executed anywhere; the first run is the nfc boot (item walleye-nfc-boot-run-2).

About
: nfc


<a id="walleye-nfc-boot-run-2"></a>
### walleye-nfc-boot-run-2

Date
: 2026-11-26

Brief
: NFC boot 2 (OnePlus 5 node, opener): nfc0 opened, kernel acked DEV_UP, VEN gpio116 went high; no nxp-nci line in dmesg; 0x28 not probed

Question
: With the opener in the ramdisk, what does the nfc image say when nfc0 is opened: VEN, clock or firmware?

Found
: Run nfc-boot-20261126-161808 (kept in ~/lab-material/walleye/): image 65cef2f5, nfc-present pass (nfc0). walleye-nfc-up: NFC_CMD_DEV_UP acked ok, rc=0. gpio116 (VEN) low->high with the open; gpio12 high, gpio92 low, gpio93 low (pull down) before and after. dmesg has no nxp-nci line at all (neither success nor the -121 of run 1). ln_bb_clk3 enable count 0 and deviceless (nothing consumes it). i2cdetect did not probe 0x28 (SMBus quick write skipped; the table has no 0x28 row), so the procedure's 'the chip answered' verdict is NOT measured: it rests on the kernel's ack only. Not known yet: whether the PN553 ACKs at 0x28 with VEN high and the clock off; next: read 0x28 with a plain i2c read (i2cget/-r mode) after the open, and try the clock (BBCLK3 via a clk consumer) if it NACKs. Phone left on Android slot b, nothing flashed.

Sources
: walleye-nfc-clock-and-minus-121

About
: nfc


<a id="walleye-nfc-dev-up-ack-is-the-chips-reply"></a>
### walleye-nfc-dev-up-ack-is-the-chips-reply

Date
: 2026-11-26

Brief
: DEV_UP rc=0 is the PN553's own reply: nci_open_device returns 0 only after CORE_RESET, CORE_INIT and init-complete responses came back over i2c

Question
: Run 2 acked NFC_CMD_DEV_UP (rc=0) but 0x28 was not probed: did the chip answer?

Found
: net/nfc/nci/core.c nci_open_device (linux-phone-oco/linux HEAD): after ops->open (nxp-nci: VEN up) it runs __nci_request(nci_reset_req), ops->setup, __nci_request(nci_init_req), post_setup, __nci_request(nci_init_complete_req); each waits on req_completion, which only a response packet from the chip completes (nci_rsp_packet), else -ETIMEDOUT and cleanup. NCI_UP is set and 0 returned only if all three answered. So run 2's ack (research walleye-nfc-boot-run-2) measures that the PN553 answered NCI over i2c at 0x28 with VEN high, gpio93 low, BBCLK3 unused: VEN, the bus and firmware mode are not the fault, and the chip runs without that clock at least to init. A plain i2c read of 0x28 would add nothing and races the bound driver (it needs -f). Not known yet: RF - whether a poll finds a tag. Next: a poll in walleye-nfc-up (START_POLL, TARGETS_FOUND), run once without a tag, then with a tag under the author's go.

About
: nfc


<a id="walleye-nfc-poll-in-tool-built"></a>
### walleye-nfc-poll-in-tool-built

Date
: 2026-11-26

Brief
: walleye-nfc-up --poll SECONDS: START_POLL after DEV_UP on one held socket; static aarch64 ab2cf4c1, NFC ramdisk f4b6c1d7 and image 019b0dce rebuild equal, UFS-off passes

Question
: Can walleye-nfc-up poll for a target after DEV_UP and say 'target found' or 'no target', and does the NFC image still rebuild equal?

Found
: tools/walleye-nfc-up --poll SECONDS (argenv, env WALLEYE_NFC_UP_POLL, default 0 = no poll): after DEV_UP acks, it asks the controller for family nfc and its multicast group "events" (CTRL_ATTR_MCAST_GROUPS), opens ONE socket that joins the group before anything is sent (the kernel stops a poll when the socket that started it closes, and events go to the group), sends NFC_CMD_START_POLL (DEVICE_INDEX, IM_PROTOCOLS 0xfe = every initiator protocol), waits up to SECONDS for NFC_EVENT_TARGETS_FOUND of that device, then NFC_CMD_STOP_POLL when none came (a found target ends the poll in the kernel). Prints 'nfc0: poll N s: target found (NFC_EVENT_TARGETS_FOUND)' or 'nfc0: poll N s: no target'; an errno to START_POLL is an error, exit 1. Numbers are the v7.3 uapi nfc.h and genetlink.h, pinned by a test (libc for the genetlink ones). Tests: 15 unit tests (stand-in kernel: join the group the controller named events not other, target ends it, no target is stopped and waited its time, an event of another device or kind is no target, START_POLL errno stops before the wait, request layout) and one against this host's real kernel (its nfc family lists group events, a socket joins it and reads nothing in 20 ms); 7 binary tests (dry run adds the poll step, poll not a number refused). The procedure nfc-boot-on-the-pixel-2 runs walleye-nfc-up --index 0 --poll 10 under timeout 30; open_judge reads the tool's two poll words into OpenAnswer.poll (target, no target, or not run when the open stopped first, never 'no target') and the verdict for rc=0 says the chip answered NCI init (DEV_UP is acked only after CORE_RESET and CORE_INIT, research walleye-nfc-dev-up-ack-is-the-chips-reply); a test with the tool's own words; 492 tests of the steps crate pass. Build: build-nfc-up-bin.sh twice = ab2cf4c1 (was 04edd61f); build-initramfs.sh phone with it twice = ramdisk f4b6c1d7; control: the same script with the old binary reproduces 973bcb87 and without EXTRA_BIN b094adc1, so the instrument is on its known case; lpoco-bringup image ensure nfc --rebuild twice: image 019b0dce (was 65cef2f5), declared in device.toml with the recipe's ramdisk; tests/host/ufs-off-image.sh passes on it. NOT RUN ON THE PHONE: the aarch64 file has not executed anywhere; no tag was held to a reader here, so 'target found' has never been seen on real input (the first run is walleye-nfc-poll-run-no-tag, the known case 'no target'). Not read: the target's own data (GET_TARGET: protocols, NFCID1), left out on purpose. Review by the programmer subagent fixed before landing: a START_POLL errno after a good DEV_UP is a failed poll with cause 'answered' (not the clock); events that come between a request and its answer are kept for the wait; a refused STOP_POLL is said; --poll above 3600 s is refused; the host kernel test returns when the host has no nfc family. The seq pick in the socket's exchange has no test of its own (needs a real socket pair).

About
: nfc


<a id="walleye-nfc-poll-no-tag-run"></a>
### walleye-nfc-poll-no-tag-run

Date
: 2026-11-26

Brief
: NFC boot 3 (poll 10 s, no tag): DEV_UP acked, poll started and ended 'no target' rc=0; the phone back on Android slot b

Question
: Does the poll instrument start and end 'no target' in its time with no tag near (its known case)?

Found
: nfc image booted once from RAM at net 43 (procedure nfc-boot-on-the-pixel-2, 11 of 11 steps). nfc-present passes (nfc0 from nxp-nci). open.txt: walleye-nfc-up nfc0 DEV_UP answered ok, 'poll 10 s: no target', rc=0. gpio116 (VEN) went low to high with the open, 12/92/93 unmoved. i2cdetect shows no 0x28 (the chip is held by the driver, as before). BBCLK3 enable count 0 as before. Way back passed; Android slot b answers over adb. Kept in ~/lab-material/walleye/nfc-boot-20261126-175721/.

Sources
: walleye-nfc-dev-up-ack-is-the-chips-reply

About
: nfc


<a id="walleye-device-config-elixir-parts-3-6"></a>
### walleye-device-config-elixir-parts-3-6

Date
: 2026-11-26

Brief
: Elixir tree (udc, 603421f) holds the audio, thermal, touch idc, WCNSS and insmod files; insmod.cfg is the HTC list, the idc and thermal are small and usable as references

Question
: What do the Elixir tree's init.insmod.cfg, synaptics_dsxv26.idc, thermal-engine.conf, thermal_info_config.json, WCNSS_qcom_cfg.ini, mixer_paths_tavil.xml and audio_platform_info_tavil.xml give the bring-up steps?

Found
: All seven files exist on branch udc (commit 603421f), read only, nothing copied. (3) init.insmod.cfg is 5 lines: HTC synaptics_dsx_core/fw_update/rmi_dev, htc_battery, wlan - no display order, so our L7 order has no vendor counterpart here; the vendor_a copy is the real list. (5) synaptics_dsxv26.idc (muskie, Apache 2.0): internal touchScreen, orientationAware, size diameter scale 42.09 bias -21.91, pressure amplitude scale 0.0125 - userspace calibration only, no I2C or firmware config; the Synaptics S3708AR node needs none of it. (4) thermal-engine.conf: skin sensor back_therm limits cluster1 to 1804800 kHz at 40 C, 1497600 at 42 C, 1190400 at 47 C, GPU capped at a virtual hot-skin 39 C, monitors at 50/52/54 C; thermal_info_config.json names tsens_tz_sensor1-13, battery, usb_port_temp, back_therm - so mainline thermal zones for step thermal-zones-sane map tsens sensors 0-13 plus back_therm (a pm8998 ADC channel) with trips near 40-54 C. (6) WCNSS_qcom_cfg.ini (671 lines) is the wlan.ko (qcacld) config: channel bonding, NAN, 11d/11h; the ath10k wcn3990 path does not read it, only its MAC and regulatory hints matter. (2) mixer_paths_tavil.xml (2293 lines, 514 paths) routes through QUAT_MI2S_RX/TX and SLIMBUS for the WCD934x; audio_platform_info_tavil.xml gives acdb ids per SND_DEVICE - for walleye-adsp-q6-mi2s the QUAT MI2S backend is the one to match, SLIM the codec side; the ACDB ids are Qualcomm tuning we do not use.

Sources
: src-projectelixir-device-google-walleye

About
: walleye-device-config-sources-read


<a id="walleye-cmdline-cut-after-c1-harmless"></a>
### walleye-cmdline-cut-after-c1-harmless

Date
: 2026-11-26

Brief
: C1 settles it: slot a's bootloader path cuts the tail for any image; C2 and C3 are void by their own rule; the cut is harmless while root=PARTUUID, no check left

Question
: What is left to check after C1's cut on slot a (RAM boot, 1141 chars, ends at androidboot.pk, no slot_suffix)?

Found
: The plan in cmdline-cut-checks.md (research walleye-cmdline-tail-cut-candidates) reads C1 as: cut at pk means the slot-a path cuts whatever the image. C1 ran exactly that: a RAM-booted debug image (149-char header, not flashed) was cut on slot a (run 20261125-085235). So the cause is on the bootloader side with slot a current, not our header, kernel, ramdisk, DTB or footer; C2 (stock image flashed to boot_a) was only for a whole tail and is void; C3 (our image with stock header fields flashed to boot_a) could only separate header fields from sizes, which a RAM boot with a different header already did not change, and it needs a boot_a flash for no gain. Nothing the cmdline's slot words carry is needed: step 21 takes the slot from root=PARTUUID (run 12 passed that way). Cause stays not proven (the bootloader is closed and not read); it is recorded as known-unexplained, not broken. Reopen only if something needs androidboot.slot_suffix or words after pk (then read it from slot b, where the line is whole, or flip the question to why slot b is whole). No phone work queued.

About
: walleye-bootimage

Supersedes
: walleye-cmdline-tail-cut-candidates


<a id="walleye-pon-read-after-bite-the-way"></a>
### walleye-pon-read-after-bite-the-way

Date
: 2026-11-26

Brief
: PON reasons after a bite: read raw 0xC0..0xCB in our image via fastboot after one vol-down+power hold; Android getprop second; a no-bite control read first settles what a key press leaves

Question
: How are PON_REASON1, PON_ON_REASON, POFF_REASON1 and WARM_RESET_REASON1 read after a watchdog bite on walleye, given the charger screen has no adb and Android's dmesg is already a second boot?

Found
: READ this session in the vendor msm driver (qpnp-power-on.c, whole file fetched): PM8998 is PON gen2; offsets PON_REASON1 0xC0, WARM_RESET_REASON1 0xC2, POFF_REASON1 0xC5, PON_OFF_REASON 0xC7, FAULT_REASON1 0xC8, S3_RESET_REASON 0xCA (gen1: 0x08, 0x0A, 0x0C). This settles the offsets the earlier row left open: the driver has no separate PON_ON_REASON register - warm vs cold is WARM_RESET_REASON1 non-zero (qpnp_pon_is_warm_reset). On gen2 the driver reads 0xC7 first and only then POFF_REASON1 (0xC5, bit 2 = PMIC_WD per mainline), FAULT_REASON1 (0xC8/0xC9) or S3_RESET_REASON (0xCA), by which of the POFF_SEQ/FAULT_SEQ/S3_RESET_SEQ bits is set; a procedure reading only 0xC5 can miss a bite recorded elsewhere, so read 0xC0..0xCB raw. At probe the vendor driver stores WARM_RESET_REASON then clears it: the first Linux that probes the PON eats it, so Android's kernel after the press shows the warm bit once and a later reader sees zero; reading in our image before Android boots keeps it. It logs 'Power-on reason: X and cold/warm boot' and 'Power-off reason: Y' at probe (Android's own reading; needs dmesg access, which a user build may refuse). WAYS: (a) phone returns by itself (warm bite): adb getprop ro.boot.bootreason / sys.boot.reason, no hand; (b) charger screen or off, nothing answers, so ONE physical act: power+volume-down hold to the bootloader (fastboot lists the phone), then fastboot boot of our reader image (a jump, not a PMIC reset - recalled, to confirm) reads 0xC0..0xCB raw through regmap debugfs; (c) a plain power press boots Android: only getprop and, if allowed, dmesg lines, and Android's kernel eats the registers first. NOT MEASURED: whether POFF_REASON1/0xC7/WARM_RESET_REASON1 survive the bootloader and a key press on this phone, and whether the bootloader clears them. A CONTROL with no bite settles it: power the phone off by a known cause (adb reboot -p, or a hold-down hard reset), then path (b), read the same registers - it counts what a key press and the bootloader leave, at no risk to the phone, the author's hands only for the hold. Not read: mainline qcom-pon.c for a PON reason print, and the bootloader's own boot-reason rule (closed).

Sources
: vendor-qpnp-power-on-c,qcom-pmic-pon-reset-status,mainline-pm8916-wdt-c,android-bootstat-reasons

About
: walleye-pmic-wdt-v1-image


<a id="walleye-tas2557-v3-builds"></a>
### walleye-tas2557-v3-builds

Date
: 2026-11-26

Brief
: Boiano's TAS2557 v3 applies to v7.3 as topic/walleye-tas2557-v3: binding check clean, driver builds W=1 clean, walleye overlay merges; supplies, INT and firmware still unknown

Question
: Does Boiano's v3 apply to our v7.3, pass dt_binding_check, build W=1, and does a walleye node for the 0x4c/0x4d pair merge into the board dtb?

Found
: Yes to all four (research folder README, captured outputs). Open: the amps' four supplies (stock node names none), which pm8998 gpio is INT, firmware-name and TDM slots: only a boot try with the phone's own firmware answers them.

Sources
: lkml-boiano-tas2557-v3,lkml-broonie-tas2557-v3-review

About
: walleye-audio-haptics

Material
: research/walleye-tas2557-series/2026-11-26/


<a id="walleye-pon-read-image-built"></a>
### walleye-pon-read-image-built

Date
: 2026-11-26

Brief
: pon-read: wdt1-a with /bin/pon-block in its ramdisk; swapping wdt1-a's own ramdisk back gives wdt1-a byte for byte; rebuilds equal from its recipe

Question
: What is the smallest change to an image we have that reads the PON block 0xC0..0xCB raw, built and proven on the host?

Found
: The packing of build-pmic-wdt-v1.sh (gen_init_cpio -t 0 on the spec of dirs, nods, busybox, init-wdt1, udhcpd-z14.conf; xz --check=crc32 --lzma2=preset=6e) reproduced wdt1-a's ramdisk a491e1a2 byte for byte (the known case); with one more line in the spec (file /bin/pon-block build/initramfs-mainline/pon-block) the ramdisk is a08b2bcd; lpoco-bringup image swap of wdt1-a's own ramdisk gave wdt1-a's sha 7630009d byte for byte (known case), and with the new one boot-pon-read.img ec05365c; tests/host/ufs-off-image.sh passes; image ensure pon-read --rebuild: rebuilt from its recipe, equal to its declared sha256 (the ramdisk entered from the seed, as a hand-built part does). /bin/pon-block reads registers 0x8c0..0x8cb of each regmap of debugfs (reads only), tests/host/pon-block-selftest.sh passes (fake tree shaped as the kernel's regmap debugfs prints; no phone has printed a regmap registers file yet). NOT KNOWN YET: that regmap debugfs shows the PON on this phone (the older pon-regs reader never read here, research walleye-z10-tried-pon-regs-not-read): the control run is that proof; if pon-block prints none, the next reader is the vendor driver's own log lines or Android's getprop.

Sources
: vendor-qpnp-power-on-c

About
: walleye-pmic-wdt-v1-image


<a id="walleye-pon-subtype-values"></a>
### walleye-pon-subtype-values

Date
: 2026-11-26

Brief
: The PON peripheral's subtype register is 0x805 and reads 04 (gen2 primary) or 05 (gen2 secondary): the proof pon-block checks; no source names a value for 0x804

Question
: What does a PM8998-class PON regmap read at its TYPE (0x804) and SUBTYPE (0x805) registers, from driver source, so a reading proves it came from the PON?

Found
: Mainline drivers/input/misc/pm8941-pwrkey.c (linux-phone-oco/linux HEAD): PON_SUBTYPE 0x05, PON_SUBTYPE_PRIMARY 01, SECONDARY 02, 1REG 03, GEN2_PRIMARY 04, GEN2_SECONDARY 05, GEN3_PBS 08, GEN3_HLOS 09; the driver reads base+0x05 (PON_SUBTYPE) and base+0x01 (PON_REV2) and never base+0x04. The Android msm kernel's drivers/platform/msm/qpnp-power-on.c (android.googlesource.com/kernel/msm, android-7.1.0_r0.2): QPNP_PON_PERPH_SUBTYPE = base+0x05, PON_GEN2_PRIMARY 0x04, PON_GEN2_SECONDARY 0x05, reasons at 0xC0/0xC2/0xC5 only for the gen2 subtypes (is_pon_gen2). So on PM8998 (PON gen2: reasons at 0xC0..) the subtype at 0x805 reads 04 (primary) or 05 (secondary PMIC), and a regmap that reads anything else there is not the PON. The item's TYPE register 0x804: neither driver reads or names a value for it, so pon-block prints it raw (type=VV) and judges nothing by it. NOT KNOWN YET: what 0x804 reads on the phone, and that regmap debugfs shows the PON there at all (the control run).

Sources
: mainline-pm8941-pwrkey-c,android-msm-qpnp-power-on-c-7-1-0

About
: walleye-pmic-wdt-v1-image


<a id="walleye-ufs-opp-g3-needs-201mhz"></a>
### walleye-ufs-opp-g3-needs-201mhz

Date
: 2026-11-26

Brief
: An OPP table with the msm8998's own clocks cannot hold HS-G3: ufs_qcom_freq_to_gear_speed maps only a 201.5 MHz unipro clock to G3, and the msm8998's top is 150 MHz (G2)

Question
: Does an operating-points-v2 table on the msm8998 ufshc node, with the freq-table-hz the vendor lists, keep the link at HS-G3 under load (item walleye-ufs-opp-table-image)?

Found
: Read in the kernel tree wt-k-ufsm (topic/ufs-match-android on v7.3), drivers/ufs/host/ufs-qcom.c ufs_qcom_freq_to_gear_speed (about line 2545): with use_pm_opp true the gear is taken from the OPP's core_clk_unipro entry: 403 MHz G5, 300 MHz G4, 201.5 MHz G3, 150 or 100 MHz G2, 75 or 37.5 MHz G1, any other value logs 'Unsupported clock freq' and returns DONT_CHANGE; the result is capped by the card's max gear. msm8998.dtsi freq-table-hz (line 1040) and the vendor's (research walleye-ufs-hold-the-clock-read: 50/200 MHz core, 37.5/150 MHz unipro) have no 201.5 MHz. So an OPP table of the msm8998's real clocks gives G1 at the low point and G2 at the high point: with it the link would run UNDER load at G2, below the G3 it has now (the legacy path idles at G1 and trains up to the card's gear). The item's proof 'keeps G3' cannot be met by a dts table alone; it needs either a ufs-qcom change that maps 150 MHz to G3 for this SoC (a driver patch with its own review, and whether the PHY and 150 MHz unipro really carry G3 is not known yet: the vendor kernel's gear-with-clock rule was not read, the Android source is not in the commons) or the table as a G1/G2 ladder measured against the legacy path. Not built: no image was made. Source: mainline code only.

Sources
: src-lineage-wahoo-4-4-302-clock-gcc-8998

About
: walleye-ufs-match-android-z


<a id="walleye-build-scripts-batch-3-retired"></a>
### walleye-build-scripts-batch-3-retired

Date
: 2026-11-26

Brief
: 14 display dtb scripts retired (7 dtb makers, 7 checks); display-late, any-order, reboot-bin stay; walleye-reboot has no recipe form

Question
: Which of the remaining build scripts name no image row, procedure, test or open item, so they retire as history (batch 3)?

Found
: git grep over build, tests, tools, procedures, device.toml, kernel, dt and open items: the seven display dtb makers (display-bisect, display-dtb-bisect, display-f3-split, display-late-l, l3, l4, l5) are named only by their own check-*.sh, build/README, series comments and one comment of the any-order script; the seven check scripts only check their output. All 14 removed, series files and recorded dtbs stay as data; last commits in retired-scripts-batch-3.txt. Kept: build-display-late.sh (makes the LATE_DIR the any-order script reads). Measured: lpoco bringup image ensure walleye-reboot --dry-run says the sha256 is in no store and the image has no recipe: a built binary has no recipe form in lpoco 0.53.6, so build-reboot-bin.sh (and build-nfc-up-bin.sh) stay until lab-tools has one. 18 build-*.sh left.

About
: walleye-kernel-dts

Material
: research/walleye-retire-build-scripts/2026-11-26/


<a id="walleye-part-builds-nix-bytes-differ"></a>
### walleye-part-builds-nix-bytes-differ

Date
: 2026-11-27

Brief
: lab-tools 0.53.7 part_builds builds walleye-reboot and walleye-nfc-up from tools/ at 0184dc18 but not to the declared bytes: nix's pinned toolchain differs; the old scripts still reproduce

Question
: Does [part_builds.*] (lpoco-bringup 0.53.7, nix sandbox) rebuild the declared sha256 of walleye-reboot and walleye-nfc-up?

Found
: Measured 2026-11-27 with lpoco-bringup 0.53.7 on a scratch device.toml (the two [images.*] rows replaced by [part_builds.*]: repo google-walleye-lab, rev 0184dc18 full sha, crate tools/walleye-reboot and tools/walleye-nfc-up).
- walleye-reboot: declared fd73925bffb8462f212267b9cfc120bd87b80239bbd4866856eeed6487e554ba; nix builds 8f141f1b2973fd8fa1eaa433f55c26ca60538395c12407cb39c24c721ecf17f8 (1059104 bytes; the declared file is 994064 bytes). Declaring nix's own hash then ensures fine ("built from its recipe, equal to its declared sha256").
- walleye-nfc-up: declared ab2cf4c11650bd7c20e7b31fffd4e2437dee9ed431d31baa90cffc6e28a21171; nix builds 50a85d9982a807cb5c499ceaee5394b88cd486bc41157ff8874e5f119684ab04.
- Why: both are static aarch64 ELF, but the toolchains differ: nix builds std from /rustc-src with its pinned compiler and cross glibc (crate addr2line 0.25.1), the host script with the Arch rust 1.99.1 and aarch64-linux-gnu-gcc (addr2line 0.27.1, /rustc/lib/rustlib paths). Release profile (lto, panic=abort, opt-level s) is the same in both.
- The old build/build-reboot-bin.sh still gives fd73925b today (re-run on this host): the declared bytes are reproducible by the script, not by nix.
- A name clash too: lab-tools refuses [part_builds.N] beside [images.N] of the same name, and procedures/steps settings.rs reads images.walleye-reboot.path and .sha256, the NFC ramdisk packs the declared nfc-up file (ramdisk 973bcb87, image 65cef2f5), the tests/host scripts walleye-reboot-restart2.sh and walleye-nfc-up.sh read the images rows.
Not done, on purpose: accepting nix's bytes changes the way-back tool the phone runs and the NFC ramdisk and image shas the keeper proved, so it is a decision, not a fix. Options: (a) accept nix's bytes, rename part rows or move the consumers, rebuild the nfc ramdisk/image and re-prove them on the phone; (b) ask lab-tools for a part-build toolchain that matches (host rust + cross gcc), or (c) keep the two scripts. Packing a part into a ramdisk is lab-tools part-ramdisk-packs-parts.

About
: walleye-retire-build-scripts


<a id="walleye-wdt2-images-built-from-tag"></a>
### walleye-wdt2-images-built-from-tag

Date
: 2026-11-27

Brief
: wdt2-hard and wdt2-warm rebuild equal from the tag int/walleye/ufs-off-wdt2/v7.3/1: sha256 6694fef2 and a9167b4d, UFS-off gate passes

Question
: Can the two images of the four PMIC bites be made from an int/ tag, rebuilt identical, with the UFS-off gate and an AVB footer?

Found
: Tag int/walleye/ufs-off-wdt2/v7.3/1 (ea5b65b1) built in the sandbox as [kernel_builds.walleye-wdt2] (hash 8d00ca7e; a second build equal). Dtb: dt/msm8998-google-walleye.dts at lab commit c8e579ca built by hand in a worktree of the tag with the fuel gauge topic's three commits (DTC_FLAGS=-@, clock_gcc set to the real gcc), entering the store from the seed: hard 8394516b; warm adds qcom,s2-type = <1> to the watchdog node (one line differs): d2ebe997. This dts is newer than wdt1-a's: SLPI remoteproc okay (no firmware in the ramdisk), an NFC node, moved carve-outs; it was not run with this kernel. Ramdisk c0bcdf6e: init-wdt2 (from the parked branch) packed as wdt1-a's is; the same packing of init-wdt1 gives a491e1a2 (control). Images are wdt1-a's header and command line (no cmdline key in the recipes, as wdt1-b); image ensure --rebuild equal for both; ufs-off-image.sh passes on both; AVB hash footer in place. NOT KNOWN YET: that either boots; that this dts boots with the watchdog kernel; no phone touched.

About
: walleye-pmic-wdt-v1-image


<a id="walleye-rmtfs-static-nix-fails"></a>
### walleye-rmtfs-static-nix-fails

Date
: 2026-11-27

Brief
: nixpkgs pkgsStatic rmtfs (1.1.1, pinned nixpkgs c56a87d) cannot be built: marked bad on static, and forced it needs static systemd (libudev), whose link fails

Question
: Can nix give a static aarch64 rmtfs, tqftpserv and qrtr for the modem ramdisk?

Found
: With allowUnsupportedSystem and allowBroken the pkgsCross.aarch64-multiplatform.pkgsStatic rmtfs build compiles the whole cross toolchain (about 50 minutes) and then fails: static systemd-260.5 (rmtfs links -ludev) stops in ld on trust/test-persist. rmtfs 1.1.1 uses libudev only in sharedmem.c, to read sysattrs of the rmtfs mem device (parse_hex_sysattr), so a small patch to read /sys/... files directly removes the dependency; then rmtfs, qrtr (libqrtr) and tqftpserv build with the lab's aarch64-linux-gnu-gcc, static, as build-nfc-up-bin.sh does. Source: /nix/store/56pjq2n15v242icv91yw7ngs3flnppbd-source, Makefile LDFLAGS -lqrtr -ludev.

About
: walleye-modem-mss-proof


<a id="walleye-rmtfs-static-nix-ok"></a>
### walleye-rmtfs-static-nix-ok

Date
: 2026-11-27

Brief
: rmtfs, qrtr-ns and tqftpserv build static aarch64 by nix with libudev-zero and no systemd: build/modem-tools.nix

Question
: Can nix give static rmtfs, qrtr and tqftpserv for the modem ramdisk, with libudev-zero as the coordinator said?

Found
: Yes, four overrides: rmtfs udev=libudev-zero; qrtr systemd=none (-Dsystemd-service=disabled) and static_library (its meson has shared_library hard-coded; default_library does not reach it); tqftpserv without systemdLibs and without nixpkgs' /lib/firmware rewrite. Built on the lab (musl, ~2 min after the toolchain was cached): file says aarch64 statically linked for each. sha256: rmtfs 6d8bbdc0bd34db48c1535956d8226b4e410876f0e1d5b3d5628dca075a4fcff5, qrtr-ns f13efba7a8a52b544ef992c0136f9a4f73985b5d2841ec35849a60605b88db43, tqftpserv dfdabc5a7e8e86386ef85196ca5bcdfab432e14de3f8503ed0074ff7ce6da559. Not run on the phone. No source patch needed: the fallback is dropped.

About
: walleye-modem-mss-proof


<a id="walleye-modem-boot-procedure-sources"></a>
### walleye-modem-boot-procedure-sources

Date
: 2026-11-27

Brief
: The modem boot procedure's judged words come from the kernel source and the image's scripts; the host has no nc, so the firmware push is a Rust TcpStream copy

Question
: Where does each word the modem boot judges come from, and how is the firmware tar pushed from this host?

Found
: remoteproc name is the device name 4080000.remoteproc (qcom_q6v5_mss.c:2091 devm_rproc_alloc pdev->name; msm8998.dtsi remoteproc@4080000), not 'modem'; auto_boot=false (line 2098) so offline before modem-up is expected; 'powering up NAME' and 'remote processor NAME is now up' are remoteproc_core.c 1935 and 1308 (Linux 7.2.2 tree of porthole). The receiver script (build/initramfs-modem/firmware-recv) listens with nc -l -p 9000 and ends on EOF, so the host copies the tar over a TcpStream and shuts down its write side; nc is not installed on the host (command -v nc empty). The init's self-reboot is 90 beats of 2 s = 180 s from the watchdog open (build/initramfs-slpi/init), so each step checks the time left before it starts. modem-firmware.tar: sha256 95ca6961..., 61501440 bytes, 32 entries (./ and 31 files); the image-row of the manifest takes no extra key, so the tar's path and sha256 sit in the procedure's table. No text of the modem running exists yet: the first real run is the capture.

Sources
: walleye-modem-image-built

About
: walleye-modem-mss-proof


<a id="walleye-modem-mss-first-boot"></a>
### walleye-modem-mss-first-boot

Date
: 2026-11-27

Brief
: First modem boot on walleye: remoteproc_mss runs (up 22.5 s), mainline rmtfs_mem 0x88f00000 serves the modem, qrtr lists 38 services

Question
: Does remoteproc_mss boot on the phone with the pushed factory firmware, and does mainline's rmtfs_mem block work?

Found
: Run 2026-11-27 10:42 (image modem, nothing flashed, 21 of 21 steps passed, way back 31 s): firmware tar pushed and sha-checked (31 files); '4080000.remoteproc running'; kernel: 'MBA booted without debug policy, loading mpss' then 'remote processor 4080000.remoteproc is now up' at 22.5 s. rmtfs (at the mainline rmtfs_mem 0x88f00000, the region the phone's fdt does not name) answered the modem's opens of modem_fs1, fs2, fsg, fsc (=>0..3); only modem_fsg_oem_1/2 were refused (not in the image, harmless). qrtr-lookup lists 38 services including the modem embedded file system, time, thermal, IPA. The 3 failure lines are the slpi_v2.mdt load (-2): slpi is not in this image's firmware set, expected. qrtr-ns said 'already running': the kernel's ns. Not known yet: calls, SIM, data, whether the rmtfs block is the one Android uses. Files in ~/lab-material/walleye/modem-boot-20261127-104225.

About
: walleye-modem-mss-proof


<a id="walleye-modem-mss-second-boot"></a>
### walleye-modem-mss-second-boot

Date
: 2026-11-27

Brief
: Second modem boot on walleye: same image, fresh run: modem-up-check passes (remoteproc running, 35 services counted by the check, qrtr-lookup 38), rmtfs opens equal run 1

Question
: Does modem-up.sh pass on a fresh run, not the run it was written from?

Found
: Run modem-boot-20261127-112433 (bin/attended run modem-boot-on-the-pixel-2, 21 of 21 passed): modem-up-check.txt pass modem-remoteproc-running and pass modem-qrtr-services (35 services; NAS 3, WDS 1, voice 9). verdict: modem running, qrtr-lookup 38 services, read at 25 s of 180 s; the same 3 slpi_v2.mdt firmware-load failure lines as run 1 (slpi firmware not pushed, not the modem's). daemon-logs 76 lines and 7 open lines in both runs. Card, boot chain and both slots' flags equal before and after; phone back on Android.

About
: walleye-modem-mss-proof


<a id="walleye-modem-to-calls-how-it-stands"></a>
### walleye-modem-to-calls-how-it-stands

Date
: 2026-11-27

Brief
: Calls need three layers after remoteproc_mss: QMI signalling (ModemManager over qrtr, mainline, now), a SIM, and in-call audio (q6voice, NOT mainline)

Question
: What does walleye need after remoteproc_mss for calls, in order, and which steps need the author?

Found
: Layers. (1) Signalling and registration: userspace only. The modem is up (research walleye-modem-mss-first-boot) with qrtr services listed incl. DMS/NAS/WDS/voice ids; libqmi speaks QMI over qrtr and ModemManager (qrtr support, QMI plugin) exposes IMEI, SIM, registration, SMS and the Voice interface (mmcli --voice-create-call). pmOS lists MSM8998 modem Partial, GPS from the modem's PDS works with qrtr alone. rmtfs already served the modem's opens; pd-mapper is in-kernel on new kernels (as on the Mi 9 case); tqftpserv is needed for wlanmdsp.mbn (Wi-Fi), not shown needed for calls; diag-router only if MSS crashes. (2) SIM: nothing registers without one; reading IMEI (DMS get-ids) and the qrtr service set need none. (3) Audio: mainline qdsp6 has the data path only (ASM/AFE/ADM); voice sessions (MVM 0x09, CVS 0x0A, CVP 0x0B) are not upstream. A q6voice series from msm8916-mainline is carried in sdm845-mainline wip/q6voice and sc7280-mainline PR 27; on hardware the call audio is routed modem to codec by the ADSP, a passive control session plus real AFE ports, with q6voiced or a mixer opening the stream. It rests on the ADSP audio path working at all: walleye's tone path (walleye-adsp-q6-mi2s, tas2557) is not proven, so in-call audio comes last. Nobody shows a Pixel 2 doing calls; OnePlus 5 has calls broken. Not known yet: whether the voice QMI service is listed with no SIM, the Pixel 2 earpiece/mic codec route, whether MM crashes the MSS as on OnePlus 5 with the ipa module. Vectors: A QMI/ModemManager first, signalling then audio (chosen); B port q6voice first; C oFono plus q6voiced as on msm8916; D Android RIL via libhybris; E wait for OnePlus 5.

Sources
: sdm845-mainline-wip-q6voice,q6voiced-daemon,sc7280-mainline-q6voice-pr27,nura-msm8998-wiki,linux-msm-tqftpserv,modemmanager-voice-api,cepheus-mainline-readme,modemmanager-issue-386

About
: modem-calls


<a id="walleye-modem-qmicli-qrtr-uri-error"></a>
### walleye-modem-qmicli-qrtr-uri-error

Date
: 2026-11-27

Brief
: First real qmicli run over qrtr://0 on the modem image: 'URI is not a local file path: (NULL)' - no IMEI read, modem itself up (38 qrtr services)

Question
: Does qmicli -d qrtr://0 --dms-get-ids read the IMEI on the modem image?

Found
: Run 1 of modem-boot (22 of 22 steps pass, nothing flashed, phone back on Android slot b, card/boot chain/flags equal). remoteproc modem running, qrtr-lookup lists 38 services incl. Voice, NAS, Phonebook; qrtr-ns said already running (kernel ns). qmicli printed one line: error: URI is not a local file path: (NULL) - qmicli treated qrtr://0 as a GFile URI, so this static libqmi build does not take the qrtr transport (or the -d form differs); no DMS answer, no IMEI. Not yet read: libqmi 1.38 source (qmicli device open) and the nix build's QRTR flag (build/modem-tools.nix overrides libqmi with withIntrospection=false withMan=false only). Output kept in ~/lab-material/walleye/modem-boot-20261127-120932/qmi-ids.txt, not git.

About
: modem-calls


<a id="walleye-modem-qmi-ids-read-run-3"></a>
### walleye-modem-qmi-ids-read-run-3

Date
: 2026-11-27

Brief
: Third modem boot (run modem-boot-20261127-124252, 22 of 22): qmicli -d qrtr://0 --dms-get-ids answered with a 15-digit IMEI; kept in lab-material only

Question
: Does qmicli with libqmi's QRTR transport (image a43788755) read the modem's device ids over qrtr://0?

Found
: Yes: DMS get-ids returned ESN, IMEI (15 digits), MEID, IMEI SV; the file qmi-ids.txt is in ~/lab-material/walleye/modem-boot-20261127-124252, never git, never shown. Modem remoteproc running, qrtr-lookup 38 services; slpi_v2.mdt load -2 failure lines are the known slpi firmware names, not the modem. Card (6 disks, system_a hash), boot chain and both slots' flags equal before and after; Android back in 31 s, slot b. Not known yet: the SIM state, registration.

About
: modem-calls


<a id="walleye-modem-mm-runs-where-research"></a>
### walleye-modem-mm-runs-where-research

Date
: 2026-11-27

Brief
: ModemManager runs on walleye from an Alpine aarch64 rootfs pushed into RAM over USB and chrooted; static-in-ramdisk is the fallback

Question
: Where does ModemManager run on walleye with nothing flashed?

Found
: Today's modem image: kernel 15.2 MB + xz ramdisk 8.2 MB in a 32 MiB boot partition, so about 10 MB is free (read from the image header). The firmware (61 MB) is already pushed over the USB network (firmware-recv port 9000) and that works, so a push of more is a proven mechanism. ModemManager (qrtr on by default) finds a qrtr modem through its QrtrBusWatcher, not through udev events, but the daemon still links udev (gudev), dbus and polkit (permissive in Alpine). Alpine edge aarch64 (musl) ships exactly the set pmOS runs: modemmanager 6.7 MB + libmm-glib 1.5 + libqmi 5.5 + glib 5.9 + dbus 0.7 + eudev 1.1 installed, about 25 MB with musl and busybox, roughly 8-10 MB xz. Host has nix, docker and no apk or qemu-user; apk-tools-static x86_64 is on dl-cdn and installs an aarch64 root with --root --arch --no-scripts without running anything of the target.
Ways: (A) static ModemManager built by nix (pkgsStatic musl) into the ramdisk: nothing to push, but static glib/gio/gudev/dbus is unproven, MM must still find dbus-daemon, and the ~10 MB headroom is also needed by later tools; risk high, hours unknown. (B) Alpine aarch64 rootfs tarball built on the host, pushed over USB into RAM (tmpfs), chroot with /proc /sys /dev, /lib/firmware and /rmtfs bind-mounted from the ramdisk; no flash, boot image unchanged except a small push-and-chroot step in modem-up; the packages are pmOS's own. (C) rootfs on the card/UFS: refused by the UFS-off gate. (D) ModemManager on the host over a qrtr tunnel: no mainline qrtr-over-IP in the image, and the product needs it on the phone. (E) skip ModemManager, drive voice with qmicli: qmicli has no voice-call state machine; the item after this needs mmcli.
Chosen: B. Unknown and how each is settled: (1) does musl-Alpine MM start with no udevd and no polkitd - run it in a qemu-free way is impossible on the host, so the first phone try (attended by the keeper, RAM only) reads the log; if polkit is a hard stop, rebuild MM with -Dpolkit=no in nix; (2) dbus system bus in a bare chroot needs /run/dbus, a messagebus user and the MM policy file - all in the tar; (3) RAM headroom: the tar unpacked ~30-40 MB of 4 GB, not a risk; (4) the MM qrtr plugin matching walleye's QMI node - settled by mmcli -L in walleye-modem-mm-sees-modem.

Sources
: alpine-aports-modemmanager,modemmanager-meson-options,modemmanager-base-manager-qrtr,alpine-edge-aarch64-index,pmos-msm8998-wiki,pmaports-oneplus5-mainline-mr3531

About
: modem-calls


<a id="walleye-mm-rootfs-nix-built"></a>
### walleye-mm-rootfs-nix-built

Date
: 2026-11-27

Brief
: nix builds the aarch64 ModemManager 1.24.2 closure (polkit, systemd off; qrtr on by hand) as one 185 MiB tar, rebuilt byte-equal

Question
: Can nix give a working aarch64 ModemManager rootfs for the pushed chroot, rebuildable?

Found
: Yes: build/modem-mm-rootfs.nix; nixpkgs ties ModemManager's -Dqrtr to introspection (as libqmi's), so it is set true by hand with libqrtr-glib; tar sha256 70d239a9aca392b977e98c8fe48d147a306043d7c8b4e3d4accdc2e406134a08, nix build --rebuild equal; all five programs aarch64 ELF. Not yet run on the phone. Unpinned nixpkgs: item walleye-nix-pin-nixpkgs.

Sources
: alpine-aports-modemmanager,modemmanager-meson-options

About
: modem-calls


<a id="walleye-modem-mm-scripts-fit-the-image"></a>
### walleye-modem-mm-scripts-fit-the-image

Date
: 2026-11-27

Brief
: The modem image has ~10 MB headroom (kernel 15.2 MB + ramdisk 8.2 MB of 32 MiB); rootfs-recv and mm-up add 4.1 KB; the 61 MB push took under 25 s, so ~185 MiB fits the 180 s window

Question
: Do the rootfs push and chroot scripts fit the 32 MiB modem boot image and the init's 180 s window?

Found
: Counted: boot-modem.img unpacked (unpack_bootimg): kernel 15241775 B, ramdisk 8246568 B (xz; 21928960 B cpio, 32 files); the two scripts are 1659 B and 2487 B. Run modem-boot-20261127-124252 (research walleye-modem-qmi-ids-read-run-3): push.txt sent 61501440 bytes and the read was at 25 s of the init's 180 s, so the push took under 25 s (over 2.4 MB/s); 185 MiB at that rate is under 80 s: 25 s + 80 s + mm-up leaves the window open but not by a wide margin - the real push time is the next try's to measure (not known yet).

Sources
: modemmanager-base-manager-qrtr

About
: modem-calls


<a id="walleye-modem-mm-first-try-run-1-bus-no-socket"></a>
### walleye-modem-mm-first-try-run-1-bus-no-socket

Date
: 2026-11-27

Brief
: First ModemManager try (run modem-boot-20261127-144810): rootfs pushed and unpacked, mm-up stopped: dbus system bus had no socket in 10 s; why not read

Question
: Does ModemManager start in the pushed rootfs on the modem image?

Found
: Checks 1-16 passed (firmware, modem-up, rootfs push). mm-up printed 'the system bus has no socket after 10 s (see /tmp/dbus.log)'; the procedure stopped at check 17 before its read, so /tmp/dbus.log (in RAM) was lost with the reboot. The cause (missing /etc/dbus config, dbus user, socket path, chroot loader) is NOT known yet. Phone back on Android slot b, card/boot chain/flags checks not reached (way back ran; phone-state: android over adb). Nothing was patched.

About
: modem-calls


<a id="walleye-modem-mm-first-try-run-2-dbus-no-config"></a>
### walleye-modem-mm-first-try-run-2-dbus-no-config

Date
: 2026-11-27

Brief
: Second ModemManager try (run modem-boot-20261127-151057): logs now kept; dbus-daemon in the nix rootfs fails: /etc/dbus-1/system.conf missing

Question
: Why does dbus have no socket in the chroot, now that the stop's logs are read?

Found
: mm-up's log read works (#1293). dbus.log: 'Failed to start message bus: Failed to open /etc/dbus-1/system.conf: No such file or directory'. The rootfs is a nix closure (rootfs pushed 194375680 bytes, unpacked to /mm); nix keeps dbus's config in the store (share/dbus-1), not under /etc. Next: the builder gives the rootfs /etc/dbus-1/system.conf (and system.d policy for ModemManager) or starts dbus-daemon with --config-file to the store path. Phone back on Android slot b; modem up and 38 qrtr services as before (read.txt); nothing flashed, nothing patched. Run folder ~/lab-material/walleye/modem-boot-20261127-151057.

Sources
: modem-boot-20261127-151057

About
: modem-calls


<a id="walleye-modem-mm-first-try-run-3-dbus-system-and-config-file"></a>
### walleye-modem-mm-first-try-run-3-dbus-system-and-config-file

Date
: 2026-11-27

Brief
: Third ModemManager try (run modem-boot-20261127-162502): checks 1-16 pass, mm-up stops: dbus-daemon refuses --system with --config-file

Question
: Does dbus start in the pushed nix rootfs with the store config?

Found
: dbus.log: '--config-file specified but configuration file /etc/dbus-1/system.conf already requested': --system loads the default system.conf, so --config-file clashes. Fix for the builder: drop --system from build/initramfs-modem/mm-up line 18 (config file alone names the system bus), rebuild the ramdisk and image, then retry. Logs kept in ~/lab-material/walleye/modem-boot-20261127-162502. Phone back on Android slot b; after-card, boot chain and flags checks did not run (stopped before), nothing flashed.

About
: modem-calls


<a id="walleye-modem-mm-first-try-run-4-mm-up-passes"></a>
### walleye-modem-mm-first-try-run-4-mm-up-passes

Date
: 2026-11-27

Brief
: Fourth ModemManager try (run modem-boot-20261127-165116): 25 of 25 pass; dbus and ModemManager 1.24.2 run in the chroot, MM sees qrtr node 0 services

Question
: Does mm-up now start dbus and ModemManager on the phone (dbus without --system)?

Found
: All 25 steps passed, way back 30 s, card, boot chain and slot flags as before, nothing flashed. mm-up ran dbus and ModemManager (bus acquired, 44 plugins, qrtr subsystem, node 0 services added at 43 s). qmicli DMS get-ids answered (kept private). Not yet run: mmcli -L, so the item's proof (modem-mm-starts.sh) is still to write. Side reads: slpi_v2.mdt firmware load fails (known, SLPI); tqftpserv loops on /readwrite/mcfg.tmp WRQ/RRQ and rejects wlanmdsp.mbn and ota_firewall/ruleset - read, not fixed.

About
: modem-calls


<a id="walleye-mmcli-list-words"></a>
### walleye-mmcli-list-words

Date
: 2026-11-27

Brief
: mmcli -L words from ModemManager 1.24.2: '    PATH [MFR] MODEL' per modem, 'No modems were found' with none, 'error:' when it cannot ask; modem-mm-starts.sh judges them

Question
: What does mmcli -L print for a listed modem, for none, and when ModemManager cannot be reached, so a check can judge the modem boot's mmcli text?

Found
: Read at tag 1.24.2: mmcli-manager.c output_modem_info prints prefix (4 spaces) + D-Bus path + '[manufacturer] model' ('manufacturer unknown'/'model unknown' when absent); mmcli-output.c dump_output_list_human prints 'No modems were found' for an empty list; mmcli failures start 'error:'. The proof test tests/host/modem-mm-starts-selftest.sh uses stand-ins made from these format strings, NOT captured from a phone: the first keeper run's mmcli.txt is the capture to replace them.

Sources
: modemmanager-mmcli-1-24-2

About
: modem-calls


<a id="walleye-modem-mm-first-try-run-5-no-net-port"></a>
### walleye-modem-mm-first-try-run-5-no-net-port

Date
: 2026-11-27

Brief
: Fifth ModemManager try (run modem-boot-20261127-172447): 26 of 26 pass; mmcli -L 'No modems were found': the qcom-soc plugin grabs qrtr0 then fails 'Failed to find a net port in the QMI modem'

Question
: Does ModemManager over qrtr list the Pixel 2 modem (mmcli -L) with mmcli -L added to the modem boot?

Found
: Run 5 (procedure modem-boot-on-the-pixel-2, nothing flashed, back on Android slot b, card/chain/flags equal): 26 of 26 pass. mmcli -L: 'No modems were found'; mmcli -m 0: 'couldn't find modem'. ModemManager's log: qrtr node 0 probed QMI-capable, plugin qcom-soc found, 'creating modem with plugin qcom-soc and 1 ports', then 'couldn't create modem for device qcom-soc: Failed to find a net port in the QMI modem'. So MM reaches the modem and the QMI services (38 listed, dms, uim, wds, wms) but the qcom-soc plugin needs a net port (an rmnet/IPA data interface) and the test kernel has none (no ipa driver loaded; the item's hold-back-ipa advice is the opposite case). Also: qrtr-ns.log 'nameserver already running' (the kernel's or modem's ns holds it; harmless). MSS stayed up for the whole 180 s window; the 10-minute stay-up is not covered by this procedure. qmicli --dms-get-ids still answers over qrtr://0 (kept private). No SIM tried.

About
: modem-calls


<a id="walleye-modem-net-port-how-it-stands"></a>
### walleye-modem-net-port-how-it-stands

Date
: 2026-11-27

Brief
: MM 1.24.2 cannot list a QMI modem without a net port; mainline ipa has msm8998 data, no DT node; OnePlus 5 gets the port from 'modprobe ipa'

Question
: What gives the Pixel 2 modem a net port so ModemManager's qcom-soc plugin lists it?

Found
: 1) The check is hard in ModemManager 1.24.2 (mm-base-modem.c: qmi && !data_net -> fail); no option, no plugin-side bypass; qcom-soc only accepts the wwan/rpmsg/net/qrtr subsystems and handles bam-dmux net ports. 2) Linux v7.3 has driver and binding for qcom,msm8998-ipa (ipa_data_v3_1), but no msm8998 DT ipa node (msm8998.dtsi has only the ipa_fw_mem/ipa_gsi_mem reserves, which the walleye DT deletes for the phone's own layout). 3) postmarketOS pmaports MR 3531: on the OnePlus 5 the ipa driver is blocked from autoload because of modem stability; 'modprobe ipa' lets ModemManager detect the modem over QRTR (the ipa net device is its net port) and gives working SMS. So the data interface is IPA (v3.1), not BAM-DMUX. Not yet read: the ipa node values (registers, interrupts, iommu, gsi-loader) - they come from the wahoo GPL dtsi and the OnePlus postmarketOS patch; not guessed here. Vectors: A ipa node + CONFIG_QCOM_IPA in the modem test kernel (OnePlus 5 way, mainline driver, upstreamable); B patch ModemManager to allow a QMI modem without a net port (voice/SMS need none; small, upstreamable, but a fork of MM until merged); C a dummy netdev tagged for the plugin (hack, no real data, grouping by physdev unlikely to work over qrtr).

Sources
: mm-base-modem-1-24-2-net-port-check,linux-v7-3-ipa-main-msm8998,pmaports-oneplus5-mainline-mr3531,modemmanager-issue-386

About
: modem-calls


<a id="walleye-modem-ipa-node-values"></a>
### walleye-modem-ipa-node-values

Date
: 2026-11-27

Brief
: The msm8998 ipa node's values come from wahoo's dtsi and the msm8998-mainline fork; v7.3 has no msm8998 interconnect provider, so dtbs_check says 'interconnects' is required

Question
: What are the values of the msm8998 ipa node for the modem test kernel, and does it pass the binding?

Found
: Values and sources are in tests/fixtures/kernel-text/msm8998-ipa-sources.txt. Wahoo (Google, android11 branch): ipa irq SPI 333, gsi irq SPI 432, gsi range 0x1e04000/0x2c000, SMMU stream ids 0x18e0 (ap) and 0x18e2 (uc) on anoc2_smmu, firmware loaded through Trust Zone (pas-id 0xF). The fork (OnePlus 5): ipa-reg 0x1e40000/0x7000, ipa-shared 0x1e47000/0x2000, clock RPM_SMD_IPA_CLK, the smp2p ipa entries, AP loads the firmware (memory-region + firmware-name). The phone's own vendor firmware has ipa_fws.mdt (lab-material vendor-firmware-2026-11-24), so gsi-loader is self. Two findings from dtbs_check in the alpine:edge container: anoc2_smmu has one iommu cell (the fork's two-cell form fails 'too long'); and v7.3 has no msm8998 interconnect provider (no driver, no binding header), so the binding's required 'interconnects' cannot be written: the node has none and the driver gets NULL paths (of_icc_get_by_index returns NULL without the property), running unvoted. The fork carries an interconnect driver (qcom,msm8998.h: bimc, cnoc, snoc, a1noc, a2noc, mnoc) that is not in mainline.

Sources
: linux-v7-3-ipa-main-msm8998,pmaports-oneplus5-mainline-mr3531

About
: modem-calls


<a id="walleye-modem-ipa-interconnects-optional"></a>
### walleye-modem-ipa-interconnects-optional

Date
: 2026-11-27

Brief
: v7.3's ipa driver probes without an interconnects property: of_icc_get gives NULL paths and every bulk call returns 0 on them

Question
: Does drivers/net/ipa (v7.3) fail probe on an ipa node with no interconnects, as the modem test dts has?

Found
: No. ipa_interconnect_init (ipa_power.c) calls of_icc_bulk_get, icc_bulk_disable and icc_bulk_set_bw. of_icc_get (drivers/interconnect/core.c) returns NULL when the node has no interconnects property; of_icc_bulk_get (bulk.c) fails only on an ERR_PTR; icc_set_bw and __icc_enable return 0 on a NULL path. So the node probes unvoted. The lines are captured in tests/fixtures/kernel-text/ipa-interconnect-optional-v7.3.txt (git show v7.3:PATH in the kernel clone). dtbs_check's missing-interconnects error stays accepted for this test dtb only; upstream waits on walleye-msm8998-interconnect-provider. NOT KNOWN YET: that the unvoted bus clocks are enough on the phone: the try shows it.

Sources
: linux-v7-3-interconnect-core,linux-v7-3-ipa-main-msm8998

About
: modem-calls


<a id="walleye-modem-mm-first-try-run-6-ipa-probes-before-firmware"></a>
### walleye-modem-mm-first-try-run-6-ipa-probes-before-firmware

Date
: 2026-11-27

Brief
: Sixth modem try (run modem-boot-20261127-184720): 26 of 26 pass; ipa probe failed at 3.8 s, ipa_fws.mdt not found (-2): the firmware tar is pushed after boot; no net device

Question
: With QCOM_IPA=y and the ipa node, does ipa probe and give ModemManager a net port?

Found
: dmesg: 'ipa 1e40000.ipa: IPA driver initialized' (1.08 s), then at 3.84 s 'Direct firmware load for qcom/msm8998/google/walleye/ipa_fws.mdt failed with error -2' and 'probe with driver ipa failed with error -2'. The firmware tar (ipa_fws.mdt, b00-b04, all OK in SHA256SUMS) reaches the phone only after boot, by firmware-recv, so the probe runs before the files exist and is not retried. MM still stops at 'Failed to find a net port'. MSS stayed up (remoteproc modem running, 38 qrtr services, IPA control service listed). Next: after modem-up unpacks the firmware, bind the device again (echo 1e40000.ipa > /sys/bus/platform/drivers/ipa/bind) before mm-up; a ramdisk script change, then a new image. Nothing flashed; Android back on slot b, card, chain and flags equal.

About
: modem-calls


<a id="walleye-modem-tqftpserv-serves"></a>
### walleye-modem-tqftpserv-serves

Date
: 2026-11-27

Brief
: tqftpserv (pinned build) serves /readonly/firmware/image/NAME from the mss firmware folder, /readwrite from /tmp/tqftpserv: wlanmdsp.mbn was refused for want of the file, the tar now holds it

Question
: Why did tqftpserv reject wlanmdsp.mbn and ota_firewall/ruleset and loop on /readwrite/mcfg.tmp in run modem-boot-20261127-165116, and where do those files live on Android and in tqftpserv's source?

Found
: Source (linux-msm/tqftpserv translate.c) and the strings of the pinned build (nixpkgs 619c39f6, tqftpserv 2025-08-01): /readonly/firmware/image/NAME is opened from /lib/firmware/<dirname of each remoteproc's firmware file>/NAME (here qcom/msm8998/google/walleye); /readwrite/ is a directory the build keeps in /tmp/tqftpserv (mkdir of the last component only); the build does not know the prefix /readonly/vendor/firmware/ (newer upstream does), so that request is rejected by the path rule itself. wlanmdsp.mbn: the modem asked the image path first, then the vendor path; on Android it is in /vendor/firmware, the lab's pull (vendor-firmware-2026-11-24, sha256sums) has it (3723164 bytes); it was missing from the firmware tar, so the image-path request failed ENOENT. Fixed: build-modem-ramdisk.sh adds it, checked against the pull's sums; tar sha 9073e47e (38 files). mcfg.tmp is a file the modem writes into /readwrite (the capture shows 9 write requests, each followed by a read and END OF TRANSFER 9) and ota_firewall/ruleset one it reads (a read, no write, in the capture); why the modem repeats the writes, who provides the ruleset and where Android keeps either is NOT KNOWN YET - no copy of either is in ~/lab-material. Proofs: tests/host/modem-firmware-served.sh (the tar, host, passes) and tests/host/modem-tqftpserv-clean.sh (the next boot's log, needs the phone).

Sources
: linux-msm-tqftpserv

About
: modem-calls


<a id="walleye-modem-mm-first-try-run-7-ipa-bound-net-port-not-candidate"></a>
### walleye-modem-mm-first-try-run-7-ipa-bound-net-port-not-candidate

Date
: 2026-11-27

Brief
: Seventh modem try (run modem-boot-20261127-202446): ipa bound after firmware, rmnet_ipa0 exists; MM says 'port rmnet_ipa0 not candidate', still no modem; modem crashed once at 40 s (DOG_HB)

Question
: With modem-up rebinding ipa after the firmware is unpacked, does ModemManager list the modem?

Found
: Run modem-boot-20261127-202446 (bin/attended run modem-boot-on-the-pixel-2, nothing flashed): checks 1-20 pass, check 22 (phone back on Android within 240 s) failed. modem-up: 'ipa 1e40000.ipa is bound'; dmesg: first probe failed -2 on ipa_fws.mdt at 3.9 s, rebind at ~19 s 'IPA driver setup completed successfully', 'modem starting/running event'. rmnet_ipa0 appears at /sys/devices/platform/soc@0/1e40000.ipa/net/rmnet_ipa0, so the ipa data port exists. ModemManager (daemon-logs.txt): 'adding port rmnet_ipa0 ... port rmnet_ipa0 not candidate' (no udev in the chroot), later qrtr0 grabbed by qcom-soc and 'couldn't create modem for device qcom-soc: Failed to find a net port in the QMI modem'; mmcli -L: No modems were found. Second finding: the modem processor crashed once, 39.9 s after boot: 'fatal error received: dog_hb.c:266 DOG_HB detects starvation of task', 'port failed halt', then restarted and ran again (cause not known yet). Third: Android was not back within 240 s; it came up later (adb device, slot _b, boot chain re-read: 32 partitions, same bytes as the stored read). Cause of the not-candidate not known yet: MM's candidate test for non-USB ports is udev tags; whether the chroot lacks them is a hypothesis, not read from MM's source.

About
: modem-calls

Material
: research/modem-calls/2026-11-27/


<a id="walleye-modem-mm-candidate-needs-udev"></a>
### walleye-modem-mm-candidate-needs-udev

Date
: 2026-11-27

Brief
: MM's candidate tag for a net port comes only from udev rules (80-mm-candidate, 77-mm-qcom-soc for driver ipa); the chroot ran no udevd, so rmnet_ipa0 was 'not candidate'

Question
: Why did ModemManager call rmnet_ipa0 'not candidate' in run 7, and what does the chroot need?

Found
: Read from ModemManager 1.24.2's own rules (the pacman package of the same version; the rootfs tar holds the same two files in env/lib/udev/rules.d): 80-mm-candidate.rules sets ID_MM_CANDIDATE=1 on every SUBSYSTEM==net device on add|change|move|bind; 77-mm-qcom-soc.rules takes a net port whose parent driver is ipa (DRIVERS==ipa, the 1e40000.ipa platform device that owns rmnet_ipa0), flags it ID_MM_QCOM_SOC and gives it ID_MM_PHYSDEV_UID=qcom-soc, the uid the rpmsg/wwan control ports of the SoC share, so the qcom-soc plugin binds them into one modem. The rootfs tar already holds eudev's udevd, udevadm and both rules (env/lib/udev/rules.d), but mm-up started only dbus and ModemManager, so no udev database had the tags and ModemManager logged 'port rmnet_ipa0 not candidate' (the hypothesis of run 7, now read from the rules). Fix: mm-up starts udevd (rules read through /etc/udev/rules.d -> /env/lib/udev/rules.d), replays the devices with udevadm trigger --action=add and settle, before ModemManager; no change to the rootfs tar. NOT KNOWN YET: that the replayed ipa net port is then listed (one modem boot); eudev 3.3.0 in a bare chroot over the phone's devtmpfs; the DOG_HB crash and the slow way back are their own items.

Sources
: modemmanager-1-24-2-udev-candidate-rules

About
: modem-calls


<a id="walleye-modem-mm-first-try-run-8-udev-trigger-refused-in-chroot"></a>
### walleye-modem-mm-first-try-run-8-udev-trigger-refused-in-chroot

Date
: 2026-11-27

Brief
: Eighth modem try (run 210717): udevd runs and tags qrtr0, but 'udevadm trigger' says 'Running in chroot, ignoring request', so rmnet_ipa0 (made before udevd) stays 'not candidate'

Question
: With mm-up starting udevd and replaying the devices, does ModemManager take rmnet_ipa0 as the net port and list the modem?

Found
: Image e008a671, rootfs tar 5484b570, nothing flashed. Checks 1-20 pass; mmcli -L 'No modems were found'. ModemManager.log: qrtr0 'port type hint detected in udev tag: ID_MM_PORT_TYPE_QMI' (udev works for ports made after udevd), but rmnet_ipa0 (platform, driver ipa, made when modem-up bound 1e40000.ipa, before udevd) 'not candidate'. mm-up.txt shows 'Running in chroot, ignoring request.' twice: the chroot's udevadm refuses trigger and settle, so the replay never happened. The rules are right: 80-mm-candidate sets ID_MM_CANDIDATE for SUBSYSTEM net, 77-mm-qcom-soc tags driver ipa. Next: replay by writing add to the devices' uevent files (what trigger does), or start udevd before modem-up binds ipa. The modem crashed once at 40 s (DOG_HB, as run 7); the way back was again slower than 240 s at check 22 (Android answered adb afterwards; card tables and slot flags equal to before; boot-chain files differ only in order, timestamps and loop devices). Run folder: lab-material/walleye/modem-boot-20261127-210717.

About
: modem-calls


<a id="walleye-modem-mm-first-try-run-9-net-port-candidate-modem0-created"></a>
### walleye-modem-mm-first-try-run-9-net-port-candidate-modem0-created

Date
: 2026-11-27

Brief
: Ninth modem try (run modem-boot-20261127-213707): rmnet_ipa0 allowlisted by plugin tag after the uevent replay; MM makes modem0 over qrtr0 but mmcli -L still lists none

Question
: Does the uevent replay make rmnet_ipa0 a candidate, and does MM then list a modem?

Found
: Run stopped at check 22 (Android not back in 240 s; fastboot reboot then brought it back in 30 s; card, boot chain, slots equal). mm-up replayed 108 devices. ModemManager.log: '(net/rmnet_ipa0) port allowed: device is allowlisted by plugin (tag)', then qrtr0 probed QMI-capable, modem0 created, capabilities cdma-evdo/gsm-umts/lte, manufacturer/model/revision loaded. Warnings: could not reset QMI port qrtr0 (/dev/qrtr0 No such file); 'couldn't start parent initialization: Couldn't get primary port'; pds/oma services not supported. mmcli -L (asked about 46-48 s) said No modems were found while init was still running; the log ends at 50.7 s so the later state is not known yet. ipa probe still failed -2 at 3.8 s before the firmware push, bound at 20 s. Modem DOG_HB crash at 40 s again. Run material in ~/lab-material/walleye/modem-boot-20261127-213707 (private, not in git).

About
: modem-calls


<a id="walleye-modem-way-back-slow-read-reboot-f-hangs-with-ipa"></a>
### walleye-modem-way-back-slow-read-reboot-f-hangs-with-ipa

Date
: 2026-11-27

Brief
: IPA modem runs return in 484 s after the read because 'reboot -f' hangs (ipa's shutdown hook is a full ipa_remove); sysrq b ends it at once; not the modem crash, not fastboot

Question
: Why did Android take more than 240 s to return after the IPA modem runs (check 22), and does the way back land in fastboot?

Found
: Host kernel journal (USB events) for 13 runs: the test image's USB gadget (1d6b:0104) vanishes exactly 180 s after it appears in every run without IPA (124252, 165116, 172447, 184720: the petter's 'reboot -f' at 90 beats works, also in the three MM runs that had the DOG_HB crash). In the three IPA runs (202446, 210717, 213707) it stays up 532-533 s: gone 484 s after read.txt each time (20:26:21->20:34:25, 21:08:53->21:16:57, 21:38:42->21:46:46), i.e. 4 s + 240 s (check 22 wait) + 3 s + 240 s (way back leg 1 'reboot -f' waited back_wait=240) - the instant the way back's second leg sends 'echo b > /proc/sysrq-trigger'. So both 'reboot -f' (the image's own petter at 180 s and the lab's leg 1) never ended: reboot(2) runs device_shutdown, and drivers/net/ipa/ipa_main.c (linux 7.2.2) sets .shutdown = ipa_remove, the full teardown (ipa_modem_stop, ipa_teardown, GSI/endpoint exit) on an ipa with no interconnect and a live modem; the watchdog is stopped by the reboot notifier so nothing rescues it. sysrq b skips device_shutdown. Android then returns normally ~45 s later (4ee7 at +20 s, boot completed before the card read). The fastboot (4ee0) blip after Android in run 9 is the post-run slot read: the clean run 112433 shows the same blip after Android returned; the phone did not sit in fastboot (the coordinator's reading is replaced). Boot chain, card, slots unchanged (read before). Not measured: the hang's exact place inside ipa_remove (dmesg after 46 s was never read); it is read from source, not counted. Side finding for walleye-modem-dog-hb-crash: DOG_HB at 39.3-43.5 s is in every ModemManager run, with and without IPA (151057, 162502, 165116, 172447, 184720 have no ipa), so IPA is not its cause.

About
: modem-calls

Material
: research/modem-calls/2026-11-27/


<a id="walleye-modem-mm-first-try-run-10-sysrq-b-ends-ipa-run-in-180s"></a>
### walleye-modem-mm-first-try-run-10-sysrq-b-ends-ipa-run-in-180s

Date
: 2026-11-27

Brief
: Tenth modem try (run modem-boot-20261127-223527): 26 of 26 pass; with ipa bound the image's gadget was gone 180 s after it appeared and Android was back in 30 s

Question
: Does the sysrq b end bring an IPA run back on Android within 240 s, the gadget gone at 180 s +-5?

Found
: Run modem-boot-20261127-223527 (nothing flashed; image sha 9e3e3ab2, firmware tar 9073e47e): ipa bound, mmcli -L 'No modems were found', qmicli ids read (kept private), 41 qrtr services, remoteproc modem running. Host journal: image gadget (1d6b:0104) appeared 22:36:14, disconnected 22:39:14 = 180 s; fastboot reboot then Android in 30 s (check 22 passes, was >240 s before). Card, boot chain, slot flags equal before/after. Open: mmcli still lists no modem (item walleye-modem-mm-lists-modem-after-init); slpi_v2.mdt firmware error -2 as before.

About
: modem-calls


<a id="walleye-modem-mm-primary-port-read-why-no-modem-listed"></a>
### walleye-modem-mm-primary-port-read-why-no-modem-listed

Date
: 2026-11-27

Brief
: Neither 'Couldn't get primary port' nor '/dev/qrtr0 missing' stops MM 1.24.2; mmcli -L (6.6 s after mm-up) asked before modem0 finished init, held 5 s by the PDC list-configs step

Question
: Why did ModemManager make modem0 over qrtr0 but list no modem, in runs 9 and 10: what do 'no primary port' and '/dev/qrtr0 missing' mean, was MM built with QRTR?

Found
: Read: ModemManager 1.24.2 source against the kept logs of runs modem-boot-20261127-213707 (9) and -223527 (10); both logs have the same shape, so it is one cause.
1. QRTR is built in: build/modem-mm-rootfs.nix sets -Dqrtr=true (meson option qrtr, default true) and the log says 'registering 6 subsystems: tty, net, usbmisc, wwan, rpmsg, qrtr'; qcom-soc takes 'wwan, rpmsg, net, qrtr'. Not the cause.
2. 'Couldn't get primary port' (log line 1782, 50.630 s): mm-broadband-modem.c ports_context_open wants a primary AT port; mm-broadband-modem-qmi.c parent_initialization_started_ready logs it at debug and goes on - its own comment says parent init fails if it cannot grab a primary AT port, 'which isn't really an issue in QMI-based modems'. Not fatal. The log goes on to load capabilities, manufacturer, model, revision.
3. '/dev/qrtr0: No such file' (<wrn>, 50.503 s): mm-port-qmi reset of the QMI port with data interface rmnet_ipa0 stats a file for the port; qrtr has no device node. port_qmi_reset_ready only warns, then the port is opened (QMI port open operation finished successfully, wda/dpm clients, 'mux-rmnet, raw-ip, 254 multiplexed bearers'). Not fatal; a /dev/qrtr0 would not change what MM does.
4. What the logs do show: modem0 is created at 50.479 s ('creating modem with plugin qcom-soc and 2 ports', grabbed qrtr0 + rmnet_ipa0), initialization starts at 50.498 s, then the last QMI exchange is PDC 'List Configs' sent at 50.675 s; the modem's List Configs INDICATION (empty configs) arrives at 50.679 s BEFORE the response at 50.681 s. mm-shared-qmi.c list_configs_ready connects the 'list-configs' indication handler only after the response, so the indication is missed and MM waits LOAD_CARRIER_CONFIG_STEP_TIMEOUT_SECS = 5 s (timeout aborts the step; mm-iface-modem.c load_carrier_config_ready only logs 'couldn't load carrier config' at debug and goes on). Both logs end there (run 9 at 50.681, run 10 at 50.666), no line after: MM was waiting, not dead.
5. Timing: mm-up.txt finished 21:38:35.4, mmcli.txt 21:38:42.0, read.txt 21:38:42.2 (run 10: 22:36:56.8 / 22:37:03.7 / 22:37:03.8): the mmcli ask (6 tries of 'mmcli -L', 1 s apart, then one more -L and one -m 0) took 6.6-6.9 s in both runs, ending about 2 s after modem0's init began. MM exports a modem on D-Bus (what mmcli -L lists) only when its initialization has finished; init was still inside the 5 s carrier-config wait and the steps after it (hardware revision, own numbers, SIM...) when the ask ended.
So: the likely cause is the ask ending too early, not a missing port. Not known yet: whether modem0 is listed once init finishes (it was never observed past 50.7 s), what state it lands in with no SIM (MM lists a modem in 'failed/sim-missing' too, per its design, not measured here), and whether another step after the carrier config also stalls - the logs do not show beyond 50.68 s.
What the next phone run must change or capture (no phone change to the image is needed; only the ask and the read): keep asking mmcli -L until a modem is listed or ~45 s after modem0's creation (the 180 s window has room: the ask now takes 35 s of it), then read the MM log to the end, and after that mmcli -m 0. If the list stays empty after the init is done in the log (a line 'modem0 ... state changed' or 'couldn't ...'), the log then names the stopping step.

Sources
: modemmanager-1-24-2-source

About
: modem-calls


<a id="walleye-osfact-install-run-1-push-stops"></a>
### walleye-osfact-install-run-1-push-stops

Date
: 2026-11-28

Brief
: osfact 0.1.1 install, run 1 on the real walleye: pack passes (built twice equal, UFS-off gate pass), boot from RAM works, the push step stops: the receiver's status never read

Question
: Does osfact's install take the Alpine image onto walleye with its proposed [install.root] values?

Found
: Parts: kernel, dtb and ramdisk split from the proven modem image (images-modem/boot-modem.img, msm-id 0x124/0x20001, kernel gz ok). osfact pack now (OSFACT_VERSION=0.1.1, fixture alpine.toml) built rootfs twice equal (9e0868be), boot.img f1e54660 (32 MiB, tests/host/ufs-off-image.sh pass), root.tar.gz 65471751 (7.6 MB). install now: step 1 (fastboot boot from RAM, telnet 172.16.43.1:23) passed three times; step 2 (push) failed twice with 'the receiver did not end within 60 s of the push' (receive 'nc -l -p 9001', and again with 'nc -w 5 -l -p 9001', so not nc waiting for the peer), and once with Connection refused when receive carried '< /dev/null' (the word reached nc as an argument, so no listener). The way back (sysrq b, adb get-state) worked every time. After: by-name table, boot_a/b, dtbo_a/b, abl, xbl hashes equal to before, slot b; /proc/partitions md5 differs (not read further: loop/zram lines vary by boot, NOT KNOWN YET). Not known yet: why the status file is never read as a number - suspects: the backgrounded receiver reads the telnet shell's tty (stopped), or the status text is not parsed. Probing by hand over telnet is hard: the 180 s window and the pty line editing cut the output; the next try should have osfact (or a host script) leave the shell's output in a file.

Sources
: none

About
: walleye-bootimage


<a id="walleye-osfact-install-run-2-push-passes-enter-check-stops"></a>
### walleye-osfact-install-run-2-push-passes-enter-check-stops

Date
: 2026-11-28

Brief
: osfact 0.1.2 install, run 2 on the real walleye: boot from RAM and the push pass; step 3 stops: test -e /mm/sbin/init did not hold within 10 s; way back worked

Question
: Does osfact 0.1.2 install take the Alpine image onto walleye past the push, with its proposed [install.root] values?

Found
: Same parts as run 1 (kernel, ramdisk, dtb split from the proven modem image), repacked with osfact 0.1.2: rootfs built twice equal 9e0868be, boot.img f1e54660 (tests/host/ufs-off-image.sh pass), root.tar.gz 65471751. From Android b by adb reboot bootloader, install now: step 1 (fastboot boot from RAM, telnet 172.16.43.1:23) passed; step 2 (push, receiver nc -l -p 9001, sha256 checked on the device) PASSED - the 0.1.2 receiver start (lab-tools #501) cures run 1's stop; step 3 (enter root) failed: the check 'test -e /mm/sbin/init' did not hold within 10 s of the start; osfact then ran the way back (sysrq b) and adb get-state answered: Android slot b, stock, nothing flashed. Not known yet: whether the 10 s is too short for the device to untar the 7.6 MB gz into the 400 MiB /mm tmpfs (the modem boot's uncompressed 194 MB push took ~81 s), or whether /mm is never made and unpacked by the install (the plan's enter step names path, size_mib, command, check but the proposed receive/to/path may need a device-side unpack step osfact does not run). osfact prints no device-side output at the stop, so the cause is not read; the next try should have the shell's output kept (a file) or the check's wait made configurable - a lab-tools item.

About
: walleye-bootimage


<a id="walleye-osfact-install-run-3-rootfs-has-no-sbin-init"></a>
### walleye-osfact-install-run-3-rootfs-has-no-sbin-init

Date
: 2026-11-28

Brief
: osfact 0.2.0 install, run 3 on walleye: push and unpack pass (unpack 2.6 s); the enter check fails because the built root has no /sbin/init; way back worked

Question
: Does osfact 0.2.0 install take the Alpine image onto walleye past the enter check, with check_wait 60?

Found
: Same parts and same boot.img f1e54660 (UFS-off gate pass), root.tar.gz 65471751, rootfs.img 9e0868be (built twice equal). From Android b by adb reboot bootloader, install now: step 1 and 2 passed (sha256 checked on the device); step 3: mkdir, tmpfs 400m, gzip -dc | tar -x ended status 0 in 2.6 s (install.log 24.1 s to 26.7 s), setsid chroot /mm /sbin/init sent, then test -e /mm/sbin/init status 1 every second for 60 s; way back (sysrq b) and adb get-state answered at 109 s: Android slot b, stock, nothing flashed. Cause read from the tarball: root.tar.gz lists no ./sbin/init and no init or openrc-init entry anywhere (bin/sh is the only busybox applet link seen; sbin has apk, e2fsck, ifupdown links); Alpine makes /sbin/init as a busybox applet link in the busybox package's post-install script, which the osfact rootfs build (apk without scripts) does not run. So the 10 s bound (run 2) was never the cause; check_wait 60 stays unmeasured as a need (unpack took 2.6 s). Fix is lab-tools': the root build must make the busybox applet links (busybox --install -s, or run apk's scripts) and a test that the packed root holds sbin/init; then rerun with the same parts. The install.log kept every line (lab-tools #506/#508 worked).

About
: walleye-bootimage


<a id="walleye-osfact-install-run-4-install-passes-health-partial"></a>
### walleye-osfact-install-run-4-install-passes-health-partial

Date
: 2026-11-28

Brief
: osfact 0.3.0 install, run 4 on walleye: pack equal, install steps 1-3 PASS (/sbin/init present); touch present on the image; modem and NFC not on it; way back worked

Question
: Does osfact 0.3.0 install take the Alpine image onto walleye past the enter check, and do modem-up, NFC present and touch hold on it?

Found
: Pack with lab-tools' alpine.toml at osfact-v0.3.0 (required_paths sbin/init): rootfs.img 351fd4b6 built twice equal, boot.img f1e54660 (UFS-off gate pass, same as run 3), root.tar.gz 0e4dad64 (lists ./sbin/init). From Android b by adb reboot bootloader, install now ran steps 1 boot, 2 push, 3 enter in 26.8 s and the check test -e /mm/sbin/init held at once (install.log 59 lines). Two such runs (the first left the image up for ~10 min before the phone fell back to Android b by itself; the second probed over telnet 172.16.43.1:23 then sysrq b): on the image uname 7.3.0 aarch64, /mm holds the Alpine tree, input has Synaptics S3708AR (rmi4 probed, fw id 2520908) = touch PRESENT; no /dev/nfc* and no NFC probe lines = this kernel/boot image carries no NFC part (not known yet whether the Alpine root could; the NFC image is another boot); remoteproc0 4080000.remoteproc and 1 slpi both offline, ipa probe fails -2 for qcom/msm8998/google/walleye/ipa_fws.mdt (firmware not in this ramdisk), the Alpine root has no ModemManager/mmcli/dbus/udev (packages alpine-base, openssh, e2fsprogs) = modem-up NOT shown on this image. Way back: sysrq b, adb get-state device, slot _b, nothing flashed. The chroot's init ran no visible service yet (the root has no /proc of its own: ps inside chroot empty; not measured). So the install command is proven; the image's health parts are partial: touch yes, modem and NFC no.

About
: walleye-bootimage


<a id="walleye-osfact-display-image-packed-equal"></a>
### walleye-osfact-display-image-packed-equal

Date
: 2026-11-28

Brief
: osfact display image packed: b-a5's kernel, dtb and 13 display modules in a slpi-init ramdisk; boot.img a0e69654 built twice equal, UFS-off gate pass; not yet booted

Question
: Can osfact 0.4.0 pack walleye's display parts (the b-a5 kernel, dtb and modules) with the Alpine root, with its getty on tty1?

Found
: Parts: kernel (b-a5's, 15677205 bytes, dtb cut off) and qcom/msm8998-google-walleye.dtb (b-a5's appended dtb, equal), ramdisk 6cdc91c9 (build/initramfs-osfact-display: slpi init plus /bin/display-load, 13 modules, delay 5 s, dmesg -n 3), built twice equal; tests/host/osfact-display-ramdisk.sh passes (init = slpi's plus one line; modules equal b-a5's byte for byte). osfact 0.4.0 pack now with lab-tools' alpine.toml: rootfs 351fd4b6 (same as run 4), boot.img a0e69654 (twice equal, ufs-off-image.sh pass), root.tar.gz 0e4dad64; install --dry-run shows the binds proc, sys, dev, dev-pts, run before the chroot; the root's /etc/inittab has getty on tty1. device.toml gains [install.root] binds and its schema pin moves to lpoco-lab-v0.54.12 (0.54.9 refused binds; 0.54.12 reads the file). NOT KNOWN YET: that the glass lights - the command line is device.toml's [boot] (no iommu.passthrough=1, which b-a5 had); never booted.

About
: walleye-display-s6e3fa5


<a id="walleye-osfact-nfc-image-packed-equal"></a>
### walleye-osfact-nfc-image-packed-equal

Date
: 2026-11-28

Brief
: osfact NFC image packed: the NFC image's kernel and dtb with a slpi-init ramdisk carrying walleye-nfc-up; boot.img 1ef4ccd2 built twice equal, UFS-off gate pass; not yet booted

Question
: Can osfact 0.4.1 pack walleye's NFC parts (the nfc kernel, the nfc@28 dtb, walleye-nfc-up in the ramdisk) with the same Alpine profile as run 4?

Found
: Parts: kernel Image-nfc.gz 78dbbff6 and qcom/msm8998-google-walleye.dtb 86550c1e (images.nfc.recipe's kernel and dtb, unchanged), ramdisk bef06abe (build/initramfs-osfact-nfc: slpi's init unchanged, busybox arm64, /bin/walleye-nfc-up ab2cf4c1; no firmware), built twice equal; tests/host/osfact-nfc-ramdisk.sh passes and fails on the display ramdisk and on the roof-init NFC ramdisk. osfact 0.4.1 pack now with the display image's alpine.toml 03f8b902: rootfs 351fd4b6 and root.tar.gz 0e4dad64 (both equal run 4 and the display image), boot.img 1ef4ccd2 twice equal, ufs-off-image.sh pass, lpoco-bringup image check 12 ok. Nothing in osfact needed to change. NOT KNOWN YET: that nfc0 appears under osfact's chroot and DEV_UP acks on this image; never booted.

About
: nfc

Material
: research/nfc/2026-11-28/


<a id="walleye-iommu-stock-android-maps-splash-before-attach"></a>
### walleye-iommu-stock-android-maps-splash-before-attach

Date
: 2026-11-28

Brief
: Stock Android keeps the SMMU on and maps the splash 1:1 in the MDP's own domain before attaching; mainline msm has no such step; B-r5's MDSS reset removes the scan-out instead

Question
: How do stock Android and mainline map walleye's display and modem through the SMMU, and what is the narrowest setting that keeps the display lit with the SMMU on?

Found
: STOCK (read from the phone's own boot_a dtb and the GPL wahoo source, phone untouched): (1) mmss_smmu@cd00000 carries qcom,skip-init and qcom,no-smr-check, i.e. the bootloader's stream mappings are kept, as upstream qcom_smmu_cfg_probe also does. (2) mdss has two context banks, smmu_mdp_unsec (SID 0) and smmu_mdp_sec (SID 1). (3) mdss_mdp_splash_iommu_attach maps the splash region iova=phys, IOMMU_READ, into the MDP's own domain BEFORE the first attach, and unmaps it when the splash is released: the SMMU stays on, the live scan-out never faults. (4) The dtb reserves cont_splash_mem at 0x9d600000 size 0x2400000 (to 0x9fa00000), not at 0x9d400000 as OnePlus 5 and our B-s5 draft; run faults seen at iova 0x9d4e1400, 0x9d608500, 0x9d6f1500 span both, so the real framebuffer address is not known yet. (5) IPA: qcom,smmu-s1-bypass and qcom,smmu-disable-htw on the node, ipa_smmu_ap SID 0x18e0 (iova 0x10000000+0x40000000), uc 0x18e2 (0x40000000+0x20000000) on the anoc2 smmu: stock already runs the modem's IPA stage-1 bypassed, so the SMMU being on is not what protects it there. MAINLINE: the identity client list (qcom_smmu_client_of_match) has sdm845-mdss, sdm670-mdss, sc7180-mdss and others but not qcom,msm8998-mdss; and it only sets the default domain: msm_iommu_new (msm_iommu.c:744) calls iommu_paging_domain_alloc and attaches its own domain, so the list does not stop the faults even if msm8998 were added. reserved-memory iommu-addresses are applied by the IOMMU core to default domains only, so msm's domain does not get them either (research walleye-display-handover-how-others-found). RESULT ALREADY IN HAND: B-r5 (mdss resets = MDSS_BCR, upstream msm_mdss_reset) removed the scan-out, faults 0, rcg 0, DSI -110 0 at 5 s. Not known yet: whether B-r5 ran with iommu.passthrough=1 (b-a5's command line had it; b-d5's is not recorded here), so whether the reset also stays clean with the SMMU fully on; that is one RAM try. Not known yet: the modem's IPA under translation (no msm8998 ipa node upstream).

Sources
: lineage-wahoo-mdss-splash-iommu-attach,walleye-stock-dtb-smmu-nodes,v7-arm-smmu-qcom-client-list-no-msm8998,v73-arm-smmu-qcom-msm-iommu-source

About
: walleye-display-s6e3fa5

Material
: research/walleye-display-s6e3fa5/2026-11-28/


<a id="walleye-display-reset-smmu-on-image-built"></a>
### walleye-display-reset-smmu-on-image-built

Date
: 2026-11-28

Brief
: B-r5-smmu built: b-r5 with the board's own command line (no iommu.passthrough); rebuilt equal, gates pass; not yet booted

Question
: Can b-r5 be rebuilt with only the command line changed to the board's own, so the SMMU stays on as in stock Android?

Found
: lpoco-bringup image swap on b-r5 with [boot] cmdline gave one sha256 twice (7e67cb5091c9bfbb8ea33a567a0ec70f03d3c9120839c85e49a1c18a06ed96b7); header differs from b-r5 in 215 of 4096 bytes only; device.toml [images.b-r5-smmu.recipe] (control b-r5, cmdline) ensures equal; ufs-off-image.sh pass, lpoco-bringup image check 12 ok 0 failed, image-header-equals-recipe pass, new image-without-iommu-passthrough pass on it and fail on b-r5 (selftest on the captured unpack text of both). NOT KNOWN YET: how it boots; no procedure runs it (the delay bisect names PREFIX+delay), the coordinator queues the try.

Sources
: walleye-iommu-stock-android-maps-splash-before-attach

About
: walleye-display-s6e3fa5


<a id="walleye-display-smmu-on-procedure-built"></a>
### walleye-display-smmu-on-procedure-built

Date
: 2026-11-28

Brief
: SMMU-on display procedure built: B-r5-smmu from RAM, signs read from captured-text-tested checks; dry run and 554 steps tests pass; not run on the phone

Question
: What procedure runs B-r5-smmu and judges display-boot-clean?

Found
: procedures/display-smmu-on-on-the-pixel-2.rs boots [images.b-r5-smmu] from RAM (image ensured from its recipe, sha256 checked), then reads: no iommu.passthrough on the command line (a log without a command line is unknown, not a pass), arm-smmu faults, rcg warnings, DSI -110, autorefresh failures (the four of tests/health/base/display-boot-clean.sh), connector connected, panel bound, drm initialized, card0-crtc0 thread. CRTC active is not judged: no captured debugfs state text; the run mounts debugfs and keeps drm-state.txt, its text to be captured by the first run. Programmer review of #1413 (image equals b-r5 but the command line, host checks pass) and of this change: findings folded in (debugfs mount, unknown command line, autorefresh sign).

About
: walleye-display-s6e3fa5

Material
: research/walleye-display-s6e3fa5/2026-11-28-smmu-on-captures/


<a id="walleye-display-smmu-on-run-1-no-gadget-from-b-r5-smmu"></a>
### walleye-display-smmu-on-run-1-no-gadget-from-b-r5-smmu

Date
: 2026-11-28

Brief
: B-r5-smmu run 1 (SMMU on, from RAM): left fastboot, no gadget on the bus, phone back as Android b after 57 s; no text of our kernel kept

Question
: Does b-r5-smmu (MDSS reset, SMMU on) boot to its shell with a clean display?

Found
: Step 5 (boot b-r5-smmu once) stopped: left fastboot after 15 s, 1d6b:0104 never on the bus, came back as Android b after 57 s, way back passed. pstore holds no mainline kernel text (no 'Linux version 6'); console-ramoops has only Android's 4.4.302 boot, whose init oopsed at 17.9 s in persistent_ram_save_old/__memcpy_fromio (ramoops region unreadable after our try) and restarted. So the SMMU-on image died before its gadget with no log; reason not known yet. Readings in ~/lab-material/walleye/display-smmu-on-keeper-run1/. Nothing flashed, slots b current, Android up.

About
: walleye-display-s6e3fa5


<a id="walleye-ramoops-stock-layout-image-built"></a>
### walleye-ramoops-stock-layout-image-built

Date
: 2026-11-28

Brief
: B-r5-smmu's ramoops node now has stock Android's layout (record 0x20000, console 0x100000, pmsg 0x80000, no ecc); image 0715ecd0 rebuilt equal twice, UFS-off passes

Question
: What does stock Android's ramoops node say, and does B-r5-smmu's match it, so the way back's pstore read shows our kernel's console?

Found
: The stock dtbo entry 3 (fdtdump captured in the material folder): ramoops_region 0xa1100000 size 0x200000, record-size 0x20000, console-size 0x100000, pmsg-size 0x80000, no ecc-size. Our node (decision 2026-11-17) had record 0x80000 and console 0x20000 and no pmsg: the sysfs values read earlier were taken in the wrong order, so stock's pstore cut our region into other zones and oopsed in persistent_ram_save_old (run 1). B-r5-smmu's dtb (b-r5's, 95f3a8a0) now carries stock's three sizes (c6d840a7, fdtput on the unpacked dtb); the kernel is b-r5's (PSTORE_RAM, ramoops registered in its captured boot). Image 0715ecd0 rebuilt from its recipe equal twice; tests/host/image-ramoops-stock-layout.sh passes it and fails the old image; ufs-off-image.sh passes. The procedure's way back now keeps the pstore console as pstore-console.txt and judges whether it holds a mainline 'Linux version' line (559 steps tests pass, dry run 11 steps). Not known yet: that stock's pstore then shows our lines; that is the next run.

About
: walleye-display-s6e3fa5

Material
: research/walleye-display-s6e3fa5/2026-11-28-ramoops/


<a id="walleye-display-smmu-on-run-2-dies-at-display-subsystem-iommu-group"></a>
### walleye-display-smmu-on-run-2-dies-at-display-subsystem-iommu-group

Date
: 2026-11-28

Brief
: B-r5-smmu run 2 (SMMU on): console-ramoops holds our kernel to 1.119 s; last line 'c900000.display-subsystem: Adding to iommu group 0', then nothing, no gadget

Question
: Where does the SMMU-on B-r5-smmu boot die, now that its console survives in Android's pstore?

Found
: Run 2 (2026-11-28 16:28, same image as run 1, ramoops in stock layout): left fastboot, no gadget on the bus, Android b back after 57 s. console-ramoops (34 KB, kept) holds the bootloader's log and then our kernel from 0.000 s: msm_serial ttyMSM0 at 1.100, arm-smmu cd00000.iommu probed at 1.113-1.115 (17 context banks, preserved 0 boot mappings), then 'platform c900000.display-subsystem: Adding to iommu group 0' at 1.119 - the last kernel line; no panic, no oops, no smmu fault text. The boot stops there (hang or reset with no console line). Fits research walleye-iommu-stock-android-maps-splash-before-attach: SMMU on, the MDP's scan-out of the bootloader splash goes unmapped the moment the display-subsystem joins an iommu group (preserved 0 boot mappings). Not shown: whether it is a hang or a silent reset, and the cause beyond that fits.

About
: walleye-display-s6e3fa5

Material
: research/walleye-display-s6e3fa5/2026-11-28/


<a id="walleye-display-splash-identity-default-domain-before-reset"></a>
### walleye-display-splash-identity-default-domain-before-reset

Date
: 2026-11-28

Brief
: SMMU-on death is the default-domain attach at iommu probe, before mdss resets; qcom,msm8998-mdss on the identity client list would skip it, msm swaps in its own domain after the reset

Question
: Is qcom,msm8998-mdss on mainline's identity client list, and would adding it keep the splash safe until msm resets MDSS? How does that compare with stock's map-before-attach?

Found
: Read in the kernel tree (wt-k-display, e123d3bff47d): qcom_smmu_client_of_match (arm-smmu-qcom.c:406) has sdm845-mdss and sdm670-mdss, not msm8998-mdss; qcom_smmu_def_domain_type returns IOMMU_DOMAIN_IDENTITY for a match. ORDER: 'Adding to iommu group 0' for c900000.display-subsystem (run 2's last line) is the IOMMU core's probe_device, which runs before the mdss driver probes; it attaches the default (translating, empty) domain while the bootloader scan-out is live, so context faults start before msm_mdss_reset (msm_mdss.c:372, in msm_mdss_init) can run. This fits decision 'display nodes kill the boot through the SMMU' (g1/g2/g3: the mdss iommus property is what kills it). With an identity default domain the attach does not translate, the reset in mdss probe stops the scan-out, and msm_iommu_new (msm_iommu.c:744-774) later allocates and attaches its own domain with nothing live. So the client-list entry is sufficient for B-r5's reset path; my earlier row (stock-android-maps-splash-before-attach) said the list does not stop faults of msm's own domain - true, but harmless once the reset has run. Stock's map-before-attach (iova=phys) is the alternative; upstream form (reserved-memory iommu-addresses, applied by of_iommu to default domains only, of_iommu.c:231) needs the real framebuffer address, which is not known yet (stock reserves 0x9d600000+0x2400000; run faults span 0x9d4e1400-0x9d6f1500). Not known yet: that no fault occurs between identity default and msm's attach (not measured - one RAM try with the entry added); that the identity entry does not disturb the modem's or IPA's streams (different SMMU, mmss_smmu is display only: not measured); whether iommu_map before attach works on arm-smmu (page-table ops exist only after attach: read as likely not, not tested).

Sources
: v73-arm-smmu-qcom-def-domain-type,v73-arm-smmu-qcom-msm-iommu-source,lineage-wahoo-mdss-splash-iommu-attach

About
: walleye-display-s6e3fa5


<a id="walleye-display-identity-client-list-image-built"></a>
### walleye-display-identity-client-list-image-built

Date
: 2026-11-28

Brief
: B-r5-smmu-id built: B-r5-smmu's kernel plus the one identity-client line, image packed twice equal, gates pass; never booted

Question
: Can B-r5-smmu's kernel be rebuilt from a named kernel list with only the identity-client line added, and made into an image the SMMU-on procedure takes?

Found
: Topic topic/iommu-arm-smmu-qcom-msm8998-mdss-identity (310884979b57, OURS subject, checkpatch --strict 0/0/0, pushed to the fork and read back) on list display-smmu-id (kernel/topics.toml: v7.3 + archive/pmic-wdt-e123d3bff + topic/walleye-fuel-gauge-rfc + the topic) assembled to int/walleye/display-smmu-id/v7.3/1 (tag 636a2884, published; git diff --stat against the old display kernel's tree 7430c717a94c: that one file, 1 line). Built with lab commit e121ca26's build-display-late.sh and fragments (today's walleye.config builds QRTR, PAS, SYSMON in, which the old kernel did not; with the day's fragments the .config equals the old out-display-late/.config line for line, diff exit 0, 13 modules, same set). Modules carry the new version 7.3.0-00011-gb24d9bc68235-dirty, so the ramdisk is rebuilt: cpio from the old listing with the new modules; given the old modules it equals the old cpio byte for byte, and xz -6e --check=crc32 equals the old ramdisk's bytes (method proved on a known case). lpoco bringup image swap on b-r5-smmu with its own parts gives B-r5-smmu's sha 0715ecd0 (proved). New image sha256 840755cf392d7829547e7799e41b22318ec3627e8efe7d2a95cdfc1eb438faa8: the image packed twice from the same parts equal, and ensure and ensure --rebuild from its recipe equal (kernel and ramdisk are seeds: ensure says "not proved, it has no recipe"; the kernel build itself is not shown reproducible) (recipe: control b-r5-smmu, kernel a3066ebf, ramdisk 29eb6503, cmdline as control). Gates: ufs-off-image pass, image-without-iommu-passthrough pass, image-header-equals-recipe pass, lpoco-bringup image check 12 ok 0 failed, image-ramoops-stock-layout pass (its kernel test now looks for the ramoops parameters, ramoops.console_size in the decompressed Image; b-r5 still fails on its dtb; a gzip of /bin/true as kernel fails it). The display-smmu-on procedure names the image in device.toml and its dry run walks 12 steps on b-r5-smmu-id. NOT KNOWN YET: how it boots (never booted); whether the line stops the death at 'Adding to iommu group 0'; that the modem's and IPA's streams are untouched. The parts a3066ebf (kernel) and 29eb6503 (ramdisk) are in this machine's nix store from a seed, not in a binary cache: another machine needs them from the material folder's recipe (build/build-display-late.sh at e121ca26 on the tag, mkspec.sh).

Sources
: v73-arm-smmu-qcom-def-domain-type

About
: walleye-display-s6e3fa5

Material
: research/walleye-display-s6e3fa5/2026-11-28-identity-image/


<a id="walleye-display-identity-client-list-run-1-clean-panel-sign-blind"></a>
### walleye-display-identity-client-list-run-1-clean-panel-sign-blind

Date
: 2026-11-28

Brief
: B-r5-smmu-id (SMMU on, from RAM) passes the iommu group; faults 0, rcg 0, DSI -110 0, 13/13, drm+fb0+fbcon up; the run's panel_bound sign is blind on this cmdline

Question
: Does B-r5-smmu-id (identity-client line, SMMU on) pass 'Adding to iommu group 0' and keep the display clean?

Found
: Run 20261128-175948 (procedures/display-smmu-on-on-the-pixel-2.rs, image b-r5-smmu-id, nothing flashed): the kernel passed 'c900000.display-subsystem: Adding to iommu group 0' (1.06 s) and ran on; modules 13/13 at 6.2 s; msm_dpu bound c994000.dsi, drm initialized msm 1.13.0, fb0 msmdrmfb, console switched to the frame buffer at 6.49 s; passthrough_on_cmdline no, smmu_faults 0, rcg_warnings 0, dsi_110 0, connector connected, CRTC thread listed. The procedure stopped at check 10 only on panel_bound=no: that sign needs the line 'panel-samsung-s6e3fa5 c994000.dsi.0:' which earlier runs printed through dyndbg words on their command line; the SMMU-on cmdline has none, so the panel driver prints nothing on success. Not known yet: crtc_active, and whether the glass lit (not looked at). pstore: no console-ramoops after the way back (the boot ended normally); phone back on Android slot b by way back. The identity-client line answers the SMMU-on death at iommu probe: line goes to iommu/linux-arm-msm (upstream item iommu-arm-smmu-qcom-msm8998-mdss-identity) once the panel sign is judged by something this cmdline can show (sysfs: the panel device bound to its driver).

About
: walleye-display-s6e3fa5


<a id="walleye-display-identity-client-list-run-1-witnessed"></a>
### walleye-display-identity-client-list-run-1-witnessed

Date
: 2026-11-28

Brief
: The author saw B-r5-smmu-id's boot text and a blinking cursor on the glass (SMMU on, run 20261128-175948): the display works with the SMMU on, witnessed

Question
: Did the glass show the SMMU-on identity-client image's console during run 20261128-175948?

Found
: The author, 2026-11-28 (relayed by the Top, during the keeper's B-r5-smmu-id RAM try): 'i saw text on the screen of what was booting just now, with a blinking cursor, so display was working on whatever was booting just now, i think'. Matched by time: run display-smmu-on-20261128-175948 started 17:59:48, its files kept at 18:00:33 (~/lab-material/walleye), the newest phone run, none after it before his word. It agrees with the run's own read (research walleye-display-identity-client-list-run-1-clean-panel-sign-blind): smmu_faults 0, rcg 0, dsi -110 0, drm + fb0 + fbcon up at 6.5 s. The panel_bound sign is still not known yet (capture pending); his look is a witness of the glass, not the sign.

Sources
: walleye-display-identity-client-list-run-1-clean-panel-sign-blind

About
: walleye-display-s6e3fa5


<a id="the-smmu-on-procedure-reads-the-panel-from-sysfs"></a>
### the-smmu-on-procedure-reads-the-panel-from-sysfs

Date
: 2026-11-28

Brief
: The SMMU-on procedure reads the panel from sysfs into panel-driver.txt; panel_bound is 'not known yet' while the log is silent

Question
: How does the SMMU-on procedure judge the panel when the cmdline has no dyndbg words?

Found
: Real run 20261128-175948 dmesg (now a fixture, tests/fixtures/phone-text) is silent about the panel: panel_sign is None, reported 'not known yet', verdict says panel_bound and crtc active not judged; a failed probe or panel lines without a DSI bind are Some(false). The step reads /sys/bus/mipi-dsi/devices/* (driver link, of_node compatible) and keeps panel-driver.txt; nothing judges it until a real run's text exists (item walleye-display-panel-sign-judge-from-capture). 565 steps tests, dry run, walleye-sources pass; not run on the phone.

About
: walleye-display-s6e3fa5


<a id="walleye-osfact-display-nfc-image-packed-equal"></a>
### walleye-osfact-display-nfc-image-packed-equal

Date
: 2026-11-28

Brief
: osfact display+NFC image packed: identity-list kernel with NFC built in, display dtb plus nfc@28, 13 modules, walleye-nfc-up; boot.img 5e294989 built twice equal, UFS-off gate pass; not booted

Question
: Can one osfact boot.img carry the display (B-r5-smmu-id's identity-list kernel line, the mdss reset dtb, ramoops as stock) and NFC (nxp-nci built in, nfc@28, walleye-nfc-up)?

Found
: Kernel: tag int/walleye/display-smmu-id/v7.3/1 built by build-display-late.sh of lab commit e121ca26 with build/walleye-nfc.config; its .config differs from the identity image's only in RFKILL, NFC, NFC_NCI, NFC_NXP_NCI, NFC_NXP_NCI_I2C (m to y), Image.gz 6e5f25f8, version 7.3.0-00011-gb24d9bc68235-dirty. Dtb 3d02d74e: B-r5-smmu's c6d840a7 with dt/msm8998-google-walleye-nfc.dtso (the nodes of walleye.dts the NFC dtb 86550c1e has) by fdtoverlay; build/osfact-display-nfc-dtb.sh checks nfc@28's compatible, reg, interrupts and enable-gpios, the pins and i2c status equal the NFC image's, and the mdss reset, ramoops size, panel and UFS-off kept; built twice equal. Ramdisk d6a6ff80: slpi's init plus display-load, the 13 modules of this kernel, /bin/walleye-nfc-up of the proven NFC ramdisk, delay 5; tests/host/osfact-display-nfc-ramdisk.sh passes and fails on the display-only and the NFC-only ramdisks. osfact 0.4.1 pack now: boot.img 5e294989 twice equal, root.tar.gz 0e4dad64 (as run 4), ufs-off-image.sh pass, lpoco-bringup image check 12 ok, command line without iommu.passthrough. NOT KNOWN YET: that the glass lights and nfc0 acks on this kernel; never booted.

About
: walleye-bootimage

Material
: research/nfc/2026-11-28-osfact-display-nfc/


<a id="walleye-osfact-display-nfc-run-1-nfc-passes-dmesg-silent"></a>
### walleye-osfact-display-nfc-run-1-nfc-passes-dmesg-silent

Date
: 2026-11-28

Brief
: osfact-display-nfc run 1: stopped at check 13 (dmesg no answer in 20 s on the telnet shell); checks 1-12 pass, nfc0 opened and DEV_UP acked; way back Android b

Question
: Does the osfact display+NFC image pass its run: display clean on the combined kernel and nfc-present?

Found
: Checks 1-12 passed: image sha as declared, UFS off, left fastboot 15 s, USB 1d6b:0104 after 18 s, shell answered, nfc-present passes (nfc0 from nxp-nci), nfc0 opened and the chip answered NCI init (DEV_UP after CORE_RESET and CORE_INIT; gpio116 moved with the open), poll: no target (no tag in the lab, as decided). Check 13 stopped: dmesg was not answered within 20 s on the shell, so the display signs (no passthrough, faults, warnings, connected, drm) are not known yet on this image - not a display fail. The way back ran, phone Android slot b, adb device; pstore empty (nothing of our console to read, not known yet). The display half's proof still open; the glass and getty need the Alpine root. Next: read why dmesg hangs on this image (a kmsg reader blocked on the console? the earlier B-r5-smmu-id runs read dmesg fine) before any change to the check.

About
: walleye-display-s6e3fa5


<a id="walleye-osfact-display-dmesg-silent-read"></a>
### walleye-osfact-display-dmesg-silent-read

Date
: 2026-11-28

Brief
: Run 1's dmesg stall: the files show when it happened and what the read threw away, not why; the read now keeps, probes and retries, so the rerun answers why

Question
: Why did dmesg give no answer in 20 s on the osfact display+NFC image's shell (run 1, check 13)?

Found
: Read from run 1's kept files (lab-material/walleye/osfact-display-nfc-20261128-203441/nfc: dmesg.txt, open.txt, read.txt, verdict.txt) and the code. FACTS: (1) the NFC half's `dmesg` of the same boot answered whole (345 lines, 25 KB) and ends at kernel time 2.338 s ("walleye-init: command loop"): it was read about 3 s after boot, BEFORE the image's 5 s delay, so no display-load line is in it; the display half's `dmesg` was the first read after the display modules began to load (delay 5 s, then 13 modules, msm.ko with the SMMU on), later in the same boot, after the NFC open and its 10 s poll. (2) The cmdline is the same as the earlier display runs that read dmesg fine (ignore_loglevel, no console=, panic=5); a 27 KB log is not too big (captured display-b-r5-smmu-id log: 378 lines, 27 KB, answered in tests). (3) The way back then ran, so the phone was alive; pstore empty. (4) Shell::run threw away the lines that did come and the display step opened one connection with no handshake and asked once: nothing kept says whether the kernel was wedged by the display load, one line was lost on a fresh telnet connection, or the log reader blocked. NOT KNOWN YET: which of the three. It is not a display fail (check 13 never read the display's signs). CHANGE: Lab::read_dmesg keeps the partial lines (dmesg-partial.txt), asks a NEW connection (handshake, then uptime, load and ps with state and wchan: dmesg-stall.txt) and asks dmesg once more there; the error says how many lines came and whether a new connection answers. A wedged kernel, a lost line and a blocked reader now read differently in the rerun's files. Tested on stand-in shells: a captured 27 KB log answered whole; a first dmesg that never answers is answered on the second connection; one that never answers on two ends within two bounds with the probe kept; a phone whose new connection does not answer says so. The stand-in phone is the test fake (table of answers); the log it carries is captured text.

About
: walleye-display-s6e3fa5


<a id="walleye-osfact-display-nfc-run-2-shell-dies-after-nfc-open"></a>
### walleye-osfact-display-nfc-run-2-shell-dies-after-nfc-open

Date
: 2026-11-28

Brief
: osfact-display-nfc run 2: checks 1-12 pass again; after check 12 the telnet shell is dead (no dmesg, no new connection): same place twice, so not the dmesg read

Question
: Does the dmesg stall at check 13 clear with the keep-probe-retry read, or is the shell gone?

Found
: Run 2 (22:03): nfc-present passes, nfc0 opened and DEV_UP acked, poll: no target. Then check 13: dmesg not answered in 20 s (0 lines) and a new connection to 172.16.43.1:23 times out. So the phone's shell is gone after the NFC open, not slow: the retry read ruled out a slow dmesg. The way back ran, Android b, adb device, no pstore console (sysrq b path leaves none). Both runs died right after check 12 (the NCI open and poll); the display half was never reached. Cause not known yet: candidates are the NFC poll or the open taking the phone down or its USB gadget; next is to run the display half alone (osfact-display-ramdisk) and the NFC half alone (osfact-nfc-ramdisk) to see which one the shell dies with.

About
: walleye-display-s6e3fa5


<a id="walleye-osfact-display-nfc-run-3-shell-dies-at-the-nfc0-open"></a>
### walleye-osfact-display-nfc-run-3-shell-dies-at-the-nfc0-open

Date
: 2026-11-28

Brief
: osfact display+nfc run 3 (display read first): display read and nfc-present pass, then the shell dies at the nfc0 open (check 13); the display half is not what kills it

Question
: With the display read first and the uptime at each step, which step loses the telnet shell: the display read or the NFC open?

Found
: Run 3 (reordered image): shell up at 5 s; check 11 display read ran (13 of 13 modules ok, no passthrough, 0 smmu faults, connector connected, drm initialized; verdict not clean only because the init had not finished the list and panel_bound/crtc_active stay not known yet) answered at uptime 176 s; check 12 nfc-present passed (nfc0 from nxp-nci) answered at 176 s; check 13 (walleye-nfc-up open of nfc0 with gpio/i2c/clock reads) got no answer in 60 s and no new connection. So the shell dies at or after the nfc0 open, never at the display read; runs 1 and 2 stopped at the same place after the NFC open. The pstore on way back held no console-ramoops (not known yet what the kernel said). Way back ran: Android slot b, adb device. Nothing flashed. Open: which of the check 13 commands hangs the phone (the nfc open, the i2cdetect on c1b6000.i2c, or the debugfs reads); the next cut is the open alone, then the i2cdetect.

About
: walleye-display-s6e3fa5


<a id="walleye-osfact-shell-and-nfc-share-what"></a>
### walleye-osfact-shell-and-nfc-share-what

Date
: 2026-11-28

Brief
: The dead shell is likelier what the NFC open leaves behind than any read: run 2 answered gpio, open, i2cdetect and clk_summary whole on the display kernel, then lost the shell

Question
: What do the USB gadget shell and NFC share on msm8998, what does Android do at the NFC open, did others see a freeze on NFC open or a clk_summary read, and which cause is likeliest?

Found
: READ ONLY, 2026-11-28. (1) Evidence in our own runs. Run 2 (~/lab-material/walleye/osfact-display-nfc-20261128-215924/nfc/open.txt) answered the WHOLE one-line read on the display+NFC kernel: gpio before and after, the open (DEV_UP ok, poll 10 s no target, rc=0), i2cdetect, and the ln_bb_clk3 clk_summary lines, all with their marks and ---end; only after it the shell was gone (the dmesg ask, check 13 then). So the gpio debugfs read, i2cdetect and clk_summary all ANSWERED on this kernel: they are not the likeliest cause, and the decision's suspect (clk_summary on mmcc clocks) is weakened. The NFC-only run of 2026-11-26 (nfc-boot-20261126-161808) also read all of it; but its init had no hold and the way back ran straight after the read, so it never asked the shell anything after the open: it does not show the shell lives. Run 3 (224032, display read first) lost the shell INSIDE the same compound step (60 s, no output), last uptime answered 176 s. So in all three runs the shell is gone within seconds to tens of seconds AFTER the nfc0 open, never before it, and the display half (read first in run 3, answered at 176 s) is cleared. (2) What the gadget shell and NFC share on msm8998 (walleye dts, init banner): the walleye init starts a watchdog petter before the gadget (banner step 2); the shell is telnetd on usb0 over the dwc3 gadget a800000.usb; the NFC node is on blsp2_i2c2 (c1b6000) with the chip's IRQ gpio92 level-high on the TLMM (one parent interrupt for all gpios), VEN gpio116 (Android: gpio12; both pulled up), FIRM gpio93, and its clock ln_bb_clk3 (rpmcc, enable count 0, deviceless: nothing consumes it; Android's nq-clkreq is PM8998 gpio21). Shared: the TLMM summary interrupt, the CPU's interrupt load, the RPM/SMD channel (ln_bb_clk3 is an RPM clock), the watchdog petter and the gadget's USB interrupt. No shared I2C bus: the gadget is not on blsp2. (3) What Android does at the open (research walleye-nfc-android-dtb-read, vendor inventory): nq-nci binds 8-0028 with ven gpio12, firm gpio93, clkreq PM8998 gpio21 and BBCLK3 as ref_clk, i.e. Android turns the 19.2 MHz reference on with clkreq at the open; our open sets gpio116 high, takes no clock (mainline nxp-nci has none, research walleye-nfc-clock-and-minus-121) and walleye-nfc-up exits with the chip left powered. The NFC HAL's logcat at the open was NOT captured: not known yet. (4) Others: web searches (2026-11-28) found no report of a dead shell or freeze on NFC open from OnePlus 5 mainline or sdm845 phones, and none of clk_summary reads hanging; the OnePlus 5 (same SoC, same pin layout) reads tags with the same node (Kettunen 2022). Absence of reports is NOT evidence: those boards rarely run a USB gadget shell with a watchdog petter. LIKELIEST CAUSE (an inference, not measured): the open leaves the chip powered with its level-high interrupt on gpio92, and the interrupt load starves the gadget interrupt or the watchdog petter, or the chip's draw drops the USB; a PMIC watchdog reset would also end the shell. These predict different records, which the cut now takes: (a) an interrupt storm: the nxp-nci line in /proc/interrupts runs away between the state read before the open and right after it; (b) a reset: after the shell stops the host no longer sees gadget 1d6b:0104; (c) a hang with the net alive: the gadget stays on the bus and ping may answer; (d) a read (i2cdetect or clk_summary): the step before it answered and its own did not. THE CUT'S ORDER TESTS IT: state before the open (control), the open alone, state right after (counts), i2cdetect, clk_summary last, each with its uptime and, on a dead shell, the host's view (USB bus, ping).

Sources
: walleye-nfc-clock-and-minus-121

About
: walleye-bootimage

Material
: research/nfc/2026-11-28-osfact-display-nfc/


<a id="walleye-osfact-check-13-is-the-harness-own-deadman"></a>
### walleye-osfact-check-13-is-the-harness-own-deadman

Date
: 2026-11-28

Brief
: The osfact shell death at check 13 is our harness: the judge waits 170 s for a done line the image never says, then the init's own 180 s deadman reboots the phone

Question
: Why does walleye's osfact display+NFC image lose the lab's telnet shell at the same check in three runs (PRs 1447, 1451, 1455), and is it the device at all? (item walleye-osfact-shell-death-wider-read, before the cut run)

Found
: Read from main and the kept runs, nothing run. (1) The ramdisk's init is build/initramfs-osfact-display/init (slpi's z14 lineage): its watchdog petter pets for 90 beats of 2 s and then does reboot -f (sysrq b behind it) - a self-reboot at ~180 s uptime, the deadman every bring-up ramdisk carries. (2) Its display-load says 'walleye-display: modules done' (run 3 dmesg.txt line 373, uptime 6.18 s); DisplaySmmu::the_signs_are_read_and_judged waits until loop_is_done, which wants a line ending 'display modules: done' (display_boot.rs LOOP_DONE, the line init-display and ramroot's init say) - never seen, so it reads dmesg every 2 s for all of boot.device_wait (170 s). (3) Run 3 uptimes.txt: shell at 5 s, the display read answered at 176 s (verdict 'finished false' though 13 of 13 ok), nfc read at 176 s, then the nfc0 open (a 10 s poll) never answered and no new connection: it began ~181 s, at the deadman. Run 2 (NFC first): nfc files at 22:00:04-15 with the log ending at 2.3 s (boot ~22:00:00), then the display wait, then dmesg asked at ~22:03:03 = uptime ~183 s: dead (the 'dmesg stall' and the 'shell dies after the NFC open' are this one event). Run 1 has the same order and stop; its host times are not kept (not known yet, the same flow). The empty pstore fits a reboot -f, not a crash. The harness knows the window elsewhere (modem_boot INIT_WINDOW_S = 180, touch SELF_REBOOT_S) but display_smmu was written against init-display's 600 s hold and osfact reused slpi's init: two names for one 'done' and two deadman windows, neither declared by the image. Of the shared candidates the item names, the watchdog is the one - our own init's petter, not the SoC; blsp2 i2c, gpio93, the USB PHY clocks and mmcc under clk_summary are not needed to explain any run, and stock Android's NFC HAL and other phones' reports were not read (not needed once the clock explains each stop). The cut steps of #1459 would stop at the first piece after ~176 s. Failing test: display_smmu::tests::the_judge_counts_the_done_line_the_osfact_display_load_says (ignored in CI, fails with --ignored). Against research walleye-osfact-shell-and-nfc-share-what (same day, 'what the open leaves behind'): its run 2 evidence holds - the open's compound read answered whole - but that answer is at 22:00:15 (uptime ~15 s) and the shell was still there until the display read's 170 s wait ended (~22:03:03, uptime ~183 s): about 168 s alive after the open, not seconds; in run 3 the open began at ~181 s. The open is followed by the death in every run only because the procedure's order puts it near the 180 s mark.

About
: walleye-bootimage

Material
: research/osfact/2026-11-28-stack-whole/


<a id="walleye-osfact-display-nfc-run-4-all-20-steps-pass"></a>
### walleye-osfact-display-nfc-run-4-all-20-steps-pass

Date
: 2026-11-28

Brief
: osfact display+nfc run 4 (after judge-and-window fix #1467): all 20 steps pass; shell alive past the nfc0 open (uptime 20 s); display clean, NFC DEV_UP acked; harness deadman was the cause

Question
: Does the osfact display+NFC image's shell survive the nfc0 open once the judge counts the done line and the display wait fits the init's window?

Found
: Run 4 passed 20 of 20. Display read at 9 s: no passthrough, 0 faults, 0 rcg warnings, 0 DSI -110, 13/13 modules, connector connected, drm up (panel_bound and crtc_active not known yet: no captured text). nfc0 open at 10-20 s: gpio116 (VEN) went high, nxp-nci irq count 0 to 8, chip answered NCI init (DEV_UP after CORE_RESET and CORE_INIT), no tag in range. The shell answered through i2cdetect and clk_summary; way back to Android slot b worked (z21 kept). The earlier three stops (runs 1-3) were the harness's own deadman, not the NFC open. Pstore not readable after the way back (empty): not known yet. Glass and getty on tty1 still owed: needs the Alpine root of an osfact install; item walleye-osfact-image-display stays open. Used by run 4; no go was open.

About
: walleye-display-s6e3fa5


<a id="walleye-modem-mm-first-try-run-11-tqftpserv-wlanmdsp-served-ruleset-and-mcfg-loop-remain"></a>
### walleye-modem-mm-first-try-run-11-tqftpserv-wlanmdsp-served-ruleset-and-mcfg-loop-remain

Date
: 2026-11-29

Brief
: Eleventh modem try (run modem-boot-20261129-005757): 26 of 26 pass; wlanmdsp.mbn now served; ota_firewall/ruleset still refused, mcfg.tmp written 9 times; tqftpserv-clean fails

Question
: With wlanmdsp.mbn in the firmware tar, does the next modem boot's tqftpserv log pass modem-tqftpserv-clean.sh?

Found
: No: fail 'refused ota_firewall/ruleset' (RRQ /readwrite/ota_firewall/ruleset: unable to open (2)); 9 WRQ+RRQ pairs of /readwrite/mcfg.tmp (the loop, same count as run 5's capture); wlanmdsp.mbn RRQ now answered (rsize=3723164), no refusal of any /readonly file. Other lines: remoteproc modem CRASHED, slpi_v2.mdt firmware load failed -2 (qcom/msm8998/google/walleye), mmcli -L 'No modems were found', qmicli ids error; qrtr-lookup 6 services. Way back: fastboot reboot, Android b in 30 s, card/boot chain/slots equal. Nothing flashed. Kept in ~/lab-material/walleye/modem-boot-20261129-005757. The 3-write threshold is not decided by this boot: the loop is 9 and not clean.

About
: modem-calls


<a id="walleye-osfact-window-bound-boot-wait-counts-170"></a>
### walleye-osfact-window-bound-boot-wait-counts-170

Date
: 2026-11-29

Brief
: A dry run of the osfact procedure with one 30 s bound is refused: boot_once counts [boot] device_wait 170 s of the 180 s window, so every bounded step after it ends past it

Question
: With self_reboot_window = 180 declared on osfact-display-nfc and Step::within on the steps (lab-tools #537, #541, lpoco-attended 0.46.20), does the real procedure's dry run pass?

Found
: No. bin/attended run osfact-display-nfc-on-the-pixel-2 --dry-run with the shell step bounded at 30 s stops at step 10: 'image osfact-display-nfc reboots itself 180 s after its boot (self_reboot_window), and the run's bounds pass it: the shell answers and the image has its delay (ends at 200 s)'. The window opens at boot_once (step 7) with the wait for the gadget, which is [boot] device_wait = 170 (steps.rs memory_boot_of), shared by every try; the steps after it may total 10 s. The real steps need about 30 + 50 + 90 s. Two gaps in lab-tools, neither in walleye: (1) the boot's wait cannot be set for one image - it should be the image's own, below its window; (2) check_from has no bound: Step::within needs run_step(Step::new(Kind::Check ...).sourced(..)), and needs_source is private, so the dry run would stop refusing a check with no source. Source: lab-tools origin/main attended/src/lib.rs (judge_window, Step::within), attended/src/steps.rs (memory_boot_of).

About
: walleye-bootimage


<a id="walleye-dsi-panel-graph-endpoint-dtbs-check"></a>
### walleye-dsi-panel-graph-endpoint-dtbs-check

Date
: 2026-11-29

Brief
: The v4 DSI binding needs no endpoint on the board topic (its DSI is disabled); the panel series carries the graph and dtbs_check is clean against v4

Question
: What does Kozlowski's v4 DSI graph-endpoint binding ask of walleye's board and panel topics, and does the dtb pass it?

Found
: The v4 binding (lore 20261114-display-msm-of-graph-v4-0-b8de044c6c1b, patch 4/4: port@1 must carry an endpoint with remote-endpoint) applies to an enabled DSI node; dtschema skips disabled ones. topic/walleye-board holds no display node (mdss_dsi0 is disabled by msm8998.dtsi), so its dtb is clean with v4 and needs no endpoint. The only place the graph existed was the lab's dt/msm8998-google-walleye-display.dts. Measured with lpoco-bringup dt-check dtbs on v7.3 + the patch's blob (e4fd1cbbd4e0..e9446a333fa1): the panel nodes with the endpoint removed fail ('remote-endpoint' is a required property), so the check has teeth. Two other gaps showed once the MDSS was enabled: samsung,s6e3fa5 had no binding, and qcom,msm8998-mdss.yaml rejects the SoC dtsi's hdmi-tx and hdmi-phy children (no v7.3 board had enabled the MDSS; oneplus-cheeseburger is clean for that reason). The remade topic/walleye-panel-s6e3fa5 (4585483f5e8e, four commits on the board: panel binding, mdss HDMI children, driver, board nodes with the graph) is dtbs_check clean against v4, both bindings pass dt_binding_check, the driver builds with W=1, checkpatch --strict is clean but for the sign-off (and MAINTAINERS' per-patch note on the driver, whose entry rides in the binding patch). List ufs-off-panel-series assembles (tag int/walleye/ufs-off-panel-series/v7.3/1, not published: no image names it). NOT KNOWN YET: that the panel nodes boot from the board file (the lab's variant has booted them; the board file's pin states and rails are the same values under new labels); that lore has no HDMI-children fix of its own already.

About
: walleye-display-s6e3fa5

Material
: research/walleye-display-s6e3fa5/2026-11-29-dsi-graph/


<a id="walleye-board-image-first-boot-boots-shell-and-gadget"></a>
### walleye-board-image-first-boot-boots-shell-and-gadget

Date
: 2026-11-29

Brief
: The board-topic ufs-off image (ed1dcc8f) booted once from RAM on walleye: Linux 7.3.0 up, USB gadget and telnet shell answer, no oops; charger waits on tps61099, no power_supply yet

Question
: Does the ufs-off image built from int/walleye/ufs-off/v7.3/2 (topic/walleye-board first) boot by fastboot boot and pass the checks the dt/ dtb passed?

Found
: Run by hand through lpoco lab (no prepared procedure names this image): battery 100, adb reboot bootloader, lpoco lab fastboot boot now boot-board.img (sha256 ed1dcc8f... read before). Left fastboot after 15 s, USB gadget 1d6b:0104 after 18 s, telnet shell on 172.16.43.1, kernel 7.3.0 (Nov 29 18:37:47), Machine model Google Pixel 2, a800000.usb in /sys/class/udc, up 1 min, no panic or oops in 332 dmesg lines. Same as the dt/ boots: msm_serial c16f000.serial probe error -2. New with the board topic: 'regulator-tps61099-vbus: deferred probe pending: can't get GPIO' and 'charger@1000: wait for supplier tps61099' - /sys/class/power_supply is empty. The init's 180 s deadman ended the try; Android answered on slot b (adb device, slot_suffix _b). Not done: the dt/ comparison of power_supply, i2c and input lists (walleye has no suite login), slots' flags after not read. Dmesg kept at the build dir board-run/dmesg.txt.

About
: walleye-bootimage


<a id="walleye-osfact-boot-wait-10-fits-the-window"></a>
### walleye-osfact-boot-wait-10-fits-the-window

Date
: 2026-11-29

Brief
: osfact-display-nfc declares boot_wait 10 and bounded steps: the real dry run passes, one with boot_wait 100 is refused at step 13 (ends at 190 s)

Question
: Does the osfact procedure's dry run pass with the image's own boot_wait and the steps' bounds, and refuse a run over the window?

Found
: boot_wait = 10 (gadget answered at uptime 5 s in one run, research/osfact/2026-11-28-stack-whole/run3-uptimes.txt) + shell 10 + display read 60 + after-display 90 = 170 s of 180, slack 10. bin/attended run osfact-display-nfc-on-the-pixel-2 --dry-run: all 20 steps passed. With boot_wait = 100: stopped at check 13, ends at 190 s. Bounds are declared, not enforced: nfc_boot's shell calls keep their 60 s timeouts. The display wait cap fell from 50 to 40 s. The modem image's boot_wait is not known yet (no measured gadget time).

About
: walleye-bootimage

Supersedes
: walleye-osfact-window-bound-boot-wait-counts-170


<a id="walleye-board-tps61099-vbus-deferral-read"></a>
### walleye-board-tps61099-vbus-deferral-read

Date
: 2026-11-29

Brief
: Two causes: the charger waits on the vendor overlay's /soc@0/tps61099 (dt/ disables it; the board image's wrapper does not); why the regulator's GPIO is not found is not known yet

Question
: Why does the board boot (ed1dcc8f) defer regulator-tps61099-vbus on its GPIO and the charger on its supplier, when dt/'s boots did not?

Found
: The charger's supplier /soc@0/tps61099/ti,tps61099 comes from the bootloader-merged vendor dtbo; dt/ sets it disabled, the topic (upstream-clean) and the image wrapper do not: fix is the wrapper's, not the topic's. The regulator's gpios phandle resolves to pmic@0/gpio@c000 pin 5 as in dt/, PINCTRL_QCOM_SPMI_PMIC=y; dt/ boots with spmi-gpio debug show the chip registering, the board boot has no debug so whether it registered is not known yet. Captured text and the decompiled dtb in the folder.

About
: walleye-bootimage

Material
: research/walleye-board-tps61099-vbus-read/2026-11-29/


<a id="walleye-board-tps61099-wrapper-built"></a>
### walleye-board-tps61099-wrapper-built

Date
: 2026-11-29

Brief
: The board image's wrapper now disables /soc@0/tps61099 (image 8668f3f8); board-gpio (d88ad7ab, a kernel with DYNAMIC_DEBUG) adds the spmi-gpio dyndbg words; host checks pass, boot not known yet

Question
: Does the wrapper fix build and keep the host gates, and can one variant say why the tps61099 regulator's GPIO is not found?

Found
: The build works: tps61099 disabled in the dtb (dtc read); dtbo-overlay-merges, overlay-collisions, overlay-clock-gcc, adreno-smmu-disabled and ufs-off-image pass; image check passes for board; ensure equal for board, board-gpio and the new kernel build walleye-ufs-off-board-dyndbg (the board kernel had no DYNAMIC_DEBUG, so dyndbg on it would print nothing). Rejected: the node disabled in the topic (upstream-clean, dt/ keeps it locally) and dyndbg on the old kernel. Not known yet: whether the charger gets its supplier and whether gpio@c000 registers; the keeper's board-gpio boot says.

About
: walleye-bootimage

Material
: research/walleye-board-image-from-tag/2026-11-29/


<a id="walleye-board-gpio-boot-charger-registers"></a>
### walleye-board-gpio-boot-charger-registers

Date
: 2026-11-29

Brief
: board-gpio (wrapper disables tps61099) booted once from RAM: Linux 7.3.0 up 9 s, 0 oops, pmi8998-charger appears as a power supply (USB, online 1, Full)

Question
: Does the board image with tps61099 disabled show a power_supply, and what do the spmi-gpio dyndbg lines say?

Found
: Run boot-board-gpio-20261130-003300 (WALLEYE_BOOT_IMAGE=board-gpio, 10/10 steps): shell and gadget answer, 0 oops/panic/BUG, power supply pmi8998-charger type USB online 1 status Full health Good; capacity/present/temp absent (no fuel gauge yet). So the wrapper disabling /soc@0/tps61099 closes the charger deferral. The dmesg has no spmi-gpio register lines (gpio@c000 try to register not seen) and no tps61099 line: the GPIO question is not known yet, moot while the node is disabled. One spmi line: pmi8998@3 has no 'reg' property (err -22). Way back passed, Android slot b, nothing flashed.

Sources
: walleye-board-tps61099-wrapper-built

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-30-board-gpio-run/


<a id="walleye-osfact-switch-root-handover-built"></a>
### walleye-osfact-switch-root-handover-built

Date
: 2026-11-30

Brief
: walleye's osfact ramdisk hands PID 1 to switch_root on a request (host test passes, image packed twice equal); osfact 0.7.2 refuses the declaration's root_connection

Question
: Can walleye's osfact image hand over to the pushed root when the plan's switch-root enter line asks, and can device.toml declare the ssh root connection?

Found
: The enter line is 'setsid switch_root /mm /sbin/init' run by the telnet shell, which is not PID 1; so /bin/switch_root in the ramdisk is a shim that checks the mount point and command and writes /tmp/handover.req, and PID 1's loop execs /bin/walleye-handover: killall udhcpd, telnetd, mount --move proc sys dev into the root (osfact refuses binds on a switch-root plan), exec busybox switch_root. tests/host/osfact-handover.sh passes on stand-ins and fails when the order is swapped. Image rebuilt: boot.img c96d34bb twice equal, UFS-off gate pass, not booted. Not done: osfact 0.7.2's declaration reader refuses [install.root_connection], how and root_command (deny_unknown_fields) and pack writes chroot plans, so device.toml cannot declare them and the dry run lists a switch-root enter only for a hand-edited plan; lab-tools must read them.

About
: walleye-bootimage

Material
: research/osfact/2026-11-30-switch-root-handover/


<a id="walleye-osfact-switch-root-handover-declared"></a>
### walleye-osfact-switch-root-handover-declared

Date
: 2026-11-30

Brief
: device.toml declares the ssh root connection and switch_root; osfact 0.8.0 packs the plan, the dry run lists the handover, the test key is made

Question
: Does walleye's device.toml, on osfact 0.8.0 and lpoco-lab 0.55.10, pack a switch_root plan with the root's ssh connection and a test key's public half in the root?

Found
: Yes on the host. [install.root] how = switch-root (no binds), check test -e /sbin/init, [install.root_connection] 172.16.43.1:22 root with the test key's absolute path, way_back.root_command: osfact pack writes them; the dry run from the enter line equals the captured switch-root dry run (tests/host/osfact-switch-root-plan.sh). The new ed25519 test key (private mode 600 outside git) has its public half in rootfs/osfact-alpine.toml as root/.ssh/authorized_keys mode 600, two packs equal (root.tar.gz 53d27aef), boot.img unchanged c96d34bb. lpoco-lab 0.55.6-0.55.9 refuse the new keys, 0.55.10 reads them: the schema pin moved to it. The pack carries Alpine's own sshd_config, not the old overlay's 10-lab.conf; whether it lets the key in and listens on usb0 is NOT KNOWN YET (the keeper run reads it). Not run on the phone.

About
: walleye-bootimage

Material
: research/osfact/2026-11-30-switch-root-handover-declared/


<a id="walleye-osfact-switch-root-handover-run-passes"></a>
### walleye-osfact-switch-root-handover-run-passes

Date
: 2026-11-30

Brief
: switch_root handover on the real walleye: PID 1 hands over, root's sshd answers the test key at 41 s, check passes; rmtfs and tqftpserv fail

Question
: does the osfact image's PID 1 hand over by switch_root and does the root's sshd let the test key in?

Found
: Yes: install now (osfact 0.8.0, boot.img c96d34bb) passed steps 1-3; ssh answered 41 s in and test -e /sbin/init held. In the root openrc runs: udev, sshd, dnsmasq, networking started; rmtfs and tqftpserv failed, dbus and modemmanager stopped (cause not read: NOT KNOWN YET). Kernel 7.3.0, no oops. osfact does not run the way back on success: run through lpoco lab phone root over ssh; Android slot b, nothing flashed. Run 1 stopped at step 1: phone was in Android, not fastboot.

About
: walleye-bootimage

Material
: research/osfact/2026-11-30-switch-root-handover-run/


<a id="walleye-osfact-services-read-planned"></a>
### walleye-osfact-services-read-planned

Date
: 2026-11-30

Brief
: device.toml's root ssh check reads rc-status, the not-started services' status and init scripts, logs and nodes (ends in true); osfact 0.9.0 cannot carry [install] after yet

Question
: How does the next switch_root run read why rmtfs, tqftpserv and dbus did not start, and return to Android by itself?

Found
: The reads ride in device.toml's [install.root] check after test -e /sbin/init, ending in true, after a 20 s settle wait; tests/host/osfact-services-read.sh passes on osfact 0.9.0's dry run (seen failing first). osfact 0.9.0's pack refuses [install] after (declaration reader: unknown field) and writes after=stay: the way back stays by hand until lab-tools' osfact-pack-declares-after. Not measured: the output on the phone, 20 s enough, any syslog.

About
: walleye-bootimage

Material
: research/osfact/2026-11-30-services-read/


<a id="walleye-osfact-services-run-reads-why"></a>
### walleye-osfact-services-run-reads-why

Date
: 2026-11-30

Brief
: services run: rmtfs started; dbus needs a messagebus user the root lacks, so modemmanager stays stopped; tqftpserv failed at boot, cause not known yet

Question
: why did rmtfs, tqftpserv, dbus and modemmanager not start in the switched root, and does rc-status show the enabled services started

Found
: Read: rmtfs started (29 s); tqftpserv failed at boot, but `rc-service tqftpserv start` answered ok by hand after (why it failed at boot: NOT KNOWN YET; CONFIG_QRTR=m, no AF_QIPCRTR in /proc/net/protocols, no log: the profile has no syslog); dbus stopped: "checkpath: owner 'root:messagebus' not found" - the packed root has no messagebus user (nor /etc/machine-id), so dbus never starts and modemmanager (needs dbus, polkit) stays stopped; udev, udev-trigger, udev-settle, udev-postmount, dnsmasq, sshd, networking started. /var/log is empty. /sys/class/remoteproc lists nothing. No oops. Way back: sysrq b over ssh (lpoco lab phone root), adb get-state device, slot _b, nothing flashed.

About
: walleye-bootimage

Material
: research/osfact/2026-11-30-services-run/


<a id="osfact-0100-after-way-back-declared"></a>
### osfact-0100-after-way-back-declared

Date
: 2026-11-30

Brief
: osfact 0.10.0 reads device.toml's [install] after = way-back; pack writes it and the dry run lists the way back after the root check

Question
: Does device.toml declare the way back so a good run returns to Android by itself, with osfact 0.10.0?

Found
: Yes on the host: pack writes after = "way-back" into install.toml; install now --dry-run ends with 'the way back below is run (after = way-back)', the shell way back, the over-ssh way back and back_on. 0.10.0 prints the ssh check as one sh -c string (0.9.0 as separate words), so the plan test compares to a new capture. Not measured: the phone's return (a keeper run's back_on).

About
: walleye-bootimage

Material
: research/osfact/2026-11-30-after-way-back/


<a id="walleye-ours-tags-and-panel-series-list-assembled"></a>
### walleye-ours-tags-and-panel-series-list-assembled

Date
: 2026-11-30

Brief
: OURS tags on mdss-reset, drv2624 and audio topics; ufs-off-panel-series now carries mdss-reset and the identity topic: assembled as int/walleye/ufs-off-panel-series/v7.3/2, dtb builds, not booted

Question
: Which topic commits lack the OURS(item) subject, and does the panel series list assemble with mdss-reset and the identity topic once they are tagged?

Found
: Panel (4 commits), board, identity and fuel-gauge already carried OURS. Rewrote subjects only (git diff of each tree empty): topic/walleye-mdss-reset 58d8fd902 -> 2f42eeda4, topic/walleye-drv2624 51274968e -> 37d683387 (4 commits), topic/walleye-audio-adsp-q6 a8be02235 -> 1d87786e4 (8 commits); old tips kept at archive/walleye-mdss-reset-58d8fd902, archive/walleye-drv2624-51274968e, archive/walleye-audio-adsp-q6-a8be02235, all pushed and read back by ls-remote. lpoco bringup kernel assemble ufs-off-panel-series merged all four topics (board, panel, mdss-reset, identity): tag int/walleye/ufs-off-panel-series/v7.3/2 (commit 73131617b), pushed; qcom/msm8998-google-walleye.dtb builds from it and holds the s6e3fa5 node. Not booted: a boot is a keeper try. tas2557-v3 stays FROMLIST (Boiano's patches, not ours).

About
: walleye-bootimage


<a id="walleye-display-image-from-tag"></a>
### walleye-display-image-from-tag

Date
: 2026-11-30

Brief
: Display image from the panel series' tag built: kernel, 12 modules and dtb from int/walleye/ufs-off-panel-series/v7.3/2, no dt/ file; 3565f2d8 twice equal, host checks pass, never booted

Question
: Can the display image be made from the tag alone, so the dt/ display variants retire after one keeper boot?

Found
: Yes on the host: the tag's board file under the image wrapper (overlay deletions, tps61099 off, stock ramoops layout) and 126 generated stubs gives dtb 71c980fd; the four dtb checks and the UFS-off gate pass; the kernel of walleye.config plus walleye-display-late.config has 12 display modules (mdt_loader built in); image 3565f2d8 swapped twice equal into b-r5-smmu-id's header and ramdisk shape; image ensure takes it from the seed. Not booted: NOT KNOWN YET.

About
: walleye-display-s6e3fa5

Material
: research/walleye-display-image-from-tag/2026-11-30/


<a id="walleye-display-panel-series-run-1-msm-silent"></a>
### walleye-display-panel-series-run-1-msm-silent

Date
: 2026-11-30

Brief
: display-panel-series from RAM (used by run 1): 12 of 12 modules ok, SMMU on, signs 0, but no drm card0 and no msm probe line at all; way back Android b

Question
: Does the display image built from the panel series' tag bring the display up (display-boot-clean)?

Found
: Booted once from fastboot, nothing flashed (readings ~/lab-material/walleye/display-smmu-on-20261130-073645). passthrough no, smmu_faults 0, rcg 0, dsi_110 0, modules 12 of 12 ok (msm.ko and panel-samsung-s6e3fa5 inserted). Stopped at check 10: /sys/class/drm lists only version, drm not initialized, no card0-crtc0 thread. dmesg holds no msm, dpu, dsi or panel probe line and no deferral after the modules; dtb has mdss, dpu, dsi okay. Cause not in the logs. pstore empty after way back. Phone back on Android slot b, adb device.

About
: walleye-display-s6e3fa5


<a id="walleye-display-panel-series-dtb-diff"></a>
### walleye-display-panel-series-dtb-diff

Date
: 2026-11-30

Brief
: Panel-series display dtb vs B-r5-smmu-id's on the host: the display subtree and msm.ko's OF aliases match; the dtb is not the cause, not known yet; a silent defer is the candidate

Question
: Why does msm not probe on the panel-series image: what differs in the display dtb or the msm OF matches?

Found
: Display subtrees equal in compatibles, status, clocks, iommus, graph, HDMI; diffs only a missing dsi vdd-supply, a missing panel sleep pinctrl, label and order. msm.ko aliases cover every node. Same smem node and config. Both kernels 7.3. Cause NOT KNOWN YET; candidate: msm_mdss.c:380 qcom_ubwc_config_get_data returns a silent -EPROBE_DEFER when smem is not available (read, not run). Next: one phone read of devices_deferred.

About
: walleye-display-s6e3fa5

Material
: research/walleye-display-panel-series-dtb-diff/2026-11-30/


<a id="walleye-display-panel-series-run-2-dsi-deferred"></a>
### walleye-display-panel-series-run-2-dsi-deferred

Date
: 2026-11-30

Brief
: display-panel-series run 2 (used by run 2): 12 of 12 modules, SMMU on, signs 0; msm-mdss, dpu, dsi-phy bound, c994000.dsi alone deferred, no card0, no mipi-dsi device

Question
: Why does msm not probe on the panel-series image (run 2, devices-deferred.txt)?

Found
: Readings in ~/lab-material/walleye/display-smmu-on-20261130-080803. devices_deferred lists only c994000.dsi; c900000 (msm-mdss), c901000 (msm_dpu), c994400 (dsi phy) have drivers bound; the dsi has none, and /sys/bus/mipi-dsi/devices is empty, so the panel (s6e3fa5, loaded at 6.17 s) never gets its device. dmesg has no probe line: a silent defer of the DSI host, after the dpu bound. The dtb is the same as the known-good one (dtb diff), so the cause is in the kernel side: the dsi host waits on a provider the panel series changed (candidates: a supply the DSI binding v4 now takes, or the panel/graph endpoint). Not known yet which. Next: read the dsi node's supplies and graph in the built dtb against msm dsi probe's defer paths (host-side), then one phone try with dynamic debug on dsi_host.

About
: walleye-display-s6e3fa5


<a id="walleye-display-dsi-defer-kernel-diff"></a>
### walleye-display-dsi-defer-kernel-diff

Date
: 2026-11-30

Brief
: msm's DSI code is identical on both kernels; the diff is the panel driver and bindings; cause not known yet, narrowed to a silent regulator defer in msm_dsi_host_init

Question
: Why c994000.dsi defers silently on the panel-series kernel but not on B-r5-smmu-id's: the kernel diff and the DSI probe path

Found
: No difference in drivers/gpu/drm/msm, soc/qcom or drivers/base between tags display-smmu-id/v7.3/1 and ufs-off-panel-series/v7.3/2; five files differ (panel driver, Kconfig, Makefile, two bindings). The only silent -EPROBE_DEFER on the DSI probe path is devm_regulator_bulk_get_const (vdd, vdda) in msm_dsi_host_init; the new dts gives no vdd-supply, the known-good one does; run 2's dmesg shows neither the dummy-regulator warning nor any DSI probe line. Cause: not known yet.

About
: walleye-display-s6e3fa5

Material
: research/walleye-display-s6e3fa5/2026-11-30/


<a id="walleye-display-dsi-vdd-supply"></a>
### walleye-display-dsi-vdd-supply

Date
: 2026-11-30

Brief
: The known-good DSI node's vdd-supply (vreg_l1a) carried into the panel-series topic; tag /3 and the display image rebuilt (f43d8bd5), host checks pass; whether it clears the defer is not known yet

Question
: What vdd-supply does the known-good B-r5-smmu-id dtb give the DSI controller, and does the panel-series topic carry it?

Found
: dsi@c994000 has vdd-supply = vreg_l1a_0p875 and vdda = vreg_l2a_1p2; the topic had only vdda. Added to topic/walleye-panel-s6e3fa5 (tip bae99f27, old tip archived), tag int/walleye/ufs-off-panel-series/v7.3/3 differs from /2 by that line, dtb differs from /2's by exactly it, image rebuilt equal twice; checks pass. Not run on the phone: cause not known yet.

About
: walleye-display-s6e3fa5

Material
: research/walleye-display-s6e3fa5/2026-11-30/


<a id="walleye-display-panel-series-run-3-dsi-still-deferred"></a>
### walleye-display-panel-series-run-3-dsi-still-deferred

Date
: 2026-11-30

Brief
: display-panel-series run 3 (tag /3, f43d8bd5, with the DSI vdd-supply): 12 of 12 modules, SMMU on, signs 0; c994000.dsi still the only deferred device, no card0; the vdd-supply did not clear it

Question
: Does the DSI node's known-good vdd-supply (vreg_l1a) clear the c994000.dsi defer on the panel-series image?

Found
: No. Run 3 (2026-11-30 08:55, readings in ~/lab-material/walleye/display-smmu-on-20261130-085505) stopped at check 10 like run 2: passthrough no, smmu_faults 0, rcg 0, dsi_110 0, modules 12/12; devices_deferred lists only c994000.dsi; msm-mdss, dpu, dsi-phy bound; no card0, drm not initialized; no msm probe line in dmesg. Way back Android b, adb device; pstore empty (nothing readable). Not known yet why dsi defers: next is the decision's step two, a phone try reading it (devices_deferred reason, /sys/class/regulator, dyndbg on regulator core and msm dsi), which needs a debug image/cmdline built first.

About
: walleye-display-s6e3fa5


<a id="walleye-display-panel-series-run-4-dyndbg-dsi-defer-silent"></a>
### walleye-display-panel-series-run-4-dyndbg-dsi-defer-silent

Date
: 2026-11-30

Brief
: display-panel-series-dyndbg (used by run 4): c994000.dsi defers at once, no dsi*.c or regulator/core.c line says why; DBG() there is drm.debug, not dyndbg

Question
: Why does c994000.dsi defer on the panel-series image with the vdd-supply carried?

Found
: Run 4 (image display-panel-series-dyndbg 3a0c8b9f, tag /3, from RAM, readings ~/lab-material/walleye/display-smmu-on-20261130-091835): 12 of 12 modules, SMMU on, signs 0, no card0, c994000.dsi the only deferred device, way back Android b. dmesg: dd.c lines show msm_dsi probing c994000.dsi at 6.2018 s and Added to deferred list in the same millisecond; the DSI phy (c994400) is bound and msm_dpu bound before it. dyndbg for dsi*.c printed no line at all (msm's DBG() is DRM_DEBUG_DRIVER, switched by drm.debug=0x2, never by dyndbg), regulator/core.c printed nothing about it: so the defer is not a regulator lookup that the core logs, and dsi.c's two phy-not-ready paths would print DRM_DEV_ERROR and did not. Not known yet: which call in msm_dsi_host_init/dsi_host_parse_dt returns -EPROBE_DEFER. Next: a cmdline with drm.debug=0x2 (fits the 160-byte budget if dyndbg words are cut) and/or a function-graph or kprobe trace of msm_dsi_host_init's callees.

About
: walleye-display-s6e3fa5


<a id="walleye-display-panel-series-run-5-drmdebug-no-drm-lines"></a>
### walleye-display-panel-series-run-5-drmdebug-no-drm-lines

Date
: 2026-11-30

Brief
: display-panel-series-drmdebug (used by run 5): drm.debug=0x2 reached the cmdline, yet dmesg holds no [drm line at all; c994000.dsi still deferred, no card0

Question
: With drm.debug=0x2 on the cmdline, where does msm_dsi_host_init return -EPROBE_DEFER?

Found
: Run 5 (20261130-094807, display-smmu-on, WALLEYE_BOOT_IMAGE=display-panel-series-drmdebug, from RAM, nothing flashed): cmdline shows drm.debug=0x2; 12 of 12 modules ok, SMMU on, faults 0, rcg 0, dsi_110 0; devices_deferred: c994000.dsi only; no card0; dmesg (363 lines) has no [drm line, not even from drm.ko or msm.ko, so drm.debug has no effect in this kernel - candidate: CONFIG_DRM_USE_DYNAMIC_DEBUG, so DBG is a dyndbg site not drm.debug; not known yet. Way back Android b, adb device. Readings in ~/lab-material/walleye/display-smmu-on-20261130-094807.

About
: walleye-display-s6e3fa5


<a id="walleye-display-panel-series-xdtb-image-built"></a>
### walleye-display-panel-series-xdtb-image-built

Date
: 2026-11-30

Brief
: display-panel-series-xdtb built: the panel-series kernel and ramdisk (v7.3/3) with B-r5-smmu-id's dtb c6d840a7; rebuilt equal, gates pass; never booted

Question
: Can the DSI host's defer be split between dtb and kernel by one crossover image (decision 2026-11-30-walleye-dsi-defer-halved-by-crossover)?

Found
: Recipe [images.display-panel-series-xdtb]: control display-panel-series, dtb c6d840a7 (B-r5-smmu-id's). lpoco-bringup image ensure then --rebuild: sha256 05aeb536a95f0e13ce643b243658b2c342a9c13375cc5797affdd8e22de3ce50 equal; header command line equals the control's (unpack_bootimg); kernel 15802757 -> 15805560 bytes (the dtb differs). Gates pass: ufs-off-image, image-ramoops-stock-layout, image-without-iommu-passthrough, image-recipe. Never booted: NOT KNOWN YET; one keeper run with WALLEYE_BOOT_IMAGE=display-panel-series-xdtb.

About
: walleye-display-s6e3fa5


<a id="walleye-display-panel-series-xdtb-run-6-dsi-bound"></a>
### walleye-display-panel-series-xdtb-run-6-dsi-bound

Date
: 2026-11-30

Brief
: display-panel-series-xdtb (used by run 6, 20261130-100804): c994000.dsi bound, panel-samsung-s6e3fa5 bound to c994000.dsi.0, DSI-1 connected, drm up; the cause of the defer is in the dtb

Question
: Does the panel-series kernel and ramdisk (tag v7.3/3) with B-r5-smmu-id's known-good dtb bind c994000.dsi?

Found
: 12 of 12 modules, SMMU on, faults 0, rcg 0, dsi -110 0; msm_dpu bound c994000.dsi; the mipi-dsi device c994000.dsi.0 has the s6e3fa5 driver; connector connected, drm initialized, CRTC thread present; panel_bound and crtc_active not judged by the procedure (no captured text yet). Nothing flashed; way back Android slot b, adb device; pstore empty (nothing to read). So the kernel and modules are fine; the panel-series dtb differs from the known-good one in a way that keeps the DSI host deferred. Readings: ~/lab-material/walleye/display-smmu-on-20261130-100804/. Next: diff the two dtbs by decompiled text on the host (the earlier diff compared the display subtree and aliases only; look at the whole tree: regulators, pinctrl, clocks the DSI node references).

About
: walleye-display-s6e3fa5


<a id="walleye-display-dsi-whole-tree-dtb-diff"></a>
### walleye-display-dsi-whole-tree-dtb-diff

Date
: 2026-11-30

Brief
: Whole-tree dtb diff, panel-series vs B-r5-smmu-id: the DSI host's whole dependency chain is equal by meaning; five groups differ elsewhere; cause not known yet

Question
: Which difference in the panel-series dtb keeps c994000.dsi deferring, read over the whole tree (regulators and parents, pinctrl, clocks, power-domains, graph, HDMI, chosen, aliases, reserved-memory)?

Found
: Same kernel, ramdisk, header; only the dtb differs. By meaning (dts-norm.awk, labels stripped) c994000.dsi, its phy, mmcc parent clocks, rpmpd/opp, l1 and l2 and their parents, graph, HDMI, chosen, aliases and smem are equal. Differences: panel pinctrl sleep state; allow-set-load on l14/l22 and min/max on l6/l28; touch, pm8998 wdt, fuel-gauge nodes; reserved-memory layout (stock Android vs mainline); google,wahoo compatible. Runs 2-5: devices_deferred reason empty, probe deferred 76 us after really_probe with no dsi/regulator/dd line, so a silent regulator-lookup defer; the diff shows no reason. Cause NOT KNOWN YET; next a bisect by crossover over the five groups.

About
: walleye-display-s6e3fa5

Material
: research/walleye-display-dsi-whole-tree-dtb-diff/2026-11-30/


<a id="walleye-display-dsi-crossover-images-built"></a>
### walleye-display-dsi-crossover-images-built

Date
: 2026-11-30

Brief
: Five crossover images xg1..xg5: the panel-series dtb plus one group of the known-good dtb's differences each, proven by the captured diff; built twice equal; never booted

Question
: Can the five groups of the dtbs' differences be laid over the panel-series dtb one at a time, so five keeper boots name the group that keeps c994000.dsi deferred?

Found
: tools/walleye-dtb-crossover lays build/dtb-crossover/gN-*.dtsi over the decompiled base (labels kept) and compiles with symbols; tests/host/dtb-crossover.sh: each group removes only lines of the captured whole-tree diff and adds none (seen failing on a wrong donor and on a mistyped group), twice equal. Images display-panel-series-xg1..5 (groups: panel pinctrl sleep 25 lines; rpm constraints and rails 6; touch, wdt, fuel gauge with the rails 59; reserved-memory layout 29; google,wahoo 2) built from recipes equal to the declared sha256, --rebuild equal; gates ufs-off, ramoops stock layout, no iommu.passthrough, recipe pass. Group 3 carries the rails l6 and l28 its supplies need. Never booted: NOT KNOWN YET; one keeper run each (WALLEYE_BOOT_IMAGE=display-panel-series-xgN).

About
: walleye-display-s6e3fa5

Material
: research/walleye-display-dsi-crossover-images-built/2026-11-30/


<a id="walleye-display-dsi-crossover-xg1-xg5-all-deferred"></a>
### walleye-display-dsi-crossover-xg1-xg5-all-deferred

Date
: 2026-11-30

Brief
: All five crossover images (xg1..xg5, panel-series dtb + one group each) leave c994000.dsi deferred: no single group of the dtb diff binds it; xdtb (whole dtb) does

Question
: Which of the five dtb groups (xg1 pinctrl sleep, xg2 rpm constraints/rails, xg3 touch/wdt/fuel gauge, xg4 reserved-memory, xg5 google,wahoo) clears the DSI host's defer when laid on the panel-series dtb?

Found
: Run 7, one keeper boot each of display-smmu-on (20261130-113021 xg2, -113217 xg3, -113336 xg4, -113451 xg5, -113609 xg1; run dirs in ~/lab-material/walleye): every image 12 of 12 modules, SMMU on, signs 0, c994000.dsi in devices_deferred, no mipi-dsi device, drm not initialized, card0 absent; the phone came back to Android slot b each time, nothing flashed. So no one group alone binds the host. The cause is a combination of groups, or a difference the five groups do not cover (xdtb binds, run 6). Not known yet which. Also found: the five xg keys were declared under [images] but missing from [kernels] test, so WALLEYE_BOOT_IMAGE refused them; fixed in PR 1573 first.

About
: walleye-display-s6e3fa5

Material
: research/walleye-display-s6e3fa5/2026-11-30/


<a id="walleye-display-dsi-reverse-bisect-images-built"></a>
### walleye-display-dsi-reverse-bisect-images-built

Date
: 2026-11-30

Brief
: Reverse images xr1..xr6 (known-good dtb minus one group) and xstub (panel series dtb, symbol mdss_dsi0 on a stub): the symbol is a dtb difference the normaliser cannot see; never booted

Question
: Can the known-good dtb be taken back to the panel series' value one group at a time, so six keeper boots name a necessary piece of the c994000.dsi bind; and is every difference of the two dtbs in the five groups?

Found
: xr1..xr6 built (dtb sha e3301269, 89ecaab6, 6d83ca2e, 24140987, 3706b336, 8d421bfc), each changes only its own lines of the 120-line captured diff, twice equal, gates pass. Beyond the groups: __symbols__ (the normaliser drops it): mdss_dsi0 names a stub in the known-good dtb and the real dsi@c994000 in the panel series' one; fdtoverlay of the phone's dtbo entry 3 onto the panel series' dtb adds pinctrl-0/-1 (empty stubs), lab/ibb/vci/wqhd-vddio supplies and platform gpios to c994000.dsi and onto the known-good dtb adds nothing; a pinctrl state on an empty stub is a silent defer in the pinctrl bind (read in source earlier, not measured). xstub = the panel series' dtb with that one symbol changed. Never booted: not known yet whether the bootloader merges so on the phone and whether xstub binds.

About
: walleye-display-s6e3fa5

Material
: research/walleye-display-dsi-reverse-bisect-images-built/2026-11-30/


<a id="walleye-display-panel-series-xstub-binds"></a>
### walleye-display-panel-series-xstub-binds

Date
: 2026-11-30

Brief
: xstub (panel-series dtb, symbol mdss_dsi0 on a stub) BINDS: c994000.dsi bound, drm up, connector connected, panel-samsung-s6e3fa5 bound, 12/12 modules, SMMU on, signs 0

Question
: Does display-panel-series-xstub bind the DSI host, i.e. is the dtb symbol the cause of the defer?

Found
: Run 8 (display-smmu-on, WALLEYE_BOOT_IMAGE=display-panel-series-xstub, nothing flashed): verdict display-boot-clean; passthrough no, smmu faults 0, rcg 0, dsi -110 0, connector connected, drm initialized, crtc thread yes, msm_dpu bound c994000.dsi (dmesg 6.165), panel driver panel-samsung-s6e3fa5 on c994000.dsi.0. The five groups xg1..xg5 never bound; the symbol alone does. So the cause is the symbol: fix the board topic or the wrapper's stub generation. The six xr images are not needed (decision 2026-11-30-walleye-boot-the-symbol-image-before-the-reverse-six). Not read: dsi node pinctrl-names (the procedure does not keep it); crtc_active not judged. Way back: Android slot b, adb device, stock kept z21. Readings: ~/lab-material/walleye/display-smmu-on-20261130-124404/.

About
: walleye-display-s6e3fa5


<a id="walleye-display-panel-series-run-9-stubbed-dtb-clean"></a>
### walleye-display-panel-series-run-9-stubbed-dtb-clean

Date
: 2026-11-30

Brief
: display-panel-series (stubbed dtb, bytes of xstub) run 9: c994000.dsi bound, drm up, DSI-1 connected, panel-samsung-s6e3fa5 bound, 12/12 modules, SMMU on, signs 0; display-boot-clean

Question
: Does the panel series' own image, with the vendor-overlay targets on stubs, boot display-boot-clean on the phone (used by run 9)?

Found
: One run of procedures/display-smmu-on-on-the-pixel-2.rs on display-panel-series (3abf8a3c bytes): no passthrough, smmu_faults 0, rcg 0, dsi -110 0, modules 12 of 12, connector connected, drm initialized, crtc thread yes; msm_dpu bound c994000.dsi; sysfs shows c994000.dsi.0 driven by panel-samsung-s6e3fa5. Not judged: crtc_active (drm-state.txt kept), glass not looked at. pstore console empty. Way back Android slot b, adb device. Nothing flashed. Run files in ~/lab-material/walleye/display-smmu-on-20261130-131448/. The crossover xg1..xg5 and reverse xr1..xr6 images are not needed: the stub fix binds it.

About
: walleye-display-s6e3fa5


<a id="walleye-osfact-install-from-android-declared"></a>
### walleye-osfact-install-from-android-declared

Date
: 2026-11-30

Brief
: osfact 0.12.0 reads device.toml's [install.from_android] (adb probe, reboot bootloader, fastboot getvar, wait 60); its dry run brings the phone to fastboot before step 1

Question
: Does osfact 0.12.0 accept a [install.from_android] declared in device.toml, and what does its dry run print?

Found
: osfact check says ok: device.toml; the dry run of the captured plan with the table prints the bring-to-fastboot line first, then the unchanged steps. wait = 60 from a 13 s listing after adb reboot bootloader. pack of device.toml cannot run yet (needs [[emulator]]); on a phone: not known yet.

About
: walleye-bootimage

Material
: research/osfact/2026-11-30-install-from-android/


<a id="walleye-upstream-tries-image-built"></a>
### walleye-upstream-tries-image-built

Date
: 2026-11-30

Brief
: Four series of others' carried by message-id on topics (icc-rpm fixes, MSM8998 interconnect, MSM8996/98 clocks, q6afe fix) and one test image from tag ufs-off-upstream-tries/1; not booted

Question
: Where are Baryshkov's clock and interconnect series and Packett's q6afe fix on lore, do they carry on v7.3, and does one image from a tag carrying them pass the UFS-off gate and the overlay-target check?

Found
: Found on patchwork (lore's search answers 403 here; a thread by message-id answers): interconnect v1 (8 patches, 20261019-msm8998-icc-v1-0-c2da3934b6c8@oss.qualcomm.com), clock fixes v1 (10 patches, 20261019-msm8998-fix-clocks-v1-0-370949e4d8a0@oss.qualcomm.com), q6afe [RESEND,v2] (1 patch, 20261016063536.598610-1-val@packett.cool). All apply on v7.3 with b4 shazam, but the interconnect series does NOT build on v7.3: it sets .qos.aux_qos_port, added by Konrad Dybcio's 'Assorted fixes for icc-rpm' v1 (6 patches, 20260909-topic-icc_rpm_smd_qol-v1-0-6dc5b5e97626@oss.qualcomm.com), now a fourth topic ahead of it (b4 guessed v7.2 as its base; --merge-base v7.3 fixes it). Four topics, trees equal to the shazam, commits FROMLIST(item); pushed to the fork and read back. List ufs-off-upstream-tries merges all 8 topics cleanly: tag int/walleye/ufs-off-upstream-tries/v7.3/1 (accb71eadac6, 7.3.0-00041), published. Image upstream-tries d26c5f62 (rebuilt from its recipe equal) and its variant upstream-tries-noclkignore 6fbeaca9 (the clock series' claim is a boot without clk_ignore_unused): UFS-off gate, overlay-targets (64 of 64 stubs, 10 allowed real), merges, collisions 0, clock_gcc all pass on the lab host. Outcomes per series written in the README. The q6afe fix is NOT exercised by this image (no audio nodes, only display modules in the ramdisk). NEVER BOOTED: NOT KNOWN YET.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-30-upstream-tries/


<a id="walleye-upstream-tries-phone-run-both-images-boot"></a>
### walleye-upstream-tries-phone-run-both-images-boot

Date
: 2026-11-30

Brief
: upstream-tries (icc+clk series in) boots from RAM: gadget, display, 0 oops, MDSS and USB resolve interconnect paths; noclkignore stays up past 110 s, 4 stuck-clk warnings, none of the series' clocks

Question
: Do the upstream-tries images (interconnect and clock series, q6afe not exercised) pass the outcomes written in walleye-upstream-tries-image-built?

Found
: Image upstream-tries (d26c5f62), procedure boot-image-on-the-pixel-2: all 10 steps passed, Linux 7.3.0-00041-gaccb71eadac6 up 9 s, oops/panic/BUG 0, display fb0 up, pmi8998-charger Full. By hand over the gadget shell (second boot): interconnect_summary lists the NoC providers' nodes with c900000.display-subsystem and a8f8800.usb holding paths (no deferral of MDSS or USB, no provider probe error in dmesg): PASS for series 1 (icc-rpm fixes + MSM8998 interconnect), proves only that the providers probe and the MDSS and USB paths resolve. Image upstream-tries-noclkignore (6fbeaca9, no clk_ignore_unused): booted once, shell answered at 1 min 55 s and 2 min 1 s, no reset; clk_summary lists none of gcc_gpu_bimc_gfx_src_clk, gcc_gpu_snoc_dvm_gfx_clk, gcc_mmss_qm_core_clk, gcc_mmss_qm_ahb_clk: PASS for series 2 (no control boot of the base without clk_ignore_unused, so it does not show the fix helped). Read, not judged a fail: clk_disable_unused raised 4 WARNINGs 'status stuck at on' (vmem_ahb_clk, vmem_maxi_clk, mdss_ahb_clk, gcc_rx1_usb2_clkref_clk), none a clock of the series. q6afe fix: not exercised (no audio topic, no ADSP). Nothing flashed; way back by the declared procedure, Android b (adb device). Runs kept in ~/lab-material/walleye/boot-upstream-tries-20261130-165936.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-11-30-upstream-tries-run/


<a id="walleye-display-defconfig-image-built"></a>
### walleye-display-defconfig-image-built

Date
: 2026-11-30

Brief
: Display image from tag /4 (one defconfig line on the panel topic) with no part fragment: built, swapped twice equal f954ffb3, host checks pass; never booted

Question
: What does the display part still need from build/ fragments once the kernel comes from the tag?

Found
: Only DRM_PANEL_SAMSUNG_S6E3FA5=m was missing from arm64 defconfig; one OURS commit on topic/walleye-panel-s6e3fa5, tag ufs-off-panel-series/v7.3/4, kernel from defconfig + walleye.config alone, 15 modules in the ramdisk; image display-panel-series-defconfig, not booted: not known yet

About
: walleye-display-s6e3fa5

Material
: research/walleye-display-s6e3fa5/2026-11-30-defconfig-image/


<a id="walleye-display-defconfig-image-run-1-clean-count-stop"></a>
### walleye-display-defconfig-image-run-1-clean-count-stop

Date
: 2026-11-30

Brief
: display-panel-series-defconfig (f954ffb3, no part fragment) run 1, 20261130-185648: boots, DSI bound, panel bound, drm up, SMMU on, signs 0; check 10 stopped on module count 15 vs 12

Question
: Does the tag /4 display image with no part fragment boot display-boot-clean?

Found
: From RAM, nothing flashed: left fastboot 15 s, shell answered. passthrough no, smmu_faults 0, rcg_warnings 0, dsi_110 0, connector connected, drm card0 + DSI-1 up, crtc thread yes; devices-deferred.txt holds no deferred device (c994000.dsi bound to msm_dsi, mipi-dsi c994000.dsi.0 bound to panel-samsung-s6e3fa5). The procedure stopped at check 10 only because modules_ok was 15 and [procedures.display-smmu-on-on-the-pixel-2] modules = 12 (the image carries the tag's 15 modules; the item's own proof says 15). The check was not loosened: the want is per procedure, not per image. Way back Android slot b, adb device. pstore console unreadable (no console-ramoops after the way back): not known yet. Used by run 1 of this item. Readings in ~/lab-material/walleye/display-smmu-on-20261130-185648.

About
: walleye-display-s6e3fa5


<a id="walleye-display-defconfig-image-run-2-display-boot-clean"></a>
### walleye-display-defconfig-image-run-2-display-boot-clean

Date
: 2026-11-30

Brief
: display-panel-series-defconfig (f954ffb3, no part fragment) run 2, 20261130-195140: 15 of 15 modules, SMMU on, signs 0, connected, drm up, panel driver bound; display-boot-clean

Question
: Does the tag's own defconfig line (CONFIG_DRM_PANEL_SAMSUNG_S6E3FA5=m, no part fragment) give a clean display boot from RAM with the SMMU on?

Found
: Run 2 (used by run 2 of item walleye-display-defconfig-image-run), after modules_of_IMAGE: passthrough no, smmu_faults 0, rcg_warnings 0, dsi_110 0, modules_ok 15 of 15, connector connected, drm initialized, crtc thread yes; verdict display-boot-clean. panel-driver.txt shows c994000.dsi.0 linked to panel-samsung-s6e3fa5 (the procedure still prints panel_bound/crtc_active as not known yet: no captured text to judge them by). Way back Android slot b, adb device, stock kept z21; nothing flashed. pstore read empty (not known yet). Run files: ~/lab-material/walleye/display-smmu-on-20261130-195140/. Not looked at on the glass.

About
: walleye-display-s6e3fa5


<a id="walleye-display-defconfig-glass-witnessed"></a>
### walleye-display-defconfig-glass-witnessed

Date
: 2026-11-30

Brief
: The author saw display-panel-series-defconfig's kernel console on the glass at full panel size (135x120 = 1080x1920): 'here is what was on the screen'

Question
: Does the glass show what the defconfig display image's dmesg says, in keeper run 12 (walleye-display-defconfig-image-run's second run, PR 1619, run folder ~/lab-material/walleye/display-smmu-on-20261130-195140; the photo is from 19:54, the run started 19:51:40 and landed 19:58)?

Found
: The author's photo (~/lab-material/walleye/witness/2026-11-30-display-defconfig-console.jpg, his, mode 600, kept out of git), read by the coordinator: kernel 7.3.0-00013-g2fec0ce5d135 (tag int/walleye/ufs-off-panel-series/v7.3/4's commit, so this image); walleye-display insmods ending with panel-samsung-s6e3fa5.ko; 'msm_dpu c901000.display-controller: bound c994000.dsi'; 'dpu hardware revision:0x30000000'; 'Initialized msm 1.13.0'; 'no GPU device was found'; 'Console: switching to colour frame buffer device 135x120' (8x16 font: 1080x1920, the full panel); 'fb0: msmdrmfb'; 'walleye-banner: step 11: display modules: done'; at 16.6 s four gcc-msm8998 sync_state() pending lines (soc@0:bt_wcn3990, c16f000.serial, soc@0:mmc..., c179000.i2c); 'random: crng init done' at 28.7 s. His words, relayed by the Top: 'here is what was on the screen'. This is the glass the keeper's runs 9-11 left 'not judged'. Not shown: crtc_active read by the procedure, colour or touch.

About
: walleye-display-s6e3fa5


<a id="walleye-alpine-root-from-the-shared-distribution-and-parts"></a>
### walleye-alpine-root-from-the-shared-distribution-and-parts

Date
: 2026-11-30

Brief
: walleye's Alpine root packs with osfact 0.16.0 from lab-tools' one distribution file plus this lab's parts, twice equal; messagebus and /sbin/init come from the packages' own scripts

Question
: Does walleye's test root pack from the shared Alpine distribution and parts, with no hand script glue?

Found
: tests/host/osfact-alpine-profile.sh (written first, failed while rootfs/osfact-alpine.toml existed) passes on the lab host with osfact 0.16.0: parts core, modem, lab/usb-access plus commons qcom/modem-userland; built twice equal, two packs equal (root.tar.gz 4b4c594e); 11 services linked with init scripts, messagebus in etc/passwd. The other three osfact host tests (switch-root-plan, services-read, install-from-android) pass on the same packing. NOT KNOWN YET: that dbus and modemmanager start on the phone (a keeper run). Found: osfact 0.16.0 refuses lab-tools' own parts/README.md as a commons part, so the tests copy parts/ without it.

About
: walleye-bootimage


<a id="walleye-osfact-0-16-root-login-witnessed"></a>
### walleye-osfact-0-16-root-login-witnessed

Date
: 2026-11-30

Brief
: The author saw the osfact 0.16 root's OpenRC boot to 'localhost login:' with a blinking cursor on the glass; dbus failed on an empty /etc/machine-id, so polkit and ModemManager did not start

Question
: What does the glass show during walleye-root-messagebus-user's keeper run (2026-11-30 ~22:27), on the root packed by osfact 0.16.0 (#1627)?

Found
: The author's photo (~/lab-material/walleye/witness/2026-11-30-osfact-0.16-openrc-login.jpg, his, mode 600, kept out of git), read by the coordinator; his words, relayed by the Top: 'nice, login blinking cursor is present'. Kernel 7.3.0-00011-gb24d9bc68235-dirty (the osfact-display-nfc image's, device.toml). The display modules load and the console goes full-panel (135x120); walleye-switch-root asks PID 1 to hand over to /mnt/sbin/init; 'OpenRC 0.63.2 is starting up'; clock skew warnings (no RTC time; deptree mtime set to Jan 1 2026); eudev 3.2.14; the four gcc-msm8998 sync_state() pending lines (item walleye-gcc-sync-state-pending-consumers); networking lo and usb0 ('ip: RTNETLINK answers: File exists'); /run/dbus created, then 'UUID file /etc/machine-id should contain a hex string of length 32, not length 0' -> 'ERROR: dbus failed to start' -> polkit and modemmanager not started as dbus would not start; dnsmasq, tqftpserv and RMTFS start; ssh-keygen makes host keys; sshd starts; 'Welcome to Alpine Linux 3.24', 'localhost login:' on tty1. So the messagebus user is no longer the stop: the empty machine-id is. Cause (the Top): osfact's reproducibility step empties /etc/machine-id; empty is systemd's first-boot marker, but dbus-uuidgen --ensure on OpenRC creates only a missing file and refuses an empty one - the distribution must leave it absent for OpenRC. Filed for lab-tools: osfact-machine-id-absent-for-openrc.

About
: walleye-bootimage


<a id="walleye-messagebus-run-reads-empty-machine-id"></a>
### walleye-messagebus-run-reads-empty-machine-id

Date
: 2026-11-30

Brief
: messagebus user now in the root; dbus still stopped: the packed /etc/machine-id is an empty file and dbus-uuidgen refuses it; tqftpserv/rmtfs start by hand

Question
: does the root packed with osfact 0.16.0 start dbus and modemmanager (item walleye-root-messagebus-user)

Found
: Two RAM boots + switch_root, way back each time (adb, slot b). id messagebus answers, /run/dbus root:messagebus, yet dbus stopped: 'UUID file /etc/machine-id should contain a hex string of length 32, not length 0' (empty file from the pack). polkit/modemmanager refuse because dbus will not start. tqftpserv failed at boot but rc-service start ok by hand (supervise-daemon: /var/run/supervise-*.pid missing); rmtfs stopped at boot (started in the 0.9.0 run), ok by hand. udev*, dnsmasq, sshd, networking started. Item not done: the proof wants dbus and modemmanager started. Fix belongs to osfact pack (machine-id absent or a real id), not a hand edit.

About
: walleye-bootimage

Material
: research/osfact/2026-11-30-messagebus-run/


<a id="walleye-machine-id-absent-run-dbus-modemmanager-start"></a>
### walleye-machine-id-absent-run-dbus-modemmanager-start

Date
: 2026-11-30

Brief
: osfact 0.17.0 root (machine-id absent): dbus, polkit, modemmanager and rmtfs start at boot from RAM; tqftpserv still fails

Question
: With /etc/machine-id absent (lab-tools #617), do dbus and modemmanager start on the walleye root?

Found
: Yes: rc-status at 78 s shows dbus, rmtfs, modemmanager, polkit started; tqftpserv failed. Nothing flashed; way back to Android b worked (adb device).

About
: walleye-bootimage

Material
: research/osfact/2026-11-30-machine-id-absent-run/


<a id="walleye-nfc-defconfig-image-built"></a>
### walleye-nfc-defconfig-image-built

Date
: 2026-12-01

Brief
: NFC image from tag ufs-off-nfc/1 (the board's NFC node as a topic, no part fragment): built, swapped twice equal 673a4ca3, host checks pass; never booted

Question
: What does the NFC part still need from build/ fragments and dt/ once the kernel and the node come from a tag?

Found
: Nothing in the kernel: arm64 defconfig already has the NFC drivers as modules, so one OURS commit on topic/walleye-nfc (the PN553 node on the board topic) is the whole change; tag int/walleye/ufs-off-nfc/v7.3/1, kernel from defconfig + walleye.config alone, five modules in the ramdisk, mdss_dsi0 laid on a stub; image nfc-defconfig equals its recipe; dtbs_check not run (no dtschema); not booted: not known yet

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-12-01-nfc-defconfig-image/


<a id="walleye-nfc-defconfig-image-run-insmod-fails"></a>
### walleye-nfc-defconfig-image-run-insmod-fails

Date
: 2026-12-01

Brief
: nfc-defconfig image booted once from RAM: up, gadget and shell answer, but all five NFC insmods fail silently; nfc-present FAILS, no nfc family

Question
: Does the nfc-defconfig image (tag ufs-off-nfc/1) bring up nxp-nci on 0-0028 and pass nfc-present?

Found
: Booted once from RAM (nothing flashed), way back to Android slot b worked. walleye-init's insmod of rfkill, nfc, nci, nxp-nci, nxp-nci_i2c each failed with no kernel message at all (init prints only 'failed', not the errno). The five .ko are in the ramdisk, vermagic equals the kernel's (7.3.0-00012-g551243abf00a SMP preempt mod_unload aarch64), modules.list paths exist. So nfc-present fails (nfc0 from nxp-nci), walleye-nfc-up: no family nfc, pins unmoved, 0x28 and the clock not known yet. Cause of the insmod failure NOT KNOWN YET: errno unseen; candidates: rfkill already built in (EEXIST) with nfc family still absent, or init_module refusal. Next: init should print insmod's errno, rerun.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-12-01-nfc-defconfig-run/


<a id="walleye-nfc-ramdisk-spec-folder-order"></a>
### walleye-nfc-ramdisk-spec-folder-order

Date
: 2026-12-01

Brief
: Run 1's five silent insmod failures: the ramdisk spec made /lib/modules after its children, the kernel skips such entries, so no .ko existed (ENOENT); fixed, image e2d2ec2b

Question
: Why did all five insmods fail with no kernel line, even rfkill.ko with no dependencies (research walleye-nfc-defconfig-image-run-insmod-fails)?

Found
: On the host, from the built image 673a4ca3: xz -dc ramdisk | cpio -t lists lib/modules/7.3.0-00012-g551243abf00a and every .ko BEFORE lib/modules. The kernel unpacks entry by entry with a plain mkdir (init/initramfs.c do_name), never parents, so those entries are skipped: no file at the path /modules.list names, insmod gets ENOENT, busybox prints it to the console only. lpoco bringup initramfs build packs a spec in its written order and does not check it. Fix: dir /lib/modules before its children; ramdisk 6506c0a4, image e2d2ec2b; the old spec through the same command gives 89644aee again and the swap with the old ramdisk 673a4ca3 again (method proved); ensure --seed and --rebuild equal. Host check procedures/steps ramdisk_spec fails on the old spec, passes on every lab ramdisk spec. NOT KNOWN YET: that the modules load now (one keeper run). For lab-tools: initramfs build should refuse an entry before its folder; the generated init could say insmod's error into /dev/kmsg.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-12-01-nfc-defconfig-image/


<a id="walleye-nfc-defconfig-image-run-nfc0-opens"></a>
### walleye-nfc-defconfig-image-run-nfc0-opens

Date
: 2026-12-01

Brief
: nfc-defconfig image e2d2ec2b booted once from RAM: five modules load, nfc-present passes, nfc0 opens and the chip answers NCI init (DEV_UP acked); poll finds no target

Question
: Does the nfc-defconfig image with the fixed ramdisk load the NFC modules and bring up nfc0?

Found
: Run 2 (keeper run 16, 2026-12-01): modules load (NFC core 0.1, PF_NFC registered), nfc-present passes (nfc0 from nxp-nci), nfc0 opened: DEV_UP acked after CORE_RESET and CORE_INIT, gpio116 (VEN) moved high with the open; 10 s poll: no target (no tag held, the known case). Kernel dmesg never names nxp-nci. Way back to Android slot b. Nothing flashed.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-12-01-nfc-defconfig-run-2/

Supersedes
: walleye-nfc-defconfig-image-run-insmod-fails


<a id="walleye-nfc-neard-run-plan"></a>
### walleye-nfc-neard-run-plan

Date
: 2026-12-01

Brief
: The neard run is osfact's one command: device.toml's ssh check reads nfc0, rc-service neard status and a bounded nfctool poll; plan packs and dry-runs on 0.18.1, no phone run

Question
: Can the osfact switch_root run, as one command, boot the image from RAM, read neard and poll nfc0, and return to Android?

Found
: As a plan, yes: osfact 0.18.1 packs a root holding neard, nfctool and the neard link; its dry run prints fastboot boot, the push, switch_root, the ssh check (services read, then nfc-present, rc-service neard status, nfctool -l, timeout 15 nfctool -d nfc0 -p, ending in true) and the way back. nfctool -p blocks until a target is found (neard tools/nfctool/main.c), so it is bounded; with no tag the known answer is no target. tests/host/osfact-neard-run.sh failed first, then passes. That neard starts on the phone is NOT KNOWN YET.

About
: nfc

Material
: research/osfact/2026-12-01-neard-run-plan/


<a id="walleye-display-late-probe-poll-host-proof"></a>
### walleye-display-late-probe-poll-host-proof

Date
: 2026-12-01

Brief
: display-late-probe poll fix (#532) is on main and its host selftest passes (poll after late rc, bounded on no rc, rc 1 fails); no real L6 run prepared, so none made

Question
: Is the stripes-rc poll fix proven, and can the real L6 run be done now?

Found
: tests/host/display-late-probe-selftest.sh passes on origin/main (all checks ok, 2026-12-01). The real L6 run needs an L6 image and a prepared one-command procedure; none is queued, and the coordinator ranked it for an idle slot after the display procedure. Item left open, phone untouched on Android slot b.

About
: walleye-display-s6e3fa5


<a id="walleye-nfc-by-neard-run"></a>
### walleye-nfc-by-neard-run

Date
: 2026-12-01

Brief
: neard run on the osfact root (run 18): nfc0 present, neard started, nfctool lists nfc0 and its poll ran and ended exit 0 with no tag; phone back on Android

Question
: Does neard start on the booted Alpine root, and does nfctool poll nfc0 there?

Found
: osfact 0.18.1 install now, one run, 118 s: fastboot boot from RAM, root pushed and switch_rooted, sshd answered. nfc0 at /sys/class/nfc/nfc0 -> 0-0028 (present). rc-status: neard started (/usr/libexec/nfc/neard -n running). nfctool -l: nfc0 Powered No, protocols Felica MIFARE Jewel ISO-DEP NFC-DEP ISO-15693. nfctool poll printed 'Start polling on nfc0 as initiator' and poll-exit 0, no target (no tag in the lab). Whether exit 0 came from the poll's own end or from timeout's SIGTERM (nfctool_quit): NOT KNOWN YET. Same run: tqftpserv failed again at boot (known item). Way back by sysrq b: adb get-state answered at 118 s, slot b, nothing flashed. BUILT was walleye-build/osfact-display-nfc/parts (display-nfc kernel), not the tag image: nfc0 present there too.

About
: nfc

Material
: research/osfact/2026-12-01-neard-run/


<a id="walleye-touch-topic-built"></a>
### walleye-touch-topic-built

Date
: 2026-12-01

Brief
: The touch part as a topic: topic/walleye-touch (2 commits on the board topic), list ufs-off-touch, tag int/walleye/ufs-off-touch/v7.3/1 assembled; the image waits on how the QUP node is renamed

Question
: What does the touch part need from build/ and dt/ once the kernel and the node come from a tag?

Found
: Kernel: the board topic has no touch rails, so topic/walleye-touch @654b75d1c114 carries two commits - the dts (l6 and l28 rails, ts_int/ts_reset pin states, a fixed regulator on pmi8998 gpio 2 as vdd, the RMI4 node at 0x20 on blsp1_i2c5; every value is dt/msm8998-google-walleye.dts's, which is the OnePlus 5's) and defconfig (RMI4_CORE=m, RMI4_I2C=m, RMI4_F12=y: defconfig had none of them, unlike NFC). The dtb builds (make qcom/msm8998-google-walleye.dtb, only the DSI warnings the board already has); dtbs_check not run (no dtschema): not known yet. Pushed and read back with git ls-remote. Upstream item walleye-touch landed in docs (#1125); list ufs-off-touch in kernel/topics.toml; assemble made the tag, merged for all three topics. The image is NOT built: the NFC wrapper deletes the mainline QUP node blsp1_i2c5 so the phone's dtbo overlay cannot overwrite it by name (decision 2026-11-19-walleye-overlay-collisions-as-a-class), but touch sits ON that node, so a /delete-node/ in the wrapper takes the touchscreen child with it, and dtc cannot rename a node. The old dt/ file renamed the node to qup@c179000 and put the child there in the same file. Candidates, none tried: a dtb text pass (dtc -I dtb -O dts, rename i2c@c179000 to qup@c179000 in node path and __symbols__, dtc back) as a step of tools/walleye-dtb-crossover or of the wrapper build, proved equal but for the name by dtc diff; the rename in the topic itself (upstream would refuse a node name that is not the binding's). Also needed: ramdisk with rmi_core and rmi_i2c in modules.list (order from modprobe --show-depends rmi_i2c), the touch-events procedure taking an image key. Not known yet: that it boots or reports events (a person's touch).

About
: walleye-bootimage


<a id="walleye-touch-image-built"></a>
### walleye-touch-image-built

Date
: 2026-12-01

Brief
: Touch image from tag ufs-off-touch/1 built: QUP node renamed qup@c179000 with the touchscreen on it, RMI4 modules in the ramdisk; host checks pass; never booted

Question
: Can the touch part's image be made from the tag alone, with the QUP controller renamed so the overlay cannot overwrite it?

Found
: Yes on the host: a dtb text pass (tools/walleye-dtb-rename: decompile with labels, rename the node header and the symbol paths, compile again) names the controller qup@c179000 with touchscreen@20 on it; the kernel is defconfig + walleye.config without its RMI4 =y lines (RMI4_CORE=m, RMI4_I2C=m); the ramdisk is the nfc image's files with rmi_core and rmi_i2c; image touch-defconfig de62d24f equals its recipe (ensure --seed, --rebuild); overlay-targets (30 images), dtbo-overlay-merges, overlay-collisions, overlay-clock-gcc, adreno-smmu-disabled, ufs-off-image and i2c-qup-after-merge pass. NOT KNOWN YET: that it boots or reports touch events; dtbs_check not run.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-12-02-touch-image/


<a id="walleye-modem-topic-built"></a>
### walleye-modem-topic-built

Date
: 2026-12-01

Brief
: The modem part as a topic: topic/walleye-modem, list ufs-off-modem-part, tag assembled; its dtb passes the mss and ipa checks; the image is not built

Question
: Can the modem part's nodes (remoteproc_mss, the IPA net port) live in topic/walleye-modem instead of dt/msm8998-google-walleye-modem.dts, and does the dtb of the assembled tag still pass the modem checks?

Found
: topic/walleye-modem (c272ef99a4ff, pushed to the fork and read back by ls-remote) adds to the board file the remoteproc_mss firmware names, the smp2p-mpss ipa entries and the ipa node, byte for byte the wrapper's nodes. The dtb of the topic's own tree and the dtb of tag int/walleye/ufs-off-modem-part/v7.3/1 (board + watchdog + modem, defconfig, DTC_FLAGS=-@) both pass tests/host/dtb-modem-mss.sh and tests/host/dtb-modem-ipa.sh. No defconfig commit: arm64 defconfig has QCOM_Q6V5_MSS=m and QCOM_IPA=m. NOT KNOWN YET: the image from the tag - the wrapper image builds these =y from build/walleye-modem.config because its ramdisk carries no modules, so the image must carry q6v5_mss, ipa and their dependencies as modules in the right order (as the touch and NFC images carry theirs) before dt/msm8998-google-walleye-modem.dts and the fragment can retire; dtbs_check not run (no dtschema on the lab machine), and it will name the ipa node's missing interconnects (item walleye-msm8998-interconnect-provider).

About
: walleye-bootimage


<a id="walleye-modem-image-built"></a>
### walleye-modem-image-built

Date
: 2026-12-01

Brief
: The modem image from tag ufs-off-modem-part/1: the three modem drivers as modules in the ramdisk, no dt/ file, no part fragment; host checks pass, never booted

Question
: Can the modem image be built from the tag int/walleye/ufs-off-modem-part/v7.3/1 with the modem drivers as modules (no build/walleye-modem.config, no dt/msm8998-google-walleye-modem.dts), and pass the same checks the =y image passes?

Found
: Image modem-defconfig 02508b7c (32 MiB, slpi's header and AVB footer, swapped twice equal; a full rerun of the script gives the same sha): kernel arm64 defconfig + build/walleye.config only (QCOM_Q6V5_MSS, QCOM_IPA, QCOM_RMTFS_MEM =m, Image.gz 2627fb91, 7.3.0-00012-gcfab9228e249); dtb 38b60632 = the tag's board file under the NFC image's wrapper, 126 stubs, clock_gcc real, DSI stub; ramdisk 9964aae5 = the old modem ramdisk plus rmtfs_mem, qcom_q6v5_mss, ipa (the order modprobe gives; each has empty depends: the rest is built in), depmod files, /modules.list, and the init's modules-load block before the gadget (build/modem-init.sh third argument, build/initramfs-modem/modules-load). build-modem-image.sh: 25 checks ok (UFS-off gate, dtb-modem-mss, dtb-modem-ipa, modem-ramdisk with MODULES=1, overlay-collisions, dtbo-overlay-merges, overlay-clock-gcc, adreno-smmu-disabled, dtb-overlay-targets-stubbed 64 of 64); lpoco bringup image check 12 ok. The touch checks (touch-gpio-single-claimant, i2c-qup-after-merge, touch-power-after-merge) fail on it as they should - the tag has no touch node - so the script takes its dtb test list from DTB_TESTS (the default is the old one). The test tests/host/modem-ramdisk.sh with MODULES=1 failed on the old ramdisk first, then passed on the new. NOT KNOWN YET: that it boots, that the modules load before the gadget and the modem starts as modules, that ipa binds; the dependency-order check has nothing to order on this list (no module needs another; its awk was run on a two-module stand-in); no image ensure --rebuild (no recipe: the ramdisk holds the phone's modem storage, as for image modem); dtbs_check not run. One keeper run of modem-boot-on-the-pixel-2 with image = modem-defconfig.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-12-01-modem-image/


<a id="walleye-touch-image-run-author-touched-witness"></a>
### walleye-touch-image-run-author-touched-witness

Date
: 2026-12-01

Brief
: touch-defconfig run 19: the author says he swiped and tapped the glass (witness: TOUCHED); the reader's own count was not taken, so the item is not proven

Question
: Did the touch-defconfig image's reader see the author's swipe and taps?

Found
: Run 19 (two tries, 2026-12-01 13:24 and 13:29) booted touch-defconfig from RAM; the touch controller was listed and EVENTS-READY shown. The run's ask went unanswered, so it stopped before 'a touch made events' counted the reader's files and went the way back. The author later said, in the Top's chat: 'TOUCHED' - he swiped and tapped during the run (relayed by the Top). That is his witness, not the reader's count: events counted not known yet. A re-run answered in time, or reading the saved reader files if kept, settles it.

About
: walleye-bootimage


<a id="walleye-touch-run-19-no-f12"></a>
### walleye-touch-run-19-no-f12

Date
: 2026-12-01

Brief
: Run 19, witnessed (author: TOUCHED): zero events because touch-defconfig lacks CONFIG_RMI4_F12 - the device registered with EV=1 only, no F12 in dmesg

Question
: Why did touch-defconfig (de62d24f) give no events though the controller was listed and the author touched?

Found
: The reader's saved files (~/lab-material/walleye/touch-20261201-132400 and -132918): events.txt is 0 bytes in both windows, last written when the reader opened (13:24:40, 13:29:56), so nothing reached the host while the author swiped and tapped (his word 'TOUCHED' via the Top; the keeper's research walleye-touch-image-run-author-touched-witness). The reader's end state was not recorded. input-devices.txt: 'Synaptics S3708AR' input2/event2 with EV=1 and PROP=0 - no ABS axes, not a touchscreen. dmesg: rmi4_i2c 0-0020 registers, rmi4_f01 finds S3708AR fw 2520908, input2 created; no F12 (or F11) line. The tag's .config (int/walleye/ufs-off-touch/v7.3/1): CONFIG_RMI4_CORE=m, CONFIG_RMI4_I2C=m, '# CONFIG_RMI4_F12 is not set'. The old build/walleye.config line 41 had CONFIG_RMI4_F12=y (its comment: function 12 is the 2D touch), and build/build-kernel.sh checks RMI4_F12. So topic/walleye-touch's defconfig commit carried two of the three RMI4 lines: the 2D function is not built, and the device can report no touch. The node rename and the probe are proven good by this run.

About
: walleye-bootimage


<a id="walleye-touch-f12-image-built"></a>
### walleye-touch-f12-image-built

Date
: 2026-12-01

Brief
: Touch image from tag ufs-off-touch/2 (topic rewritten with CONFIG_RMI4_F12=y) built: kernel config reads F12=y, image equals its recipe; never booted

Question
: Does the rewritten touch topic give an image whose config builds RMI4 F12, equal to its recipe?

Found
: Yes on the host: topic/walleye-touch's defconfig commit now also sets RMI4_F12=y (range-diff: one line), tag /2 assembled and published, kernel built (.config RMI4_CORE=m, RMI4_I2C=m, RMI4_F12=y), ramdisk 310fe205 with the rebuilt modules, image touch-defconfig 4176b4eb equal to its recipe (ensure --seed --rebuild). tests/host/kernel-touch-f12.sh failed first on /1's config and passes. NOT KNOWN YET: that it boots or reports touch events.

Sources
: walleye-touch-run-19-no-f12

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-12-02-touch-f12/


<a id="walleye-touch-composed-image-built"></a>
### walleye-touch-composed-image-built

Date
: 2026-12-01

Brief
: Composed touch image from tag ufs-off-display-touch/1: panel and touch in one kernel, osfact root with getty on tty1; two packs equal; never booted

Question
: Can the touch part join the proven display part in one kernel and one osfact root, built on the lab, equal to its pack?

Found
: Yes on the host: list ufs-off-display-touch (board, watchdog, panel series, MDSS reset, identity, touch with F12) merged clean into tag /1 (7.3.0-00023-g8a39de51296d); config reads DRM_MSM, the panel, RMI4_CORE/I2C =m and F12=y; dtb has the panel and touchscreen@20 on qup@c179000 with no i2c@c179000; ramdisk d8215b0a holds the 15 display and 2 RMI4 modules in /display-modules.list (every depmod dependency inside); osfact 0.18.1 pack gives boot.img ca7ad568, rootfs.img 846a49d8, root.tar.gz 94ee8ff3, a second pack equal on all three. tests/host/touch-composed-image.sh failed first (no image declared), passes, and fails on a copy with F12 off and on a copy with a panel-less dtb. NOT KNOWN YET: that it boots, that the panel lights with the RMI4 modules loaded after it, that touch reports events, that tty1's getty reaches the glass on this kernel.

Sources
: walleye-touch-run-19-no-f12

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-12-02-touch-composed/


<a id="walleye-touch-composed-boot-unattended-run"></a>
### walleye-touch-composed-boot-unattended-run

Date
: 2026-12-01

Brief
: touch-composed booted once from RAM (run 20): boot, touch listed, F12 events, asks shown on the glass; guided steps not judged (author touched at random); way back to Android

Question
: Does the composed image (panel + touch, osfact root) boot, list the touch controller, show EVENTS-READY, show the asks on the screen, and come back, with nobody called?

Found
: Run 20, image ca7ad568 (tag ufs-off-display-touch/1): battery, declared image, UFS-off, boot, phone and shell answer, dmesg saved, touch controller listed, window 120 s, EVENTS-READY passed. The asks showed on the glass: the author, 2026-12-01, to the Top Coordinator, verbatim: "i saw the test on the screen but could not read what it says in time and touched the screen randomly". So the panel lit and tty1 showed the asks (he saw them), and every touch the reader counted, with coordinates (24,35), (1041,26), (283,373)->(530,890) and one more on a 1080x1920 glass, was his random touching: F12 axes proven, but NO guided step is passed or failed by it (the run's own 1 pass and 4 fails are not results). The asks were too fast and too small to read: main's #1700 (large font, his pace) answers that; walleye-touch-composed-guided-run is still to do. Not measured: the 180 s self-restart (way back ran first). Phone back on Android slot b by adb, nothing flashed. Stops read first: touch-composed missing from [kernels] test (added), images-touch-composed had no SHA256SUMS line (written from the file whose sha equals device.toml's ca7ad568).

About
: walleye-bootimage


<a id="walleye-console-font-in-alpine"></a>
### walleye-console-font-in-alpine

Date
: 2026-12-01

Brief
: Alpine's kbd holds usr/sbin/setfont and font-terminus holds ter-v32n.psf.gz (Terminus 16x32); our busybox and the host have no setfont or terminus

Question
: Does the osfact Alpine root carry a large console font and the tool to set it, for the guided touch test on tty1?

Found
: Read from the Alpine edge aarch64 index and the two packages themselves (2026-12-01): kbd 2.10.0-r0 (main) lists usr/sbin/setfont; font-terminus 4.49.1-r4 (main) lists usr/share/consolefonts/ter-132n, ter-v32n and the bold psf.gz files (v32 is 16x32: about 67 columns by 60 rows on the 1080x1920 glass). Our static busybox-arm64 (walleye-build) lists no setfont or loadfont applet, and the lab host has no terminus. So the root needs a part naming kbd and font-terminus: parts/lab/console-font.toml, now in the pack's WITH list. NOT KNOWN YET: that setfont changes the font on the phone's tty1 (the framebuffer console on the DRM fbdev); the next keeper run reads it.

About
: walleye-bootimage


<a id="walleye-touch-guided-rehearsal-run-passes-font-unread"></a>
### walleye-touch-guided-rehearsal-run-passes-font-unread

Date
: 2026-12-01

Brief
: Run 21: touch-composed guided test ran 17/17 with nobody asked; 5 guide steps passed on 351 EV_ABS events; the font was not read; the start step did not time out

Question
: Does setfont take on tty1 and does the guided test time out unattended (item walleye-touch-guided-rehearsal-unattended)?

Found
: bin/attended run touch-guided-on-the-pixel-2 (WALLEYE_BOOT_IMAGE=touch-composed, notify pinned to nowhere, --answer-limit 300). Run A stopped at ask 11 because my answer text was not a plain ok (keeper error); way back worked. Run B, plain ok written by the keeper: EVENTS-READY, all 5 guide steps pass, 436 reader lines, 351 EV_ABS events, way back to Android. Contrary to the item's expectation (start times out with nobody touching) the steps passed: someone may have touched the glass, or the reader counts noise as touches - not known yet. The run's log does not show setfont's exit or the fbcon font, so the 16x32 clause is not known yet; the ask on tty1 was not seen by eye. Needs a read of the font from the phone (setfont -v or /sys/class/graphics/fbcon) added to the procedure, and a check that untouched glass gives no pass.

About
: walleye-bootimage


<a id="walleye-touch-guided-rehearsal-author-witness"></a>
### walleye-touch-guided-rehearsal-author-witness

Date
: 2026-12-01

Brief
: Run 21 witnessed by the author after the fact: he touched the marks; flow works, the text is still too small; the glass said all passed

Question
: Who touched during run 21, and how did the guided test read to him?

Found
: The author, 2026-12-01, via the Top coordinator, verbatim: 'beautiful test, like a calibration where you tap on marks ! though the font was still super small. beautiful test anyway' and 'currently it says all passed and nothing is going on'. So the 5 guide steps' passes (351 EV_ABS events, 436 reader lines) are from his touches on the marks - his witness of the guided steps, with the screen's own verdict and the event capture. The marks and flow work for him; the console font was still too small to read, so the 16x32 setfont clause is NOT met (not known why: setfont not read by the run). Supersedes the 'nobody touched' doubt in walleye-touch-guided-rehearsal-run-passes-font-unread.

About
: walleye-bootimage

Supersedes
: walleye-touch-guided-rehearsal-run-passes-font-unread


<a id="walleye-touch-guided-run-21-proven"></a>
### walleye-touch-guided-run-21-proven

Date
: 2026-12-01

Brief
: Run 21: the author did the guided test on touch-composed - five asks passed on his touches in the asked corners and a left-to-right swipe; touch is proven on the composed base

Question
: Is walleye-touch-composed-guided-run proven by run 21, though it was queued as an unattended rehearsal?

Found
: Run 21 (keeper, PRs 1714/1716), touch-composed ca7ad568 with the font root, 17/17 steps from RAM, way back to Android slot b, nothing flashed. guided.txt: pass on TOP LEFT, TOP RIGHT, BOTTOM LEFT, BOTTOM RIGHT, and the LEFT-to-RIGHT swipe. events.txt (~/lab-material/walleye/touch-guided-20261201-195317, 436 EV lines), decoded by tracking id: a start touch at (482,998); then (3,78) and (39,110) top left; (1066,19) top right; (0,1897) bottom left; (1068,1919) bottom right; a swipe from (0,145) to (1077,216); later stray touches mid-screen after the test. The order and places follow the asks, so these are a person's touches, not noise. The author's words, 2026-12-01 (relayed by the Top): "currently it says all passed and nothing is going on" - he tapped every mark and the screen said all passed; and, seeing it: "beautiful test, like a calibration where you tap on marks ! though the font was still super small. beautiful test anyway". So the guided run's proof is met on this run; he is not called back for the same test. Not proven: that setfont/16x32 applied (the run does not read it) - superseded by walleye-touch-guided-words-drawn-large, which draws the words on the framebuffer. The capture's swipe is the first real left-to-right swipe: keep events.txt as the test's fixture.

About
: walleye-bootimage


<a id="walleye-modem-defconfig-image-run-ipa-bound-modem-crashes-at-40s"></a>
### walleye-modem-defconfig-image-run-ipa-bound-modem-crashes-at-40s

Date
: 2026-12-01

Brief
: modem-defconfig image run (run 22): modules load, ipa binds, remoteproc_mss runs at 23 s, then DOG_HB crashes it at 40 s and 62 s; way back equal

Question
: Does the modem-defconfig image (tag ufs-off-modem-part/1, modules in the ramdisk) boot the modem and bind ipa?

Found
: Booted once from RAM (image 02508b7c, UFS off, nothing flashed; 26 of 26 steps passed, rehearsal 15 of 15 first). No insmod failed line; ipa probe -2 at 4.2 s (ipa_fws.mdt not yet pushed), bound at 19.8 s after the firmware push; MBA booted, modem running at 23 s; fatal error dog_hb.c:266 DOG_HB starvation at 39.8 s and again at 61.9 s (the same DOG_HB crash as run 7 of 2026-11-27), each restart ends running; qrtr-lookup lists 41 services; mmcli: no modems, QMI no card found/timed out; tqftpserv could not open mcfg.tmp and ota_firewall/ruleset. Card, boot chain and slot flags equal after; Android back in 31 s. lpoco lab watch was not run over it, so its ntfy count is not known yet. Kept in ~/lab-material/walleye/modem-boot-20261201-205923 (private: holds the modem ids).

About
: walleye-bootimage


<a id="walleye-modem-run-22-last-words"></a>
### walleye-modem-run-22-last-words

Date
: 2026-12-01

Brief
: Run 22's modem DOG_HB at 40 s: no pd-mapper ran, rmtfs refused modem_fsg_oem_1/2; the modem's task starves ~17 s after it is up, again after recovery

Question
: What did the modem ask for before its DOG_HB crash in run 22, and what answered?

Found
: From ~/lab-material/walleye/modem-boot-20261201-205923 (run 22, PRs 1722/1723). dmesg: remoteproc powers up at 21.89 s, MBA then mpss, 'now up' at 23.07 s; at 39.78 s 'fatal error received: dog_hb.c:266:[dog_hb]:DOG_HB detects starvation of task 0xba8c5970'; recovery, up again at 41.16 s, the same fault at 61.88 s (task 0x9cb8d00). ipa first failed -2 at 4.2 s (firmware not yet pushed), bound at 19.8 s. modem-up says 'qrtr-ns, tqftpserv and rmtfs run' - no pd-mapper anywhere (no log, not started), though modemr.jsn (pd-mapper's json) is in the firmware folder. qrtr-ns: 'nameserver already running, going dormant' (the kernel's ns). rmtfs: opens /boot/modem_fs1, modem_fs2, modem_fsg, modem_fsc; REJECTS '/boot/modem_fsg_oem_1' and '/boot/modem_fsg_oem_2' (unknown partition) - Google's OEM fsg copies; it reads and writes 4 KiB to fs1 (the storage the image's ramdisk holds, per the modem image's build - not the phone's partition: to confirm). qrtr lookup lists 37-41 services; ModemManager finds QMI on qrtr0 but 'Couldn't get primary port'. Candidates, none proven: (1) pd-mapper absent - the modem's servreg/PDR lookups wait (docs step pd-mapper-before-remoteproc open); (2) the fsg_oem partitions unanswered; (3) tqftpserv's answers (its log not read here; it failed at boot in run 14). The Top's pointer (2026-12-01): on msm8998 a modem up then killed by its watchdog ~20 s later is commonly a modem that asked for its files and got no answer.

About
: modem-calls


<a id="walleye-ufs-image-built"></a>
### walleye-ufs-image-built

Date
: 2026-12-01

Brief
: The UFS image from tag ufs-on-board/1 built with no part fragment and no dt/ file; ufs-off-image refuses it, ufs-match-android passes, rebuild equal

Question
: Can the UFS part's image be built from the topic's tag alone, and does it meet its proof?

Found
: Kernel (defconfig + walleye.config), dtb (wrapper, 126 stubs, real gcc, DSI stub) and the ufs-match ramdisk swapped into the nfc-defconfig control: 7b401522, twice equal, image check 12 ok, ensure --rebuild equal. tests/host/ufs-off-image.sh refuses it (UFS on) by design; ufs-match-android.sh all ok on tree and dtb. Never booted: not known yet.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-12-02-ufs-image/


<a id="walleye-proven-1-image-built"></a>
### walleye-proven-1-image-built

Date
: 2026-12-01

Brief
: proven/1 built: tag int/walleye/proven/v7.3/1, release 7.3.0-proven-1-00023-g20c66a9f6063, boot.img 77976778, root equal to touch-composed's; never booted

Question
: Can walleye's proven list be built into one kernel and osfact image, with a release that names it?

Found
: The tag equals the composed touch tree. LOCALVERSION -proven-1 puts the mark before the commit (setlocalversion), so the release carries it but does not end in it; every make in the tree must export it or modules_install renames the module folder. Packed twice equal; tests/host/proven-1-image.sh passes. Not booted.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-12-02-proven-1/


<a id="walleye-proven-1-image-run-boots-clean"></a>
### walleye-proven-1-image-run-boots-clean

Date
: 2026-12-02

Brief
: proven/1 booted once from RAM (run 23): release 7.3.0-proven-1, drm msm initialized, Synaptics S3708AR bound, 0 oops; way back equal

Question
: Does proven/1 boot on the phone with display and touch up?

Found
: boot-image procedure, 10 of 10 steps passed. Release 7.3.0-proven-1-00023-g20c66a9f6063 (the -proven-N the check wants), up 9 s, oops/panic/BUG 0, [drm] Initialized msm, rmi4 F01 found Synaptics S3708AR and its input registered, charger Full. The shell checks kernel-from-proven-list, display-boot-clean and the touch check were NOT run on the phone (this procedure reads dmesg only): not known yet, so walleye-proven-list stays open. Phone back on Android slot b by adb, nothing flashed.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-12-02-proven-1-run/


<a id="walleye-proven-1-run-author-saw-console-then-reboot"></a>
### walleye-proven-1-run-author-saw-console-then-reboot

Date
: 2026-12-02

Brief
: Run 23 witness: the author saw console text on the panel, the phone then rebooted; the reboot is the procedure's way back at ~10 s, no crash in the logs

Question
: The author watched the proven/1 RAM boot: what did he see, and why did it reboot?

Found
: Author's words (2026-12-02, via the Top Coordinator): 'i've seen screen and seen some output on it, could not take a picture in time it rebooted'. Logs: dmesg ends at 6.4 s (fb0 msmdrmfb frame buffer up, console switched to 135x120), read.txt taken at uptime 9.40 s, 0 oops/panic/BUG; the boot-image procedure then runs its way back (reboot, fastboot reboot) at once, so the glass showed text for about 10 s. No crash seen. Pstore (/sys/fs/pstore) is empty on Android afterwards (Android's own boot consumed it) and the serial capture holds only the shell's dmesg, so a kernel-side reboot cause is not measured; none is indicated. A longer hold for a picture needs a procedure that stays up (the image's own window is 180 s).

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-12-02-proven-1-run/


<a id="walleye-proven-1-health-run-two-checks-pass"></a>
### walleye-proven-1-health-run-two-checks-pass

Date
: 2026-12-02

Brief
: proven/1 health run (run 24): kernel-from-proven-list and display-boot-clean pass on the phone; touch has no shell check; the root's own suite had no report by 150 s

Question
: Do the proven list's checks pass on the phone in one boot of proven/1?

Found
: bin/attended run proven-1-health-on-the-pixel-2, booted once from RAM, nothing flashed, way back to Android slot b. kernel-from-proven-list pass (release 7.3.0-proven-1-00023-g20c66a9f6063), display-boot-clean pass (0 smmu faults, 0 rcg, 0 dsi, 0 autorefresh). No touch health check exists (tests/host/touch-check.sh needs a person): not run, not passed. The root's own lpoco-health suite had no report at uptime 150 s (it waits 120 s after boot, then runs): not known yet. The first try (one 1.3 kB telnet line) was not answered in 30 s; the same checks as short commands (<=700 chars) answered, so line length is the likely cause, not proven (PR 1749, 1750).

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-12-02-proven-1-health-run/


<a id="walleye-touch-axes-no-f12-line-axes-are-the-sign"></a>
### walleye-touch-axes-no-f12-line-axes-are-the-sign

Date
: 2026-12-02

Brief
: run 21's dmesg has no rmi4 F12 line; the touch check reads the axes F12 makes (EV_ABS, ABS_MT_POSITION_X/Y) in the input list

Question
: What shows F12 bound on the Pixel 2's touchscreen, unattended, from text a phone printed?

Found
: Run 19 (no F12): input-devices EV=1, no ABS. Run 21 (F12): EV=b, ABS=6f3800001000003 (bits 53,54 = ABS_MT_POSITION_X/Y), 351 events. Neither dmesg has an F12 line (mainline prints none); so tests/health/base/touch-axes.sh judges the input list, selftest on both captures.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-12-02-touch-axes/


<a id="walleye-proven-1-health-run-three-checks-pass"></a>
### walleye-proven-1-health-run-three-checks-pass

Date
: 2026-12-02

Brief
: proven/1 health run 25: the three lab checks pass in one boot, verdict pass; the root has no rc-status or /var/lib/lpoco-health, its own suite not known yet

Question
: Do the three lab checks pass on proven/1 in one boot, and does the root's own suite report by 150 s?

Found
: Run 25 (ready was the go): kernel-from-proven-list, display-boot-clean, touch-axes pass (touch EV=b, EV_ABS and ABS_MT_POSITION_X/Y), verdict pass, way back equal, Android slot b, nothing flashed. root.txt at 150 s: rc-status not found, /var/lib/lpoco-health and lpoco-health-boot.log absent - the root is not OpenRC or the health service is not in it; whether it reports later is not known yet

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-12-02-proven-1-health-run-touch/


<a id="walleye-proven-1-health-shell-is-the-ramdisks-root-never-entered"></a>
### walleye-proven-1-health-shell-is-the-ramdisks-root-never-entered

Date
: 2026-12-02

Brief
: proven/1 health run: the procedure's shell is the ramdisk's telnet; the root (root.tar.gz) is never pushed or switch-rooted, so no OpenRC and no lpoco-health can exist there

Question
: Is the shell of the proven-1 health run the ramdisk's or the root's, and could the root's OpenRC have started the after-boot service?

Found
: Read from sources, not run: [images.proven-1] is a boot.img of kernel, dtb and ramdisk only; the root is rootfs.img/root.tar.gz, entered only by osfact's switch-root install plan ([install.root] pushes it to nc 9001 into a tmpfs, then walleye-handover asks PID 1 to switch_root, then ssh per [install.root_connection]). procedures/proven-1-health-on-the-pixel-2.rs and steps::phone_ready boot the image and read its telnet shell (172.16.43.1:23); nothing in proven_health.rs pushes root.tar.gz. So run 25's 'rc-status: not found' and the absent /var/lib/lpoco-health are the ramdisk busybox's answer, as expected: the root never ran. The host test osfact-health-in-root.sh (root holds the suite and the linked service) still stands. Whether the suite reports once the root is entered is not known yet.

Sources
: walleye-proven-1-health-run-three-checks-pass

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-12-02-proven-1-health-run-touch/


<a id="walleye-root-health-plan-read"></a>
### walleye-root-health-plan-read

Date
: 2026-12-02

Brief
: The root-health run's plan reads the root's own suite: ssh check waits up to 40 s per try for latest.jsonl, prints rc-status, the service, its boot log and the report, fails without it

Question
: Does device.toml, packed by osfact 0.26.4 with the proven/1 parts, give an install run whose ssh check reads the root's lpoco-health report?

Found
: Yes, as a plan (host only, no phone): tests/host/osfact-root-health-read.sh passes (seen failing on the old check first); the check's loop was run on the host both ways (report absent: exit 1 after the wait; present: exit 0). The pack of proven/1's root is unchanged (the check is in the plan, not the root). The old services-read and neard checks are replaced: tests osfact-services-read.sh and osfact-neard-run.sh retired, osfact-switch-root-plan.sh reads the new capture research/osfact/2026-12-02-root-health-plan (it already failed on 0.26.4's quoting against the neard capture). Whether the suite reports on the phone is NOT KNOWN YET: the keeper run.

About
: walleye-bootimage

Material
: research/osfact/2026-12-02-root-health-plan/


<a id="walleye-proven-1-root-suite-reports-unhealthy-14-of-41"></a>
### walleye-proven-1-root-suite-reports-unhealthy-14-of-41

Date
: 2026-12-02

Brief
: proven/1 root run 26: the root's own lpoco-health suite reports on the phone (UNHEALTHY, 14 fail of 41); composed-base fails: the root names another kernel topic

Question
: Does the proven/1 root, entered through osfact install, run its own OpenRC lpoco-health and write latest.jsonl, and what does it say?

Found
: Yes. osfact 0.26.4 install now (plan = proven-1 pack + device.toml's new check): RAM boot, root pushed (sha ok), switch_root, sshd at 56.7 s; latest.jsonl existed after 68 s of waits; boot log: UNHEALTHY, 14 failing of 41. rc-status: started udev*, tqftpserv, dbus, dnsmasq, sshd, networking, modemmanager, polkit; rmtfs failed, neard crashed, lpoco-health crashed (a one-shot; its report exists). Pass: kernel-from-proven-list, touch-axes, touch-device, panel-connected, backlog, no-oops, piece files, package lpoco-health 0.59.18. Fail: root-has-room (/ % empty, tmpfs root not measured), wifi, modem-seen, bt-controller, vibrator, nfc-device, usb-role, both image-sensors, motion-and-light, proximity-reads, awake-wakelock-held and awake-service-active (no lpoco-awake in the root), composed-base (release 7.3.0-proven-1 runs but the root says it composes topic/pmic-wdt-wake-in-suspend: a root/kernel mismatch, to read). Phone back on Android slot b by sysrq b, adb device, nothing flashed, stock kept.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-12-02-root-health-suite-run/


<a id="walleye-root-awake-has-no-openrc-form"></a>
### walleye-root-awake-has-no-openrc-form

Date
: 2026-12-02

Brief
: lpoco-awake exists only as a systemd unit and 93-awake.sh asks systemctl: on walleye's OpenRC root neither awake check can pass until lab-tools ships an OpenRC form

Question
: Can walleye's root carry lpoco-awake from a commons part, so awake-wakelock-held and awake-service-active pass?

Found
: No commons part names it: lab-tools origin/main parts/ holds console/readable, health/suite, qcom/modem-userland only. lpoco-health (0.59.22 tag; the root has 0.59.18) installs health/suite/lpoco-awake.service (systemd) and /etc/init.d/lpoco-health only; the subcommand 'lpoco-health awake' holds the wake lock. There is no OpenRC lpoco-awake script and no lpoco-awake package. checks/base/93-awake.sh reads 'systemctl is-active lpoco-awake.service', so awake-service-active cannot pass on OpenRC even if a lab part wrote an init script (only the wake-lock check could). A lab-owned init script would build beside the commons (practice 13) and half-fix the proof. Needed from lab-tools (by a docs row, orchestration): an OpenRC script lpoco-awake in the lpoco-health-openrc subpackage (start-stop-daemon on 'lpoco-health awake', like lpoco-health.initd), 93-awake.sh asking rc-service when systemctl is absent, a commons part (e.g. health/awake or inside health/suite) with services=[lpoco-awake]. Then the one repack with #1766's proven tag.

About
: walleye-bootimage


<a id="walleye-proven-1-root-run-27-awake-service-passes-wakelock-fails"></a>
### walleye-proven-1-root-run-27-awake-service-passes-wakelock-fails

Date
: 2026-12-02

Brief
: proven/1 root run 27 (awake root): awake-service-active passes; awake-wakelock-held fails (kernel has no /sys/power/wake_lock); composed-base still fails; 13 of 41 failing

Question
: With lpoco-awake in the root (rootfs a029f043), do awake-wakelock-held and awake-service-active pass, and does composed-base?

Found
: osfact 0.26.4 install now, proven/1 pack, booted from RAM, way back confirmed (adb device). Root's lpoco-health: UNHEALTHY 13 of 41. awake-service-active PASS (lpoco-awake: active). awake-wakelock-held FAIL: cat /sys/power/wake_lock: no such file (the test kernel lacks CONFIG_PM_WAKELOCKS). composed-base FAIL: release 7.3.0-proven-1-00023-g20c66a9f6063 runs, root says it composes int/walleye/proven/v7.3/1 (the root names the tag, the check compares to the release; or the check's reading differs). Other failures unchanged: unproven parts. Log: ~/Projects/walleye-build/proven-1/pack/install.log, run text in AGENT_BUILD/run27.txt

About
: walleye-bootimage


<a id="walleye-run-27-composed-base-reads-the-scm-suffix"></a>
### walleye-run-27-composed-base-reads-the-scm-suffix

Date
: 2026-12-02

Brief
: Run 27: composed-base fails as the kernel release carries setlocalversion's commit suffix after -proven-1 (check's N = '1-00023-g20c66a9f6063'); awake-wakelock-held needs CONFIG_PM_WAKELOCKS

Question
: Why do composed-base and awake-wakelock-held fail on run 27 though the root names int/walleye/proven/v7.3/1 and carries lpoco-awake?

Found
: Run 27 (PR 1775): 13 of 41 failing; awake-service-active passes. lpoco-health's checks/base/96-composed-base.sh (read 2026-12-02): n=${rel##*"$mark"} on release 7.3.0-proven-1-00023-g20c66a9f6063 with mark -proven- gives n='1-00023-g20c66a9f6063'; the root's kernel line int/walleye/proven/v7.3/1 does not end in /$n, so 'release ... runs, but the root says it composes kernel ...'. The check's contract (its header): the release ENDS in the mark and a number N. The #1741 builder noted setlocalversion puts the commit after -proven-1 (CONFIG_LOCALVERSION_AUTO / scm version) and accepted it; walleye-proven-1-image's proof had asked for a release ending in -proven-1. awake-wakelock-held: the kernel has no /sys/power/wake_lock, which exists only with CONFIG_PM_WAKELOCKS (kernel/power/wakelock.c).

About
: walleye-bootimage


<a id="walleye-proven-2-image-built"></a>
### walleye-proven-2-image-built

Date
: 2026-12-02

Brief
: proven/2 built: release exactly 7.3.0-proven-2 (config mark, LOCALVERSION set empty), CONFIG_PM_WAKELOCKS=y; tag published; image eae9e94c, root names tag /2; never booted

Question
: Can proven/1's kernel carry an exact release mark and wakelocks, so composed-base and awake-wakelock-held can pass?

Found
: topic/walleye-pm-wakelocks (4785a68ed620, one defconfig commit on v7.3) entered [lists.proven] as trying; assemble gave int/walleye/proven/v7.3/2 (tag 3bfb73ac, commit 34ea9c19e982), published and read back by ls-remote. Release: CONFIG_LOCALVERSION=-proven-2 and LOCALVERSION_AUTO off drop the commit suffix; make still adds a '+' when LOCALVERSION is unset (setlocalversion), so every make runs with LOCALVERSION set and empty. Release read from Image.gz: 7.3.0-proven-2. Image.gz b46580b1, dtb 5d1d1d01 (proven/1's; same dts trees), ramdisk cf56dd15 (17 modules), boot.img eae9e94c, rootfs.img 757df8d2, root.tar.gz 947a838d, two packs equal. tests/host/proven-2-image.sh failed first (no image declared), passes now. Not known yet: that it boots and the two checks pass on the phone.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-12-02-proven-2/


<a id="walleye-proven-2-root-run-28-wakelock-file-exists-awake-not-in-pack"></a>
### walleye-proven-2-root-run-28-wakelock-file-exists-awake-not-in-pack

Date
: 2026-12-02

Brief
: proven/2 root run 28: release 7.3.0-proven-2 passes kernel-from-proven-list; /sys/power/wake_lock exists but the proven-2 root lacks lpoco-awake; composed-base skips (no mark)

Question
: With the proven/2 image and root, do composed-base and awake-wakelock-held pass?

Found
: osfact 0.26.4 install now, proven/2 pack, from RAM, way back adb device. Root lpoco-health UNHEALTHY 14 of 41. Release 7.3.0-proven-2: kernel-from-proven-list PASS. awake-wakelock-held FAIL with detail 'wake lock lpoco-awake in /sys/power/wake_lock:' - the file now exists (PM_WAKELOCKS works) but nothing holds the lock: rc-status lists no lpoco-awake, awake-service-active FAIL 'stopped'. Cause: proven-2/pack.sh --with lacks health/awake (as proven-1/pack.sh; the awake root was a later hand pack), so the pack has no awake service. composed-base: one row SKIP 'this phone declares no composed base ([health] composed_kernel_mark in its device.toml)' - device.toml [health] has no composed_kernel_mark; the other row FAIL 'more than one unproven part' (unproven parts, expected). Not known yet: composed-base and wakelock pass with health/awake in the pack and the mark declared. Log: ~/Projects/walleye-build/proven-2/pack/install.log, run text AGENT_BUILD/run28.txt

About
: walleye-bootimage


<a id="walleye-proven-2-root-run-28-author-witness-console-font-not-activated"></a>
### walleye-proven-2-root-run-28-author-witness-console-font-not-activated

Date
: 2026-12-02

Brief
: Run 28 witnessed by the author (four photos): Tux x8, 7.3.0-proven-2, OpenRC to login on tty1; font still tiny: lab/console-font is in the root but consolefont is in no runlevel

Question
: What did the author see of proven/2's root on the glass (run 28), and why did the console font not change?

Found
: Witness (his words: 'here is whats currently booted'; four photos, mode 600 on the lab, not in git; read by the Top coordinator, photo 4 re-read here): eight Tux, 'Linux 7.3.0-proven-2 (aarch64)', display drivers and Synaptics touch bound, OpenRC starting services mostly green with a few red and yellow marks early and one yellow later, ModemManager 1.25.95, base-manager 'not supported by any plugin' lines, sshd host keys, 'Starting lpoco-health after boot', 'Welcome to Alpine Linux 3.24, Kernel 7.3.0-proven-2 on aarch64 (/dev/tty1)', 'localhost login:'. The photos do not name the services; the run's rc-status (install.log) lists rmtfs stopped (yellow), neard crashed and lpoco-health crashed (red), the likely marks - which photo mark is which service is not known yet. Font: root.tar.gz of the pack holds lab/console-font (setfont, Terminus ter-v32n etc, /etc/init.d/consolefont) but /etc/runlevels has no consolefont link and /etc/conf.d/consolefont is Alpine's default (consolefont=default8x16.psf.gz, 'not activated by default'), so nothing runs setfont on tty1: the part ships the tools, not the activation. Fix for a builder: the part (or the lab's root) links consolefont into boot and sets consolefont=ter-v32n.psf.gz.

About
: walleye-bootimage


<a id="walleye-proven-2-root-run-29-awake-passes-composed-base-fails-too-many-parts"></a>
### walleye-proven-2-root-run-29-awake-passes-composed-base-fails-too-many-parts

Date
: 2026-12-02

Brief
: proven/2 root run 29 (repacked): awake and console-readable pass; composed-base FAILS: the root carries 9 unproven parts, the check allows one; 12 of 39 failing

Question
: With health/awake in the pack and the mark declared, do composed-base and awake-wakelock-held pass on proven-2?

Found
: osfact 0.26.4 install now, proven/2 pack (root 3cf1265f), from RAM, way back adb device, nothing flashed. Root lpoco-health UNHEALTHY 12 of 39, kernel 7.3.0-proven-2. PASS: awake-wakelock-held, awake-service-active, console-readable (row 2.7 mm), touch-device, panel. composed-base now reads the mark and FAILS by its own rule: 'more than one unproven part on the base: console/readable core health/awake health/suite lab/health lab/usb-access nfc qcom/modem-userland modem (one part at a time)'. So the mark gap is closed; what is left is that the proven list names 9 parts the base treats as unproven. Also root-has-room FAILS 'the partition under / () could not be measured' - / is a tmpfs (switch-root /mm), the check cannot size it: a gap for lab-tools. Others unchanged (unproven parts). Not decided by keeper: whether parts get proven one by one, or composed-base learns the proven list - to coordinator. Log: ~/Projects/walleye-build/proven-2/pack/install.log, AGENT_BUILD/run29.txt

About
: walleye-bootimage


<a id="walleye-proven-2-root-run-29-author-witness-console-font-large"></a>
### walleye-proven-2-root-run-29-author-witness-console-font-large

Date
: 2026-12-02

Brief
: Run 29 witnessed by the author (one photo, via Top): tty1 in a large Terminus font, ~45 columns, boots to login; his word: the font is beautiful now

Question
: Is the proven/2 console readable to the author's eye, beside the check's row height (2.7 mm)?

Found
: Author's witness 2026-12-02, relayed by Top Coordinator; photo kept private on the lab (mode 600), not in git. tty1 shows a large Terminus font, about 45 columns: polkit, tqftpserv, RMTFS, modemmanager each [ ok ]; ModemManager 1.25.95 says it could not check support for device a8f8800.usb/a800000.usb (not supported by any plugin); neard starting; sshd [ ok ]; 'Scheduling lpoco-health after boot' [ ok ]; 'Welcome to Alpine Linux 3.24, Kernel 7.3.0-proven-2 on aarch64 (/dev/tty1)', 'localhost login:'. His words: 'also the font is beautiful now'. Agrees with the check's own reading (console-readable pass, a row 2.7 mm tall, at least 2.2 wanted); supersedes the run-28 witness of a tiny font.

About
: walleye-bootimage

Supersedes
: walleye-proven-2-root-run-28-author-witness-console-font-not-activated


<a id="walleye-osfact-cannot-name-a-commons-parts-run"></a>
### walleye-osfact-cannot-name-a-commons-parts-run

Date
: 2026-12-02

Brief
: osfact has no way for a device to name the run that proved a commons part: health/suite, health/awake and console/readable cannot carry walleye's run 26/29

Question
: Where does osfact take each part's RUN for the root's composition, so the proven pack can name run 26 and 29 for each part (item walleye-proven-parts-name-their-runs)?

Found
: The composition's RUN is the part file's own proven key (lab-tools osfact/src/pack.rs composition_text, compose.rs add_part: l.part.proven). walleye's own parts (core, modem, nfc, lab/usb-access, lab/health) can carry it. The commons' parts (health/suite, health/awake, console/readable) are lab-tools' files with no proven, and a run id is one device's: tree.rs refuses a device part of the same name ('a device never shadows the commons silently'), the device declaration schema has no per-part table, and device.toml refuses an unknown table (decision 2026-12-02-walleye-one-proven-parts-list-in-the-pack-env). So three of the five proven parts cannot name a run from walleye: composed-base would still count them unproven (3, over its one). A gap for lab-tools, not bent around here: an osfact way for a device to record a part's proving run (e.g. a declared [parts.NAME] proven in the device's declaration, which lpoco-lab's manifest would read too), together with the image's parts list gap already sent. Not done yet: dropping nfc/modem from the list and naming run 26 on core, lab/usb-access, lab/health wait for that, so the repack is one change.

About
: walleye-bootimage


<a id="walleye-touch-guided-run-30-no-answer-glass-not-drawn"></a>
### walleye-touch-guided-run-30-no-answer-glass-not-drawn

Date
: 2026-12-02

Brief
: Run 30 (guided touch on proven-2): boots, shell and Synaptics listed; the author's ok came by ntfy 166 s after the ask, the window was gone, the glass was never drawn; way back passed

Question
: Do the drawn guided-touch screens arrive and stay on the glass of the proven image, and does the author read them?

Found
: Not known yet: the run never reached the glass. walleye-keeper run 30, 2026-12-02 18:25, WALLEYE_BOOT_IMAGE=proven-2 procedures/touch-guided-on-the-pixel-2.rs, started with no go open (the item had no witness mark). First start stopped at check 2: no SHA256SUMS line for boot-proven-2.img in images-proven-2 (the proven-2 build left the file out; the image's sha256 eae9e94c equals device.toml's and the builder's proven-2/SHA256SUMS pack/boot.img line, so the line was written with sha256sum in the folder, as run 20 did for touch-composed - the class of open item walleye-check-device-toml-new-image-complete, now seen twice). Second start: checks 1-10 pass - battery 4372 mV, image declared, UFS off, booted once from RAM (slot b before: successful, retry 0), release 7.3.0-proven-2, telnet shell answers, dmesg saved (382 lines), Synaptics S3708AR listed with EV=b, window 165 s. Ask 11 went to the author by ntfy about 25 s after boot; his ok came by ntfy 166 s later (through the Top he said: walleye waits for my ok, the phone is in my hand, ok), and step 12 refused: window 0 s, less than 100 s - the phone restarts itself at 180 s of uptime. No screen was drawn, no GLASS-OK, no guided.txt, no events. Way back passed in 46 s; phone-state: android, adb device; idle-android passes. Suite not read: no login. What it shows for the next run: the ok must reach the run within about 60 s of the ask. Material: ~/lab-material/walleye/touch-guided-20261202-182503/ (dmesg.txt, input-devices.txt, run30.log).

About
: walleye-bootimage


<a id="walleye-touch-guided-run-30-author-witness-kernel-log-only"></a>
### walleye-touch-guided-run-30-author-witness-kernel-log-only

Date
: 2026-12-02

Brief
: Run 30 witnessed by the author (one photo, via Top): only the kernel log in the small font, last line crng init done at 29.22 s; no guided-test words - he had not seen the test

Question
: What was on the glass during run 30?

Found
: The author, 2026-12-02 about 18:29, relayed by the Top with one photo: 'i havent seen the test, here is what was on the screen'. The photo shows the fbcon kernel log, small font, upper-middle of the panel: walleye-display insmods under /lib/modules/7.3.0-proven-2 (ubwc_config, llcc-qcom, msm, panel-samsung-s6e3fa5, rmi_core, rmi_i2c) each ok; msm_dpu bound dsi; no GPU device was found; Synaptics S3708AR as input2; walleye-display: modules done; Console: switching to colour frame buffer device 135x120; fb0 msmdrmfb; four gcc-msm8998 sync_state pending lines at 16.35 s; last line random: crng init done at 29.22 s. No guided-test words, no OpenRC, no login. Read against the run: the lines equal the saved dmesg (same release, same order); the boot did not hang - the shell answered and the ask was open; this procedure boots the ramdisk only and never enters the root, so no OpenRC or login is expected; the words are drawn only after the ask is answered, and his ok came after the window (research walleye-touch-guided-run-30-no-answer-glass-not-drawn). The screen stopping at 29 s is the kernel having nothing more to say, not a stop of the phone. Photo: ~/lab-material/walleye/touch-guided-20261202-182503/author-photo-screen-at-29s.jpg (mode 600, never in git).

About
: walleye-bootimage


<a id="walleye-touch-guided-run-31-words-drawn-five-asks-pass"></a>
### walleye-touch-guided-run-31-words-drawn-five-asks-pass

Date
: 2026-12-02

Brief
: Run 31 (guided touch on proven-2, the author at the phone): every screen drawn (GLASS-OK), all five asks pass on his touches, 293 EV_ABS events; all 17 steps pass; way back to Android

Question
: Do the drawn guided-touch screens arrive on the glass of the proven image and guide the author through the five asks?

Found
: Yes for the drawing and the touches; his reading of the words and the picture's staying are his witness, asked through the Top. walleye-keeper run 31, 2026-12-02 18:49-18:53, WALLEYE_BOOT_IMAGE=proven-2 procedures/touch-guided-on-the-pixel-2.rs, under the author's go relayed by the Top ('Yes, start now'; the Top's word: start, and write his ok into the answer file the moment the ask opens, recorded as author, via Top). All 17 steps passed: battery 4373 mV, image eae9e94c declared, UFS off, booted once from RAM (slot b before: successful, retry 0), shell answers, dmesg saved, Synaptics S3708AR listed, window 165 s. Ask 11 answered 40 s after the start (log: by: file, written by author, via Top). Check 14: every screen's draw commands went through the real port-23 shell in 800-char chunks and the last answered GLASS-OK (the step fails otherwise) - the review's open point (1) holds on the real shell. guided.txt: pass tap the TOP LEFT corner, TOP RIGHT, BOTTOM LEFT, BOTTOM RIGHT, pass swipe from the LEFT edge to the RIGHT edge. The reader saw 378 event lines; walleye-touch-events passes with 293 EV_ABS events. Way back passed; phone-state android, adb device; idle-android passes. Not measured: the picture after a kernel line is written to /dev/kmsg - the procedure has no such step (not known yet); whether fbcon or getty drew over the picture (open point 2) is the author's to say. Suite not read: no login. Material: ~/lab-material/walleye/touch-guided-20261202-184951/ (guided.txt, events.txt, dmesg.txt, input-devices.txt, run31.log).

About
: walleye-bootimage


<a id="walleye-touch-guided-run-31-author-witness-words-read-all-five-passed"></a>
### walleye-touch-guided-run-31-author-witness-words-read-all-five-passed

Date
: 2026-12-02

Brief
: Run 31 witnessed by the author (photo, via Top): he read the large words, the glass said all 5 passed; a strip of small kernel log showed at the start only; nothing warped, boxes in the corners

Question
: Did the author read the drawn guided-touch words on the glass in run 31, and did the picture stay clean?

Found
: The author, 2026-12-02, relayed by the Top with one photo: 'wow. well now i see it for sure xD. beautiful work ! says all 5 passed'. Then, to the keeper's two questions (could he read the words; did each picture stay clean): 'it was there only at the start, and on some of the first promts it disappeared. yes, overall looks good, nothing warped, corner boxes vere in corners, no line wrap or anything' - the Top's note: 'it' is the strip of small kernel text at one edge. The photo shows the first screen, TOUCH TEST and TOUCH ANYWHERE TO START in large white capitals across the panel, readable at a glance from a photo taken at arm's length; at the panel's top a strip of about six lines of the small fbcon kernel log is still lit (the last boot lines, the gcc-msm8998 sync_state lines among them). By his word the strip was there on the first screen and gone within the first asks; why it stays on the first frame (the frame not covering that part, or the console drawing after it) is not known yet. Nothing was warped, the corner marks sat in the corners, no line wrapped. His 'says all 5 passed' agrees with the keeper's own reading: guided.txt holds five pass lines (four corner taps, the left-to-right swipe) and each screen's draw answered GLASS-OK (research walleye-touch-guided-run-31-words-drawn-five-asks-pass). What it shows: the words arrive, are read, and from the first asks on the picture has the glass to itself; nothing drew over a later screen. Not measured still: the picture after a kernel line is written to /dev/kmsg. Photo: ~/lab-material/walleye/touch-guided-20261202-184951/author-photo-touch-anywhere-to-start.jpg (mode 600, never in git).

About
: walleye-bootimage


<a id="walleye-proven-2-root-repacked-with-runs"></a>
### walleye-proven-2-root-repacked-with-runs

Date
: 2026-12-02

Brief
: proven/2's root repacked by osfact 0.31.0 from device.toml's [[composition]]: six parts, each 'part NAME RUN' (26 or 29); rootfs e2cf1974, root.tar.gz a5b24525

Question
: Does osfact 0.31.0 write every proven part's run into the root's composition from device.toml alone, so lpoco-health's composed-base counts no more than one unproven part?

Found
: Yes on the host: with [[composition]] distribution alpine in device.toml and no --with, the pack's image line is console/readable, core, health/awake, health/suite, lab/health, lab/usb-access; the composition file reads part console/readable 29, core 26, health/awake 29, health/suite 26, lab/health 26, lab/usb-access 26 (no unproven, no nfc, modem or qcom/modem-userland); built twice equal on 2026-12-02. The manifest reader needed lpoco-lab 0.59.28 (0.59.25 refuses the table: 'unknown field composition'), so device.toml's schema line moved to it. A pack of the same inputs on 2026-12-03 (the branch rebased on main at 0790b3ed) is NOT byte-equal to the kept one: rootfs 4de1c5b6, root.tar.gz 00df1077; a file-by-file compare of the two roots names two files, usr/bin/lpoco-health and lib/apk/db/installed (the lpoco-health apk 0.59.28-r0 became 0.59.31-r0: the pack takes the newest from its package source, no version is pinned), boot.img equal. The kept pack (e2cf1974, lpoco-health 0.59.28) is the one device.toml names. NOT KNOWN YET on the phone: the keeper's root run must show composed-base pass.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-12-02-proven-2/


<a id="walleye-proven-2-root-run-32-composed-base-passes"></a>
### walleye-proven-2-root-run-32-composed-base-passes

Date
: 2026-12-03

Brief
: proven/2 root run 32 (repack a5b24525): composed-base, awake-wakelock-held, awake-service-active, console-readable pass; 10 of 39 failing, none a proven part

Question
: With the root repacked from device.toml's [[composition]] (six parts, each naming its run), does composed-base pass on the phone with the awake and console checks?

Found
: Measured, 2026-12-03 04:36-04:39: osfact 0.31.0 install now with the kept proven/2 pack (boot.img eae9e94c, root.tar.gz a5b24525, sums equal to SHA256SUMS), from RAM, switch_root, the root's sshd answered, way back adb device, nothing flashed. The root's lpoco-health (third ask, report present after 39 s): UNHEALTHY 10 failing of 39, kernel 7.3.0-proven-2. PASS composed-base: 'kernel int/walleye/proven/v7.3/2; parts: console/readable core health/awake health/suite lab/health lab/usb-access'. PASS awake-wakelock-held ('wake lock lpoco-awake in /sys/power/wake_lock: lpoco-awake'), awake-service-active ('lpoco-awake: active'), console-readable (row 2.7 mm, 40 rows on 110 mm), kernel-from-proven-list. The 10 failing are parts not on the proven list or not brought up (wifi, bluetooth, haptics, nfc, usb-otg role, both cameras, two sensors checks) and root-has-room ('/ is % full': the tmpfs root cannot be sized, the lab-tools gap run 29 named). The host test tests/host/proven-parts-one-list.sh skipped in the keeper's shell (needs OSFACT, LAB_TOOLS, OUT): its pass is the builder's and CI's, not re-measured here. No docs bring-up step claimed by this run: not looked up which step composed-base shows.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-12-03-proven-2-run-32/


<a id="walleye-proven-3-carries-q6afe-fix"></a>
### walleye-proven-3-carries-q6afe-fix

Date
: 2026-12-03

Brief
: The q6afe fix of stable 7.3.4 (4322459cc7a1) is patch-id-equal to our carried topic; proven/3 carries the topic, but assemble refuses: its record check reads one base

Question
: Can walleye's proven kernel take the q6afe clk vote fix (CVE-2026-142824, stable 4322459cc7a1) by moving the base to v7.3.4, or by carrying the commit, and does the proven list assemble with it?

Found
: Read from the source: stable/linux.git holds 4322459cc7a1e27abca472064ea44b8beaa04eef (upstream f3c7bee984aa), in v7.3.4 (stable is at v7.3.6). Its patch and the one commit of the fork's topic/q6afe-clk-vote-packett (355b7ba00fde, FROMLIST, pushed) have the same git patch-id --stable, b12efdbc3cd9: the change is already carried, one file, sound/soc/qcom/qdsp6/q6afe.c. Moving the base is not the lab's change alone: the graph's kernel releases are torvalds/linux tags (rhizoid.graph.toml [[integration]] releases), topics sit on a stated mainline tag (MAP.md), the fork holds no v7.3.4 tag, and a base v7.3.4 starts a new tag line int/walleye/proven/v7.3.4/1 under every proven part - a structure decision, not tried. Carrying the topic on [lists.proven] is the lab's own way, but lpoco-bringup 0.59.34 kernel assemble proven refuses before rhizoid runs: its record check asks tad q carried of ONE base (--records), the seven proven topics' upstream-item rows are docs' (OURS) and q6afe-clk-vote-packett's is this lab's (FROMLIST, with the five other carried series of others), so with docs it lacks 1 and with the lab it lacks 7. How list ufs-off-upstream-tries (both kinds) was assembled on 2026-11-30 is not known. Nothing assembled, no tag, no image; kernel/topics.toml unchanged. The fix is not exercised by a proven image either way: audio is not a proven part and q6afe is not among the ramdisk's 17 modules.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-12-03-q6afe-fix/


<a id="walleye-touch-guided-run-33-picture-owns-the-glass"></a>
### walleye-touch-guided-run-33-picture-owns-the-glass

Date
: 2026-12-03

Brief
: Run 33 (guided touch on proven-2, the author at the phone): fbcon bind = 0 after the unbind, all 12 screens read back equal after a kernel line, five asks pass; 17 steps pass

Question
: Does the drawn picture own the glass in the guided touch test: is the framebuffer console unbound after the clear, and does each screen's /dev/fb0 hash equal the frame sent after a /dev/kmsg line (item walleye-touch-guided-picture-owns-the-glass)?

Found
: Keeper run 33, 2026-12-03 13:03-13:12, under the author's go (used by run 33): WALLEYE_BOOT_IMAGE=proven-2 bin/attended run touch-guided-on-the-pixel-2 --answer-limit 300, all 17 steps passed, exit 0; files in ~/lab-material/walleye/touch-guided-20261203-130318 (glass.txt, guided.txt, events.txt, dmesg.txt, input-devices.txt). glass.txt: /proc/consoles lists tty0 (-WU, EC p, 4:1) and ramoops-1; 'the kernel log is printed on the terminals: yes'; before: vtcon0 (S) dummy device bind = 0, vtcon1 (M) frame buffer device bind = 1; after: vtcon0 bind = 1, vtcon1 bind = 0 - the unbind took on this kernel (7.3.0-proven-2) and the dummy console took the terminals. Screens 1 to 12: each line 'sent SHA read-back SHA equal' - the phone's sha256 of /dev/fb0 after a kernel log line equals the frame sent, for every screen, the first and the closing one included (first 95d09dbb..., last d837a2cd...). So what the phone prints for the unbound state and for dd|sha256sum is now captured text, and no console drew between the log line and the hash on any of 12 screens. guided.txt: five pass lines (top left, top right, bottom left, bottom right corner taps; the left-to-right swipe); the reader saw 330 event lines, 255 EV_ABS events from the Synaptics S3708AR. The author's witness, verbatim, relayed by the Top Coordinator: 'done "all 5 passed"' - he answered the ask on his phone himself and did the screens; the glass said all five passed, which agrees with guided.txt. Whether any console text shared the glass by eye: his word does not say, so by eye not known; by measurement none did (bind = 0, 12 of 12 equal). No photo this run. Way back: bin/attended run way-back-on-the-pixel-2 passed; the phone is on Android slot b (before the boot: current-slot=b, b successful, retry-count a=1), stock kept, nothing flashed, adb device, battery 4385 mV.

About
: walleye-bootimage


<a id="walleye-charger-fg-not-on-the-base-yet"></a>
### walleye-charger-fg-not-on-the-base-yet

Date
: 2026-12-03

Brief
: The proven kernel builds no charger driver and no topic enables the fuel gauge on the board: charger-online and battery-capacity fail on proven/2 by source, before any propose

Question
: Are the charger and the fuel gauge on the composed base, so that their on-phone checks can pass and kernel propose topic/walleye-fuel-gauge-rfc can prove the fuel gauge?

Found
: Read from the fork's refs, nothing booted. (1) Charger: topic/walleye-board 083057777db5 carries the dts (pmi8998_charger okay with monitored-battery, the simple-battery node 3400000/4400000 uV, the tps61099-vbus fixed regulator), but arm64 defconfig at v7.3 and at int/walleye/proven/v7.3/2 names neither CONFIG_CHARGER_QCOM_SMB2 (drivers/power/supply/Kconfig: the PMI8998 charger, qcom_smbx.o) nor CONFIG_QCOM_SPMI_RRADC; they were =y only in the lab's fragment build/walleye.config (lines 29-30), which the proven kernel does not take. So no pmi8998-charger supply is expected on proven/2: the charger is not on the base with the board, it needs a defconfig commit on a topic (as topic/walleye-touch carries its RMI4 modules) and the two modules in the root. (2) Fuel gauge: topic/walleye-fuel-gauge-rfc f77c77d5d24d is three commits (binding, driver, pmi8998.dtsi node with status disabled); no walleye topic enables &pmi8998_fg in msm8998-google-walleye.dts or names CONFIG_BATTERY_PMI8998_FG in defconfig (it was build/walleye-fg.config and the lab's old dt/ file). Proposing the topic alone onto [lists.proven] would build a kernel with no fuel gauge driver and a disabled node. Its three commits are titled OURS(walleye-fuel-gauge-rfc) while its upstream-item row fuel-gauge-rfc-heidelberg says FROMLIST. (3) The record check: that row is this lab's, the proven topics' rows are docs', so kernel assemble/propose on proven with it is expected to be refused as proven/3 was (research walleye-proven-3-carries-q6afe-fix, lpoco-bringup 0.59.34; here 0.59.37, not re-run: it would cut a tag). Whether run 32's root showed any power supply is not known yet.

About
: walleye-bootimage


<a id="walleye-proven-3-image-built"></a>
### walleye-proven-3-image-built

Date
: 2026-12-03

Brief
: proven/3 built: tag int/walleye/proven/v7.3/3 is /2 plus the q6afe clk vote fix (patch-id of stable 4322459cc7a1); boot.img 4d03cade, root 8c3e20bb, packed twice equal; not booted

Question
: Does the proven list assemble with topic/q6afe-clk-vote-packett under lpoco-bringup 0.59.38, and does its image build as proven/2's did?

Found
: Yes on the host. lpoco-bringup 0.59.38 kernel assemble proven --records DOCS:LAB (docs main 9d10c14, this lab's branch) passed the record check that 0.59.34 refused and rhizoid cut int/walleye/proven/v7.3/3 (tag a28e0ba9, commit e7bdf240): the seven known-good topics at their tested commits and topic/q6afe-clk-vote-packett 355b7ba00fde as trying. git diff of the tag /2 to /3 is one file, sound/soc/qcom/qdsp6/q6afe.c (8+ 2-), and its git patch-id --stable is b12efdbc3cd9, the patch-id of the stable commit's captured patch (research/walleye-bootimage/2026-12-03-q6afe-fix/stable-4322459cc7a1.patch.txt). Built as proven/2 (build-kernel.sh.txt, release.config): release exactly 7.3.0-proven-3, Image.gz 82ee5888, kernel.config c9fc6187; dtb 5d1d1d01 is proven/1's file (no path under arch/arm64/boot/dts, scripts/dtc or include/dt-bindings differs between the tags); ramdisk dd60391c (17 modules under /lib/modules/7.3.0-proven-3, the files of proven/2's ramdisk, so its init has no hold). osfact 0.31.0 pack now from device.toml's [[composition]] with [layer.kernel] tag /3, twice equal: boot.img 4d03cade, rootfs.img 937fa726, root.tar.gz 8c3e20bb; the root's composition says kernel int/walleye/proven/v7.3/3 and the six parts with their runs; its lpoco-health apk is 0.59.38-r0 (the pack takes the newest; proven/2's kept root has 0.59.28). tests/host/proven-3-image.sh (failing first: no [images.proven-3]) passes, with proven-1-image, proven-2-image, layer-kernel-tag-is-proven, proven-parts-one-list, proven-health-selftest, bin/attended check and make land-check (walleye-images-complete 145 readings). The tag is published (ls-remote of the fork: a28e0ba9). NOT KNOWN YET on the phone: nothing booted; the fix itself is not exercised by any health check (audio is not a proven part, q6afe is not in the ramdisk).

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-12-03-proven-3/


<a id="walleye-proven-3-root-run-34-composed-base-passes"></a>
### walleye-proven-3-root-run-34-composed-base-passes

Date
: 2026-12-03

Brief
: proven/3 root run 34: release 7.3.0-proven-3, composed-base pass on tag /3; dnsmasq runs as user dnsmasq with usb0 172.16.43.1; 10 of 39 failing, none a proven part

Question
: Does the proven/3 image (proven/2 plus the q6afe clk vote fix) boot from RAM into its root with composed-base passing, and does the root's dnsmasq run as its own user?

Found
: Measured, 2026-12-03 20:22-20:26 (walleye-keeper run 34): osfact 0.31.0 install now with the kept proven/3 pack (boot.img 4d03cade, root.tar.gz 8c3e20bb, both equal to SHA256SUMS and checked on the device), from RAM, switch_root into a 400 MiB tmpfs, the root's sshd answered, way back by sysrq b, adb device after 15.6 s, nothing flashed. The plan is the pack's install.toml with read-only lines added to its check (uname, dnsmasq ps, caps, conf, leases, usb0): plan.diff; the outcomes were written before the run: outcomes.txt. The root's lpoco-health (second ask, report present after 39 s): UNHEALTHY 10 failing of 39, kernel 7.3.0-proven-3 (uname -r the same). PASS composed-base: 'kernel int/walleye/proven/v7.3/3; parts: console/readable core health/awake health/suite lab/health lab/usb-access'. PASS kernel-from-proven-list ('release 7.3.0-proven-3'), awake-wakelock-held, awake-service-active, console-readable (row 2.7 mm), 0 oops, BUG or panic lines. The 10 failing are the same kinds as run 32: parts not on the proven list (wifi, bluetooth, haptics, nfc, usb role, both cameras, sensors) and root-has-room on the tmpfs root. rc-status lists the lpoco-health service as crashed, as run 32's log did too (its report is written; why the one-shot reads crashed is not known yet). dnsmasq: ps shows pid 785 user dnsmasq '/usr/sbin/dnsmasq --keep-in-foreground --pid-file= --conf-file=/etc/dnsmasq.conf'; CapPrm and CapEff 0000000000003000 (net_admin, net_raw), CapInh 0; /etc/conf.d/dnsmasq has no user=root (user and group lines commented); /var/lib/misc/dnsmasq.leases is dnsmasq:dnsmasq (102:103), 0 bytes; usb0 has 172.16.43.1/24; the host reached the root by ssh from 172.16.43.2. Measured on the host (NetworkManager's journal): the host's lease 172.16.43.2 came at 20:23:08, 34 s into the run, from the ramdisk's DHCP server before the switch; the root's dnsmasq wrote no lease in this run, so that it serves a new lease is not known yet. The q6afe fix itself is not exercised by this run (no audio part on the base): the run shows the kernel carrying it boots and holds every proven part. No docs bring-up step is claimed: health-suite-runs wants the run filed after every boot, lab-link-held-awake wants the usb-awake proof - neither is what this run shows. Suite not read by lpoco lab: no login.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-12-03-proven-3-run-34/


<a id="walleye-proven-4-ufs-image-built"></a>
### walleye-proven-4-ufs-image-built

Date
: 2026-12-03

Brief
: proven/4 built: proven/3 plus UFS as the one unproven part (both topics; board half remade to merge); 11 host checks pass; step 1's plan rehearsed, nothing written; never booted

Question
: Can UFS be composed onto the proven base as one unproven part - tag, kernel, dtb, root - with the purge guard shown in what is built, and step 1 rehearsed on the host?

Found
: Measured on the lab, 2026-12-03 (walleye-builder; no phone touched). Yes, after one stop. `lpoco bringup kernel assemble proven` with both UFS topics added stopped on a conflict: topic/walleye-ufs (154117b633db) against topic/walleye-panel-s6e3fa5 and topic/walleye-touch in the board file, adjacency only (the gpio-reserved-ranges line, the comment above the UFS nodes). The board half was remade as one block after the host's node, the PHY's status in its own node (f8202bcac426, pushed; old tip kept as archive/walleye-ufs-154117b633db); the board file of both tips compiled and sorted is byte for byte equal. Tag int/walleye/proven/v7.3/4 = commit 1beffe6e1dd8, ten entries. Kernel: defconfig + walleye-without-rmi4.config + release.config, no dt/ file and no part fragment, release exactly 7.3.0-proven-4, Image.gz 90c13323; System.map holds ufshcd_purge_refused._rs. Dtb 1755e49b: proven/3's dtb plus l26 always-on, ufshc and PHY okay, reset-gpios TLMM 153, gpio-ranges 154, pads 150-152 reserved, nothing else. Ramdisk 80c1b7b6 (proven/3's files, 17 modules of this release; its init mounts nothing of the card). Root: osfact 0.31.0 pack of device.toml's [[composition]] --with ufs (parts/ufs.toml: the suite's read-only ufs-sustained-read check), twice equal: boot.img bfc323a9, rootfs.img 4e48ad0a, root.tar.gz c17baf78; composition: six proven parts with their runs and `part ufs unproven`; lpoco-health 0.59.40-r0. tools/walleye-proven-image --image proven-4: 11 checks pass (tag holds every topic, guard in the tag's source, tests/host/ufs-match-android.sh 31 ok and its 8 mutants fail on the tag's tree with this dtb, guard in System.map, release, boot.img holds the parts, panel and touch nodes kept, composition, root reads and never writes, plan). Seen failing first: on a scratch clone whose tag /4 is /3's commit, 3 of 11 fail; on proven-3's built folder, 5 fail. Step 1's plan (install-step-1.toml: the pack's install.toml, read-only lines added to its check, the wait for the report 100 s) rehearsed with `osfact install now --dry-run`: ends 0, nothing written (dry-run.txt). Not known yet: that it boots, that the card answers, how long the suite's 1344 MiB ramp takes (the init restarts the phone at 180 s; earlier UFS-on images went silent under a sustained read). Gaps met: rhizoid assemble carries no resolution for topics that change neighbouring lines; the device manifest refuses an unknown [images.NAME] key; osfact check 0.31.0 takes no --with.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-12-03-proven-4/


<a id="walleye-proven-4-run-35-ufs-reads-on-the-composed-base"></a>
### walleye-proven-4-run-35-ufs-reads-on-the-composed-base

Date
: 2026-12-03

Brief
: Run 35: proven-4 from RAM, UFS on, read only - ufs-sustained-read, composed-base and every proven check pass; boot chain read back equal; Android b back

Question
: Step 1 of the UFS stage go (item walleye-ufs-on-the-base-stage-go): does the composed base with UFS (image proven-4, tag int/walleye/proven/v7.3/4) boot from RAM, read the card under a sustained read and report, writing nothing?

Found
: Measured, walleye-keeper run 35, 2026-12-03 23:33-23:37 +01:00, osfact 0.31.0 install now --plan research/walleye-bootimage/2026-12-03-proven-4/install-step-1.toml (unchanged; boot.img bfc323a9, root.tar.gz c17baf78 checked on the device), under the go, used by run 35. Outcome 1 of the go: the root's suite report arrived (lpoco-health 0.59.40, run 19700101-000230, kernel 7.3.0-proven-4): storage-ufs/ufs-sustained-read pass - /tmp/ramp.log: 64, 256 and 1024 MiB steps each rc=0, longest gap 1 s, uptime 153 to 159 s; kernel/composed-base pass (int/walleye/proven/v7.3/4; brought up now: ufs); kernel-from-proven-list, console-readable, awake-wakelock-held, awake-service-active, touch-device, touch-axes, panel-connected, backlight, boot-warnings (0), no-processor-crashes, no-failed-units pass. 10 failing of 40, the same kinds as run 34: unproven parts (wifi, bluetooth, haptics, nfc, usb-role, both cameras, two sensors) and root-has-room on the tmpfs root. The card: UFS_HW_VERSION 3.1.0, PHY table 3.1.0, scsi host0, six disks sda-sdf with Android's partitions (sda1-45, sdd1-18, sde1-5, sdf1-5); /proc/mounts names no disk of the card; dmesg holds no purge line. Nothing written: tests/host/bootchain-readback.sh from Android afterwards read 32 partitions into ~/lab-material/walleye/bootchain-2026-12-03-run-35, and bootchain-readback-check.sh against bootchain-after-modem-run7 (2026-11-27) passes: the same bytes (sha256sums equal, 6b3339e7). Way back: sysrq b over ssh, adb answered; idle-android pass, Android slot b. Seen besides: the plan's check hung twice at osfact's 60 s ssh limit (its own wait for the report is 100 s) and passed on the third try at 194.5 s of the run, 6 s waited - the suite's report came only at about 150 s of uptime and the ramp ended at 159 s, 21 s before the init's own restart at 180 s: why the suite reports that late is not known yet (run 34's check also waited). Not read: the link's gear and clock under load (the plan has no such line); block-layer ro is 0 on all six disks (read-only is by the root never writing, not by the kernel); walleye-root-dnsmasq-serves-a-lease (nothing in the plan drops the host's lease - not known yet).

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-12-03-proven-4-run-35/


<a id="walleye-suite-reports-late-by-the-services-120-s-settle"></a>
### walleye-suite-reports-late-by-the-services-120-s-settle

Date
: 2026-12-04

Brief
: The root's suite reports at ~150 s because lpoco-health's after-boot service waits its default 120 s settle from ~30 s uptime; no init-neutral way to declare a shorter one exists

Question
: Why did run 35's suite report only at about 150 s of uptime, 21 s before the init's restart at 180 s, and what budget puts the report under 120 s?

Found
: Read from sources, 2026-12-04 (walleye-builder; no phone touched).
The cause is the service's own wait, not UFS and not a slow start. The packed root's /etc/init.d/lpoco-health (proven-4 root.tar.gz c17baf78; lab-tools health/suite/lpoco-health.initd) starts `lpoco-health after-boot` in the background, and after-boot sleeps LPOCO_HEALTH_SETTLE seconds, default 120 (lab-tools health/src/cli.rs BOOT_SETTLE, main.rs unwrap_or(120); `lpoco-health --help`: "services start and the signal processors load for about a minute and a half"; the systemd form is lpoco-health.timer OnBootSec=120s). Nothing in walleye's root sets it.
Run 35's times agree (research/walleye-bootimage/2026-12-03-proven-4-run-35/install.log.txt): switch_root at 45.6 s of the run; rc-status read at 194.5 s shows lpoco-awake started 00:02:23 before, so OpenRC's default runlevel came up at about 51 s of the run; the report's rows say at 00:02:30 and the ramp log starts at uptime 153, so uptime is about the run's seconds less 22 and the service started at about 30 s of uptime; 30 + 120 = 150. The ramp itself took 6 s (uptime 153 to 159, 1344 MiB). The report file was seen at about 194 s of the run (try 3 began at 187.9 s and waited 6 s), about 172 s of uptime: the suite's whole run was about 22 s. Run 34 (no UFS) waited the same way: the lateness is on every composed root.
The two ssh tries that ended at osfact's 60 s limit are the step-1 plan's own doing: its hand-edited check loops up to 100 s for the report inside one ssh try, and osfact ends a try at 60 s (install.rs root_shell(c, 60)); device.toml's check loops 40 s, and tests/host/osfact-root-health-read.sh requires under 60, but it reads device.toml's plan, not a plan edited under research/.
The budget, from run 35: service start 30 s + settle S + suite 22 s (ramp 6 s inside it). Under 120 s of uptime needs S <= 68; S = 30 gives a report at about 82 s, 98 s before the restart. Walleye's base declares no signal processor (health.env REMOTEPROCS empty), which is what the 120 s is for; that 30 s is enough for udev and the modules on this base is not known yet (the first run with it reads it: a check failing for a too-early read would show there).
The gap: a device cannot declare the settle in a way any base reads. The one way today is etc/conf.d/lpoco-health with `export LPOCO_HEALTH_SETTLE=N` (lab-tools health/tests/openrc_after_boot_state.rs does that), a file only OpenRC reads: osfact check refuses it for a systemd distribution (initsys.rs OPENRC_READS) and this lab's tests/host/osfact-debian-profile.sh step (1) fails on it. The part schema (osfact/schema/part.schema.json) has no service setting; the manifest's [health] (health.env) has no after-boot key, and after-boot does not read health.env. Not built around: the conf.d file was not added. Asked of lab-tools through the walleye coordinator: the settle declared once by the device (a [health] key written to health.env and read by after-boot, the timer's OnBootSec following it under systemd - or osfact's own way), then walleye declares it, repacks the proven root and a host test states the budget from this row's numbers.

About
: walleye-bootimage


<a id="walleye-petter-is-stranded-after-switch-root"></a>
### walleye-petter-is-stranded-after-switch-root

Date
: 2026-12-04

Brief
: In QEMU a process the ramdisk started is left in the emptied ramdisk after switch_root: no reboot, no /proc, no file of the root - a lease by path is never seen, its own end restarts nothing

Question
: Can the init's watchdog petter, a subshell started before the hand-over, read a lease file of the root after switch_root, and does its end (sync; reboot -f; sysrq b) still restart the phone?

Found
: Run on the lab host 2026-12-04, QEMU with the host's kernel and the recorded busybox built for the host (probe-init.txt, probe-console.txt); no phone touched. No. busybox switch_root deletes the ramdisk's files, moves the root over / and chroots only itself; a process started before it keeps the old rootfs as its root. After the switch the probe's subshell saw /bin, /tmp, /proc as empty folders: cat, cut and reboot 'not found' (rc 127), /proc/uptime gone, a file written in the root's /tmp or /run never visible; 'echo b > /proc/sysrq-trigger' made a plain file (rc 0, nothing restarted). Only ash's built-in sleep went on, so the beats kept their pace. So on a composed root the init's petter (build/initramfs-osfact-display/init) pets 90 beats and then cannot restart anything: its subshell ends, the watchdog is no longer petted and bites. That the phone's fall back at about 180 s on a root is the watchdog's bite and not reboot -f is NOT KNOWN YET on the phone (no boot reason is captured in runs 34 and 35's folders; read it at the next run that lets the window end). What does work across the switch, shown by tools/walleye-petter's QEMU run over the lab's real walleye-switch-root and walleye-handover (petter-*-console.txt): handles opened before the switch (the watchdog, /dev/kmsg, /proc/sysrq-trigger) stay good, the uptime read by clock_gettime(CLOCK_BOOTTIME) needs no /proc, and a process that chroots into the root's tmpfs once it is mounted (before the unpack) reads the root's /run after the switch, the tmpfs the root's init mounts there included. A petter that never entered still restarted the machine at the window's end through its held sysrq handle.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-12-04-petter-after-switch-root/


<a id="walleye-proven-4-lease-run-36-the-lease-holds-and-lapses"></a>
### walleye-proven-4-lease-run-36-the-lease-holds-and-lapses

Date
: 2026-12-04

Brief
: Run 36: proven-4-lease from RAM held by the host lease - root live to 305 s, check passes at 241 s; 71 s after the last renewal's end it falls back by itself; boot reason reboot; Android b back

Question
: Does the static petter run on the phone, read the host's lease after switch_root and hold the composed base past the 180 s window, and does the phone fall back by itself when the renewals stop?

Found
: Run 36 (walleye-keeper, 2026-12-04 05:05:55-05:10:29 +01:00, osfact 0.38.0 install now, plan research/walleye-bootimage/2026-12-04-proven-4-lease/install-lease.toml unchanged, boot.img 9cc8c10a, root.tar.gz 01a95242, from RAM, UFS on and read only, nothing flashed; rc=0). The static arm64 petter runs: kernel log 'walleye-petter: lease taken at 5 s: held until 94 s', then at 7.9 s 'entered the root: the lease is read there, and in the ramdisk while it is there'; handover asked at 12.3 s. osfact wrote the lease 8 times (at 37 s of the run over telnet, then every 30 s over ssh to 247 s). The plan's check passed at uptime 241 s (past the 180 s window) with the lease reading 305, rc-status, lpoco-health started, uname 7.3.0-proven-4; the suite's report (at 143 s): 19 pass, 11 skip, 10 fail of 40 - ufs-sustained-read and composed-base pass; the 10 failing are run 35's (root-has-room on tmpfs, wifi-interface, bt-controller, vibrator, nfc-device, usb-role, image-sensor x2, motion-and-light, proximity-reads), none a proven part. After the plan's end (after = stay) the keeper read the root over ssh every 5 s: it answered through uptime 305 with lease 305, and was quiet at 05:11:40, 71 s after osfact ended - within the 90 s reach, at the lease's own deadline and a beat. adb listed the device at 05:11:55; Android's uptime 16 s at 05:12:04; slot _b; ro.boot.bootreason=reboot, sys.boot.reason=bootloader - not a watchdog bite: the petter's own restart, not the SoC watchdog. idle-android passes once boot completed. So the first outcome of the item: the lease holds and ends as designed. Not known yet: the hard limit at 900 s (not reached - the run let the lease lapse at 305 s); a lost renewal; the hold with a keeper working by hand between renewals (osfact renews only during a plan).

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-12-04-proven-4-lease-run-36/


<a id="walleye-ufs-qcom-phy-link-active-not-relevant"></a>
### walleye-ufs-qcom-phy-link-active-not-relevant

Date
: 2026-12-04

Brief
: Zapolskiy's keep-the-PHY-powered-while-link-active patch is not relevant to walleye: rpm/spm_lvl default 3 (link in Hibern8), nothing sets 0 or 2

Question
: Does 'scsi: ufs: qcom: Keep the PHY powered while the link is active' (2026-12-03) matter for walleye's UFS before step 2, where the root runs from UFS and idles?

Found
: The patch stops ufs_qcom_setup_clocks() powering the PHY off while the link is active (rpm/spm_lvl 0 and 2; fixes 77d2fa54a945; SM8650 stalled 8-11 s after runtime suspend). At int/walleye/proven/v7.3/4 (1beffe6e1dd8) the PHY-off point is ufs-qcom.c:1504, as upstream; ufshcd.c:11213-11218 defaults rpm_lvl and spm_lvl to 3 (device sleep, link Hibern8; table ufshcd.c:239-244); the qcom overrides (level 5) are for SM8550/SM8650 and SA8255P only; topic/ufs-match-android and topic/walleye-ufs, the dts and the command line set neither; no lab script writes them; clock gating puts the link in Hibern8 before clocks go off (ufshcd.c:2072-2086). Step 2's idle runtime suspend (2 s autosuspend) runs at level 3: the link is in Hibern8 when the PHY goes off, the path walleye already runs. Call: not relevant; it applies cleanly to the tag if ever wanted (git apply --check on a scratch copy). Singh's ICE v3 5/6: no effect - msm8998.dtsi has no ICE node, run 35 logged inline encryption disabled. NOT KNOWN YET: whether Hibern8 suspend with the PHY off resumes cleanly on MSM8998 (no runtime-PM state saved in run 35) - step 2 reads /sys/devices/platform/soc/1da4000.ufshc/rpm_lvl, spm_lvl and power/runtime_status.

Sources
: https://patchwork.kernel.org/project/linux-arm-msm/patch/20261203104315.1658784-1-vladimir.zapolskiy@linaro.org/; https://patchwork.kernel.org/project/linux-arm-msm/patch/20261203-qcom_ice_pm_enable-v3-5-86f79ce468b5@oss.qualcomm.com/; docs research lore-2026-12-04-ufs-qcom-phy-link-active; research/walleye-bootimage/2026-12-03-proven-4-run-35/install.log.txt:259-275

About
: walleye-ufs-match-android-z


<a id="lore-2026-12-11-ufs-qcom-multi-gear-v3"></a>
### lore-2026-12-11-ufs-qcom-multi-gear-v3

Date
: 2026-12-11

Brief
: lore: ufs-qcom specified gear support for multi gear scaling v3 (Goriparthi, 3 patches, 2026-12-09); MCQ v4 not ours

Question
: What new lore threads touch our watched subjects since 2026-12-09?

Found
: [PATCH v3 0/3] ufs-qcom: Add specified gear support for multi gear scaling (Giri Prasad Goriparthi, 2026-12-09), reviewed by sashiko-bot. Bears on the gear ufs-match-android picks; not looked at, not tried. Other matches (IPA v2.x for MSM8953/8996, qcom clk pull for v7.5, ufs MCQ v4) are not ours. Fuel gauge v1 already recorded.

Sources
: https://lore.kernel.org/all/?q=s:ufs-qcom+d:20261209..&x=A

About
: walleye-ufs-match-android-z


<a id="walleye-ufs-step-2-needs-osfact-to-carry-out-install-steps"></a>
### walleye-ufs-step-2-needs-osfact-to-carry-out-install-steps

Date
: 2026-12-12

Brief
: UFS step 2 cannot be one command yet: osfact types walleye's install steps (write to system_{other}, boot_{other}, activate) but its plan only RAM-boots; proven-4's init never mounts the card

Question
: Can step 2 (proven-4's composed root on the spare slot, booted from it, one command under the lease) be built from what the lab and osfact have?

Found
: Read on main 4fd75426 with osfact 0.39.2 (bin/install-osfact.sh's pin), no phone touched.
What walleye declares: device.toml [[install.step]] is exactly step 2 - write rootfs to system_{other} via android-dd, write boot to boot_{other} via fastboot, activate {other} via fastboot. osfact's declaration schema (osfact schema --kind declaration, InstallStep) types them: write an output to a place, or activate a slot, by a transport; {other} read at the run.
What osfact can run: the plan (osfact schema --kind install) has three step kinds only - boot-from-ram, push, enter - and enter unpacks the pushed root into a tmpfs (how = chroot or switch-root). No plan step writes a partition, none activates a slot, none enters a root that is a partition, and a plan always starts from a RAM boot. pack reads the RAM plan from [install.connection], [install.root], [install.way_back] (docs decision 2026-11-28-osfact-ram-plan-from-three-install-tables); the declared [[install.step]] rows are read and typed, never carried out. docs' base holds no item for carrying them out (tad q find: android-dd, activate, install.step).
What the lab has: procedures/install-rootfs (the dd from Android, run 2026-11-21), install-boot (flash boot_{other}, set_active, the switch back; run 12, 29 of 29) and rw-write (run 5, 30 of 30) are proven on the phone, but for the old image family: [images.ufs-root-booted-slot-production*], whose own init mounts walleye.root=system_a, on tag int/walleye/ufs-on/v7.3/1, the old Alpine root and the lab key. proven-4's and proven-4-lease's ramdisk init mounts nothing of the card: it raises the gadget and waits for osfact's push; the hand-over is asked from outside (walleye-switch-root ROOT INIT) and the petter reads the lease under --root /mm. So rw-write-on-the-pixel-2.rs cannot run on proven-4 as it is: flashed to boot_{other}, that image never reaches a root by itself.
The lease that step 2 waits on (decision 2026-12-03-ufs-step-2-waits-on-the-host-lease-not-on-a) is kept only by osfact, while a plan runs (run 36: not known yet how a boot is held between plans).
So step 2 as one command needs one of two builds, and neither is a small change of this lab:
(a) osfact carries out what the device declares: plan steps for write-to-place and activate (with the read-back, and never a mark of success), a start from the slot's own boot beside boot-from-ram, and an enter whose root is a partition (mounted, not unpacked), under the lease it already keeps. Step 2 is then osfact install now --plan install-step-2.toml with its --dry-run, and the lab adds the plan, its check lines (rpm_lvl, spm_lvl, power/runtime_status after an idle period, the dnsmasq lease) and a host test that the plan names only system_{other} and boot_{other}. lab-tools' work.
(b) a second install beside osfact in procedures/steps: Install and FlashBoot pointed at proven-4-lease's rootfs.img and boot.img, plus new steps that mount the partition at /mm over the ramdisk's telnet shell, ask the hand-over, keep the lease themselves and read the root's suite - or a new ramdisk init that mounts the card by itself (a new image, QEMU-proven). It repeats osfact's lease, enter and check.
Not built: (b) bends around a relation osfact declares and does not carry out (practice 26); (a) is not this lane's to build.
Not known yet: which root step 2 writes (proven-4's 4e48ad0a, or proven-4-lease's 9693053f, the one the lease needs); whether the card root is mounted rw or read-only under an overlay; whether the write is Android's dd (declared, proven) or our kernel's (the stage go's words: by the rw-write procedure).

About
: walleye-bootimage


<a id="step-2-slot-start-answers"></a>
### step-2-slot-start-answers

Date
: 2026-12-12

Brief
: walleye's answers for lab-tools' osfact-starts-from-the-slot-it-wrote: root, mount, the way to the bootloader, and the keys a device could declare them by

Question
: What lab-tools item osfact-starts-from-the-slot-it-wrote (docs #1332) waits on from walleye: which root step 2 writes; rw or read-only under an overlay; how the booted image is told to reach its bootloader; how a device declares these.

Found
: Read on google-walleye-lab main 598e0eec (device.toml [install*], procedures/steps/src/reboot_tool.rs, cmdline_cut.rs), no phone touched.
(1) The root: proven-4-lease's root repacked with parts/ufs.toml's deadlined ufs-sustained-read (#1926) - decisions 2026-12-12-ufs-step-2-root-write-and-mount and 2026-12-12-ufs-step-2-root-repacked-with-the-deadlined-check. Its boot is proven-4-lease's boot.img: the ramdisk raises the gadget, answers telnet on 172.16.43.1:23 ([install.connection]) and runs the lease petter (--root /mm, lease /run/walleye/lease, [install.lease.proven-4-lease]); so after fastboot reboot onto {other} the declared connection answers as after a RAM boot, and the lease can be kept from that answer. The write is Android's dd ([[install.step]] via android-dd).
(2) Read-only with a tmpfs overlay: the partition mounted ro at a lower dir, a tmpfs upper and work dir, overlayfs at /mm (overlayfs is built in by topic/walleye-ufs), then switch-root into /mm as today ([install.root] how = switch-root, its check unchanged). The first boot from the card writes nothing to it beyond the declared write. The ramdisk has no udev: the partition is found by name from /sys/class/block/*/uevent (PARTNAME=system_{other}), not /dev/disk/by-partlabel.
(3) The way to the bootloader: busybox's reboot bootloader drops its argument (a plain restart would boot {other} again). The lab's static walleye-reboot hands 'bootloader' to reboot(2) RESTART2: pushed over ssh into the root's tmpfs (/tmp of the overlay, nothing on the card), checked by sha256 on the phone, run as /tmp/walleye-reboot --command bootloader (reboot_tool.rs BOOTLOADER_COMMAND, used by the cmdline-cut way back). Then the host: fastboot set_active <Android's slot>, fastboot reboot, back_on adb get-state. Today's [install.way_back] (sysrq b) would restart into {other}: it is right only for RAM boots. If the tool cannot be sent, the way back names the hand step (power + volume-down, set_active, reboot), as cmdline_cut.rs does.
(4) How a device could declare them (a proposal for lab-tools; the keys are osfact's to name): [install.partition_root] - partition = 'system_{other}' (by GPT name), mount = 'ro', overlay = 'tmpfs', overlay_size_mib, path = '/mm', how and check as [install.root]; [install.slot_start] - start = fastboot reboot, the connection [install.connection] with its wait, the lease from its answer; [install.way_back] gains to_bootloader = ['/tmp/walleye-reboot','--command','bootloader'] with tool = {path, sha256} pushed before it, and set_active = the slot the phone came from, before the restart.
Not known yet: whether the ramdisk's busybox mount carries overlay options as given (QEMU proves it before the phone); whether the bootloader's retry count still falls back if the way back fails mid-way (the stage go's bound e relies on it).

About
: walleye-bootimage


<a id="install-steps-plan-read"></a>
### install-steps-plan-read

Date
: 2026-12-12

Brief
: With [install.android], osfact 0.40.0 packs walleye's install-steps.toml (system_{other}, boot_{other}, activate {other}); device.toml's schema pin lpoco-lab 0.60.0 refuses the table, 0.60.5 reads it

Question
: Does osfact 0.40.0 pack a steps plan from walleye's device.toml once it declares [install.android], what does the plan write, and can the table land on today's pins?

Found
: Read on main 8895d7b4 with osfact 0.40.0, proven-4-lease's built parts, --with ufs --image proven-4-lease; no phone touched. Without the table the pack says 'declared steps plan: none'. With [install.android] (stage /data/local/tmp and by_name /dev/block/by-name from the proven write's procedure table; wait 240 = [boot] back_wait; write_wait 600, a bound - the 2026-11-22 write's time was not kept: not known yet) it writes install-steps.toml: three slot steps (rootfs to system_{other} by android-dd, boot to boot_{other} by fastboot, activate {other}), boot image 9cc8c10a (the declared proven-4-lease), way back fastboot reboot. Its dry run (status 0) reads the slot two ways before any write, reads each write back by sha256, sets the slot back before the restart, and names 13 adb/fastboot commands, none an erase, a format or a mark of success. The check is built (walleye-proven-image: steps module, 9 tests on the captured text with mutants, a twelfth check through steps_plan of proven-images.toml; proven-4-lease --strict passes 12 of 12) but NOT LANDED: bin/check-device-toml.sh fails, lpoco-lab 0.60.0 (the release device.toml's first line pins) refuses 'unknown field android'; 0.60.1 and 0.60.3 refuse it too, 0.60.5 reads the file. The change waits, pushed, on branch builder/install-android-table for the mover's lpoco-lab bump. Seen on the way: --pins of the 2026-12-04 pack is refused by apk today (Alpine moved past its versions), so rootfs 9693053f cannot be packed again from the repositories; two packs minutes apart gave two roots (2fa79876, 8b06d486) because a package of ours moved (usr/bin/console-scale), so step 2's root is named by its own pack's sha with that pack's packages file kept as its pin.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-12-12-install-steps-plan/


<a id="step-2-plan-packed"></a>
### step-2-plan-packed

Date
: 2026-12-12

Brief
: UFS step 2 is declared whole and osfact 0.41.0 packs it for proven-4-lease (rootfs 8b06d486): 4 slot steps, a read-only partition root, the way back through the bootloader; never run

Question
: Does osfact 0.41.0 pack UFS step 2 whole from walleye's device.toml for proven-4-lease, what does its dry run list, and what holds the plan a run takes to what was reviewed?

Found
: On the lab, no phone touched. device.toml gained a last [[install.step]] start = {other} via fastboot, [install.partition_root] (system_{other}, /mm, 400 MiB overlay, /sbin/init, [install.root]'s health check, 300 s) and [install.way_back.to_bootloader] ([images.walleye-reboot]'s file and sum fd73925b, /tmp/walleye-reboot --command bootloader); lpoco-lab 0.60.5 reads it. proven-4-lease's parts were repacked with --with ufs --image proven-4-lease into ~/Projects/walleye-build/proven-4-lease/pack (and pack2 with --pins pack/packages: equal): boot.img 9cc8c10a (the declared image), rootfs.img 8b06d486, root.tar.gz 6d8bec42, packages 98bde683; the root's ufs-sustained-read.sh is the lab's deadlined check byte for byte. The 2026-12-04 pack (run 36's root 9693053f) is kept beside it as pack-2026-12-04; the old lease plan still names pack/root.tar.gz, so a rerun of it must name pack-2026-12-04/. The dry run (25 lines, status 0): the slot read two ways before any write; rootfs to system_{other} by Android's dd and boot to boot_{other} by fastboot, each read back by sha256; activate {other}; start from {other}; the lease from the connection's answer; the partition found by PARTNAME, mounted -o ro at /mm.lower, a 400 MiB tmpfs overlay, switch-root /mm /sbin/init; the health check over ssh; the way back: walleye-reboot sent over ssh and checked by sha256, --command bootloader, set_active to the slot it ran from, fastboot reboot, adb get-state. tools/walleye-proven-image --image proven-4-lease --strict passes 12 of 12: the plan must be the reviewed plan key for key and device.toml's for the image, its boot the declared image, its root the row's steps_rootfs_sha256, its tool [images.walleye-reboot]; the built pack's own plan must be that plan over the pack's own two files, each summed, and the pinned osfact's dry run of it the reviewed text; unbuilt is a skip. Two programmer reviews; the second's findings are in. Not known yet: everything the phone would show (the image answering after a start from the slot, busybox mount taking the overlay options, the lease across this hand-over, the suite from the partition root, walleye-reboot sent by osfact reaching the bootloader); lab-tools' two gaps of the item's note stand. Gap: the device manifest has no key for a root's sum, so it stands in tests/host/proven-images.toml.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-12-13-step-2-plan/


<a id="step-2-enter-in-qemu"></a>
### step-2-enter-in-qemu

Date
: 2026-12-13

Brief
: In QEMU, proven-4-lease's own kernel and ramdisk take osfact 0.41.0's partition-root enter: busybox mounts the overlay as sent, OpenRC is reached, system_b's sha256 unchanged

Question
: Before the phone: does boot.img 9cc8c10a's ramdisk take the lines osfact 0.41.0 sends to enter the root on system_{other} - busybox's mount with the overlay's options, the hand-over to /sbin/init - without writing the partition?

Found
: On the lab host, no phone touched, by tools/walleye-enter-qemu (new). QEMU 11.1.2's aarch64 virt board (build/qemu.nix, the lab's nixpkgs pin; TCG, cortex-a72) boots boot.img 9cc8c10a's own kernel (7.3.0-proven-4: virtio, ext4 and overlayfs are built in) and its ramdisk, with rootfs.img 8b06d486 as the GPT partition system_b of a writable virtio disk behind an 8 MiB decoy. The lines are the pinned osfact's (0.41.0) dry run of ~/Projects/walleye-build/proven-4-lease/pack/install-steps.toml (sha256 aa3fc813), {other} = b, sent over the ramdisk's telnet one after the other's answer: the lease line, the enter's six, and before the hand-over the tool's own two reads (the node carrying PARTNAME=system_b; cat /proc/mounts).
Found (pass/): the 8 lines before the hand-over each ended 0. PARTNAME=system_b names one node, vda2; /dev/vda2 is mounted ext4 ro at /mm.lower; tmpfs size=409600k (400 MiB) at /mm.overlay; busybox 1.37.0's mount took -t overlay -o lowerdir=/mm.lower,upperdir=/mm.overlay/upper,workdir=/mm.overlay/work as given (the kernel shows those three options and uuid=on). setsid switch_root /mm /sbin/init went through walleye-switch-root and PID 1's walleye-handover; the console then shows 'OpenRC 0.63.2 is starting up Linux 7.3.0-proven-4 (aarch64)'. system_b's sha256 over its range of the disk is 8b06d486... before the machine started and when it was ended, which is at that first line of the root's init: the read-only ext4 mount and the hand-over wrote nothing. What the root does after its first line is not in the sum, nor a write the machine had not yet put on its disk.
Failing first (made-up-option/): with ,walleye-made-up added to the overlay options the line ends 255, 'mount: mounting overlay on /mm failed: Invalid argument'; the tool stops sending and fails 3 of 4 checks (the partition is still unwritten).
In the first hand try (not kept, no lease sent) the root went on to networking on usb0, dnsmasq, sshd and 'Scheduling lpoco-health after boot', and the petter restarted the machine at 181 s by sysrq: the 180 s window holds after the hand-over, with no watchdog device.
What stands in for the phone, so is NOT shown here: the USB gadget and its cable (QEMU's network card is renamed usb0 by an added /qemu-init, rdinit=, before the image's unchanged /init runs; no file of the ramdisk is replaced; the init waits its 30 s for a UDC first, so telnet answers at about 35 s, not as on the phone); UFS and its GPT (a virtio disk: the node is vda2, not sdaN); the SoC watchdog (none on the board: the petter says so and keeps its deadline); the phone's dtb. Not known yet, the phone's: the image answering after a start from the slot, the lease across the hand-over, the suite from the partition root, walleye-reboot reaching the bootloader; whether osfact itself stops at a failing line as this tool does.
A programmer review's findings are in: the read-only mount is tied to the partition's own node and file system, the mounts are read only from the answer to their read, the hand-over's own answer is not waited on (the shell it was typed in is stopped by it), the check's name says up to where the sum holds.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-12-13-step-2-enter-in-qemu/


<a id="step-2-run-38-root-boots"></a>
### step-2-run-38-root-boots

Date
: 2026-12-13

Brief
: Run 38: our root booted from system_a on the composed base under the lease; writes read back equal, suite report as run 35, back on Android b with no hand

Question
: Step 2 of the UFS stage go: does our root boot from the spare slot's UFS partition, written by Android's dd and fastboot, and does the way back end in Android?

Found
: osfact 0.41.0 install now with pack/install-steps.toml (aa3fc813) ended 0 in 300 s. system_a (rootfs.img 8b06d486, Android's dd) and boot_a (boot.img 9cc8c10a, fastboot) read back equal; set_active a, started from a, telnet answered after 21 s; lease written 5 times; every enter line 0 (system_a by PARTNAME read-only under a 400m tmpfs overlay, switch_root); the root's sshd answered 11.5 s later; the report came on the third check try: 40 checks, 19 pass, 11 skip, 10 fail - ufs-sustained-read, composed-base, kernel-from-proven-list and the proven parts' checks pass; the 10 failing are the same ten as runs 35 and 36 (parts not brought up, and root-has-room's df reading). Way back by walleye-reboot to the bootloader in 6 s, set_active b, Android answered: no hand step. After: slot a not marked successful (retry count 0, not unbootable), slot b successful and active, idle-android pass, system_a and boot_a still their sums after the root ran from system_a. The item's first outcome. Not known yet: the retry count's fall-back on a failed boot (none failed); ramp.log's steps; why the report needed the third try.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-12-13-proven-4-lease-run-38-step-2/


<a id="switch-root-foreground-read"></a>
### switch-root-foreground-read

Date
: 2026-12-13

Brief
: osfact 0.41.2 sends step 2's hand-over in the foreground: in QEMU the image's shim answers 0 and hands over, and ends 2 naming the reason when the root has no init; the reviewed dry run renewed

Question
: What does the pinned osfact send for step 2's hand-over since switch_root runs in the foreground, and what does proven-4-lease's ramdisk answer, with and without the root's init?

Found
: On the lab, no phone touched. osfact 0.41.2's dry run of step 2's packed plan (aa3fc813, unchanged) differs from run 38's in one line, 18: `on the device: switch_root /mm /sbin/init` (was `setsid switch_root /mm /sbin/init > /dev/null 2>&1 &`). In QEMU on proven-4-lease's own kernel and ramdisk (boot.img 9cc8c10a, rootfs.img 8b06d486 as system_b) the line is answered: the image's shim says `walleye-switch-root: asked PID 1 to hand over to /mm /sbin/init` and ends 0, then PID 1 hands over and OpenRC starts; with the root's init removed from the overlay (the tool's own `rm /mm/sbin/init`, --root-init-removed) the line ends 2 with `walleye-switch-root: /mm/sbin/init is not an executable of the root (/mm/sbin/init)`, no init is reached, and the partition's sum is unchanged. tools/walleye-enter-qemu judges that line now (a fifth check: ended 0, or never answered and left to the console; any other status fails with the image's words) and no longer waits for the root's init after a refusal. tools/walleye-proven-image --image proven-4-lease --strict passes 12 of 12 on osfact 0.41.2 with the reviewed dry run renewed from this capture; tests/host/proven-images.toml names the plan in this folder, beside its dry run. The shim's code is unchanged: it already ended 2 with its reason; only its comment named the old line. Not known yet: the line's answer on the phone (whether the telnet shell prints the status before the hand-over stops it; in QEMU it did, three runs).

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-12-13-switch-root-foreground/


<a id="slot-fallback-prepared"></a>
### slot-fallback-prepared

Date
: 2026-12-13

Brief
: The deliberately failed start of the spare slot is one command: step 2's plan without its hand-over, osfact stays, nothing sent, Android within 420 s, flags read before and after; never run

Question
: How is a boot from the spare slot left to fail so that the bootloader's retry count alone brings Android back, as one command, and what do earlier runs already say of that count?

Found
: On the lab, no phone touched. What is: run 38 left slot a written (system_a 8b06d486, boot_a 9cc8c10a), retry count 0, not unbootable, not successful. What earlier runs showed: on this phone set_active gives a slot ONE try (retry count 1, not Qualcomm's 7: research walleye-stage2-forced-way-back-argument-finding; the flags after run 9's set_active), and twice the phone fell back to Android b by itself from an unconfirmed slot a - run 4 after a watchdog reset (a then unbootable yes, retry 0) and run 8 after the debug image's hold - never with the flags read before and after in one run, never on the composed image, never from the image's own end at its window. What osfact takes: step 2's plan without [install.lease], [install.root_connection], [install.partition_root] and [install.way_back.to_bootloader], with after = "stay", is accepted by osfact 0.41.2 (dry run status 0, 15 lines: the same two writes read back, the activation read back, the start, the wait for the image's answer, then `the device stays in the image of the slot written`); a plan split in two (writes and activation, then the start alone) is refused both ways, so the retry count cannot be read between set_active and the start by the host. Built: procedures/slot-fallback-on-the-pixel-2.rs (bin/attended run slot-fallback-on-the-pixel-2), 11 steps: battery; the plan made from the built pack's own plan (procedures/steps/src/slot_fallback.rs fallback_plan), its boot image held to [images.proven-4-lease] and its root to tests/host/proven-images.toml's steps_rootfs_sha256, the pinned osfact's dry run of it held line for line to procedures/steps/fixtures/slot-fallback-dry-run-reviewed.txt; the outcomes said; Android's slot by adb; the flags before in the bootloader (Android's slot must be current, successful, bootable); back to Android; osfact install now of the plan; then nothing sent - tests/host/phone-state.sh looked at every 5 s until Android answers adb, within tries x window + fallback_wait = 1 x 180 + 240 = 420 s; Android on its own slot; the flags after in the bootloader; the verdict (started slot: retry count 0, unbootable yes, successful no; Android's slot current and good). With no lease the image ends its boot at 180 s of uptime (device.toml [images.proven-4-lease]). The way back sends a phone on Android nothing, sets a bootloader back to Android's slot, and otherwise waits the bound before the lab's own way back. Host tests (18, on the flags the phone printed after run 38, after run 9's set_active and in the fallen-back state, on step 2's plan and on stand-in adb, fastboot, osfact and phone-state): pass; the dry run walks 11 steps. Not known yet: that the image's own end at its window is a boot the bootloader counts as failed; the seconds the fall-back takes; whether phone-state sees our gadget between the image's start and its end (a silent tty reads as ours all the same).

About
: walleye-bootimage


<a id="slot-fallback-run-39"></a>
### slot-fallback-run-39

Date
: 2026-12-14

Brief
: Run 39: a failed boot from slot a fell back to Android b by the retry count - Android back by itself 205 s after our image's start, slot a unbootable, retry 0; 11 of 11 steps

Question
: Does a boot from the spare slot that is left to fail come back to Android by the bootloader's retry count alone, with the flags read before and after in one run?

Found
: On the phone, walleye-keeper run 39, item walleye-step-2-fallback-by-retry-count, the one prepared command bin/attended run slot-fallback-on-the-pixel-2 (host test cargo test --locked slot_fallback 18 of 18 and the dry run's 11 steps first). Try 1 (00:15:54 to 00:16:45 +01:00, ~/lab-material/walleye/slot-fallback-20261214-001555/) stopped at step 7 before anything was written: 'osfact: install now needs the device's serial in $WALLEYE_SERIAL' - the procedure does not set the variable device.toml names (serial_env), and the host tests' stand-in osfact does not ask for it; the flags read in check 5 were as run 38 left them; phone back on Android b. Try 2, the same command with WALLEYE_SERIAL set from device.toml [fastboot] serial in the command's environment (00:17:13 to 00:24:33 +01:00, ~/lab-material/walleye/slot-fallback-20261214-001713/): all 11 steps passed, exit 0. Before (slots-before.txt): current b; a retry 0, not successful, not unbootable; b retry 0, successful, bootable. osfact wrote system_a (8b06d486, read back) and boot_a (9cc8c10a, read back), set a active, started it, heard the image answer, stayed. Then nothing was sent: Android answered adb by itself 205 s after our image's start (bound 420 s), our image seen started 1 time of 1 tries, ro.boot.slot_suffix=_b, boot complete, ro.boot.bootreason=watchdog (android-back.txt). After (slots-after.txt): current b; a retry 0, not successful, UNBOOTABLE yes; b retry 0, successful, bootable. verdict.txt: pass. This is the item's first outcome: the stage go's bound (e). After the run: tests/host/phone-state.sh verdict android, idle-android pass. Not known yet: why Android names the boot reason watchdog when the image ended its own boot at its 180 s window (which reset the image's end takes); what the 25 s between the window's end and adb is made of; whether a slot now marked unbootable is started again by a later set_active (run 4 and the runs after it suggest so, not read here). No docs bring-up step names this proof (update-rolls-back's is update-rollback, another proof): no step claimed.

About
: walleye-bootimage


<a id="version-words-moved"></a>
### version-words-moved

Date
: 2026-12-20

Brief
: The 57 live lines that named an osfact release on main 2716f2e7 are kept whole in one file; 51 name none now, 6 are an allowed floor, and a Rust check holds it

Question
: Which osfact release did each live comment, message and check of the lab name, before the lab stopped naming versions outside the pin?

Found
: On main at 2716f2e7, 57 lines in 15 live files (device.toml 19, tests/host 32, parts 2, two Rust files 4) named an osfact release or its tag; each is in lines-on-main-2716f2e7.txt as FILE:LINE: text, and the folder's README says per place which release it was. rhizoid takes a tag name in any file git does not mark rhizoid-records for a second pin (git-rhizoid pins.rs copies), and a bare 'osfact N.N.N' goes stale the same way. 51 lines were reworded. Six stay, allowed with their reason in tests/host/version-words-allowed.toml: the floor proven-1/2/3-image.sh hold as code (the pin at least 0.26.4, the first release with health/suite). One line was code of another kind: tests/host/osfact-install-from-android.sh demanded osfact 0.18.1; the release now stands in its capture, research/osfact/2026-11-30-install-from-android/checked-with.txt. Seen on the way: on the pin (0.42.0) that test's dry run differs from the capture in two lines (the switch_root line is sent in the foreground; the ssh read is quoted otherwise), so following the pin needs a new capture. bin/install-osfact.sh itself holds the bare number, no tool name before it.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-12-20-version-words/


<a id="fallback-on-the-pin"></a>
### fallback-on-the-pin

Date
: 2026-12-20

Brief
: On osfact 0.42.0 the slot fall-back stops at its own dry-run gate (one new line), and pack refuses hand_over = false beside step 2's declared hand-over: one device.toml, one start

Question
: Can slot-fallback-on-the-pixel-2 take a plan osfact 0.42.0 packs from device.toml with a start step hand_over = false, and does the procedure still run on the pin?

Found
: 1. On the pin the procedure does not reach the phone: osfact 0.42.0's dry run of the stripped plan has one line more than the reviewed text (line 9, the tries asked of the bootloader after the activation), so dry_run_is_the_reviewed_one refuses. Safe, and the fall-back cannot be shown again until the reviewed text is renewed. 2. hand_over = false written into the plan's start slot step is accepted by osfact (dry run exit 0, lists 'no hand-over'). 3. hand_over = false written into this lab's device.toml start step is refused by a real pack (exit 2): [install.partition_root] is declared - and [install.way_back.to_bootloader] would be next - because the same [[install.step]] list is step 2's, which hands over. check and pack --dry-run accept it; only the real pack refuses, after about 20 s. So the item's proof ('a plan packed from a device.toml start step with hand_over = false') needs a second declaration: either a file beside device.toml (a copy that drifts; AGENTS.md: everything about the phone is in device.toml) or one made by a program that takes the hand-over's tables out of device.toml - today's stripping moved from the plan to the declaration. The gap is osfact's model: a declaration cannot say two installs of one device (step 2, and its start left to itself). Ways, for lab-tools to choose: pack takes the choice (an option that packs the declared start with no hand-over and leaves the hand-over's tables out of that plan), or the declaration names its installs. Not built here.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-12-20-slot-fallback-on-the-pin/


<a id="step-2-on-the-pin"></a>
### step-2-on-the-pin

Date
: 2026-12-20

Brief
: On osfact 0.42.0 UFS step 2's dry run of the packed plan has 26 lines: the 25 of 0.41.2 and one more, line 9, the tries asked of the bootloader after the activation

Question
: What does the pinned osfact 0.42.0 print for install now --dry-run of step 2's packed plan, and how does it differ from the text tools/walleye-proven-image holds it to?

Found
: osfact 0.42.0 (bin/install-osfact.sh) install now --plan ~/Projects/walleye-build/proven-4-lease/pack/install-steps.toml --dry-run on the lab host: exit 0, nothing on stderr, 26 lines (dry-run.txt). Against 2026-12-13-switch-root-foreground/dry-run.txt (0.41.2, 25 lines) diff says 8a9 and nothing else: line 9, the tries the bootloader gives {other}, said and never judged - three fastboot getvar reads (slot-retry-count, slot-unbootable, slot-successful) after the activation's read back (lab-tools #811). The plan is byte for byte the one of the older folders (cmp). On the reviewed text before the renewal the tool's tests refuse the capture at line 9 (6 of 16 tests of tests/steps.rs fail); with the line taken into src/steps-dry-run-reviewed.txt they pass and walleye-proven-image --image proven-4-lease --strict passes 12 checks. No phone was touched.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-12-20-step-2-on-the-pin/


<a id="charger-built-in"></a>
### charger-built-in

Date
: 2026-12-20

Brief
: Every proven kernel (1-4) builds the PMI8998 charger and RRADC in (=y) through the lab's fragment; the 2026-12-03 finding read the fork's defconfig only. Whether the supply appears: not known yet

Question
: Does the proven kernel lack the charger's drivers, so that a defconfig topic and a new proven tag are what charger-online waits on (item walleye-charger-defconfig-topic)?

Found
: No. Read from what was built, nothing booted. (1) Each proven image's built config, sum-checked against its SHA256SUMS, reads CONFIG_CHARGER_QCOM_SMB2=y and CONFIG_QCOM_SPMI_RRADC=y (built-configs.txt: proven-1 to proven-4). proven-4's System.map holds smb_probe and rradc_probe and its decompressed kernel the two compatible strings (proven-4-kernel.txt). (2) Why: every proven build merges research/walleye-bootimage/2026-12-02-touch-image/walleye-without-rmi4.config over arm64 defconfig (each build-kernel.sh.txt), and that file is build/walleye.config without its three RMI4 lines - its lines 29-30 set the two symbols =y. Research walleye-charger-fg-not-on-the-base-yet, point 1, read the fork's defconfig (true: neither symbol is named there, defconfig-lines.txt) and concluded the proven kernel 'does not take' the fragment; the builds do take it. Its points 2 and 3 (the fuel gauge, the record check) are not re-read here. (3) So the item's proof cannot be made as written: a config check 'failing first on proven/2's config (neither symbol)' passes on proven/2. (4) What charger-online waits on is not the kernel's config: no proven root carries the check (runs 35 and 38's suite reports name no battery or charger test), so whether /sys/class/power_supply/pmi8998-charger appears on a proven kernel is not known yet; item walleye-try-c4 (does the charger probe with the tps61099 supplier, without fw_devlink=permissive) is open on the same question. (5) Made before the premise was read: topic/walleye-charger-defconfig 443eac32cb60 on v7.3, pushed and read back - one commit, both symbols =m at the places savedefconfig gives them (defconfig-lines.txt), checkpatch --strict clean but for the sign-off; upstream-item walleye-charger-defconfig, draft. It is in no list. With the fragment's =y lines it changes nothing in a build; it is the way to retire those two lines (as the touch part retired the RMI4 lines), and then the two modules must be in the image's ramdisk. (6) Found on the way: a trying entry in [lists.proven] that no row of tests/host/proven-images.toml names fails tools/walleye-proven-image for proven-4 (part_topics_fit), and a proven-5 moves [layer.kernel] tag, after which the tool refuses proven-4-lease, the image step 2 and the slot fall-back name.

About
: walleye-bootimage

Material
: research/walleye-bootimage/2026-12-20-charger-built-in/

Supersedes
: walleye-charger-fg-not-on-the-base-yet


<a id="modem-dog-hb-needs-diag"></a>
### modem-dog-hb-needs-diag

Date
: 2026-12-20

Brief
: The modem's DOG_HB ~17 s after up is, by others' measure on msm8998, no DIAG server on the AP: diag-router before the modem; pd-mapper did run, fsg_oem has no partition, UFS not needed

Question
: Read against stock Android: why does walleye's modem die with DOG_HB ~17 s after it is up, what must run before it, and does its proof need UFS first or pd-mapper first?

Found
: Counted from the kept runs (~/lab-material/walleye/modem-boot-*, 16 runs): every run whose dmesg goes past 40 s (12 of them) has the DOG_HB; it comes 16.7 s or 20.7 s after 'now up' (first up 22.6-23.2 s, fault 39.3-43.9 s), and again after recovery. The four runs once called clean (104225, 112433, 120932, 124252) end their dmesg at the 'now up' line, ~22.6 s: they were never watched to 40 s, so 'ran clean before ModemManager' is not known, not measured. The fault is there without ModemManager (151057, 162502), without IPA (five runs), and with wlanmdsp.mbn served or refused: none of those is its cause.
pd-mapper was NOT absent in run 22: qrtr-lookup lists service 64 (servreg locator) on node 1, the AP - the kernel's own (CONFIG_QCOM_PD_MAPPER=y; qcom_q6v5_mss adds the pdm subdev; qcom_pd_mapper.c msm8998_domains = mpss_root_pd, mpss_wlan_pd). Also on the AP: 14 (rmtfs), 4096 (tqftpserv), 49 (ipa). No service 4097 (DIAG) on the AP.
fsg_oem: the phone's by-name table (bootchain-2026-11-19) has only fsc, fsg, modemst1, modemst2 - no partition an fsg_oem_1/2 could map to; AOSP wahoo's file_contexts label the same four only; rmtfs v1.3 has no such name in its table. Others' mainline rmtfs rejects the same opens. What stock rmt_storage answers is not known yet (no Pixel 2 logcat found). The ramdisk's /rmtfs files are the dd copies of the phone's own four partitions (modem-2026-11-19, read-only -r shadow): the copy is whole against what the phone has, so the modem's proof does not need UFS on the base.
Stock Android (AOSP wahoo init.hardware.rc): qseecomd on init; ADSP and SLPI booted on late-fs (boot_adsp, boot_slpi) before the modem; time_daemon; IPA firmware by 'echo 1 > /dev/ipa' once qseecomd's listeners are registered; class core in order per_mgr (pm-service, which opens /dev/subsys_modem), rmt_storage, tftp_server, pd_mapper. tftp's /readwrite is /persist/rfs/msm/mpss (persistent; server_check.txt removed at boot), so mcfg.tmp, server_check.txt and ota_firewall/ruleset live on /persist; nothing open pre-creates ota_firewall.
Others, same symptom: Bjorn Andersson 2019 on msm8998 - the same dog_hb.c:266 line, 'this version of the modem firmware requires diag to be present. So after launching diag-router the modem is up and running' (ADSP was up and it still starved; a clock patch changed nothing). msm8998-mainline issues 15 and 28 (OnePlus 5): 16.04 s after each up, 'keeps crashing unless diag-router is ran'. pmaports' msm8998 SoC package enables diag-router at boot, before rmtfs. porthole's taimen (Pixel 2 XL) notes: without diag-router the diag task starves and dog_hb kills every ~19 s; IPA order measured both ways, same cadence; they make ota_firewall/ruleset on tmpfs each boot.
tqftpserv: our pin 408ca1ed (2025-08-01) predates issue 38 (short writes mishandled, a modem crash on qcm6490) and commit b3f1bf4 (zero tsize/seek in OACK); the mcfg.tmp WRQ/stat loop (9-19 times a run) may be that, and is reported harmless elsewhere - not tied to DOG_HB by any source.
Not known yet: that diag-router ends the fault on walleye (nothing was run); which transport this firmware's diag uses (QRTR service 4097 or the rpmsg DIAG channels, which need RPMSG_CHAR and udev); which task starves (the address changes per boot); why 16.7 or 20.7 s; whether the mcfg.tmp loop ends once diag is served.

Sources
: lkml-bjorn-msm8998-diag-2019,msm8998-mainline-issue-15,msm8998-mainline-issue-28,porthole-pmaports-taimen-modem-bringup,linux-msm-diag,aosp-wahoo-init-hardware-rc,walleye-stock-vendor-dump-rfs,tqftpserv-issue-38,ath10k-list-2024-fsg-oem

About
: modem-calls

Supersedes
: walleye-modem-run-22-last-words


<a id="walleye-ufs-gear-per-opp-not-relevant"></a>
### walleye-ufs-gear-per-opp-not-relevant

Date
: 2026-12-20

Brief
: ufs-qcom gear-per-OPP (v2, v3 on lore) changes only the OPP path walleye does not use: not relevant now, not carried; the legacy freq-table decision holds

Question
: Does the ufs-qcom series 'Add specified gear support for multi gear scaling' (v2 1/3) change the ufs_qcom_freq_to_gear_speed path that research walleye-ufs-opp-g3-needs-201mhz found, and does decision 2026-11-26-walleye-ufs-stays-on-the-legacy-freq-table still hold: adopt it, or not relevant?

Found
: Read from lore (both threads as mbox, 2026-12-20): v2 of 2026-12-02 and v3 of 2026-12-09, three patches; v3 differs from v2 in 1/3 only by declaration order and authorship (Ziqi Chen). Patch 1/3 touches exactly the function the earlier research read, and only below its 'if (!hba->use_pm_opp) return gear' guard: it looks up the OPP of the frequency, reads its opp-level as the HS gear, returns it when set and not above the card's max rx gear, and otherwise falls to the old core_clk_unipro switch (403 MHz G5, 300 G4, 201.5 G3, 150/100 G2, 75/37.5 G1) unchanged. 2/3 and 3/3 give hamoa opp-level 1/3/5 and talos 1/1/3. Checked in a mainline tree (~/kernel-send): hamoa's opp-150000000 has core_clk_unipro 150 MHz, so the series itself declares G3 at a 150 MHz unipro clock there, while talos gives G1 at 150 MHz and G3 at 300 MHz: the clock-to-gear relation is per platform, which is the series' reason. For walleye: (1) msm8998's ufshc has freq-table-hz and no operating-points-v2 (msm8998.dtsi line 1040), so use_pm_opp is false and none of the changed lines run; the legacy path's behaviour is the measured one (run 10: idle HS-G1 at 50 MHz, HS-G3 two lanes at 200 MHz core under load, reads rc=0). Carrying the series changes nothing on the phone. (2) What it changes is the reason of the decision's rejected way (a): with it, an msm8998 OPP table could name G3 at its top point (200 MHz core, 150 MHz unipro) by opp-level = <3> in the dts, with no per-SoC driver change; and that the PHY carries G3 at those clocks is no longer unmeasured, run 10 measured it on the legacy path. (3) It is not merged and not acked: the only human replies are style and sign-off on v2; sashiko-bot's finding on v3 1/3 stands unanswered - opp-level is the OPP core's performance level, _set_opp() applies it to the device's power domain after required-opps, so a raw gear number 1..5 may be voted as the domain's performance state, and the binding does not say opp-level means gear here; a second finding: a level of 0 is not rejected. Whether that vote matters on msm8998 (power-domains = gcc UFS_GDSC, no required-opps, no rpmpd parent read) is not known yet. Verdict: NOT RELEVANT now, not adopted, no topic carries it. Decision 2026-11-26-walleye-ufs-stays-on-the-legacy-freq-table holds as written: an OPP table gains walleye nothing the legacy path lacks (it already idles at G1 and loads at G3), and the mechanism that would allow it is unmerged with an open finding on its use of opp-level. To read again only if the series lands in mainline: then an msm8998 operating-points-v2 table with gear levels becomes an upstream candidate for the upstreams lane (it would move msm8998 off the deprecated freq-table-hz), measured against run 10; the drift round's lore watch (research lore-2026-12-11-ufs-qcom-multi-gear-v3) already sees a v4 or a merge.

Sources
: lore-ufs-qcom-gear-per-opp-v2,lore-ufs-qcom-gear-per-opp-v3

About
: walleye-ufs-match-android-z


<a id="modem-diag-router-run"></a>
### modem-diag-router-run

Date
: 2026-12-20

Brief
: Run modem-boot-20261220-142459 with diag-router: outcome 2 - DOG_HB stays (43 s, 85 s) while diag-router runs and the AP serves QRTR 4097; it logged 'unsupported control packet: 28'

Question
: With diag-router started before the modem (image 02be1bdc, ramdisk 04cc37c1), does the modem's DOG_HB end - and if not, did diag-router see the modem?

Found
: MEASURED, keeper run of 2026-12-20 14:24-14:30, bin/attended run modem-boot-on-the-pixel-2, 26 of 26 steps pass, image [images.modem-defconfig] sha256 02be1bdc (checked before the boot), RAM boot only, nothing flashed; files in ~/lab-material/walleye/modem-boot-20261220-142459 (verdict.txt, read.txt, dmesg.txt, daemon-logs.txt, modem-up.txt). Verdict: remoteproc modem CRASHED, read at 90 s of the 180 s. dmesg: modem up 27.23 s, 'fatal error received: dog_hb.c:266:[dog_hb]:DOG_HB detects starvation of task 0x7b057510' at 43.26 s (16 s after up, as before); recovered, up again 44.66 s, the same DOG_HB (same task 0x7b057510) at 84.67 s - 40 s after the second up, not 16. Two fatal lines in the read. diag-router: runs at the read (---daemons: qrtr-ns, diag-router, tqftpserv, rmtfs all run), so not outcome 4. Its whole log, three lines: 'cannot open device folder /dev/ffs-diag: No such file or directory'; '[modem] mask: FEATURE_MASK_SUPPORT DIAG_MASTER_SETS_COMMON_MASK LOG_ON_DEMAND REQ_RSP APPS_HDLC_ENCODE STM PERIPHERAL-BUFFERING MASK-CENTERALIZATION SOCKETS (0x6ef7)'; '[modem] unsupported control packet: 28'. So the modem connected to it over QRTR and sent its feature mask: the firmware's diag IS on QRTR, not outcome 3. qrtr-lookup: 24 services; service 4097 served on node 1 (the AP) 18 times - MODEM, LPASS, WCNSS, SENSORS, CDSP, WDSP, each CNTL/DATA/DCI; also node 0: 66 service registry notification, 43 subsystem control; node 1: 14 rmtfs, 49 IPA control, 4096 TFTP, 64 service registry locator. No NAS 3, WDS 1, voice 9, no services 2 and 21 (modem-up-check: modem-qrtr-services fail). tqftpserv: 'failed to open mcfg.tmp', ota_firewall/ruleset now read ('END OF TRANSFER') and written - no longer refused - and mcfg.tmp read/written in a loop as in run 11. mmcli -L: No modems were found; qmicli ids: an error (1 line, kept private). Way back: fastboot reboot, Android after 30 s; card (6 disks, system_a), boot chain and both slots' flags equal before and after. This is the go's outcome 2: diag-router serves over QRTR and the firmware wants more. NOT KNOWN YET (not measured): what control packet 28 is and whether leaving it unanswered starves the task; whether the absent /dev/ffs-diag matters; why the second DOG_HB took 40 s; which task 0x7b057510 is. INFERRED only: the longer second interval may be diag-router already connected at the second start.

About
: modem-calls
