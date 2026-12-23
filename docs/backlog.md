<!-- Generated from data/ by tad. Do not edit by hand. -->

# Backlog

<a id="android-reference-walleye"></a>
### Measure Android on the Pixel 2 before anything is flashed

Status
: in-progress

Note
: Measured read-only 2026-11-17 (research android-reference-walleye-measured): build, sensors, battery, boot time, audio config. Left: sleep current (needs a meter, radios stated), audio levels (tone source and microphone), boot time from power on

Opened
: 2026-11-17


<a id="walleye-dtbo-overlay-id"></a>
### Find out which dtbo overlay id walleye's bootloader needs before a mainline kernel boots

Status
: done

Note
: Answered by research walleye-dtbo-overlay-id-how-it-stands: id 0x1bc rev 3; follow-up walleye-dtbo-minimal-try

Opened
: 2026-11-17

Needs
: research

Proof
: A research row says whether the bootloader needs the dtbo overlay to boot a mainline dtb, and so whether the vendor-overlay nodes in the dmesg can be dropped

Rank
: 8


<a id="walleye-usb-uart-cable"></a>
### USB-C debug UART cable for walleye (no display): decide on 'fastboot oem uart enable' first

Status
: open

Note
: pmOS wiki lists the Android Debug Cable as tested with walleye. The oem command's effect (RAM flag or persistent) is not known, so it counts as a change to the phone: a decision first. Needs the author's hands for the cable. Research: google-walleye-how-others-booted.

Opened
: 2026-11-17


<a id="walleye-kernel-dts"></a>
### Build v7.3 with a minimal msm8998-google-walleye.dts

Status
: done

Note
: Built 2026-11-17: dt/msm8998-google-walleye.dts (lab PR 3) + v7.3 + build/walleye.config; counted: dtb builds, no dtc warning at W=1 from our file, msm-id 292/131073 (0x124/0x20001), 0 bootargs/stdout-path, Image.gz 15038692 bytes. Run: build/build-kernel.sh via oco-agent. Next: the keeper's one fastboot boot; UFS/display/touch stay off.

Opened
: 2026-11-17

Proof
: make qcom/msm8998-google-walleye.dtb builds with no dtc warning from our nodes, the dtb holds msm-id 0x124/0x20001 and no /chosen/bootargs, and Image.gz builds (test to write in lab-tools: walleye-dtb-check)


<a id="walleye-initramfs-usb-gadget"></a>
### Initramfs that brings up a USB gadget (ACM console + RNDIS/ECM) and telnet/ssh on 172.16.42.1

Status
: done

Note
: Done: the gadget initramfs works on our own kernel (first light y2, lab PR 152); the console reliability is walleye-shell-reliable.

Opened
: 2026-11-17

Proof
: In QEMU aarch64 with dummy_hcd the initramfs creates the gadget and answers on its address (test: walleye-initramfs-gadget-qemu)


<a id="walleye-debug-without-display"></a>
### Reach a hung or crashed walleye without a display: warm reset, pstore, UART

Status
: open

Note
: ramoops at 0xa1810000/0x200000, qcom_wdt.arm_on_probe=1, watchdog.open_timeout=300, reboot=w (porthole); the Pixel debug cable is not in the lab.

Blocked by
: walleye-get-uart-setup

Opened
: 2026-11-17

Needs
: phone

Proof
: after a deliberate panic the next boot lets the keeper read the panic log from /sys/fs/pstore (test: walleye-pstore-panic)

Rank
: 35


<a id="walleye-ufs-readonly"></a>
### UFS probes and the partitions are listed, read-only

Status
: done

Note
: built: images-z11 (research walleye-z11-built); try queued as walleye-try-z11; the item's proof (walleye-ufs-lsblk) is measured by that try

Blocked by
: walleye-dmesg-clean

Opened
: 2026-11-17

Needs
: build

Proof
: lsblk in the initramfs lists the UFS LUNs and by-name partitions without a write (test: walleye-ufs-lsblk)

Rank
: 4


<a id="walleye-bootimage"></a>
### Boot image: header v0, base 0, kernel 0x8000, ramdisk 0x1000000, tags 0x100, page 4096, dtb appended

Status
: done

Note
: Done: the v0 boot image with the control's header offsets is what every working image uses; the stock header was read from LineageOS's official boot.img (lab research walleye-stock-ids-recorded) and our images boot from fastboot boot (first light, PR 152).

Waits
: walleye's stock boot.img header (android-reference-walleye) to confirm the offsets

Opened
: 2026-11-17

Proof
: unpack_bootimg of the result shows the offsets and cmdline, the dtb is inside the kernel blob, size is under the phone's max-download-size (test: walleye-bootimg-unpack)


<a id="walleye-load-error-why"></a>
### What the Pixel 2's bootloader dislikes in our boot image (Load Error), found from public sources, then the image variants to try

Status
: done

Note
: Answered: research walleye-load-error-how-it-stands, decision 2026-11-17-walleye-load-error-control-first; steps walleye-loaderror-* (stock-ids, variants-build, control, variants-try, dtbo-stub).

Opened
: 2026-11-17

Needs
: research

Proof
: a recommended image recipe, each step cited, and the next 2-3 variants to build (research row), consistent with the tries recorded in walleye-first-fastboot-boot-tries*


<a id="walleye-loaderror-stock-ids"></a>
### Read walleye's stock boot header and dtb ids (qcom,board-id, pmic-id, msm-id) from a public LineageOS walleye build, host only

Status
: done

Note
: Recorded in research walleye-stock-ids-recorded; control image at ~/Projects/walleye-build/control/boot.img (sha256 48dbc55c...7468), dtbo.img beside it (fb09009b...b8f6).

Opened
: 2026-11-17

Needs
: build

Proof
: walleye-stock-ids-recorded: research row naming the header fields and the dtb's board-id/pmic-id/msm-id, each with the file hash


<a id="walleye-loaderror-variants-build"></a>
### Build variants e,f: blueline recipe (second 0, os word 0) and e plus the stock board-id/pmic-id in the dts; check-bootimg counts both

Status
: done

Note
: Built, lab PR 6 on main: ~/Projects/walleye-build/images/boot-e.img 112ab284...2daf and boot-f.img 7a42e5bd...461a (sha256 in images/SHA256SUMS; a-d unchanged). e = a with the command line cut to earlycon+console (second_offset 0 is a no-op: mkbootimg already writes second 0); f = e + qcom,board-id <8 0> (stock has none). os word 0.

Opened
: 2026-11-17

Needs
: build

Proof
: check-bootimg.sh passes for e and f and counts board-id/pmic-id in f


<a id="walleye-loaderror-control"></a>
### Control try: fastboot boot of a public walleye stock-format image (LineageOS recovery or TWRP) with devlab's before/after slot report

Status
: done

Note
: proven by research walleye-control-e-f-tries: control, e and f all Load Error, flags unchanged

Opened
: 2026-11-17

Needs
: phone

Proof
: walleye-fastboot-boot-control: devlab report shows the phone left fastboot (18d1:4ee0 gone for 90 s polls) or Load Error, recorded either way as a research row


<a id="walleye-loaderror-variants-try"></a>
### Try e then f (one at a time) with fastboot boot, after the control, with before/after slot report

Status
: done

Note
: proven by research walleye-control-e-f-tries: control, e and f all Load Error, flags unchanged

Opened
: 2026-11-17

Needs
: phone

Proof
: walleye-fastboot-boot-variants: each image's outcome recorded as research; success is a USB id other than 18d1:4ee0 appearing (our gadget) for e or f


<a id="walleye-loaderror-dtbo-stub"></a>
### dtbo_b stub with overlay id for walleye - only if the control boots and e,f still end in Load Error

Status
: done

Note
: Not needed: no dtbo write was ever required; the bootloader accepts our images (first light).

Waits
: the author's word (a write to the phone)

Opened
: 2026-11-17

Needs
: phone

Proof
: walleye-dtbo-stub-boot: after the stub, fastboot boot of e or f leaves fastboot; stock dtbo flashed back and its hash equals the one from the zip


<a id="walleye-first-fastboot-boot"></a>
### First fastboot boot of the walleye kernel: the phone leaves fastboot and its gadget answers

Status
: done

Note
: Done: first light (lab PR 152): our own kernel and device tree boot to USB (1d6b:0104, /dev/ttyACM0) from fastboot boot, nothing written. Remaining questions live in their own items.

Waits
: walleye-boot-refused-why (research), walleye-control-on-slot-a

Opened
: 2026-11-17

Needs
: phone

Proof
: lsusb on the host shows the gadget within 60 s of fastboot boot and ssh/telnet to 172.16.42.1 answers (test: walleye-gadget-up)


<a id="walleye-bootstrap-method"></a>
### The best-known way to bootstrap an Android phone to mainline almost from zero, compared with what the walleye lane did

Status
: done

Note
: Done 2026-11-17: research walleye-bootstrap-method-how-it-stands, decision 2026-11-17-walleye-vendor-kernel-first; next walleye-vendor-gadget-image, walleye-gadget-up-check, then walleye-vendor-gadget-try.

Opened
: 2026-11-17

Needs
: research

Proof
: a research row with sources, a comparison, a decision with what was rejected: landed


<a id="walleye-scripts-call-bringup"></a>
### walleye's build and check scripts become calls to bringup

Status
: open

Note
: build-bisect, check-bisect and build-pk456 are gone (walleye-use-lpoco-bisect: series files reproduce the 35 recorded images). 2026-12-23, walleye-lab-cleanup landing 9: build-all, build-bootimg and check-bootimg went with the first images (in git history). What still packs a boot image with its own mkbootimg lines: build-pmic-wdt-v1.sh and build-upstream-dts-image.sh; build-initramfs.sh remains (the cleanup's inventory moves it to lab-tools). The series do not run the UFS gate: see build/README.md.

Waits
: bringup-image-swap

Opened
: 2026-11-17


<a id="walleye-control-on-slot-a"></a>
### The control boot.img again with slot a active (the state of the very first tries)

Status
: done

Note
: proven by devlab's before/after slot report and fastboot text: control refused (Load Error) on slot a; phone back on b

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: phone

Proof
: devlab's before/after slot report and the phone's full fastboot text for the control on slot a; then the phone back to current b, a recoverable

Rank
: 1


<a id="walleye-load-error-first-state"></a>
### Restore the first state: boot Android on slot a to completion, adb reboot bootloader, control once

Status
: done

Note
: proven by devlab fastboot state: control accepted from restored first state (walleye-first-state-control-accepted); after the author's power-cycle Android booted on slot a, adb reboot bootloader, fastboot reachable, slot a active and successful

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: phone

Proof
: devlab's before/after slot report (a successful yes before the try) and the fastboot text of the control try, accepted (phone leaves fastboot) or refused; the phone back on a bootable slot

Rank
: 1


<a id="walleye-load-error-restart-host"></a>
### If refused: cold restart, then the same try on the same slot, with host checks

Status
: done

Note
: Not needed: the Load Error was the slot state after repeated refusals (set-active metadata fixes it); the host restart for the host's own modules was the lab reboot into 7.3.4, done by the author.

Blocked by
: walleye-load-error-first-state

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: phone

Proof
: devlab's before/after slot report and the fastboot text of one control try after the cold restart, with the fastboot version and port in the log; the phone back on its start slot


<a id="walleye-load-error-uart"></a>
### Read the bootloader's own reason for Load Error over the Android Debug Cable (UART)

Status
: done

Note
: Superseded: the Load Error was the slot state after refusals (set-active metadata), not a reason for UART; the UART cable stays under walleye-get-uart-setup.

Waits
: the author's debug cable

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: phone

Proof
: a captured serial log of one refused control try that names the failing step (LoadImageAndAuth, dtbo, vbmeta or other), attached to a research row


<a id="walleye-boot-refused-why"></a>
### Why the Pixel 2's bootloader refuses even LineageOS's official boot.img from memory (Load Error), and what makes fastboot boot work on it

Status
: done

Note
: Answered in research walleye-boot-refused-why-how-it-stands and decision walleye-load-error-vector; next phone items: walleye-load-error-first-state, then walleye-load-error-restart-host, walleye-load-error-uart

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: research

Proof
: a research row naming the cause or the ranked causes with sources, and the next experiments each with its way back; consistent with the tries in walleye-control-e-f-tries


<a id="walleye-own-images-first-state"></a>
### Our images e, then b, by fastboot boot from the first state (Android booted on slot a, then adb reboot bootloader)

Status
: done

Note
: proven by devlab fastboot boot now: e and b accepted from the first state, neither started, slot flags unchanged; see walleye-own-images-e-b-first-state

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: phone

Proof
: devlab's before/after slot report and the phone's full fastboot text for each; lsusb polling (by the manifest serial, not VID:PID: surya's gadget 18d1:d001 is on the same host) shows whether a Linux gadget of ours appears (lsusb on the host within 60 s, 172.16.42.1 answering: test walleye-gadget-up)

Rank
: 1


<a id="walleye-vendor-gadget-try"></a>
### fastboot boot the repacked control from the first state; does the gadget answer?

Status
: done

Note
: Superseded by the bisect of the bring-up (gadget4 idle init ran, gadget5a ok, 5b panics at the ncm step): see research 2026-11-17-walleye-vendor-gadget5-bisect and walleye-try-ncm-split.

Blocked by
: walleye-vendor-gadget-image,walleye-gadget-up-check

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: phone

Proof
: walleye-gadget-up passes (phone enumerates by serial, 172.16.43.1 answers) and the slot report shows what changed


<a id="walleye-vendor-kernel-facts"></a>
### From the running vendor kernel, read the facts our dts guesses (read-only)

Status
: done

Note
: read from the running vendor kernel; see research walleye-vendor-kernel-facts-s1-panic

Blocked by
: walleye-vendor-gadget-try

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: phone

Proof
: a research row walleye-vendor-kernel-facts with cmdline, ramoops region and ids, checked against the dts (test: walleye-gadget-up passes during the read)


<a id="walleye-try-g-43"></a>
### Try image g (e at 172.16.43.1) by fastboot boot

Status
: done

Note
: Not needed: the vendor kernel ran with our ramdisk (research walleye-vendor-kernel-facts-s1-panic); mainline images g/h wait until the vendor-kernel gadget (walleye-try-vendor-gadget2) gives a shell and the facts. Closed by the coordinator 2026-11-17.

About
: walleye-initramfs-usb-gadget

Opened
: 2026-11-17

Needs
: phone

Proof
: walleye-gadget-up: after devlab fastboot boot now IMAGE the phone leaves fastboot, lsusb shows our gadget (1d6b:0104, walleye-first-boot) within 60 s and 172.16.43.1 answers ping and telnet; devlab's before/after slot report and the fastboot text kept


<a id="walleye-try-h-43"></a>
### Try image h (b at 172.16.43.1) by fastboot boot

Status
: done

Note
: Not needed: the vendor kernel ran with our ramdisk (research walleye-vendor-kernel-facts-s1-panic); mainline images g/h wait until the vendor-kernel gadget (walleye-try-vendor-gadget2) gives a shell and the facts. Closed by the coordinator 2026-11-17.

Blocked by
: walleye-try-g-43

About
: walleye-initramfs-usb-gadget

Opened
: 2026-11-17

Needs
: phone

Proof
: walleye-gadget-up: after devlab fastboot boot now IMAGE the phone leaves fastboot, lsusb shows our gadget (1d6b:0104, walleye-first-boot) within 60 s and 172.16.43.1 answers ping and telnet; devlab's before/after slot report and the fastboot text kept


<a id="walleye-initramfs-address-43"></a>
### walleye's gadget initramfs answers on 172.16.43.1, not surya's 172.16.42.1

Status
: done

Note
: Landed google-walleye-lab #8, #9 (main 4eb1a74). g=e, h=b, i=f with the ramdisk built NET=43; check-bootimg 22 ok each; a-f sha256 identical to before; QEMU selftest PASS at 42 and 43. Tries queued: walleye-try-g-43, walleye-try-h-43.

About
: walleye-initramfs-usb-gadget

Opened
: 2026-11-17

Needs
: build

Proof
: images g and h (e and b with the initramfs address changed, nothing else) built, checked by the same check-bootimg, SHA256SUMS updated; images a-f byte-identical to before


<a id="walleye-bisect-stock-to-ours"></a>
### Bisect from the accepted control to our image: stock kernel+dtb with our initramfs, then one part of ours at a time

Status
: done

Note
: Built and checked on the lab (google-walleye-lab #10, main 01f9138): ~/Projects/walleye-build/bisect/boot-s{0,0n,1,2,3}.img, SHA256SUMS there. s1 ramdisk=ours (172.16.43.1) 3f658748...; s2 kernel=ours as lz4 frame 0bb339b4...; s3 dtb=ours 14d95ef5...; extras s0 (stock parts repacked with footer, 859f0153...; differs from the control in 53 bytes: header id + footer digest) and s0n (no footer/padding, the shape of a-i, 46b575c7...). Try order for the keeper: s0n or s0 first only if the tool chain is in doubt, then s1, s2, s3. Differences stock vs ours: see build/README.md in the lab (no AVB footer/32 MiB pad, os word 0 vs 15.0.0/2026-11, gzip vs lz4 frame kernel, 51 KB dtb with no bootargs vs 376 KB with, cmdline, gzip vs xz ramdisk).

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: build

Proof
: images s1..s3 built by a script from control/boot.img's own parts (unpack_bootimg) with exactly one part swapped each, check-bootimg ok, hashes in SHA256SUMS; the keeper's tries then show which swap makes the bootloader stop at 'Booting OKAY'


<a id="walleye-try-bisect-s1"></a>
### Try bisect image s1 (ramdisk = ours) by fastboot boot from the first state

Status
: done

Note
: no start, fell back to a; see walleye-try-s1-s2-s3

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: phone

Proof
: walleye-gadget-up for s1; for s2, s3, s0n: the phone leaves fastboot (starts) or stays at 'Booting OKAY', recorded


<a id="walleye-try-bisect-s2"></a>
### Try bisect image s2 (kernel = ours (lz4 frame)) by fastboot boot from the first state

Status
: done

Note
: no start, fell back to a

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: phone

Proof
: walleye-gadget-up for s1; for s2, s3, s0n: the phone leaves fastboot (starts) or stays at 'Booting OKAY', recorded


<a id="walleye-try-bisect-s3"></a>
### Try bisect image s3 (dtb = ours) by fastboot boot from the first state

Status
: done

Note
: accepted, not started, stays in fastboot

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: phone

Proof
: walleye-gadget-up for s1; for s2, s3, s0n: the phone leaves fastboot (starts) or stays at 'Booting OKAY', recorded


<a id="walleye-try-bisect-s0n"></a>
### Try bisect image s0n (stock parts without AVB footer (control of the footer)) by fastboot boot from the first state

Status
: done

Note
: proven by s0n: left fastboot after 12 s, then off USB, same as s0; no writes

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: phone

Proof
: walleye-gadget-up for s1; for s2, s3, s0n: the phone leaves fastboot (starts) or stays at 'Booting OKAY', recorded


<a id="walleye-vendor-gadget-image"></a>
### Repack the control boot.img with our gadget initramfs (kernel, dtb, cmdline untouched)

Status
: done

Note
: Done: ~/Projects/walleye-build/images/vendor-gadget.img (= bisect s1), sha256 3f6587480d1f53fde918de8ebeef67641245e4ee7cbf9704e787075314f3b4e4, 44 bisect checks ok (lab #10, #11). Control header, os word 15.0.0/2026-11, cmdline and AVB footer kept; ramdisk ours at 172.16.43.1 (gzip). Next: walleye-vendor-gadget-try.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: build

Proof
: check-bootimg counts the repack: kernel/dtb/cmdline/offsets byte-equal to the control, ramdisk is ours (test: walleye-vendor-gadget-image-built)


<a id="walleye-gadget-up-check"></a>
### Write the failing check walleye-gadget-up in the lab's tests/health

Status
: done

Note
: Done: google-walleye-lab tests/host/gadget-up.sh (host-side: the phone cannot run it; GADGET_WAIT=90 waits). Finds the gadget by our strings (serial walleye-first-boot, product 'Pixel 2 walleye (mainline)'), not VID:PID nor the fastboot serial; then ping and telnet on the manifest address. Run with the phone in fastboot: 'fail ... no USB device with our gadget strings', exit 1.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: build

Proof
: the check exists in google-walleye-lab/tests/health, runs, and fails with the phone in fastboot (test: walleye-gadget-up)


<a id="walleye-vendor-gadget-v2"></a>
### A gadget initramfs the vendor 4.4.302 kernel can run: gzip, aarch64, NCM, mknod, init that never exits (image vendor-gadget2)

Status
: done

Note
: Built and landed: google-walleye-lab a41a721 (PR 12), build/build-vendor-gadget.sh; image ~/Projects/walleye-build/images/vendor-gadget2.img sha256 9c0a8946cb65dc46311d6efc87da6393c152e3878d148bc773cc360180806ea4, ramdisk initramfs-vendor.cpio.xz 67c3d77915c4cd3e0c274444984c18f136278a196cf1cdbe6d0da29801ff9f91; 10 checks ok. Try queued as walleye-try-vendor-gadget2.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: build

Proof
: vendor-gadget2.img = the control with only the ramdisk swapped (header, AVB footer, 32 MiB as vendor-gadget.img), check-bisect ok; the ramdisk is a gzip cpio of aarch64 binaries (file/readelf shown); then the keeper's try shows walleye-gadget-up (tests/host/gadget-up.sh) or, failing that, a new bootreason


<a id="walleye-try-vendor-gadget2"></a>
### Try vendor-gadget2.img (the control with an xz gadget ramdisk) by fastboot boot from the first state

Status
: done

Note
: Superseded by walleye-try-vendor-gadget3: the same image without the self-reboot timer (decision walleye-try-returns-without-hands). Never tried.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: phone

Proof
: walleye-gadget-up (tests/host/gadget-up.sh, GADGET_WAIT=90): a USB device with our strings enumerates and 172.16.43.1 answers ping and telnet; else record the bootreason

Rank
: 2


<a id="walleye-vendor-gadget3-selfreboot"></a>
### vendor-gadget3: vendor-gadget2 plus a self-reboot timer (240 s, cancelled by /tmp/hold) and a way for the shell to reboot (sysrq b)

Status
: done

Note
: Done, landed google-walleye-lab 0f14a92 (PR 13): build/build-vendor-gadget3.sh, 14 checks ok (ramdisk differs from vendor-gadget2's only in /init; timer line, kmsg node, AVB verify). Stock config: CONFIG_MAGIC_SYSRQ=y, default enable 0x1, PSTORE_RAM y. Init: kmsg marker before the first mount; timer 'sleep 240; skip if /tmp/hold; reboot -f; sysrq b'. a-i, s0-s3, vendor-gadget/2 sums unchanged (checked). Try: walleye-try-vendor-gadget3.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: build

Proof
: vendor-gadget3.img = vendor-gadget2 with only the ramdisk's init changed; check script ok; the init's timer and /tmp/hold shown by sh -n and unpacking the ramdisk; hashes in SHA256SUMS; the keeper's try then returns without hands or answers gadget-up


<a id="walleye-try-vendor-gadget3"></a>
### Try vendor-gadget3.img (vendor-gadget2 plus a 240 s self-reboot) by fastboot boot from the first state

Status
: done

Note
: Third try done, watcher alive: kernel_panic before any gadget strings (research walleye-gadget3-third-try). Next: a kmsg-only init build (builder), then try it.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: phone

Proof
: walleye-gadget-up (tests/host/gadget-up.sh, GADGET_WAIT=90): a USB device with our strings enumerates and 172.16.43.1 answers ping and telnet; and without hands the phone is back in fastboot or Android within ~300 s of the boot (or kept up with touch /tmp/hold over telnet); else record the bootreason

Rank
: 1


<a id="walleye-panic-60s-why"></a>
### Why the vendor 4.4.302 kernel panics about 60 s after fastboot boot with our ramdisk, and how to read the panic text

Status
: done

Note
: Facts in the lab base: research walleye-vendor-kernel-facts-s1-panic (config.gz facts, ramoops 0xa1100000 2 MiB, encryption), the tries of vendor-gadget (gzip, no /init), gadget2/3 (xz): kernel_panic ~74-107 s after fastboot boot, no gadget of ours seen; the stock-ramdisk control boots Android to the logo instead. Public sources, read-only. Name any write (UART enable, dtbo) only with its way back; a UART cable is a purchase for the author.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: research

Proof
: a research row with sources: the likely causes ranked (subsystem restart level panic after PIL/SSR timeouts, MSM watchdog bark/bite not petted, rcu/hung-task, an init exit, vendor ramoops handling), how each is told apart by one cheap try, and how the previous boot's ramoops/console text can be read (vendor init.ramoops.sh encrypts it into /data/vendor_ce/0/ramoops after user unlock: what exactly triggers it, whether an unlock by the author after the try is enough, other routes: /proc/last_kmsg, bootloader log, UART cable with its cost and the fastboot oem uart question)


<a id="walleye-try-vendor-gadget4"></a>
### Try vendor-gadget4.img (idle init, no gadget) by fastboot boot from the first state

Status
: done

Note
: proven by the try: back on Android a at 156 s, bootreason reboot (not kernel_panic): our idle init ran; the gadget bring-up of gadget2/3 is what panics. Next: bisect the gadget bring-up - the coordinator's call.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: phone

Proof
: the bootreason and the time the phone is back on Android a after fastboot boot: panic at ~75 s = the panic is independent of our gadget code; a return at ~120 s with bootreason not kernel_panic = our init ran and the gadget bring-up of gadget2/3 is what panics; the init's /dev/kmsg marker is not readable from Android (record that)

Rank
: 4


<a id="walleye-cmdline-read"></a>
### Read the running Android's full cmdline (skip_initramfs? root=? dm=?) and the ramoops service files, read-only

Status
: done

Note
: Answered by the vendor-gadget4 try (lab PR 25): our idle init RAN (bootreason=reboot at ~120 s, not kernel_panic), so skip_initramfs is not in effect and the ramdisk is used. The cmdline itself was already read earlier (walleye-vendor-kernel-facts-s1-panic).

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: phone

Proof
: test walleye-boot-cmdline-known: the full /proc/cmdline and chosen/bootargs and /vendor/etc/init/*ramoops* are recorded as a research row; says whether skip_initramfs is present

Rank
: 1


<a id="walleye-panic-time-measure"></a>
### Measure when the panic happens: T_android from a plain adb reboot against the gap of a panic try

Status
: done

Note
: Not needed now: the panic belongs to the gadget bring-up (gadget4 idle init does not panic); the bisect of the bring-up (walleye-gadget-bisect) is the next measure.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: phone

Proof
: test walleye-panic-time: the 1 s watcher log gives T_android (reboot) and the try's gap; panic time = gap - T_android, written as a research row

Rank
: 2


<a id="walleye-ramoops-after-unlock"></a>
### After one panic try: unlock by the author, then read /data/vendor_ce/0/ramoops as root

Status
: dropped

Note
: DROPPED 2026-12-23 (steward's queue triage, s-w-qt): moot. It was written before our kernel kept its own last words: since the stock-layout ramoops images (research walleye-ramoops-stock-layout-image-built), console-ramoops is read from Android after a hang or reset with no hands (research walleye-display-smmu-on-run-2-dies-at-display-subsystem-iommu-group: our kernel's text to its last line), and the lease and the slot fall-back bring the phone back by itself (runs 36, 39). The vendor's encrypted copy, behind the author's unlock, is not needed for a panic's text. NOT MEASURED: whether /data/vendor_ce/0/ramoops holds the vendor-gadget3 panic; that image's panic text was never read; test walleye-panic-text stays unwritten. | Ramoops region 0xa1100000 (2 MiB) survives the warm reset; the vendor init encrypts it after unlock. Try may be any existing image that panics (gadget3), no new build.

Waits
: the author's unlock after the try; Android on a must not be rebooted before the read

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: phone

Proof
: test walleye-panic-text: a research row quoting the first panic lines (Kernel panic - not syncing: ...) from the ramoops file, or recording that the file is absent for this kind of reboot

Rank
: 3


<a id="walleye-kmsg-only-init"></a>
### vendor-gadget4: an idle init (no gadget): kmsg marker, sleep 120, reboot -f

Status
: done

Note
: Already built and tried as vendor-gadget4 (log 2026-11-17-walleye-vendor-gadget4; research 2026-11-17-walleye-gadget4-idle-init-returns: returns at 156 s, the ramdisk runs, skip_initramfs absent). Closed by the builder.

Blocked by
: walleye-cmdline-read

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: build

Proof
: vendor-gadget4.img = the control with only the ramdisk swapped; the keeper's try shows whether the phone panics at the same gap


<a id="walleye-gadget-bisect"></a>
### Split the gadget bring-up into three images, one step each: configfs+gadget dir, +NCM function and config, +UDC bind

Status
: done

Note
: g5a, g5b, g5c built and checked (build/build-vendor-gadget5.sh, 14 checks each); hashes in SHA256SUMS and the log 2026-11-17-walleye-vendor-gadget5. Tries queued as walleye-try-gadget-bisect.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: build

Proof
: g5a, g5b, g5c = gadget4's init (kmsg marker, 30 s heartbeat, reboot -f at 120 s) plus steps: g5a mounts configfs and creates the gadget dir with idVendor/idProduct/strings (our serial walleye-first-boot, product 'Pixel 2 walleye (mainline)') but no function; g5b adds the ncm function and the config symlink, no UDC bind; g5c adds the UDC bind (a800000.dwc3) and the host-side network address/telnetd; checks ok as for gadget4; hashes in SHA256SUMS


<a id="walleye-try-gadget-bisect"></a>
### Try vendor-gadget5a, 5b, 5c from the first state, in order; stop at the first panic

Status
: done

Note
: proven by tries: 5a ok (reboot, 156 s), 5b kernel_panic (75 s): culprit is the ncm function/config step; 5c not tried per stop rule. Record 2026-11-17-walleye-vendor-gadget5-bisect

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: phone

Proof
: TEST

Rank
: 1


<a id="walleye-ncm-split"></a>
### Split the NCM step of the gadget bring-up: function dir only, then its attributes, then the config symlink

Status
: done

Note
: Built: vendor-gadget5b1 (mkdir functions/ncm.usb0), 5b2 (+dev_addr, host_addr), 5b3 (+configs/c.1 and its string), 5b4 (+symlink = 5b); four steps not three, so the config dir is told apart from the symlink. 15 checks each ok, a-c, gadget1-5c byte-identical (SHA256SUMS -c). Try queued: walleye-try-ncm-split.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: build

Proof
: images 5b1 (mkdir functions/ncm.usb0 only), 5b2 (5b1 + writing the function's attributes it has, e.g. host_addr/dev_addr/qmult, if the init wrote any), 5b3 (5b2 + the symlink into configs/b.1), all on gadget5a's init (configfs + gadget dir + strings + the usual 120 s reboot, heartbeat, kmsg markers BEFORE each step), checks as for 5a-c; hashes in SHA256SUMS


<a id="walleye-ncm-panic-why"></a>
### Why the ncm function (or its config symlink) panics the vendor msm-4.4.302 kernel, and which gadget function is safe and gives a channel

Status
: done

Note
: Answered: research walleye-ncm-panic-why-how-it-stands, decision 2026-11-17-walleye-ncm-without-attributes

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: research

Proof
: a research row with sources (the GPL wahoo kernel's f_ncm.c, configfs.c, the gsi/ipa gadget functions, how Android's USB HAL on Pixel 2 composes its gadgets: ffs.adb, mtp, rndis.gsi/ncm?, what the vendor's init.usb scripts write, public sources only): the likely cause ranked, the safe alternatives for a host-visible channel on this kernel (FunctionFS with a tiny static aarch64 helper, gsi functions, mass_storage with a read-only image as a crude log window, MTP, ACC), each with how one cheap image tells it, and a recommendation


<a id="walleye-try-ncm-split"></a>
### Try vendor-gadget5b1, then 5b2, 5b3, 5b4 by fastboot boot from the first state; stop at the first that panics

Status
: done

Note
: proven by b1 returns, b2 panics at 75 s (research 2026-11-17-walleye-ncm-split-b2-panics); next: the noattr try (n1, n2)

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: phone

Proof
: TEST

Rank
: 1


<a id="walleye-ncm-noattr-images"></a>
### Build ncm-noattr images n1, n2: the 5b4 steps and the bind, without the dev_addr/host_addr writes

Status
: done

Note
: Built: vendor-gadget-n1.img b2e96b42..., vendor-gadget-n2.img b007d1e3... in ~/Projects/walleye-build/images, 17 checks each ok, hashes in SHA256SUMS there and in session log 2026-11-17-walleye-vendor-gadget-n. Next: walleye-try-ncm-noattr (keeper).

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: build

Proof
: check-bisect passes: grep for dev_addr|host_addr|qmult|ifname finds none in n1/n2 init, exactly the step's parts, hashes in SHA256SUMS

Rank
: 1


<a id="walleye-try-ncm-noattr"></a>
### Try ncm-noattr n1 then n2 from the first state, stop at the first panic

Status
: done

Note
: proven by n1/n2 tries: n1 returns, n2 binds without a panic and enumerates with our strings; host cdc_ncm fails on the MAC string (walleye-ncm-noattr-n1-n2). Next: a function the host binds without a MAC string (ecm, rndis) or FunctionFS helper

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: phone

Proof
: TEST

Rank
: 2


<a id="walleye-gadget-host-bind"></a>
### Get the host to bind the gadget (ecm/rndis variants)

Status
: done

Note
: Dropped: ECM and RNDIS are not in the vendor kernel config (decision walleye-host-channel-order). Replaced by walleye-massstorage-window and walleye-ffs-helper.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17


<a id="walleye-massstorage-window"></a>
### m1: a mass_storage gadget as a log window (device writes a file, the host reads the raw LUN)

Status
: done

Note
: Built: vendor-gadget-m1.img a3cf08d3..., initramfs dd59bce1... in ~/Projects/walleye-build/images (SHA256SUMS), 22 checks ok (build/build-vendor-gadget-m.sh); host reader tests/host/massstorage-read.sh (not yet run against a real LUN). Next: walleye-try-massstorage (keeper).

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: build

Proof
: vendor-gadget-m1.img = the control with only the ramdisk swapped; init as n2's up to the UDC bind but with function mass_storage.0 (lun.0/file = a 2 MiB file in the ramdisk filesystem created by dd, ro=1, removable=1) instead of ncm, NO attribute writes beyond file/ro/removable/cdrom/nofua (check each exists in this kernel's mass_storage configfs, read the stock config facts); every 5 s the init rewrites the file in place (dd conv=notrunc) with: kmsg-marker, uname, cmdline, dmesg tail, mounts, heartbeat counter; reboot -f at 180 s; checks as for n2; hashes in SHA256SUMS; the host-side reader script tests/host/massstorage-read.sh (find the LUN by our strings via sysfs vendor/model, read with dd iflag=direct, print the text) in the lab repo


<a id="walleye-ffs-helper"></a>
### FunctionFS with CDC-ACM descriptors and a tiny static aarch64 helper: the interactive console channel

Status
: done

Note
: Answered: research walleye-ffs-acm-helper-how-it-stands, decision 2026-11-17-walleye-ffs-acm-single-interface; build item walleye-ffs-helper-build, phone item walleye-ffs-helper-try.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: research

Proof
: a research row with the helper's design: the ffs descriptors and strings (CDC union/header/call-management/ACM functional descriptors, one interrupt-in and two bulk endpoints), the init steps (mount ffs, the order of writing descriptors before the UDC bind, as Android's own ffs.adb init composes it, read-only look at the public init.*usb*.rc), the bridge to a shell on a pty, how the host sees /dev/ttyACM0; the kernel's own GPL tools/usb/ffs-test.c as the base; which image tells, and its failure modes (panics, no enumerate)


<a id="walleye-try-massstorage"></a>
### Try m1 from the first state, then read the log window on the host for 90 s

Status
: done

Note
: m1 tried and its window read as the lab user (lab PR 70: lpoco-host acceptance passed); ml/pk variants superseded.

Waits
: host: usb_storage for the running kernel (reboot into 7.3.4)

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: phone

Proof
: TEST

Rank
: 1


<a id="walleye-ffs-helper-build"></a>
### Write the FunctionFS ACM helper (C, static aarch64, GPL base ffs-test.c) and the n3 ramdisk/image

Status
: done

Note
: Built: images/vendor-gadget-n3.img sha256 6672eb844fb5435ebb336e33a0b59db069bc2e62a6e01f98d760f5646b1d214c (helper, ramdisk sums in the session log 2026-11-17-builder-vendor-gadget-n3-image); 21 checks ok

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: build

Proof
: builds static aarch64 helper and image n3 with check-bootimg counting ok; tests/host/ffs-acm-up.sh exists and fails without the phone


<a id="walleye-ffs-helper-try"></a>
### Phone: boot image n3 once; host sees ttyACM and a shell answers

Status
: done

Note
: n3/n3r tried (lab PR 76): cdc_acm refuses a FunctionFS interface without functional descriptors: parked (decision 2026-11-17-walleye-ffs-console-parked).

Waits
: host: cdc_acm for the running kernel (reboot the lab host into 7.3.4)

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: phone

Proof
: tests/host/ffs-acm-up.sh

Rank
: 2


<a id="walleye-ffs-helper-rust"></a>
### Rewrite the FunctionFS ACM helper in Rust (static aarch64-unknown-linux-musl), the C one stays a probe

Status
: done

Note
: Built: build/ffs-acm-rs (Rust, libc, musl aarch64, fmt/clippy clean, descriptors byte for byte the C probe's by a test), build/build-vendor-gadget-n3r.sh (21 checks ok, reproducible). sha256 ffs-acm-rs 5de3fff0e4aa6bdfa56e71ea8ac7bec6b588022d695aff818dee7150f070743f; initramfs-vendor-n3r.cpio.xz 43205c57b0849f3ee9363746832d5aa26d8228b6e5b20847d49026c79a896e7b; vendor-gadget-n3r.img 7eb5a98ae354959150aff3a4cb8deb4d8cd6399240863e5bdb654389dc79a7c0. Try queued: walleye-ffs-rust-try.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: build

Proof
: a Rust crate in the lab (build/ffs-acm-rs or as the lab's layout has it) built with lab-tools health/build.sh's way (rustup in ~/.local/share/devlab-cross, aarch64-linux-gnu-gcc as the linker, cargo build --release --locked --target aarch64-unknown-linux-musl), the same descriptors/steps as the C helper (decision 2026-11-17-walleye-ffs-acm-single-interface), a new image n3r differing from n3 only in the helper binary; checks as for n3; hashes; cargo fmt/clippy clean; no arguments or environment, so no argenv; the keeper's try then repeats n3's proof (tests/host/ffs-acm-up.sh)


<a id="walleye-host-access-via-lab-prepare"></a>
### Give the lab user access to our gadget's /dev/sdX and /dev/ttyACM* through the lab-prepare tool, then read m1 and n3

Status
: done

Note
: Done: lpoco host prepare passed its acceptance test (lab PR 70, m1 read as the lab user); the banner serial finding closed the last tty question (decision 2026-11-18-walleye-banner-serial-not-root-exec).

Waits
: the lpoco lab-prepare tool (orchestration); the author will not add the udev rule by hand: its first use here is its acceptance test

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17


<a id="walleye-retry-ffs-acm-after-reboot"></a>
### Try n3 (FunctionFS ACM) again now the host runs 7.3.4 (cdc_acm loads): a console on /dev/ttyACM0

Status
: done

Note
: Superseded by walleye-ffs-rust-try: the console try uses the Rust helper image n3r (the C n3 is a probe).

Waits
: the lpoco lab-prepare tool (host access to /dev/ttyACM*); the author waits for the tool

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: phone

Proof
: tests/host/ffs-acm-up.sh passes: /dev/ttyACM0 appears on the host, a shell answers on it (uname -a, cat /proc/cmdline read-only), the phone returns by itself (the init's reboot)

Rank
: 2


<a id="walleye-dtbo-overlay-merge-why"></a>
### Our mainline dtb is never started (stock kernel + our dtb stays in fastboot): does the bootloader's dtbo overlay merge need __symbols__ and the nodes the overlays patch?

Status
: done

Note
: The host-independent work while the lab-prepare tool is awaited. Facts in the lab base: stock dtb has qcom,msm-id <0x124 0x20001>, compatible qcom,msm8998-mtp qcom,mtp, no board-id/pmic-id, 376 KB with bootargs; ours 51 KB, compatible google,walleye, no __symbols__ unless built with -@ (check the builder's script); research row walleye-boot-refused-why-how-it-stands ranked the dtbo merge as the first cause. dtbo.img is data, read with dtc only; clean room: structure and node names, no proprietary code. A write to dtbo is not proposed.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: research

Proof
: a research row: the structure of the LineageOS walleye dtbo.img (13 entries, id 0x1bc ...; androidboot.dtbo_idx=3 picks one) read with dtc/fdtdump from the public build already downloaded (~/Projects/walleye-build/control/dtbo.img, sha256 fb09009b...b8f6, official), which base-dtb paths/labels/__symbols__ the overlay fragments target, whether our dtb (compiled how: -@?) lacks them, how ABL selects and merges (public Qualcomm ABL source: dtbo idx, msm-id/board-id match, merge failure behaviour), the exact dtb properties to add or to compile, and one cheap image that tells (e.g. s3 rebuilt with our dtb + -@ symbols + the target nodes, or the stock dtb with only the compatible changed); say which of the bisect facts support it (s0n/s0 start; s3 'Booting OKAY' then stays in fastboot; s2 falls back)


<a id="walleye-dtb-overlay-symbols-build"></a>
### Build our dtb with -@ and the 137 overlay labels; host test passes

Status
: done

Note
: Done 2026-11-17: dt/msm8998-google-walleye-overlay-stubs.dtsi (130 stubs, generated by build/gen-overlay-stubs.sh from entry 3's __fixups__; 7 of 137 labels were ours), dtb built with -@ (DTC_FLAGS in build-kernel.sh). tests/host/dtbo-overlay-merges.sh PASSES on out/msm8998-google-walleye.dtb (sha256 a9cbbef6565dcf4db3a1df397a8a31f55ee58d784f596855262056761650d517). dtc W=1: no warning from our files. Image s3o = control with only our new dtb: ~/Projects/walleye-build/images/boot-s3o.img sha256 f61e5e8ccfa51bf6c6bad6c9e5a660a80970798e4e1f57831dd4374b30c27818 (build-bisect.sh 6th argument; check-bisect 54 ok 0 failed; s0, s0n, s1, s3 byte for byte as before).

Blocked by
: walleye-dtbo-overlay-merge-why

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: build

Proof
: walleye-dtbo-overlay-merges


<a id="walleye-s4-overlay-symbols-try"></a>
### Phone: one image, stock kernel + our dtb with overlay symbols (s3 redone); read the result

Status
: done

Note
: proven by fastboot boot: left fastboot at 12 s, Android on a at 36 s, flags unchanged; see research walleye-s4-overlay-symbols-try

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: phone

Proof
: TEST

Rank
: 1


<a id="walleye-mainline-first-light"></a>
### First light of OUR mainline v7.3 kernel: the control's header/footer, our kernel (gzip and lz4 variants) + the overlay-symbols dtb + a gadget init that shows itself in lsusb

Status
: done

Note
: Built: ml1 and ml2 (see the decision 2026-11-17-walleye-mainline-light-images); try queued as walleye-try-mainline-light.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: build

Proof
: images ml1 (kernel as Image.gz) and ml2 (kernel as lz4 frame like the stock) built by script from the control's own parts with exactly: our kernel, our -@ dtb (with the overlay stubs), our ramdisk; the ramdisk is a mainline-capable gadget init (mainline has devtmpfs and configfs: mass_storage or NCM-with-attributes are fine there, but keep it as simple as the vendor-kernel m1: enumerate with serial walleye-first-boot, product 'Pixel 2 walleye (mainline)', a 2 MiB mass_storage LUN window; open /dev/watchdog and never pet it (the SoC watchdog then resets the phone ~30-60 s later; if the dts needs the apss watchdog node enabled, enable it); cmdline: the stock cmdline except what mainline must have (earlycon msm_serial_dm,0xc1b0000 clk_ignore_unused ignore_loglevel panic=5 plus the stock androidboot.* kept), check-bisect-like checks ok, hashes in SHA256SUMS; the keeper's try then tells by lsusb (needs no host permissions): a device with our strings = first mainline light


<a id="walleye-try-mainline-light"></a>
### Phone: boot ml1, then ml2, each once from the first state; lsusb tells first light

Status
: done

Note
: Tried 2026-11-17: ml1, ml2 and (item walleye-try-ml3-ramoops) ml3 all fail: no USB light, Android on a at ~70 s. pstore read done, empty. Next: UART, the walleye coordinator's call.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: phone

Proof
: tests/host/mainline-light-up.sh

Rank
: 1


<a id="walleye-ml3-vendor-ramoops"></a>
### ml3: ml1 with the ramoops node at the phone's own region (0xa1100000, 2 MiB, vendor record/console sizes), so the stock Android can read our kernel's log after the reset

Status
: done

Note
: Built 2026-11-17: boot-ml3.img sha256 5c2574706882f5c8f40b134bdf501e22c092093e494b5aad25efdabe4ba105c4 in ~/Projects/walleye-build/images-ml3; ramoops@a1100000 checked with fdtget, no carve-out overlaps it, PSTORE_CONSOLE/RAM =y. Try queued: walleye-try-ml3-ramoops.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: build

Proof
: boot-ml3.img = boot-ml1.img with only the dts ramoops node changed: reg <0x0 0xa1100000 0x0 0x200000>, record-size 0x80000, console-size 0x20000, no pmsg and no ftrace region unless the vendor values say so (read /sys/module/ramoops/parameters on Android a, and the vendor dts' reserved-memory node names in the public GPL dts, for pmsg/ftrace sizes and for whether 0xa1100000 collides with another carve-out in our dts: say it), checks as for ml1/ml2, hashes; also read-back: the new dtb's ramoops node printed with fdtget in the check; the kernel's console is saved into it by pstore/console (check CONFIG_PSTORE_CONSOLE and PSTORE_RAM are y in our config)


<a id="walleye-rust-ci-ffs-acm-rs"></a>
### CI runs cargo fmt --check, clippy -D warnings and test for build/ffs-acm-rs

Status
: done

Note
: Half of walleye-code-hygiene-rust-ci, done by walleye-builder: fmt, clippy -D warnings and test pass locally on the lab (1 test ok); job added to .github/workflows/check.yml

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: build

Proof
: check.yml rust job green on the PR; read back from main


<a id="walleye-retry-massstorage-after-reboot"></a>
### Try m1 again now the host runs 7.3.4 (usb_storage loads): read the first text the phone writes

Status
: done

Note
: proven by tests/host/massstorage-read.sh pass: gadget 3-2 /dev/sda WALLEYE-LOG m1 beat=4 up=21.34s; research 2026-11-17-walleye-m1-window-read. lpoco-host acceptance: PASS. Next: walleye-ffs-rust-try (n3r) - ttyACM now readable too.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: phone

Proof
: massstorage-read.sh (tests/host) prints the init's window text from the phone: uname, cmdline, mounts, dmesg tail of the vendor kernel with our init running, the heartbeat counter growing; kept as material in the lab and recorded as research with what it shows

Rank
: 1


<a id="walleye-ffs-rust-try"></a>
### Phone: boot image n3r (the Rust FunctionFS ACM helper) once; host sees ttyACM and a shell answers

Status
: done

Note
: Tried once (n3r on slot b): the gadget enumerates but the host's cdc_acm refuses it (Zero length descriptor references, -22); f_fs cannot carry the CDC functional descriptors it needs. Parked: decision 2026-11-17-walleye-ffs-console-parked.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: phone

Proof
: tests/host/ffs-acm-up.sh

Rank
: 2


<a id="walleye-try-ml3-ramoops"></a>
### Phone: boot ml3 once from the first state, then read our kernel's console from the stock Android's pstore

Status
: done

Note
: Tried 2026-11-17: ml3 no light, Android on a at 72 s, pstore empty (research walleye-ml3-pstore-empty). Proof test tests/host/ml3-ramoops-read.sh fails as the facts stand. The remaining read is UART (decision walleye-panic-read-order step 5) or an earlycon/earlyprintk-free route; to the walleye coordinator.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: phone

Proof
: tests/host/ml3-ramoops-read.sh (to write: pstore console of our boot read back)

Rank
: 1


<a id="walleye-ml4-timing-channel"></a>
### ml4: a timing channel from our mainline init - the reset delay says how far the kernel came, no UART, no USB, no pstore needed

Status
: done

Note
: Built: images-ml4/boot-ml4.img sha256 105364591ce1f46a2a828caf1f80c851399487ab4a59bd777210a9a72e13ea84; try queued as walleye-try-ml4

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: build

Proof
: boot-ml4.img = ml3 with ONLY the ramdisk's /init changed (kernel, dtb and header bytes equal ml3's): /init mounts proc/sys/devtmpfs, opens /dev/watchdog (a safety net: the SoC resets by itself ~30 s later if the rest hangs), counts which of a fixed checklist holds - (1) init reached userspace [always 1], (2) /sys/class/udc has an entry, (3) a dwc3 platform device is bound to its driver, (4) /sys/bus/platform/devices has a ramoops device, (5) /proc/iomem lists the ramoops region, (6) the PSCI/reset path answers (/sys/firmware/devicetree/base/psci exists), (7) UFS host is not enabled (expected 0) - then sleeps 5*score seconds (bins of 5 s) and runs reboot -f (sysrq b fallback); the checklist and the bin table written in the item/log; checks as ml3's plus: the init script has no bashisms, runs under busybox ash -n; a QEMU-free host test reading the bin table. The keeper's try then reads the time Android is back (host timestamps at fastboot-boot, at adb) and subtracts the known base (the control's: boot+Android a ~ 25-36 s); 70 s = the safety watchdog fired: init never ran or hung before the sleep


<a id="walleye-try-ml4"></a>
### Phone: boot image ml4 twice from the first state; read the reset time as a score

Status
: done

Note
: proven by two tries (75 s, 76 s, slot b, nothing flashed, pstore empty): bin table reads score 7 but is not told apart from the safety watchdog (ml1-ml3 back at 69-72 s); see research 2026-11-17-walleye-ml4-two-tries; the next image is the coordinator's call

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: phone

Proof
: TEST

Rank
: 1


<a id="walleye-ml5-timing-below-the-watchdog"></a>
### ml5: timing bins that finish BEFORE the dead-kernel reset (~33 s): a baseline image that reboots at once, and a score image with 3 s per point

Status
: done

Note
: built: images-ml5, hashes in research walleye-ml5-built; try walleye-try-ml5 queued

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: build

Proof
: boot-ml5a.img = ml4 with /init changed to: mount proc/sys, kmsg marker, then reboot -f at once (sysrq b fallback), no watchdog games; boot-ml5b.img = ml4 with the sleep scaled to 3 s per score point (max 7 points = 21 s; the watchdog petting kept) and the bin table in tests/host/ml5-bin-table.sh; both with kernel/dtb/header bytes equal to ml3's; checks as ml4's; hashes in SHA256SUMS; the table states the expected return times: base = the time ml5a returns (fastboot boot to adb), ml5b = base + 3*score


<a id="walleye-try-ml5"></a>
### Phone: boot ml5a twice, then ml5b twice from the first state; record the four return times

Status
: done

Note
: proven by the phone: ml5a 75 s and 75 s, ml5b 75 s and 78 s (fastboot boot to adb, from slot b, nothing flashed); ml5a ~70 s+ = the kernel never reached init; ml5b equals ml5a within 3 s, so no init ran. Next: a way to see before init (earlycon/UART, or a vendor-kernel-side check), the coordinator's call.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: phone

Proof
: TEST

Rank
: 1


<a id="walleye-get-uart-setup"></a>
### Get the UART debug setup for the Pixel 2 (breakout + 1.8 V adapter, or USB-Cereal) and confirm it

Status
: open

Note
: 2026-12-23 (steward's queue triage, s-w-qt): WAITING on money. Cost (hardware table, uart-debug-setup): USB-Cereal EUR 39.95 at soldered.com (2026-11-17), or the DSD TECH SH-U09C2 1.8 V adapter with a USB-C SBU breakout (prices not recorded). Not needed for today's work: our kernel's console-ramoops is read from Android after a hang or reset (research walleye-display-smmu-on-run-2-dies-at-display-subsystem-iommu-group: our kernel's text to its last line, no hands), and the lease and the slot fall-back bring the phone back by itself (runs 36 and 39). The UART is wanted only for what ramoops cannot keep: the bootloader's own text, a hang before ramoops is set up, a reset that loses DDR. Nothing is asked of him until a stop needs that. | The parts and wiring are in the hardware table (uart-debug-setup). Once owned: try it, record the log, and mark the fit confirmed with its evidence.

Waits
: money: the author's purchase of the UART parts, EUR 39.95 (USB-Cereal) or an adapter plus breakout; not needed while console-ramoops and the fall-back answer every hang

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: build

Rank
: 30


<a id="walleye-porthole-known-good"></a>
### A known-good mainline kernel on this phone: porthole's 7.2.2 Pixel 2 XL kernel (their config, patches, dts) with our ml5a-style immediate-reboot init, to see whether ANY mainline kernel reaches init here

Status
: done

Note
: built: pk1/pk2 in walleye-build/images-pk, checks ok, hashes in research/walleye-first-fastboot-boot/2026-11-18-pk; try queued as walleye-try-pk

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: build

Proof
: pk1/pk2 images: the control's header/footer, porthole's kernel built from its public pmaports package (kernel version, config and patch series as they publish; taimen dts for pk1, their walleye dts for pk2), their appended dtb with the overlay symbols if their dtb lacks __symbols__ (check with tests/host/dtbo-overlay-merges.sh and say), our ml5a init (reboot at once) as the ramdisk; checks as ml5's; build recipe reproducible from the lab; sources and licences kept; hashes


<a id="walleye-try-pk"></a>
### Phone: boot pk1 twice, then pk2 twice from the first state; record the four return times

Status
: done

Note
: proven by four tries: pk1 75 s, 75 s; pk2 75 s, 75 s - no init ran

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: phone

Proof
: TEST

Rank
: 1


<a id="walleye-no-earlycon"></a>
### Every mainline image carries earlycon msm_serial_dm,0xc1b0000: on a phone whose debug UART is not enabled that is a likely first-printk hang. Build the same images WITHOUT earlycon/console on the UART

Status
: done

Note
: built: pk3/ml6a in walleye-build/images-nocon, 22 checks ok, hashes in research/walleye-first-fastboot-boot/2026-11-18-nocon; try queued as walleye-try-no-earlycon

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: build

Proof
: pk3 = pk1 and ml6a = ml5a with ONLY the kernel command line changed: earlycon=... and any console=ttyMSM*/ttyHS* removed (say what the cmdline was and what remains; keep clk_ignore_unused ignore_loglevel panic=5 and the stock androidboot.* pieces); kernel/dtb/ramdisk/header/footer bytes equal to pk1's and ml5a's; checks as before; hashes


<a id="walleye-try-no-earlycon"></a>
### Phone: boot pk3 twice, then ml6a twice from the first state; record the four return times

Status
: done

Note
: proven by four returns: pk3 63/48 s, ml6a 75/75 s; ml6a no init, pk3 undecided; next: coordinator picks the log channel (ramoops read / UART)

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: phone

Proof
: TEST

Rank
: 1


<a id="walleye-bisect-porthole-vs-ours"></a>
### Bisect porthole's kernel (pk3: reaches further) against ours (ml6a: dead): swap one part at a time, all without earlycon

Status
: done

Note
: built: pk4/pk5/pk6 in walleye-build/images-pk456, 31 checks ok, hashes in research/walleye-first-fastboot-boot/2026-11-18-pk456; try queued as walleye-try-bisect-pk

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: build

Proof
: three images, each from pk3/ml6a's own bytes with exactly one swap, ramdisk = ml5a's init (reboot at once), cmdline = pk3's (no earlycon): pk4 = porthole's kernel + OUR -@ dtb (with overlay stubs) ; pk5 = OUR kernel (the ml6a one) + porthole's taimen dtb (with symbols/msm-id as in pk1); pk6 = porthole's kernel + pk3's dtb + the timing init of ml5b (3 s per point score) to learn which hardware their kernel shows in userspace; checks as before; hashes; the item states the expected return times


<a id="walleye-try-bisect-pk"></a>
### Phone: boot pk3 once, then pk4, pk5, pk6 twice each from the first state; record the seven return times and read pstore

Status
: done

Note
: proven by the seven returns in walleye-pk-bisect-returns: our dtb is the fault

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: TEST

Rank
: 1


<a id="walleye-pk5-light"></a>
### First light of OUR kernel: pk5 (our kernel + porthole's taimen dtb, no earlycon) with a gadget init: configfs ACM console (a shell on /dev/ttyGS0) and the mass_storage log window

Status
: done

Note
: built: boot-pk5l.img in walleye-build/images-pk5l, 39 checks ok, hashes in research/walleye-first-fastboot-boot/2026-11-18-pk5l; try queued as walleye-try-pk5l

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: build

Proof
: boot-pk5l.img = pk5's kernel, dtb, header, footer, cmdline (bytes equal), ramdisk = a mainline gadget init: mount proc/sys/devtmpfs/configfs, gadget with strings serial walleye-first-boot / product 'Pixel 2 walleye (mainline)', functions acm.GS0 (shell: busybox ash on /dev/ttyGS0 through a getty-less loop, respawning) and mass_storage.0 (2 MiB file window rewritten every 5 s with uname, cmdline, dmesg tail, /proc/iomem, /sys/class/udc, pstore), UDC bound to the first /sys/class/udc entry; /dev/watchdog opened and petted for a bounded 180 s, then reboot -f (sysrq b fallback); a host test tests/host/mainline-acm-up.sh (finds the device by our strings, waits for /dev/ttyACM*, sends 'uname -a; cat /proc/cmdline', expects the answer; and reads the LUN window via massstorage-read.sh); checks as before; the mainline kernel config must have USB_CONFIGFS_ACM, MASS_STORAGE, DWC3 peripheral and the QCOM glue (say if our config lacks any; porthole's dtb carries its dwc3 node: say what the kernel needs from it)


<a id="walleye-our-dtb-bisect"></a>
### Find the node(s) of OUR dtb that stop boot: diff it against porthole's taimen dtb (the one that reaches init with our kernel), bisect by moving nodes

Status
: done

Note
: built: d1..d6 in walleye-build/images-dtb, 90 checks ok, hashes in research/walleye-first-fastboot-boot/2026-11-18-dtb-bisect; try queued as walleye-try-dtb-bisect

About
: walleye-first-fastboot-boot

Opened
: 2026-11-17

Needs
: build

Proof
: a research row naming the node or property whose presence in our dts stops boot (reset at ~33 s), found by images each with our dtb minus a node group (reserved-memory carve-outs, ramoops, the watchdog node we added, regulators, the dwc3/usb nodes, tlmm...), or porthole's dtb plus a node group of ours; the fix as a patch to dt/msm8998-google-walleye.dts; hashes


<a id="walleye-try-dtb-bisect"></a>
### Phone: boot pk4 once more, then d1..d6 twice each from the first state; record the thirteen return times and read pstore

Status
: done

Note
: 13 tries, all 75 s (no init); no group of d1..d6 is the cause; recorded walleye-dtb-bisect-tried

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: TEST

Rank
: 2


<a id="walleye-try-pk5l"></a>
### Phone: boot pk5l twice from the first state; read the ACM console and the window, record the first mainline dmesg

Status
: done

Note
: tried twice: no ACM, Android back at 57/42 s; recorded walleye-pk5l-tried; next walleye-try-dtb-bisect

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: TEST

Rank
: 1


<a id="walleye-pk5l-ramoops"></a>
### pk5l2: pk5l with the dtb's ramoops node moved to the phone's own region, so the panic that ends pk5l after ~5-20 s can be read from Android's pstore

Status
: done

Note
: built: boot-pk5l2.img in walleye-build/images-pk5l2, 20 checks ok, hashes in research/walleye-first-fastboot-boot/2026-11-18-pk5l2; try queued as walleye-try-pk5l2

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: boot-pk5l2.img = pk5l with ONLY the ramoops node of the (porthole taimen) dtb edited (fdtput/dtc on the dtb, no kernel or init change): reg 0xa1100000 size 0x200000, record-size 0x80000, console-size 0x20000, pmsg-size 0 (as in our decision 2026-11-17-walleye-ramoops-at-the-phones-region), the old node/region removed or checked for overlap; fdtget read-back in the checks; kernel config has PSTORE_CONSOLE and PSTORE_RAM (say); hashes; recipe in build/


<a id="walleye-try-pk5l2"></a>
### Phone: boot pk5l2 twice from the first state; after each read /sys/fs/pstore/* and /data/vendor_ce/0/ramoops/*, record the first mainline panic or console text

Status
: done

Note
: tried twice: no mainline panic text found (research walleye-pk5l2-tried); next: prove the mainline kernel reaches ramoops at all, or return to the dtb diff

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: TEST

Rank
: 1


<a id="walleye-overlay-enables-what"></a>
### What does the stock dtbo overlay (entry 3) switch on in OUR dtb that it does not in porthole's taimen dtb? Analyse it on the host, then neutralize label by label

Status
: done

Note
: analysed: overlay inert on our dtb; images w1..w5, wr, wa built (research walleye-overlay-enables-what-result, walleye-taimen-walleye-built); try queued

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: (1) a research row: fdtoverlay (or ufdt-equivalent) merges entry 3 of the control's dtbo.img into (a) pk5's taimen dtb (works) and (b) our dtb (dead), the merged dtbs decompiled and diffed: the nodes/properties the overlay sets or adds (status okay, panel, touch, regulators, clocks, pinctrl, charger...) that exist in ours as real SoC nodes but are absent or differently wired in taimen's; ranked as suspects (a driver that probes unclocked hardware and hangs the SoC is the pattern: a reset ~33 s after the jump); (2) images L1..Ln = our dtb (the ml6a one) with the __symbols__ entries of groups of those labels pointed at harmless dummy nodes so the overlay lands on the dummy and the real node is not enabled (the merge still succeeds: tests/host/dtbo-overlay-merges.sh passes), ramdisk = ml5a's init, cmdline as ml6a; checks, hashes; the bisect plan (binary halving of the label set)


<a id="walleye-try-taimen-walleye"></a>
### Phone: boot wa twice from the first state, then w1..w5 and wr twice each; record the return times (~42 s init ran, ~75 s dead)

Status
: done

Note
: proven by 12 tries, all alive (research walleye-w1-w5-wr-tried): cause is a property; next a property-level bisect

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: TEST

Rank
: 1


<a id="walleye-property-bisect"></a>
### Property-level bisect between wa (alive) and pk2 (dead): same node set and statuses, so a PROPERTY of pk2's dtb (or ours) stops boot

Status
: done

Note
: built: wp1..wp5, wpa (68 checks, rebuild identical), research walleye-property-diff and walleye-property-bisect-built; tried by walleye-try-property-bisect; mirror images from our dtb only if the cause sits in a group ours alone

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: (1) a research row: wa and pk2 decompiled (dtc -I dtb -O dts -s) and diffed property by property: every differing property listed by node (compatible, model, msm-id/board-id, memory reg, reserved-memory regions and their no-map/reusable, cpu capacities/idle-state, timer frequency, psci, chosen, pinctrl/regulator limits, clock rates, interrupts...), grouped (top-level, memory+reserved-memory, cpus, soc nodes...); (2) images wp1..wpn = wa with ONE group of pk2's property values copied in (binary-halving plan: first half/second half of the groups, then narrower), same kernel/ramdisk/cmdline as wa; checks, hashes; each states its expected return (alive <=66 s, dead >=69 s). Also build the mirror from OUR dtb: o1.. = our dtb with one group of wa's values copied in, if the first plan leaves the culprit in a group that is ours alone


<a id="walleye-try-property-bisect"></a>
### Phone: boot wpa twice from the first state, then (if dead) wp1..wp5 twice each; record the return times (<=66 s alive, >=69 s dead)

Status
: done

Note
: proven by wpa x2: 60 s, 60 s (alive); cause is not a property; next: phandle order / dtb size

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: TEST

Rank
: 1


<a id="walleye-pk5-gadget-stages"></a>
### Stage the mainline gadget bring-up on the ALIVE base (pk5: our kernel + porthole's taimen dtb): one step per image, each holds 60 s so alive and dead are 30 s apart

Status
: done

Note
: built: g1..g3, 58 checks ok, rebuild identical; try queued as walleye-try-pk5-stages

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: images g1..g3 on pk5's kernel/dtb/cmdline/header/footer (bytes equal), ramdisk init: mount proc/sys/devtmpfs/configfs, then g1 = gadget dir + strings (serial walleye-first-boot, product 'Pixel 2 walleye (mainline)') and nothing else; g2 = g1 + mass_storage.0 function (2 MiB file LUN, ro) linked into a config, NO UDC bind; g3 = g2 + UDC bind to the first /sys/class/udc entry (expects USB enumeration on the host as 1d6b:0104 within ~25 s of the jump: the first mainline light, readable with plain lsusb); every init pets /dev/watchdog and holds 60 s then reboot -f (sysrq b fallback); no ACM, no shell loop (pk5l had them and ended early); expected returns: alive (init ran) ~12+60+36 = ~108 s, dead ~75 s (outside watchdog), early panic with panic=5 ~45-60 s; checks, hashes; table in the item


<a id="walleye-try-pk5-stages"></a>
### Phone: boot g1, g2, g3 (images-g) twice each from the first state, stop at the first that dies; lsusb polled by port every second for 90 s; pstore read after each

Status
: done

Note
: proven by 6 tries: no gadget enumerates, g2 returns at 138 s; research walleye-pk5-stages-tried

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: TEST

Rank
: 1


<a id="walleye-phone-needs-hands"></a>
### The Pixel 2 is gone from USB since the pk5-stages tries (2026-11-18 ~02:30 UTC): phone work is parked until the author is back

Status
: done

Note
: Closed: the phone came back on its own (the keepers' tries since 2026-11-18 05:00 UTC ran on it; first light and the first mainline shell followed). The lesson stays in walleye-battery-watch and walleye-battery-ok-timeout.

Waits
: the author: the phone is off USB (hold Power 10-30 s; if it does not react, charge it first)

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18


<a id="walleye-battery-watch"></a>
### The keeper reads the battery before every try and leaves the phone charging (in Android, not in fastboot) between tries

Status
: done

Note
: Built: battery-ok.sh, idle-android.sh, battery-selftest.sh (pass) and the keeper rule in AGENTS.md. Next: the keeper runs battery-ok.sh before each try and idle-android.sh at session end; first live reading is theirs.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: (1) tests/host/battery-ok.sh (lab): reads fastboot getvar battery-voltage (or adb dumpsys battery in Android), prints the value, exits 1 below 3700 mV; the keeper's brief (the lab's keeper note in the item/AGENTS.md) says to run it before each try and to stop and record when it fails; (2) the keeper ends each session with the phone booted into Android on a good slot (fastboot reboot, adb) while idle, not left in fastboot; checked by a test that records the end state


<a id="walleye-pstore-warm-reset"></a>
### Why our mainline kernel's console never survives in pstore, and how a MSM8998 kernel asks for a WARM reset (reboot=w, psci reset, qcom pon, the SDI/dload) so the ramoops region keeps its text

Status
: done

Note
: Answered in research walleye-pstore-warm-reset-how-it-stands and decision 2026-11-18-walleye-warm-reset-by-watchdog-bite-first; tries queued as walleye-pstore-t1/t3/t4

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: research

Proof
: a research row with sources (porthole's cmdline reboot=w and qcom_wdt.arm_on_probe, kernel docs, postmarketOS and kcxt notes, Qualcomm PSCI/TZ behaviour, the vendor kernel's own warm-reset path read from the GPL source): ranked causes of the empty pstore (DDR cleared by a cold reset, the bootloader zeroing the region, the ramoops node/size mismatch, the vendor reader consuming it), and one or two cheap image changes that would tell (cmdline reboot=warm, the init doing a psci warm reset, panic=5 plus a deliberate panic via sysrq c at a known time) with their expected pstore results


<a id="walleye-pstore-t1-sysrq-reset"></a>
### Image T1: init marks /dev/kmsg, waits 20 s, sysrq c (panic=5); read console-ramoops after the return

Status
: done

Note
: Built: images-t1/boot-t1.img (research walleye-t1-built); try queued as walleye-pstore-t1-try

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: tests/health: pstore holds the marker after the T1 return (expected absent: records cause B)


<a id="walleye-pstore-t3-wdog-bite"></a>
### Image T3: init opens /dev/watchdog (kpss-wdt) with a short timeout and never pets it; read console-ramoops after the bite

Status
: done

Note
: Tried once (lab PR 122): back at 42 s, no marker: inconclusive without a witness; the pstore chase is paused by decision 2026-11-18-walleye-vendor-kernel-as-instrument.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: tests/host/pstore-t3-read.sh: pstore holds the T3 marker, last tick under 15, no no-bite line (expected present)

Rank
: 1


<a id="walleye-pstore-t1-try"></a>
### Try T1: fastboot boot boot-t1.img, wait 90 s, read console-ramoops for the marker

Status
: done

Note
: ran 03:52 slot b: boot-t1.img back as Android after 159 s; battery 4384 mV 100% before; /sys/fs/pstore empty, no ramoops dir; marker absent = cause B

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: tests/host/pstore-t1-read.sh

Rank
: 1


<a id="walleye-vendor-facts-dump"></a>
### vf1: the vendor kernel with our init dumps the running hardware's facts into a bigger log window (device tree as merged, clocks, regulators, pinctrl/gpio, interrupts, iomem, dwc3/phy state, dmesg)

Status
: done

Note
: boot-vf1.img built, 23 checks ok, rebuild identical, selftest 9 ok, reviewed; try queued as walleye-try-vf1

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: boot-vf1.img = the control's kernel/dtb/cmdline/header/footer (bytes equal, as m1) with a ramdisk whose init mounts proc/sys/debugfs, creates a tar of the chosen files (proc/device-tree as a dtc-readable copy via cat of the files or a single fdt if /sys/firmware/fdt exists, debugfs clk/clk_summary, regulator/regulator_summary, pinctrl/*, gpio, /proc/interrupts, iomem, ioports, /sys/class/udc, dwc3 debugfs, /sys/kernel/debug/usb, dmesg), gzips it, writes it as a length-prefixed blob into an 8 MiB file exported as a read-only mass_storage LUN (m1's gadget order: dir, mass_storage, bind), rewrites it in place every 10 s while it grows, holds 90 s then reboot -f; tests/host/vendor-facts-read.sh reads the LUN (uaccess rule exists), checks the length prefix and gunzips the tar into research/google-walleye-lab/2026-11-18-vf/ (not in git if large: put it under the lab's material path and keep the index); checks as m1's; no write to the phone


<a id="walleye-try-vf1"></a>
### Phone: boot vf1 twice from the first state; the keeper reads the window with tests/host/vendor-facts-read.sh (battery first, phone left in Android afterwards); first run may be partial: say what was missing

Status
: done

Note
: vf1 tried twice (lab PR 125): enumerates, LUN readable, no header: superseded by vf2.

Waits
: coordinator: how to make the window show life first

Blocked by
: walleye-vendor-facts-dump

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: TEST

Rank
: 1


<a id="walleye-vf2-marker-first"></a>
### vf2: the vf1 dump with a marker written at once and a status line per step, so an empty header can be told from a dead init

Status
: done

Note
: boot-vf2.img built, 29 checks ok, rebuild identical, selftest 25 ok, reviewed; try queued as walleye-try-vf2

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: boot-vf2.img = vf1 with only the init changed: (1) write a plain-text header block WALLEYE-VF2 + a beat counter into the window within the first seconds, in m1's proven way (the same file/LUN setup as m1, which the lab user reads); (2) every dump step (mount debugfs, each file/dir copy, tar, gzip, length prefix) appends a status line 'step N name rc=X' into a text region of the window that never moves, before the blob region; (3) the blob is written after the text region at a fixed offset with its own magic and length; busybox applets used are checked present in the control's initramfs build (tar, gzip, cat, dd, mount), and failures are written, not hidden (no set -e swallowing, no >/dev/null on the steps); tests/host/vendor-facts-read.sh prints the status lines first, then extracts the blob if complete; selftest as vf1's; hashes; a programmer review


<a id="walleye-try-vf2"></a>
### Phone: boot vf2 twice from the first state; read the window with tests/host/vendor-facts-read.sh (step lines print first; battery first; phone left in Android afterwards); say whether the marker, the beat and which step the init reached

Status
: done

Note
: proven by try 2: marker, beat and init steps seen; blob unread - see walleye-vf2-tried-twice

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: TEST

Rank
: 1


<a id="walleye-vf3-gadget-first-progressive"></a>
### vf3: the gadget FIRST, then the dump written progressively (each file appended as read, plain text, no gzip/tar step), and a host poller that keeps everything the window ever showed

Status
: done

Note
: boot-vf3.img built, 24 checks ok, rebuild identical, selftests ok, reviewed; try queued as walleye-try-vf3

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: (1) boot-vf3.img = vf2 with only the ramdisk's init reordered: marker + gadget bound within the first seconds (as m1: ~18 s on the host), THEN the dump, one small source at a time (device tree files from /proc/device-tree as text/hex, clk_summary, regulator_summary, pinctrl/gpio, interrupts, iomem, dwc3/usb debugfs, dmesg head/tail), each appended at the next free offset of the 4 MiB window, framed with 'BEGIN name' / 'END name rc=N' lines, flushed (sync) after each; the init stays up until its hold (90 s) and the tail of the window carries a 'DONE' line; a read of a debugfs file that blocks is bounded by timeout 5; (2) tests/host/vendor-facts-poll.sh: started BEFORE the boot in its own background job, finds the LUN by our strings, copies the whole used part of the window every 2 s to numbered files, keeps the last complete copy, and fetches every new BEGIN..END block into research/.../vf/NAME the moment it appears; stops at 'DONE' or after 150 s; (3) selftest, programmer review, hashes


<a id="walleye-try-vf3"></a>
### Phone: start tests/host/vendor-facts-poll.sh FIRST in its own background job (never killed by the keeper's cleanup), then boot vf3 twice from the first state; battery first; phone left in Android afterwards; say how many blocks the poller fetched, whether DONE came, and the beat log

Status
: done

Note
: tried twice as asked: no gadget, no window, no blocks (poller fail x2); back as Android 78 s each; see walleye-vf3-tried-twice. Next: coordinator decides - vf2's order alive, vf3's reorder dead; diff the two inits

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: TEST

Rank
: 1


<a id="walleye-vf4-vf2-order-progressive"></a>
### vf4: keep vf2's proven init order up to the gadget bind byte for byte, then append vf3's progressive dump after the bind

Status
: done

Note
: built: boot-vf4.img, 27 checks ok, rebuild identical, selftests ok; research walleye-vf4-built; try queued as walleye-try-vf4

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: boot-vf4.img = vf2's init with ONLY the dump part added after the gadget bind: everything vf2 did before and including the UDC bind unchanged (diff of the init against vf2's shows additions only after the bind step); the added part is vf3's progressive framed dump (BEGIN/END lines, appended, synced, timeout 5 per read); the diff vf2->vf3 is written up in the research row with the likely cause of vf3's death (what it did before the bind that vf2 did not: say it), the diff vf2->vf4 shown; the poller of vf3 reused; checks, selftest, programmer review, hashes


<a id="walleye-try-vf4"></a>
### Phone: start tests/host/vendor-facts-poll.sh FIRST in its own background job with VF_MARK=WALLEYE-VF2 VF_HEAD=16 VF_BLOCKS=1040 VF_OUT=$HOME/Projects/walleye-build/material/vf/2026-11-18-vf4 (never killed by the keeper's cleanup), then boot boot-vf4.img twice from the first state; battery first; phone left in Android afterwards; say how many blocks the poller fetched, whether DONE came, the beat log, steps.txt's last lines (where it stopped), and when the phone left USB

Status
: done

Note
: proven by two tries: 0 blocks fetched, no gadget, back as Android at 78 s both; turning point for the coordinator: vf4 behaves like vf3 (dead), not vf2 - what differs between vf2 and vf4 before the bind

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: TEST

Rank
: 1


<a id="walleye-try-vf-control"></a>
### Controlled repeat: vf2 twice as before, then vf4 twice WITHOUT the poller, to tell the image from the way it was watched

Status
: done

Note
: proven by 4 tries: vf2 repeats (gadget ~50 s, empty header), vf4 dead twice unwatched; poller cleared; next: diff vf4 vs vf2 after the bind, bisect the dump

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: four tries from the first state (battery first, Android on a good slot, adb reboot bootloader), each recorded with the time the gadget appeared (plain lsusb by port, no lsusb -v, no reads of the LUN until 70 s after the jump), the time Android is back, and whether the init's beat/step text appears in a single read at ~70 s of /dev/sdX (massstorage-read.sh as in vf2's tries): order vf2, vf2, vf4, vf4; the finding: does vf2 repeat its ~43 s gadget? does vf4 (identical init to vf2 up to the bind) behave like vf2 when watched the same way? if vf4 is alive unwatched and dead with the poller, the poller (lsusb -v or the LUN reads during enumeration) is what breaks the phone

Rank
: 1


<a id="walleye-vfa-one-source-per-image"></a>
### One hardware source per image on m1's proven structure: vfa = /sys/firmware/fdt (the merged running device tree) + iomem + interrupts + cmdline; vfb = clk_summary; vfc = regulator_summary; vfd = the USB/dwc3 debugfs state

Status
: done

Note
: Built and checked: images in ~/Projects/walleye-build/images-vfx, research walleye-vfx-built; try queued as walleye-try-vfa.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: four images, each = m1 (its init, window file and gadget order byte for byte) plus ONE payload copied into the window file BEFORE the bind (cat to the window file with timeout 5; the payload sizes checked to fit the 2 MiB window, else split across images; the first 512 bytes of the window carry a plain 'WALLEYE-VFx' header, the payload's name and its byte length, then the payload as plain bytes, so the host reads it with massstorage-read.sh and one dd of the LUN; no tar, no gzip, no progressive appends, no poller); a host reader script extracts the payload by the header into the lab material path (the fdt kept as .dtb, with dtc -I dtb -O dts for the readable form); selftest; programmer review; hashes


<a id="walleye-try-vfa"></a>
### Try vfa twice, then vfb, vfc, vfd once each (twice if one dies): which single hardware source reads, which kills

Status
: done

Note
: proven by: vfa twice pass (fdt.dtb/dts kept in material path), vfb alive but clk_summary unreadable rc=1, vfc pass, vfd killed twice (research walleye-vfx-tried). Next: give mainline USB its nodes from the read fdt/iomem/interrupts; usb/dwc3 debugfs read kills the init, so it must not be read in the window.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: vfa twice, then vfb, vfc, vfd once each unless one dies (then twice), each recorded with the time the gadget appeared, the time Android is back, and the reader's one line (pass with the parts, or fail saying killed or hung); the finding: which source reads and which kills; /sys/firmware/fdt kept as fdt.dtb and fdt.dts in the lab material path if vfa passes

Rank
: 1


<a id="walleye-compare-with-the-running-fdt"></a>
### Compare OUR dtb, the alive taimen dtb (pk5) and the phone's RUNNING fdt (vfa): what the bootloader adds or needs, and what our tree lacks; then build the images that test it

Status
: done

Note
: Compared in walleye-fdt-compare; images x1..x7, xa built (walleye-fdt-bisect-x-built); queued walleye-try-fdt-bisect for the keeper; USB nodes: none to add, see the compare row

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: (1) a research row from the three decompiled trees (material path ~/Projects/walleye-build/material/vf/2026-11-18-vfx-vfa-try1/fdt.dts; wpa/pk5's dtb; our out dtb): what the ABL ADDS to the tree it hands the kernel (chosen, memory, reserved-memory entries, board-id/msm-id/pmic-id, cpu/psci/timer fixups, the overlay's changes): present in the running fdt, absent in the source dtbs; what OUR tree lacks that the alive taimen tree has and the running fdt has too (list the nodes and properties that are in BOTH alive trees but not ours: the likely required ones), in order of suspicion; the structural facts (dtb size, number of nodes, phandle count, root compatible, memory node form: reg ranges and cell sizes, whether our /memory exists); (2) images x1..xn = wa/pk5's alive dtb progressively REPLACED toward ours group by group (the other direction from the earlier bisects: start alive, move top-level groups to ours: root props, /memory, /reserved-memory, /cpus, /psci, /timer, /soc nodes in halves), same kernel/init as pk5 (immediate reboot), checks, hashes, expected returns (alive <= 66 s, dead >= 69 s); (3) the nodes our dts needs for USB peripheral on this phone read from the running fdt (usb@a800000, the phys, regulators, clocks, gpios, extcon/vbus detect) as a proposal for dt/msm8998-google-walleye.dts


<a id="walleye-battery-ok-timeout"></a>
### tests/host/battery-ok.sh must not hang when the phone runs Android: bound every fastboot call by a timeout and fall back to adb

Status
: done

Note
: built: adb first then fastboot, each call under timeout -k 1 6, skip exit 2 within 15 s; selftest with hanging fakes passes in 12 s; programmer review done

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: the script reads the battery from adb (dumpsys battery) when adb shows the phone, from fastboot getvar battery-voltage when fastboot does (each call under timeout 10), prints "not measured" and exits 2 when neither answers within 15 s; run with the phone in Android it ends in under 15 s; selftest with fake adb/fastboot in PATH; programmer review


<a id="walleye-try-fdt-bisect"></a>
### Phone: boot x4, x1, x2, x6, x5, x3, x7, xa twice each from the first state; record the sixteen return times

Status
: done

Note
: proven by 16 boots: x1 dead twice (79,78 s), xa dead (78,76), x2-x7 alive. Next: add gpio-reserved-ranges <0 4>,<81 4> to our dtb and try (alive expected)

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: TEST

Rank
: 1


<a id="walleye-pstore-t4-pon-warm-notifier"></a>
### Kernel patch T4: a reboot notifier setting the PON PS_HOLD reset type to warm (read registers from vendor qpnp-power-on first)

Status
: dropped

Note
: DROPPED 2026-12-23 (steward's queue triage, s-w-qt): moot. It was only for the case that T3 failed or a plain reboot had to keep DDR, paused on a witness (UART) or the fdt bisect; since then pstore keeps our kernel's text over the resets the lab meets (research walleye-display-smmu-on-run-2-dies-at-display-subsystem-iommu-group) and the lease petter's way back is sysrq then reboot(2) (decision 2026-12-04-walleye-the-lease-is-an-uptime-deadline-read-by-a-petter-that-enters-the-root). NOT MEASURED: whether pstore keeps a marker over a plain reboot -f; the warm-reset reboot notifier was never written, so nothing goes upstream from it. | Only if T3 fails or a plain reboot must keep DDR; candidate to send upstream

Waits
: paused by decision 2026-11-18-walleye-vendor-kernel-as-instrument: the pstore chase waits for a witness (UART) or the fdt bisect's result

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: research

Proof
: pstore holds the marker after a plain reboot -f

Rank
: 8


<a id="walleye-our-dts-gpio-reserved"></a>
### The cause of our dead dtbs: pinctrl@3400000 lacks gpio-reserved-ranges <0 4>, <81 4> (TZ-protected GPIOs). Put it into OUR dts and build images y1 (init: reboot at once) and y2 (the gadget: ACM console + mass_storage window)

Status
: done

Note
: Built: y1 and y2 by build/build-y.sh (49 checks ok, rebuild identical, hashes in research walleye-y-built); try queued as walleye-try-y (phone, rank 1).

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: (1) dt/msm8998-google-walleye.dts gets the property exactly as in the alive trees and the running fdt (pinctrl@3400000 gpio-reserved-ranges = <0 4>, <81 4>), with a comment naming where it comes from (the phone running fdt, vfa) and why (those pins belong to the secure world: touching them resets the phone) - and the other missing items from walleye-fdt-compare that are cheap and certain (restart@10ac000 qcom,pshold, the apps watchdog) only if the finding says they matter, one commit each so the effect is attributable; (2) images y1 = our kernel (the ml6a one, no earlycon) + OUR dtb with the property + the ml5a immediate-reboot init; y2 = the same + the mainline gadget init of pk5l (ACM shell on ttyGS0 + mass_storage window, watchdog petted 180 s, reboot -f at the end) so the first USB light can appear; expected: y1 alive (<=66 s), y2 shows 1d6b:0104 on the host within ~25 s of the jump (plain lsusb); checks, hashes, programmer review; build recipe reproducible; (3) keep dtbo-overlay-merges.sh passing


<a id="walleye-try-y"></a>
### Phone: boot y1 twice, then y2 twice from the first state; battery first; read return times and the host's lsusb; leave Android on a good slot

Status
: done

Note
: proven by y1 alive x2 (36 s) and y2 gadget 1d6b:0104 at 18 s x2, research walleye-y-tried

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: TEST

Rank
: 1


<a id="walleye-first-mainline-shell"></a>
### The first shell of our own mainline kernel: read y2 over /dev/ttyACM0 - the whole dmesg first, then the facts

Status
: done

Note
: proven by reader pass: 13 answers, dmesg 336 lines; fixed reader's end marker matching the phone's echo

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: A script tests/host/mainline-shell-read.sh (new, in the lab, selftested with a fake tty) opens /dev/ttyACM0 as the lab user the moment it appears, sends commands one at a time with a read timeout, and saves under the lab material path (never into git without redaction): (1) dmesg in full - the first mainline kernel log of this phone; (2) uname -a, /proc/cmdline, /proc/cpuinfo, /proc/iomem, /proc/interrupts, /proc/version; (3) the device list: ls /sys/bus/platform/devices, deferred probes (/sys/kernel/debug/devices_deferred if debugfs is mounted), /sys/class/udc, /sys/class/power_supply, /sys/class/drm, /sys/class/input, /sys/class/regulator; (4) touch /tmp/hold to keep the phone up while reading, then reboot -f. Nothing is written to the phone beyond /tmp. The research row names what the dmesg shows works, what defers or fails (display, touch, UFS, charger, regulators): the real map of the next parts to bring up.

Rank
: 1


<a id="walleye-pmic-spmi"></a>
### PMIC first: bind pm8998 and pmi8998 on the SPMI bus (the first mainline dmesg: 'does not have reg property')

Status
: done

Note
: z1 built (hashes in research walleye-z1-built); try queued as walleye-try-z; the phone result is not known yet

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: walleye-pmic-bound: dmesg has no 'does not have reg property'; /sys/bus/spmi/devices lists the PMIC USIDs; rtc0 and the pon reboot reason are readable

Rank
: 1


<a id="walleye-bringup-order-plan"></a>
### Plan the real bring-up order from the first mainline map and queue the items

Status
: done

Note
: Done 2026-11-18: research walleye-bringup-order-plan-made, decision 2026-11-18-walleye-bringup-order; items queued: pmic-spmi(1), dmesg-clean(2), charger-smb2(3), ufs-readonly(4), usb-net, fuel-gauge, touch-rmi4, display-s6e3fa5, wifi-wcn3990, audio-haptics, radios-research

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: research

Proof
: A research row that orders the bring-up from the first mainline map and the vendor facts (the running fdt, the dmesg of y2, the vendor kernel's regulator_summary): the dependencies between the parts (PMIC and its regulators -> UFS (rootfs) and storage; PMIC/charger -> battery and safe charging while testing; arm-smmu -> UFS DMA, display, USB; clocks (gcc/rpmcc) -> everything; USB networking (a function the host can bind with the lab-prepare rules: ncm with its attributes written the mainline way, ecm or rndis, as the mainline kernel supports them natively) for ssh instead of a serial console; display (S6E3FA5 command-mode through DSI/DPU) and touch (Synaptics RMI4 i2c); audio, modem and Wi-Fi/BT later), the order with what each unlocks and its proof test (the kernel dmesg, a sysfs file, the shell), and for each part the backlog item (build and phone) queued by the research session itself in this base with --needs, proof and note; the first three items after the PMIC get ranks; the research names the parts mainline has for the Pixel 2's chips (panel driver for the S6E3FA5?, touchscreen RMI4, charger smb2 (pmi8998), fuel gauge, haptics DRV2624, audio WCD934x/TAS2557) and which would need new drivers (upstream candidates)


<a id="walleye-charger-smb2"></a>
### Charger and battery: enable pmi8998's smb2 charger (qcom_smbx) with a monitored battery of 2700 mAh / 4.4 V

Status
: done

Note
: c1 built (research walleye-c1-built), try queued as walleye-try-c1; proof walleye-charger-online comes from that try

Blocked by
: walleye-pmic-spmi

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: walleye-charger-online: a power_supply of type USB appears, its online flag follows the cable, and the battery voltage rises while connected

Rank
: 3


<a id="walleye-audio-haptics"></a>
### Haptics (DRV2624) and speaker amps (TAS2557) with the WCD934x codec: drivers to write or port

Status
: done

Note
: Research done 2026-11-19: decision 2026-11-19-walleye-audio-haptics-way; steps are walleye-audio-haptics-read onward.

Blocked by
: walleye-ufs-readonly

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: research

Proof
: research row naming the driver path of each; then walleye-haptics-felt and walleye-tone-heard (a person)


<a id="walleye-radios-research"></a>
### Research items for modem, sensors (SLPI), camera, NFC, fingerprint and deep sleep: one question each

Status
: done

Note
: Six research rows (walleye-*-way), decision 2026-11-19-walleye-radios-way, six backlog items, four failing checks in tests/health/base.

Blocked by
: walleye-ufs-readonly

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: research

Proof
: a research row per component with the chosen way and its failing test, as research-a-feature says


<a id="walleye-try-z"></a>
### Try z1 once from slot b with the shell reader waiting; read the PMIC result

Status
: done

Note
: Superseded by walleye-try-z3 (z3 contains the PMIC dtb of z1 and the gpucc fix of z2).

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: sh tests/host/pmic-dmesg-check.sh DIR passes on the reader's output of z1 (images-z/boot-z1.img sha256 4abbac7d...fa2a): no reg-less spmi node of ours, /sys/bus/spmi/devices has 0-00 0-01 0-02 0-03, no probe of them failed

Rank
: 1


<a id="walleye-try-z2"></a>
### Try z2 once from slot b with the shell reader: is the dmesg clean of the smmu -110?

Status
: done

Note
: Superseded by walleye-try-z3 (z3 contains the PMIC dtb of z1 and the gpucc fix of z2).

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: walleye-dmesg-clean: sh tests/host/dmesg-clean-check.sh DIR passes (smmu part: no -110 line; the serial and phandle parts are still expected to fail)

Rank
: 2


<a id="walleye-try-y2-control"></a>
### Control: y2 once with the reader, then z1 once: is the silent ttyACM0 of z1 the new dtb or the reader

Status
: done

Note
: proven by two tries: y2 and z1 both silent to the reader; the fault is the reader or the init's tty, not z1's dtb. Next: z1 variant with a banner every 2 s on ttyGS0 and a kmsg marker per step (builder), and a raw cat of the tty before any command

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: Two tries in this order, from slot b, battery first, the same reader (tests/host/mainline-shell-read.sh) started the same way before the boot: (1) y2 (the image that gave the first dmesg, lab PR 155) once: does the shell answer? (2) z1 once. For each: the time the gadget and /dev/ttyACM0 appear, whether the reader's first command gets an answer and after how long, the raw bytes the tty returns in the first 10 s (even if the reader finds no end marker), the host's dmesg lines for the gadget (cdc_acm bound? ttyACM0 created? disconnects?) and the lsusb -v of the device; and when the phone is back. The finding: is z1's silence in the new kernel/dtb (PMIC nodes: a hang or panic in userspace start, a changed probe order) or in the reader/timing (then y2 is silent too today)? If y2 answers and z1 does not, the next step is a z1 variant: the same init with the shell loop writing a banner to /dev/ttyGS0 every 2 s from the start (so the tty shows life even before it reads), and a kmsg marker per init step; to be built by a builder (queue it).

Rank
: 1


<a id="walleye-try-y2-old-reader"></a>
### y2 with PR 155's exact reader: is the silence the reader change or the host

Status
: done

Note
: proven by research walleye-y2-old-reader-tried: old reader also silent, only the tty echo arrived; reader change not the cause, host not deaf; next: walleye-build-banner-init

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: Run y2 (the image whose shell read worked in lab PR 155) from slot b, battery first, with the reader EXACTLY as it was at lab commit 733052d (git show 733052d:tests/host/mainline-shell-read.sh > a scratch copy, run that copy, not the current one), started before the boot as in the first read; record: bytes received and the first answer. Then, if it reads: the same y2 with the current reader (main) on a second boot, to confirm the reader change (commit 17ab08e, PMIC change touched the script) is the cause; the diff of the two readers goes in the record; if the old reader also gets 0 bytes, the host is the cause: record the tty settings as the reader opens it (stty -F /dev/ttyACM0 -a), fuser /dev/ttyACM0, ls -l, getfacl, systemctl is-active ModemManager, and the host's dmesg lines for the gadget, from the failing moment; do not change the host.

Rank
: 1


<a id="walleye-build-banner-init"></a>
### Build a banner init: y2's kernel and dtb with an init that writes a banner to /dev/ttyGS0 every 2 s from the start and a kmsg marker per step

Status
: done

Note
: Built 2026-11-18: images-banner/boot-banner.img sha256 3d9320f01567a9824f1371a218fa397cbedc4eb996e9409b613a458878a4a081, 40 checks, rebuild identical, reviewed; research walleye-banner-built; try queued as walleye-try-banner.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: banner image built with build checks, rebuild identical

Rank
: 1


<a id="walleye-try-c1"></a>
### Try c1 once from slot b with the shell reader: does pmi8998's charger probe, and is online 1 with the cable in?

Status
: done

Note
: superseded by c2 (walleye-try-c2): c1 was on z3's silent-ash init, z7's command loop answers

Blocked by
: walleye-charger-on-z7

About
: walleye-charger-smb2

Opened
: 2026-11-18

Proof
: walleye-charger-smb2: sh tests/host/charger-check.sh DIR passes on the reader's output of c1 (images-c1/boot-c1.img sha256 ddae19b523f2a68d902755f0e57d53c3b98c74b9b146d372bc40ea307aaee0c0)

Rank
: 3


<a id="walleye-try-banner"></a>
### Try banner once from slot b with a plain cat of ttyACM0: are the banner bytes on the host?

Status
: done

Note
: proven by banner-check.sh pass on a root read of ttyACM0 (7 lines, beats increasing); plain-user read was Permission denied: host needs uucp/udev for mll (author's call) - coordinator told

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: walleye-banner-seen: sh tests/host/banner-check.sh FILE passes on 'cat /dev/ttyACM0 > FILE' of banner (images-banner/boot-banner.img sha256 3d9320f01567a9824f1371a218fa397cbedc4eb996e9409b613a458878a4a081)

Rank
: 1


<a id="walleye-host-tty-rule"></a>
### The gadget's tty rule does not apply: ttyACM0 stays root:uucp 0660 for the lab user

Status
: done

Note
: Closed: not a host fault. The banner image's serial was walleye-banner, not walleye-first-boot, so the rule rightly did not apply (orchestration, host kernel log 10:06:55). Fix: walleye-banner-serial-fix.

Waits
: orchestration (lpoco host prepare): the rule does not reach the ttyACM node

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Proof
: Find why /etc/udev/rules.d/70-lpoco-google-walleye.rules (GROUP users, MODE 0660, TAG uaccess; SUBSYSTEM tty, ATTRS serial walleye-first-boot) leaves /dev/ttyACM0 as root:uucp 0660 for the lab user: with the gadget up (a keeper holds the phone: ask the coordinator for a window or look at the next keeper try's record) run udevadm info -a -n /dev/ttyACM0 (does ATTRS serial walleye-first-boot match on a parent?), udevadm test of the node (rule order against 60-serial.rules and 50-udev-default.rules, which rule sets GROUP last), ls -l and getfacl at the moment of the try. Fix in the lpoco host prepare manifest (device.toml [host]) not by hand. Then the root-exec use of decision 2026-11-18-walleye-tty-read-through-root-exec ends.


<a id="walleye-reader-eacces-retry"></a>
### The host readers retry the device node while it says Permission denied (the uaccess ACL arrives a moment after the node)

Status
: done

Note
: Built; selftest 21 ok; walleye-try-z already queued (phone, rank 1)

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: tests/host/mainline-shell-read.sh (and the other readers that open a device node the same way) retry opening the node while it answers 'Permission denied', for up to 20 s in 0.5 s steps, set raw mode themselves (stty -F NODE raw -echo -hupcl), and give up with a fail line that says what they saw (the node's owner, group and ACL, the serial of the usb parent, who holds the port, whether the udev rule file is present); selftest with a fake denied for the first 3 s; NO root-exec, no chmod, no sudo (decision 2026-11-18-walleye-banner-serial-not-root-exec); programmer review

Rank
: 2


<a id="walleye-banner-serial-fix"></a>
### init-banner writes the wrong USB serial (walleye-banner): the host rule did not apply; fix it and check every init

Status
: done

Note
: Built 2026-11-18: images-banner2/boot-banner2.img sha256 680c0aa730d294e3d9c23a23c3abc4db993cfaff059e805229e4af6244ce9888, 41 checks, rebuild identical, reviewed; research walleye-banner2-built; check-init-serials.sh over every init; try queued as walleye-try-banner2.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: build/initramfs-mainline/init-banner writes the USB serial walleye-first-boot (the product string may stay 'Pixel 2 walleye (mainline banner)'); build-banner*.sh gets the same serial check build-mainline-light.sh has for init-ml (it fails when an init writes another serial); a rebuilt boot-banner2.img (everything else equal to boot-banner.img), 40+ checks, programmer review, hashes; every other init of ours is checked for the serial too (grep over build/initramfs-*/init*: one answer, walleye-first-boot, anything else fails the checks)

Rank
: 1


<a id="walleye-reader-drop-root-exec"></a>
### Drop the root-exec fallback from the shell reader: the no-root decision stands (2026-11-18-walleye-banner-serial-not-root-exec)

Status
: done

Note
: Done: root-exec dropped from the reader; selftest 19 ok; still-denied fails with owner, group, ACL, usb serial, holders.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: tests/host/mainline-shell-read.sh no longer calls lab-agent root-exec anywhere (grep finds no root-exec in tests/host and build): the retry on Permission denied stays (20 s), the fail line says what it saw (owner, group, ACL, the usb parent's serial, who holds the port); the selftest's root-exec cases are replaced by a case where the tty stays denied and the script fails cleanly with that detail; the OUT/root-exec.log mention is removed; the other readers stay as they are; programmer review

Rank
: 1


<a id="walleye-try-banner2"></a>
### Try banner2 once from slot b with a plain cat of ttyACM0 as the lab user: do the banner bytes reach it?

Status
: done

Note
: proven by banner-check pass on banner2.cap: 29 lines, beats increasing

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: walleye-banner-seen: sh tests/host/banner-check.sh FILE passes on 'cat /dev/ttyACM0 > FILE' as the lab user (no root) of banner2 (images-banner2/boot-banner2.img sha256 680c0aa730d294e3d9c23a23c3abc4db993cfaff059e805229e4af6244ce9888)

Rank
: 1


<a id="walleye-try-z3"></a>
### Try z3 once from slot b with the shell reader: is the dmesg fully clean?

Status
: done

Note
: Superseded by walleye-try-z4 (z4 = z3 + the init change that makes the shell answer).

Blocked by
: walleye-shell-reliable

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Proof
: walleye-dmesg-clean: sh tests/host/dmesg-clean-check.sh DIR passes on the reader's output of z3 (images-z3/boot-z3.img sha256 9bc4ec19939b411531ed3dbbb8a931018ddebdcc66b903bd2757ac05d5031f98)

Rank
: 1


<a id="walleye-shell-reliable"></a>
### Make the ACM shell answer reliably: the phone's tty must not hang up between commands, and the reader must keep one fd open (z4)

Status
: done

Note
: Built 2026-11-18: build/build-z4.sh (z3 + init-z4 only, rebuild identical, boot-z4.img sha256 4115db3e2c678919cb3d3bd725d5065bbbbac1e6026732989c1eca3590043b20), reader keeps one fd, selftest 26 ok with a hang-up-on-close fake that fails the old reader; programmer review fixed (no cttyhack, retry failed open, HUP). Try queued as walleye-try-z4.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: Two changes that together make the ACM shell reliable, each its own commit: (1) the init (build/initramfs-mainline/init-pk5l and the one the z images use): before the shell starts, `stty -F /dev/ttyGS0 raw -echo -hupcl` (so that a host closing and reopening the port does not hang up the shell's terminal), the shell loop respawns at once (no sleep), and the shell is started with `setsid` and `cttyhack`-style controlling terminal if busybox has it (say what applets exist), so `ash -i` has a tty; a kmsg line per (re)start of the shell with a counter; (2) tests/host/mainline-shell-read.sh holds ONE file descriptor open on the tty for the whole session (exec 3<>"$TTY"), writes each command to fd 3 and reads answers from fd 3 with a per-command timeout, never reopening the node per command (line 50's per-command redirection closes the port after each command, which hangs the phone's shell up); the selftest's fake phone is changed to reproduce the hang-up on close (a fake that exits its 'shell' when the node is closed) so the old reader fails the selftest and the new one passes; the image z4 = z3 with only the ramdisk's init changed, 35+ checks, programmer review, hashes

Rank
: 1


<a id="walleye-stale-waits-on-done"></a>
### Stale waits: waits and blocked_by naming items that are done

Status
: done

Note
: Done 2026-11-18: waits naming done items cleared on dmesg-clean, code-hygiene-rust-ci, display, fuel-gauge; done items closed (bootimage, first-fastboot-boot, load-error-uart, loaderror-dtbo-stub, host-access-via-lab-prepare, initramfs-usb-gadget).

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18


<a id="walleye-dmesg-clean"></a>
### Clean the z6 dmesg: dts disables adreno_smmu (gpu_gx GDSC stuck, smmu deferred for ever); reader mounts debugfs

Status
: done

Note
: built: images-z7 (research walleye-z7-built); try queued as walleye-try-z7

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: walleye-dmesg-clean: no 'gpu_gx status stuck' WARN, no 5040000.iommu deferred line, devices_deferred readable and listing only the known overlay nodes

Rank
: 2


<a id="walleye-code-hygiene-rust-ci"></a>
### Remove the C probe of the ffs helper (build/ffs-acm/ffs-acm.c and what only builds n3 from it) once n3r is tried

Status
: done

Note
: Done with walleye-use-lpoco-ffs-acm: the C probe and its n3-only scripts are removed; n3r was tried (walleye-ffs-rust-try) and the route is parked.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: build/ffs-acm/ffs-acm.c and anything that only builds n3 from it removed (n3's recorded hashes stay as history; n3r is the image to try); the lab's checks pass; read back from main


<a id="walleye-try-z4"></a>
### Try z4 once from slot b with the one-fd shell reader: does the ACM shell answer, and is the dmesg fully clean?

Status
: done

Note
: tried once (research walleye-z4-tried-once); superseded by walleye-try-z5, which reports the shell's state

Blocked by
: walleye-banner-shell

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Proof
: walleye-dmesg-clean: sh tests/host/mainline-shell-read.sh answers all 21 files on z4 (images-z4/boot-z4.img sha256 4115db3e2c678919cb3d3bd725d5065bbbbac1e6026732989c1eca3590043b20) and sh tests/host/dmesg-clean-check.sh DIR passes on its dmesg

Rank
: 1


<a id="walleye-banner-shell"></a>
### z5: the banner (it works) reports the shell's state, so the silent shell explains itself

Status
: done

Note
: z5 built (research walleye-z5-built): boot-z5.img fee768d62219fd08ce1e90618ea5a7977dd3ca1c762b6a4563f9ca92dfcc8dd9; try queued as walleye-try-z5

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: boot-z5.img = the banner2 init (its banner on /dev/ttyGS0 works, read by the lab user with a plain cat, lab PR 182) PLUS the console block of init-z4 started in the background, and the banner line extended with the shell's state: shell started yes/no, restart count, the shell pid and whether it is alive (kill -0), the exit status of the last run, and the first error text of its start (stderr of the shell start captured into a file in /tmp and its first line in the banner); the banner keeps going when the shell dies; also a one-time line with what busybox offers (busybox --list | grep -c, and whether 'ash', 'sh', 'cttyhack', 'setsid', 'stty' are there) and `stty -F /dev/ttyGS0 -a` summarized (echo/icanon/hupcl); a kernel + dtb equal to z3/z4's; checks like banner2's and z4's, the serial check; the host test banner-shell-check.sh: reads the banner with a plain cat for 60 s, prints the last banner line and passes when it shows a live shell; programmer review; hashes

Rank
: 1


<a id="walleye-try-z5"></a>
### Try z5 once from slot b: a plain cat of the banner for 60-90 s says why the shell is silent

Status
: done

Note
: proven by banner-shell-check: pass, live shell, start count steady (research walleye-z5-tried)

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: walleye-banner-shell-check: sh tests/host/banner-shell-check.sh runs (cat of /dev/ttyACM0, 60 s; images-z5/boot-z5.img sha256 fee768d62219fd08ce1e90618ea5a7977dd3ca1c762b6a4563f9ca92dfcc8dd9) and its last banner line is recorded as research: it shows what is wrong with the shell. Battery first, phone left in Android.

Rank
: 1


<a id="walleye-try-z5b"></a>
### z5 again with the host tty raw/no-echo the moment it appears: is the shell drowned by the host's echo of the banner?

Status
: done

Note
: tried once 2026-11-18 (second round, plain background reader, research walleye-z5b-tried-raw-tty): raw -echo removes the '> ' and 'Permission denied' noise (0 of each in a 30 s capture) but the shell still returns no command output, only banner beats; next item: z6 = z5 with the banner stopped (or sent to /dev/kmsg only) once the shell is up, so the shell's answers are alone on ttyGS0

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: z5 once from slot b with the HOST tty put in raw, no-echo mode the moment the node appears, before anything is read: `stty -F /dev/ttyACM0 raw -echo -hupcl` in a tight loop started before the boot (poll for the node every 0.1 s, run stty at once, once per appearance; note how many bytes had already arrived), THEN the banner capture for 30 s (cat), THEN tests/host/mainline-shell-read.sh (one fd, raw) once, after the banner shows 'shell alive'. Record: (a) did the '> ' prompts and 'ash: /: Permission denied' lines disappear with the host tty raw? (b) do the reader's commands now get answers (dmesg, uname)? (c) if not, the banner line's shell fields at the time. Expected if the hypothesis holds: the host tty has ECHO on by default, so every banner line the phone writes is echoed back into the phone's tty, the shell reads the banner text as commands ('> ' = an unfinished quote, 'ash: /: Permission denied' = a line parsed as running /), which also swallows the real commands. Then z4 and y2 were never silent for lack of a shell, only drowned: the reader must set the host tty raw/-echo BEFORE the first byte can arrive (stty in a loop on appearance), and the init should ignore input lines for a few seconds after start (or the shell start should wait for the first line from the host). Record the decision text for the reader in the record. Battery first; phone left in Android.

Rank
: 1


<a id="walleye-command-loop"></a>
### z6: replace the silent interactive ash by a plain read/exec command loop on ttyGS0 (the banner stays)

Status
: done

Note
: built: images-z6 (research walleye-z6-built); try queued as walleye-try-z6

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: boot-z6.img = z5 (banner2 + shell state in the banner) with the console block REPLACED by a command loop that needs no interactive ash, no job control and no controlling terminal: after stty -F /dev/ttyGS0 raw -echo -hupcl, `while :; do IFS= read -r line < /dev/ttyGS0 || { sleep 0.2; continue; }; [ -n "$line" ] || continue; sh -c "$line" > /tmp/out 2>&1; cat /tmp/out > /dev/ttyGS0; printf '\n__END_%s__\n' "$n" > /dev/ttyGS0; done` (the end marker carries the command counter, which the reader matches) - read the existing reader's marker convention in tests/host/mainline-shell-read.sh and use exactly that marker, so the reader works unchanged; the banner keeps running (its lines are tagged WALLEYE-BANNER so the reader can ignore them) and also reports the loop's state (commands run, last command, last rc); banner lines never carry the end marker; check script, selftest with a fake phone running the same loop in a pty (the loop is tested on the host with a pty pair so the claim 'a line in gets an answer out' is measured); programmer review; hashes

Rank
: 1


<a id="walleye-try-z6"></a>
### Try z6 once from slot b: do commands answer on the plain read/exec loop?

Status
: done

Note
: proven: commands answered on the loop, dmesg 590 lines with Linux version (research walleye-z6-tried)

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: z6 once from slot b (images-z6/boot-z6.img sha256 7f8af938a4a5c07197f81d306e4f7122f358a6fd657db6b53898bd8bbe94a97a): the host stty loop (stty -F /dev/ttyACM0 raw -echo -hupcl at each appearance) + banner capture 20 s + tests/host/banner-loop-check.sh on it + the reader tests/host/mainline-shell-read.sh (one fd) as plain background processes (decision 2026-11-19-walleye-reader-plain-background-process); if commands answer: dmesg in full, the facts, the PMIC check; battery first; phone left in Android. Record whether the banner says loop=[started=yes ...] and whether the reader got dmesg ('Linux version').

Rank
: 1


<a id="walleye-z6-dmesg-map"></a>
### Read the first full dmesg of our own kernel (z6: 590 lines): every warning, deferral and failure with its cause, and queue the fixes in order

Status
: done

Note
: Mapped in research walleye-z6-dmesg-mapped; decision 2026-11-18-walleye-z6-dmesg-fix-order; items queued: dmesg-clean (2), try-c1 (3), ufs-readonly (4)

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: research

Proof
: A research row that reads the full dmesg of the z6 try (the keeper's saved material path in the lab-material directory; the research row walleye-z6-tried names it): every line that is a warning, error, deferred probe, 'failed', timeout or 'not found', each with its cause as far as the kernel source and our dts show (a missing node, a missing driver in our config, a supplier, a clock, a regulator, a firmware), grouped by part (PMIC/regulators, clocks, smmu, UFS, display, touch, charger/fuel gauge, USB, serial, remoteprocs, sensors); what already works as proved by lines (SPMI 0-00..0-03, USB udc, watchdog, ramoops, RPM regulators); and for every group the backlog item (build, with --needs, rank and proof) queued by the research session itself, ordered by the bring-up order decision (2026-11-18-walleye-bringup-order): the dmesg-clean work (smmu timeout, serial supplier, phandles) is the first, then charger (c1 rebuilt on the z6 init), UFS read-only, then USB networking, touch, display; the first phone items carry the z6 init and the plain background reader so every later try reads its dmesg and /sys facts automatically (a keeper recipe in the item)

Rank
: 1


<a id="walleye-boot-image-align"></a>
### Kernel image misaligned at boot: check the boot image kernel offset against a 2 MiB boundary

Status
: done

Note
: Recorded as the bootloader's (research walleye-boot-image-align-is-the-bootloaders): stock, taimen and LineageOS all use kernel offset 0x8000; no image change. Optional try (kernel_offset 0x200000, ramdisk clear of the Image) not queued: harmless line.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: walleye-dmesg-clean: no '[Firmware Bug]: Kernel image misaligned' line, or recorded as the bootloader's

Rank
: 9


<a id="walleye-try-z7"></a>
### Try z7 once from slot b: is the dmesg free of the gpu_gx WARN and the smmu deferral?

Status
: done

Note
: proven by dmesg-clean-check pass on z7 (research walleye-z7-tried)

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: z7 once from slot b (images-z7/boot-z7.img sha256 2dc6ff0e13dc042086ee2f46be91afc35944ae87c4a242e36cda28934d107b30), the z6 recipe (walleye-try-z6: host stty loop, banner capture, banner-loop-check, the reader mainline-shell-read.sh as plain background processes); then tests/host/dmesg-clean-check.sh on the reader's directory must say pass (no gpu_gx status stuck WARN, no 5040000.iommu deferral, devices_deferred listing only the known overlay nodes); phone left in Android. Record the result as research.

Rank
: 1


<a id="walleye-charger-on-z7"></a>
### c2: the charger (c1's work) on the z7 base, so its try is read through the working command loop

Status
: done

Note
: c2 built: images-c2/boot-c2.img sha256 262d6a2c69658ff9167e710a61adc624a5aec7752a8b46ad68a1af6417d6d86c; 30 checks ok, rebuild identical; tried by walleye-try-c2

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: boot-c2.img = z7 (our kernel, the z7 dtb with adreno_smmu off, the z6 command-loop init with the banner, the reader recipe) + the charger work of c1 (SMB2 charger/rradc built into the kernel; the charger and the 2700 mAh / 4.4 V battery nodes in the dtb): only the kernel config and the dtb differ from z7; the c1 diff re-applied on z7's sources by script; checks as z7's and c1's; tests/host/charger-check.sh (it exists from the c1 item) reads, through the reader, /sys/class/power_supply (the charger's online, status, voltage_now, current_now, health, type) and the dmesg lines of the charger driver; programmer review; hashes

Rank
: 1


<a id="walleye-kernel-pmic-wdt"></a>
### walleye's v7.3 kernel with the PMIC watchdog series (linux-phone-oco/linux topic/pmic-wdt-wake-in-suspend) and &pm8998_wdt enabled, wakeup-source

Status
: done

Note
: z8 built: ~/Projects/walleye-build/images-z8/boot-z8.img (sha256 797778f2...dce0b5), build/build-z8.sh checks all ok; kernel out ~/Projects/walleye-build/out-z8, tree wt-k-z8 at e123d3bff.

About
: deep-sleep

Opened
: 2026-11-18

Needs
: build

Proof
: pmic-wdt-bites

Rank
: 2


<a id="walleye-try-c2"></a>
### Try c2 once from slot b with the command loop: does pmi8998's charger probe, and is online 1 with the cable in?

Status
: done

Note
: tried once: charger deferred on tps61099 supplier, charger-check fails (research walleye-c2-tried); the fix is item walleye-charger-wait-tps61099

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: walleye-charger-smb2: sh tests/host/charger-check.sh DIR passes on the reader's output of c2 (images-c2/boot-c2.img sha256 262d6a2c69658ff9167e710a61adc624a5aec7752a8b46ad68a1af6417d6d86c)

Rank
: 1


<a id="walleye-charger-wait-tps61099"></a>
### c2's charger defers on supplier tps61099 (no driver): decide how the dts lets pmi8998's charger probe, then build c3

Status
: done

Note
: Superseded by walleye-charger-supplier (decision 2026-11-18-walleye-charger-supplier-permissive-then-modelled): c3 then c4.

About
: walleye-charger-smb2

Opened
: 2026-11-18

Needs
: research


<a id="walleye-charger-supplier"></a>
### c3 (fw_devlink=permissive) then c4 (tps61099 as a fixed regulator): the charger's deferral

Status
: done

Note
: c3 built and tried (charger probes with permissive); c4 built 2026-11-18, boot-c4.img 773fa74d..., research walleye-c4-built, decision 2026-11-18-walleye-tps61099-fixed-regulator-supplier-disabled; the try is walleye-try-c4

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: boot-c3.img = c2 with only the command line changed (fw_devlink=permissive added; every other byte of the image equal to c2's: kernel, dtb, ramdisk, header, footer); checks as c2's, the cmdline diff shown, hashes. Then, only after c3's try shows the charger working: c4 = c2 + the tps61099 as a regulator-fixed node (gpio from the running fdt) with the default fw_devlink, built by a second run of this item (keep the item open until c4 is built, rank unchanged); programmer review each

Rank
: 1


<a id="walleye-try-c3"></a>
### Try c3 (c2 + fw_devlink=permissive) once from slot b with the command loop: does the charger probe now, with a power_supply class?

Status
: done

Note
: tried 2026-11-18: walleye-charger-smb2 pass (research walleye-c3-tried); hang afterwards: walleye-c3-hung-wait-then-power-cycle

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: walleye-charger-smb2: sh tests/host/charger-check.sh DIR passes on the reader's output of c3 (images-c3/boot-c3.img sha256 d8d975650bc570833f21989b584feda4eac5bca387972c456fb52e541011a401)

Rank
: 1


<a id="walleye-needs-power-cycle-after-pmic-bite"></a>
### Walleye is off after the PMIC watchdog bite: hold power 15 s (author's hands), then check fastboot

Status
: done

Note
: Done 2026-11-18 14:11Z: after the author held Power ~15 s the phone came back as Android (adb device FA81N1A00790, 18d1:4ee7), so the PMIC bite ends in a power-off that a hold of the power button undoes; a bite is not a restart (decision 2026-11-18-walleye-no-pmic-bite-until-reset-type); no further bite until walleye-pmic-bite-reset-type says otherwise.

Waits
: the author's hands: hold power about 15 s, then see whether it reaches fastboot or Android

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone


<a id="walleye-pmic-wdt-proof"></a>
### Prove the PMIC watchdog way back on walleye (pm8998): it bites unpetted, and its bark wakes a suspend

Status
: open

Note
: pmic-wdt-bites proven on z9 (pass, 20 s). pmic-wdt-wakes-in-suspend waits for walleye to suspend at all. Phone left off after the bite: see walleye-needs-power-cycle-after-pmic-bite. | 2026-12-23, walleye-lab-cleanup: walleye-pmic-wdt-bite-try-warm is dropped as superseded (walleye-try-pmic-wdt-v1 ran: the bite reset the phone, which came up in off-mode charging); the bites with S2 type 0x07 and 0x01 are walleye-wdt-bite-pon-reasons-read, which this now waits on.

Blocked by
: walleye-wdt-bite-pon-reasons-read

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Proof
: pmic-wdt-bites,pmic-wdt-wakes-in-suspend

Rank
: 34


<a id="walleye-pmic-bite-reset-type"></a>
### Why the PMIC bite powered the phone off (z9) and how to make a bite a restart

Status
: done

Note
: Answered: research walleye-pmic-bite-reset-type-how-it-stands; decision 2026-11-18-walleye-pmic-bite-read-then-warm; items walleye-pmic-wdt-read-s2-regs, -readback-image, -bite-try-warm

About
: deep-sleep

Opened
: 2026-11-18

Needs
: research

Proof
: A research row, from the pm8998 and PON sources in the kernel tree used by the build (drivers/input/misc/pm8941-pwrkey, drivers/power/reset/qcom-pon.c, the PMIC watchdog series of the upstreams lane at topic/pmic-wdt-wake-in-suspend e123d3bff, the dtbs of the running fdt for the pon node) and public documentation: what reset type the PM8998 S2 stage (the watchdog's bite) performs by default and what the vendor kernel (the running fdt, vfa material) configures (the qcom,pon properties: s3-debounce, the S2 reset type and timer; pon-cfg registers), why the z9 bite powered the phone off (a SHUTDOWN type: normal on a PMIC whose default S2 reset type is shutdown, versus HARD_RESET/WARM_RESET), how the kernel sets the S2 reset type (the qcom-pon driver's reboot-mode, the register PON_PS_HOLD_RESET_CTL / PON_KPDPWR_RESET_S2_CTL, the property names in the driver) and the one-image change that makes a bite restart the phone: the dts/config change, the expected observation, and a way back that needs no hands (say what stops the next bite from being a dead phone: e.g. the reset type set in the same init before arming, read back from the register through the shell). Also what the bite proved and what stays unproven for the upstream row (the series bites; its reset type is a board setting, not the series' fault). Queue the build item with its proof, and the phone item (blocked by the build) with the way back; do NOT queue any bite try before that

Rank
: 1


<a id="walleye-c3-hung-wait-then-power-cycle"></a>
### Walleye is hung in c3 (mainline, silent): wait, then power cycle (hold 15 s), then check fastboot

Status
: done

Note
: Closed: the phone is in Android (adb device, 18d1:4ee7) since 14:57Z; the 'hang' is unproven (research walleye-c3-hang-unproven); no hands were needed.

Waits
: the author's hands, only if it has not come back by itself

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Rank
: 1


<a id="walleye-try-c4"></a>
### Try c4 (c2 + tps61099 modelled, default fw_devlink) once from slot b with the command loop: does the charger probe without permissive?

Status
: dropped

Note
: DROPPED 2026-12-23 by walleye-builder under item walleye-lab-cleanup (the Top's ruling of 2026-12-23 on that item: an item closed by inference is dropped, not marked done; and the coordinator's word of 2026-12-23 naming this one; research walleye-lab-inventory, group charger-hang-chain-moot). Moot: the charger is online on the proven kernel, where its driver is built in (research charger-root-run-47: pmi8998-charger type USB, online 1 on 7.3.0-proven-4). NOT measured: c4's charger probe at its point (c2 plus tps61099 modelled, default fw_devlink, without permissive; no run of c4 is recorded), nor the c6 hang itself. | WAITS, not for the keeper now: see the waits. Coordinator 2026-11-19: moved out of the keeper's order.

Waits
: the c5/c6 restart gate (research walleye-c3-hang-how-it-stands): c4 probes the charger at boot and is expected to hang as c3 did; never a first try; its image has UFS on

Blocked by
: walleye-ufs-off-gate

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: walleye-charger-smb2: sh tests/host/charger-check.sh DIR passes on the reader's output of c4 (images-c4/boot-c4.img sha256 773fa74d4a6acd8f5c3f4518b44e254ad01f926f43877cdc141dd3d614429692); the dmesg names no tps61099 supplier wait

Rank
: 4


<a id="walleye-c3-hang-why"></a>
### Why the phone hangs in c3 (charger probed) and no restart works

Status
: done

Note
: Answered by research walleye-c3-hang-how-it-stands: the SoC never reset (host journal), the charger probe is the only visible change; way back = restart gate then c5/c6 (decision 2026-11-18-walleye-restart-gate-before-charger-try).

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: research

Proof
: A research row: why c3 (c2 + fw_devlink=permissive, charger probed and online) does not restart the phone while c2 (charger deferred) always did: the init's self-reboot (reboot -f / sysrq b) and the reader's reboot -f both failed to restart it and it stayed on the USB bus with the gadget up and the shell silent for 27+ minutes (since 14:13Z, still hung at 14:40Z), which also means the SoC watchdog did not bite. Look at: what the init of c3 does after the charger probe (the banner/command loop alive? the init blocked on a tty write), what the charger driver (qcom_smbx / smb2 on pmi8998) does on reboot or sysrq b (a charging-mode hold in the PMIC after a reset request while a charger is online? a pending reset waiting for the charger's state), the PMIC reset path in this kernel (psci SYSTEM_RESET versus the PON driver), the watchdog (kpss-wdt opened or not in this init? why no bite), c3's kernel log read out of the phone's ramoops after the power-cycle (if the pstore of c3's boot survived: ask the keeper to read /sys/fs/pstore and /data/vendor_ce/0/ramoops after the author's hold), and the way back for any image that probes the charger: a restart path that is proved BEFORE the image is used for a long try (e.g. the c4 try: first try with a short init hold and reboot proven on a charger-less kernel, or the init stopping the charger via sysfs before reboot); queue the build and phone items accordingly

Rank
: 1


<a id="walleye-restart-gate"></a>
### Restart gate: tests/host/restart-check.sh says from the host journal whether the gadget left the USB bus within 200 s

Status
: done

Note
: Landed with research walleye-c3-hang-how-it-stands. The keeper runs it on every try's host journal slice: journalctl -k -o short | grep 'usb 3-2' since the boot command; pass = a USB disconnect within 200 s of the 1d6b:0104 enumeration.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Proof
: sh tests/host/restart-selftest.sh (5 ok: c2 pass, c3 fail)


<a id="walleye-build-c5"></a>
### Build c5: c4's dtb, the charger driver as a module (CONFIG_CHARGER_QCOM_SMB2=m, .ko in the ramdisk), init loads it only when the command line says walleye.charger_after=SECONDS

Status
: done

Note
: built: boot-c5.img and boot-c6.img in ~/Projects/walleye-build/images-c5 (SHA256SUMS-c5); research walleye-c5-built; the try is walleye-try-c5, then walleye-try-c6

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: build-c5.sh checks ok and rebuild identical; the image differs from c4's only in kernel config line, ramdisk (module + loader) and cmdline

Rank
: 1


<a id="walleye-try-c5"></a>
### Try c5 once from slot b (module NOT loaded): the restart gate must pass - c4's dtb alone restarts

Status
: done

Note
: proven by tests/host/restart-check.sh: pass, gadget left the bus 180 s after enumerating (research walleye-c5-tried)

Blocked by
: walleye-build-c5

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: sh tests/host/restart-check.sh JOURNAL passes on the host journal of the try

Rank
: 1


<a id="walleye-phone-state-witnesses"></a>
### One phone-state check that reads adb, fastboot, the USB bus and the tty's answer, and says 'not known' when they disagree (never 'hung' from lsusb alone)

Status
: done

Note
: tests/host/phone-state.sh + phone-state-selftest.sh (fake adb/fastboot/sysfs/tty; 14 cases pass; programmer review done, 7 findings fixed: tty set raw -echo -hupcl clocal and taken from the gadget's own interface, adb states other than device are not-known, age not measured). Not yet run on the real phone; wiring restart-check.sh and the try recipes to call it is the keeper's next use.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: tests/host/phone-state.sh (new, selftested with fake adb/fastboot/lsusb/sysfs): reads SEVERAL witnesses and classifies, never from lsusb alone: (1) adb (adb devices with a timeout: device/unauthorized/offline), (2) fastboot (devlab/lpoco-lab fastboot state by the manifest serial, read-only), (3) the USB bus by sysfs (a device with our serial walleye-first-boot or the Pixel's own serial: vendor:product, product string), and for a gadget of ours (4) the tty's answer: the banner beat or a command answer within 5 s through the reader, and (5) the age of the last witness; output: one word per witness and one verdict: android (adb says device), fastboot, mainline-answering (tty beat/answers), mainline-silent (our gadget listed, tty silent: verdict 'NOT KNOWN: the host may hold a stale enumeration'), gone (no witness); it NEVER prints 'hung': a gadget whose tty does not answer is 'not known'; an optional re-enumeration probe (a USB reset of that one port through sysfs authorized 0/1 only if the lane's decision allows it: leave it out of the first version) ; every keeper and builder recipe that waits for the phone's return (restart-check.sh, the try items' 'watch lsusb by port') calls it; selftest cases: adb device with a stale gadget listed -> android; gadget listed and tty beat -> mainline-answering; gadget listed and tty silent -> not known; nothing -> gone; programmer review

Rank
: 1


<a id="walleye-wire-phone-state"></a>
### Wire phone-state.sh into restart-check.sh and the try recipes; no script says 'hung' from lsusb alone

Status
: done

Note
: Built: restart-check.sh asks phone-state.sh (needs NOW) when no disconnect; the five gadget readers print its verdict; restart-selftest 11 ok; programmer review applied. Left to the keeper: walleye-phone-state-real-states.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: tests/host/restart-check.sh and the try recipes' return-watching steps (the keeper's own steps in the try items: 'watch lsusb by port') call tests/host/phone-state.sh for every verdict about the phone's return, and no script in tests/host or build prints 'hung' from lsusb alone (a grep over tests/host and build/*.sh for the word and for lsusb-only decisions lists none); the selftest of restart-check.sh gets the case 'our gadget listed, adb says device' = restarted (the c3 case), and 'our gadget listed, tty silent, no adb/fastboot' = NOT KNOWN; phone-state.sh run once on the real phone in each of its states by a keeper (Android now, fastboot, our gadget) and the three outputs recorded as research; programmer review

Rank
: 2


<a id="walleye-try-c6"></a>
### Try c6 once from slot b (module loaded 40 s after enumeration): does the charger probe reproduce the hang, with the restart gate as the verdict

Status
: dropped

Note
: DROPPED 2026-12-23 by walleye-builder under item walleye-lab-cleanup (the Top's ruling of 2026-12-23 on that item: an item closed by inference is dropped, not marked done; and the coordinator's word of 2026-12-23 naming this one; research walleye-lab-inventory, group charger-hang-chain-moot). Moot: the charger is online on the proven kernel, where its driver is built in (research charger-root-run-47: pmi8998-charger type USB, online 1 on 7.3.0-proven-4). NOT measured: c6's own restart gate, and whether loading the driver as a module 40 s after enumeration hangs the phone. | Ask the author to be at the phone before this try. The author's hold is the only exit if it hangs again.

Waits
: the author at the phone (decision 2026-11-18-walleye-c6-waits-for-the-author): a risky try, batched with the other risky ones

Blocked by
: walleye-ufs-off-gate

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: charger-check.sh passes AND restart-check.sh passes; a gate fail with c5 passed makes the probe the cause (research walleye-c3-hang-how-it-stands, A or C)

Rank
: 20

Witness
: person


<a id="walleye-phone-state-real-states"></a>
### Run phone-state.sh once on the real phone in Android, fastboot and our gadget; record the three outputs as research

Status
: done

Note
: proven by three phone-state.sh outputs recorded as research 2026-11-18-walleye-phone-state-three-real-outputs

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: three phone-state.sh outputs recorded as research (android, fastboot, mainline-answering or silent)


<a id="walleye-follows-template"></a>
### google-walleye-lab follows device-template #26: devicebase.toml pin, device:begin/end markers in tables.toml, a [why] line per own file

Status
: done

Note
: Landed: devicebase.toml pins docs 0.17.0 (own empty), device tables between device:begin/end in tables.toml, generic list removed, AGENTS.md line; follow.sh 0.17.0 changed nothing more, check-own, tad check, make verify pass, no data row moved

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: google-walleye-lab does what device-template #26 did (decision 2026-11-18-device-layer-from-docs, docs v0.17.0 serves the device layer from device-layer/): (1) devicebase.toml gets `source`, `version` and `own`, pinning linux-phone-oco/docs at 0.17.0 (read device-template's devicebase.toml and #26 first and copy the shape; `own` lists the files this lab owns); (2) the device tables in tables.toml sit between `# device:begin` and `# device:end` markers, our own tables (tests, research, whatever is walleye-specific) outside them; (3) every own file carries a `[why]` line as idealkb v0.19.0 asks; checks: tad check/canon passes with the new shape, the lab's checks pass, ikb help still lists walleye's records, no row of data/ is changed by the move (git diff --stat shows only the config files and tables.toml), idealkb's hourly job can read the pin (say how it was checked); programmer review; then the lab's AGENTS.md line on the base is updated

Rank
: 3


<a id="walleye-dtbo-minimal-try"></a>
### Try a minimal dtbo (empty overlays, stock ids) on slot b

Status
: dropped

Note
: DROPPED 2026-12-23 (steward's queue triage, s-w-qt): moot, and not runnable as written. The faults it was to clear (serial@c16f000, the reg-less pmic nodes the stock dtbo writes) were met without a partition write: the overlay stubs keep the stock dtbo from writing our nodes by name (research walleye-z19-built; the upstream-dts image with its stubs, research walleye-upstream-dts-image-built). Way back: the phone's own dtbo of both slots was read back twice with equal sha256 (research walleye-install-slot-readback-done-twice-same-bytes), but no decision records the restore by fastboot flash - any later dtbo write needs that decision first. NOT MEASURED: a boot with a minimal dtbo; whether those dmesg lines go with it. | Build on host from the stock table (dtc, mkdtboimg), keep ~/Projects/walleye-build/control/dtbo.img for restore. Keeper only; after the kernel's real faults are fixed.

HELD by the coordinator 2026-11-18 (keeper ee341e7e): this item FLASHES the dtbo partition. It is not a try that returns by itself and its way back is not recorded: before it runs it needs (a) a recorded decision with the way back (the phone own dtbo of the written slot read back over adb root as a file first, sha256 kept, then restored with fastboot flash; the official dtbo.img of another build is NOT the phone own) and (b) the author present (a write; the slot it overwrites is the one the phone boots Android from or the spare slot: say which). Not ready. Keepers skip it.

Waits
: a recorded decision with the way back (a backup of the phone's own dtbo, restored by fastboot flash) and the author present: a partition write

Blocked by
: walleye-ufs-off-gate

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: Test: after the try the phone boots our dtb, dmesg has no serial@c16f000 or reg-less pmic lines, health report ok; original dtbo.img restored after

Rank
: 90

Witness
: person


<a id="walleye-charger-init-bisect"></a>
### If c6 hangs: bisect smb_init_seq by group (Type-C role, OTG, charge enable, ICL/AICL), module option per group, each image gated

Status
: dropped

Note
: DROPPED 2026-12-23 by walleye-builder under item walleye-lab-cleanup (the Top's ruling of 2026-12-23 on that item: an item closed by inference is dropped, not marked done; and the coordinator's word of 2026-12-23 naming this one; research walleye-lab-inventory, group charger-hang-chain-moot). Moot: the charger is online on the proven kernel, where its driver is built in (research charger-root-run-47: pmi8998-charger type USB, online 1 on 7.3.0-proven-4). NOT measured: the c6 hang itself (c6 was never run, so there is nothing to bisect), and the Type-C role mask candidate in smb_init_seq named below. | Candidate first: the Type-C role mask is cleared while the comment says UFP (qcom_smbx.c smb_init_seq). An upstream item for the finding.

Waits
: the result of walleye-try-c6: only if c6 hangs

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: restart-check.sh passes with the charger online and every group but the culprit applied; a patch or dtb property for the culprit named in a decision

Rank
: 95


<a id="walleye-pmic-wdt-readback-image"></a>
### Build z10: z9 plus a read-back of the PON S2 type after probe, and an S2 type chosen by property (warm first)

Status
: done

Note
: z10 built 2026-11-18 (builder): z9 plus an init that reads the PON registers itself (/bin/pon-regs from the regmap debugfs, one line read per register, reads only), prints WALLEYE-BANNER-PON in the banner and answers the command pon-regs; no bite armed, 180 s self-reboot kept. Image ~/Projects/walleye-build/images-z10/boot-z10.img sha256 3485e89bfcd3440e1066444038ea74bb2a7a38fe3a35ba8b56baff181050cf55 (initramfs 2c6e408b...). Built by build/build-z10.sh (all checks ok), host selftest tests/host/pon-regs-selftest.sh. The kernel route (type chosen by dt property, read-back warning) is NOT built: the registers come first, the bite decision after.

About
: deep-sleep

Opened
: 2026-11-18

Needs
: build

Proof
: pmic-wdt-s2-type-readback (checks: type read back equals the one set, before arming; Image holds the property)

Rank
: 1


<a id="walleye-ufs-hazard-research"></a>
### Can probing the Pixel 2's UFS damage the bootloader (the Sony yoshino failure)? Research before the z11 try

Status
: done

Note
: Answered by research walleye-ufs-hazard-verdict and decision 2026-11-18-walleye-ufs-try-needs-quirks-and-the-authors-word

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: research

Proof
: A research row with sources: (1) the Pixel 2's UFS device as the running Android sees it (vendor, model, firmware revision, size, the host controller version: read over adb, read-only, from sysfs and the vendor kernel's dmesg/the saved running fdt of the vfa material); (2) what the mainline kernel and the sdm845/msm8998 communities found about the yoshino UFS: the exact failure mode (what the probe did, which device, which quirk, what was erased and how it was found), whether it was the host controller reset, the link startup gear, the device's init sequence, or the vendor's secure state; the commits/lists/threads; (3) which quirks our kernel's ufs driver (ufs-qcom + the device quirk table) already applies for the vendor/model found, and which are missing; (4) whether a safer probe exists (only link startup and no LUN access, no SCSI scan, no host reset: the minimal sequence; what in the driver would do that; a host controller left unprobed but its registers read by the init (a /dev/mem-free read through the vendor kernel's own ufs sysfs) to learn the card's identity first, which we have from the running Android already); (5) a verdict: the chance and the failure mode in plain words, what would protect the bootloader (e.g. only after a way back for the bootloader exists: the phone's bootloader and slot images read over adb root as files with sha256, kept in the lab, restorable by fastboot flash); the decision follows. NOT a try: no phone item queued by this research, a build item only if the verdict says a safe probe exists

Rank
: 1


<a id="walleye-ufs-hynix-quirks"></a>
### Backport Sony's Hynix UFS quirks (extended sync length, no purge, avail tx lanes) to our 7.3 ufs-qcom fixups; build z12; built only

Status
: done

Note
: z12 built (images-z12/boot-z12.img f959c448...), kernel 12dca401a on topic/ufs-hynix-quirks; no phone run. The UFS try (z11 or z12) waits for the author's word.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: the built tree's fixups table names SKHYNIX with the three quirks (grep in a check), z12 boot image built and its sha256 recorded; no phone run

Rank
: 1


<a id="walleye-ufs-card-identity"></a>
### Learn the card's model and firmware without probing it from our kernel

Status
: done

Note
: proof by the 'fastboot getvar all shows none' branch: research walleye-ufs-card-identity-not-readable-stock; model/firmware itself still unknown

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: a research row naming model and firmware read from a root shell in recovery (or 'fastboot getvar all shows none')

Rank
: 2


<a id="walleye-try-z12"></a>
### Try z12 once from slot b: the UFS read-only try with the Hynix quirks (replaces walleye-try-z11's image)

Status
: done

Note
: Superseded by walleye-try-z13 (never run): z12's purge guard missed the ufs_bsg path.

Waits
: walleye-hynix-quirks-review-fixes; the author's word; walleye-ufs-card-identity

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Proof
: z12 once from slot b (images-z12/boot-z12.img sha256 f959c44868200c9a4056e5f6ffa56679e42b24a98f64f8337c87b8f791c74f41), the z11 recipe; then tests/host/ufs-lsblk-check.sh must say pass (walleye-ufs-lsblk)

Rank
: 2


<a id="walleye-hynix-quirks-review-fixes"></a>
### Fix the review findings of the Hynix UFS quirks and build z13 (built only)

Status
: done

Note
: z13 built (kernel d49d54405, boot-z13.img sha256 b8348e40), programmer review done; try queued as walleye-try-z13; research walleye-z13-built

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: purge refused in the raw-UPIU path (ufs_bsg / ufshcd_exec_raw_upiu_cmd) for fPurgeEnable set/clear/toggle; quirk write results checked; comment says 'reported'; build script ties the Image to the kernel commit; z13 sha256 recorded; programmer review

Rank
: 1


<a id="walleye-ufs-card-identity-root"></a>
### Read the Pixel 2's UFS model and firmware as root over adb (read-only)

Status
: done

Note
: proven by research walleye-ufs-card-identity-root: model, firmware, controller read as root, read-only

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: With adb root (LineageOS userdebug; decision 2026-11-18-walleye-android-disposable-no-bricking), read-only: the card's vendor, model and firmware revision from /sys/block/sda/device/{vendor,model,rev} and /sys/class/scsi_device/*/device/*, the UFS device and health descriptors where the vendor driver exposes them (sysfs under the ufshc: /sys/devices/platform/soc*/*ufshc*/ attributes, debugfs if mounted), the host controller's version and gear from the vendor kernel's dmesg lines; saved as material and recorded as research (serials redacted: the card's own serial number is an identifier, leave it out). NO write to any block device, no fastboot flash, no setting of a ufs attribute. If adb root is refused, say so exactly and propose the way (a Magisk-patched boot on the inactive slot is a recorded plan first with the backup of that slot's boot partition read back with sha256 and the way back); do not do it unrecorded. The result goes to the top coordinator via the coordinator for the UFS-probe decision.

Rank
: 1


<a id="walleye-usb-net"></a>
### USB networking: ncm/ecm gadget with ssh on 172.16.43.1 instead of the ACM console

Status
: dropped

Note
: DROPPED 2026-12-23 by walleye-builder under item walleye-lab-cleanup (the Top Coordinator's ruling of 2026-12-23 on that item; research walleye-lab-inventory, group stale-early-items-answered), not marked done. Answered by research walleye-proven-2-root-run-32-composed-base-passes (the suite read over the root's ssh on 172.16.43.1) and walleye-proven-4-lease-run-36-the-lease-holds-and-lapses. NOT MEASURED: its proof's words - 'ssh answers within 60 s of the boot' was not timed as such (device.toml says sshd answers at about 41 s). | z14 built and reviewed (research walleye-z14-built); the try is walleye-try-z14. Proof walleye-gadget-up uses ping + telnet in the initramfs; ssh waits for a real system.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Proof
: walleye-gadget-up: ssh to 172.16.43.1 answers within 60 s of the boot

Rank
: 1


<a id="walleye-touch-rmi4"></a>
### Touch: Synaptics RMI4 on blsp1_i2c5 (0x20, irq gpio125, reset gpio89)

Status
: done

Note
: Built as z15 (research walleye-z15-built); the phone's proof is walleye-try-z15

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: evtest shows touch events from the RMI4 device when the panel is touched (test: walleye-touch-events)

Rank
: 2


<a id="walleye-try-z11"></a>
### Try z11 once from slot b: do the UFS LUNs and partitions show, and does boot_a's header read ANDROID!?

Status
: done

Note
: Superseded (never run): z11 has no Hynix quirks; z12, z13 and then walleye-try-ufs-match replaced it. Its build script is retired (walleye-retire-build-scripts batch 4).

Waits
: none

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: z11 once from slot b (images-z11/boot-z11.img sha256 1d84e4675cc7e3b86b7683561c37b2a987cc98de32988838ffa439401e8aba7d), the z10 recipe (host stty loop, banner capture, reader as a plain background process); then tests/host/ufs-lsblk-check.sh must say pass (walleye-ufs-lsblk): luns>=1, a partition boot_a, banner equal to the command, ufs-hdr boot_a magic ANDROID!. Nothing is mounted or written (the init sets every disk read-only). The Pixel 2's UFS card is not known yet (Sony yoshino keeps UFS off for a card needing quirks, bootloader erased after probe): read dmesg for the ufshcd card/quirk lines and stop at the first probe error. Keeper's battery rule applies. Record the result (disk vendor/model, the partition names, the header fields, boot_b too) as research; phone left in Android.

Rank
: 97

Witness
: person


<a id="walleye-edl-way-back"></a>
### Is there a known way back from an erased bootloader on the Pixel 2 (EDL, test points, recovery)?

Status
: done

Note
: Answered 2026-11-18: no known way back (research 2026-11-18-walleye-edl-way-back, decision 2026-11-18-walleye-edl-no-way-back-wait-holds). UFS wait holds; boot-chain read-back queued as walleye-bootchain-readback.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: research

Proof
: A research row with sources, public information only: (1) is EDL (Qualcomm Emergency Download, 9008) reachable on the Pixel 2 (walleye)? how it is entered (the PBL's behaviour on a missing or bad boot chain, test points on the board and where they are, a USB-C cable method, the 'edl' command of fastboot or adb on Pixel devices), and what the public record says; (2) what the public record says about recovering a Pixel 2 whose bootloader (xbl/abl) is erased or corrupted: Google's own repair/flash tool, the factory-image route, reports of successful and failed recoveries, with sources; (3) what a recovery would need (the firehose programmer for MSM8998 and its signing: say only what it is and whether a device-matching one is public; do NOT download or run any programmer or leaked material, record only names and where discussed); (4) the verdict in plain words: is there a known way back from an erased bootloader on the Pixel 2, and how sure is that; (5) what we could prepare without risk if a way back exists (a read-back of the phone's own bootloader partitions over adb root as files with sha256, kept in the lab, only as a restore source for a programmer-based flash: the partitions, the sizes, the slots); clean-room rules hold: public sources only

Rank
: 5


<a id="walleye-try-z14"></a>
### Try z14 once from slot b: USB networking (ECM + telnet on 172.16.43.1) beside the ACM console

Status
: done

Note
: proven by tests/host/gadget-up.sh pass (ping + telnet 172.16.43.1); research walleye-z14-tried

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: z14 once from slot b (images-z14/boot-z14.img sha256 c2e616f872328b1a28df9ff37903796579e078a7a7ea2f66195a928beee64238); GADGET_WAIT=60 tests/host/gadget-up.sh must say pass (walleye-gadget-up); on a fail read the banner on ttyACM0: its steps say how far the network block got

Rank
: 1


<a id="walleye-ufs-android-live"></a>
### Watch Android's own UFS bring-up read-only with adb root: dmesg, debugfs, sysfs, the live host and phy state

Status
: done

Note
: proven by research walleye-ufs-android-live-readback: all seven reads saved (host-register dumps debugfs; DT as hex; clk_summary absent on this kernel, noted)

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: With adb root on the running LineageOS (read-only, decision 2026-11-18-walleye-android-disposable-no-bricking; the author's wait on any UFS probe stands, this reads what Android already did): saved as material (redacted: the card's serial number and any device identifier out) and recorded as research: (1) the whole ufs-related dmesg of this boot (dmesg | grep -i -E 'ufs|ufshc|scsi|ufs-qcom|phy') in order, with the timestamps; (2) /sys/kernel/debug/ufshcd* (all that is readable: the host's stats, the clocks, the power state, the quirks flags if shown, any 'err_stats' and 'dme' attributes), (3) the sysfs of the host controller and the device: every attribute under /sys/devices/platform/soc*/*ufshc*/ (and its ufs-phy sibling), /sys/class/scsi_host/host0/*, /sys/block/sda/device/* (descriptors, attributes, flags: read only), the unit and device descriptors through the vendor driver's sysfs if exposed (e.g. /sys/devices/platform/soc/*.ufshc/{device_descriptor,health_descriptor,power_descriptor}); (4) the running device tree nodes of the host and phy (from the vfa fdt material, already in the lab: the ufshc and phy nodes with all properties and quirk flags), (5) the kernel config of the running vendor kernel's UFS (/proc/config.gz: every CONFIG_SCSI_UFS*), (6) which clocks and regulators the host holds (clk_summary / regulator_summary lines for ufs: the debugfs mounted by root), (7) the kernel's quirk table hits as printed by the driver ('ufs: quirks'? the dmesg lines naming quirks). NO write to any block device or sysfs attribute, nothing written anywhere on the phone but /data/local/tmp (and prefer none)

Rank
: 1


<a id="walleye-try-z15"></a>
### Try z15 once from slot b with a person touching the panel: does the RMI4 controller probe and make events?

Status
: done

Note
: Part 1 done (lab PR 300): the probe found the vendor overlay's i2c node; superseded by z16/z17: the touch part 2 (a person touches the glass) is queued again once the RMI4 probe succeeds (walleye-try-z16-part1 then its part 2).

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: walleye-touch-events: sh tests/host/touch-read.sh then tests/host/touch-check.sh DIR passes (images-z15/boot-z15.img sha256 a675080f; the person must touch the panel while it reads: say so and wait for their go)

Rank
: 1


<a id="walleye-build-z16-i2c-compatible"></a>
### Build z16: z15 with blsp1_i2c5's compatible changed to the mainline i2c-qup one, so the RMI4 touch controller can probe

Status
: done

Note
: Built as z16 (research walleye-z16-built, decision 2026-11-18-walleye-z16-rename-the-qup-node): the compatible was already right; the overlay overwrote it by node name, so the node is renamed. Try: walleye-try-z16-part1.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: a z16 image whose dtb node c179000 has a compatible i2c_qup matches (fdtget), rebuild identical; then a try shows an i2c bus and rmi4 lines

Rank
: 2


<a id="walleye-ufs-android-way"></a>
### How Android brings up this exact UFS card, from Google's GPL kernel and the live phone, diffed against our z13 path

Status
: done

Note
: Research row walleye-ufs-android-way-compared: z13 does not match Android; matching needs a card reset, the vendor quirk set and PHY table; probe still not safe enough for the author (abl hand-over unread). Next: walleye-ufs-android-regs, then walleye-ufs-match-android-z.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: research

Proof
: A clean-room research row, vendor sources cited and NO vendor code copied into any of our trees (facts and sequences in words and tables only): (1) the vendor's UFS bring-up for this card, read from Google's published GPL kernel (android.googlesource.com kernel/msm, the wahoo/walleye branches, msm-4.4; the exact branch/commit the running kernel was built from if the version string names it: say how found): ufs-qcom (host variant, PHY init, clock/regulator ordering), ufshcd (link startup, the DME sequence, gear changes, the reset paths: ufshcd_reset_and_restore, the hardware reset line, 'ufshcd_host_reset'), the quirk table entries for SK hynix and this model (H28U74301AMR) with the flags they set, the quirk flags of the host (UFSHCD_QUIRK_*) the dts sets, the purge handling (UFSHCD_QUIRK/'NO_PURGE', 'ufs_bsg'), power management (spm/rpm levels, auto-hibern8, pm-qos, 'ufshcd_system_suspend') and what the bootloader leaves configured (what abl hands over: the PHY state, the gear, the clocks; say what is read and what is inferred); (2) the live facts of Android's own boot (the keeper's read-only material of walleye-ufs-android-live: dmesg order and values, debugfs, sysfs, the running fdt's ufshc and phy nodes, the config); (3) the line-by-line diff against OUR z13 path (kernel topic/ufs-hynix-quirks d49d54405 on v7.3): every quirk (host and device), every PHY init write (the QMP phy tables of mainline msm8998 vs the vendor's), the reset sequence, the clock/regulator order, auto-hibern8, gear/lane settings, 'ufshcd_hba_enable'/the host reset at probe, and anything done at link startup or at device reset that differs, especially the yoshino erase path (the unpublished erase cause: say what the Sony downstream fix touched and whether it appears in the vendor sequence of THIS card); (4) a verdict in plain words: can our z13 path match Android's sequence exactly (what remains different and why), and does matching make the probe safe enough to take back to the author (his 'Yes, wait' stands): what would still be risk, what can be proved before any try by reading registers in a vendor-kernel run (the vf instrument) without touching our kernel's UFS; sources listed, with what was read where; programmer-free: research only, no build

HOW TO COMPARE (the author's concern, via the top coordinator, 2026-11-18): NO line-by-line reading: msm-4.4 and mainline v7.3 have diverged too far for a whole-file diff to mean anything. Compare the specific things, with tools: (1) extract the PHY init tables (the register and value arrays of the QMP UFS PHY on msm8998) from both trees and diff them as sorted lists; (2) diff the quirk flags applied to this card: the vendor's ufs_fixups and quirk table entries for SK hynix against ours, plus the z13 backport; (3) diff the dts ufshc and phy node properties, vendor against ours, as normalised key-value lists, adding Android's live readings (debugfs and the register dump of lab PR 297) as the ground truth; (4) read code BY HAND only for the reset and link-startup paths, the narrow functions where yoshino's erase could hide. The extraction scripts are kept in the material folder so the comparison can be rerun (shell/awk/dtc/jq; no Python)

Rank
: 1


<a id="walleye-try-z16-part1"></a>
### Try z16 once from slot b (probe only, nobody touching): does the RMI4 controller probe on the qup i2c bus?

Status
: done

Note
: Tried once, proof not met (probe -5, research walleye-z16-part1-tried); superseded by walleye-try-z17-part1 - not to be tried again.

Blocked by
: walleye-build-z17-touch-power

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: walleye-touch-probe: images-z16/boot-z16.img (sha256 05849ba7) once; dmesg has an i2c bus at c179000.qup and rmi4_i2c lines, no failures (tests/host/touch-check.sh answers skip without events, not fail); part 2 (a person touching) waits for the author with walleye-try-z15's

Rank
: 1


<a id="walleye-build-z17-touch-power"></a>
### Build z17: z16 with the touch controller's power and reset right, so rmi4_i2c's first read answers

Status
: done

Note
: Built: research walleye-z17-built (boot-z17.img sha256 9c272493); the try is walleye-try-z17-part1.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: null

Rank
: 1


<a id="walleye-ufs-regs-reader"></a>
### How to read UFS_HW_VERSION and the PHY registers on live Android (no /dev/mem): debugfs, a read-only module, or skip

Status
: done

Note
: Decided 2026-11-19 (research walleye-ufs-regs-reader-verdict): no module; version read in the matched image's own probe.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: research

Proof
: A research row that decides HOW to read UFS_HW_VERSION and the QMP PHY registers on the live Android, since the vendor kernel has no /dev/mem (read-only reads were done through sysfs/debugfs: UFSHCI 2.1, HS G3 x2 rate B): the options with their risk in plain words: (1) the vendor kernel's own debugfs/sysfs knobs that print host registers (ufshcd debugfs 'show_hba', 'dump_regs' if built; the 'ufs-qcom' debug registers 'testbus', 'dbg_regs' tokens), (2) a tiny GPL read-only kernel module built against the vendor kernel's source and /proc/config.gz (insmod via adb root; it ioremaps the UFS host and PHY regions and prints a fixed list of registers to the kernel log; unload at once; Android is disposable but the bound is bricking: a read of a powered, clocked region that Android itself reads is safe, say why and what the exact addresses and offsets are from the running fdt; no write), (3) reading the registers from our own vendor-kernel instrument (the vf image) is NOT possible for the same /dev/mem reason, (4) skipping the read: what the UFS-way question loses without UFS_HW_VERSION and the PHY registers (the PHY table choice 3.0.0 vs 3.1.0 is the open one: another way to tell the PHY version: the vendor kernel's dmesg 'ufs-phy' lines, the compatible/version in the running fdt, the GPL source's selection logic); verdict and recommendation; a build item queued only if a module is recommended, with its way back (nothing is written to storage; reboot clears)

Rank
: 40


<a id="walleye-try-z17-part1"></a>
### Try z17 once from slot b (probe only, nobody touching): does the RMI4 controller answer now that its pmi8998 power gpio is driven?

Status
: done

Note
: tried once 2026-11-19: proof NOT met - rmi4 defers on regulator-touch-power; pmi8998@3 has no reg (research walleye-z17-part1-tried). Done as a try; fix goes to a builder: z18.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: walleye-touch-probe: images-z17/boot-z17.img (sha256 9c272493) once; dmesg has rmi4_i2c at 0-0020 bound with no 'set page failed' and an input device from the touch controller (tests/host/touch-check.sh answers skip without events, not fail)

Rank
: 1


<a id="walleye-build-z18-pmi8998-reg"></a>
### Build z18: give spmi pmi8998@3 its reg so the pmi8998 gpio probes and regulator-touch-power registers

Status
: done

Note
: Not built, not needed: the premise (a reg-less pmi8998 node blocks the gpio) was falsified (lab PR 314, z17 facts PR 316: the gpio chip exists); the touch power failure is walleye-touch-gpio-get-fails.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: dtb whose pmi8998@3 has reg; boot-z18.img checks ok, rebuild identical

Rank
: 1


<a id="walleye-overlay-collisions"></a>
### One host test lists every node the stock dtbo overlay overwrites by name in our dtb; rename them all at once; make the test a CI gate

Status
: done

Note
: Test, dts fix, CI selftest, build-all gate and z19 landed; try queued as walleye-try-z19.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: tests/host/overlay-collisions.sh (new, selftested with a small fake overlay and a fake dtb: a collision is reported, a clean pair passes): reads the stock dtbo entry 3 (the official image of the build in the control directory, or better the phone's own dtbo: read once over adb root into the material path with sha256; say which), decompiles it, resolves every fragment target to a path (by label via the overlay's own fixups/symbols or by path), lists every NODE the overlay writes by name under that target (and the properties it writes on existing nodes), and compares with the paths in OUR built dtb: prints every collision (our path, the overlay's property writes) and a count; exits 1 on any collision of a node that is not a pure property addition we intend; then ALL collisions found are fixed in the dts in one change (rename, keep labels, keep unit addresses and regs, as the qup@c179000 rename), with an image z19 (z17 base + the z18 pmi8998 work if it has landed, else on current main) built by the usual script; checks, the collision test passes on z19, dtbo-overlay-merges.sh still passes, programmer review; the test joins the lab's CI checks (check.yml) so a later dts change that collides fails before any phone try; then queue the try (walleye-try-z19, needs phone)

Rank
: 1


<a id="walleye-z17-spmi-gpio-facts"></a>
### z17's spmi, gpio and regulator facts over the network shell: why is the pmi8998 gpio chip absent?

Status
: done

Note
: proven by research walleye-z17-spmi-gpio-facts-read: facts saved; chip exists, premise falsified further

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: Boot z17 once from slot b (battery first) and, over its network shell (telnet 172.16.43.1, read-only commands only), read and save as material (redacted, no ids): the dmesg lines of spmi, pmi8998, pm8998, gpio, pinctrl, regulator-touch-power, rmi4 and 'deferred'; /sys/bus/spmi/devices (every device with its driver link: readlink driver), /sys/bus/spmi/drivers/*; mount debugfs (mount -t debugfs none /sys/kernel/debug) and cat devices_deferred, /sys/kernel/debug/gpio (every gpiochip with its ngpio and label), /sys/class/gpio/gpiochip*/{label,base,ngpio}; /sys/class/regulator/*/{name,state}; the platform device list for the touch controller and its supply; so that the question 'why does the pmi8998 gpio chip not exist although pmic@2 and pmic@3 have reg and the drivers are configured' is answered by facts (the builder's research walleye-z18-premise-falsified); then the phone returns by itself (the init's reboot at its hold). Read only; nothing on the phone but /tmp

Rank
: 1


<a id="walleye-touch-gpio-get-fails"></a>
### Why gpiod_get fails for the touch power on an existing pmi8998 gpio chip (z17)

Status
: done

Note
: Answered by research walleye-touch-gpio-defer-leaves and decision 2026-11-19-walleye-touch-gpio-diag-first: specifier valid; leaf to be named by the queued phone read and diagnostic kernel.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: research

Proof
: A research row that finds, from the kernel source in the build tree (v7.3: drivers/gpio/gpiolib*.c, gpiolib-of.c, pinctrl/qcom/pinctrl-spmi-gpio.c, drivers/regulator/fixed.c, the regulator-fixed 'gpios' parsing) and the z17 facts (research walleye-z17-spmi-gpio-facts-read; material path), exactly why gpiod_get of the touch power regulator fails although the pmi8998 gpiochip (gpiochip2, 14 GPIOs) exists: the gpio specifier of regulator-touch-power in OUR dts (<&pmi8998_gpios 2 GPIO_ACTIVE_HIGH>: is the phandle the right label, is the number 1-based in the spmi-gpio binding (gpio 2 = hardware pin 2, valid_mask / ngpios 10 vs 14), does 'gpio-ranges' / pinctrl need the pin configured first (pinctrl-0 with 'function = normal' on the pmi8998 gpio, a pin config node: the regulator-fixed needs the gpio line free and the pin muxed), is the failure -EPROBE_DEFER (the chip not ready at that moment: ordering with the spmi bus 'pmic@2' probe) or -EINVAL/-ENOENT (a bad specifier): the exact error code from dmesg ('can't get GPIO' with the errno if printed: read the z17 dmesg material), and the overlay's own touch-power node (the overlay names 'switch-gpio 75' and a pmi8998 gpio 2: what each is); the verdict plus the smallest dts change that should fix it, queued as a build item with its host proof (a dtc check that the specifier resolves to a valid line of the chip: tests/host/*.sh) and the phone try (z-next, read-only of the dmesg and the rmi4 probe)

Rank
: 1


<a id="walleye-try-z19"></a>
### Try z19 once from slot b (probe only): z17 with the overlay's last collision (pcie0) removed; does anything change versus z17?

Status
: done

Note
: NOT RUN, superseded: z21 booted with the overlay-collision class closed and the UFS-off gate (lab PR 343), which is what z19 would have shown; z19's image has UFS on and is on the NOT-TO-BOOT list. Recorded 2026-11-19 by the coordinator.

Blocked by
: walleye-ufs-off-gate

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: walleye-touch-probe: images-z19/boot-z19.img (sha256 761a3736) once; dmesg compared with z17's: no regression, gadget up

Rank
: 2


<a id="walleye-touch-gpio-leaf-read"></a>
### z-next read-only: which gpio/pinctrl defer leaf the touch power hits

Status
: done

Note
: superseded by z20: the leaf is the shared-gpio proxy, read from dmesg without debugfs

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: tests/host/touch-gpio-specifier.sh (host, passes) and the phone read tests/health/touch-gpio-leaf-read (to write)

Rank
: 2


<a id="walleye-build-gpio-diag-kernel"></a>
### Diagnostic kernel: dynamic debug for gpiolib and pinctrl on the command line

Status
: done

Note
: Built: build/build-z20.sh, images-z20/boot-z20.img sha256 fe9e0cce (rebuild identical); test tests/host/gpio-diag-boot.sh seen failing on z19, passes on z20. The try is walleye-try-z20; the fix item is written from the printed leaf.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: the diagnostic boot's dmesg shows the gpiolib line naming the leaf and errno for regulator-touch-power

Rank
: 1


<a id="walleye-try-z20"></a>
### Try z20 once from slot b (probe only): the diagnostic kernel; read the gpiolib/pinctrl lines that name the leaf and errno for regulator-touch-power

Status
: done

Note
: proven by z20 dmesg: gpiolib line 'cannot find GPIO chip gpiolib_shared.proxy.0, deferring' for regulator-touch-power (research walleye-z20-tried-touch-gpio-leaf)

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: the diagnostic boot's dmesg shows the gpiolib line naming the leaf and errno for regulator-touch-power

Rank
: 1


<a id="walleye-touch-gpio-shared-proxy"></a>
### Find who else claims pmi8998 gpio 2 and why gpiolib_shared.proxy.0 never registers; fix so regulator-touch-power probes

Status
: done

Note
: Proven by the z21 try (lab PR 343): one claimant of pmi8998 gpio 2 after the overlay stubs were disabled, zero gpiolib_shared deferrals, rmi4 0-0020 bound.

Blocked by
: walleye-ufs-off-gate

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: a z21 try whose dmesg has no 'cannot find GPIO chip gpiolib_shared.proxy' for regulator-touch-power and rmi4 0-0020 probes

Rank
: 1


<a id="walleye-part-compare-tool"></a>
### The part comparison tool: capture a part's state on live Android and on our kernel, diff them normalised

Status
: done

Note
: Landed: tests/host/part-compare.sh (capture android|ours, diff), part-compare.d/touch.list and README, part-compare-selftest.sh (fake captures and fake transports, all ok). Review by programmer: stdin drain on adb, printf for backslashes, gpio header formats (4.4, msm dbg_show), pinmux filter, relative dirs, chip-prefixed pinmux keys, debugfs mount guard fixed. NOT yet run on a real phone: gpio/pinconf formats of the real Android 4.4 output are unseen, the tool says so when a normaliser matches nothing; the first real capture (walleye-touch-android-compare) should pin real fixtures.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: tests/host/part-compare.sh PART (new, selftested with two fake captures): (1) capture mode on LIVE ANDROID over adb root: for the part's file list (a small per-part manifest in tests/host/part-compare.d/PART.list: for touch: /sys/kernel/debug/gpio, /sys/kernel/debug/pinctrl/*, /sys/kernel/debug/regulator/regulator_summary (or the debugfs path this kernel has), /sys/class/regulator/*/{name,state,microvolts}, /sys/kernel/debug/clk/clk_summary lines for the part, the part's nodes from /proc/device-tree (the i2c bus node, touchscreen@20 and every supply/gpio phandle it names, dumped as property key-values: use the running fdt in material if /proc/device-tree is awkward), the part's driver sysfs and the dmesg lines for it) into a dated capture directory under the lab-material path, redacted of ids; the same capture mode over OUR network shell (telnet 172.16.43.1) with the same list and the same normalisation; (2) diff mode: normalise both (sorted key=value lines, regulators as name:state:microvolts, gpios as chip/pin: direction, level, owner label, pinctrl groups: function/bias/drive) and print what differs in three groups: 'Android has, we lack', 'we have, Android lacks', 'same pin or regulator, different value'; exit 0 always (it informs); the per-part list for touch included, a README line on how to add a part; no Python (sh, awk, sed, dtc); programmer review

Rank
: 1


<a id="walleye-touch-android-compare"></a>
### Touch: compare Android's live state with ours (gpio, pinctrl, regulators, device-tree node) before any more theory

Status
: done

Note
: proven by research walleye-touch-android-compare-result: three groups saved, what Android sets recorded

Blocked by
: walleye-part-compare-tool

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: phone

Proof
: With the tool part-compare.sh landed: (1) capture the touch state on live Android over adb root (the phone is in Android now), (2) capture the same list over z20's network shell (or z19/z17 if z20's try is not this try: any image with the network shell and the touch node), (3) run the diff, save the three groups and RECORD what Android sets that we do not (a shared-gpio owner, the reset line, the supply order, a pin's pinctrl function/bias, a regulator Android enables first): as a research row; read-only on the phone; then the dts change that follows from it is a build item the research queues (rank 1) with its proof

Rank
: 2


<a id="walleye-use-lpoco-ffs-acm"></a>
### Retire the lab's own ffs-acm helpers (Rust and C probe) for the shared lpoco-ffs-acm crate

Status
: done

Note
: Removed build/ffs-acm (C probe), build/ffs-acm-rs, build-ffs-acm-rs.sh, build-vendor-gadget-n3.sh, build-vendor-gadget-n3r.sh, initramfs-vendor5/init-n3, the rust CI job, the REUSE.toml GPL annotation and the README exception. No current build needs a FunctionFS helper (mainline images use native configfs ACM/NCM/ECM; the FunctionFS route is parked by 2026-11-17-walleye-ffs-console-parked), so nothing is taken from lpoco-ffs-acm. tests/host/ffs-acm-up.sh kept: it is the recorded proof of the done try row walleye-ffs-rust-try and touches no removed code. n3/n3r hashes stay in research and the log as history; the sources stay in git history. grep shows no reference left outside data/docs history. Checks: licence-check, shell syntax, check-init-serials, every host selftest pass.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: google-walleye-lab retires its own FunctionFS ACM helper in favour of the shared crate lpoco-ffs-acm (lab-tools #192, release v0.20.1, licence MIT OR Apache-2.0 by the author's word 'Yes, match lpoco'): (1) remove build/ffs-acm-rs (the Rust helper) and build/ffs-acm (the C probe, held by walleye-code-hygiene-rust-ci) and their CI job (the rust job in .github/workflows/check.yml for ffs-acm-rs) and the scripts that only build n3/n3r (build-vendor-gadget-n3*.sh) together, keeping the recorded images, hashes and research as history; (2) if any current build still needs a FunctionFS helper (check: our mainline images use native configfs ACM and NCM/ECM; the FunctionFS route is parked by decision 2026-11-17-walleye-ffs-console-parked, so probably none), take the binary from the shared crate (the lpoco-bringup initramfs init/files route) and say so; (3) no file of the lab keeps the old licence text for the removed code; grep shows no reference left (tests/host/ffs-acm-up.sh may be kept as history or removed with its item: say which); (4) all checks pass (check-init-serials, overlay-collisions, selftests), programmer review; low rank: not on the critical path

Rank
: 50


<a id="walleye-ufs-off-gate"></a>
### UFS off in the shared dts and a gate on every boot image (the accident of z11+), then z21

Status
: done

Note
: Landed: UFS disabled in dt/msm8998-google-walleye.dts; variant dt/msm8998-google-walleye-ufs.dts for z11-z13; tests/host/ufs-off-image.sh (selftest 26 cases, CI job ufs-off-gate) gates build-all and every build script that writes a boot image (build/ufs-gate.sh); inventory: 58 of 97 images not to boot (research walleye-ufs-on-by-accident); z21 = z20 with UFS and stub container off built, the gate passes it (images-z21, boot-z21.img sha256 bdc0a891...). The z21 try waits for the top coordinator's word (walleye-try-z21).

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: (1) dt/msm8998-google-walleye.dts: &ufshc and &ufsphy status = "disabled" with a comment citing decision 2026-11-19-walleye-ufs-off-by-a-gate; the z11/z13 UFS experiments move to their own dts variant file used only by their build scripts; (2) tests/host/ufs-off-image.sh IMAGE|DTB (selftested with a fake image and dtb: one with UFS on fails, one off passes; unpack_bootimg/dtc/fdtoverlay as the other host tests do): takes every appended dtb of the boot image, merges the stock dtbo entry 3 (the control's dtbo.img or the phone's own) and fails if ufshc@1da4000 or the ufs phy has status okay or is missing a status (default enabled), and ALSO if the kernel command line of the image contains anything that enables it; (3) wired into build-all.sh and every build-*.sh that makes a boot image, and into check.yml (the selftest in CI; the gate on built images where they are built); (4) inventory: run it over every images-*/boot-*.img and print which have UFS on (that list goes into the research row walleye-ufs-on-by-accident as an addendum and the images are named 'not to boot'); (5) z21 = z20 with UFS off, everything else equal, for the touch work: gpio-diag kernel, the overlay-collision fixes; programmer review

Rank
: 0


<a id="walleye-upstream-dts-polish"></a>
### Polish the board dts for upstream: lab-id comments, sorting, labels, the APSS wdt and adreno_smmu decisions, UFS disabled

Status
: done

Note
: Series in research/walleye-first-fastboot-boot/2026-11-19-upstream-dts/ (research walleye-upstream-dts-series); goes back to the upstreams lane; open: author/SoB, provenance lines, one boot of this dtb

About
: walleye-first-fastboot-boot

Opened
: 2026-11-19

Needs
: build

Proof
: Turn the upstreams lane's candidate (docs #573; the candidate diff is in docs' research folder: the top coordinator names it, find it with `tad q about --subject upstream-forks` / the research row of #573 in docs) into a clean upstream board dts for the Google Pixel 2 (msm8998-google-walleye.dts): (1) rewrite the lab-id comments (no lab-internal ids, decisions or paths in an upstream file: say what the hardware is); (2) sort properties and children as the DT style asks (alphabetical children, properties in the order of the binding style: compatible, reg, ... status last), (3) drop unused labels, (4) decide the APSS wdt node: either its own msm8998.dtsi patch (a separate commit adding the watchdog node to the SoC dtsi with the right reg and interrupts: check against the running fdt and the downstream value, keep the clean-room wall: facts, not vendor code) or drop it from the board file (say which and why), (5) decide the disabled adreno_smmu (keep it disabled as a board-level override if the GPU is not enabled, or drop the node and say why); (6) KEEP UFS DISABLED in the candidate (no &ufshc/&ufsphy enable, per decision 2026-11-19-walleye-ufs-off-by-a-gate): a board dts can land without storage; a comment line says storage is added later with the card quirks; checks: dt_binding_check clean, CHECK_DTBS=y W=1 with 0 warnings of ours, scripts/checkpatch.pl --strict on the diff: findings listed and cut towards zero; the result as a patch series (git format-patch, one board patch, optional wdt patch) in the lab's material path for the upstreams lane; NOTHING is mailed (the author's word is needed): the series goes back to the upstreams lane; programmer review

Rank
: 6


<a id="walleye-shell-past-glue-into-rust"></a>
### Move shell with logic into Rust as each file is touched (practice 21): the rule, the debt count, the first moves

Status
: done

Note
: closed by the author's word, docs session-log 2026-11-19-author-shell-stays: existing shell stays as it is, no migration and no move-when-touched rule; the one rule that stays: a new script with logic starts in Rust.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-19

Needs
: build

Proof
: Practice 21, tightened on the author's word (docs/ideal-agent decision 2026-11-19-rust-for-scripts-shell-only-glue): shell is only for one-off glue (a few commands in order: no parsing, no loops over data, no functions); anything with logic is Rust (rust-script for a single file, a crate for what repeats). google-walleye-lab carries about 6,316 lines of shell (build/, tests/host), the most of any repo. NOT one rewrite: (1) a rule for every change from now on, in the lab's AGENTS.md: a script that is touched and has logic is moved to Rust in the same change (the tests/host readers, phone-state, part-compare, overlay-collisions, the check scripts); a NEW script with logic starts in Rust (rust-script); (2) a count the lab keeps honest: tests/host/shell-debt.sh (glue-only, so shell is fine) prints the lines of shell with logic (files with `while`, `for ... in`, functions, `case`, parsing pipes) per file, ordered, and the CI check prints it (informing, not failing) so the debt shows; (3) the first moves, in order of use and value: tests/host/phone-state.sh (every keeper calls it), tests/host/part-compare.sh (a general helper orchestration may lift into lpoco-bringup: write it in Rust there rather than here), tests/host/overlay-collisions.sh and ufs-off-image.sh (the gates), mainline-shell-read.sh; each move keeps the same CLI and its selftest, now as cargo tests with fake captures; (4) the init scripts (initramfs sh that runs ON the phone in busybox ash) are a different matter: they are the phone's own sh, and walleye-init-from-roof replaces most of them with lpoco-bringup's generated init; do not rewrite those; (5) no new Python

Rank
: 40


<a id="walleye-try-z21"></a>
### Try z21 once from slot b (probe only): UFS off, stub container disabled; read whether regulator-touch-power probes and rmi4 0-0020 binds

Status
: done

Note
: proven by z21 dmesg: no gpiolib_shared.proxy deferral, rmi4 0-0020 binds (research walleye-z21-tried-touch-binds); part-compare capture not taken

About
: walleye-first-fastboot-boot

Opened
: 2026-11-19

Needs
: phone

Proof
: a z21 try whose dmesg has no 'cannot find GPIO chip gpiolib_shared.proxy' for regulator-touch-power and rmi4 0-0020 probes

Rank
: 1


<a id="walleye-licences"></a>
### Licences for google-walleye-lab: LICENSE files, SPDX headers or REUSE.toml, a README line, a CI coverage check

Status
: done

Note
: Landed: LICENSE/-MIT/-APACHE, LICENSES/, REUSE.toml, bin/licence-check (ideal-agent's, byte for byte), README line, make verify and CI job. Our dts GPL-2.0-only OR BSD-2-Clause; the wahoo-derived board dts stays GPL-2.0-only; C probe GPL-2.0-only by its header; build/ffs-acm-rs MIT OR Apache-2.0.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-19

Needs
: build

Proof
: Licences for google-walleye-lab, by the author's word 'Yes, as suggested' (docs decision 2026-11-19-licences-for-our-repositories): (1) LICENSE-MIT and LICENSE-APACHE at the root (the standard texts, copyright holder as the other lpoco repositories name it: copy lab-tools' files); our scripts and code (build/, tests/host, selftests, any Rust of ours): MIT OR Apache-2.0; our data, docs and research (data/, docs/, research rows, README prose, material notes): CC-BY-SA-4.0 (a LICENSE-CC-BY-SA-4.0 text); the walleye dts and the dts patches we wrote (dt/*.dts, dtsi, kernel patches of ours): GPL-2.0-only OR BSD-2-Clause with SPDX headers (kernel style: // SPDX-License-Identifier: (GPL-2.0-only OR BSD-2-Clause)), leaving any header of an upstream-derived file untouched (the derived-from lines already in the dts keep their authors and licences: Copyright lines for the wahoo and OnePlus 5 derivations stay; if a file mixes, the SPDX line reflects the derived file's own licence: say it); third-party code keeps its own licence and is NOT relicensed: porthole's pmaports pieces, the LineageOS images in control/ (not in git), firmware, kernel patches based on upstream files; (2) SPDX headers on code files, or REUSE.toml annotations per path for what takes no header (data, json, generated docs, images' hash lists); a README line pointing at the scheme; (3) a CI shell check (tests/host/licence-coverage.sh in .github/workflows/check.yml) that every TRACKED file is covered by an SPDX header, a REUSE.toml annotation or an explicit third-party list: it FAILS on today's main (list the uncovered files) and PASSES after; reuse orchestration's licence builder's check for docs/template once it lands (check docs for a reuse script before writing a new one); (4) build/ffs-acm-rs, if it is still there when this lands, carries MIT OR Apache-2.0 (it is replaced by the shared crate under walleye-use-lpoco-ffs-acm / walleye-init-from-roof); tell the coordinator when it lands (orchestration waits for it); programmer review

Rank
: 3


<a id="walleye-pmic-wdt-v1-image"></a>
### Build the Pixel 2 images with the PMIC watchdog v1 series: A on the next-based tree, B on v7.3 plus topic 8b2283da3

Status
: done

Note
: Done 2026-11-19 by walleye-builder (research walleye-pmic-wdt-v1-images-built, decision 2026-11-19-walleye-pmic-wdt-v1-image-choices). Images on the lab machine in ~/Projects/walleye-build/images-wdt1/: boot-wdt1-a.img (A: next-20261118 + the six v1 patches) sha256 6c1dc855cc6777abf51a38dbc92dc1279396187a2bbefef42bb904118211acf8; boot-wdt1-b.img (B: v7.3 + topic 8b2283da3) sha256 5ff05b4f299c081567d2bc3511c5fbc0692180cb2c5be12430939f4b61f198cb. Both pass the UFS gate, rebuild identical, boot UNARMED; commands from the telnet shell (172.16.43.1) or the ACM tty: wdt-state, wdt-bite, wdt-reboot (see the init header). Built with build/build-pmic-wdt-v1.sh, 87 checks ok, 0 FAIL, host selftest tests/host/pmic-wdt-v1-init-selftest.sh. NOTE for the keeper: the driver always sets S2 type 0x07 (hard); the guard in wdt-bite/wdt-reboot compares the read-back with 7, not with 'the dts type' (the dts sets none); if the banner shows s2-type 0x01 the driver did not set it: stop. Not run: QEMU init run, any phone. If S2 type reads unread in the banner (pon-regs was never shown to read on this phone): wdt-state tells whether the PMIC device registered, and 'wdt-bite 7 probe' / 'wdt-reboot 7 probe' trust the driver's own read-back. wdt-bite/wdt-reboot print FAILED, and wdt-reboot does not reboot, when the applet is not running or S2 does not read enabled; arming holds the self-reboot for 90 s.

About
: walleye-pmic-wdt-proof

Opened
: 2026-11-19

Needs
: build

Proof
: both images pass ufs-off-image.sh, boot to the banner with the S2 type read back equal to the one set and the dyndbg lines printed (check pmic-wdt-s2-type-readback), and arm only by the explicit commands wdt-bite and wdt-reboot

Rank
: 2


<a id="walleye-layer-declared"></a>
### Declare walleye's device layer in device.toml under [layer], checked against the manifest schema

Status
: done

Note
: device.toml carries [layer] and [boot]; Manifest::parse of lab-tools 51e5e87 accepts it, a bad method is refused. lpoco-manifest has no check verb yet (only schema): the proof was its parser through a scratch example. lpoco layer pack comes next in lab-tools.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-19

Needs
: build

Proof
: device.toml carries [layer] (name; needs; kernel, dtb, firmware, UCM and udev files; boot glue) and validates against lab-tools manifest/device.schema.json (lpoco-manifest check passes); no secrets, serials or MACs in it

Rank
: 4


<a id="walleye-display-image-clock-gcc"></a>
### Rebuild the display image with /__symbols__/clock_gcc at the real gcc (tests/host/overlay-clock-gcc.sh fails on boot-display.img's dtb)

Status
: done

Note
: Done 2026-11-19: build-display-image.sh runs fdtput clock_gcc (checked before and after) on a copy of the dtb and adds overlay-clock-gcc to its checks (seen failing on the old dtb: clocks[0]=321 want 36; now ok). New boot-display.img sha256 b70feabf44a81fc3ad17c9905305b3c8379197d4d824581de2272acec2515cc8, UFS-off gate passes; walleye-try-display notes it.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-19

Needs
: build

Proof
: overlay-clock-gcc passes on the display image's dtb (the four overlay clock users name the real gcc), the UFS gate passes, the image rebuilt and hashed; the try item walleye-try-display notes the new hash

Rank
: 1


<a id="walleye-display-s6e3fa5"></a>
### Display: Samsung S6E3FA5 command-mode panel through DPU/DSI

Status
: done

Note
: DONE 2026-11-19 (about 22:24 CET): the author saw the kernel log on the glass and four held vertical stripes on L7 (research walleye-display-l7-looks-seen). The proof 'the DRM connector is connected and a test pattern is seen by a person' is met on the hand-loaded load order. What remains is the display coming up in any order from the board dts alone: items walleye-display-b2-dsi-clock-warning (research) and walleye-display-dts-any-order (build).

Waits
: the author looks at the panel: walleye-try-display (attended); the build side is done

Blocked by
: walleye-try-display

About
: walleye-first-fastboot-boot

Opened
: 2026-11-19

Needs
: build

Proof
: the DRM connector is connected and a test pattern is seen by a person (test: walleye-display-pattern)

Rank
: 90


<a id="walleye-claim-test-layer-boots"></a>
### Claim the bring-up step test-layer-boots when the test layer reports booted=test on walleye

Status
: open

Note
: From orchestration (docs 603): the bring-up steps now hold the test layer; the new step test-layer-boots (stage lab, proof test-layer-quiet) comes before the shell, and seven steps moved into the last stage with their ids kept, so no claim needs redoing. walleye's bare init is already a no-shell layer, so this may be close. Claim it only when the check says booted=test on walleye. The check may need the health suite, which wants ssh userland that walleye lacks: first read what the check measures (a builder reads 95-test-layer.sh), then decide whether walleye reports it from the telnet shell, or leaves it not known yet. No phone touch from a builder; a booted-state read belongs to a keeper run, after the init adoption (walleye-init-from-roof).

Waits
: a keeper run that reads the test layer check on walleye (after the init adoption); nothing a builder can do first

About
: walleye-first-fastboot-boot

Opened
: 2026-11-19

Needs
: build

Proof
: the step test-layer-boots is claimed in the lab's steps with the health suite's test-layer check (docs 95-test-layer.sh, lab-tools v0.22.2) reporting booted=test on walleye

Rank
: 70


<a id="walleye-upstream-dts-image"></a>
### Build an image from the upstream board dts exactly as the series has it, to boot it once

Status
: done

Note
: Built: boot-upstream-dts.img sha256 a8e4364813f3c82a35b9e5edcffb6650eac710e780119b27fa32dc2fa9521377 on the lab host at ~/Projects/walleye-build/images-upstream-dts/ (research/walleye-first-fastboot-boot/2026-11-19-upstream-dts-image/, build/build-upstream-dts-image.sh); rebuilt identical; gates pass. Finding: series dtb alone needs overlay stubs and the deletion of pcie0/blsp1_i2c5.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-19

Needs
: build

Proof
: an image with the dtb built from the series' msm8998-google-walleye.dts passes ufs-off-image.sh and overlay-collisions.sh, built twice with the same bytes

Rank
: 1


<a id="walleye-ufs-android-regs"></a>
### Read the UFS host and PHY registers of live Android (UFS_HW_VERSION, host regs 0x00-0x2500, PHY after init, ufs_reset pad state), read-only as root

Status
: done

Note
: keeper read 0x00-0x9c, PHY driver bound, pad unclaimed; the version (register is 0xE4, not 0xE0) and PHY registers are NOT read on Android by decision 2026-11-19-walleye-ufs-version-read-in-our-driver; they move into walleye-ufs-match-android-z's probe

Waits
: a memory reader for live Android (research walleye-ufs-regs-reader); nothing a keeper can do first

About
: walleye-first-fastboot-boot

Opened
: 2026-11-19

Needs
: phone

Proof
: research row naming the HW version (3.0.0 or 3.1.0), the PHY registers read against the vendor and our tables, the pad state; no write, no reset, no fstrim

Rank
: 70


<a id="walleye-try-upstream-dts"></a>
### Try the upstream board dts image once from slot b: does the exact series dtb boot to the network shell

Status
: done

Note
: proven by research walleye-upstream-dts-tried-boots: boots to usb0 shell, three witnesses, clean of -110/phandle; no z21 probe diff (z21 dmesg truncated)

About
: walleye-first-fastboot-boot

Opened
: 2026-11-19

Needs
: phone

Proof
: the image boots to the usb0 shell seen by several witnesses with a clean dmesg, or the finding of what the series dts lacks; the result is a research row for the cover letter

Rank
: 1


<a id="walleye-bootchain-readback-scripts"></a>
### Write the boot-chain read-back reader and its check, test first, host selftest only

Status
: done

Note
: Done: tests/host/bootchain-readback.sh, bootchain-readback-check.sh, bootchain-readback-selftest.sh (CI job bootchain-readback); selftest passes, fails against a stub check. Reviewed by programmer, five findings fixed.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-19

Needs
: build

Proof
: tests/host/bootchain-readback-check.sh fails on an empty DIR and on a missing or mismatched file and passes on a complete fake DIR twice; the reader script refuses without adb device; both shellcheck-clean as the lab's other scripts

Rank
: 1


<a id="walleye-bootchain-readback"></a>
### Read back the Pixel 2's boot chain as files with sha256 (a restore source, kept on the lab machine)

Status
: done

Note
: proven by tests/host/bootchain-readback.sh twice + bootchain-readback-check.sh: 32 partitions, same sha256; files in ~/lab-material/walleye/bootchain-2026-11-19{,-2}; reader fixed to read directly under adb root (no su)

About
: walleye-first-fastboot-boot

Opened
: 2026-11-19

Needs
: phone

Proof
: a test (tests/host/bootchain-readback-check.sh, to write) that fails until every file exists with its measured size and a matching sha256 line, and passes on a second read-back of the same bytes

Rank
: 0


<a id="walleye-use-lpoco-bisect"></a>
### Retire walleye's own bisect scripts (build-bisect.sh, check-bisect.sh and their kin) for `lpoco-bringup image bisect SERIES`: write walleye's series files

Status
: done

Note
: Six series in build/series reproduce all 35 recorded images byte for byte (research walleye-series-reproduce-the-bisects); three scripts removed; the four dtb-making scripts stay (decision 2026-11-19-walleye-bisect-by-series).

About
: walleye-first-fastboot-boot

Opened
: 2026-11-19

Needs
: build

Proof
: walleye's series file(s) declare the swaps of the bisects done so far (pk4/pk5/pk6, d1-d6, w*/wa/wpa, wp*, the fdt compare when it exists) against the control image; `lpoco-bringup image bisect` reproduces at least pk5, wa and one d-image byte for byte (sha256 equal to the recorded ones, or the difference explained); the old scripts removed in the same change; checks and hashes; programmer review

Rank
: 10


<a id="walleye-fuel-gauge"></a>
### Fuel gauge: test the PMI8998 FG gen3 driver (RFC series of 2025-11-24) on walleye; an upstream candidate

Status
: done

Note
: Proven 2026-11-19: image fg1 booted once from slot b: capacity 99 percent, voltage_now 4374 mV = fastboot 4374 mV, fuel-gauge-check pass (research walleye-fg1-tried-capacity-matches, try walleye-try-fuel-gauge). The Tested-by to the RFC series is NOT sent: nothing goes upstream without the author's word; the upstreams lane has the reading. Ask for upstream: the series puts the soc-delta irq at type 3 in the dtsi and 4 in its binding example.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-19

Needs
: build

Proof
: walleye-battery-capacity: capacity and voltage_now within 100 mV of the fastboot battery reading; the reading sent upstream as a Tested-by

Rank
: 20


<a id="walleye-try-fuel-gauge"></a>
### Try fg1 once from slot b: boot-fg1.img, read capacity and voltage_now, compare with fastboot's battery reading

Status
: done

Note
: proven by tests/host/fuel-gauge-check.sh: pass, capacity 99, 4374 mV = fastboot 4374 mV (research walleye-fg1-tried-capacity-matches)

About
: walleye-first-fastboot-boot

Opened
: 2026-11-19

Needs
: phone

Proof
: walleye-battery-capacity: tests/host/fuel-gauge-check.sh DIR FASTBOOT_MV passes

Rank
: 0


<a id="walleye-pmic-wdt-z10-read-pon-regs"></a>
### Try z10 once from slot b: read the PON registers from its banner and command, no bite

Status
: dropped

Note
: DROPPED 2026-12-23 by walleye-builder under item walleye-lab-cleanup (the Top Coordinator's ruling of 2026-12-23 on that item; research walleye-lab-inventory, group pmic-superseded-by-v1), not marked done. Its own waits says to drop it once walleye-try-pmic-wdt-v1 has run; that try ran 2026-11-20. NOT MEASURED: the PON registers from a banner - the v1 try did not read them or CARDRESET. The registers are walleye-wdt-pon-control-read's (no bite) and walleye-wdt-bite-pon-reasons-read's (after a bite) to read; no open item reads CARDRESET or the watchdog's bootstatus. tests/host/pmic-wdt-pon-regs-banner.sh stays: the second one's proof runs it. | Tried once 2026-11-18: banner stayed 'pon-regs not read yet' (research walleye-z10-tried-pon-regs-not-read). Not done. Next: read init-z10 to see why the read never happened; retry with the test started before the boot.

PARKED by the coordinator 2026-11-18: three tries (z9 blank, z10 not read) have not read one register, and this is the deep-sleep line (the upstreams lane) not the bring-up of the phone itself; storage (UFS), USB networking, touch and display come first for the weakest link of the whole. The z10 init finds why it did not read in a later builder run (the banner says "pon-regs not read yet": the source it tried and its error are the lead). Rank 60 until the first parts are up.

Waits
: superseded by walleye-try-pmic-wdt-v1 (decision 2026-11-19-walleye-pmic-wdt-v1-type-is-seven): the v1 images read the PON registers and the type in their banner; drop this item when that try has run

About
: deep-sleep

Opened
: 2026-11-19

Needs
: phone

Proof
: pmic-wdt-pon-regs-banner

Rank
: 60


<a id="walleye-pmic-wdt-read-s2-regs"></a>
### Read the PMIC PON watchdog registers (0x54-0x57, 0x5a, 0x5b, 0xc5) on z9 without arming

Status
: dropped

Note
: DROPPED 2026-12-23 by walleye-builder under item walleye-lab-cleanup (the Top Coordinator's ruling of 2026-12-23 on that item; research walleye-lab-inventory, group pmic-superseded-by-v1), not marked done. Its own waits says to drop it once walleye-try-pmic-wdt-v1 has run; that try ran 2026-11-20 (S2 read armed and off through the shell). NOT MEASURED: the PON registers 0x854-0x857, 0x85a, 0x85b and 0x8c5 as this item lists them. Its check tests/host/pmic-wdt-s2-regs-read.sh went in the same change. | Safe: no bite. Read through the spmi regmap debugfs if z9 has it (else build item walleye-pmic-wdt-readback-image). Record values with the POFF reason (0xc5) and the boot slot. Settles: write took (0x56=7)? what the bootloader had set? did the bite log PMIC_WD?

PARKED by the coordinator 2026-11-18: three tries (z9 blank, z10 not read) have not read one register, and this is the deep-sleep line (the upstreams lane) not the bring-up of the phone itself; storage (UFS), USB networking, touch and display come first for the weakest link of the whole. The z10 init finds why it did not read in a later builder run (the banner says "pon-regs not read yet": the source it tried and its error are the lead). Rank 60 until the first parts are up.

Waits
: superseded by walleye-try-pmic-wdt-v1 (decision 2026-11-19-walleye-pmic-wdt-v1-type-is-seven): the v1 images read the PON registers and the type in their banner; drop this item when that try has run

About
: deep-sleep

Opened
: 2026-11-19

Needs
: phone

Proof
: pmic-wdt-s2-regs-read

Rank
: 61


<a id="walleye-pmic-wdt-bite-try-warm"></a>
### One PMIC bite with the type read back as warm (0x01) first; hard (0x07) only after warm restarts

Status
: dropped

Note
: DROPPED 2026-12-23 by walleye-builder under item walleye-lab-cleanup (the Top Coordinator's ruling of 2026-12-23 on that item; research walleye-lab-inventory, group pmic-superseded-by-v1), not marked done. Its own waits says to drop it once walleye-try-pmic-wdt-v1 has run; that try ran 2026-11-20: the bite at type 0x07 reset the phone, which came up in off-mode charging. NOT MEASURED: a bite with the type read back warm (0x01) - walleye-wdt-bite-pon-reasons-read carries the 0x07 and 0x01 bites, and walleye-pmic-wdt-proof now waits on it. | Way back with no hands: arm only when the type reads back as 0x01 (hard 0x07 only if warm restarted); the command loop never arms the watchdog on boot (a restart lands in a quiet loop); battery rule first. If the phone does not come back it waits for hands as before - so the read item and the warm choice come first. Expect after the bite: same slot, uptime reset, watchdog bootstatus CARDRESET.

UPSTREAMS LANE 2026-11-18 (FYI): the probable cause of z9 powering off at the bite is fixed on https://github.com/grenudi/linux topic/pmic-wdt-wake-in-suspend at f5bb57d27: the probe wrote the S2 reset type while S2 might be running (firmware-armed on msm8998, by wahoo msm-poweroff.c) with no disable or wait, so the firmware type could stay; patch 5/5 disables S2, waits, updates the type field, re-enables and reads it back (dev_dbg logs the original value). WHEN these PMIC items come back up: build from f5bb57d27 (not e123d3bff). Option C, if 0x07 reads back and it still powers off: DVDD_HARD_RESET 0x08. The bite remains parked (decision 2026-11-18-walleye-no-pmic-bite-until-reset-type) until a build shows the restart in the read-back first.

Waits
: superseded by walleye-try-pmic-wdt-v1 (decision 2026-11-19-walleye-pmic-wdt-v1-type-is-seven): the v1 images read the PON registers and the type in their banner; drop this item when that try has run

About
: deep-sleep

Opened
: 2026-11-19

Needs
: phone

Proof
: pmic-wdt-bites,pmic-wdt-restarts

Rank
: 62


<a id="walleye-ufs-match-android-z"></a>
### Build a z image whose UFS path matches Android's for this card: SAVECONFIGTIME only, the PHY table of the version read, ICE and rail loads, a card RST_n pulse (built and reviewed, NOT tried)

Status
: done

Note
: Built and reviewed, never booted: research walleye-ufs-match-built; proof tests/host/ufs-match-android.sh, its selftest and build/build-ufs-match.sh (checks ok, rebuild identical, gate fails the image by design). Not matched, by decision 2026-11-19-walleye-ufs-match-no-ice-no-linkstartup: ICE, link-startup pre-change. The try is walleye-try-ufs-match, waiting for the author's go.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-19

Needs
: build

Proof
: a built image whose quirks for H28U74301AMR equal the vendor's, reading UFS_HW_VERSION (0xE4) in its own probe, with the programmer review; named ufs-on, never booted: try waits for the author's word

Rank
: 5


<a id="walleye-ufs-go-note-for-author"></a>
### A short note for the author before the UFS go: how close the matched image is to Android's bring-up of this card, what is unknown, the remaining risk

Status
: done

Note
: Note recorded as research walleye-ufs-go-note; goes to the author through the Top Coordinator; the go stays his.

Blocked by
: walleye-ufs-match-android-z

About
: walleye-first-fastboot-boot

Opened
: 2026-11-19

Needs
: research

Proof
: a research row, one page in plain words: Android's UFS bring-up of H28U74301AMR step by step against the matched image (quirks, PHY table, clocks, rails, ICE, RST_n pulse) with each equal / different / not known; what is still unknown (UFS_HW_VERSION, read only in our own init) and what the try would read first; the remaining risk and what a failure costs with no EDL way back; the author says go or not (decision 2026-11-19-walleye-ufs-hold-second-path)

Rank
: 6


<a id="walleye-display-bisect-images"></a>
### Bisect images for the display try: the display kernel with z21's dtb (d0), then mdss+DPU only (d1), then DSI and its PHY without the panel (d2)

Status
: done

Note
: Built: boot-d0/d1/d2.img in ~/Projects/walleye-build/images-display-bisect (series build/series/display-bisect.toml, parts build/build-display-bisect-dtbs.sh, counts build/check-display-bisect.sh), each passes tests/host/ufs-off-image.sh. sha256 d0 3d67ad26ad92d46592053ae9a63442174729efdf4d5642a4201eb2fdc5d1c0e1, d1 9665b12a15d41f8528fd9076ed3d91872afa169539c6a9225da37369ed11e708, d2 e94a7b67474c03326b38d8880c19fd794931e43cd679dc0cb9b4085b6010bfbd. Not booted. Next: walleye-try-display-bisect.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19

Needs
: build

Proof
: three boot images d0, d1, d2 beside the full display image (d3 = boot-display.img, known: no shell), each passing tests/host/ufs-off-image.sh, built as lpoco-bringup bisect series files like the other bisects, with sha256 lines; d0 = the display kernel (Image.gz of boot-display.img) with z21's dtb unchanged; d1 = the display dtb with only mdss + display-controller okay (no dsi, phy, panel); d2 = d1 plus dsi and its phy okay, panel node absent; every other node as in the display dtb

Rank
: 1


<a id="walleye-try-display-bisect"></a>
### Try d0, d1, d2 once each from slot b, in order, and read whether the mainline shell comes up; stop at the first that loses it

Status
: done

Note
: proven by d0 shell up, d1 lost it (57 s to Android), stopped at d1; research walleye-display-bisect-d1-loses-the-shell. Next: split d1's mdss and display-controller nodes to see which loses the shell (a builder piece)

Blocked by
: walleye-display-bisect-images

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19

Needs
: phone

Proof
: per image d0, d1, d2 (one try each, in order, stop at the first that loses the shell): the gate passes right before the boot; the host kernel log says whether 1d6b:0104 enumerated and when (seconds after leaving fastboot); the shell read by tests/host/mainline-shell-read.sh with dmesg (DPU, DSI, PHY, panel probe lines) and the DRM connector status if it is up; if it is not, the seconds until Android is back, and /sys/fs/pstore and the boot reason read from Android; a research row naming the first image that loses the shell and what was read

Rank
: 2


<a id="walleye-display-late-probe-image"></a>
### Display late probe: the display driver built as modules and loaded by hand from the shell, with the kernel log already streamed to the host, so a hang names its last step

Status
: done

Note
: Built and counted: images-display-late/boot-display-late.img sha256 673c9582...aff4ed; tests/host/display-late-probe.sh and its selftest (21 checks); programmer review applied. Next: walleye-try-display-late-probe (the keeper).

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19

Needs
: build

Proof
: a boot image (gate passes) whose kernel carries the display path as MODULES (DRM_MSM and what it needs, the panel, in the ramdisk with depmod output and a modprobe-able list) and netconsole (NETCONSOLE=y, NETCONSOLE_DYNAMIC=y) plus the d1 dtb (mdss + display-controller okay, dsi, phy, panel as the display dtb), so nothing display-related probes at boot; a host script tests/host/display-late-probe.sh that: waits for the shell (telnet 172.16.43.1), touches /tmp/hold, starts a host UDP listener on 172.16.43.2:6666 (netconsole target set from the shell by configfs, with printk loglevel 8 and drm.debug set), also streams dmesg over TCP from the shell, then loads the modules one at a time in dependency order with a pause, writing every step to a file on the host before each load; programmer review; sha256 lines

Rank
: 1


<a id="walleye-ufs-gap-version"></a>
### UFS_HW_VERSION 3.0.0 or 3.1.0: narrow it from Android's side without a register read

Status
: done

Note
: Researched 2026-11-19 (walleye-ufs-version-from-source): still two, 3.0.0 or 3.1.0; no trace on Android; settled by the matched image's own read at the try.

About
: walleye-ufs-match-android-z

Opened
: 2026-11-19

Needs
: research

Proof
: a research row: the vendor kernel's dmesg ufs-phy lines (if any survive), the vendor dts phy node and the selection logic in the GPL wahoo 4.4 source, what each version's tables set per lane, and any public record for MSM8998 phones; verdict: known / narrowed to one with the evidence / still two, and what the matched image's own first read then settles

Rank
: 6


<a id="walleye-ufs-gap-link-startup"></a>
### Android's link-startup pre-change (RX line config, PA_VS_CONFIG_REG1 mask, hardware clock gating): spell it from source and decide whether the image carries it

Status
: done

Note
: Research walleye-ufs-gap-link-startup-read: do not carry (decision 2026-11-19-walleye-ufs-linkstartup-do-not-carry). Programmer's read not taken (no carry). Open question for the try: read PHY+0x130 bit1.

About
: walleye-ufs-match-android-z

Opened
: 2026-11-19

Needs
: research

Proof
: a research row spelling the three steps with register addresses and values from the GPL wahoo 4.4 ufs-qcom source, what mainline does for other Qualcomm hosts at link startup, and a recommendation (carry, carry later, do not), with the programmer's read; if carry: a build item for a reviewed patch on the matched image's kernel branch (built, not tried)

Rank
: 7


<a id="walleye-ufs-gap-ice"></a>
### Inline crypto engine: what Android's probe does with ICE before the first command, and whether the card path needs it

Status
: done

Note
: Research row walleye-ufs-ice-verdict: skip ICE for the read-only probe; port queued as walleye-ice-port.

About
: walleye-ufs-match-android-z

Opened
: 2026-11-19

Needs
: research

Proof
: a research row: the order of Android's ICE init (clocks, reset, key slots) against the first UFS command in the GPL source, whether any of it can touch the link or the card (the earlier judgement: no), mainline's lack of an MSM8998 ICE node and binding, and a recommendation (skip for a read-only probe, or what to add)

Rank
: 8


<a id="walleye-ufs-gap-abl-handover"></a>
### What the bootloader leaves the UFS host and card in when it hands over to a RAM-booted kernel

Status
: done

Note
: Research walleye-ufs-gap-abl-handover-read: abl leaves host+card running, kernel HCE-resets the host, matched image adds the RST_n pulse the 4 accidental probes lacked; remaining unknown (host state before reset) is the try's to read.

About
: walleye-ufs-match-android-z

Opened
: 2026-11-19

Needs
: research

Proof
: a research row: from the dmesg of the four images that had UFS on by accident (research walleye-ufs-on-by-accident: z15, z16, z17, z20) and the GPL sources of what the vendor and mainline drivers expect (host already enabled, link up, card powered), the state at our kernel's start and what the matched image's reset and enable path does about it; the unknown, if any, as a question the try answers

Rank
: 9


<a id="walleye-ufs-gap-lane1"></a>
### Whether lane 1 works under the 3.0.0 PHY table (it sets lane 0 only)

Status
: done

Note
: Research row walleye-ufs-gap-lane1: 3.0.0 table is lane 0 only; Android relies on nothing else; down lane 1 = speed risk only. Fallback: carry 3.1.0 lane-1 entries.

About
: walleye-ufs-match-android-z

Opened
: 2026-11-19

Needs
: research

Proof
: a research row from the GPL tables: what the 3.0.0 table programs for lane 1 (TX/RX), whether Android's HS-G3 two-lane link at version 3.0.0 relies on something outside the table, and what the matched image would show if lane 1 stayed down (one lane, link up at half speed: a read still works)

Rank
: 10


<a id="walleye-ufs-gap-sony-mechanism"></a>
### Why Sony's yoshino phone lost its bootloader with a UFS probe lacking quirks: the public record

Status
: done

Note
: Mechanism not published (research walleye-ufs-gap-sony-mechanism-public-record). Feeds the go note: unknown 4 stays unknown; SODP view ties the sync-length quirk to it, which the matched image lacks for Hynix.

About
: walleye-ufs-match-android-z

Opened
: 2026-11-19

Needs
: research

Proof
: a research row from public sources (mailing lists, commit messages, forum records of the yoshino UFS bricking): the mechanism if anyone published it, which command, which card, and whether the matched image's path can send it (purge, erase, a write with the wrong descriptor); the verdict in plain words, 'not published' counted as a finding with the sources searched

Rank
: 11


<a id="walleye-ufs-gap-perf"></a>
### Bus votes, PM-QoS, hardware-gated clocks, the ufs_reset pad drive: what each does and whether a probe needs it

Status
: done

Note
: Research row walleye-ufs-gap-perf: bus votes, PM-QoS, hw clock gating are performance/power only; the ufs_reset pad drive is the RST_n pulse the overlay carries. A read-only probe needs none.

About
: walleye-ufs-match-android-z

Opened
: 2026-11-19

Needs
: research

Proof
: a research row: per item what the vendor driver does, what breaks without it (performance, power, or the link), the source line, and the answer for a read-only probe (expected: not needed; the pad drive belongs with the RST_n pulse the image already carries)

Rank
: 12


<a id="walleye-try-z13"></a>
### Try z13 once from slot b: the UFS read-only try with the Hynix quirks and the purge guard at the send (replaces walleye-try-z12)

Status
: dropped

Note
: Dropped 2026-11-19: superseded by walleye-try-ufs-match (the matched image replaces z13: builder, decision 2026-11-19-walleye-ufs-match-no-ice-no-linkstartup; coordinator word). The UFS try now waits on the Android-derived solution (decision 2026-11-19-walleye-ufs-android-derived-solution).

About
: walleye-first-fastboot-boot

Opened
: 2026-11-19

Needs
: phone

Proof
: z13 once from slot b (images-z13/boot-z13.img sha256 b8348e40182e93f1f6c575abdcf586fc6ff91ebaed68bd0a9ecf51f2522cb89f), the z11 recipe; then tests/host/ufs-lsblk-check.sh must say pass (walleye-ufs-lsblk)

Rank
: 96

Witness
: person


<a id="walleye-ice-port"></a>
### Inline crypto engine port for msm8998 (ICE node, binding compatible), only if inline encryption is wanted

Status
: open

Note
: From research walleye-ufs-ice-verdict: not needed for the read-only probe; after the card path works. Upstreamable.

About
: walleye-ufs-match-android-z

Opened
: 2026-11-19

Needs
: build

Proof
: an ICE node for 0x1db0000 with its clocks reviewed against the ICE binding, the dtb builds and checks, and on the phone dmesg shows ICE enabled with the card path unchanged

Rank
: 40


<a id="walleye-display-dtb-bisect-images"></a>
### Split the display dtb: the late-probe kernel with z21's dtb (control) and with each group of the display dtb's additions alone

Status
: done

Note
: Built: boot-f0..f3.img in ~/Projects/walleye-build/images-display-dtb-bisect, SHA256SUMS-display-dtb-bisect; check-display-dtb-bisect.sh all ok (UFS-off gate on each), rebuild identical, reviewed. Research walleye-display-dtb-bisect-built. Not tried: walleye-try-display-dtb-bisect.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19

Needs
: build

Proof
: four boot images beside the late-probe image, each passing tests/host/ufs-off-image.sh, built as bisect series files like d0..d2, all with the late-probe kernel (display drivers as modules, netconsole, init-late) and a dtb that is z21's plus: f0 nothing (control); f1 only the regulator additions (vreg_l14a_1p8, vreg_l22a_3p0 under the rpm regulators and the vdd_l18_l22-supply line); f2 only the three pinctrl states (mdss_dsi_active_state, mdss_dsi_suspend_state, mdss_te_state); f3 only mdss, the display-controller, the dsi and its phy set to okay (no panel node, no regulators, no pinctrl states); sha256 lines; the diff of each dtb against z21's as a file, showing only that group

Rank
: 1


<a id="walleye-try-display-dtb-bisect"></a>
### Try f0, f1, f2, f3 once each from slot b: which group of the display dtb's additions stops the gadget

Status
: done

Note
: proven by f0,f1,f2 shell up, f3 no gadget (research walleye-display-dtb-bisect-tried)

Blocked by
: walleye-display-dtb-bisect-images

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19

Needs
: phone

Proof
: per image: the gate passes right before the boot; the host kernel log says whether 1d6b:0104 enumerated and when; if up: the shell read (mainline-shell-read.sh) with the dmesg (regulator, pinctrl and mdss lines); if not: seconds until Android is back; a research row naming which of f1, f2, f3 lost the gadget and whether f0 (the control) booted; all four are tried even after a failure (they are independent), f0 first

Rank
: 2


<a id="walleye-attend-program-touch"></a>
### One command for the touch try on z21: the reader first, the 'ready' to the author at once, a long window, the way back

Status
: done

Note
: Built: tests/attended/touch-try.rs on tools/walleye-tries; dry-run, 17 stand-in tests (a synthetic touch counted by the real touch-check.sh), clippy and fmt clean, programmer review answered. Keeper's unattended run: item walleye-attend-touch-unattended-run; attended run: walleye-try-z21-touch-events (author's go).

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19

Needs
: build

Proof
: the same shape as the display program (dry-run, unattended mode run for real, argenv, tests, review): gate, boot z21, /tmp/hold, the touch reader (tests/host/touch-read.sh logic in Rust with NOREBOOT=1) started and showing events-ready for at least 90 s BEFORE the prompt, the prompt to the author at once ('swipe across the whole glass, tap each corner, for 20 s' - printed where he reads it), the window long enough, the event counts, hold released, the way back; a keeper's record of the unattended parts run for real (reader running, a synthetic count); ENTRY FILE (the author, 2026-11-19, via the Top Coordinator, verbatim: "make sure the rust program reads cleanly and simply on the top entry file level, like any other simple scripted procedure would read"): the entry file reads top to bottom like a checklist, ONE plainly named call per step (boot_image, read_dmesg, draw_pattern, ask_author("..."), back_to_android, ...), each stopping the run on failure; plumbing, parsing and retries live in helper modules or lpoco's shared runner; the whole procedure fits on one screen. A programmer review checks this by reading the entry file alone.; runner: lpoco-attended (tag lpoco-attended-v0.29.0), use lpoco_attended::prelude::*

Rank
: 4


<a id="walleye-attend-program-pmic"></a>
### One command for the PMIC watchdog v1 try: reboot test first, then the bite, the plain-words prompts built in, the way back

Status
: done

Note
: Built: tests/attended/pmic-try.rs (23 named steps, shared runner lpoco-attended-v0.29.0) over tools/walleye-tries/src/pmic.rs; dry-run lists all steps; 29 stand-in tests (reboot test then bite; type-not-7 stops; no arming without the S2 check; bite needs two witnesses; refused arming), clippy and fmt clean; images A and B hash-checked and pass the UFS-off gate on the host; programmer review answered (self-reboot held by /tmp/hold while the author reads; per-boot file names; guard carried by arg()). No phone touched. Keeper's unattended run: walleye-attend-pmic-unattended-run; attended try walleye-try-pmic-wdt-v1.

About
: walleye-pmic-wdt-v1-image

Opened
: 2026-11-19

Needs
: build

Proof
: the same shape (dry-run, unattended mode for real, argenv, tests, review): images A then B fallback (wdt1-a, wdt1-b) behind the gate; test 1 reboot: wdt-state, arm, a clean reboot, PASS is Android up and no loop; test 2 bite last: wdt-bite, PASS is a restart by itself; the author's plain-words text of item walleye-try-pmic-wdt-v1 printed as the prompts; the power-hold fallback said; results to the upstreams coordinator's research row; a keeper's record of the unattended parts run for real (state reads, arming without the bite); ENTRY FILE (the author, 2026-11-19, via the Top Coordinator, verbatim: "make sure the rust program reads cleanly and simply on the top entry file level, like any other simple scripted procedure would read"): the entry file reads top to bottom like a checklist, ONE plainly named call per step (boot_image, read_dmesg, draw_pattern, ask_author("..."), back_to_android, ...), each stopping the run on failure; plumbing, parsing and retries live in helper modules or lpoco's shared runner; the whole procedure fits on one screen. A programmer review checks this by reading the entry file alone.; runner: lpoco-attended (tag lpoco-attended-v0.29.0), use lpoco_attended::prelude::*

Rank
: 5


<a id="walleye-display-f3-split-images"></a>
### Split f3 and test the iommu reading: f3 with iommu.passthrough=1, f3 without the mdss iommus property, and mdss alone

Status
: done

Note
: g1,g2,g3 built, checks ok, rebuild identical, reviewed; sums in walleye-build/images-display-f3-split/SHA256SUMS-display-f3-split; next: walleye-try-display-f3-split (g1 first)

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19

Needs
: build

Proof
: three boot images beside f0..f3 (images-display-dtb-bisect or a sibling folder), each passing tests/host/ufs-off-image.sh, built as bisect series files from f3 on the late-probe kernel and ramdisk: g1 = f3 unchanged but with iommu.passthrough=1 added to the command line; g2 = f3 with the iommus property removed from the mdss node (display-subsystem@c900000) and nothing else changed; g3 = only the mdss node okay (display-controller, DSI host and DSI phy left disabled); each with the diff against f3 as a file and sha256 lines; programmer review

Rank
: 1


<a id="walleye-try-display-f3-split"></a>
### Try g1, g2, g3 once each from slot b: which one keeps the gadget with the display nodes on

Status
: done

Note
: proven by: g1 and g2 shell up (gadget at 18 s), g3 no gadget (Android back 63 s); research walleye-display-f3-split-tried

Blocked by
: walleye-display-f3-split-images

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19

Needs
: phone

Proof
: per image: the gate passes right before the boot; whether 1d6b:0104 enumerated and when; if up: the shell read with dmesg (smmu, iommu, mdss lines) and /sys/kernel/iommu_groups; if not: seconds until Android is back; a research row saying which of g1, g2, g3 booted and what that says about the iommu reading; g1 first, all three tried

Rank
: 2


<a id="walleye-display-f3-node-split"></a>
### Split f3 by node: mdss, display controller, DSI host, DSI phy okay one at a time on the late-probe kernel

Status
: dropped

Note
: Superseded 2026-11-19 by walleye-display-f3-split-images (g3 is its mdss-alone image; g1 and g2 test the iommu reading first). Coordinator's word; basis research walleye-display-dtb-bisect-tried.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19


<a id="walleye-ufs-hynix-sync-length-quirk"></a>
### Decide whether the matched image carries Sony's Hynix EXTEND_SYNC_LENGTH (PA_TxHsG1/2/3SyncLength 0x48) and AVAILTXDATALANES before the UFS try

Status
: done

Note
: Verdict: do not carry; research walleye-ufs-hynix-sync-length-verdict, decision 2026-11-19-walleye-ufs-no-sync-length-quirk. Matched image unchanged; the check already counts zero.

About
: walleye-ufs-match-android-z

Opened
: 2026-11-19

Needs
: research

Proof
: a research row: Android's PA_TxHsG1SyncLength on the Pixel 2 Hynix card against Sony's 0x48, and the verdict carry or not

Rank
: 12


<a id="walleye-tone-heard"></a>
### A tone is heard from both speakers at low level

Status
: open

Note
: 2026-12-23 (steward's queue triage, s-w-qt): FREE of the author. The lab's ear hears it: lpoco lab hear (lab-tools' hear, the same that heard surya on 2026-11-10) plays a tone on each speaker and records it through the lab's microphone against the silent room. Quiet only, by decision 2026-11-17-test-sounds-are-quiet and the lab's rule: the manifest's [hear] level (default -40 dBFS, volume 25%), never a full-scale speaker test. Two things before the run, neither the author's look: device.toml has no [hear] table yet (a builder adds the tones and keeps the quiet defaults); and lpoco lab hear refuses without --placed, the word that a microphone is placed by the phone - no microphone is in the lab machine today (read 2026-12-23: every jack of card 1, front and rear mic included, reads off), so a microphone placed by the phone and left there is the lab's one standing need (surya's own microphones, lying beside walleye, are a candidate: research walleye-nfc-peer-to-peer-with-surya asks the same placement). The witness field still reads person only because no record clears it yet (a gap sent to the coordinator). | Quiet tone only; needs a witness. The Top 2026-12-23: no microphone is plugged into the lab machine; try surya's microphones first, or the Pixel's own (its microphone hears its speaker); a microphone for the lab machine is not worth asking for yet. Quiet level only, never a full-scale speaker test.

Blocked by
: walleye-adsp-q6-mi2s,walleye-tas2557-driver

About
: walleye-audio-haptics

Opened
: 2026-11-19

Needs
: phone

Proof
: lpoco lab hear --placed on walleye: a tone on each speaker at the manifest's quiet [hear] level heard above the silent room (a room of exact zero refused: the microphone did not record); never full scale

Rank
: 33

Witness
: person


<a id="walleye-wcd934x-slimbus"></a>
### WCD934x on SLIMbus: microphones (after the speaker is heard)

Status
: open

Note
: The long part; no sibling has it.

Blocked by
: walleye-tone-heard

About
: walleye-audio-haptics

Opened
: 2026-11-19

Needs
: research

Proof
: research row for the SLIMbus NGD path, then a mic test

Rank
: 32


<a id="walleye-audio-haptics-read"></a>
### Read the vendor audio dts and the vendor TAS2557 driver: MI2S clocks, ADSP firmware, minimal amp register sequence

Status
: done

Note
: Done from porthole's tree: the vendor read is not needed; porthole's driver, dts and firmware package answer the three unknowns (the amp needs its firmware). See research walleye-audio-haptics-porthole-has-it.

About
: walleye-audio-haptics

Opened
: 2026-11-19

Needs
: research

Proof
: research row walleye-audio-routing-and-amp-sequence naming clocks, firmware, register sequence

Rank
: 20


<a id="walleye-display-late-probe-l-images"></a>
### The late-probe image with the full display dtb and the iommu fix: L1 with iommu.passthrough=1, L2 without the mdss iommus property

Status
: done

Note
: Built 2026-11-19: boot-l1.img 7a45100c..., boot-l2.img 700809f5... in ~/Projects/walleye-build/images-display-late-l (research walleye-display-late-probe-l-images-built); checks pass, rebuild identical.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19

Needs
: build

Proof
: two boot images beside the late-probe image, each passing tests/host/ufs-off-image.sh and the AVB check, a rebuild identical, programmer review, sha256 lines: both are the late-probe image (kernel with the display drivers as modules, netconsole, init-late ramdisk with the module list, cmdline of the late-probe image) with the FULL display dtb (mdss, display-controller, DSI host, DSI phy okay, the panel node, regulators, pinctrl states); L1 adds iommu.passthrough=1 to the command line (the g1 recipe); L2 instead removes the iommus property from the mdss node (the g2 recipe); a diff of each against the late-probe image

Rank
: 1


<a id="walleye-try-display-late-probe"></a>
### Try the display late-probe image once: stream the kernel log, load the display modules by hand, read the last step

Status
: done

Note
: proven by L1: shell (1d6b:0104) up, display modules loaded one by one with shell alive, log stream kept, research walleye-display-late-probe-l1-modules-load-no-drm-card names the last line; Android back by itself on slot b. Stripes look and L2 not needed: no card to draw on. Script's last 7 steps run by hand after my own timeout cut it.

Blocked by
: walleye-display-late-probe-l-images

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19

Needs
: phone

Proof
: the gate passes right before the boot; the shell answers (gadget 1d6b:0104); the host script display-late-probe.sh runs with its files kept in ~/lab-material/walleye; a research row naming the last logged line before the shell or the phone died (or, if nothing died, the dmesg of the probe, the DRM connector status); Android back by itself within the 180 s timer or the fallback

Rank
: 2


<a id="walleye-drv2624-driver"></a>
### Take porthole's DRV2624 driver (patch 0018) and its dts node onto our kernel

Status
: done

Note
: Series kernel/drv2624/ (0001 binding, 0002 porthole's driver with authorship kept, 0003-0004 our fixes, 0005 walleye dts node), per-chip record in kernel/drv2624/README.md; proof tests/host/drv2624-builds.sh passes (patches apply to v7.3, drv2624.o builds W=1 without warning, dtb has vibrator@5a, reset gpio95). Not in a boot image yet. Next: walleye-haptics-i2c-answers (read-only from Android: also read which rail powers the part), then an image with the series and walleye-haptics-felt (a person). Open: binding not schema-validated (no dt-validate here); device.toml keys for library proof steps wait for docs #638.

About
: walleye-audio-haptics

Opened
: 2026-11-19

Needs
: build

Proof
: walleye-haptics-driver-builds, then walleye-haptics-felt (a person)

Rank
: 6


<a id="walleye-adsp-q6-mi2s"></a>
### Take porthole's ADSP remoteproc, q6 and sound card patches (0084, 0085, 0159) onto our kernel

Status
: in-progress

Note
: Series and host proof done (kernel/audio-adsp-q6, tests/host/audio-adsp-q6-builds.sh). Next: an image with 0001-0009 for a try (ADSP boots, APR services register) with the firmware provisioned by the keeper; the card comes with the TAS2557 and codec items.

Waits
: the sound card node waits for walleye-tas2557-driver and the WCD934x item (the series is built and tested: PR 484); no more build work before them

About
: walleye-audio-haptics

Opened
: 2026-11-19

Needs
: build

Proof
: sound-card in /proc/asound/cards (needs sound_cards in device.toml)

Rank
: 7


<a id="walleye-z21-hold-init"></a>
### z21's ramdisk with init-late's hold, so the touch window is 90 s or more

Status
: dropped

Note
: dropped 2026-11-26 by the walleye coordinator: the touch window sufficed (research walleye-z21-touch-events-pass, 3593 events; the step-group touch run reached EVENTS-READY). Reopen only if a run misses the window again (research walleye-z21-init-has-no-hold).

About
: walleye-attend-program-touch

Opened
: 2026-11-19

Needs
: build

Proof
: the image's init has the hold line (grep), gate passes, rebuild identical

Rank
: 8


<a id="walleye-attend-touch-unattended-run"></a>
### Keeper: the touch program's unattended parts run for real

Status
: done

Note
: proven by the program's log: EVENTS-READY shown, 'nobody answered' at the ask, idle-android passes; see research walleye-touch-program-unattended-run

About
: walleye-attend-program-touch

Opened
: 2026-11-19

Needs
: phone

Proof
: the run's log: EVENTS-READY shown, 'nobody answered' at the ask, phone back on Android

Rank
: 4


<a id="walleye-display-why-no-drm-card"></a>
### Find why the DRM master does not assemble on L1: read the component state, the panel's dsi device, supplies and reset gpio

Status
: done

Note
: proven by research walleye-display-why-dsi-defers-silently: the component master waits for c994000.dsi, deferred silently; cause named, fix not yet tried

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19

Needs
: phone

Proof
: a research row naming what the msm component master waits on (component debugfs, devices_deferred, fw_devlink) on L1 after the modules load; no card needed yet

Rank
: 2


<a id="walleye-display-late-probe-l3-image"></a>
### L3: the late-probe image L1 plus the vdd-supply on the dsi node, the rail read from the phone's own dtbo

Status
: done

Note
: boot-l3.img sha256 9360c0579f1350128b8f43573d9900f8c74e08e0dac21e15089a628f20924e08; see research walleye-display-late-probe-l3-built

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19

Needs
: build

Proof
: one boot image beside L1, passing tests/host/ufs-off-image.sh and the AVB check, a rebuild identical, programmer review, sha256 line: the L1 image (late-probe kernel, ramdisk, display modules, iommu.passthrough=1) whose dtb gives the DSI host node (dsi@c994000) a vdd-supply naming the rail the Pixel 2 uses for the DSI core (read from the phone's own dtbo entry 3 in ~/Projects/walleye-build/control/dtbo.img, mainline's other msm8998 boards say vreg_l1a_0p875, to be confirmed against the dtbo and the regulator list of our dts), the rail defined in our dts if it is not; a diff against L1 that shows only that supply; the tests/host/display-late-probe.sh timeout noted as 400 s or more

Rank
: 1


<a id="walleye-try-display-late-probe-l3"></a>
### Try L3 once: does the DSI host bind, does a DRM card appear, what does the connector say

Status
: done

Note
: tried once; proof read: still deferred, no card (research walleye-display-late-probe-l3-tried-still-defers). No 'console and connector read' - no card. Next: name the deferring get from the driver source, then an L4 with dev_err_probe prints or the right rail.

Blocked by
: walleye-display-late-probe-l3-image

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19

Needs
: phone

Proof
: the gate passes right before the boot; the shell up; the modules loaded by the host script (timeout 400 s or more); the dsi device bound (devices_deferred empty of c994000.dsi), the panel probe line, /sys/class/drm with a card and the connector status; a research row; if a card and a connected connector exist and everything is read, the keeper tells the coordinator 'console and connector read' so the author can be asked to look for the stripes alone; if it still defers, the next missing supply or binding named from the reads

Rank
: 2


<a id="walleye-touch-program-enter-fastboot"></a>
### touch-try.rs enters fastboot itself from Android (as pmic-try's back_to_fastboot does) before the boot step

Status
: done

Note
: touch-try.rs now has the step 'take the phone to fastboot' before the boot: host::to_fastboot (fails fast without a serial, checks adb get-state is 'device', sends adb -s SER reboot bootloader, polls fastboot up to 90 s; a phone already in fastboot is left alone). Stand-in tests: already in fastboot, from Android, adb offline/gadget, another phone's serial, timeout, no serial; touch-try.rs --dry-run passes 14 steps. Duplication with pmic.rs back_to_fastboot stays for walleye-tries-shared-lab-plumbing (use host::to_fastboot there too). Next: a keeper repeats the touch unattended run from Android.

About
: walleye-attend-program-touch

Opened
: 2026-11-19

Needs
: build

Proof
: touch-try.rs --dry-run and a stand-in test pass starting from Android

Rank
: 2


<a id="walleye-display-dsi-defer-source-read"></a>
### Read which call in msm's DSI host probe defers silently on L3, against our dsi node and the regulators the kernel has registered

Status
: done

Note
: Done 2026-11-19: research walleye-display-dsi-defer-pinctrl-stubs; the defer is pinctrl_bind_pins on the overlay's stub labels, not in the msm driver. Failing test tests/host/dtb-display-pinctrl-labels.sh.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19

Needs
: research

Proof
: a research row naming, from the v7.3 source (drivers/gpu/drm/msm/dsi/dsi_host.c, dsi.c, dsi_manager.c and the regulator bulk get), every return that is -EPROBE_DEFER without a message in dsi_dev_probe and msm_dsi_host_init, and for each whether our dsi node (dsi@c994000 in the L3 dtb) can trigger it: the regulators vdd and vdda (are vreg_l1a_0p875 and the vdda rail registered by the time the dsi probes, and by which driver), the phy, the clocks, the panel/bridge endpoint, the gpios; a ranked list of what to check first, and the exact dtb or kernel change for L4 if one is evident

Rank
: 2


<a id="walleye-display-late-probe-l4-trace-image"></a>
### L4: L3 with function tracing (function_graph with return values) so the failing call in the dsi probe names itself

Status
: dropped

Note
: Superseded 2026-11-19 by decision 2026-11-19-walleye-display-l4-pinctrl-labels-not-trace: the source read named the defer (pinctrl_bind_pins on the overlay's stub pinctrl labels) without a trace; a trace kernel is not needed. Word: walleye-research.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19

Needs
: build

Proof
: one boot image beside L3, UFS-off gate and AVB pass, a rebuild identical, programmer review: the L3 image whose kernel also has FTRACE, FUNCTION_TRACER, FUNCTION_GRAPH and FUNCTION_GRAPH_RETVAL (and tracefs/debugfs mounted by the init as L1-L3 do), and a host script step (or a small script beside display-late-probe.sh) that before loading msm.ko sets tracing to function_graph with the funcgraph-retval option on and set_graph_function to msm_dsi_host_init and dsi_dev_probe (and their callees), loads the modules, then reads trace back to a host file; a diff against L3 showing only the config and the script

Rank
: 3


<a id="walleye-try-display-late-probe-l4"></a>
### Try L4 once: the pinctrl-labels image; read whether the dsi probes, a DRM card appears and the panel binds

Status
: done

Note
: tried once; proven by research walleye-display-late-probe-l4-tried-dsi-binds-panel-defers-on-reset: dsi binds, panel defers on reset-gpios (gpiolib_shared proxy), no card. Next: L5 for the shared-GPIO proxy of tlmm 94.

Blocked by
: walleye-display-late-probe-l4-pinctrl-labels-image

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19

Needs
: phone

Proof
: the gate passes right before the boot; shell up; the host script loads the modules; a research row with devices_deferred, /sys/class/drm and the dmesg lines of the dsi and panel probe; if a DRM card appears: connector status and 'console and connector read' to the coordinator; if the dsi still defers: the next candidate of research walleye-display-dsi-defer-pinctrl-stubs item 6

Rank
: 3


<a id="walleye-attend-touch-unattended-run-2"></a>
### Repeat the touch program's unattended run from Android with no hand step (the enter-fastboot step is in)

Status
: done

Note
: proven by clean run 2026-11-19 (research walleye-touch-program-unattended-run-2): steps to EVENTS-READY pass, stops at ask 'nobody answered', idle-android passes. Attended try walleye-try-z21-touch-events can now be offered (still needs z21-hold-init for a longer window).

About
: walleye-attend-program-touch

Opened
: 2026-11-19

Needs
: phone

Proof
: touch-try.rs run from the lab folder with standard input from /dev/null starting with the phone on Android: it takes the phone to fastboot itself (PR 465), passes every step up to EVENTS-READY, stops at the ask with 'nobody answered', and the phone is back on Android (idle-android passes); the program's log recorded

Rank
: 3


<a id="walleye-display-late-probe-l4-pinctrl-labels-image"></a>
### L4: L3 with the four overlay pinctrl labels on real tlmm groups (the dsi no longer defers on pinctrl)

Status
: done

Note
: Built: boot-l4.img sha256 1dfeebe2c1b6867a0f3fb9f18094e3755e9933cee668dbb177d5af27ed1750d9; research walleye-display-late-probe-l4-built. Next: walleye-try-display-late-probe-l4.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19

Needs
: build

Proof
: tests/host/dtb-display-pinctrl-labels.sh passes on the L4 dtb (fails on l3.dtb today); UFS-off gate and AVB pass; rebuild identical; programmer review

Rank
: 2


<a id="walleye-overlay-stub-refs-other-nodes"></a>
### Read every overlay fragment that targets one of our real nodes for phandles into our stubs (the same silent defer elsewhere)

Status
: done

Note
: Researched 2026-11-19, research walleye-overlay-stub-refs-other-nodes: only dsi@c994000 (and disabled dsi@c996000) of our nodes point at stubs; check tests/host/dtb-overlay-stub-refs.sh fails on l3.dtb, to be run on L4's dtb. Supplies vci/wqhd-vddio on the dsi stay stubs: for the panel's probe item.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-19

Needs
: research

Proof
: a research row listing each such property, and a generic check beside tests/host/dtb-display-pinctrl-labels.sh that fails while any remains

Rank
: 4


<a id="walleye-slpi-boot-qrtr"></a>
### Sensors: enable remoteproc_slpi with the phone's own firmware and read qrtr services

Status
: done

Note
: proven by procedures/slpi-boot-on-the-pixel-2.rs run 2026-11-25: slpi running, now up, 23 qrtr services (research walleye-slpi-boot-first-text). The proof test tests/health/base/slpi-sensor-service.sh itself is not run on the phone; judge tests to move onto the captured text next.

Blocked by
: walleye-slpi-boot-procedure

About
: sensors

Opened
: 2026-11-19

Needs
: phone

Proof
: tests/health/base/slpi-sensor-service.sh

Rank
: 4


<a id="walleye-nfc-nxp-nci-node"></a>
### NFC: nxp-nci node for the PN553 from the Android dtb

Status
: in-progress

Note
: 2026-12-23 (steward's queue triage, s-w-qt): FREE of the author. The tag poll's proof moves to research walleye-nfc-peer-to-peer-with-surya (walleye and surya lying together, one polls, the other answers as a target, no person); this item is blocked by it, and its proof's tag poll is that run's poll. | run 3: the no-tag poll ran and ended 'no target' (research walleye-nfc-poll-no-tag-run). Left: the tag poll, a tag on the phone's back under the author's go.

Waits
: nothing of the author: the tag poll waits on research walleye-nfc-peer-to-peer-with-surya (blocked_by); this text stands in for an empty waits only because no record clears waits yet

Blocked by
: walleye-nfc-peer-to-peer-with-surya

About
: nfc

Opened
: 2026-11-19

Needs
: phone

Proof
: tests/health/base/nfc-present.sh passes, then a tag poll

Rank
: 22

Witness
: person


<a id="walleye-deep-sleep-baseline"></a>
### Deep sleep: measure Android's suspend current, then enable PSCI cpuidle + s2idle

Status
: open

Note
: 2026-12-23 (steward's queue triage, s-w-qt): FREE of the author: the phone's own fuel gauge first, a meter only if the gauge cannot answer. Android exposes the gauge (fixture tests/fixtures/phone-text/power-supply-facts-android-b-2026-11-25.cap: battery and bms current_now, 9765 uA with the cable in and the battery full). The research question first: can Android's own gauge give a 10-minute suspend current - its charge counter or average current over the window - with the cable's charging held off (the charger's input suspend) or the host quiet, and does a USB connection keep the phone awake; then the baseline is a keeper's read, then the PSCI cpuidle and s2idle half. Only if the gauge cannot answer is a meter bought (the author's money: say its price then). | From walleye-deep-sleep-way. Needs a meter and the author's hands for the baseline; after the PMIC watchdog proof. Rank 23 set 2026-11-19 by the coordinator, after the display and the attended tries. Its firmware (the phone's own) reaches the test ramdisk from ~/lab-material, never git; no UFS-on image (the gate stays).

Waits
: nothing of the author: research on the phone's own fuel gauge first; a meter, the author's money, only if the gauge cannot answer

Blocked by
: walleye-ufs-readonly

About
: deep-sleep

Opened
: 2026-11-19

Needs
: research

Proof
: tests/health/base/suspend-residency.sh passes and a 10-minute suspend current is measured against idle

Rank
: 23

Witness
: person


<a id="walleye-fingerprint-identify"></a>
### Fingerprint: identify the sensor and its bus from the vendor dtb (host only), then decide

Status
: done

Note
: Done 2026-11-19: fpc,fpc1020, irq86 reset128 vdd_io S4, no SPI in dtb. Next: walleye-fingerprint-spi-hwid.

Blocked by
: walleye-ufs-readonly

About
: fingerprint

Opened
: 2026-11-19

Needs
: research

Proof
: a named compatible string recorded in a part row

Rank
: 24


<a id="walleye-camera-camss-diff"></a>
### Camera: diff wahoo downstream camera dtsi against sdm660 camss tables (host only), then port

Status
: open

Note
: From walleye-camera-way. 40-80 h port after UFS, modem, sensors. Rank 90 set 2026-11-19 by the coordinator, after the display and the attended tries. Its firmware (the phone's own) reaches the test ramdisk from ~/lab-material, never git; no UFS-on image (the gate stays).

Blocked by
: walleye-ufs-readonly

About
: camera-rear

Opened
: 2026-11-19

Needs
: research

Proof
: a research row with the diff and a go or no-go for a camss msm8998 port; test camera-sensor-present.sh stays failing until a frame

Rank
: 90


<a id="walleye-fingerprint-spi-hwid"></a>
### Fingerprint: read the sensor's HWID over SPI from a test kernel (one try), find the QUP and whether TrustZone blocks it

Status
: open

Note
: From walleye-fingerprint-identify-dtb. Host first: find which BLSP SPI the sensor wires to (try each BLSP SPI with a dts node, irq 86 / reset 128, vdd_io S4 on). One test-ramdisk try, no UFS-on image. Bounded: if every QUP faults or reads 0xff, record TZ-locked and stop.

Waits
: a test kernel with the SPI nodes and a one-command procedure (keeper 2026-12-01 found none)

Blocked by
: walleye-fingerprint-identify

About
: fingerprint

Opened
: 2026-11-19

Needs
: phone

Proof
: tests/health/base/fingerprint-hwid-read.sh (fails until the chip id is read)

Rank
: 95


<a id="walleye-try-z21-touch-events"></a>
### Touch events on z21: a person touches the panel while the reader reads the RMI4 input device

Status
: done

Note
: proven by tests/attended/touch-try.rs: 3593 EV_ABS events, research walleye-z21-touch-events-pass; phone back on Android

About
: walleye-first-fastboot-boot

Opened
: 2026-11-19

Needs
: phone

Proof
: z21 (UFS off, gate passed right before the boot) once from slot b with a PERSON at the phone: the keeper starts tests/host/touch-read.sh with NOREBOOT=1 behind the network shell once the gadget is up and the RMI4 device is listed (rmi4 0-0020, Synaptics S3708AR, input1 as the z21 try found), says the word, and the person touches the glass for the 20 s the reader reads /dev/input/event*: slow drags across the whole panel and a tap in each corner; the reader saves events.txt; tests/host/touch-check.sh passes with EV_ABS events (position/slot); then the part-compare capture for touch over the shell (NOREBOOT) for the record, and the init's own reboot at 180 s returns the phone to Android by itself. The person sees nothing on the screen (our kernel drives no display; the panel keeps its last frame or stays dark). Way back: none needed beyond the init's reboot; if the phone is not Android (adb device) 10 minutes after the try, hold Power ~15 s. Attended (witness=person): runs only with a go from the author, delivered by the top coordinator

Rank
: 1

Witness
: person

Go until
: 2026-11-19T16:18:02+01:00


<a id="walleye-pmic-program-first-ask-after-boot"></a>
### pmic-try.rs asks the author only after boot A, the shell and the S2-type read, so the unattended run proves those steps

Status
: done

Note
: Built 2026-11-19: ask 7 (TWO_TESTS) now follows boot A, the shell and the S2-type read; the gates still come first. cargo test 31 pass, fmt and clippy clean, --dry-run passes (23 steps). The unattended run on the phone is the keeper's: repeat walleye-attend-pmic-unattended-run.

About
: walleye-attend-program-pmic

Opened
: 2026-11-19

Needs
: build

Proof
: pmic-try.rs run with stdin from /dev/null on the phone gets through the gates, the boot of image A, the shell, the S2 type read and the hold, and stops at the first ask ('nobody answered') with nothing armed and no bite; its --dry-run still passes; the stand-in tests still pass; the plain-words ask and the safety order (reboot test first, bite last) are unchanged for the attended run

Rank
: 4


<a id="walleye-drv2624-image"></a>
### A test image with the DRV2624 series, so the haptics chip can be probed on the phone

Status
: done

Note
: boot-drv1.img sha256 96e85804db5478aae4525266997dfcf65f6990493cbb00ac3398114cc3501e8b built, not tried; the i2c read is walleye-haptics-i2c-answers

About
: walleye-audio-haptics

Opened
: 2026-11-19

Needs
: build

Proof
: one boot image (UFS-off gate and AVB pass, rebuild identical, programmer review) of the lane's mainline test kernel with the kernel/drv2624 series applied (the driver as a module in the ramdisk or built in), the walleye dts node vibrator@5a (reset gpio 95), the ramdisk with the telnet shell; sha256 line; tests/host/drv2624-builds.sh still passes

Rank
: 6


<a id="walleye-haptics-i2c-answers"></a>
### Phone: i2c_6 shows 0x5a and the DRV2624 id register reads back

Status
: done

Note
: proven by drv1 try 2 (research walleye-drv2): the DRV2624 id register reads back 0x03 through the driver bound at 0-005a (i2c-0; the dts label i2c_6 is not the Linux number). The suite's haptics-chip-present test was not run on the phone. Rail not measured; no effect played: follow-up is the haptics effect try.

Blocked by
: walleye-drv2624-image

About
: walleye-audio-haptics

Opened
: 2026-11-19

Needs
: phone

Proof
: haptics-chip-present

Rank
: 7


<a id="walleye-display-late-probe-l5-gpio-shared-proxy"></a>
### Name why the gpiolib_shared proxy for the panel reset (tlmm 94) is missing, and make an L5 image that fixes it

Status
: done

Note
: L5 built (research walleye-display-late-probe-l5-built); try queued as walleye-try-display-late-probe-l5

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19

Needs
: build

Proof
: null

Rank
: 1


<a id="walleye-tas2557-upstream-v3-first"></a>
### TAS2557: weigh Boiano's v3 on the list (binding + driver) against porthole's port before walleye-tas2557-driver is built

Status
: done

Note
: Decided 2026-11-19: v3 is the base (decision 2026-11-19-walleye-tas2557-from-upstream-v3).

About
: walleye-audio-haptics

Opened
: 2026-11-19

Needs
: research

Proof
: a research row naming which driver walleye builds and why, and walleye's dts written to the binding chosen

Rank
: 5


<a id="walleye-tas2557-driver"></a>
### Build the TAS2557 series on walleye from Boiano's v3: binding, driver, walleye dts

Status
: in-progress

Note
: 2026-11-26 (walleye-builder): steps 1 and 2 done. topic/walleye-tas2557-v3 (4b5ddbd8f821, two FROMLIST commits of Boiano's v3 on v7.3, pushed) passes dt_binding_check and builds W=1 clean; dt/msm8998-google-walleye-tas2557.dtso (an overlay) merges onto the walleye dtb (reg 0x4c 0x4d, reset pm8998 gpio6 active low). Evidence: research walleye-tas2557-v3-builds. Left: step 3 is item walleye-tas2557-try-image; step 4's unknowns need that boot try. The four supplies and the INT gpio are not read: the stock node has no supply property, but its driver asks for the pm8998 BoB regulator, so VBAT may be BoB (a lead). Proof test walleye-tas2557-driver-builds is not written yet: item walleye-tas2557-builds-test.

Blocked by
: walleye-tas2557-try-image

About
: walleye-audio-haptics

Opened
: 2026-11-19

Needs
: build

Proof
: walleye-tas2557-driver-builds, then amp-present-0x4c/0x4d

Rank
: 8


<a id="walleye-tas2557-list-reply"></a>
### Reply to Boiano's v3 on linux-sound with walleye's TAS2557 result

Status
: open

Note
: 2026-12-23 (steward's queue triage, s-w-qt): the post is the author's, but the text is not written: no draft exists (none in the repository, the research folder walleye-tas2557-series or the lab disk), and its result - the tone heard - is not measured yet. So it is walleye's build work first: after walleye-tone-heard, draft the reply from the measured result (first msm8998 board and first Pixel, PG2.1 stereo pair on MI2S, whether the startup table fits, answering Mark Brown's board-specific remark), check its facts against the run's records, and put it in a file he can read (the notes folder, as a link relative to ~); only then is it his: his yes to post it under his name. | First msm8998 board and first Pixel (PG2.1, stereo pair on MI2S); also whether the startup table fits it, answering Mark Brown's board-specific remark. Draft only; the author sends.

Waits
: the author's yes to post under his name - asked only once walleye's draft is in a file he can read; nothing of his before it

Blocked by
: walleye-tone-heard

About
: walleye-audio-haptics

Opened
: 2026-11-19

Needs
: build

Proof
: an upstream item for the reply, state sent

Rank
: 34


<a id="walleye-try-display-late-probe-l5"></a>
### Try L5 once: the reset-gpio claimant moved off the dsi node; read whether the panel binds and a DRM card appears

Status
: done

Note
: proven by: L5 tried once from slot b; no gpiolib_shared line, DRM card0, DSI-1 connected 1080x1920 (research walleye-display-late-probe-l5-tried-dsi-connected-1080x1920)

Blocked by
: walleye-display-late-probe-l5-gpio-shared-proxy

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19

Needs
: phone

Proof
: the gate passes right before the boot; shell up; the host script loads the modules; a research row with devices_deferred, /sys/class/drm and the dmesg lines of the dsi and panel probe; the line 'cannot find GPIO chip gpiolib_shared.proxy' gone; if a DRM card appears: connector status to the coordinator

Rank
: 1


<a id="walleye-tas2557-firmware-source"></a>
### Where the TAS2557 firmware blob comes from for walleye, and whether the lab may ship it

Status
: done

Note
: DONE 2026-11-19: the phone's own file /vendor/firmware/tas2557s_PG21_uCDSP.bin was read with adb root (rooted debugging, the author's word), 101481 bytes, sha256 ffadec7eca5fc90617c482f5582be6873ab34c7edfd80ef452cba3806b8107b0, kept mode 600 in ~/lab-material/walleye/tas2557 (never git). The comparison with porthole's copy is dropped: porthole's APKBUILD lists only the source archive, not this file, and the phone's own file is the source (decision 2026-11-19-walleye-tas2557-firmware-stays-on-the-phone); nothing was downloaded.

About
: walleye-audio-haptics

Opened
: 2026-11-19

Needs
: phone

Proof
: tas2557-firmware-hash-matches

Rank
: 1


<a id="walleye-display-stripes-image"></a>
### L6: L5 plus a stripe drawer, so the booted image draws red, green, blue and white stripes on card0 and holds them

Status
: done

Note
: L6 built: images-display-stripes/boot-l6.img sha256 8ca3af87...; try is walleye-try-display-stripes-unattended with STRIPES_SECONDS=60

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19

Needs
: build

Proof
: one boot image beside L5 (UFS-off gate and AVB pass, rebuild identical, programmer review, sha256 line): L5 with a way to put four vertical stripes (red, green, blue, white, in that order, full panel 1080x1920) on the connector DSI-1 and hold them for a given number of seconds, chosen after a look around (fbdev /dev/fb0 from DRM_FBDEV_EMULATION, or a small static program on a dumb buffer, or modetest if a build exists), the drawer in Rust or a ready tool (no shell logic past one-off glue), a log line at the draw and at the release, and a step that reads back what the connector says (status, enabled, the mode); a diff against L5 showing only the drawer, its files in the ramdisk and its start from the late-probe script

Rank
: 1


<a id="walleye-try-display-stripes-unattended"></a>
### Draw the stripes on L6 with nobody looking and read what the panel path says

Status
: done

Note
: proven in part: gate and shell passed; stripes drawn (pan/commit/unblank 0), connector connected/enabled, panel init commands sent, no panel error, Android back on b (research walleye-display-stripes-l6-tried-draw-calls-ok). Gaps: drawer exit code and 60 s hold not captured (host script's session cut it); glass not looked at.

Blocked by
: walleye-display-stripes-image

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19

Needs
: phone

Proof
: the gate passes right before the boot; shell up; the modules loaded; the stripes drawn and held at least 60 s; the dmesg lines of the panel's prepare and enable (and any error), the connector status and enabled state; the phone back on Android; a research row saying whether anything failed in the draw; the author is NOT asked (decision 2026-11-19-walleye-attended-tries-one-command: attended only when the unattended parts have run for real)

Rank
: 2


<a id="walleye-display-stripes-script-detach"></a>
### display-late-probe.sh runs the stripe drawer detached and reads its log and exit code after the hold

Status
: done

Note
: display-late-probe.sh starts the drawer with setsid into /tmp/stripes.log on the phone, sleeps the hold plus 10 s, reads the log and stripes-rc; selftest fake phone updated, all checks pass. Not yet run on the phone: the next L6 try is the real proof.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19

Needs
: build

Rank
: 3


<a id="walleye-wdt-state-without-sysfs-identity"></a>
### wdt-state finds the PMIC watchdog without sysfs identity (the test kernel has no WATCHDOG_SYSFS attributes)

Status
: done

Note
: proven by run 3: wdt-state pmic=watchdog1 soc=watchdog0 in image A without sysfs identity (checks 5-6 pass)

About
: walleye-attend-program-pmic

Opened
: 2026-11-19

Needs
: phone

Proof
: pmic-try.rs passes checks 5-6 on image A (wdt-state pmic=watchdogN)

Rank
: 5


<a id="walleye-tries-shared-lab-plumbing"></a>
### walleye-tries: one shared Lab type for the plumbing touch and pmic both copy

Status
: done

Note
: Landed: tools/walleye-tries/src/lab.rs holds the plumbing both tries shared (shell, script, serial, battery_is_good, android_is_back, phone_is_in_fastboot); pmic back_to_fastboot is host::to_fastboot; host::in_fastboot errors on an unrunnable fastboot; an unreadable device.toml is named; pmic-try.rs has a 'phone is in fastboot' step. Left for later: an Image enum for A/B, the A->B fallback's witnesses, bootreason/slot in the bite pass (not in this item's proof).

About
: walleye-attend-program-pmic

Opened
: 2026-11-19

Needs
: build

Proof
: both tries on one Lab type, tests pass; pmic.rs back_to_fastboot moves onto host::to_fastboot (#465); host::to_fastboot: an empty serial fails fast, an unrunnable fastboot errors at once instead of waiting out the 90 s timeout, an unreadable device.toml names the file; pmic-try.rs takes the phone to fastboot itself from Android (host::to_fastboot), so the unattended run needs no adb reboot bootloader by hand

Rank
: 4


<a id="walleye-procedures-one-shape"></a>
### Move the attended programs to procedures/NAME.rs and tools/walleye-tries to procedures/steps, dropping what lab-tools' step library takes

Status
: done

Note
: Done 2026-11-26 (walleye-builder): tests/attended is gone, every program is procedures/NAME.rs on the one pin lpoco-attended 0.46.4, and the steps crate is procedures/steps (crate name walleye-tries kept). Checks listed in session log 2026-11-26-walleye-builder-steps-crate-moved.

Blocked by
: walleye-try-settings-into-device-toml

About
: walleye-first-fastboot-boot

Opened
: 2026-11-19

Needs
: build

Proof
: tests/attended/*.rs now in procedures/*.rs (touch-try, and the PMIC program when it has landed), tools/walleye-tries now procedures/steps with only the steps the library does not have (boot_once, wait_for_usb, back_to_known_good, read_dmesg removed in favour of the library's), lpoco attended check passes on each, the stand-in tests still pass, the entry files still read as a checklist on one screen (decision 2026-11-19-walleye-attended-tries-one-command); paths in the backlog notes and the README updated; the PMIC and touch programs use the library's dmesg_clean, check_probe, wait_for_phone, read_dmesg and wait_for_usb (v0.29.2 or later) in place of their walleye-tries copies; the person steps use the library's physical-act steps once released (touch: swipe and touch; PMIC: press_power for the 15 s fallback and confirm; display: look_for("the four stripes")) in place of ask_author, which stays as confirm for one release; the person steps of the touch and PMIC programs use the physical steps (swipe, touch, press_power, look_for, confirm) of v0.31.0 or later; pinned to lpoco-attended v0.31.1 or later, 'lpoco-attended check' passes on every procedure; the settings stay read from WALLEYE_TRY_* until walleye-try-settings-into-device-toml (waiting for manifest keys) moves them

Rank
: 7


<a id="walleye-try-display-stripes-unattended-2"></a>
### Draw the stripes on L6 again with the drawer detached, nobody looking: read the drawer's result and the full hold

Status
: done

Note
: proven by research walleye-display-stripes-l6-tried-2-drawer-held-60s: drawer exit 0, 60.3 s hold, phone back on Android. Script flaw (fixed sleep too short; host script said fail) goes to walleye-display-late-probe-poll-stripes-rc

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19

Needs
: phone

Proof
: the gate passes right before the boot; shell up; the modules loaded; display-late-probe.sh (STRIPES_SECONDS=60) runs the drawer with setsid into /tmp/stripes.log and reads the log and stripes-rc after hold+10 s: the drawer's exit code 0, the hold lasted the full 60 s, each ioctl result; the panel prepare and enable lines; the phone back on Android; a research row

Rank
: 2


<a id="walleye-attend-pmic-unattended-run"></a>
### Keeper: the PMIC program's unattended parts run for real

Status
: done

Note
: proven by run 3 (2026-11-19): steps 1-7 pass on the sysfsless pair, stopped at the first ask; idle-android: adb up on slot b, 4385 mV. The attended tests (reboot, bite) are the author's one command: tests/attended/pmic-try.rs

About
: walleye-attend-program-pmic

Opened
: 2026-11-19

Needs
: phone

Proof
: the log shows the steps up to the first ask pass; idle-android passes

Rank
: 5


<a id="walleye-try-settings-into-device-toml"></a>
### Move the WALLEYE_TRY_* settings into device.toml, under the tables that already hold those facts

Status
: done

Note
: Landed: every WALLEYE_TRY_* setting is a device.toml key read by dev()/proc() at the top of main (decision 2026-11-19-walleye-tries-read-device-toml). Left: tests/host/battery-ok.sh still reads BATTERY_MIN_MV and bare adb/fastboot (the [health] battery_floor_mv key is declared nowhere yet); a lab clone needs build/images linked to ~/Projects/walleye-build; the images are the rebuilt sysfs-less pair.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-19

Needs
: build

Proof
: every WALLEYE_TRY_* setting of tools/walleye-tries/src/settings.rs is a key of this lab's device.toml, in the table that already holds that fact ([boot], [boot.gadget], the network address and port, the images folder, the battery floor and so on); a new key only where no table holds the fact; settings.rs and the programs read them through the library's named-key reads and no device fact is read from an environment variable; a missing key fails the program's --dry-run; the stand-in tests still pass; the README and the program notes name the keys; [kernels] test and kept and [[host.gadget]] usb_id declared in device.toml; every key read at the top of main, none inside a step closure; [images.wdt1_a] and [images.wdt1_b] name the rebuilt pair with their sha256

Rank
: 6


<a id="walleye-battery-floor-in-device-toml"></a>
### Declare [health] battery_floor_mv in device.toml and read the floor and the tools (adb, fastboot) from it in the programs and in battery-ok.sh

Status
: done

Note
: Landed by walleye-builder 2026-11-19: device.toml [health] battery_floor_mv = 3700 with battery_source = fastboot-getvar (the manifest requires the pair; battery-ok.sh still tries adb first while Android runs, same voltage); Settings reads health.battery_floor_mv at the top of main; battery-ok.sh takes floor and [tools] adb/fastboot from the manifest (a missing or non-numeric floor is skip); selftest has a manifest case; 32 stand-in tests, clippy, fmt, both --dry-run pass.

About
: walleye-attend-program-touch

Opened
: 2026-11-19

Needs
: build

Proof
: device.toml declares [health] battery_floor_mv = 3700 (and how it is read) and [tools] adb and fastboot; the touch and PMIC programs read the floor with dev("health.battery_floor_mv") at the top of main (a missing key fails --dry-run); tests/host/battery-ok.sh takes the floor from the manifest, not BATTERY_MIN_MV, and calls adb and fastboot by the manifest's [tools] names; battery-selftest.sh and the stand-in tests pass

Rank
: 6


<a id="walleye-host-lpoco-matches-manifest"></a>
### The host's installed lpoco (0.24.0) accepts this lab's device.toml (manifest v0.32 keys)

Status
: done

Note
: DONE 2026-11-19: orchestration prepared the host to the lpoco family 0.32.1 (0 root commands); lpoco lab keeper status and lpoco lab fastboot state read main's device.toml cleanly from a fresh worktree (checked here: 'free'; 'FA81N1A00790 is not in fastboot now (Android, adb)').

Waits
: orchestration: a host prepare to an lpoco release whose manifest is v0.32 or later (note walleye-to-orchestration-installed-lpoco-too-old.md in the shared notes folder); they tell the version

About
: walleye-attend-program-touch

Opened
: 2026-11-19

Needs
: phone

Proof
: lpoco lab keeper status and lpoco lab fastboot state run from a fresh worktree of main without a TOML error; the keeper takes and releases a lease from a fresh worktree

Rank
: 1


<a id="walleye-attend-program-display"></a>
### One command for the display try: a Rust program that boots the display image, reads the console and the DRM connector, shows the stripes, prompts the author and returns the phone to Android

Status
: done

Note
: proven by the unattended real run 2026-11-19 (host lpoco 0.32.1, stdin /dev/null): 12 steps passed (13 modules loaded, DSI-1 connected enabled 1080x1920, drawer drew), stopped at look_for 'nobody answered'; the program stops there without its own way back, so the test image's deadman restarted the phone and adb shows Android on slot b within minutes. idle-android suite not run (no phone password file); adb and fastboot state read instead. Whether the glass lit still waits for the author's look: run the program attended.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19

Needs
: phone

Proof
: keeper runs procedures/display-stripes-on-the-pixel-2.rs once for real on host lpoco 0.32.1, stdin from /dev/null: stops at look_for with 'nobody answered', phone back on Android (idle-android passes), record landed

Rank
: 1


<a id="walleye-display-late-probe-poll-stripes-rc"></a>
### display-late-probe.sh polls for stripes-rc (bounded) instead of a fixed sleep of STRIPES_SECONDS+10

Status
: dropped

Note
: DROPPED 2026-12-23 by walleye-builder under item walleye-lab-cleanup (whose word: the Top Coordinator's ruling of 2026-12-23 on that item, that items closed by inference are dropped, not done; research walleye-lab-inventory, group display-finished). The held stripes and the kernel log were seen on the glass (research walleye-display-l7-looks-seen) and nobody waits for this script's real run. Not measured: a real L6 run of tests/host/display-late-probe.sh with the poll never ran. | From the second L6 try: the drawer needs ~12 s after the settle to reach the hold and the fixed read came too early; the script said fail though the drawer exited 0. Rank 8 (2026-11-19): the display procedure polls the drawer itself; this fix is only for the shell script's own use. Rank 30 (2026-11-19 coordinator): the display procedure polls the drawer itself and does not use this script; a real L6 run of the script is wanted only when a phone slot is idle, after the display procedure's unattended run.

Waits
: a prepared one-command L6 procedure and image (keeper runs 2026-12-01 found none); a phone slot left idle

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19

Needs
: phone

Proof
: tests/host/display-late-probe-selftest.sh passes with a drawer that ends late (done, PR); a real L6 run reports pass

Rank
: 30


<a id="walleye-pmic-program-way-back"></a>
### pmic-try.rs always takes the phone back to Android when it stops, however it stops: the way back is a last step that runs after a failure or an unanswered ask

Status
: done

Note
: Built (branch topic/pmic-way-back): watch.rs re-runs pmic-try.rs as a child and runs Lab::way_back after it (Android: nothing; fastboot: fastboot reboot; shell: reboot -f, then sysrq b; else power-hold sentence, non-zero), only when the child acted on the phone; 61 stand-in tests (no answer, failed check, Ctrl-C, shell silent, sysrq fallback, fastboot, untouched), clippy, fmt, dry-run lists the step. Proven on stand-ins only: the builder never touches the phone; the real run is the PMIC attended try. Not done: touch and display programs (z21 and L-images restart by themselves; Lab::way_back is shared, add the watch when one needs it). Review leftovers: SIGTERM to the parent alone kills only the child (SIGKILL), a second Ctrl-C during the way back does nothing.

About
: walleye-attend-program-pmic

Opened
: 2026-11-19

Needs
: build

Proof
: after an unanswered ask, a failed check and a Ctrl-C the program ends with the phone on Android (idle-android passes) without a hand step: it sends reboot -f over the telnet shell, then the sysrq trigger (echo b > /proc/sysrq-trigger) as the fallback, waits for adb, and if the phone does not return says the power-hold sentence (hold power about 15 s) and exits non-zero; the run still counts as failed or stopped; a stand-in test per path (no answer, check failure, shell silent); the library's back_to_known_good is used if it covers this, otherwise a helper in tools/walleye-tries; dry-run lists the step

Rank
: 2


<a id="walleye-pmic-program-ab-and-witnesses"></a>
### PMIC program: an Image type for A and B, the A-to-B fallback's witnesses with a stand-in test, and bootreason and slot read in the bite pass

Status
: done

Note
: Landed: Image type, fallback stand-in test, bootreason and slot step; 64 tests, clippy, fmt, dry-run pass. No phone try run (builder never touches the phone).

About
: walleye-attend-program-pmic

Opened
: 2026-11-19

Needs
: build

Proof
: pmic-try.rs and tools/walleye-tries/src/pmic.rs: one Image type (A, B) replacing loose paths; a stand-in test that A not booting leads to B and says so in the log; the bite pass reads the boot reason and the active slot from Android afterwards and records them; 32 stand-in tests plus the new ones pass, clippy and fmt clean, --dry-run passes; the program's default images are the rebuilt pair images-wdt1-sysfsless (A and B), not images-wdt1

Rank
: 3


<a id="walleye-modem-mss-image"></a>
### A test image with remoteproc_mss: the qcom_q6v5_mss node, rmtfs memory, the modem firmware set in the ramdisk, rmtfs read-only on the modem partitions' copies

Status
: done

Note
: 2026-11-27 (walleye builder): image modem built and checked on the host: ae22f965 (device.toml [images.modem]); kernel by the sandbox, ramdisk 9721e71d, firmware pushed by tar (decision 2026-11-27-walleye-modem-firmware-is-pushed-not-packed; the proof's 'ramdisk holding the firmware' is replaced by that: 61 MB does not fit 32 MiB). Programmer review done, its findings fixed. Next: walleye-modem-firmware-push-procedure, then walleye-try-modem-mss.

Blocked by
: walleye-modem-mss-dtb

About
: walleye-modem-mss-proof

Opened
: 2026-11-19

Needs
: build

Proof
: one boot image (UFS-off gate and AVB pass, rebuild identical, programmer review) of the mainline test kernel with remoteproc_mss and the msm8998 dts nodes enabled as walleye-modem-way says, a ramdisk holding mba.mbn, modem.mdt and b00-b27 (and qdsp6m.qdb) from ~/lab-material/walleye/modem-2026-11-19 (never git), rmtfs started on read-only copies of modemst1, modemst2, fsg and fsc; the build writes nothing to the phone's storage; sha256 line; a host test that the image holds no UFS-on node

Rank
: 21


<a id="walleye-modem-mss-proof"></a>
### Modem: boot remoteproc_mss with factory-image blobs, read-only; rmtfs, pd-mapper, tqftpserv, qrtr

Status
: done

Note
: proven by tests/health/base/modem-up.sh on the 2026-11-27 modem try (remoteproc 4080000.remoteproc running, qrtr node 0 lists services 2 and 21, 21 of 21 passed; its selftest passes on the kept read). Not known yet: pd-mapper, tqftpserv, SIM, calls - a new item when wanted.

Blocked by
: walleye-modem-up-check

About
: modem-calls

Opened
: 2026-11-19

Needs
: phone

Proof
: dmesg shows the MSS ready and qrtr-lookup lists services (a modem check in the suite passes)

Rank
: 20


<a id="walleye-try-display"></a>
### Try the display image once from slot b: boot-display.img, read the DRM connector, show a test pattern a person sees

Status
: done

Note
: DONE 2026-11-19 with the author's look (research walleye-display-stripes-look-result): the glass lights on mainline, fbcon text visible, the stripes (red, blue, green named) flashed briefly and did not hold. Not the whole proof (a held picture): walleye-display-stripes-brief carries what is left.

About
: walleye-first-fastboot-boot

Opened
: 2026-11-19

Needs
: phone

Proof
: walleye-display-pattern (to write: connector connected in /sys/class/drm, then a pattern written to /dev/fb0 or the DRM test pattern; a person says seen)

Rank
: 1

Witness
: person

Go until
: 2026-11-19T19:29:42+01:00


<a id="walleye-display-stripes-brief"></a>
### Why the stripes showed only briefly: the author saw the console output and red, blue and green flash, not four held stripes (fbcon repainting over fb0, the drawer's pan, or a commit that the next console write undid)

Status
: done

Note
: Answered by research walleye-display-stripes-brief-fbcon-repaints-the-stripes; carried by walleye-stripes-kd-graphics (build) then walleye-display-stripes-try-held (phone, witnessed).

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19

Needs
: research

Proof
: a research row from the display procedure's log and the keeper's record, the drawer's source and the kernel's fbcon behaviour: which of fbcon repainting, a missing fbcon unbind (vtcon), or the drawer's pan/commit explains 'brief'; the smallest change that holds the stripes (unbind the console around the drawer, or draw through the DRM master), and the procedure step that carries it

Rank
: 3


<a id="walleye-attend-pmic-unattended-run-4"></a>
### Repeat the PMIC program's unattended run with the way back and the A/B Image type in, from Android with no hand step

Status
: done

Note
: proven by run 4 (2026-11-19, from Android, stdin /dev/null): checks 1-3, fastboot, image A booted with banner, shell answers, S2 type 7; stopped at ask 8 'nobody answered'; way back left phone on Android slot b with no hand step (idle-android passes). Needed the build/images link to ~/Projects/walleye-build itself (not its images/ dir). A-to-B fallback not exercised. Next: walleye-try-pmic-wdt-v1 is one command for the author.

About
: walleye-attend-program-pmic

Opened
: 2026-11-19

Needs
: phone

Proof
: pmic-try.rs run from the lab folder with stdin from /dev/null starting on Android: it takes the phone to fastboot itself, boots image A, passes checks to the first ask, stops with 'nobody answered' and the parent's way back leaves the phone on Android (idle-android passes) with no hand step; the program's log recorded; the A-to-B fallback is not exercised

Rank
: 3


<a id="walleye-ufs-match-prints"></a>
### The matched image prints what the gaps left as questions, read-only, beside the version read

Status
: done

Note
: Built 2026-11-19: kernel topic/ufs-match-android 3644090c7 (local, ~/Projects/walleye-build/wt-k-ufsm); image ~/Projects/walleye-build/NOT-TO-BOOT-ufs-on-images-ufs-match2/NOT-TO-BOOT-ufs-on-ufs-match.img sha256 461077869fb275ab8803b8bb771050d4f19724ccfd62e197dc1f3fe3a6297df5, rebuild identical, all build checks and the selftest pass, gate refuses it. Prints at ufs_qcom_init after the 0xE4 read (same clocks-on point, host untouched): UFS_HOST_LEFT HCS/HCE (0x30/0x34); and UFS_PHY_LINECFG_DISABLE (PCS+0x130) after PCS ready: the value after our init, which never writes it (not a bootloader leftover). Nothing written. Programmer review: no defect; PHY read cannot fault (page mapped, clocks on, block just polled). Still NOT TO BOOT; no try.

About
: walleye-ufs-match-android-z

Opened
: 2026-11-19

Needs
: build

Proof
: the matched image rebuilt (gate: the matched image is the one UFS-on image; it stays NOT-TO-BOOT; the check that it still matches its tests), whose probe prints, with the UFS_HW_VERSION read at 0xE4 and before the host reset: the host registers 0x30 and 0x34 (what abl left running: research walleye-ufs-gap-abl-handover-read) and, after PHY init, PHY+0x130 (RX LineCfg, research walleye-ufs-gap-link-startup-read); nothing is written; programmer review of the patch and of the register list; sha256 line; the tests of the matched image still pass

Rank
: 1


<a id="walleye-ufs-solution-extracted"></a>
### The working solution extracted from Android: one table of Android's UFS path against the matched image after the gaps, ending in the refreshed go note

Status
: done

Note
: Table landed as research walleye-ufs-solution-table (18 steps: 7 equal, 1 carried, 7 harmless, 2 unknown); go note refreshed in place (research walleye-ufs-go-note, image sha 461077869fb2 with the prints). Next: walleye-attend-program-ufs, then the go note goes to the Top Coordinator.

About
: walleye-ufs-match-android-z

Opened
: 2026-11-19

Needs
: research

Proof
: a research row: every step of Android's bring-up of this card against the image, each equal / carried / judged harmless with the source / unknown with the question the try answers; the matched image rebuilt if a gap item changed it; the go note (research walleye-ufs-go-note) refreshed in plain words, ready for the Top Coordinator to bring to the author

Rank
: 2


<a id="walleye-display-stripes-try-held"></a>
### Attended try of the held stripes: L7 from slot b, the author looks, four stripes for 60 s

Status
: dropped

Note
: Say before the try what to expect (four vertical stripes held 60 s) and what to check (do they stay when console text would appear); battery rule first. If the stripes still go, the log's vtcon/consoles lines say what else writes: the next try unbinds fbcon. Dropped 2026-12-23 by the walleye coordinator: what it would look at is gone from the lab (the display-at-boot procedure and image l7, cleanup #2123); not measured: the glass under that image as seen by a person. A later look at the display is walleye-display-seen-by-machine's.

Blocked by
: walleye-stripes-kd-graphics

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19

Needs
: phone

Proof
: the author's word that four stripes (red, green, blue, white) stayed for the 60 s hold, with the drawer's log: exit 0, /proc/consoles and the vtcon lines read, the phone back on Android slot b

Rank
: 4

Witness
: person


<a id="walleye-stripes-kd-graphics"></a>
### Stripe drawer: KD_GRAPHICS on /dev/tty0 while held, KD_TEXT after, console state in its log

Status
: done

Note
: Done 2026-11-19 (walleye-builder): tools/walleye-stripes plan() = ConsoleGraphics, Write, Pan, SetPar, Unblank, Hold, Clear, ConsoleText (no Hold when the draw failed; KD_TEXT always), tests green; main.rs does KDSETMODE on --tty (default /dev/tty0), logs /proc/consoles and vtcon name/bind. Carried by image B2 (build-display-look-image.sh, sha256 b9dbd162...), not by an L7: B2 is B1 plus this drawer. Seen on the glass only at the B2 look.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19

Needs
: build

Proof
: a test in tools/walleye-stripes that fails now: the ioctl sequence the drawer plans is KD_GRAPHICS, write, pan, set_par, unblank, hold, clear, KD_TEXT, and KD_TEXT is in the plan when the draw failed; then an L7 image rebuilt with the same ramdisk, gate and AVB checks, rebuild identical

Rank
: 5


<a id="walleye-attend-program-ufs"></a>
### One command for the UFS try, when the author says go: gate-exempt boot of the matched image, version read, the card read, the way back

Status
: done

Note
: proven by a real run 2026-11-19 without a go: battery, matched-image tests and fastboot step passed, the run stopped at check 5 'no go' (exit 1), phone back on Android (adb up). Log ~/lab-material/walleye/ufs-attended-nogo-run-2026-11-19.log. try-ufs-match note already names sha 461077869fb2...97df5: one command away once the author's go is recorded.

About
: walleye-ufs-match-android-z

Opened
: 2026-11-19

Needs
: phone

Proof
: lpoco-attended run ufs-matched-image-on-the-pixel-2 (no go recorded): battery, matched-image tests and fastboot step pass for real, the run stops at the go step with 'no go', and the phone ends on Android (tests/host/idle-android.sh)

Rank
: 2


<a id="walleye-ufs-card-fw-rev-read"></a>
### Read the UFS card's firmware revision and descriptors on live Android with adb root, read only

Status
: done

Note
: proven by research walleye-ufs-card-revision: SK hynix H28U74301AMR rev D003; risk not known; raw in ~/lab-material, never git. Go note line still to add: research walleye-ufs-go-note is the refresh's.

About
: walleye-ufs-match-android-z

Opened
: 2026-11-19

Needs
: phone

Proof
: a research row naming the card's vendor, model and firmware revision string (sysfs scsi_device vendor, model, rev, and the ufs descriptors the vendor kernel exposes), compared with what is known of the Sony yoshino card (SK hynix, Samsung fw 0200 XZ1 probed without erase): whether this card's revision is one of the risky ones; no write, no reset_controller, no fstrim; files mode 600 in ~/lab-material, never git; the result is added to the go note: a research row walleye-ufs-card-revision and a line in research walleye-ufs-go-note

Rank
: 1


<a id="walleye-person-answer-file"></a>
### A person step's answer must not depend on a message to a blocked keeper: the person backend takes the answer from a file the procedure polls

Status
: dropped

Note
: Dropped 2026-11-19: superseded by lpoco 0.34.1, which has the prompt and answer files; the walleye side is walleye-procedures-on-v0-34.

About
: walleye-attend-program-display

Opened
: 2026-11-19

Needs
: build

Proof
: the display, touch and PMIC procedures run with the library's answer file: a person step reads its answer from a named file (written by whoever relays it) as well as from stdin; a stand-in test writes the file during the wait; the keeper's orders say 'write the answer file' instead of 'feed the FIFO'


<a id="walleye-display-backlight-timeout"></a>
### Why the panel's brightness write fails with -110 ('failed to enable backlight') on B1, and whether the glass is affected

Status
: done

Note
: Answered by research walleye-backlight-write-minus-110-source-read and decision 2026-11-19-backlight-first-write-after-first-frame; next walleye-display-backlight-sysfs-write

About
: walleye-display-at-boot

Opened
: 2026-11-19

Needs
: research

Proof
: a research row from the v7.3 source (panel-samsung-s6e3fa5.c backlight update_status, mipi_dsi_dcs_set_display_brightness, the msm dsi host's command transfer and its completion wait) and the keeper's B1 record: when the brightness write happens (at backlight registration before the panel is powered and out of sleep, or after enable), why the DSI command times out (-110) on B1 and not on the hand-loaded L6, and the smallest change (move the first write after enable, or register the backlight after the panel is on); which procedure step or test reads it

Rank
: 3


<a id="walleye-display-backlight-defer-first-write"></a>
### Driver: defer the first brightness write past the first frame

Status
: dropped

Note
: DROPPED 2026-12-23 by walleye-builder under item walleye-lab-cleanup (whose word: the Top Coordinator's ruling of 2026-12-23 on that item, that items closed by inference are dropped, not done; research walleye-lab-inventory, group display-finished). The -110 it was to cure came from images before the MDSS reset (research walleye-display-reset-image-b-r5-tried-signs-vanish: DSI -110 0). Not measured: no backlight write was read on a proven root and no open item asks for one (walleye-display-backlight-sysfs-write, left open, asks for image B1's). | Only if the sysfs write works (cause A).

Blocked by
: walleye-display-backlight-sysfs-write

About
: walleye-display-at-boot

Opened
: 2026-11-19

Needs
: build

Proof
: B1 boots with no 'failed to enable backlight'; rebuilt image passes the UFS-off gate

Rank
: 4


<a id="walleye-ci-check-device-toml"></a>
### Copy device-template's CI job that checks device.toml with the newest lpoco-lab release, so a device.toml the lab's tools cannot read cannot land

Status
: done

Note
: DONE 2026-11-19 (walleye-builder): bin/check-device-toml.sh, tests/ci/check-device-toml.sh and the device-toml job copied from device-template PR 36 as they are. Seen: the stand-in test passes 6 cases; the real check passes main's device.toml against lpoco-lab-v0.37.1 and fails a copy with an unknown key naming the key; the existing jobs are untouched.

About
: walleye-attend-program-touch

Opened
: 2026-11-19

Needs
: build

Proof
: bin/check-device-toml.sh, tests/ci/check-device-toml.sh and the device-toml job of .github/workflows/check.yml are copied from device-template PR 36 (GH_TOKEN: github.token; the release download is sha256-checked, no secret); the job passes on main's device.toml and fails on a copy with an unknown key (a test in tests/ci); the walleye jobs that already exist are untouched

Rank
: 6


<a id="walleye-ufs-why-gear1"></a>
### Why the link idles at HS gear 1 and the change to HS-G3 is not seen: clock scaling at idle, the power-mode change not made, or the PHY table

Status
: done

Note
: Answered by research walleye-ufs-why-gear1-ranked: power-mode change was made (HS rate B); idle clock scale-down to G1 most likely; try 2 readings listed

About
: walleye-ufs-match-android-z

Opened
: 2026-11-19

Needs
: research

Proof
: a research row from the try's dmesg and link files and the v7.3 source (ufshcd_config_pwr_mode and ufshcd_init_pwr_info, ufs_qcom_pwr_change_notify and its gear capabilities for this host version, the devicetree limits for the gear and lanes of the msm8998 ufshc node, ufshcd clock scaling and devfreq at idle, the PHY table 3.1.0 against the vendor's): the hypotheses ranked, which one the files already exclude, and the READ-ONLY readings a second try would add to tell them apart (clkscale_enable and the devfreq state, power_info after a bounded read load of the first sectors, the power-mode lines of dmesg)

Rank
: 1


<a id="walleye-ufs-link-check-works-slow"></a>
### The UFS procedure reads the link, it does not fail on a gear below HS-G3: 'works, slow' is a result

Status
: done

Note
: Done 2026-11-19 (walleye-builder): the check is the reading step the_link_is_read in tools/walleye-tries/src/ufs.rs: records gear, lanes, rate, mode, link_state, dev_pm to link.txt; 'works at full speed' (HS-G3, 2 lanes), 'works, slow' (link up, ACTIVE or HIBERN8, lower gear), fails only when the link is down (OFF, BROKEN, nothing read). Tests: unit test on the real try-1 files (HS_GEAR1, 2 lanes, HIBERN8) reads 'slow'; stand-in tests for gear 1, gear 3, link down; 119 pass; lpoco-attended check passes. A slow link polls the full device_wait before it says so. Programmer review: BROKEN read as up, fixed.

About
: walleye-ufs-match-android-z

Opened
: 2026-11-19

Needs
: build

Proof
: procedures/ufs-matched-image-on-the-pixel-2.rs: the check 'the link is HS-G3 on two lanes' becomes a reading step that records gear, lanes, rate, mode, link_state and dev_pm and says 'works at full speed' (HS-G3, 2 lanes) or 'works, slow' (a lower gear, link up, LUNs read) or fails only when the link is down or a LUN is unreadable; stand-in tests for gear 1, gear 3 and link down; dry-run, lpoco-attended check pass; the real files of try 1 (link.txt) read through it as 'works, slow'

Rank
: 2


<a id="walleye-display-look-l7"></a>
### The author's look as one command on the known-good load order: L7 = L6 with the held-stripes drawer, display-stripes-on-the-pixel-2.rs on lpoco-attended 0.35 with the answer file and a way back

Status
: done

Note
: DONE 2026-11-19: the procedure ran for real (keeper PR 593): dry-run 18/18, real run 18/18, 13 modules, DSI-1 connected 1080x1920, stripes drawn in KD_GRAPHICS, the way back ran, idle-android passes; BOTH looks were answered by the author through the answer file (research walleye-display-l7-looks-seen). The unanswered-ask path of the way back is not proven by that run: item walleye-display-look-l7-unanswered-run.

Waits
: none

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19

Needs
: phone

Proof
: the keeper's unattended run for real of procedures/display-stripes-on-the-pixel-2.rs on image L7 (build/images/images-display-l7/boot-l7.img, sha256 643d1f83c6ae... in device.toml [images.l7]), started with --answer-limit 120 and nobody answering: it stops at look 1 with 'nobody answered within 120 s', the way back (reboot -f over the shell, not the init's deadman) leaves the phone on Android, and the log shows the prompt and answer files beside ~/.cache/lpoco-attended/google-walleye/answer; the exit code and the end state (tests/host/idle-android.sh) recorded

Rank
: 1


<a id="walleye-procedures-on-v0-34"></a>
### Pin the walleye procedures to lpoco-attended 0.34 (prompt and answer files, run --from, skip-when-in-state) and give the attended keeper orders their new form

Status
: done

Note
: Closed 2026-11-26 (walleye-builder), read back from main f5702da: every procedure and tools/walleye-tries are pinned to lpoco-attended v0.46.4 (newer than 0.34.x; bin/attended runs the locked CLI), 'bin/attended check --host' passes for all 27 procedures, tests/attended is gone (moved to procedures/). AGENTS.md has no short-poll rule. The keeper orders the item named (walleye-try-pmic-wdt-v1, walleye-try-ufs-match) are done runs, and the display held try is superseded by the display procedures, so no order needs the new form; the next order is written in it by the coordinator that queues it (device dir and 'prompt waiting'). Run --from restarts a stopped run (lpoco-attended's own help).

About
: walleye-attend-program-display

Opened
: 2026-11-19

Needs
: build

Proof
: procedures/ and tests/attended (display, touch, PMIC, UFS) depend on lpoco-attended tag v0.34.1 or the newest 0.34.x (cargo git dependency on linux-phone-oco/lab-tools; check the tag in lab-tools), lpoco-attended check and --dry-run pass for each, the stand-in tests pass; each person step shows its prompt in ~/.cache/lpoco-attended/<device>/prompt and takes its answer from .../answer (the Top Coordinator writes it), so no program or keeper needs a relay; steps that are already in their state use skip-when-in-state where it fits (the phone already in fastboot, the image already checked); the attended items' orders (walleye-try-pmic-wdt-v1, the display held try, walleye-try-ufs-match) say: the keeper tells the Top Coordinator the device dir and the line 'prompt waiting' and polls nothing else; the short-poll rule of AGENTS.md is dropped once the procedures are moved; 'run --from' is noted for restarting after a stop

Rank
: 6


<a id="walleye-display-b2-dsi-clock-warning"></a>
### Why B2 (display at boot) warns 'pclk0_clk_src: rcg didn't update its configuration', times out every DSI command (-110) and floods SMMU translation faults, when hand-loaded L5 and L6 do not

Status
: done

Note
: Answered: research row and decision 2026-11-19-walleye-display-early-load-splash-handover; steps walleye-display-delay-bisect, -splash-region-dts, -handover-driver, -dts-any-order.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19

Needs
: research

Proof
: a research row comparing the dmesg of B2 (~/lab-material/walleye/display-boot-20261119-214918) with the L6 try's (display-stripes-*, late-probe-l5-*): the order and the seconds of every module load, when the DSI PHY PLL is enabled and locked, why dsi_link_clk_set_rate_6g runs inside the panel's probe via mipi_dsi_attach (dsi_mgr_bridge_pre_enable in a deferred probe), whether the pixel clock parent (the PHY PLL) is running at that moment, the SMMU faults (the display scan-out of the bootloader's splash at iova 0x9d6f.. while msm attaches its own domain), the effect of the init loading everything at 2.2 s (before the clock late init) against the hand load; ranked hypotheses and the cheapest experiment images (for example the init waiting N seconds, or loading msm, the phy and the panel in L6's order with pauses); which readings tell them apart; AND the mainline-proper answer: which dependency the board dts lacks so that the display works only in a hand-picked load order: check each of iommus on mdss and the dpu (and the iommu.passthrough that hides it), the mmcc and gcc clocks and their parents for the pixel and byte clocks (assigned-clocks, assigned-clock-parents, the DSI PHY PLL as the pclk0 parent), the regulator supplies of the dsi, the phy and the panel, the panel's reset and enable, and the bootloader splash handover (a reserved-memory region for the splash and a simple-framebuffer node, or the msm driver taking over, and the SMMU stream left running); compared with how the other msm8998 boards upstream describe the display (OnePlus 5 cheeseburger and dumpling, Xperia XZ1 yoshino, the Pixel 2 XL taimen work in porthole) and with the mainline msm8998.dtsi; the result is the list of dts changes that make the display come up by deferred probe in ANY order with modules autoloaded

Rank
: 1


<a id="walleye-display-look-l7-unanswered-run"></a>
### Prove the display look's way back when nobody answers: run the L7 procedure for real with --answer-limit 120 and write no answer

Status
: done

Note
: proven by research walleye-display-l7-unanswered-run-way-back-ok: stopped at look 1 with nobody answered, phone back on Android slot b by the watcher's own way back ~24 s after the stop, no deadman; idle Android up

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19

Needs
: phone

Proof
: lpoco-attended run display-stripes-on-the-pixel-2 --answer-limit 120 with NO answer written to ~/.cache/lpoco-attended/google-walleye/answer: it stops at look 1 with 'nobody answered' and leaves the phone on Android by its OWN way back (not the 600 s deadman) within the answer limit plus a few seconds; idle-android passes; the log recorded

Rank
: 2


<a id="walleye-display-delay-bisect-build"></a>
### Build the delay bisect: five images (or one image and a baked delay) that load msm at 5, 15, 25, 35 and 50 s of uptime, and ONE procedure that runs the five RAM boots in a row and reads the three signs of each

Status
: done

Note
: Built 2026-11-19 (walleye-builder): images B-d5,15,25,35,50 in ~/Projects/walleye-build/images-display-delay (SHA256SUMS-display-delay, sha256 in device.toml): UFS-off gate, AVB, rebuild identical, B2 control byte for byte; procedures/display-delay-bisect-on-the-pixel-2.rs (dry-run, check --host, 15 stand-in tests, clippy, fmt). Real run is walleye-display-delay-bisect (keeper). Not measured: the mmcc RCG and autorefresh read-only registers (backlog note part a), not part of this build.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19

Needs
: build

Proof
: images B-d5, B-d15, B-d25, B-d35, B-d50 (UFS-off gate, AVB, rebuild identical, review): B2's ramdisk whose init-display waits a delay baked into the image (a file /display-delay, a number of seconds of uptime) before it loads the display modules, so the load time does not depend on the shell (the gadget only comes up at about 18 s); procedures/display-delay-bisect-on-the-pixel-2.rs on lpoco-attended 0.35 or newer (keys read at the top of main, [images.*] in device.toml): for each image the phone to fastboot, boot once, wait for the gadget, read dmesg and score the three signs (SMMU translation faults, pclk0 rcg warnings, DSI -110), the way back after any stop; it has NO person step; dry-run, lpoco-attended check --host, stand-in tests, clippy, fmt, review; the result table (delay, faults, warnings, -110) is written to a file and the log; a keeper's unattended run for real is the bar

Rank
: 1


<a id="walleye-display-delay-bisect"></a>
### Load msm at 5, 15, 25, 35 and 50 s after boot and read the three signs (SMMU faults, pclk0 rcg warning, DSI -110) per load

Status
: done

Note
: proven by procedures/display-delay-bisect-on-the-pixel-2.rs, all 39 steps, 2026-11-19: signs stop between 15 s and 25 s (research walleye-display-delay-bisect-flips-at-25s)

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19

Needs
: phone

Proof
: display-boot-clean

Rank
: 1


<a id="walleye-tries-text-file-busy-flake"></a>
### Fix the flaky 'Text file busy' in tools/walleye-tries host.rs's fake-fastboot test

Status
: done

Note
: Done 2026-11-20: 50 of 50 full-suite runs of walleye-tries under 12 busy loops pass (before: sysrq 2/12, host fastboot 2/6, reboot 1/50 failed). Decision 2026-11-20-walleye-tries-fixtures-wait-on-the-phone-not-the-clock.

About
: walleye-attend-program-touch

Opened
: 2026-11-19

Needs
: build

Proof
: the fake-fastboot test of host.rs passes 50 runs in a row (cargo test in a loop) with the CI job's parallelism: the fake script is written, closed and made executable before it is run, with a name unique per test; no shared file between tests; also pmic::the_way_back::when_reboot_f_does_nothing_the_sysrq_trigger_is_sent passes 50 runs in a row with the CI job's parallelism

Rank
: 1


<a id="walleye-display-flip-15-25"></a>
### What happens between 15 s and 25 s that ends the SMMU faults: read the five delay-bisect boots against the bootloader's display timeline

Status
: done

Note
: Read from the logs: no kernel event between 15 and 25 s; faults are splash scanout (0x9d6xxxxx) at dpu_kms_hw_init; decision 2026-11-19-walleye-display-flip-dts-not-timing; next walleye-display-splash-region-dts

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19

Needs
: research

Proof
: a research row from the five boots' dmesg (~/lab-material/walleye/display-delay-DAY): per boot the timeline of the three signs against the kernel's own events (deferred-probe timeout, regulator and clk late init, genpd), what the bootloader's display does and when (fastboot's screen and backlight timeout, the command-mode panel's refresh), why the pixel clock rcg warning and the DSI -110 are gone at 15 s while the SMMU faults (10 at 5 s and at 15 s) last until 25 s; whether reserving the splash region with simple-framebuffer in the dts (item walleye-display-splash-region-dts) removes the faults at any delay, or the load must wait for an event (and which); the cheapest narrowing experiment (images at 17, 19, 21, 23 s) if the answer is not in the logs

Rank
: 1


<a id="walleye-display-splash-region-dts"></a>
### Reserve the bootloader splash (memory@9d400000, no-map) in the walleye dts and add a simple-framebuffer with the mmcc clocks and MDSS_GDSC, the OnePlus way

Status
: done

Note
: Done 2026-11-20 (walleye-builder): dt/msm8998-google-walleye-display-splash.dts, build/build-display-splash-image.sh, tests/host/dtb-display-splash.sh (fails on B-d5's dtb, passes on B-s5's), image B-s5 built twice identical. The try is walleye-display-splash-try.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19

Needs
: build

Proof
: display-boot-clean

Rank
: 2


<a id="walleye-verified-boot-own-key"></a>
### Much later, optional: verified boot with our own key, so the unlocked-bootloader warning goes away (the GrapheneOS way): avb_custom_key, images signed with avbtool, the bootloader relocked

Status
: open

Note
: 2026-12-23 (steward's queue triage, s-w-qt): decided as design, with one word of direction at its end. The research and the proposed decision (the item's proof) are design: nothing written to the phone, nothing of the author needed, done when it comes due after bring-up (rank 999 stays). Relocking the bootloader is his word on direction - he asked for it, and it ends the fastboot-boot tries and risks the phone - asked only with the research's proposed decision in hand, never during bring-up. | The author's question, relayed by the Top Coordinator 2026-11-19: "can much later on we do the signing or something like grapheneos does so that that warning doesnt shows up ?" Answer for now: yes in principle, much later. It needs his go, only once Linux runs installed from storage, and never during bring-up: relocking ends the fastboot-boot tries this lane runs on and risks a brick if OEM unlocking is not reachable. Look around at GrapheneOS's install guide when it comes due. Ranked last (999) on purpose; nothing is started.

Waits
: the author's word on direction for the relock only, asked with the research's proposed decision; the research itself waits on nothing of his, only on bring-up being over

About
: walleye-install-stage-decision

Opened
: 2026-11-19

Needs
: research

Proof
: a research row and a proposed decision (nothing is written to the phone): what GrapheneOS's install guide does on the Pixel 2 (the avb_custom_key partition, signing the images with avbtool, relocking with fastboot flashing lock, the yellow notice instead of the orange one), what ours would need (our own key, a signed boot image, vbmeta), the way back and the brick risks (relocking ends fastboot boot tries; 'OEM unlocking' must stay reachable in Android before relocking or a failed boot cannot be recovered), and what the author must say yes to

Rank
: 999


<a id="walleye-attend-pmic-unattended-run-5"></a>
### Repeat the PMIC procedure's unattended run from procedures/ with the answer limit, nobody answering

Status
: done

Note
: proven by keeper run 2026-11-20: lpoco-attended 0.35.1 procedures/pmic-watchdog-v1-on-the-pixel-2 --answer-limit 120, nobody answering: gates 1-3 ok, image A booted with banner, shell, S2 type 7, stopped at ask 8 'nobody answered within 120 s', phone on Android (adb device) afterwards with no hand step; nothing armed, no bite. Log ~/.cache/agent-build/17fd6c/pmic-run5.log

About
: walleye-attend-program-pmic

Opened
: 2026-11-19

Needs
: phone

Proof
: lpoco-attended run pmic-watchdog-v1-on-the-pixel-2 --answer-limit 120 from Android, nobody answering: it passes the gates, boots image A, reads the S2 type, stops at the first ask with 'nobody answered' and the watcher's own way back leaves the phone on Android (idle-android passes) with no hand step; the log recorded; nothing armed, no bite; the answer file path is shown (~/.cache/lpoco-attended/google-walleye/answer)

Rank
: 1


<a id="walleye-try-pmic-wdt-v1"></a>
### Try the PMIC watchdog v1 once from slot b: the bite restarts the phone, and a clean reboot after arming leaves S2 off

Status
: done

Note
: RUN 2026-11-20 00:15-00:30 (walleye-keeper, lpoco-attended run pmic-watchdog-v1-on-the-pixel-2 --answer-limit 300, all 26 steps passed, image A next-based; first attempt without --answer-limit stopped at ask 8 'nobody answered', stdin closed). REBOOT TEST PASS: armed type 0x07 (s2 before=no, after=yes), clean reboot, Android back by itself and up 180 s (uptime 46->219 s), S2 reads OFF after it. BITE PASS as a reset: the shell went quiet 20 s after arming (unpetted), the phone reset by itself. CORRECTION to the run's own text 'Android is back by itself at 112 s': it did NOT come back to Android by itself. The author's words: 'it did restart into charging, it showed charging icon, now the screen is black', then 'i pressed powerbutton, it boots android now'. So the reset landed in the bootloader's off-mode charger screen (USB in), Android started only after his short power press; the run's check 20/22 read the later Android, the reset itself happened. Android after: boot reason [reboot] / sys.boot.reason bootloader, slot b, up 60 s with no loop; PON registers and CARDRESET bootstatus not read. Follow-up: walleye-wdt-reset-boots-charger-mode. Log ~/lab-material/walleye/pmic-wdt-v1-run-*.log. Next: result to the upstreams coordinator.

About
: walleye-pmic-wdt-proof

Opened
: 2026-11-19

Needs
: phone

Proof
: pmic-wdt-bites,pmic-wdt-restarts,pmic-wdt-stops-on-reboot: after the bite the phone is back by itself on the same slot, uptime reset, bootstatus CARDRESET; after arming and a clean reboot Android stays up with no loop and S2 off, seen by several witnesses

Rank
: 1

Witness
: person

Go until
: 2026-11-20T00:54:53+01:00


<a id="walleye-wdt-reset-boots-charger-mode"></a>
### A PMIC-watchdog bite with USB in boots the bootloader's charger screen, not Android: why, and should PON or the reset type make it warm-boot

Status
: done

Note
: Answered by research walleye-wdt-reset-boots-charger-mode-how-it-stands; the experiment is item walleye-wdt-bite-pon-reasons-read (needs phone).

About
: walleye-pmic-wdt-v1-image

Opened
: 2026-11-19

Needs
: research

Proof
: a research row: the PON reason registers after the bite (what the bootloader reads: WARM_RESET, hard reset, the S2 reset type 7 against the warm-reset types), the reason Android reported ([reboot] / sys.boot.reason bootloader) and why it differs from the author's charger screen; the bootloader's rule for the off-mode charger boot (USB present and a power reason that is not a key press); what a vendor-kernel watchdog bite does on this phone (the stock reset type) against the mainline driver's type 7; the options (another S2 type, a PON bit set before the bite, a boot-reason handover); and the cheapest read-only experiment (the same bite with the cable out, then in, the PON registers read before and after)

Rank
: 3


<a id="walleye-display-delay-procedure-image-name"></a>
### The delay bisect procedure takes the image's name (b-s5), not only b-dN

Status
: done

Note
: Done 2026-11-20 (walleye-builder): [procedures.display-delay-bisect-on-the-pixel-2] image_prefix (default b-d) names the images PREFIX+delay; the keeper runs the splash image with delays = "5" and image_prefix = "b-s" (set both, run, put them back), no new program. Proof: tools/walleye-tries stand-in test an_image_prefix_names_the_splash_image_at_five_seconds (seen failing first), 137 tests, clippy, fmt, lpoco-attended check --host ok.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-19

Needs
: build

Proof
: the stand-in tests of tools/walleye-tries pass for delays 5 with images b-s5 as well as b-dN; check --host passes

Rank
: 2


<a id="walleye-wdt-bite-cable-out"></a>
### Optional: the PMIC bite once more with the USB cable OUT, to see a plain restart; the author's call

Status
: dropped

Note
: Closed without doing, 2026-11-20 (coordinator): folded into walleye-wdt-bite-pon-reasons-read, whose four bites include this one (0x07, cable out). Nobody decided it away: the author's call on it is now the call on that item. Its result goes to the upstreams coordinator (local_ab8f8562) for the v1 cover letter. Was: From the upstreams coordinator (2026-11-20): a bite with the cable out would show a plain restart, and the v1 SEND-NOTES list 'restart with no charger attached' and bootstatus as unproven. Optional, the author's call. A warm-reset type 0x01 that boots Android with USB in would be its own later patch, not a v1 change: the driver sets hard reset on every PMIC it supports, so a change needs a reason that holds for all of them or a device-tree property. When it runs, its result goes to the upstreams coordinator (local_ab8f8562), who puts it in the v1 cover letter.

About
: walleye-pmic-wdt-v1-image

Opened
: 2026-11-19

Needs
: phone

Proof
: a bite of image A with no cable attached restarts the phone and Android starts by itself (the author sees the lock or home screen, or the phone's own boot animation); nothing else is needed; the result and his words go into the research row walleye-pmic-wdt-v1-try-result's follow-up (item walleye-wdt-reset-boots-charger-mode)

Rank
: 40

Witness
: person


<a id="walleye-upstream-board-dts-next"></a>
### The board dts series grows: touch, haptics, display and the PMIC watchdog nodes without the lab hacks, one clean boot of the exact dtb, then the bindings first

Status
: open

Note
: From the readiness note (docs research/upstream-forks/2026-11-19/upstream-readiness.md rows 7 to 9 and class c): the board dts is close (reviewed; open: author and SoB, carve-out and ramoops provenance, one boot of this exact dtb); the APSS watchdog and the charger are separate SoC patches. HOME (2026-11-20, upstreams coordinator, docs decision 2026-11-20-outgoing-items-live-in-upstream, docs #726): the series is made in docs under upstream/linux-arm-msm/walleye-board-dts/ (docs item walleye-board-dts), where the v0 two patches were copied unchanged; our research folder research/walleye-first-fastboot-boot/2026-11-19-upstream-dts/ stays as the v0 record and points there. COVER LETTER: the v0 letter says 'this exact file has not booted yet'; the try walleye-upstream-dts-tried-boots (boot-upstream-dts.img, 2026-11-19) booted the board dts to a gadget shell on v7.3, so the next letter says so: verify first that the dtb in that image is the series' dts file (compare the built dtb or rebuild from the series), then say it with the try's faults (psci PC mode -3, serial probe -2 from the overlay stub, spmi 'no reg property') as they are. Nothing is sent without the author's go.

Waits
: the upstreams lane makes the series in docs (decision 2026-11-20-outgoing-items-live-in-upstream); walleye's part is the one boot of the exact series, queued when it hands over an image

About
: walleye-display-s6e3fa5

Opened
: 2026-11-20

Needs
: build

Proof
: the two-patch board dts series (research walleye-upstream-dts-series) rebuilt with the nodes the lab has since proved: touchscreen (Synaptics S3708AR, rmi4, i2c, z21 try: 3593 events), haptics (drv2624, bound at 0-005a), the display chain (panel node, dsi, mdss) and the PMIC watchdog, each node its own patch; the overlay stubs, the deleted nodes and the iommu cmdline stay out; dtbs_check and dt-check-style in the container, checkpatch, W=1; one boot of the exact dtb; the dt-bindings: arm: qcom patch for google,walleye first; NOTHING is sent without the author's go

Rank
: 11


<a id="walleye-upstream-panel-series"></a>
### Upstream series for the Pixel 2's panel: dt-bindings for samsung,s6e3fa5 and the panel driver, as two patches, with a clean boot of the exact series

Status
: open

Note
: Mainline v7.3 has panel-samsung-s6e3fa7 and others but no s6e3fa5. The docs upstream-readiness note (2026-11-19) listed the panel as local only, 'WIP, never built'; it now builds, binds and lights the glass (display try 2026-11-19). The driver's on/off command sequence is the phone's own dtbo's. HOME (2026-11-20, upstreams coordinator, docs decision 2026-11-20-outgoing-items-live-in-upstream, docs #726): the series is made in docs under upstream/dri-devel/walleye-panel-s6e3fa5/, not in this repository; the cover letter says what really booted (the panel lit on mainline with the L7 load order, not yet from the board dts at boot: item walleye-display-dts-any-order). Nothing is sent without the author's go.

Waits
: the upstreams lane makes the series in docs (decision 2026-11-20-outgoing-items-live-in-upstream); walleye's part is the one boot of the exact series, queued when it hands over an image

About
: walleye-display-s6e3fa5

Opened
: 2026-11-20

Needs
: build

Proof
: two patches on v7.3 (binding, driver panel-samsung-s6e3fa5.c) with the driver's authorship and sign-offs as they are, checkpatch --strict clean but for the author's sign-off, W=1 build clean, dt_binding_check run in the container of docs research/upstream-forks/2026-11-19/dt-checks-in-a-container.md, and one boot of the exact series (procedures/display-smmu-on-on-the-pixel-2.rs on an image rebuilt from the series, named by WALLEYE_BOOT_IMAGE, DSI-1 connected, and the glass read lit: how a machine reads it is not known yet); the cover letter says how it was made; target: dri-devel (panel maintainers) and devicetree; NOTHING is sent without the author's go

Rank
: 10


<a id="walleye-wdt-bite-pon-reasons-read"></a>
### Read the PON registers after a bite, cable in and cable out, with S2 type 0x07 then 0x01

Status
: open

Note
: 2026-12-23 (steward's queue triage, s-w-qt): WAITING on the author's hands, and before that on walleye-wdt-pon-bites-procedure (parked, three review blockers). The lease and the fall-back cannot bring a phone back from a bite: the v1 try's bite came up in off-mode charging and Android started only after his power press (research walleye-pmic-wdt-v1-try-result); a 0x01 bite may power it off (z9); the cable-out bites need the cable out. The screen view with the cable in is no longer his: research walleye-display-seen-by-machine, or the PON registers and adb's boot reason, answer it. Not moot: the upstreams lane wants the cable-out 0x07 result for the v1 cover letter. | From research walleye-wdt-reset-boots-charger-mode-how-it-stands. Includes the optional item walleye-wdt-bite-cable-out (its 0x07 cable-out bite is one of the four; close that one when this is done). Keeper: four bites, one at a time, battery rule first: 0x07 cable in (reproduce: charger screen), 0x07 cable out, 0x01 cable in, 0x01 cable out; read the PON registers in the next boot's first line before anything resets them; the author is needed only for the cable-in view of the screen (the PON registers and adb's boot reason answer the rest). 0x01 may power the phone off as z9 did: then it needs its power press; never leave it parked. 2026-11-20 (coordinator): not yet one command away: the four bites are not scripted, image B (S2 type 0x01) does not exist and how the PON registers are read after a bite on this phone is not settled. Item walleye-wdt-pon-bites-procedure builds the one command first; this item (rank 3 again when it lands) runs it. The author is called only after a keeper's unattended run proved every part that needs nobody. The result of the cable-out 0x07 bite goes to the upstreams coordinator (local_ab8f8562) for the v1 cover letter. UPSTREAMS (2026-11-20): v1 keeps 0x07; the result is re-checked against v1 by the upstreams coordinator (local_ab8f8562). The result row says in one line, even unexplained, that z9 (before patch 1) powered the phone OFF while the firmware type read 0x1.

Waits
: the author's hands: a power press after each bite that ends in off-mode charging or power-off, and the USB cable pulled and put back for the two cable-out bites

Blocked by
: walleye-wdt-pon-bites-procedure

About
: walleye-pmic-wdt-v1-image

Opened
: 2026-11-20

Needs
: phone

Proof
: a research row superseding walleye-wdt-reset-boots-charger-mode-how-it-stands with PON_REASON1, PON_ON_REASON, POFF_REASON1 and WARM_RESET_REASON1 read after each bite (pmic-watchdog-v1 procedure plus tests/host/pmic-wdt-pon-regs-banner.sh), and whether Android came up by itself with the cable in for type 0x01

Rank
: 30

Witness
: person


<a id="walleye-display-splash-try"></a>
### Try image B-s5 (splash reserved, simple-framebuffer) at 5 s: do the SMMU faults, the pclk0 rcg warning and the DSI -110 vanish?

Status
: done

Note
: Done 2026-11-20 (walleye-keeper): ran once unattended, 11 steps passed, phone back on Android slot b; all three signs stay (SMMU 10, rcg 4, DSI -110 5), same as B-d5: research walleye-display-splash-try-signs-stay.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-20

Needs
: phone

Proof
: display-boot-clean

Rank
: 1


<a id="walleye-display-backlight-sysfs-write"></a>
### B1: write the backlight through sysfs after boot and read the dsi errors

Status
: open

Note
: B2 keeper run 2026-11-19: sysfs brightness write rc=0 (127) but the panel init itself failed -110 (EXIT_SLEEP_MODE) before it; backlight cmd 0x51 also -110. Glass not looked at (nobody answered). See walleye-display-look-b2. 2026-11-20 (coordinator): back to open, rank 5: the B2 run answered its first half (the write returns 0, the panel init fails -110 first); the second half, the glass, waits on the splash try's result (item walleye-display-splash-try), which may remove the -110 itself. 2026-12-23: its procedure display-at-boot was removed by the cleanup (#2123); the look it waited on goes to walleye-display-seen-by-machine, and the proof is rewritten from that research's decision.

Blocked by
: walleye-display-seen-by-machine

About
: walleye-display-at-boot

Opened
: 2026-11-20

Needs
: phone

Proof
: the keeper's record: the sysfs brightness write's result (ok or -110), dsi_err_worker lines before and after, and the glass read's lit signs after the write (TE rate, DSI errors 0) - the reading proven on run 52 (#2162) in place of a person's look

Rank
: 5


<a id="walleye-display-at-boot"></a>
### The display comes up by itself at boot: the 13 display modules built in or loaded by the init, the kernel log and later a console on the glass, no host script

Status
: open

Note
: B1 unattended half passed (13/13 ok, connected); backlight write -110 seen. The image is [images.b1], still declared (L5's kernel and dtb, init-display as /init). It loads the modules at about 2 s, where research walleye-display-b2-dsi-clock-warning counts SMMU faults and DSI -110 while the boot splash is still live: the reading may need a later image whose init still loads the modules itself. The procedure display-at-boot and the author's look went (walleye-lab-cleanup, #2123; decision 2026-12-23-walleye-glass-read-by-the-panel-s-own-answer): the glass is read by machine, and the proof is rewritten to that read (2026-12-23, walleye-builder). The sign that decides is the known case's (walleye-glass-read-known-case), after which the coordinator may word the proof closer.

Blocked by
: walleye-display-seen-by-machine

About
: walleye-display-s6e3fa5

Opened
: 2026-11-20

Needs
: phone

Proof
: an image whose init loads its own listed display modules boots unattended with no host script, and the glass read (procedures/glass-read-on-the-pixel-2.rs) on it passes lit: every module of the image's list ok, TE about 60 vsync/s, no DSI or underrun error, its blanked counter standing still (the reading proven on its known case, run 52, #2162); /proc/consoles lists tty0

Rank
: 5


<a id="walleye-display-look-b2"></a>
### The author's look at the Pixel's screen as one command: B2 (display at boot plus the held stripes) and display-at-boot-on-the-pixel-2.rs on lpoco-attended 0.34 with the answer file

Status
: dropped

Note
: KEEPER'S UNATTENDED RUN FOR REAL 2026-11-19 (walleye-keeper): procedures/display-at-boot-on-the-pixel-2.rs on lpoco-attended 0.35.1, dry-run 19 steps ok first. Checks 1-3 ok (sha b9dbd162, UFS off, battery), B2 booted from fastboot, gadget up, 13/13 modules ok, card0+DSI-1 connected, 249 display lines kept, backlight sysfs write rc=0 (value 127) yet dmesg still shows 'EXIT_SLEEP_MODE failed -110', 'Failed to initialize panel -110' and the 0x51 backlight cmd dma tx -110 at ~2.8 s; stopped at ask 13 (look 1) with 'nobody answered' as the bar wants. NOT as the bar says: the run does not send the phone back itself when it stops at an ask - the phone stayed on B2's gadget and returned to Android only by the init's 600 s deadman (~10 min), slot b, fastboot reachable afterwards. Needs: the run's way-back on a failed ask (or the author told the phone self-returns in 10 min); the programmer review; then 'ready, one command' to the Top Coordinator. Answer file dir ~/.cache/lpoco-attended/google-walleye/ (created at the first ask; prompt file was not present after the stop). Tooling: worktree needs build/images -> ~/Projects/walleye-build; phone password file ~/.config/devlab/google-walleye/password still missing (lpoco lab phone sh/suite unavailable). 2026-11-19 PARKED behind research walleye-display-b2-dsi-clock-warning: the unattended run (PR 588) shows -110 on every DSI command, SMMU faults and a pixel-clock warning, and the run does not send the phone back on an unanswered ask. Not offered to the author. The near-term look is walleye-display-look-l7. 2026-11-20 (coordinator): PARKED at rank 50. B-s5 at 2 s still shows the faults and the -110 (research walleye-display-splash-try-signs-stay): a look at B2 or B-s5 would show the author a broken or dark glass. The look he is asked for is the one after the handover works. The known-good look is L7 (display-stripes-on-the-pixel-2.rs, done). Dropped 2026-12-23 by the walleye coordinator: what it would look at is gone from the lab (the display-at-boot procedure and image l7, cleanup #2123); not measured: the glass under that image as seen by a person. A later look at the display is walleye-display-seen-by-machine's.

Waits
: parked: the display at boot is not a good look yet (B2 faults, B-s5 faults the same: item walleye-display-handover-how-others); not asked of the author, not for a keeper

About
: walleye-display-s6e3fa5

Opened
: 2026-11-20

Needs
: phone

Proof
: a keeper's unattended 'lpoco-attended run display-at-boot-on-the-pixel-2' for real: passes steps 1-12, stops at look_for 1 with 'nobody answered', the phone back on Android; then the author's two looks answered through the answer file

Rank
: 50


<a id="walleye-display-reset-image"></a>
### Image B-r5: B-d5 plus resets = <&mmcc MDSS_BCR> on mdss, loaded at 5 s; one unattended RAM try

Status
: done

Note
: proven by tests/host/dtb-display-reset.sh (pass on B-r5's dtb) and the delay bisect at 5 s: faults 0, rcg 0, dsi_110 0, 13 of 13 modules ok (research walleye-display-reset-image-b-r5-tried-signs-vanish)

About
: walleye-display-s6e3fa5

Opened
: 2026-11-20

Needs
: phone

Proof
: tests/host/dtb-display-reset.sh passes on the image's dtb (fails on B-d5's; passed, built by build/build-display-reset-image.sh); then the delay-bisect table at 5 s shows smmu_faults, rcg_warnings, dsi_110 all 0 with 13 of 13 modules ok (procedures/display-delay-bisect-on-the-pixel-2.rs, image_prefix=b-r)

Rank
: 2


<a id="walleye-display-handover-how-others"></a>
### Why the reserved splash did not stop the SMMU faults at 6 s, and how other msm platforms hand the bootloader's scan-out over to the msm driver

Status
: done

Note
: Researched 2026-11-20: research walleye-display-handover-how-others-found, decision 2026-11-20-walleye-display-handover-reset-first; steps: items walleye-display-reset-image, walleye-display-scanout-registers; items walleye-display-handover-driver and walleye-display-dts-any-order updated.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-20

Needs
: research

Rank
: 2


<a id="walleye-install-stage-decision"></a>
### How far is Linux installed on the Pixel 2 and booting from its own storage: the install stage, its way back and the exact yeses the author must give

Status
: done

Note
: Answered: research walleye-install-stage-how-it-stands, proposed decision 2026-11-20-walleye-install-in-stages-proposed, steps walleye-install-* rank 3-9, test slot-readback-check.sh. Nothing written to the phone. Distance: rootfs-boots ~8 build h + ~5 keeper h; boots-by-itself +3 keeper h; the author's seven yeses are in the session log 2026-11-20-walleye-research-install-stage.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-20

Needs
: research

Proof
: a research row (look around first, with sources) and a PROPOSED decision (not taken), writing nothing to the phone: (1) how postmarketOS and other Pixel and msm8998 ports install (Pixel 2 walleye and taimen, Pixel 3, OnePlus 5/5T, Fxtec Pro1, Sony Xperia msm8998 devices; pmbootstrap flash, fastboot partitions, the boot image, the dtbo, avb); (2) WHERE THE KERNEL GOES: boot_b (slot a stays Android) and what fastboot flash boot_b needs: the stock dtbo merged by the bootloader, AVB (the vbmeta, the verified-boot rules and our own key item walleye-verified-boot-own-key at rank 999), the slot switch and its rollback counter; (3) WHERE THE ROOTFS GOES: which UFS partition (system_b? userdata? a new partition?) and its size, what is on each (tad q and the boot-chain read-back, item walleye-bootchain-readback), whether Android's own layout can stay for the way back; (4) WHAT READ-WRITE UFS NEEDS beyond the one read-only try: the card's quirks (SK hynix H28U74301AMR D003, item walleye-ufs-hynix-quirks), the purge and erase hazards and the purge guard with the Sony note (items walleye-ufs-hazard-research, walleye-ufs-gap-sony-mechanism), the gear and the OPP table (walleye-ufs-opp-table-image), a write test that cannot touch the bootloader partitions, and the proof the bootloader and the other slot are untouched; (5) THE DISTRO IMAGE: the author postponed 'Debian or Nura' (see the earlier decision rows), so lay out both, with what each costs HERE (build size, init, the initramfs we already have, who builds it, how it boots from the UFS rootfs, firmware and modem and TAS2557 data that must stay out of git); (6) THE WAY BACK from the boot-chain read-back: restore boot_b by fastboot flash from the backup, the verified backup's sha, the power-key and fastboot ways, what could NOT be undone (the bootloader and the other slot, erase, purge) and so which steps need the author's word; (7) THE EXACT THINGS THE AUTHOR MUST SAY YES TO, each as one plain sentence; (8) an honest distance in steps and in days of keeper work from today to 'Linux installed and booting from its own storage' (the docs step rootfs-boots), what is not known yet, and the order, using the steps and parts boards; nothing is written to the phone

Rank
: 1


<a id="walleye-ufs-try-2-one-command"></a>
### UFS try 2 as ONE command: the matched-image procedure with the gear read under load and after 2 s idle, tested everywhere but the phone, so the author's go buys exactly that

Status
: done

Note
: Done as a command: it ran three times for real (PRs 772, 786, 819); see item walleye-ufs-try-2 for the facts.

Waits
: the author's go on walleye-try-ufs-match naming image sha256 461077869fb275ab8803b8bb771050d4f19724ccfd62e197dc1f3fe3a6297df5

About
: walleye-ufs-match-android-z

Opened
: 2026-11-20

Proof
: procedures/ufs-matched-image-on-the-pixel-2.rs: keeper's run of every part that does not touch the UFS-on boot, then the author's go

Rank
: 3


<a id="walleye-display-handover-driver"></a>
### If the dts alone leaves the SMMU faults at 2 s: dpu disables pingpong autorefresh and waits idle before msm attaches its domain; send upstream

Status
: dropped

Note
: DROPPED 2026-12-23 by walleye-builder under item walleye-lab-cleanup (whose word: the Top Coordinator's ruling of 2026-12-23 on that item, that items closed by inference are dropped, not done; research walleye-lab-inventory, group display-finished). Its condition did not happen: the reset alone is clean at 2 s on B-r2 and B-rp2 (research walleye-display-any-order-b-r2-b-rp2-clean; item walleye-display-dts-any-order done). Not measured: no dpu or DSI quiesce was built or tried. | Only when the splash-region try still shows faults. Goes into our linux fork and upstream as an item. 2026-11-20 (coordinator): its premise is now true (B-s5 still faults: research walleye-display-splash-try-signs-stay). 2026-11-20 (research): research walleye-display-handover-how-others-found names the way: first reset the MDSS block at probe (item walleye-display-reset-image, decision 2026-11-20-walleye-display-handover-reset-first); this item builds the dpu/DSI quiesce before msm attaches only if that leaves the signs. No mainline patch does it; the 2019 Andersson/Hugo RFC is nearest. 2026-11-20 (coordinator): B-r5 at 5 s is clean with the reset alone (research walleye-display-reset-image-b-r5-tried-signs-vanish): this driver work is not needed unless the 2 s try says otherwise.

Waits
: only if the 2 s or any-order try of walleye-display-dts-any-order still shows the signs; the reset at 5 s is clean already

About
: walleye-display-s6e3fa5

Opened
: 2026-11-20

Needs
: build

Proof
: display-boot-clean

Rank
: 30


<a id="walleye-display-scanout-registers"></a>
### Read the live scan-out's DPU registers at 5 s and 30 s from the shell (read only), to see what stops near 25 s

Status
: dropped

Note
: dropped by decision 2026-11-26-walleye-display-delay-not-the-variable (walleye coordinator): the delay run on the step groups showed no flip near 25 s, so the question has no ground

Waits
: only if the reset leaves signs at 2 s (item walleye-display-dts-any-order): the reset is the handover, what stops the scan-out near 25 s is a question for later

About
: walleye-display-s6e3fa5

Opened
: 2026-11-20

Needs
: phone

Proof
: a research row with the register table at 5 s and 30 s (CTL, INTF, pingpong autorefresh, DSI status) and the register that changes

Rank
: 30


<a id="walleye-install-rootfs-debian-min"></a>
### Build a minimal Debian arm64 rootfs under 2.5 GiB: ssh, usb-network config, the suite's login, no firmware or modem data

Status
: dropped

Note
: 




















































































































































































































































































































































Closed without doing, 2026-11-20: the author chose plain Alpine, not Debian (his words in decision 2026-11-20-walleye-distro-alpine-minimal); replaced by walleye-install-rootfs-alpine-min. Was: ~3 agent-h. Nura (pmbootstrap, device package) stays the author's later choice. | Orchestration 2026-12-02 (lab-tools #705, osfact 0.27.0): the Debian distribution removes the random ssh host keys at build (made_at_first_boot), so two builds are the same bytes; the first boot of a Debian walleye root must show sshd-keygen making them again - a check to record with that run.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-20

Needs
: build

Proof
: a host check: the ext4 image is under 2.5 GiB sparse, has sshd and the usb gadget network unit, and holds no file from the phone's firmware (list checked); rebuild reproducible

Rank
: 5


<a id="walleye-install-slot-readback"></a>
### Read back boot, dtbo, vbmeta, misc, system, vendor of both slots over adb root as files with sha256 (the way back of the install); read the current slot first

Status
: done

Note
: proven by tests/host/slot-readback-check.sh on two reads, same sha256 (research walleye-install-slot-readback-done-twice-same-bytes)

About
: walleye-display-s6e3fa5

Opened
: 2026-11-20

Needs
: phone

Proof
: tests/host/slot-readback-check.sh DIR DIR2 passes on two reads of the same bytes (fails now: no DIR); fastboot getvar current-slot recorded

Rank
: 3


<a id="walleye-install-ufs-root-image"></a>
### Build the UFS-root kernel and initramfs: root = the unused slot's system partition, read-only with a tmpfs overlay, ext4 nodiscard, purge guard kept; never booted without the author's UFS go

Status
: done

Note
: Built 2026-11-21 by walleye-builder: image sha256 35b60fdaf0764e97e0b6de60cddc9a955a14928ba3577f7f110206387f966474 in ~/Projects/walleye-build/NOT-TO-BOOT-ufs-on-images-ufs-root (never booted); tests/host/ufs-root-init.sh passes; the gate refuses the image by design; rebuild identical. Read: research walleye-ufs-root-image-built. Next: walleye-install-boot-procedure.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-20

Needs
: build

Proof
: a host check that the image passes the UFS-gate with the go marker, the initramfs mounts a loop-made test rootfs read-only in a chroot test, and the rebuild is identical

Rank
: 3


<a id="walleye-install-rootfs-alpine-min"></a>
### Build a minimal Alpine arm64 rootfs, the hardware-test layer, under 2.5 GiB: getty on tty and ttyGS0, sshd over usb-network, the Qualcomm services the steps need, lpoco-health; no UI, no firmware, no phone shell

Status
: done

Note
: v1 built 2026-11-20 by walleye-builder, reviewed: tools/walleye-rootfs --build now; two builds one sha256 89f543ebd4642c135af3ddcba25f37e1372ef505bb351afd598373fb83b45b54; 43 checks ok (research walleye-alpine-rootfs-v1-built, with the review findings still open). Image ~/Projects/walleye-build/images-rootfs/walleye-alpine.ext4. Open: ssh key (walleye-install-rootfs-lab-key); not in v1: pd-mapper, lpoco-health.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-20

Needs
: build

Proof
: a host check, v1 for stage 1 (what the stage needs to log in and run the suite): the ext4 image is under 2.5 GiB sparse, is Alpine (apk database present, Alpine 3.24 aarch64 built rootless with apk.static --usermode --no-scripts and mke2fs -d), has OpenRC with getty on tty0 and ttyGS0, sshd, the usb gadget network unit, the Qualcomm services that Alpine packages (qrtr, rmtfs, tqftpserv: installed, none started without its firmware), and holds NO file from the phone's firmware or modem data and no sxmo, phosh or other UI (the file list is checked against both); rebuild reproducible (same sha256); the package list is written into the research row. NOT in v1 (their own items, below): pd-mapper (in no Alpine repo) and lpoco-health (needs an aarch64 Rust std); v1 says so in its list

Rank
: 2


<a id="walleye-install-current-slot-read"></a>
### Read which slot Android runs from and which is the other: adb getprop ro.boot.slot_suffix now, and fastboot getvar current-slot at the next fastboot visit; the two must agree

Status
: done

Note
: Read 2026-11-20: adb _b and fastboot current-slot b, equal; other slot a. Research walleye-install-current-slot-read-b-both.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-20

Needs
: phone

Proof
: a research row or the keeper's hand-over line with both readings and the verdict: the slot Android runs from, the OTHER slot named (the one stage 1 writes system_<other> of), and the two readings equal; read only, nothing written; the slot-readback directory names are matched to the slots

Rank
: 3


<a id="walleye-install-rootfs-v1-hardening"></a>
### Alpine image v1 hardening: the review's open findings fixed before the image is written to the phone

Status
: done

Note
: Done: image sha256 57cf5fd1425787eaa3399484d449e544057cac862308881069581b232fc89939 declared in device.toml [images.alpine-rootfs]; research walleye-alpine-rootfs-v1-hardened. The write command (walleye-install-write-procedure) takes this sha256.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-20

Needs
: build

Proof
: tools/walleye-rootfs with each of these fixed and checked, the image rebuilt twice with one new sha256 (declared in device.toml), no change to what is in the image beyond them: (1) the apk keys and apk.static pinned by sha256, one fetch used by both builds (supply chain: the build trusts nothing it did not hash); (2) the apk database modes and owners applied (busybox-suid's bbsuid is 4111, not 0111); (3) a dangling-symlink check and an executable check over the image; (4) a scan that nothing is started by conf.d or inittab that is not installed; (5) the four 172.16.43.1 places checked against device.toml; (6) a host-tool preflight; (7) the check logic moved into lib.rs as pure functions with tests; (8) getty on ttyGS0 respawns until the gadget binds (checked from the inittab); and the open question answered in the research row: does the step rootfs-boots (the suite) need lpoco-health ON the phone, or does the lab run it over ssh? Only then the image's sha256 is the one the write command (walleye-install-write-procedure) takes

Rank
: 2


<a id="walleye-install-rootfs-health-binary"></a>
### lpoco-health for the Alpine image: an aarch64 static (musl) build without root and without installing a system Rust target

Status
: done

Note
: Superseded 2026-12-02 by walleye-composed-base-health-in-root: the root gets lpoco-health as the package from our repository (commons part health/suite), not a rootless static build.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-20

Needs
: build

Proof
: an aarch64-unknown-linux-musl static lpoco-health built from the lab-tools release the lab uses, by a rootless way (a private sysroot with the rust-std tarball for that target, downloaded from static.rust-lang.org and checked against the signed channel manifest's sha256, kept outside git and outside the system Rust), added to the Alpine image's file list and checked there (file says aarch64 static, the sha256 recorded); or, if that is not possible rootless, the one root command named for the author's hands (the lab machine's declared way: lab.toml, lpoco host prepare)

Rank
: 40


<a id="walleye-install-rootfs-lab-key"></a>
### Give the Alpine image the lab machine's ssh key: a key pair for root on the phone over usb-network, then rebuild with --authorized-key

Status
: done

Note
: Done 2026-11-21 by walleye-builder: one ed25519 pair ~/lab-material/walleye/walleye-lab-ed25519 (private 600, never printed or in git; .pub in the image). walleye-rootfs gained two checks: root's .ssh 0:0 700 and authorized_keys 0:0 600, and no private key in the image (unit-tested, seen failing first). Two builds, one sha256 57ea715200ee68430d5417ae30334ae774eaef9028621209e10a1778e193de75, image ~/Projects/walleye-build/images-rootfs/walleye-alpine-v2-key.ext4 (+ .sha256), declared in device.toml [images.alpine-rootfs]; the keyed-less v1 57cf5fd1 stays as [images.alpine-rootfs-v1-no-key] until the write. Consoles keep the empty root password. Next: walleye-declare-transport-login once lpoco 0.41+ is installed; the write item takes the new sha256.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-21

Needs
: build

Proof
: one ed25519 key pair made for the lab only (ssh-keygen -t ed25519, no passphrase file left readable by others): the PRIVATE key mode 600 under ~/lab-material/walleye (name it for the phone, e.g. walleye-lab-ed25519), never in git, never printed, copied or put in any message or log; the PUBLIC key in the image's /root/.ssh/authorized_keys (mode 600, directory 700, owned by root) by walleye-rootfs --authorized-key; walleye-rootfs --check prints that root's authorized_keys is in the image and that no private key is; two builds, one new sha256, declared in device.toml [images.alpine-rootfs] (the old one stays declared as its own name until the write); the ttyGS0 and tty0 consoles keep their empty root password

Rank
: 1


<a id="walleye-install-write-procedure"></a>
### Writing the Alpine image to the unused slot's system partition as ONE command: procedures/install-rootfs-on-the-pixel-2.rs, tested everywhere but the write

Status
: done

Note
: Built and landed 2026-11-21: procedures/install-rootfs-on-the-pixel-2.rs; 173 walleye-tries tests with a loop file as the partition, clippy and fmt clean, --dry-run and lpoco-attended check --host ok, reviewed. NOT run on the phone. Two things only the phone shows, for the first run (the keeper's item walleye-install-write-rootfs, after the Top Coordinator brings the author's go): that Android's toybox dd accepts conv=fsync,notrunc (a stop before any write if not: try the flags on a file in /data/local/tmp first), and that misc reads equal across the fastboot visit. The prompt text for the author is printed by the program's step 4 (install::expect).

About
: walleye-display-s6e3fa5

Opened
: 2026-11-21

Needs
: build

Proof
: procedures/install-rootfs-on-the-pixel-2.rs on the current lpoco-attended, entry file one screen, keys at the top of main from device.toml: battery rule; the phone on Android over adb root; fastboot getvar current-slot read and the OTHER slot named (the write goes only to system_<other>; refuses on any doubt: the read-back backup of that slot missing or its sha256 not matching a fresh read, the slot Android runs from, a partition name that is not system_a or system_b); the image's sha256 against the one declared in device.toml; the write from Android (dd from a staged copy to the by-name device, nothing else), then the partition READ BACK and its sha256 equal to the image's (padding handled); the other slot's partitions re-read and unchanged (slot-readback-check); the way back (dd the stored read-back of that partition, or leave it: Android's own slot is untouched) on any stop; dry-run, lpoco-attended check --host, stand-in tests with a loop file as the partition, clippy, fmt, review; the prompt text the Top Coordinator shows the author for his go: one command, what it writes, where, how long, the way back; NOT run on the phone until the image exists and the Top Coordinator brings it

Rank
: 2


<a id="walleye-install-boot-procedure"></a>
### The read-only UFS-on boot of our kernel on the Alpine root as ONE command: procedures/rootfs-boots-on-the-pixel-2.rs, tested everywhere but the boot

Status
: done

Note
: Built 2026-11-22 by walleye-builder: procedures/rootfs-boots-on-the-pixel-2.rs (25 steps) + tools/walleye-tries/src/rootfs_boot.rs; 189 stand-in tests, clippy -D warnings, fmt, lpoco-attended check --host (10 ok), dry run pass; programmer review done, findings applied (way_back polls ssh for a boot's length, gate tests, ssh -F /dev/null, GPT short-read guard). NOT booted. Run: lpoco-attended run rootfs-boots-on-the-pixel-2 (needs build/images link and the go on walleye-install-rootfs-boots-try naming sha 35b60fda). Open: item walleye-rootfs-boots-rehearsal; residual: a key mismatch on the never-booted image leaves the phone on it until the init's 15-min watchdog reset.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-21

Needs
: build

Proof
: procedures/rootfs-boots-on-the-pixel-2.rs on the current lpoco-attended (a variation of ufs-matched-image-on-the-pixel-2.rs: the UFS-on exception only through the go item, never a bypass), keys at the top of main: gates (battery, the UFS gate's exception only with the go marker, image sha), fastboot boot of the UFS-root image from RAM (item walleye-install-ufs-root-image), the gadget up, the root partition mounted read-only with the tmpfs overlay (nodiscard, no write to the card: the proof reads mount options and /proc/mounts), ssh login over usb-network and the health suite (docs step rootfs-boots), the GPT and the bootchain read-back check against the stored set unchanged, the way back to Android on any stop (also an unanswered ask), idle-android, both slots' flags unchanged; dry-run, check --host, stand-in tests, clippy, fmt, review; the prompt text for the author's go; NOT booted on the phone until the image and the written root exist

Rank
: 3


<a id="walleye-declare-transport-login"></a>
### Declare [connection] transport and login = none in device.toml and drop our own helpers for what the library then does (read_dmesg, back_to_known_good, phone(), boot_once)

Status
: open

Note
: 2026-11-21 walleye-builder: first half done - device.toml declares transport = telnet and login = none; lpoco 0.41.0 'lab suite latest' now says 'not applicable' (was: no password) and 'lab manifest check' reads it. Open: drop our own helpers (read_dmesg, back_to_known_good, phone(), boot_once) in tools/walleye-tries for the library's steps (boot = fastboot, lab-tools 0.39.0); that half needs a keeper-run try on the phone to prove. 2026-11-21 (coordinator, builder PR 684): the first half landed: transport = telnet, login = none in device.toml, lpoco lab suite latest says not applicable, CI's lpoco-attended pin is 0.41.0. The rest (dropping read_dmesg, back_to_known_good, phone() and boot_once from tools/walleye-tries for the library's) needs a keeper-run try to prove: rank 20, after stage 1's commands, which use the library steps from the start; login = key follows the key (item walleye-install-rootfs-lab-key). 2026-11-21 (coordinator): back to open so a builder does not take it before its keeper try.

Waits
: a keeper-run try that proves the library's boot_once, back_to_known_good, read_dmesg and phone() in place of tools/walleye-tries' helpers (the first half landed: PR 684); after stage 1's commands, which use the library steps from the start

About
: walleye-attend-program-display

Opened
: 2026-11-21

Needs
: build

Proof
: device.toml declares transport (telnet for our test images, adb for Android) and login = none; lpoco lab suite latest says 'not applicable' and exits clean on walleye; the procedures use the library's read_dmesg, back_to_known_good and boot_once where they fit and tools/walleye-tries shrinks accordingly; dry-run, check --host and stand-in tests pass; the keeper brief's 'suite latest' no longer yields a 'password' line in any hand-over

Rank
: 20


<a id="walleye-install-write-rehearse-flag"></a>
### Add --rehearse to the write command: every step but the dd, plus the toybox dd proof on a temp file

Status
: done

Note
: Built as its own command, not a flag (the runner takes a fixed option set; a file with no write step cannot write): procedures/rehearse-install-rootfs-on-the-pixel-2.rs, landed 2026-11-21. Item walleye-install-rehearsal-procedure carries the record.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-21

Needs
: build

Proof
: procedures/install-rootfs-on-the-pixel-2.rs --rehearse: every step except the dd to system_a|b, ending with the way back; the toybox dd proof (conv=fsync,notrunc on a file in /data/local/tmp, read back by sha256, removed); a stand-in test for the rehearse path that writes no partition; dry-run, check --host, clippy, fmt and review pass

Rank
: 1


<a id="walleye-install-write-rehearsal"></a>
### Rehearse the stage 1 write for real, up to but not including the dd: the slot read, the image staged, the target compared with its backup, the toybox dd proof on a temp file

Status
: done

Note
: proven by the real unattended run 2026-11-21: 14 of 14 steps passed, nothing written, phone on Android slot b; research walleye-install-rehearsal-run-passed. Next: walleye-install-write-rootfs, the one command, brought by the Top Coordinator.

Blocked by
: walleye-install-write-rehearse-flag

About
: walleye-display-s6e3fa5

Opened
: 2026-11-21

Needs
: phone

Proof
: procedures/rehearse-install-rootfs-on-the-pixel-2.rs run by a keeper for real, unattended: every step passes (14 steps, no write step); fastboot current-slot and the adb slot suffix agree and name the other slot (a, from the earlier read); the staged copy's sha256 equals the declared image (57ea7152...); the target partition read now equals its stored backup; the dd probe file reads back; the staged copy and the probe file are gone after; the phone ends on Android; nothing is written

Rank
: 2


<a id="walleye-install-rehearsal-procedure"></a>
### The install write's rehearsal as a command: procedures/rehearse-install-rootfs-on-the-pixel-2.rs

Status
: done

Note
: Built and landed 2026-11-21 at the Top Coordinator lane's ask (walleye coordinator): every step of the write but the write, plus a dd probe (the write's own flags, 16 blocks of the image to walleye-dd-probe in /data/local/tmp, read back by sha256, removed). Its own procedure file, not a flag: the lpoco-attended runner takes a fixed option set, and a file with no write step cannot write. 175 stand-in tests (no partition changed, one dd and it to the stage folder, a corrupted probe fails). The phone run is the keeper's: no go needed.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-21

Needs
: build

Proof
: tools/walleye-tries install tests: the_rehearsal_writes_a_file_in_the_stage_folder_and_no_partition, a_probe_that_reads_back_wrong_fails_the_rehearsal


<a id="walleye-ufs-try-2"></a>
### UFS try 2: the same read-only boot again, with the questions of try 1 added, and the proof that the card is unharmed

Status
: done

Note
: UFS TRY 2 CLOSED ON THE FACTS (the coordinator, 2026-11-23, after run 3 (PR 819) stopped at step 16 as run 2 did): three runs, matched image 461077869fb2, read only, nothing written. MEASURED: UFS_HW_VERSION 3.1.0, PHY table 3.1.0, 6 disks, sda 45 partitions, GPT hash before 2de02f2bb790342885ebb3d70683d3db6d0cf70ead73a4b3cf738ca9b4cd57cb; the link HS_GEAR1 2 lanes 50 MHz idle and HS_GEAR3 2 lanes rate B 200 MHz under load (8, 8 and 7 samples in runs 1-3: the gear scales with load); the GPT of sda read again from Android after runs 1, 2 and 3: EQUAL each time (PRs 776, 789, 819), the boot chain's 32 partitions the same bytes. NOT MEASURED: the gear 2 s after load, the no-purge check, the slot flags after. FOUND: under a sustained O_DIRECT read of sda (4 GiB in runs 1-2, 2 GiB in run 3) the phone's shell and usb network go silent and do not come back within the read's limit plus 60 s; the phone-side cause is NOT KNOWN YET (item walleye-ufs-silent-under-load-cause). Not a pass of the proof 'the card is unharmed under load' but a finding.

Blocked by
: walleye-install-rootfs-boots-try

About
: walleye-ufs-match-android-z

Opened
: 2026-11-22

Proof
: through procedures/ufs-matched-image-on-the-pixel-2.rs: the same boot read only, the card's identity and LUNs again, the readings that walleye-ufs-why-gear1 names; and the unharmed proof: the partition tables (GPT) read by Android as root before and after, and by the mainline boot, hash-equal; Android boots normally afterwards (idle-android), both slots' flags unchanged; nothing is written; and the upstreams lane's measurement: the link gear UNDER LOAD (a bounded read-only O_DIRECT read of sda) and again after 2 s idle, from power_info and the devfreq node, so the clock scale-down reading is measured

Rank
: 3

Witness
: person


<a id="walleye-rootfs-boots-rehearsal"></a>
### Rehearse the root boot for real: every step but the boot (card read from Android, GPT digests, guard, bootchain read-back), as install had

Status
: done

Note
: proven by a real run 2026-11-22: all 14 steps pass, nothing booted, phone back on Android (research walleye-rootfs-boots-rehearsal-run-passed)

About
: walleye-display-s6e3fa5

Opened
: 2026-11-22

Needs
: phone

Proof
: procedures/rehearse-rootfs-boots-on-the-pixel-2.rs real run: all 14 steps pass, nothing booted, phone back on Android

Rank
: 3


<a id="walleye-install-write-rootfs"></a>
### Write the rootfs image to the unused slot's system partition from Android over adb root; read it back and compare sha256

Status
: done

Note
: 2026-11-22: the author's go ('Go, write it') run once: procedures/install-rootfs-on-the-pixel-2.rs, 16 of 16 steps passed. Alpine image (sha256 57ea7152) written to system_a from Android (slot b), partition read back equal, every other partition of both slots equal to the backup, stage removed, phone on Android. Next: step 4, boot our kernel from RAM with UFS on, mount system_a read-only with tmpfs overlay, log in over usb-network (needs the author's go for the UFS-on try).

About
: walleye-display-s6e3fa5

Opened
: 2026-11-22

Needs
: phone

Proof
: the partition's read-back sha256 equals the image's; slot-readback-check on a fresh read still passes for every other partition; battery-ok.sh passed first

Rank
: 1

Witness
: person


<a id="walleye-install-stage2-android-comparison"></a>
### Stage 2 against Android: does flashing our boot into the slot Android is not on and set_active with boot counting do anything Android's own OTA does not?

Status
: done

Note
: 2026-11-22 research walleye-install-stage2-android-verdict: our steps equal the OTA's in kind; named difference: set_active writes the GPT (attributes, type GUIDs, UFS boot LUN) by the bootloader's own code, as the OTA does; verdict to the coordinator, who decides whether the standing rule's GPT exclusion reads as our code or the bootloader's. Unread: walleye's own ABL; settle by slot flags read before/after a RAM boot.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-22

Needs
: research

Proof
: a research row with sources and a VERDICT, read from Android's own code and this phone's readings (clean room: read, never copy): (1) how Android's OTA (update_engine and the bootctrl HAL of walleye, hardware/qcom/bootctrl or the device tree's own, the A/B slot metadata in the bootloader's misc) writes boot_<other>, marks the other slot unbootable then active, sets the retry count and the successful flag, and when it marks the slot successful; (2) what the bootloader does with an unsigned boot image on this unlocked phone (the vbmeta flags, the AVB verification state, the rollback index, dm-verity) and that our boot image's footer and vbmeta handling is the same as the stock one's or differs in ONE named way; (3) what our one command would do, step by step, set against (1): fastboot flash boot_a from the lab, set_active a with the retry count, the fallback to b after a failed boot (the bootloader's own counting), and the way back (fastboot set_active b, fastboot flash boot_a from the stored backup); (4) the VERDICT: 'our steps do nothing the OTA does not' or the named difference; and the cheapest read-only checks that show it (the slot flags read before and after a RAM boot, the stored read-back); never touches bootloader partitions, the GPT, erase or purge

Rank
: 2


<a id="walleye-install-stage3-android-ufs-comparison"></a>
### Stage 3 against Android: does our kernel's write path to the UFS card do anything Android's UFS path on this phone does not (UNMAP, purge, erase, quirks, write booster, power)?

Status
: done

Note
: Verdict (research walleye-install-stage3-android-ufs-comparison-verdict): our kernel does nothing Android's UFS path did not, for the one rw mount with nodiscard, no fstrim, no mkfs, ufs_bsg unopened, purge guard kept. Unblocks walleye-install-rw-write-test once rootfs-boots-try and ufs-try-2 land. Not known yet: the Lineage fork's UFS code. Result and verdict go to the Top Coordinator.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-22

Needs
: research

Proof
: a research row with sources and a VERDICT, from the android-msm-wahoo-4.4 kernel's ufs-qcom and ufshcd (read, clean room) set against mainline v7.3's: (1) every command class each issues to this card on a plain ext4 write and on unmount (WRITE(10), SYNCHRONIZE CACHE, UNMAP through discard, PURGE through the purge hook, START STOP UNIT, the background operations and the write booster), with the mount options our rootfs uses (nodiscard, no fstrim, no online discard); (2) the card's quirks (SK hynix H28U74301AMR D003: walleye-ufs-hynix-quirks) as each kernel applies them, and the Sony mechanism (walleye-ufs-gap-sony-mechanism): the exact way a Sony-class lockup came about and why our configuration cannot reach it (the purge guard kept, discard off, no erase path); (3) the link: gear, power mode and clock scaling under load (the UFS try 2 reading, item walleye-ufs-try-2), set against Android's; (4) the one tested command (a bounded rw mount of ONE partition, no erase, no purge, the bootchain read-back identical before and after: item walleye-install-rw-write-test) and its way back; (5) the VERDICT: 'our kernel does nothing Android's did not' or the named difference; never touches bootloader partitions, the GPT, erase or purge

Rank
: 3


<a id="walleye-install-rootfs-pd-mapper"></a>
### pd-mapper for the Alpine image: a static aarch64 build from the upstream source (it is in no Alpine repo)

Status
: done

Note
: Done 2026-11-23: walleye-rootfs builds pd-mapper static aarch64 from pinned sources (rootfs/pins), installed at usr/sbin/pd-mapper, linked into no runlevel; image check counts it a static aarch64 ELF; image sha256 22b4fed2e7790a45fa9ff63ee0837b048d76a5848695734b313c6d2d3108a73c reproduced across two runs. Not started: needs firmware (step pd-mapper-before-remoteproc).

About
: walleye-display-s6e3fa5

Opened
: 2026-11-22

Needs
: build

Proof
: pd-mapper (linux-msm/pd-mapper) built static for aarch64 with aarch64-linux-gnu-gcc, from a pinned commit, licence read and recorded, added to the Alpine image's file list and checked (file says aarch64 static); installed, not started without firmware

Rank
: 4


<a id="walleye-device-config-sources-read"></a>
### Read Google's wahoo device configuration (and Project Elixir's tree) for what the bring-up steps need: firmware paths, WCD934x routing, vendor module order, thermal zones, touch config, Wi-Fi config

Status
: done

Note
: All six parts read: firmware 2026-11-23, public tree 2026-11-24, Elixir files 2026-11-26 (walleye-device-config-elixir-parts-3-6); the phone's vendor_a copies stay for a step that needs the exact bytes

About
: walleye-display-s6e3fa5

Opened
: 2026-11-22

Needs
: research

Proof
: one research row per area when its step comes due, each naming the file in src-google-device-wahoo (primary) or src-projectelixir-device-google-walleye (where noted) and what it gives, read only: (1) firmware: proprietary-firmware.txt and proprietary-files*.txt of the Elixir tree against the phone's own partitions (modem, adsp, slpi, venus, wlan; our read-only extraction) for step firmware-reachable and walleye-modem-mss-image; (2) audio: mixer_paths_tavil.xml and audio_platform_info_tavil.xml for the WCD934x (tavil) routing, for items walleye-adsp-q6-mi2s and walleye-tas2557-driver and the later ALSA UCM profile (step ucm-hifi-profile); (3) init.insmod.cfg: the vendor module order, against our own load orders (display, the L7 order); (4) thermal-engine.conf and thermal_info_config.json: the zones and limits, for step thermal-zones-sane; (5) synaptics_dsxv26.idc: the touch config against our Synaptics S3708AR node; (6) WCNSS_qcom_cfg.ini: for walleye-wifi-wcn3990; none of it is copied into git beyond what its licence allows (Apache 2.0 for Google's files: quote small, cite the path and commit)

Rank
: 4


<a id="walleye-wdt-pon-bites-procedure"></a>
### The four PMIC bites as one command: procedures/pmic-wdt-pon-reasons-on-the-pixel-2.rs (S2 type 0x07 and 0x01, cable in and out), the PON registers read after each

Status
: open

Note
: PARKED, NOT LANDED (2026-11-20, author's gentle pause): the build is whole on branch walleye-wdt-pon-bites-procedure (commit after 43f1090; fetch it from origin) but the programmer review found 3 blockers to fix before landing: (1) look_for in the dark-phone group: any answer but 'ok' stops the run and loses the observation: make the check text 'ok once you have looked' or drop it; (2) the_host_lost_the_phone passes after the bite already fired with the cable in: fail when armed.elapsed() >= bite_seconds, and print cable_out_s in the CABLE_OUT prompt; (3) a warm bite can run as hard when the PON registers do not read (probe trusts any type; the patch ignores device_property_read_u32's result): dev_dbg the chosen type in the patch and require that line in bite_type_reads when registers are unread, or fail the probe on an unreadable property. Also fix: after the author forces a reset the 'by itself' labels and reason.txt are false (record the intervention; keep the first seen.txt); charger_wait 60 is measured from the shell loss: use about 150 s from arming; comments claiming the registers are read before anything resets them and that fastboot boot is not a reset must say not known yet; pon_names uses gen1 offsets on a PM8998: disclaim; rename W in build-pmic-wdt-v1.sh one(); stale text in init-wdt2 (banner 'wdt1', 'seven', usage); tests should assert the command lines sent (wdt-bite 1 read 20, 7 read 45). The images wdt2-hard e7590705 and wdt2-warm 9b3b0394 are built in ~/Projects/walleye-build/images-wdt2-bites; fixing the patch changes the warm image (rebuild: kernel tree $AGENT_BUILD/k-wdt-warm of the shared linux clone, build/build-kernel.sh with EXTRA_CONFIG=build/walleye-wdt.config, then build-pmic-wdt-v1.sh with INIT_NAME=wdt2 PREFIX=wdt2 NAME_A=hard NAME_B=warm VERSION_B=next-20261118 DTB_PROP_B='qcom,s2-type 1'; update the sha256 in device.toml). Then land, and the keeper runs it unattended. Needs: phone (keeper), after the fixes. BRANCH: origin/walleye-wdt-pon-bites-procedure (4b83994), pushed, not landed, the pause 2026-11-20 at the author's word. 2026-11-20 (coordinator, the author resumes with the goal Linux installed and booting from its own storage): open again at rank 5, behind walleye-display-reset-image (B-r5, rank 2) and walleye-ufs-try-2's preparation; resume from the branch, fix the 3 blockers first. 2026-11-22 (coordinator): rank 7: the PMIC steps (watchdog-way-back, pon-reason-read, reset-types-right) unlock 13, 6 and 6 steps: the lab's unattended way back, after the firmware front.

Blocked by
: walleye-wdt-pon-control-read

About
: walleye-pmic-wdt-v1-image

Opened
: 2026-11-22

Needs
: build

Proof
: image B = image A with the S2 reset type 0x01 (the way the series' reset-type hook allows: a DT property or the module's parameter, the smallest; UFS-off gate and AVB pass, rebuild identical, review) and procedures/pmic-wdt-pon-reasons-on-the-pixel-2.rs on the current lpoco-attended, keys at the top of main (device.toml [procedures.*], [images.*]), one screen of entry file; four bites as step groups (0x07 cable in, 0x07 cable out, 0x01 cable in, 0x01 cable out), each: battery rule, arm, bite, then the PON registers (PON_REASON1, PON_ON_REASON, POFF_REASON1, WARM_RESET_REASON1) read BEFORE anything resets them, then the way back to Android; a research row first says how the registers can be read after a bite on this phone (the bootloader's charger screen has no adb: what reads them? Android's dmesg after the power press is already a second boot) and the procedure follows it; the lab decides every part it can without the author (no adb within N s after the bite with the cable in = charger screen or off; adb up by itself = Android came back); the author is asked only for the physical steps (the cable moves, the power press, the look at the cable-in screen) and only through the lpoco-attended physical steps; dry-run, lpoco-attended check --host, stand-in tests, clippy, fmt, review; then a keeper's unattended run of every part that needs nobody, ending at the first physical ask with 'nobody answered' and the phone back on Android BY ITS OWN WAY BACK; the answer file path printed

Rank
: 8


<a id="walleye-display-dts-any-order"></a>
### The display comes up in any load order: the board dts fixes found by research walleye-display-b2-dsi-clock-warning, an image with the modules autoloaded and no ordering list in the init

Status
: done

Note
: proven by the delay bisect at 2 s on B-r2 and B-rp2, 2026-11-23 (keeper): smmu_faults, rcg_warnings, dsi_110 all 0, 13 of 13; dtb test passes; research walleye-display-any-order-b-r2-b-rp2-clean

About
: walleye-display-s6e3fa5

Opened
: 2026-11-22

Needs
: phone

Proof
: the display at boot, in any load order: (1) the board dts carries resets = <&mmcc MDSS_BCR> on the mdss node in the form it would go upstream (an msm8998.dtsi patch for the reset property, and the board dts without any lab hack), tests/host/dtb-display-reset.sh passes on its dtb; (2) images that load the display modules EARLY on purpose: B-r2 (the same as B-r5 at 2 s, the earliest the init could load them), and one with the modules loaded in another order than L6/L7's (any order); declared in device.toml [images.*] with the sha256; (3) the keeper's unattended delay-bisect table at 2 s and in the other order: smmu_faults, rcg_warnings, dsi_110 all 0 and 13 of 13 modules ok (display-boot-clean); (4) the step display-boots-any-order marked from that run; the author's look is a later item (walleye-display-look-b2)

Rank
: 2


<a id="walleye-install-flash-boot-procedure"></a>
### Stage 2 as ONE command: flash boot_<other> with our boot image, read it back, set_active that slot, the way back set_active b, every read before and after, and its rehearsal

Status
: done

Note
: BUILT 2026-11-23 (builder): procedures/install-boot-on-the-pixel-2.rs and procedures/rehearse-install-boot-on-the-pixel-2.rs on tools/walleye-tries/src/flash_boot.rs; 240 tests, clippy -D warnings, fmt, lpoco-attended check; never run against the phone. The stage 1 init refuses the booted slot, so the command's init gate stops a flash until item walleye-install-stage2-init-booted-slot; the run is item walleye-install-flash-boot-run (behind the go). Research walleye-install-flash-boot-procedure-built.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-22

Needs
: build

Proof
: procedures/install-boot-on-the-pixel-2.rs on the current lpoco-attended, keys at the top of main from device.toml, a plain checklist: gates (battery; the slot Android runs from read by adb AND fastboot and equal; the boot image is the declared one, its sha256, AVB footer, built from the tree that booted in stage 1); BEFORE: fastboot getvar slot-* for both slots and the read-only read-back of the GPT LUN headers, kept; flash ONE partition, boot_<other> (never boot_<Android's>, never any other name; an allow-list in device.toml), read it back and its sha256 equal to the image; set_active the SAME slot; AFTER: the slot flags and GPT headers read again and the only changes are the slot attribute bits and the type-GUID and boot-LUN switch the open ABL describes (a check that fails on any other byte); then the boot of the new slot is observed (the phone comes up from the card on ssh without fastboot boot), and the WAY BACK fastboot set_active <Android's slot> (b), REHEARSED in the same run before the command ends and in a rehearsal command (procedures/rehearse-install-boot-on-the-pixel-2.rs: every step but the flash and set_active, plus the way back's set_active to the slot already active as a no-change write if the ABL accepts it, else the reads only), the phone ends on Android; dry run, check --host, stand-in tests, clippy, fmt, review

Rank
: 3


<a id="walleye-install-rw-write-test"></a>
### Stage 3: one rw mount (nodiscard, no fstrim, purge guard) of the rootfs partition under our kernel, a write run, and proof the bootloader files are unchanged

Status
: done

Note
: proven by research walleye-rw-write-run-5-30-steps-clean-end-fsck-clean (rw write run 5, image 07df9842, 30/30, bootchain read-back equal, e2fsck clean; PR 1046); closed by the walleye coordinator 2026-11-25

Blocked by
: walleye-install-rootfs-boots-try,walleye-ufs-try-2,walleye-install-rw-write-procedure,walleye-try-ufs-match

About
: walleye-display-s6e3fa5

Opened
: 2026-11-22

Needs
: phone

Proof
: bootchain-readback.sh then bootchain-readback-check.sh DIR_before DIR_after: same sha256 for every file; the card reports no errors; the partition's fsck is clean

Rank
: 9


<a id="walleye-install-flash-boot"></a>
### Stage 2: fastboot flash boot of the unused slot with our image and set_active; the phone starts Linux by itself; the fall back to Android proven

Status
: dropped

Note
: DROPPED 2026-12-23 by walleye-builder under item walleye-lab-cleanup (the Top Coordinator's go of 2026-12-23 on that item; research walleye-lab-inventory, group own-ufs-root-stage2: the lab's own stage 2 root went out of the lab in this landing, replaced by osfact's step 2 with proven-4-lease). The umbrella's own note says it closes when walleye-install-flash-boot-run is done; that run is done (run 12, all 29 steps with production image b74af863). Dropped, not marked done: its proof's words were not read against that run's row here. | UMBRELLA (the coordinator, 2026-11-23): off the phone queue. The rehearsal is item walleye-install-flash-boot-rehearsal; the stage 2 RUN is item walleye-install-flash-boot-run (its go is CLOSED until the Top Coordinator has seen walleye-stage2-forced-way-back-argument and the reboot reason works). This item closes when the run item is done. | ~3 keeper-h. Read back boot, dtbo, vbmeta first (walleye-install-slot-readback). Way back: fastboot flash the stored boot, set_active the Android slot. 2026-11-22 (the author's standing rule, decision 2026-11-22-walleye-author-research-then-proceed): no word of his is waited for once the research verdict (item walleye-install-stage2-android-comparison) says our steps do nothing Android's OTA does not; the step is then ONE tested command, rehearsed, with a way back (fastboot set_active b; fastboot flash boot_a from the stored backup); the coordinator opens the go, a keeper runs it, the result and the verdict go to the Top Coordinator. NEVER, whatever the research says: xbl, abl and other bootloader partitions, the GPT, erase, purge. 2026-11-22 (research walleye-install-stage2-android-verdict, PR 703): VERDICT: our two steps (flash boot_<other>, then fastboot set_active) are what Android's OTA does in kind. ONE NAMED FACT: set_active is a GPT write (the slot attribute bits of the A/B entries, the type GUIDs swapped, the boot LUN set, both headers rewritten), done by the bootloader's own code, and the OTA's setActiveBootSlot is the same write; a failed boot's retry count is also decremented by the bootloader on every try boot. The decision's 'never the GPT' is read by the research as covering OUR writes to the table; whether it covers the bootloader's own slot switch is the author's reading to give: the research did not treat the verdict as a go. Not known yet: walleye's real ABL is proprietary and was not read (the open CAF ABL stands in), the AVB vbmeta flags for our boot slot. Cheap read-only check: fastboot getvar slot-successful, slot-unbootable, slot-retry-count for both slots before and after a RAM boot, none should change, and getvar all twice identical (the stage 1 boot already reads the slot flags before and after). 2026-11-22 (the Top Coordinator's reading, recorded on the decision): set_active by the bootloader is ALLOWED, 'never the GPT' is OUR edits of the table. The author is told; if he objects it stops. The waits for the reading is cleared; this item now waits for the stage 1 boot (blocked_by) and the one command with its rehearsal. 2026-11-22: the one command is item walleye-install-flash-boot-procedure.

Blocked by
: walleye-install-rootfs-boots-try,walleye-install-flash-boot-procedure,walleye-install-stage2-boot-image

About
: walleye-display-s6e3fa5

Opened
: 2026-11-22

Proof
: a power-on lands in Linux on ssh without fastboot boot; after a forced failed boot (retry count) it falls back to Android; avb behaviour recorded; and the conditions of the reading of 'never the GPT' (decision 2026-11-22-walleye-author-research-then-proceed): slot flags (getvar slot-* both slots) and both GPT LUN headers read and kept BEFORE; set_active only the slot whose boot was just flashed and read back; AFTER, the only changes are the slot attribute bits and the type-GUID and boot-LUN switch the open ABL describes; the way back (fastboot set_active b, the same operation in reverse) rehearsed BEFORE it is relied on

Rank
: 8


<a id="walleye-install-boot-slot-on-cmdline"></a>
### The stage 1 boot passes the slot to the init: the procedure reads the running slot from adb and fastboot and puts it on the boot command line of THIS run's image, and the init fails CLOSED without it

Status
: done

Note
: proven by the rehearsal run for real 2026-11-22: 15 of 15 steps pass (research walleye-rootfs-boots-rehearsal-slot-cmdline-run-passed). Next: the coordinator opens the go naming the current image sha for the root boot.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-22

Needs
: phone

Proof
: (1) the init (build/initramfs-root/init) REFUSES to mount when androidboot.slot_suffix is missing (fail closed; its QEMU test fails first on the missing-suffix case and the stand-in covers it), and refuses when the suffix names the root's own slot; with the suffix naming the other slot it mounts read-only under the overlay as before; (2) the procedure (procedures/rootfs-boots-on-the-pixel-2.rs) reads the running slot from adb's ro.boot.slot_suffix and fastboot's current-slot (equal, as it checks already) and boots an image whose command line is the declared image's PLUS androidboot.slot_suffix=_<running slot>, made at the run by the library's own way (lpoco lab kernel try --cmdline or the lpoco-bringup image swap / boot args: look it up, do not hand-edit bytes), a step that checks the made image equals the declared one in every byte except the command line (kernel, ramdisk, dtb, header words) and records both sha256 (the declared image's sha stays the one the go item names; the made image's sha is logged); no typed slot anywhere; (3) the image is rebuilt (the init changed: new sha256 declared in device.toml [images.ufs-root], rebuild identical, the UFS gate still refuses it by design); (4) the rehearsal command (procedures/rehearse-rootfs-boots-on-the-pixel-2.rs) covers the new steps (it reads both slots, makes the run image, checks it differs only in the command line, boots nothing) and passes for real by a keeper; dry run, check --host, stand-in tests, clippy, fmt, review

Rank
: 1


<a id="walleye-install-ufs-root-display-image"></a>
### The stage 1 root on the glass: one kernel with UFS on AND the display (B-r5's reset and modules), the Alpine root from system_a, login prompt on tty0 and ssh over usb-network at once

Status
: done

Note
: BUILT 2026-11-23 (builder): image U-d5 sha256 a45588272b11fed90d7d13e9ed0c3a00d1c2208b9758d01ed968587978582747, declared as [images.ufs-root-display]; build/build-ufs-root-display-image.sh, 42 checks ok, built twice identical, the UFS-off gate refuses it by design, never booted. Research walleye-ufs-root-display-image-u-d5-built; decision 2026-11-23-walleye-display-init-beside-the-root-init. The boot is item walleye-install-ufs-root-display-boots-try.

Blocked by
: walleye-display-dts-any-order

About
: walleye-display-s6e3fa5

Opened
: 2026-11-22

Needs
: build

Proof
: image U-d5 (the UFS gate's go marker only through the one command, AVB, rebuild identical, review): the matched UFS kernel tree (topic/ufs-match-android) with the display drivers and fbcon (DRM_MSM, the DSI PHY, the s6e3fa5 panel, FRAMEBUFFER_CONSOLE, DRM_FBDEV_EMULATION as the display kernel has them) as modules or built in, the 13 display modules built for THIS kernel in the initramfs, a dtb that is the matched UFS dtb PLUS the display nodes (mdss with resets = <&mmcc MDSS_BCR>, dsi, phy, the panel, no lab hacks: the board dts of item walleye-display-dts-any-order), our initramfs of walleye-install-ufs-root-image loading the display modules at the delay the try proves (5 s first) before it mounts system_a read-only with the tmpfs overlay and hands over to Alpine's /sbin/init; a QEMU test of the init as before; the first boot is the UFS-on read-only boot of walleye-install-boot-procedure's command (the same procedure, this image named in its go item), with the display signs read from the log and the author's look as one command after it

Rank
: 2


<a id="walleye-display-alpine-ramroot-image"></a>
### Alpine's login prompt on the Pixel's glass, with ssh over usb-network: B-r5's kernel and display modules with the Alpine userland as the root in RAM (UFS off), and the author's look as one command

Status
: done

Note
: DONE 2026-11-23: the result is CHECK 15 of the keeper's unattended run on B-a5 83b9c4c6: the login prompt is the last row of the glass text (research walleye-ramroot-b-a5-v5-run-2-check-15-passes); the attended look is dropped (the author, 2026-11-22: 'ok, dont wait on me for the look'). The display, fbcon, Alpine's userland and ssh work together on the real glass.

Blocked by
: walleye-display-alpine-getty-on-the-glass

About
: walleye-display-s6e3fa5

Opened
: 2026-11-22

Needs
: phone

Proof
: the keeper's unattended run of procedures/alpine-login-on-the-glass-on-the-pixel-2.rs on image B-a5 (3cb5adb8, getty on tty1): checks 1 to 15 pass, and CHECK 15 IS THE RESULT: the active VT's text read over ssh from /dev/vcs holds 'walleye login:' (the log keeps screen.txt and read.txt); no attended look is asked: the run ends at the look step with 'nobody answered' and the way back puts the phone on Android, which is the expected end; if check 15 fails, screen.txt and read.txt name the next cause (the item walleye-display-alpine-getty-on-the-glass)

Rank
: 1


<a id="walleye-display-alpine-getty-on-the-glass"></a>
### The login prompt on the glass: find on which VT the getty and the glass are, fix it, and MEASURE it from the lab (the screen's text through /dev/vcs) before the author is asked to look again

Status
: done

Note
: DONE 2026-11-23: measured by the lab itself: B-a5 83b9c4c6 (rootfs v5), the keeper's unattended run alpine-login on 2026-11-23: checks 1-17 pass, check 15 passes with 'walleye login:' on the LAST row of the active VT's text read over ssh from /dev/vcs (research walleye-ramroot-b-a5-v5-run-2-check-15-passes); the run stops at the author's look (ask 18) as expected, and the author said not to wait for the look (2026-11-22). The cause was the order of OpenRC's output and then the kernel's late sync_state lines, fixed by rootfs v4 (respawn at the end of the default runlevel, PR 744) and v5 (dmesg -n 3, PR 758).

Blocked by
: walleye-display-alpine-getty-experiments

About
: walleye-display-s6e3fa5

Opened
: 2026-11-22

Needs
: phone

Proof
: procedures/alpine-login-on-the-glass-on-the-pixel-2.rs

Rank
: 3


<a id="walleye-rootfs-boots-run-2-diagnose"></a>
### Why the init did not hand over to the root's /sbin/init in run 2: the boot procedure reads the evidence on a failed check, then a keeper reruns it

Status
: done

Note
: DONE 2026-11-23: PR 740 made run 3 read its evidence; the research row walleye-rootfs-boots-run-3-handover-happened-unlogged names why check 17 failed in runs 2 and 3: the hand-over HAPPENED (PID 1 /sbin/init, overlay root, card ro, the lab key logged in), but the init's 'handing over' line is written after mount --move /dev and /dev/kmsg is gone. The post-run GPT, boot chain and slot flags were measured equal. The fix is item walleye-rootfs-boots-check-17-live-state.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-22

Proof
: a keeper reruns procedures/rootfs-boots-on-the-pixel-2.rs on a new go naming the image (the diagnose build, tools/walleye-tries on branch walleye-builder/rootfs-boots-run-2-diagnose, landed): if a check after the boot fails, its log holds the evidence read (dmesg tail, init lines, /proc/mounts, cmdline, ps, ls -l /, /new_root, init logs, PARTNAMEs, df) and evidence.txt in the run folder, and the post-run card, boot chain and slot flags are measured (not unknown); the log names why switch_root did not happen, and the research row says so before any fix

Rank
: 1


<a id="walleye-display-alpine-getty-experiments"></a>
### Why the login prompt on the glass is lost: it IS printed, mid-screen, and OpenRC's output follows it; fix the order and make check 15 require the prompt on the cursor row

Status
: done

Note
: proven by the keeper's run 2026-11-23 07:45 (research walleye-ramroot-b-a5-v5-run-2-check-15-passes): check 15 passes on B-a5 83b9c4c6, 'walleye login:' is the last non-blank row; fallback experiments (3) not needed. The author's look at the glass remains (item walleye-display-look-b2).

Blocked by
: walleye-display-alpine-getty-console-loglevel

About
: walleye-display-s6e3fa5

Opened
: 2026-11-22

Needs
: phone

Proof
: (1) CHECK 15 TIGHTENED: the screen text must hold 'login:' on the LAST non-blank row (the cursor row), not anywhere; it fails on the keeper's run alpine-login-20261122-204417 (where the prompt sits at row 84 and 'Starting local' is last) and passes on a screen whose last line is the prompt: a stand-in test for both; (2) THE ORDER FIXED, proved by the keeper's run: the init output no longer follows the prompt: the simplest is a script in /etc/local.d (runs in the 'local' service at the END of the default runlevel) that makes init respawn the tty1 getty (kill it), so a fresh prompt prints BELOW all the init output; keep the inittab's ::once for 'openrc default' (a hanging service must not block the console), or ::wait as Alpine's own inittab has if you show it cannot hide the console; prove it first with the live experiment (kill the tty1 getty, wait 2 s, read the screen text: the prompt is the last row); (3) the live experiments (a plain write to /dev/tty1, getty -L, -n -l /bin/login, agetty) stay as a fallback for the case check 15 still fails; (4) the image rebuilt (new sha256 in device.toml [images.b-a5], identical twice), drop what only floods the console from the command line if the screen text shows it (the dyndbg gpio flood at 6 s); dry run, check --host, stand-in tests, clippy, fmt, review

Rank
: 3


<a id="walleye-kernel-series-to-topics"></a>
### The walleye kernel as topic branches: the .patch series and the two lab-machine-only branches become topic/ITEM on v7.3, pushed; kernel/topics.toml with ufs-off and ufs-on; rhizoid assemble --reproduces says equal against the current images' kernels

Status
: done

Note
: 2026-11-25 coordinator: DONE for its own steps 1-4 (fork tags read back with ls-remote, kernel_tag lines on main; builder PRs 1055, 1068); step 5 (dts after assembly, an image equal from its tag) is carried by walleye-declares-ufs-on-kernel-build, walleye-image-recipes-other-images and walleye-retire-build-scripts. No branch deleted (the Top's rule).

About
: walleye-kernel-dts

Opened
: 2026-11-23

Needs
: build

Proof
: (1) each series is a topic/ITEM branch on v7.3 on the fork, pushed: audio-adsp-q6, drv2624 (also the lab-machine-only topic/walleye-drv2624), fuel-gauge-rfc (carried, others' patches), the panel driver panel-samsung-s6e3fa5, topic/ufs-match-android (lab-machine-only today), topic/ufs-hynix-quirks, topic/pmic-wdt-wake-in-suspend (already on the fork); (2) kernel/topics.toml names two lists, int/walleye/ufs-off and int/walleye/ufs-on, never one tag for both; (3) 'rhizoid assemble walleye ufs-off --reproduces e123d3bff' and the ufs-on list against 3644090c7 each say equal (rhizoid v0.2.0, called directly until the lab-tools wrapper exists; the clone is the shallow one at ~/Projects/surya-audio/linux, do not use --fetch on it before it is tried once); (4) [images.*] rows gain kernel_tag and no declared sha256 changes; no build-*.sh that an [images.*] row names is retired until its image rebuilds byte for byte from an int/ tag; (5) the lab-only dts variants (-f, -ufs, -display, -display-splash, -ufs-match.dtso, overlay-stubs) stay in dt/ and are applied after assembly by the build script, the assembled tree equal to its tag; dry run, check --host, tests, review

Rank
: 3


<a id="walleye-rootfs-boots-check-17-live-state"></a>
### Check 17 of the stage 1 boot proves the hand-over from the live state (PID 1, the overlay root, the card read-only), not from a log line the init cannot write after it moved /dev

Status
: done

Note
: Built 2026-11-23: check 17 reads PID 1's cmdline (first word /sbin/init) and the overlay's lower layer (= the partition the init named, ro) from the live state; the missing 'handing over' line no longer fails it. Image c3373d71 not rebuilt, the go on walleye-install-rootfs-boots-try stays valid. Proof: stand-in tests (lost line passes, initramfs PID 1 fails, unread PID 1 stops, non-overlay root fails, other lower partition fails), cargo test 220 passed, clippy, fmt, procedure --dry-run 26 steps. Next: the keeper's rerun of walleye-install-rootfs-boots-try.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-23

Needs
: build

Proof
: procedures/rootfs-boots-on-the-pixel-2.rs check 17 ('the init saw the slot adb saw and mounted the named partition'): over ssh, read-only, it reads /proc/1/comm or /proc/1/exe (PID 1 is the root's /sbin/init, not the initramfs init), /proc/mounts (the root is the overlay: lower the system_a partition mounted ro, upper tmpfs) and the init's own two earlier kernel-log lines that DO survive (the start line naming the slot adb saw, and 'root is /dev/sdaNN (PARTNAME=system_a)'); it passes only when all hold, and fails with each reading in the log when one does not; the declared image c3373d71 is NOT rebuilt (the init stays as it is, so the go on walleye-install-rootfs-boots-try stays valid); the stand-in test covers a log with the handing-over line missing (passes by the live state), a PID 1 that is the initramfs init (fails), a root that is not the overlay (fails); dry run, check --host, stand-in tests, clippy, fmt, review

Rank
: 1


<a id="walleye-display-alpine-getty-console-loglevel"></a>
### The login prompt is the last row on the glass: the console loglevel is lowered before the getty respawns, so the late kernel sync_state() lines no longer print below it

Status
: done

Note
: BUILT 2026-11-23 (builder): rootfs v5 e893dbe1... ([images.alpine-rootfs-v5], dmesg -n 3 before the pkill, checked by walleye-rootfs, identical twice) and B-a5 83b9c4c6... ([images.b-a5], identical twice, every check passed); procedures/alpine-login-on-the-glass-on-the-pixel-2.rs is executable; check 15 unchanged. The measure is the keeper's next unattended run of that procedure: screen.txt must end in 'walleye login:'. Research walleye-ramroot-b-a5-v5-console-loglevel-built.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-23

Needs
: build

Proof
: (1) rootfs v5: /etc/local.d/50-glass-prompt.start runs 'dmesg -n 3' (the console shows warnings and worse; the kernel log keeps everything) BEFORE the pkill of the tty1 getty; walleye-rootfs checks it (the line is there and comes before the pkill) and the rootfs rebuilds identical twice (new sha256); (2) B-a5 rebuilt on rootfs v5 (new sha256 in device.toml [images.b-a5], identical twice; the old ad91dcd7 stays only as history in images-display-ramroot); (3) procedures/alpine-login-on-the-glass-on-the-pixel-2.rs is executable on main (chmod +x; a keeper had to run it with rust-script); check 15 stays as it is (the prompt on the last non-blank row); (4) the keeper's unattended run then shows check 15 passing with screen.txt ending in 'walleye login:'; if a late line is still printed below it (a warning level line), the item says which and the fallback in the item walleye-display-alpine-getty-experiments applies (loglevel= on the command line is a header word, kernel-side); dry run, check --host, stand-in tests, clippy, fmt, review

Rank
: 1


<a id="walleye-rootfs-boots-check-17-accepts-norecovery"></a>
### Check 17 accepts what the kernel prints: /proc/mounts says norecovery for the card's noload mount; every reading the check parses is tested against the line the phone printed in the real runs

Status
: done

Note
: DONE 2026-11-23 (builder): mounts_are_read_only accepts ro with norecovery OR noload (still fails on rw, no ro, neither word, discard, other partition). tools/walleye-tries/fixtures/ holds runs 3 and 4's read.txt and evidence.txt copied byte for byte from ~/lab-material/walleye/rootfs-boots-20261123-054445 (run 3) and -062054 (run 4); the real_runs tests feed them to checks 15, 16, 17 through the procedure's own step functions: run 4's state passes, run 3's passes (its read.txt has no pid1 section, PID 1 is taken from its evidence.txt ps, said in the test); a captured state with the card rw, PID 1 = /init, the lower layer another partition, or no overlay fails with its reading in the error. 224 tests, fmt, clippy -D warnings, lpoco-attended check all ok. The image c3373d71 is not rebuilt.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-23

Needs
: build

Proof
: (1) tools/walleye-tries/src/rootfs_boot.rs (the check around line 380) accepts a ro mount with norecovery OR noload (ext4 prints norecovery in /proc/mounts for noload) and still fails on rw, on a missing ro, and on a different partition; (2) its stand-in test uses the line the phone really printed, verbatim: '/dev/sda22 /lower ext4 ro,relatime,norecovery 0 0' (run rootfs-boots-20261123-062054, research walleye-rootfs-boots-run-4-check-17-wants-noload-mounts-say-norecovery), no typed look-alike; (3) EVERY other reading check 17 parses (PID 1's exe/comm, the overlay line of / with its lowerdir/upperdir, the init's two log lines) is also tested against the real text from the evidence files of runs 3 and 4 (kept as fixtures in the stand-in, copied not retyped; the keeper's run folders are under ~/.cache/agent-build/ or the research material of PR 746 and 752: find them, say where in the proof's log); a reading with no real sample says so in the test; (4) the image c3373d71 is not rebuilt (the go until 2026-11-23T08:41:04+01:00 stays valid); dry run, check --host, stand-in tests, clippy, fmt, review (5) THE TOP COORDINATOR'S ADDITION (2026-11-23, after runs 3 and 4 both stopped on the checker): checks 15, 16 AND 17 together are run OFFLINE against the state runs 3 and 4 captured (their /proc/mounts, PID 1, dmesg, the init's log lines, the ssh evidence.txt): a host test feeds each captured run to the checks as they are in the procedure (not a copy of their logic) and the expected result is written down: run 4's state passes 15-17 (ro + norecovery accepted, PID 1 /sbin/init, overlay root), run 3's state passes them too now that the check reads the live state; a captured state with the mount rw, with PID 1 the initramfs init, or with the wrong partition fails, each with its reading in the log; nothing of the checks is judged only against a typed line. The next phone visit can then fail only on the phone.

Rank
: 1


<a id="walleye-install-ufs-root-display-boots-try"></a>
### Boot image U-d5 (UFS root plus display) from RAM once: the Alpine login on the glass and ssh over usb-network, the author's look

Status
: dropped

Note
: Dropped 2026-12-01 on the author's word (relayed verbatim by the Top): 'we dont work with "one-offs" images, we have no need to, dont we ? ... all we care about is the speciffic kernel work ... with ability to compose it into a working rolling base'. U-d5 retires unbooted; UFS reaches the phone as topic work on the base: walleye-ufs-topic-on-the-board, then walleye-ufs-on-the-base-stage-go (docs decision 2026-12-01-bringup-on-the-composed-base point 6).

Waits
: the author's go naming sha256 a45588272b11fed90d7d13e9ed0c3a00d1c2208b9758d01ed968587978582747 (the coordinator records it with ikb backlog-go under decision 2026-11-22-walleye-author-go-per-stage-not-per-step), and system_a written with rootfs v4 (procedures/install-rootfs-on-the-pixel-2.rs naming [images.alpine-rootfs-v4]; system_a holds v2 with the getty on tty0)

Blocked by
: walleye-install-rootfs-boots-try

About
: walleye-display-s6e3fa5

Opened
: 2026-11-23

Needs
: phone

Proof
: ssh login succeeds and the health suite runs on the root (docs step rootfs-boots) with the display signs read from the log (smmu_faults, rcg_warnings, dsi_110 all 0, 13 of 13 modules ok at 5 s); the bootchain read-back check passes again; the author's look: the login prompt on the glass

Rank
: 2

Witness
: person


<a id="walleye-install-stage2-init-booted-slot"></a>
### An init for stage 2: the boot partition's own slot is the root's slot (the stage 1 init refuses exactly that), and the way back to the bootloader from our kernel

Status
: done

Note
: Done 2026-11-23 (walleye-builder): init word walleye.booted-slot in both inits, 'handing over' before the moves, QEMU cases 12-14, gate test, dtb-pon-reboot-mode.sh. The images are NOT rebuilt here: the image with this init is the next build (the stage 2 command reads its init gate on it). Register value reaching the bootloader: item walleye-reboot-bootloader-from-linux-try.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-23

Needs
: build

Proof
: an init variant (or a command-line word) with its QEMU proof: booted as slot _a with root system_a it mounts system_a read-only and hands over; with the word absent it still refuses; the image's init gate of procedures/install-boot-on-the-pixel-2.rs passes on the image built with it; a dts with reboot-mode in the pon node builds and its test passes (whether the PON register value reaches the bootloader is for the keeper's try)

Rank
: 3


<a id="walleye-reboot-bootloader-from-linux-try"></a>
### Our kernel reaches the bootloader again by itself: reboot-mode in the pon node, tried from a RAM boot, so stage 2's way back is not a hand step

Status
: done

Note
: DONE 2026-11-23: rerun 7 (PR 814) reached the bootloader from our kernel with the RESTART2 tool; fastboot reboot then left the phone in fastboot for 240 s (not known yet why). Stage 2's go follows on walleye-install-flash-boot-run.

Blocked by
: walleye-reboot-reason-fix

About
: walleye-display-s6e3fa5

Opened
: 2026-11-23

Proof
: from a fastboot boot (nothing written) of an image whose board dts has reboot-mode in the pon node: over ssh 'reboot bootloader' and the phone appears in fastboot (fastboot devices) within 60 s; then 'fastboot reboot' and Android answers on adb (idle-android); the GPT, boot chain and both slots' flags read equal before and after; no flash, no set_active, no fastboot oem; the mode value and register written come from READING the Android kernel's reboot-reason write (qpnp-power-on / msm-poweroff restart reason for bootloader, PON_SOFT_RB_SPARE) and mainline's qcom-pon driver, kept in a research row, not guessed; a run that does not reach the bootloader ends with the way back by the normal reboot (Android) and the research says what was written

Rank
: 3


<a id="walleye-initramfs-root-say-before-the-moves"></a>
### The root init says 'handing over' BEFORE it moves /dev, /proc and /sys, so the line reaches the kernel log; the UFS-root image is rebuilt (new sha256) and its go names it

Status
: dropped

Note
: DROPPED 2026-11-23 (the coordinator): folded into item walleye-install-stage2-init-booted-slot, because stage 2 needs an init change anyway (it must mount the booted slot's own system partition) and the declared ufs-root image should change ONCE: the new init says 'handing over' before the moves AND mounts the booted slot's own partition on a bootloader boot. Stage 1 is proved on c3373d71 (all 26 steps, PR 759); check 17 reads the live state, so the log line is a nicety, not a gate. The Top Coordinator's step 2 after run 3 (2026-11-23): 'make the log line go out before the move', after step 1 (check 17 reads PID 1's exe and the / mount over ssh: item walleye-rootfs-boots-check-17-live-state). Order chosen by the coordinator: rerun 4 of the stage 1 boot goes on the CURRENT image c3373d71 as soon as step 1 lands (the go is open until 2026-11-23T08:41:04+01:00), because that image is already measured to hand over; this item then rebuilds the ufs-root image ONCE, before UFS try 2 and the merged UFS-plus-display image, so the declared sha does not change twice and every later go names the new one. A rerun on the new image is the next stage 1 proof under a new go, with the log line present.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-23

Proof
: build/initramfs-root/init: the 'handing over' say (and any later say) comes BEFORE mount --move /dev, /proc and /sys (today line 94 after the move at line 91, so say() writing /dev/kmsg is lost); its QEMU stand-in test fails first on an init whose line comes after the move and passes once it is before; the init still fails CLOSED without androidboot.slot_suffix; the image [images.ufs-root] is rebuilt, identical twice, the new sha256 declared in device.toml (the old c3373d71 stays only as history); the procedure's check 17 keeps reading the live state (PID 1, the overlay) AND now also the line; the rehearsal command passes for real; dry run, check --host, tests, clippy, fmt, review


<a id="walleye-install-stage2-boot-image"></a>
### The stage 2 boot image: the ufs-root image rebuilt with the new init (walleye.booted-slot, 'handing over' before the moves), declared in device.toml, so the stage 2 command's init gate passes on it

Status
: done

Note
: Built: sha256 e337de53 (BOOTED_SLOT=yes, root system_a), twice identical, 28 checks ok; [images.ufs-root-booted-slot] in device.toml; install-boot and its rehearsal name it; gate test, dry run 17/17, 247 tests, clippy, fmt, review no defects. The keeper runs the rehearsal for real, then the flash under the coordinator's go naming this sha256.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-23

Needs
: build

Proof
: build/build-ufs-root-image.sh (or its stage 2 variant, the builder decides and says why) builds the image with the init of PR 765: the command line carries walleye.booted-slot=<the slot it is flashed to> and walleye.root=system_<that slot> ONLY in the variant that is flashed (the RAM-boot variant of stage 1 keeps the old guard: no word, the other slot); kernel, dtb and ramdisk otherwise as c3373d71's (the kernel tree wt-k-ufsm topic/ufs-match-android), built twice identical, new sha256(s) declared in device.toml with a comment naming what differs from c3373d71 (which stays only as history); tests/host/ufs-off-image.sh still refuses the UFS-on image by design; procedures/rehearse-install-boot-on-the-pixel-2.rs passes its init gate and every non-flash step on it (the keeper runs the rehearsal for real later); dry run, check --host, tests, clippy, fmt, review

Rank
: 3


<a id="walleye-way-back-reboot-bootloader-first"></a>
### The way back of the stage 1 boot tries 'reboot bootloader' over ssh first, checks fastboot sees the phone, then fastboot reboot to Android; the forced way back stays as the fallback

Status
: done

Note
: Built: rootfs_boot.rs the_bootloader_is_tried (reboot bootloader over ssh, fastboot lists the phone within 60 s, current-slot said against the slot at the start, then the shared way back's fastboot reboot; else 'bootloader not reached' + what was seen and the forced reboots); once a run (bootloader-way-back.txt). 4 stand-in tests; fastboot getvar fixture copied from a recorded visit; 'fastboot devices' text never recorded: NOT KNOWN YET. Whether the pon node's mode-bootloader reaches the bootloader is measured by the keeper's next stage 1 run.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-23

Needs
: build

Proof
: procedures/rootfs-boots-on-the-pixel-2.rs (and tools/walleye-tries/src/rootfs_boot.rs): after the checks and the evidence reads, the way back runs 'reboot bootloader' over ssh, waits up to 60 s for fastboot to list the phone, reads fastboot getvar current-slot (equal to the slot read at the start), then fastboot reboot and waits for adb (Android on the same slot); if fastboot does not see the phone, the existing forced way back runs and the log says 'bootloader not reached' with what was seen; either way the post-run GPT, boot chain and slot flags are measured; stand-in tests for both outcomes use the text a phone printed (fixtures from run 5's out files and fastboot's own output as recorded by earlier fastboot visits in the keepers' logs, not typed); no fastboot set_active, flash, erase or oem; dry run, check --host, tests, clippy, fmt, review

Rank
: 3


<a id="walleye-try-ufs-match"></a>
### Try the matched UFS image once from slot b: read UFS_HW_VERSION and the PHY table line, probe only (replaces walleye-try-z13)

Status
: done

Note
: proven by run 10 (research walleye-ufs-try-2-run-10-unpinned-ramp-passes-at-hs-gear3): UFS_HW_VERSION 3.1.0, PHY table 3.1.0, link up HS_GEAR3 2 lanes under load, six LUNs, GPT equal, no purge

About
: walleye-first-fastboot-boot

Opened
: 2026-11-23

Needs
: phone

Proof
: the image's own dmesg: UFS_HW_VERSION line, PHY table line, link up HS-G3 2 lanes, LUNs listed, no purge

Rank
: 1

Witness
: person


<a id="walleye-ufs-try-2-run-1-gpt-equal"></a>
### UFS try 2 run 1: is the card's GPT unchanged? Read it again from Android as root and compare with the hash the run took before

Status
: done

Note
: proven by research walleye-ufs-try-2-run-1-gpt-equal-result: EQUAL (2de02f2b...57cb both times), boot chain read-back check pass

About
: walleye-display-s6e3fa5

Opened
: 2026-11-23

Needs
: phone

Proof
: from Android (adb root, read only, nothing written): sha256 of sda's GPT read the way the procedure ufs-matched-image-on-the-pixel-2 reads it equals 2de02f2b...57cb (the full value is in the run's log ufs-try2.log, build area of the keeper, and in research walleye-ufs-try-2-stopped-at-step-16-gear-g3-under-load); tests/host/bootchain-readback.sh equal against the stored set; both slots' flags unchanged; the result is one research row that says EQUAL or NOT EQUAL with both hashes; the phone stays on Android

Rank
: 1


<a id="walleye-ufs-try-2-sample-step"></a>
### UFS try 2: the step that samples the gear after the load answers: find why the sample command was silent for 10 s and give the step a timeout that fits, then the 2 s-after reading, the GPT hash-equal and no-purge checks run

Status
: done

Note
: landed with the research walleye-ufs-try-2-sample-silent-cause; a second run needs the coordinator's reopened go on walleye-try-ufs-match

About
: walleye-display-s6e3fa5

Opened
: 2026-11-23

Needs
: build

Proof
: from the keeper's log of run 1 (ufs-try2.log, build area; research walleye-ufs-try-2-stopped-at-step-16-gear-g3-under-load) the builder says WHY the sample command (cat /tmp/load.done plus the sysfs loop over ssh) was not answered in 10 s: still loading, ssh starved by the load, or the command itself; the step then has a timeout that fits that cause (not just a bigger number), the stand-in test uses the text the phone printed in that log, checks 16-19 (sample under load, 2 s after idle, GPT hash equal, no purge) are reachable in the stand-in and in the dry run (23 steps); the image 461077869fb2 and the go item are NOT changed; dry run, check --host, tests, clippy, fmt, review

Rank
: 2


<a id="walleye-reboot-reason-bootloader-read"></a>
### Why 'reboot bootloader' over ssh did not reach fastboot on our kernel (rerun 6): what Android's kernel writes so the bootloader stops in fastboot, and whether our kernel and device tree do the same

Status
: done

Note
: The Top Coordinator's order after rerun 6 (PR 781: 26 of 26 passed, 'reboot bootloader' never reached fastboot, the forced way back worked, phone on Android b, nothing flashed): research BEFORE any phone time. The likely cause is the reboot reason. Android's kernel tells the bootloader to stop in fastboot by writing a reboot reason; on msm8998 a magic value in IMEM restart_reason and/or the PMIC PON soft-reboot register, via the qcom reboot-mode and pon drivers. Check whether our kernel and device tree do the same. Record with sources from Android's kernel for walleye.

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: research

Proof
: a research row with sources (Android's own kernel for walleye, the wahoo msm-4.4 tree on android.googlesource.com: drivers/power/reset/msm-poweroff.c and its dts, qpnp-power-on, the msm8998 dtsi; mainline's drivers/power/reset/qcom-pon.c, reboot-mode.c, syscon-reboot-mode.c, psci/reset paths; the bootloader as far as it is open or described by earlier research walleye-install-stage2-android-verdict) that answers, each with the line it rests on: (1) what Android writes for 'reboot bootloader' on walleye: the IMEM restart_reason word (magic value and address) and/or the PMIC PON soft-reboot register (register, bits, value), and which of them the bootloader reads; (2) which driver does the restart on OUR kernel (PSCI system reset, pshold, PMIC), and whether a reboot-mode driver runs BEFORE that reset (reboot_mode notifier order); (3) what our kernel and dtb carry today: the pon node's mode-bootloader = <2> (research walleye-pon-reboot-mode-already-in-the-board-dtb), CONFIG_REBOOT_MODE, CONFIG_POWER_RESET_QCOM_PON, a syscon-reboot-mode node on the IMEM (none today?), the msm8998 IMEM node; (4) what the phone printed: from the kept logs of rerun 6 (bootloader-way-back.txt, the evidence reads) what the kernel said on 'reboot bootloader'; (5) the smallest change that makes the bootloader stop (dts node and/or config), with the line in Android's tree that shows the same write; (6) what is NOT KNOWN YET, named. No phone, nothing written; the finding ends with the fix as a builder item (walleye-reboot-reason-fix) whose offline check reads text the phone printed, then one RAM-boot try

Rank
: 1


<a id="walleye-stage2-forced-way-back-argument"></a>
### Can stage 2 be made safe on the forced way back alone? The argument, every failure branch, and the bootloader's own A/B boot-count fallback, for the Top Coordinator to read before any stage 2 go

Status
: done

Note
: Argument written: research walleye-stage2-forced-way-back-argument-finding. Recommendation: not on the forced way back alone; after the rehearsal and one restart2 try; residual cost a hand, not a brick. Go stays closed.

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: research

Proof
: a research row (the argument, not a go) that says, with sources (research walleye-install-stage2-android-verdict, the open ABL/bootloader description, Android's A/B boot control: slot-retry-count, slot-unbootable, slot-successful, set_active resetting the retry count) and, where it can be, readings of the phone itself (fastboot getvar slot-retry-count:a/b, slot-successful, slot-unbootable on slots a and b, read only): (1) what the FORCED way back is today (the lab's power-cycle path that ran in rerun 6) and what it does after stage 2 has set_active a: which slot the bootloader boots, and whether Android comes back without any step by hand; (2) whether the A/B retry counter is such a way back by itself: our kernel never marks the slot successful, the bootloader decrements the counter on each boot of an unsuccessful slot and falls back to the other slot at zero: how many boots, how long, what the phone shows meanwhile, and which getvar proves the counter before it is relied on; (3) every failure branch of stage 2 and its way back: boot_a written wrong (read-back differs), set_active fails, our kernel hangs before ssh, our kernel boots but ssh does not answer, ssh answers and the run completes, the forced reboot loop; for each: what restores Android with no hand and no bootloader mode, or what exactly would need a hand; (4) what is NOT KNOWN YET, named, and the smallest read-only try that would make it known; (5) a recommendation: stage 2 on the forced way back alone, or only after the reboot reason works, and why. Nothing is run on the phone beyond read-only fastboot getvars by a keeper if the research asks for them as a phone item

Rank
: 2


<a id="walleye-slpi-carveout-read"></a>
### The SLPI memory carve-out settled from the vendor dtb and the SLPI firmware header: 0x94b00000/7 MiB or 0x94c00000/15 MiB, and what remoteproc_slpi needs in our dtb

Status
: done

Note
: Answered 2026-11-23: 15 MiB at 0x94c00000; see research walleye-slpi-carveout-answer

About
: sensors

Opened
: 2026-11-23

Needs
: research

Proof
: a research row with sources: the vendor (Android) dtb's SLPI reserved-memory node and the remoteproc/pil node (addresses, sizes, firmware-name, memory-region, the SMMU/IOMMU and smem users), the SLPI firmware's own header (the ELF program headers or the mdt/b00 of the phone's slpi image read on the lab machine from ~/lab-material, never git) with the load address and size, mainline's qcom,msm8998-slpi-pas bindings and the sdm845/msm8998 dts that carry the node; the answer: which carve-out the firmware was linked for, the exact dts nodes our board needs (reserved-memory, remoteproc, the qrtr/glink-edge, the smp2p-slpi), the firmware files and where they sit in the rootfs, and what is NOT KNOWN YET; no phone, nothing written, the firmware stays out of git (mode 600/700)

Rank
: 3


<a id="walleye-reboot-reason-restart2-tool"></a>
### A static reboot-with-command tool in the rootfs (LINUX_REBOOT_CMD_RESTART2 'bootloader'), used by the stage 1 way back

Status
: done

Note
: Done 2026-11-23: tools/walleye-reboot (reboot(2) RESTART2, allow-list: bootloader only; an unknown flag stops the run), reproducible static aarch64 build (build/build-reboot-bin.sh; device.toml [images.walleye-reboot] sha256 fd73925b...), and the stage 1 way back sends it over ssh into the phone's /tmp (tmpfs, nothing touches the card) and runs it there; the sha256 is checked before it is sent. In NO image and not in the rootfs: images c3373d71 (stage 1) and e337de53 (stage 2) and the rootfs are unchanged, so the ONE RAM try is a plain stage 1 run on c3373d71. Proof: tests/host/walleye-reboot-restart2.sh passes. Rootfs install (rootfs v6) is a later separate item. Next: walleye-reboot-bootloader-from-linux-try (keeper).

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: build

Proof
: an offline host check that the tool passes the string given to reboot(2) (stand-in syscall), that the rootfs contains it, and that the procedure's way back calls it; then item walleye-reboot-bootloader-from-linux-try

Rank
: 1


<a id="walleye-reboot-reason-fix"></a>
### The fix for the reboot reason: the restart2 tool first; the IMEM syscon node and warm reset only if one RAM-boot try still misses

Status
: dropped

Note
: DROPPED 2026-12-23 by walleye-builder under item walleye-lab-cleanup (the Top Coordinator's go of 2026-12-23 on that item; research walleye-lab-inventory, group own-ufs-root-stage2: the lab's own stage 2 root went out of the lab in this landing, replaced by osfact's step 2 with proven-4-lease). Moot: it was to come back only if the one RAM try of the RESTART2 tool missed, and research walleye-rootfs-boots-run-7-bootloader-reached-android-late has RESTART2 reaching the bootloader. The IMEM syscon node and the warm reset were never built or tried: NOT MEASURED. | Narrowed by decision 2026-11-23-walleye-reboot-reason-send-the-string-first: step 2, only if the try with the tool misses. IMEM 0x146bf000 offset 0x65c value 0x77665500. | 2026-11-23: OFF the build queue: only if the ONE RAM try of the RESTART2 tool (rerun 7 under walleye-install-rootfs-boots-try) misses; then the IMEM syscon node and the warm reset come back as a builder item.

Blocked by
: walleye-reboot-reason-restart2-tool

About
: walleye-bootimage

Opened
: 2026-11-23

Proof
: unchanged: offline check on rerun 6 text and the new image, image built twice identical, then the one try

Rank
: 2


<a id="walleye-ufs-try-2-run-2-gpt-equal"></a>
### UFS try 2 run 2: is the card's GPT unchanged? Read it again from Android as root and compare with the hash the run took before

Status
: done

Note
: proven by research walleye-ufs-try-2-run-2-gpt-equal-result: EQUAL (2de02f2b...57cb both times), boot chain read-back check pass

About
: walleye-display-s6e3fa5

Opened
: 2026-11-23

Needs
: phone

Proof
: from Android (adb root, read only, nothing written): sha256 of sda's GPT read the way procedures/ufs-matched-image-on-the-pixel-2.rs reads it equals 2de02f2bb790342885ebb3d70683d3db6d0cf70ead73a4b3cf738ca9b4cd57cb (the hash the run took before, research walleye-ufs-try-2-run-2-stopped-at-step-16-shell-silent-under-load); tests/host/bootchain-readback.sh equal against the stored set; both slots' flags unchanged; one research row that says EQUAL or NOT EQUAL with both hashes; the phone stays on Android

Rank
: 1


<a id="walleye-ufs-try-2-silent-under-load"></a>
### UFS try 2: the shell goes silent while the 4 GiB read runs; wait for it to come back instead of stopping at 10 s, and keep the load from starving the gadget, so the 2 s-after reading and the GPT hash-equal check can run

Status
: done

Note
: Landed: a silent state read is a reading, shell reopened, wait to load_limit+60 s; load_mb 2048. Proof by stand-in test a_silent_shell_during_the_read_is_a_reading_and_the_wait_goes_on_a_fresh_shell (260 tests, clippy, fmt, dry run 23 steps, check --host ok). Try 3 only on the keeper's go; what the phone does is not known yet.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-23

Needs
: build

Proof
: from the keeper's logs of run 1 and run 2 (~/.cache/agent-build/86c262/ufs-try2-run-2.log and the run 1 log ufs-try2.log, copied into research material by the keeper or read in place): the procedure (procedures/ufs-matched-image-on-the-pixel-2.rs and tools/walleye-tries) treats a silent shell DURING the bounded read as a reading (kept with its time) and waits for the shell to answer again until the read's own limit (load_limit 60 s) plus a margin before it stops; then reads the gear 2 s after the load (idle clock scale-down), hashes the GPT again and runs the no-purge check; the load is also made lighter if that is what keeps the usb gadget alive (a smaller load_mb, nice or ionice on the read, one reader): the builder says from the logs which, with the line it rests on; the stand-in test uses the lines the phone printed in those two logs; image 461077869fb2 and the go item untouched; dry run (23 steps), check --host, tests, clippy, fmt, review

Rank
: 2


<a id="walleye-install-flash-boot-rehearsal"></a>
### The stage 2 rehearsal for real: every step of the stage 2 command but the flash, the set_active, the new slot's boot and the switch back; nothing is written

Status
: done

Note
: proven by procedures/rehearse-install-boot-on-the-pixel-2.rs: all 17 steps passed 2026-11-23 (research walleye-install-boot-rehearsal-passed); needed two checker fixes (avbtool boot.img name, per-header GPT entry count)

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: phone

Proof
: procedures/rehearse-install-boot-on-the-pixel-2.rs run by a keeper against the phone on Android (no go needed, nothing written, no fastboot flash, set_active, erase, oem or reboot verb): its checks pass: the slot Android runs from read by adb AND fastboot and equal (b), the declared image [images.ufs-root-booted-slot] (sha256 e337de53446aa98e4795e214648427e22b467b3ab39f2d208e201951ff4098f1) checked with its init gate (walleye.booted-slot, root system_a = the slot it would be flashed to), the allow-list names exactly boot_a, the slot flags and both GPT LUN headers read and kept, the stored boot chain read back equal; the log and its first-time text (what fastboot printed for getvar slot-*) kept in a research row's material, so the later stage 2 run has text a phone printed; one research row says what each read printed; the phone stays on Android

Rank
: 2


<a id="walleye-lpoco-attended-0-44-procedures"></a>
### The procedures meet lpoco-attended 0.44.x: PR 790 (rhizoid bump 0.41.0 to 0.44.3) lands, with every procedure still proving itself

Status
: dropped

Note
: DROPPED 2026-11-23 (the coordinator): orchestration fixed it and landed PR 790 (3823d03): the cause was that the 13 procedures' //! headers and check.yml's cargo install still named lpoco-attended 0.41.0 while tools/walleye-tries moved to 0.44.3, so each procedure linked two copies and procedure() and the steps never met; all 13 headers are now on lpoco-attended-v0.44.3 (read back from main, same tag as tools/walleye-tries/Cargo.toml). For builders: a procedure's header stays on the same tag as walleye-tries (docs item attended-pin-is-one-pin will make it one pin). | From orchestration (2026-11-23): PR 790 is a rhizoid bump of the lpoco-attended pin in tools/walleye-tries (the only way a pin moves, decision 2026-11-23-pins-stay-with-their-readers); its check fails with the panic above. A procedure that keepers run on the phone must be unchanged in what it does; a keeper does not run on a half-bumped tree (keepers work from worktrees of main, so the branch does not touch a run). Not urgent for the phone path: after the kernel items and the reboot-reason tool.

About
: walleye-bootimage

Opened
: 2026-11-23

Proof
: on the bump branch rhizoid/bump/lpoco-attended-0.44.3 (google-walleye-lab PR 790; push the fix there, do not make a second pin PR): the CI check 'the attended tries prove themselves' passes; the cause is read first from lab-tools' changelog/source between 0.41.0 and 0.44.3 (the panic is 'lpoco-attended: call procedure(name, device) before the first step', attended/src/lib.rs:217: touch-events-on-z21 and ufs-matched-image-on-the-pixel-2 reach a step before procedure(name, device); say if 0.41.0 behaves the same or whether 0.4x moved the requirement, and if it is a lab-tools regression say so with the line and stop for orchestration); every one of the 13 procedures/*.rs still dry-runs (step counts equal to today's: rootfs-boots 26, install-boot 17 in the rehearsal, ufs-matched 23, alpine-login 22, install-rootfs 16), tools/walleye-tries' tests, clippy, fmt pass; NO behavior of a phone run changes (gates, go reads, way backs, timeouts): the diff of the procedures is the API move only, said in the PR; no procedure is run against the phone by the builder; review


<a id="walleye-slpi-carveout-dts"></a>
### The SLPI carve-out in our dts and an image that boots remoteproc_slpi with the phone's own firmware, UFS off: the layout of decision 2026-11-23-walleye-slpi-carveout-running-layout, tested offline, then the keeper's try

Status
: done

Note
: DONE 2026-11-25: the dts (stage 1) and the UFS-off image slpi (stage 2, item walleye-slpi-image-kernel-pas) are built and pass their host tests; the keeper's try is walleye-slpi-boot-qrtr.

Blocked by
: walleye-slpi-image-kernel-pas

About
: sensors

Opened
: 2026-11-23

Needs
: build

Proof
: (1) dt/msm8998-google-walleye.dts: slpi_mem 0x94c00000 size 0xf00000; mba_mem 0x94500000/0x200000; venus_mem 0x94700000/0x500000; ipa_fw_mem, ipa_gsi_mem, gpu_mem, wlan_msa_mem deleted and the phone's 0x95b00000/0x100000 ipa/gpu block added; remoteproc_slpi enabled with firmware-name qcom/msm8998/google/walleye/slpi_v2.mdt; (2) a host test on the built dtb (fdtdump or dtc -I dtb, like tests/host/dtb-display-reset.sh): no two reserved-memory regions overlap, each is inside the DRAM the board dts declares, the SLPI block is 15 MiB, and the names and addresses equal the research's table of the phone's running fdt (keep the phone's own text as the fixture where it is not secret: the dtbo's reserved-memory nodes); (3) the remoteproc reg question (mainline 0x5800000 or vendor 0x5c00000) is answered in the dts with the line it rests on or left as NOT KNOWN YET with the smallest try; (4) a UFS-OFF test image (the UFS-off gate stays: tests/host/ufs-off-image.sh) whose ramdisk carries slpi_v2.mdt and .b00-.b14 copied at image build from ~/lab-material/walleye (vendor_a), mode 600/700, NEVER git, and the tools the health test needs (tests/health/base/slpi-sensor-service.sh: qrtr, pd-mapper from the rootfs build, rmtfs if the research says so); built twice identical, declared in device.toml; the rest of the display/boot words as the latest UFS-off image's; dry run, check --host, tests, clippy, fmt, review; the keeper's try is then item walleye-slpi-boot-qrtr (one command, nothing written, firmware only in RAM)

Rank
: 4


<a id="walleye-attended-pin-is-one-pin"></a>
### walleye's lpoco-attended is one pin: the 13 procedures take it from tools/walleye-tries by path (re-exported) and CI runs the CLI that crate builds, so the Cargo tag is the lab's only copy

Status
: done

Note
: Done 2026-11-23: walleye_tries re-exports lpoco_attended; the 13 procedures use walleye_tries::lpoco_attended (the //! header line gone, nothing else changed); check.yml installs the CLI at the --rev cargo metadata reads from walleye-tries' lock (the CLI is a bin of lab-tools' lpoco-attended package, so 'cargo run' on walleye-tries cannot build it). grep for the tag finds Cargo.toml/Cargo.lock only (plus history in data/ and docs/). lpoco-attended check: 13 procedures ok; walleye-tries tests, clippy, fmt pass. Code first built by an earlier builder run (branch builder/attended-pin-is-one-pin, never landed), rebased here.

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: build

Proof
: (1) each procedures/*.rs takes lpoco-attended from the steps crate (tools/walleye-tries, by path, re-exported: no tag in any //! header); (2) .github/workflows/check.yml installs/runs the lpoco-attended CLI that tools/walleye-tries builds (cargo run --manifest-path tools/walleye-tries/Cargo.toml -- check ...), no 'cargo install --tag' line; (3) grep for the tag 'lpoco-attended-v' in the repo finds only tools/walleye-tries/Cargo.toml and Cargo.lock; (4) every one of the 13 procedures still dry-runs with today's step counts (rootfs-boots 26, install-boot 17 rehearsal, ufs-matched 23, alpine-login 22, install-rootfs 16) and the checks pass; NO phone-run behavior changes (gates, go reads, way backs, timeouts): the diff of the procedures is where the dependency comes from, said in the PR; no procedure is run against the phone by the builder; dry run, check --host, tests, clippy, fmt, review (0) FIRST, from orchestration (2026-11-23): a .gitattributes at the repo root with the two lines 'data/** rhizoid-records' and 'docs/** rhizoid-records', so rhizoid 0.3.7 reads the backlog's quoted tags as history, not as pin copies; only the real copies in procedures/*.rs and .github/workflows/check.yml stay until (1) and (2) are done; rhizoid status then shows no second copy.

Rank
: 2


<a id="walleye-install-rootfs-boots-try"></a>
### Boot the UFS-root image from RAM once and log in over usb-network: the docs step rootfs-boots

Status
: done

Note
: capture run landed; go used by run 1

About
: walleye-display-s6e3fa5

Opened
: 2026-11-23

Proof
: ssh login succeeds and the health suite runs on the root (docs step rootfs-boots); the bootchain read-back check passes again against the stored set

Rank
: 1

Witness
: person

Go until
: 2026-11-25T04:53:34+01:00


<a id="walleye-install-stage2-way-back-restart2"></a>
### Stage 2's way back reaches the bootloader with the RESTART2 tool, as stage 1's does: the same code path, tested against the text rerun 7 printed, so the run never ends in a hand step

Status
: done

Note
: Landed 2026-11-23: switch_back calls the one function of tools/walleye-tries/src/reboot_tool.rs that stage 1 uses (sha256 check, push to /tmp, run --command bootloader); the tool's sha256 is also checked in the stored-set step before the flash; to_bootloader names the tool and must equal its command; a failure after the bootloader is reached carries the hand command; lab.way_back prints which leg ran (it is the lab's shared way back: android already / fastboot reboot then Android within back_wait / the image shell's reboot -f and sysrq; the keeper's after-stop run of it is the one that brought Android home in rerun 7, cause of fastboot reboot staying in fastboot NOT KNOWN YET). Host-side proof: 268 tests, clippy, fmt, 13 procedures dry-run ok, rehearsal 17 steps; nothing run on the phone. The go is the coordinator's.

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: build

Proof
: (1) tools/walleye-tries/src/flash_boot.rs switch_back (today: ssh of device.toml [procedures.install-boot-on-the-pixel-2] to_bootloader = 'reboot bootloader', which busybox turns into reboot(RB_AUTOBOOT): it would end in hand_step() exactly as rerun 6 did) uses the SAME way as stage 1's way back (PR 809): check the sha256 of tools/walleye-reboot's static binary ([images.walleye-reboot]), push it over ssh into /tmp, run it there (it passes only 'bootloader' to reboot(2) RESTART2), wait for fastboot to list the phone, read current-slot; one shared function, not a copy; the to_bootloader line of device.toml names the tool, not busybox's reboot; (2) then 'fastboot set_active <Android's slot>' as before and the way back's last leg: 'fastboot reboot' and Android back; BECAUSE rerun 7 (research walleye-rootfs-boots-run-7-bootloader-reached-android-late) found that fastboot reboot left the phone in fastboot for 240 s (cause NOT KNOWN YET), the last leg is the lab's SAME after-stop way back that brought Android home in rerun 7 (read in lab-tools or the keeper's log what it does and say it), with a bounded wait, and the log says which leg ran; (3) offline: the stand-in tests use the text rerun 7 printed (the fastboot listing, bootloader-way-back.txt) as fixtures, copied from the research material, not typed; a test where the tool will not run (noexec /tmp) ends in hand_step with the exact command, a test where fastboot lists the phone passes the switch; (4) the rehearsal command and the dry run (17 and the run's steps) still pass; nothing is run against the phone by the builder; dry run, check --host, tests, clippy, fmt, review

Rank
: 1


<a id="walleye-install-flash-boot-rehearsal-2"></a>
### The stage 2 rehearsal again for real, after PR 817 changed the way back: every step but the flash, the set_active, the new slot's boot and the switch back; nothing is written

Status
: done

Note
: proven by rehearse-install-boot-on-the-pixel-2.rs, 17 of 17, nothing written (research walleye-install-boot-rehearsal-2-passed). Next: the coordinator opens the stage 2 go on walleye-install-flash-boot-run for e337de53

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: phone

Proof
: procedures/rehearse-install-boot-on-the-pixel-2.rs run by a keeper against the phone on Android (no go needed, nothing written; no fastboot flash, set_active, erase, oem or reboot verb): all its steps pass on the code of PR 817 (the walleye-reboot tool's sha256 checked in the stored-set step, to_bootloader exactly '/tmp/walleye-reboot --command bootloader', the shared reboot_tool.rs); rust-script --force after a walleye-tries change; the log says what each read printed, kept as research material; the phone stays on Android slot b; NOT a go: it is the bar before the coordinator opens the stage 2 go (rule of the Top Coordinator after rerun 7)

Rank
: 2


<a id="walleye-ufs-silent-under-load-cause"></a>
### Why the phone's shell and usb network go silent under a sustained read of the card, and not for the first 7 or 8 samples: the cause on the phone's side, from sources and from a small falsifiable try

Status
: done

Note
: ANSWERED: the silence of runs 1 to 3 and 8 was the matched image's own self-reboot at 180 s (init-z14: 90 petter beats then reboot -f), reached because the procedure's idle-link read waited 170 s (research walleye-ufs-180s-read, PR 979; fix PR 980). With the load started at uptime ~15 s a pinned 1 GiB read ends in 19 s rc=0, shell answering (run 9, PR 982). NOT KNOWN YET: a sustained UNPINNED read at HS_GEAR3 (what the installed system will run): item walleye-ufs-unpinned-ramp-try.

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: research

Proof
: a research row with sources (Android's msm-4.4 ufs-qcom / ufshcd / clock scaling for walleye, mainline drivers/ufs/host/ufs-qcom.c and core/ufshcd.c: devfreq clock scaling, the gear switch HS_G1 to HS_G3 under load, the UIC command timeouts, the IRQ and threaded completion paths, interrupt affinity vs the dwc3 usb gadget, the host's completion workqueue) and the three runs' logs (the run logs ~/lab-material/walleye/ufs-try2*.log; the phone printed nothing after the samples, so what is NOT KNOWN YET is named) that ranks the candidate causes, each with the line it rests on: (a) the gear switch to HS_G3 or the clock scale-up hangs the link or the host under load; (b) the completion interrupt storm starves the usb gadget's CPU; (c) a bounded memory/page-cache effect of O_DIRECT; (d) the usb network's own bulk path; and ends in ONE falsifiable try that needs no new risk: a read-only RAM-boot try with the SAME image whose load is ramped (64, 256, 1024 MiB) with the shell polled every second AND the kernel log kept off the phone's network (pstore/ramoops if the ramoops-after-unlock item says it survives, or a log written before each step), and with clock scaling pinned low (devfreq governor) as the one changed variable; no writes, no flash

Rank
: 3


<a id="walleye-transport-real-phone-run"></a>
### The declared transports on the real Pixel 2 (lab-tools' docs item transport-real-phone-run): reboot to the bootloader per transport, Phone::at with the declared addr, the adb serial equal to adb's

Status
: done

Note
: proven by procedures/transport-on-the-pixel-2.rs 12/12 on Android b, research walleye-transport-real-phone-run-passed

Blocked by
: walleye-transport-procedure

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: phone

Proof
: procedures/transport-on-the-pixel-2.rs run by the keeper on Android b: transport.txt kept, one research row with the texts, phone ends on Android b

Rank
: 5


<a id="walleye-ufs-silent-ramped-pinned-try"></a>
### UFS silent-under-load: the ramped, pinned-low read-only try (same image)

Status
: done

Note
: DONE by run 9 (keeper local_6a1fcac5, PR 982): the pinned read-only ramp passed all 24 steps, 64, 256 and 1024 MiB rc=0 with the shell answering every poll at HS_GEAR1 and 100 MHz, finished by uptime 19 s against the deadline 181.7 s, GPT equal (6cd7e48c), nothing written.

Blocked by
: walleye-ufs-procedure-fits-the-180s

About
: walleye-ufs-match-android-z

Opened
: 2026-11-23

Proof
: tests/health/base/ufs-sustained-read.sh passes: a 1024 MiB O_DIRECT read of sda finishes with the shell answering every second, or the first silent step and its gear and clock are recorded as a research row

Rank
: 3


<a id="walleye-install-flash-boot-run"></a>
### Run stage 2 once: install-boot-on-the-pixel-2.rs under the coordinator's go (flash boot_<other>, set_active, observe, set_active back)

Status
: done

Note
: proven by run 12 (2026-11-23): all 29 steps passed with production image b74af863; research walleye-stage2-run12-production-image-all-29-passed

Blocked by
: walleye-stage2-pstore-first-on-fallback

About
: walleye-display-s6e3fa5

Opened
: 2026-11-23

Needs
: phone

Proof
: the one command passes every step: the boot of the new slot from the card on ssh, the GPT changed only by the slot switch, the way back set_active, the phone on Android, the boot chain as stored

Rank
: 1

Witness
: person

Go until
: 2026-11-24T00:00:45+01:00


<a id="walleye-fastboot-reboot-stays-in-fastboot"></a>
### Why 'fastboot reboot' left the phone in fastboot for 240 s after our kernel reached the bootloader by RESTART2 (rerun 7), and what the reliable last leg of the way back is

Status
: done

Note
: Answered 2026-11-23 by research walleye-fastboot-reboot-stays-in-fastboot-causes-ranked; the try is item walleye-fastboot-reboot-twice-timed-try

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: research

Proof
: a research row with sources (Google's wahoo bootloader behaviour as far as it is open or described: the reboot-reason register's life (PMIC PON soft-reboot spare / IMEM restart_reason: who clears it, when), fastboot reboot vs fastboot continue vs reboot-bootloader semantics, A/B slot state after a RAM-boot or a stage 2 slot switch, lk/abl sources for walleye if present) and the kept texts of rerun 7 (PR 814: the fastboot listing, bootloader-way-back.txt, the times: fastboot reboot at 10:21:16, Android up about 10:34 by the after-stop way back; what that way back did) and of the stage 2 run's way back (the keeper's material, when it ran) that ranks the causes: (a) the reboot reason our RESTART2 wrote persists and sends every following reset back to fastboot until something clears it; (b) fastboot reboot on this bootloader re-enters fastboot after a bootloader-requested entry; (c) slot or retry state (b successful yes, retry 0) sends it to fastboot; (d) a USB or timing effect; and ends in the smallest read-only or RAM-only try that tells them apart (for example the same excursion with fastboot continue, or with the PMIC reason read before and after: the mode registers are readable from our kernel), plus the way back's last leg that is known to work (what the after-stop way back did, in words)

Rank
: 3


<a id="walleye-ufs-silent-ramped-pinned-build"></a>
### UFS try: the procedure change for the ramped, pinned-low read: tools/walleye-tries load.rs ramps 64/256/1024 MiB with a RAM log line before each step, devfreq powersave pinned first, the PON reason read on the way back, and the failing check tests/health/base/ufs-sustained-read.sh

Status
: done

Note
: Built 2026-11-23: load.rs ramps ramp_mb 64/256/1024 (device.toml); devfreq 1da4000.ufshc governor pinned to powersave first (no node or no powersave: stops before any load); RAM log /tmp/ramp.log line before and after each step; shell polled every second; the first silent step (a silent poll, a gear read held 3 s or more, a hang-up, an unanswered start) is kept in ramp-result.txt, not an error, and the ramp stops there; after it the gear/GPT-after steps say not known yet so the run reaches the hold release, the way back and the PON read (pon-reason.txt, adb, read only). Procedure 23 -> 25 steps. tests/health/base/ufs-sustained-read.sh is the ramped check with a 1 s heartbeat. Fixtures: run 3's gear-load/gear-before as the phone printed them; governor texts in the tests are ASSUMED (no governor read has come from the phone yet). 281 tests, clippy, fmt, dry run, check --host, programmer review. NOT run on the phone: the keeper's try waits for the coordinator's go on walleye-try-ufs-match (image 461077869fb2 unchanged). Not done: a second RAM-log read after the shell returns from a silence (it is read once, at once, on a fresh shell).

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: build

Proof
: from decision 2026-11-23-walleye-ufs-silent-one-ramped-pinned-try and research walleye-ufs-silent-under-load-causes-ranked (PRs 824, 826): (1) tools/walleye-tries/src/ufs/load.rs (and procedures/ufs-matched-image-on-the-pixel-2.rs only as far as its steps need): the bounded read becomes a ramp 64, 256, 1024 MiB with the shell polled every second; before each step the phone writes one line to a RAM log (a file in /tmp the lab reads at once, then after a silence from the way back), the devfreq governor of /sys/class/devfreq/1da4000.ufshc is set to powersave FIRST (verify the node and governor_powersave exist; if not, the step says so and the run stops before any load), the first silent step with its gear and clock is kept as a result, not an error; the PON reason registers read on the way back (the reboot-mode/PON text, read only); (2) tests/health/base/ufs-sustained-read.sh is the failing check that passes when a 1024 MiB O_DIRECT read of sda finishes with the shell answering every second, or records the first silent step; (3) stand-in tests use the text the phone printed in run 3's log (~/lab-material/walleye/ufs-try2-run3.log; runs 1 and 2 logs are missing) as fixtures; (4) the image 461077869fb2 and its go item are unchanged; dry run (the step count says what it is), check --host, tests, clippy, fmt, review; the builder runs nothing on the phone

Rank
: 3


<a id="walleye-stage2-flash-resets-flags-source"></a>
### Is it the bootloader's documented behaviour that fastboot flash of a slot's boot partition resets that slot's tries and successful bit? Sources, and what rerun 7 and the stage 2 run 1 material agree on

Status
: done

Note
: Documented by AOSP's A/B bootloader spec; run 1 matches set_active's flags. Research walleye-stage2-flash-resets-flags-documented.

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: research

Proof
: a research row with sources and lines: AOSP's boot_control HAL (hardware/interfaces/boot, system/extras or bootable/recovery's boot_control and the bootloader message / boot-control spec: setSlotAsUnbootable, setActiveBootSlot, markBootSuccessful and what a bootloader does when a slot's partitions are flashed), the Qualcomm/Google bootloader's behaviour as far as it is open (the A/B slot attribute bits: priority, tries remaining, successful boot, unbootable), Android's own update_engine sequence (the OTA marks a slot unbootable before writing it) and our two phones' printed text: stage 2 run 1 (research walleye-stage2-run-1-flash-resets-the-other-slots-flags: slot-retry-count:a 0 to 1, slot-successful:a yes to no, b unchanged) against rerun 7's and the first fastboot-boot's material (research walleye-first-fastboot-boot: after set_active X: priority 3, successful no, unbootable no, retry 1): do they agree, is the state after the flash the same as after set_active X; ends with a plain sentence: documented, or observed only

Rank
: 1


<a id="walleye-stage2-run-1-gpt-after-flash"></a>
### Stage 2 run 1: what exactly changed in the GPT when fastboot flash boot_a reset slot a's flags? Read it again from Android and compare with the run's GPT read before the flash

Status
: done

Note
: proven by research walleye-stage2-run-1-gpt-after-flash-finding: only sda boot_a attribute byte and its CRCs differ; other five disks equal; chain equal; phone on Android slot b

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: phone

Proof
: from Android (adb root, read only, nothing written, no fastboot verb): the six disks' GPTs read whole the way the stage 2 command reads them, compared with the run's own gpt-before.txt (kept by the run in the keeper's build area or in research material) with the stage 2 switch checker's byte classes: every differing byte listed with its disk, offset and class (the boot_a/slot-a entry's attribute bits (priority, tries, successful, unbootable), another entry's bytes, the entry-array CRC, the header CRC, the backup header and entries): the verdict says whether ONLY slot a's attribute bits (and the CRCs they imply) differ and everything else is byte for byte equal; says whether 'GPT kept' in the run's record meant the table, the attributes or both (the run stopped at check 18, so was the GPT read after the flash at all, or only the flags by fastboot getvar); the boot chain read back equal; one research row; the phone stays on Android slot b

Rank
: 1


<a id="walleye-stage2-check-18-flash-flags"></a>
### Stage 2's check 18 allows exactly what the flash does to the flashed slot's flags, and nothing else; a stand-in from run 1's printed text; then ONE rerun

Status
: done

Note
: THE EVIDENCE FOR THE AMENDMENT (the Top Coordinator asked where it is, 2026-11-23): (1) Android's source: research walleye-stage2-flash-resets-flags-documented (PR 833; sources aosp-bootloader-updating and aosp-ab-system-updates: when a slot's partition is modified the bootloader clears successfully-booted and resets the retry count; set_active and setActiveBootSlot also clear unbootable); (2) the read-only GPT comparison from Android after run 1: research walleye-stage2-run-1-gpt-after-flash-finding (PR 834): sdb to sdf 0 bytes differ; sda 18 bytes: both header CRCs, both entries-array CRCs, one attribute byte in each entries copy at entry 8 = boot_a (0x72 to 0x3b); gpt_switch_only Ok; boot_b entry unchanged; (3) the run itself: research walleye-stage2-run-1-flash-resets-the-other-slots-flags (PR 831, material research/walleye-display-s6e3fa5/2026-11-23/stage2-run.log). The amendment is PR 836. The rerun's own before/after GPT goes into its result row. | Built 2026-11-23: flash_boot.rs flash_resets_only_the_flashed_slots_flags: after the flash of boot_X only slot-successful:X (must end no) and slot-retry-count:X (must end a positive number, not fixed to 1) may differ; unbootable, the other slot, current-slot and the key set are equal. Stand-in tests from run 1's printed flags (before/after) plus failing cases: b changes, a unbootable, current slot moves, count 0, successful still yes, a flag gone, wrong slot. The step in install-boot is renamed (29 steps, unchanged count). 286 tests, clippy, fmt, dry runs. The priority byte (0x72 to 0x3b) is covered by the GPT check, not check 18. Not run on the phone; a keeper reruns stage 2 once after landing.

Blocked by
: walleye-stage2-flash-resets-flags-source,walleye-stage2-run-1-gpt-after-flash

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: build

Proof
: ONLY IF both items above say: the flash resets the flashed slot's tries/successful as the bootloader's documented or twice-observed behaviour, AND only slot a's attribute bits (and the CRCs) differ in the GPT: tools/walleye-tries/src/flash_boot.rs check 18 (the flags after the flash) allows exactly slot a's slot-retry-count and slot-successful as the flash sets them (the values observed: retry 0 to 1, successful yes to no; unbootable stays no) and nothing else: slot b's flags, the current slot, a's unbootable, every other byte equal; a stand-in test built from run 1's own printed fastboot text (research material research/walleye-display-s6e3fa5/2026-11-23/stage2-run.log), one test that fails when b changes or a becomes unbootable or another byte differs; the later check that the flags after set_active a are as the bootloader's switch describes stays; the rehearsal, the dry run, the other tests unchanged; dry run, check --host, tests, clippy, fmt, review; no phone. If anything else changed in the GPT or the sources do not agree: do not change the check, tell the coordinator

Rank
: 1


<a id="walleye-stage2-check-9-boot-a-is-the-image"></a>
### Stage 2's check 9 accepts a boot_a that already holds the declared image when the stock backup is on file: the flash is repeatable and can still be undone

Status
: done

Note
: Landed: check 9 passes on the stock backup OR the declared image with the backup on file and hashing to its record; fails otherwise, says which. 5 stand-in tests, 291 pass, clippy, dry runs 29/17, programmer review applied. The wiring of the step (path, arg order) is pinned by review only, no test of the step itself. Phone item can return to the queue.

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: build

Proof
: tools/walleye-tries/src/flash_boot.rs the check 'the boot partition to be flashed, read now, is its backup' (check 9; procedures/install-boot-on-the-pixel-2.rs line 37): it passes when the partition read now (a) equals the stored backup of the stock boot_a (today's rule) OR (b) equals the DECLARED image (sha256 e337de53446aa98e4795e214648427e22b467b3ab39f2d208e201951ff4098f1 from [images.ufs-root-booted-slot], the image run 1 flashed and read back equal) AND the stock backup is on file with its recorded sha256 (2a5cd3b20ef0...: the full value from the slot-readback research and ~/lab-material/walleye) and that file still hashes to it, so the flash can still be undone; it FAILS for any other content (neither the backup nor the declared image), for a missing or changed backup file, and says which; stand-in tests from the printed text of rerun 2 (research walleye-stage2-rerun-2-stops-at-check-9-boot-a-is-the-image, run.log): the check fails on today's code with boot_a = the image, passes on the amended one; one test each for the three failing cases; the rest of the command and the rehearsal unchanged; dry run, check --host, tests, clippy, fmt, review; no phone

Rank
: 1


<a id="walleye-install-flash-boot-rehearsal-3"></a>
### The stage 2 rehearsal for real once more, now that check 9 accepts a boot_a that already holds the image: its wiring (backup path, arg order) has no test of its own

Status
: done

Note
: proven by procedures/rehearse-install-boot-on-the-pixel-2.rs, 17 of 17, research walleye-install-boot-rehearsal-3-passed

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: phone

Proof
: procedures/rehearse-install-boot-on-the-pixel-2.rs run by a keeper against the phone on Android (no go needed, nothing written; no fastboot flash, set_active, erase, oem or reboot verb): every step passes on main after PR 841, in particular the step 'the boot partition to be flashed, read now, is its backup or the declared image': boot_a read now is e337de53 (run 1's flash), the stock backup boot_a.img is on file and hashes to its record 2a5cd3b2; rust-script --force; the log kept as research material; one research row; the phone stays on Android slot b; NOT a go: the bar before the stage 2 run item goes back on the phone queue

Rank
: 1


<a id="walleye-stage2-check-16-and-repeat-audit"></a>
### Stage 2's check 16 accepts a flash that changes nothing because boot_a already holds the image, and EVERY step of the command is audited for the state of a repeat, against the state the phone is in now

Status
: done

Note
: DONE 2026-11-23 (walleye-builder): check 16 now passes when boot_a already held the image and fails when boot_a does not read back as it or any other partition changed (only_the_target_may_change, 5 tests on a stand-in adb); THE REPEAT AUDIT is research walleye-stage2-repeat-audit-29-steps (steps 9, 16, 18 were the first-run assumptions, all amended; steps 8-20 and the way back walked by a test against the state after rerun 3); dry run 29/29, lpoco-attended check --host ok, 299 tests, clippy, fmt. The run item can go back on the phone queue.

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: build

Proof
: (1) tools/walleye-tries/src/flash_boot.rs check 16 ('the partition reads back as the image, and no other boot/dtbo/vbmeta changed'): passes when boot_a reads back as the declared image and boot_b, dtbo and vbmeta (both slots) and every other hashed partition equal their values before the flash, whether or not boot_a changed (a flash of an image the partition already holds changes nothing); fails when boot_a does not read back as the image, or any other partition changed; stand-in tests from the printed text of rerun 3 (research walleye-stage2-rerun-3-stops-at-check-16-flash-changes-nothing, the run's log stage2-run3.log): fails on today's code with boot_a already the image, passes on the amended one, one test each for 'boot_a differs from the image after the flash' and 'dtbo changed'; (2) THE REPEAT AUDIT, the point of this item: this is the THIRD stop of the same class (check 18: slot a's flags after the first flash, PR 836; check 9: boot_a already the image, PR 841; now check 16): read every one of the command's 29 steps and its rehearsal's 17 and for each say whether it assumes the state of a FIRST run (boot_a stock, slot a flags as before any flash, boot_a.img backup equal to boot_a, no earlier flash), and run the whole step list OFFLINE through the stand-in against the state the phone is in NOW, built from the printed text of the keeper's rerun 3 log and the rehearsal 3 material (research walleye-install-boot-rehearsal-3-passed): boot_a = e337de53, slot a retry 1 successful no, b untouched and successful, Android on b, stock backup on file: every step up to and including the flash and the checks after it must pass in that state, and the steps after set_active (the boot of the new slot, the way back) are walked against the first-run expectation they were written for and listed in the PR with what each expects; any step that assumes a first run is amended or says why not; (3) dry run, check --host, tests, clippy, fmt, review; no phone

Rank
: 1


<a id="walleye-stage2-run4-pstore-read"></a>
### URGENT, read only, NO REBOOT: what slot a's boot left in pstore/ramoops, read from the Android that is running now, and what the bootloader put on the command line

Status
: done

Note
: proven by the read: pstore empty (the phone rebooted since run 4), cmdline and header compared; see research walleye-stage2-run4-pstore-read-finding. Next: a stage 2 rerun must be followed by a pstore read BEFORE any reboot of Android b

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: phone

Proof
: from the running Android b (adb root; read only; NO reboot, no fastboot verb, nothing written, no setprop that restarts anything): (1) ls -la /sys/fs/pstore and cat every file there (console-ramoops-0, dmesg-ramoops-*, pmsg if any): the console of the boot BEFORE Android's own, which is slot a's kernel if it started, kept in a research row's material and said whether it shows our kernel's boot lines (a line from our 7.3 kernel: 'Linux version 7.3', the init's walleye-init lines, the usb gadget, the ssh) or nothing; if /sys/fs/pstore is empty, ls -la /data/vendor_ce/0/ramoops /data/vendor/pstore /data/misc/pstore and read what is readable without an unlock (say if the files need the author to unlock the screen once: then stop and tell the coordinator, who asks him: that is one hands step); (2) cat /proc/cmdline of THIS Android boot, getprop | grep -E 'ro.boot|bootreason|verified|slot', cat /proc/bootloader_log or /sys/firmware/... if present, and the stored stock boot image's header cmdline (the boot_a.img backup on file: abootimg or unpackbootimg read on the lab machine) so the research can compare the words the bootloader adds to a normal boot with the words a fastboot boot gets; (3) the slot flags again by adb only (getprop ro.boot.slot_suffix) and the phone is left exactly as found

Rank
: 1


<a id="walleye-stage2-pstore-first-on-fallback"></a>
### Stage 2 reads slot a's console from pstore the moment Android answers after a failed boot of the new slot, before anything else can reboot the phone

Status
: done

Note
: Landed: step 21 waits 420 s sending nothing, reads pstore first over adb, then the way back; rehearsal check 17. 312 tests, clippy, dry runs, check --host. Not seen failing first. The stage 2 rerun is the coordinator's go.

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: build

Proof
: tools/walleye-tries/src/flash_boot.rs and the stage 2 procedure: when the new slot does not answer ssh (step 21) the command makes NO call that could restart the phone (no reboot, no fastboot verb, no way back that sends anything) while it waits up to a bounded time (the bootloader's own counter fall back, measured in run 4 as about 3 to 4 minutes: say the longest wait seen and set the bound from it) for adb to answer from Android; the FIRST thing it does when adb answers is a read-only read, kept in the log and as research material: ls -la and cat of /sys/fs/pstore/* (console-ramoops-0, dmesg-ramoops-*), /proc/cmdline, getprop ro.boot.bootreason ro.boot.slot_suffix ro.boot.verifiedbootstate, uptime, and the fastboot-free slot facts adb can give; only then the existing way back; the same read is a step of the rehearsal that is safe to run on Android as it is (read only); stand-in tests use the text run 4 and the pstore read PR 851 printed (the cmdline words, the empty /sys/fs/pstore) as fixtures; dry run, check --host, tests, clippy, fmt, review; no phone

Rank
: 1


<a id="walleye-stage2-slot-a-no-ssh-causes"></a>
### Why slot a did not answer ssh after a normal boot of our image when fastboot boot of the same kernel does: the causes ranked from sources and from what the bootloader adds to a normal boot

Status
: done

Note
: answered by research walleye-stage2-slot-a-no-ssh-causes-ranked; next: item walleye-stage2-slot-a-pstore-try

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: research

Proof
: a research row with sources and lines ranking the candidates, each with the smallest falsifiable check: (a) the words the bootloader adds to a NORMAL boot (research walleye-stage2-run4-pstore-read-finding: verifiedbootstate=orange, keymaster, root=PARTUUID=..., bootdevice, want_initramfs rootwait ro init=/init androidboot.force_normal_boot=1, the slot suffix) against what our init and the mainline kernel do with root=, init=, want_initramfs, rootwait; (b) the hardware state a normal boot leaves versus a fastboot boot: the USB controller and PHY (in fastboot boot the bootloader's USB is up and handed over; in a normal boot it is cold: does our dwc3/qusb2 bring-up work from cold, what does the stock kernel's dts do that ours does not: regulators, clocks, QUSB2 tune values, the extcon/typec), the UFS (HS gear left by the bootloader), the display and the watchdog the bootloader arms (bootreason=watchdog in run 4: who armed it, what petting the normal boot expects, after how long it bites, whether it can fit inside our 170 s window: a bite before the gadget is up); (c) the dtbo overlay of dtbo_idx=3 applied on a normal boot, and whether fastboot boot applies it too; (d) AVB/vbmeta handling of an image with an AVB footer algorithm NONE on an unlocked device (orange); (e) our init's booted-slot path never having run on real hardware; ends in ONE read-only or RAM-only check that tells (a)-(e) apart without another flash, and in what the pstore read on the next try must show for each candidate; no phone

Rank
: 1


<a id="walleye-stage2-slot-a-pstore-try"></a>
### Stage 2 slot a try 2: set_active a again (no flash), read pstore from Android b before any reboot

Status
: dropped

Note
: DROPPED 2026-12-23 by walleye-builder under item walleye-lab-cleanup (the Top Coordinator's go of 2026-12-23 on that item; research walleye-lab-inventory, group own-ufs-root-stage2: the lab's own stage 2 root went out of the lab in this landing, replaced by osfact's step 2 with proven-4-lease). It was to close with the research row of walleye-install-flash-boot-run, which is done (run 12, research walleye-stage2-run12-production-image-all-29-passed). NOT MEASURED here: whether that row read pstore from Android b before any restart, as this item asks, was not read. | ONE VEHICLE, NOT TWO (the coordinator, 2026-11-23): this check is the stage 2 command itself once item walleye-stage2-pstore-first-on-fallback has landed (it reads /sys/fs/pstore/console-ramoops* FIRST when the new slot does not answer, with no call that restarts the phone, then the stock fdt's watchdog bark/pet values are read on the lab machine from the stored stock images): the rerun runs under item walleye-install-flash-boot-run (its go, image e337de53, set_active a again with boot_a already holding it); this item closes with that run's research row, which reads each result as research walleye-stage2-slot-a-no-ssh-causes-ranked says. Ranking in that row: (1) the bootloader arms a watchdog on a normal boot that our kernel does not pet (bootreason=watchdog; our dts has the apps kpss-wdt at 0x17817000 'not measured on this phone yet' and the PMIC wdt enabled; the mainline-light init pets one device: which, and does it start before the bootloader's timeout), (2) cold USB, then the low ones. | From research walleye-stage2-slot-a-no-ssh-causes-ranked. boot_a already holds e337de53, no flash. set_active a, wait for the fall-back to b, do NOT reboot b, adb root: cat /sys/fs/pstore/console-ramoops*, ls /sys/fs/pstore, and the stock fdt's qcom,wdt bark/pet values. Under the stage 2 go and the way back of item walleye-install-flash-boot-run; the coordinator opens the go.

About
: walleye-bootimage

Opened
: 2026-11-23

Proof
: tests/health: the kept text of /sys/fs/pstore/console-ramoops read from Android b after the fall-back, plus the stock fdt's watchdog nodes; slot flags and GPT as before except slot a's bits

Rank
: 2


<a id="walleye-install-flash-boot-rehearsal-4"></a>
### The stage 2 rehearsal for real after PR 855: the pstore-first read is check 17 of the rehearsal and its wiring has never run on the phone

Status
: done

Note
: proven by rehearse-install-boot-on-the-pixel-2.rs: 18 of 18 passed, nothing written, check 17's pstore-first read ran on Android (research walleye-install-boot-rehearsal-4-passed)

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: phone

Proof
: procedures/rehearse-install-boot-on-the-pixel-2.rs run by a keeper against the phone on Android (no go needed; nothing written; no fastboot flash, set_active, erase, oem or reboot verb; NO reboot of the phone): every step passes on main after PR 855, rust-script --force; its read-only pstore read (ls -la and cat of /sys/fs/pstore/*, /proc/cmdline, the boot-reason props) works over adb as root on the Android that is running and its text is kept as research material (whatever pstore holds now: it may be empty); one research row; the phone left as found

Rank
: 1


<a id="walleye-stage2-check-18-unbootable-clears"></a>
### Stage 2's check 18 also allows the flash to clear the flashed slot's unbootable bit (yes to no, never no to yes), and the repeat audit is walked again against the state AFTER A FAILED BOOT of slot a

Status
: done

Note
: check 18 allows the flashed slot's unbootable yes to no (never no to yes); the walk passes from four states (research walleye-stage2-walk-by-state); 316 tests, clippy, dry run, check --host

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: build

Proof
: (1) tools/walleye-tries/src/flash_boot.rs check 18: after the flash the flashed slot's successful may end no, its retry count may end positive (PR 836), and its unbootable bit may go from yes to no (NEW); it must NEVER go from no to yes; slot b's flags, the current slot, the flag names and every other byte stay equal; stand-in tests from run 5's printed text (research walleye-stage2-run5-stops-at-check-18-flash-resets-unbootable-too, the run's log): fails on today's code with a before-state of unbootable yes retry 0, passes on the amended one; one test each for 'unbootable goes no to yes', 'slot b changes', 'successful goes no to yes'; (2) THE AUDIT AGAIN: the audit of PR 847 walked all 29 steps against the state after rerun 3 (a: retry 1, successful no, unbootable no); run 5 met a DIFFERENT repeat state (a: unbootable yes, retry 0, successful no, left by the bootloader's fall back after run 4). Walk every step and the rehearsal against EACH state the command can start from: (i) the stock state, (ii) after one flash (a retry 1, unbootable no), (iii) after a failed boot of a (unbootable yes, retry 0), (iv) after a successful stage 2 and its way back, and say for each step which states it passes and which it assumes; amend any step that assumes (i); state-based test, not a per-step guess: one table in the research row; (3) dry run, check --host, tests, clippy, fmt, review; no phone

Rank
: 1


<a id="walleye-stage2-run-5-gpt-after-flash"></a>
### Stage 2 run 5: what changed in the GPT when the flash cleared slot a's unbootable and reset its retry? Read it from Android and compare with the run's gpt-before

Status
: done

Note
: proven by research walleye-stage2-run-5-gpt-after-flash-finding: only slot a's attribute byte and its CRCs differ; boot chain equal

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: phone

Proof
: as walleye-stage2-run-1-gpt-after-flash (PR 834): from the running Android b, read only, NO reboot, no fastboot verb: the six disks' GPTs read whole the way the stage 2 command reads them, compared with run 5's own gpt-before (kept by the run): every differing byte listed with disk, offset and class; the verdict says whether ONLY slot a's attribute bits and the CRCs they imply differ; the boot chain equal; one research row; if anything else differs STOP and tell the coordinator and the Top Coordinator at once

Rank
: 1


<a id="walleye-kernel-clone-move"></a>
### The kernel clone and the wt-k-* worktrees move to ~/Projects/linux-phone-oco/linux and the worktree home, in one change that covers every path

Status
: done

Note
: DONE 2026-11-23 (walleye-builder). Part A: PR 867 (the 11 wt-k-* worktrees to ~/.local/share/agent-worktrees/linux/). Part B: the clone ~/Projects/surya-audio/linux is now ~/Projects/linux-phone-oco/linux (mv, git worktree repair of all 14 linked worktrees; every tip reads as before; clone clean). Condition 1: every local branch of the clone is on a pushed ref of origin, read back with ls-remote; two were on none and are pushed first: archive/walleye-dts-polish (e674cd956) and wip/walleye/ufs-root-display (ac7eefecb). Surya's worktrees wt-dt-rxmap and wt-keeper5-lpass stay in place (uncommitted files carried, branches pushed). Condition 2: build/README.md here, README.md in surya-lab and rhizoid.graph.toml in docs name the new path (paired PRs). Condition 3: surya-lab's backlog item kernel-clone-moved-note-for-coordinator. Left where it is on purpose: the linux-v7.3 worktree in ~/Projects/walleye-build (it is the WORK_DIR build tree ~30 build scripts compute from; a worktree of the moved clone, repaired, works). Nothing under images-*, NOT-TO-BOOT-* or the stage 2 command's files touched.

About
: walleye-kernel-dts

Opened
: 2026-11-23

Needs
: build

Proof
: (1) BEFORE any removal: every tip of the 11 wt-k-* worktrees (and of the clone's local branches) is on a PUSHED topic/ or archive/ ref of the fork (git ls-remote read back; list each worktree, its tip, the ref that holds it; a tip held by none gets an archive/ branch first); (2) the kernel clone and the 11 worktrees move out of ~/Projects/walleye-build / ~/Projects/surya-audio into ~/Projects/linux-phone-oco/linux (the one clone) and ~/.local/share/agent-worktrees/linux/ (docs MAP.md), in ONE change that covers every path that names them (device.toml [images.ufs-root] kernel_tree, tests/host/ufs-match-android.sh, build/*.sh, build/README.md, tools, procedures, AGENTS.md: the 155 places): grep for the old paths finds none outside history rows; (3) tests/host/ufs-match-android.sh passes from the new place; no [images.*] sha256 changes; the surya lane's use of the clone is asked first (their coordinator: the clone is shared); done between keeper runs: ask the coordinator for the moment; review

Rank
: 2


<a id="walleye-kernel-patches-removed"></a>
### The kernel/*.patch files go: each series is proved equal to its topic branch, then removed with a pointer in kernel/README.md

Status
: done

Note
: DONE 2026-11-23 (walleye-builder). Each series proved equal to its pushed topic branch with git patch-id --stable per commit, in order: audio-adsp-q6 0001-0008 = topic/walleye-audio-adsp-q6 (a8be02235, 8 commits), drv2624 0001-0004 = topic/walleye-drv2624 (51274968e), fuel-gauge-rfc 0001-0003 = topic/walleye-fuel-gauge-rfc (064940411), display-mdss-reset 0001 = topic/walleye-mdss-reset (58d8fd902); panel-samsung-s6e3fa5.c byte for byte (cmp) = topic/walleye-panel-s6e3fa5 (db21bdf17), also on wip/walleye/ufs-root-display. drv2624 0005 equals the lines of dt/msm8998-google-walleye.dts (reverse-applies). 17 patch files, 3 SHA256SUMS and the panel .c removed; kernel/README.md has the table. KEPT with the judgement in kernel/README.md: audio-adsp-q6/0009 (the walleye board dts, in no branch and not yet in dt/) with its SHA256SUMS. Followed the branches: build-kernel.sh cherry-picks topic/walleye-fuel-gauge-rfc (3 commits asserted), build-display.sh and build-display-late.sh read the panel driver from its topic (sha256 pinned), the audio and drv2624 host tests check the topic out (audio test passes: 8 commits build warning-free, dtb nodes ok; drv2624 builds the driver, skips the node check without DTB as before). No [images.*] changed, no image rebuilt. Programmer review: no defect; its findings (moving-branch pins, stale README prose) are fixed; not changed: tests/host/drv2624-builds.sh no longer reverse-checks 0005 against dt/ (build-drv2624.sh checks the node in the built dtb); LICENSES/BSD-3-Clause.txt is now unused (left, a licence text is not removed in this change).

About
: walleye-kernel-dts

Opened
: 2026-11-23

Needs
: build

Proof
: for each of the series files under kernel/ (audio-adsp-q6, drv2624, fuel-gauge-rfc, the panel driver panel-samsung-s6e3fa5.c and any other .patch: 18 .patch files at the time of the order): FIRST prove the series' content equals its pushed branch (git format-patch of topic/ITEM or git diff of the files against the series' bytes: equal, or the difference named and judged: a branch that is NEWER is fine, a series that is NEWER than its branch is pushed first); THEN remove the files, keep kernel/README.md with one line per series naming its topic/ITEM branch and the commit it was proved equal at; build/build-kernel.sh and every script or test that applied or read a kernel/ .patch (the fuel gauge 'git am -3' path) follows the branch instead or is retired with the item that owns it, said in the PR; the images already declared still rebuild: no [images.*] sha256 changes; dry run, check --host, tests, review

Rank
: 2


<a id="walleye-next-image-from-an-int-tag"></a>
### The next image (the stage 2 fix image, decided by run 6) is built from a live list's int/ tag, and its [images.*] row names the tag; from then on no new kernel comes from a worktree by hand

Status
: done

Note
: DONE 2026-11-23 (the coordinator): the first image built from a live list's int/ tag exists: [images.ufs-root-booted-slot-production] b74af863 (PR 937), kernel from int/walleye/ufs-on/v7.3/1 with kernel_tag in its row, built twice identical; the live lists' tags are assembled and pushed (PR 787 era) and the four shipped images carry kernel_tag (PR 797). What is NOT done here and is carried by other items: the build script that takes the TAG instead of a tree path as a recipe (walleye-declares-its-kernel-build, with lab-tools' image ensure), the retiring of build scripts (walleye-retire-build-scripts). | STEP (1) DONE earlier (tags int/walleye/ufs-off/v7.3/1 and int/walleye/ufs-on/v7.3/1). STEP (2) DONE 2026-11-23 (walleye-builder): the image is built from int/walleye/ufs-on/v7.3/1 by build/build-ufs-root-production.sh TAG (kernel from a detached checkout of the tag), [images.ufs-root-booted-slot-production] carries kernel_tag and sha256 b74af863, built twice identical; the report to the Top Coordinator can go with the run. STEP (3) NOT claimed: 12 older wt-k-* kernel worktrees are still on the clone; rhizoid status runs on docs' graph, not read here.

About
: walleye-kernel-dts

Opened
: 2026-11-23

Proof
: (1) the live lists ufs-off and ufs-on of kernel/topics.toml are assembled to tags int/walleye/LIST/v7.3/N and pushed (rhizoid assemble, or lpoco bringup kernel assemble once lab-tools' kernel-assemble-reproduces-and-names lands: v0.45.0), read back with ls-remote; (2) the next image (the one the stage 2 fix needs: its kernel change is a topic or a wip branch on the fork, never an edit of a worktree) is built from the tag by build scripts that take the tag, not a tree path; its [images.*] row carries kernel_tag and the sha256, built twice identical; (3) 'rhizoid status' shows no walleye kernel on a worktree by hand; the report to the Top Coordinator comes when this image exists

Rank
: 1


<a id="walleye-retire-build-scripts"></a>
### Each build-*.sh is retired once its image rebuilds from an int/ tag, byte for byte, and the [images.*] row says so

Status
: open

Note
: Parts landed: PRs 1084, 1107, 1110, 1111, 1143, batches 1 (52), 2 (5) and 3 (14) of 2026-11-26, batch 4 (4) and batch 5 (build-display-image) of 2026-11-27; 13 build-*.sh left. Left: display-late and display-any-order-images (dtb and ramdisks are seeds), ufs-match/pmic-wdt-v1 after judging, upstream-dts-image (kept: walleye-upstream-board-dts-next boots its exact dtb), reboot-bin and nfc-up-bin (waits on lab-tools part-ramdisk-packs-parts); seeds z20, l6, ufs-match stay until their kernel has a [kernel_builds] row; pmic-wdt-v1 waits on walleye-wdt-pon-bites-procedure. Rank 6 kept. | 2026-12-23, walleye-lab-cleanup landing 7: the Alpine-in-RAM builder tools/walleye-ramroot went with image b-a5; the bisect series files moved from build/series/ to research/walleye-bootimage/2026-12-23-lab-inventory/series/; build/claim-steps.sh, fdt-bisect-xa-left.txt, walleye-drv2624.config and walleye-fg.config are removed.

Waits
: lab-tools part-ramdisk-packs-parts (reboot, nfc-up); the seeds' kernels; the PON procedure's runs (pmic-wdt-v1); walleye-upstream-board-dts-next (upstream-dts-image)

Blocked by
: walleye-next-image-from-an-int-tag

About
: walleye-kernel-dts

Opened
: 2026-11-23

Needs
: build

Proof
: for each build script that an [images.*] row names: rebuild that image from its kernel_tag with the new build and compare sha256 with the declared one: equal: the script is removed in the same change and the row says it is rebuilt from the tag; different: the difference is named (the script stays); the display, ramroot and bisect scripts of the dead experiments are listed and judged one by one (kept as history in research, or removed with a recorded reason); nothing retires a script whose image has not rebuilt equal

Rank
: 8


<a id="walleye-stage2-bounded-readback"></a>
### Stage 2's read-back of boot_a (and the other hashed partitions) over adb is bounded: a timeout or a chunked read, so a stalled adb stream fails the step in seconds, not after a human kills it

Status
: done

Note
: DONE 2026-11-23 (walleye-builder): android.rs reads (sha256, copy_to) are bounded by ReadBound (floor 120 s + bytes at 4 MiB/s; size by blockdev --getsize64, stat for a plain file, since a block device's st_size is 0), kill their adb child, retry a stall once, and say partition and bytes got; 5 stand-in tests; 338 pass, clippy, fmt. NOT bounded (review): the adb shell drop_caches call and the size call run through host::run without a deadline; no phone-side proof (needs a keeper run).

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: build

Proof
: tools/walleye-tries/src/flash_boot.rs and the shared adb read helper: every 'adb exec-out dd if=/dev/block/by-name/... | sha256sum' read has a bound (a deadline per read from the partition size and a floor, or a chunked read with a per-chunk deadline), kills its own adb child and returns an error that says which partition and how far it got; a stall is retried ONCE before the step fails; stand-in test with a stalled stream (a fake adb that stops after N bytes) fails in the bound, not after minutes; the same bound for the rehearsal's reads; no change of what is checked; dry run, check --host, tests, clippy, fmt, review; no phone

Rank
: 2


<a id="walleye-stage2-watchdog-prechecks"></a>
### The Top Coordinator's three read-only checks before the watchdog try: does e337de53 already carry the mechanism, what does the STOCK fdt say about the apps watchdog (address, interrupts, bark and pet times), and does qcom-wdt really keep an already-enabled watchdog petted

Status
: done

Note
: Answered 2026-11-23 by research walleye-stage2-watchdog-prechecks-read: kernel petting is in e337de53 and probes; our init's first echo to /dev/watchdog ends it; bootloader timing NOT KNOWN YET

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: research

Proof
: a research row with sources, each answer with its line: (1) e337de53 (and its kernel tree topic/ufs-match-android + the build config): CONFIG_QCOM_WDT, CONFIG_WATCHDOG_HANDLE_BOOT_ENABLED (Kconfig default y, drivers/watchdog/Kconfig:50) in the .config the image was built with, and whether the driver probes in a kernel log we have (stage 1's dmesg: say if no log has it: NOT KNOWN YET); (2) the STOCK fdt's apps watchdog node (qcom,msm-watchdog or the like at 0x17817000?): address, interrupts, bark-time, pet-time, ipi-ping, wakeup, read from the stored stock images on the lab machine (boot_a.img backup and the dtbo/vbmeta material under ~/lab-material, host only) and, read only, from /proc/device-tree on the running Android b by adb root; compared field by field with OUR dts node (dt/msm8998-google-walleye.dts: watchdog@17817000 qcom,kpss-wdt, reg 0x17817000 0x1000, clock sleep_clk, SPI 3 edge rising: 'NOT measured on this phone yet') and with the register layout qcom,kpss-wdt expects (offsets 0x4 RST, 0x8 EN, 0xc STS, 0x10 BARK, 0x14 BITE); (3) the current source: drivers/watchdog/qcom-wdt.c lines 331-333 on v7.3 (already read by the coordinator: 'if (qcom_wdt_is_running(&wdt->wdd)) { qcom_wdt_start(&wdt->wdd); set_bit(WDOG_HW_RUNNING, &wdt->wdd.status); }'), what qcom_wdt_is_running reads, which timeout qcom_wdt_start programs (so the bootloader's bark/bite times are replaced by ours) and the watchdog core's petting interval, with the lines; ends in: is the kernel-level petting ALREADY in the image and failing (then WHY: address, clock, irq, probe order, a different watchdog block), or missing; and what the bootloader's own timeouts are (bark about 11 s, bite later: say how long after the jump a kernel has to pet, from the stock node and the downstream msm_watchdog source); no phone beyond the read-only adb reads

Rank
: 1


<a id="walleye-fastboot-reboot-twice-timed-try"></a>
### One stage 1 excursion at the bootloader: fastboot reboot twice, each timed, then the way back (tells the reboot-reason persistence from a bootloader rule)

Status
: done

Note
: proven by run 2026-11-25 (research walleye-fastboot-reboot-twice-android-returns-30s): 15 of 15 steps, legs 32 s and 29 s

Blocked by
: walleye-fastboot-reboot-twice-procedure

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: phone

Proof
: walleye-idle-android (check 22 of the rootfs boots try)

Rank
: 5


<a id="walleye-stops-three-answers"></a>
### For each of today's stops, three answers recorded through ikb: should the check exist, how does Android or upstream do it (source plus captured text), and what let it through

Status
: done

Note
: Answered 2026-11-23 by the five walleye-stop-* research rows (material research/walleye-bootimage/2026-11-23/stops-three-answers.md); stage 2 table is research walleye-stage2-checks-should-they-exist. The rows feed the gate's test cases of walleye-checks-name-their-sources.

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: research

Proof
: one research row per stop (or one row with a section per stop, each id cited by the backlog items it concerns), each answering with sources: (a) SHOULD IT EXIST: the check's purpose in one sentence and whether that purpose still stands; (b) HOW ANDROID OR UPSTREAM DOES IT: from source plus captured text (AOSP boot_control and update_engine for the slot flags, the bootloader's flash handling, mainline qcom-wdt, the ext4 /proc/mounts printing norecovery for noload, Android's pstore handling), cited; (c) WHAT LET IT THROUGH: the review step or rehearsal that did not catch it (a typed stand-in; a first-run assumption; a state the audit did not walk; an expectation without a source). Stops: stage 2 check 18 (flags after flash, twice: successful and retry; then unbootable), check 9 (boot_a equals the stock backup), check 16 (the flash changes boot_a), stage 1 check 17 (the log line, then noload versus norecovery), the run 4 and 7 pstore reads (pstore as the evidence channel for slot a), the UFS try 2 step 16 (silent shell under load); the rows feed the gate's test cases of item walleye-checks-name-their-sources

Rank
: 2


<a id="walleye-go-lists-outcomes"></a>
### A run's go lists its outcomes and what each proves; ikb backlog-go refuses a go without them (idealkb's record, asked of orchestration), and until then every walleye go carries them in its item note

Status
: dropped

Note
: DROPPED 2026-12-23 by walleye-builder under item walleye-lab-cleanup (the Top Coordinator's ruling of 2026-12-23 on that item; research walleye-lab-inventory, group stale-early-items-answered), not marked done. Answered: idealkb's backlog-go refuses a go without --outcomes; this base's pin is 0.45.1 (idealkb.toml, read 2026-12-23), past the 0.26.0 the note waits for, and gos were set with --outcomes (walleye-ufs-on-the-base-stage-go's note). NOT DONE: the proof's local gate tests/host/go-has-outcomes.sh was never built. | DONE BY IDEALKB 0.26.0 (orchestration, 2026-11-23): 'ikb backlog-go --until' now refuses a go without --outcomes 'if X then it proves Y', and the outcomes go into the item's note. The local gate this item planned (tests/host/go-has-outcomes.sh) is NOT built and is not needed once this base's idealkb pin reaches 0.26.0 (the hourly pin job moves it). Until the pin moves the coordinator keeps writing the OUTCOMES paragraph in every go's note by hand (the rule stays); after it: every go is set with --outcomes. Closes when the pin shows 0.26.0 and one go has been set with --outcomes. | THE ORDER (the Steward, relaying the Top Coordinator and the author's words of 2026-11-23, ideal-agent 0.3.71, decision 2026-11-23-a-stop-is-read-before-the-fix): walleye's procedure tests refuse unsourced checks; one report to the Steward when it has landed, nothing before. Part 3 of the order. Asked of orchestration 2026-11-23. The coordinator's rule from now: the item's note carries an OUTCOMES paragraph before the go is set; a go without outcomes opens no run.

About
: walleye-bootimage

Opened
: 2026-11-23

Proof
: (1) records/backlog-go.sql is idealkb's generic record (ideal-knowledge-base 0.21.0, not in this base's own list: tables.toml and records/backlog.sql are): the change (a required --outcomes option, one line per outcome as 'if X then it proves Y', refused when missing) belongs to idealkb and is ASKED of orchestration and the ikb session, not made here; (2) UNTIL THEN walleye's own rule, enforced by a gate in this repo: tests/host/go-has-outcomes.sh fails when an item with an open go (go_until in the future) has a note without an 'OUTCOMES:' paragraph listing at least two outcomes with what each proves, and it is a step of check.yml (the coordinator writes every go that way from now on); dry run, tests, review

Rank
: 2


<a id="walleye-stage2-watchdog-kernel"></a>
### The stage 2 try image is built from the live list's int/ tag (no dts change): the kernel of int/walleye/ufs-on/v7.3/N plus the debug init; its [images.*] row names the kernel_tag

Status
: dropped

Note
: DROPPED 2026-12-23 by walleye-builder under item walleye-lab-cleanup (the Top Coordinator's go of 2026-12-23 on that item; research walleye-lab-inventory, group own-ufs-root-stage2: the lab's own stage 2 root went out of the lab in this landing, replaced by osfact's step 2 with proven-4-lease). Its own note says it is no longer a build item (the coordinator, 2026-11-23): runs 8 and 9 showed the watchdog was not the cause, and the stage 2 run is done (walleye-install-flash-boot-run). Nothing was built for it. | NO LONGER A BUILD ITEM (the coordinator, 2026-11-23 21:05): run 8 showed the kernel runs on a normal boot and run 9 booted our root from boot_a: the watchdog was not the cause and no kernel change is needed for stage 2; the kernel stays e337de53's family. The first image from a live list's int/ tag is item walleye-next-image-from-an-int-tag, which waits for the PRODUCTION stage 2 image (after one pass with the debug image). | Rescoped by the coordinator (2026-11-23 15:30) after the researcher's prechecks (PR 879): the proposal of the Top Coordinator, make the try itself the watchdog fix, is already in the image, so the try's novelty is the DEBUG INIT (petter first, gadget first, hold) and the kernel taken from a live list tag (the author's step 3: a kernel that is an int/ tag, no worktree by hand). Whether the kernel runs at all in a normal boot's first 40 s is what the debug image settles. | The Top Coordinator's order after run 7: build the watchdog try as the FIRST image from a live list (topic or wip branch plus rhizoid assemble, kernel_tag in its row), which is also step 3 of the author's structure list (walleye-next-image-from-an-int-tag). Then ONE stage 2 run; if slot a then answers ssh stage 2 proceeds; if it still resets, cold USB is next.

Blocked by
: walleye-stage2-cmdline-too-long

About
: walleye-bootimage

Opened
: 2026-11-23

Proof
: (1) the watchdog prechecks (research walleye-stage2-watchdog-prechecks-read, PR 879) say the kernel-level petting is ALREADY in e337de53 and probes (dtb node watchdog@17817000 kpss-wdt, QCOM_WDT=y, WATCHDOG_HANDLE_BOOT_ENABLED=y, register layout as stock): so NO dts or config change is made; (2) the image's kernel comes from the live list ufs-on of kernel/topics.toml: the int/ tag int/walleye/ufs-on/v7.3/1 (pushed; it carries topic/pmic-wdt-wake-in-suspend at its tip, i.e. the two pm8916_wdt review fixes the shipped e337de53 lacks) or a newer N, assembled by rhizoid assemble; the build script takes the TAG, not a tree path; (3) the stage 2 debug init of item walleye-stage2-debug-image on top; the image is declared in device.toml with sha256 (built twice identical) and kernel_tag = that tag; the stage 2 command's image name points at it (one recorded line); (4) dry run, check --host, tests, clippy, fmt, review; no phone

Rank
: 1


<a id="walleye-stage2-way-back-reboot-twice"></a>
### Stage 2's way back sends 'fastboot reboot' a second time, bounded, when the phone still lists in fastboot after the first (the last leg known to work in rerun 7)

Status
: done

Note
: DONE (walleye-builder 2026-11-24): lab.rs Lab::way_back (the one way back all tries share, stage 1 and 2): after the first 'fastboot reboot' a phone that still lists in fastboot is sent ONE more, each leg timed and said (leg_said), no third; still in fastboot after both ends with 'by hand fastboot reboot, else hold the power button'. Tests with a stand-in fastboot that logs each reboot and a phone back only after the Nth (no clock decides): twice, once, never; 414 tests, clippy, fmt; no phone. Source: research walleye-fastboot-reboot-stays-in-fastboot-causes-ranked (rerun 7). The research's own try (walleye-fastboot-reboot-twice-timed-try) is now answered by the way back's own timed lines on the next run.

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: build

Proof
: tools/walleye-tries/src/flash_boot.rs and the stage 1 way back (reboot_tool.rs): after 'fastboot reboot' the phone is waited for on adb for a bounded time; if fastboot still lists it, ONE more 'fastboot reboot' is sent and the log says which leg got Android back and after how long (each leg timed); a phone that is still in fastboot after the bound ends with the hand command; stand-in tests from the text rerun 7 and the research row printed; no other fastboot verb; lands between keeper runs; dry run, check --host, tests, clippy, fmt, review

Rank
: 3


<a id="walleye-stage2-debug-image"></a>
### A stage 2 debug image: the first stage of our init brings up a USB gadget and pets every watchdog from its first instant, and holds, so a normal boot of slot a can be entered and read live; and every stage 2 run keeps the host's USB log

Status
: done

Note
: DONE 2026-11-23 (walleye-builder): image [images.ufs-root-booted-slot-debug] sha256 ec741a98476c6b59d1e3875d9604ad225ca1cc7c2b9d9a81f320bc5ea556ed5d (kernel/dtb/header/footer = e337de53's; init build/initramfs-root-debug/init; built twice identical, 30 checks ok; in ~/Projects/walleye-build/NOT-TO-BOOT-ufs-on-images-ufs-root-booted-slot-debug). Proof: (1) the init blocks (a) watchdogs petted first, (b) gadget 172.16.43.1 + telnet before the card, (c) log in /tmp, a refusal holds: tests/host/ufs-root-debug-init.sh pass; (2) the QEMU cases with the word, with a root that never appears, and the root init's proof without it: pass; (3) install-boot-on-the-pixel-2 and its rehearsal name the image by one line each; every run's step 21 keeps the host's usb 3-2 lines into host-usb-log.txt and failed-boot-read.txt: 322 walleye-tries tests ok; (4) the rehearsal dry run passes with the init gate accepting the image on its real bytes. NEXT: the coordinator's go on walleye-install-flash-boot-run must name ec741a98 (the declared image changed); the run reads the normal boot over the gadget (telnet 172.16.43.1) or the host log.

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: build

Proof
: (1) the image e337de53's kernel and dtb unchanged; the INIT (build/initramfs-root/init and its stage 2 variant) changes, declared as a new [images.NAME] with its own sha256 built twice identical, with the command line word walleye.debug in the variant: (a) as its FIRST actions, before any mount: open and pet EVERY watchdog device (/dev/watchdog*, kpss-wdt and the PMIC pm8998 wdt: whichever exist, loop in the background, the longest timeout the driver allows); (b) bring up a USB gadget from the initramfs itself (configfs: an ECM or RNDIS network with the lab's address 172.16.43.1 side, or ACM serial, as the lab's earlier 'initramfs-vendor' images did: look them up in build/ and research) with a root shell reachable over it (telnet or ssh with the lab key), BEFORE mounting UFS; (c) with walleye.debug the init then CONTINUES to the root mount as before but keeps the debug gadget and a log in /tmp (dmesg, mounts, the init's own lines) readable over the gadget; if the mount fails the init HOLDS (petting) instead of ending, so the lab can log in and read why; (2) tests: the QEMU stand-in for the init with and without the word, a case where the root never appears (the init holds and the gadget stays); (3) the stage 2 command takes this image by an [images.*] name given once in device.toml (the run's declared image changes by that one line, recorded), and EVERY run's step 21 keeps the lab host's USB log of the wait (journalctl -k --since the set_active time, lines with usb 3-2) into failed-boot-read.txt; (4) the rehearsal checks the new image's init gate; dry run, check --host, tests, clippy, fmt, review; no phone

Rank
: 1


<a id="walleye-android-version-read"></a>
### Read the exact kernel build Android b runs: /proc/version and the build fingerprint, read only, into a research row

Status
: done

Note
: proven by research walleye-android-b-kernel-build (PR 886)

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: phone

Proof
: from the running Android b (adb root, read only, NO reboot, no fastboot verb, nothing written): cat /proc/version; getprop ro.build.fingerprint ro.build.version.release ro.build.version.security_patch ro.boot.slot_suffix; uname -a; one research row quoting the lines whole (the kernel version string carries the build's branch hint and its short commit); the phone left as found

Rank
: 1


<a id="walleye-android-kernel-reference"></a>
### Android's Pixel 2 kernel as a read-only reference in the kernel clone: remote 'android', the one ref of the exact build the phone runs, tagged reference/android-walleye/BUILD, never merged, never pushed; the source in a research row

Status
: done

Note
: DONE 2026-11-23 (walleye-builder): proof steps 1-4 done; the matched tree is LineageOS lineage-22.1, not Google's (research walleye-android-kernel-reference-matched). Step 5 (a place in rhizoid's graph) is asked of rhizoid's coordinator: until then the remote and tag are enough.

Blocked by
: walleye-android-version-read

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: build

Proof
: in ~/Projects/linux-phone-oco/linux: (1) from the research row of walleye-android-version-read (the /proc/version string and fingerprint) find the branch and commit on android.googlesource.com/kernel/msm (android-msm-wahoo-4.4-*, matching the string's build: the commit id in the version string or the tag the build corresponds to) and say how it was matched; (2) git remote add android https://android.googlesource.com/kernel/msm with push disabled (remote.android.pushurl set to a refusing value), fetch ONLY that one ref (no --all, no tags other than the one), tag it reference/android-walleye/BUILD (BUILD from the string); the tag is local to this clone (never pushed, never to the fork); (3) read it back: git log -1 android-tag, git cat-file the watchdog driver path drivers/soc/qcom/watchdog_v2.c or drivers/watchdog/msm_watchdog.c, ls of the walleye dts under arch/arm/boot/dts/qcom or arch/arm64/boot/dts/google; (4) a research row records the source (URL, branch, commit, how matched, the licence of the tree: COPYING GPL-2.0, per-file SPDX where they differ) and the rule to cite android:path@commit; (5) rhizoid is asked (note to its coordinator) to give such a read-only reference a place in the graph; until it does the remote and tag are enough; no phone, never merge it into a topic, never push

Rank
: 1


<a id="walleye-install-flash-boot-rehearsal-5"></a>
### The stage 2 rehearsal for real with the debug image declared: the init gate accepts ec741a98 and every read passes; nothing is written

Status
: done

Note
: proven by research walleye-install-flash-boot-rehearsal-5-passed: 18 of 18 on main after PR 893, nothing written, phone on Android slot b

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: phone

Proof
: procedures/rehearse-install-boot-on-the-pixel-2.rs run by a keeper against the phone on Android (no go needed; nothing written; no fastboot flash, set_active, erase or oem verb; the usual adb excursion of the rehearsal's own step as in rehearsals 1 to 4): every step passes on main after PR 881, with [images.ufs-root-booted-slot-debug] (sha256 ec741a98476c6b59d1e3875d9604ad225ca1cc7c2b9d9a81f320bc5ea556ed5d) declared: the init gate accepts it (the word walleye.debug, walleye.booted-slot, root system_a), the AVB footer verifies, the stock backup of boot_a is on file and hashes to its record; rust-script --force; one research row; the phone left on Android slot b

Rank
: 1


<a id="walleye-stage2-check-8-earlier-images"></a>
### Stage 2's check on the boot partition accepts a boot_a that holds an EARLIER image of ours (not only the stock backup or the declared image), the stock backup on file; and the walk by state gets that state

Status
: done

Note
: DONE 2026-11-23 (walleye-builder), superseded by walleye-stage2-state-model-walk: check 9 no longer asserts what boot_a held (research walleye-stage2-checks-should-they-exist), so no list of earlier images is needed; rehearsal 5's state passes; test from rehearsal 5's printed shas.

About
: walleye-bootimage

Opened
: 2026-11-23

Proof
: (1) tools/walleye-tries/src/flash_boot.rs: the check that boot_a read now is its backup OR the declared image (check 8 of the rehearsal, 9 of the command) also passes when boot_a equals any EARLIER image of ours the lane recorded: the list is named in device.toml ([procedures.install-boot-on-the-pixel-2] earlier_images = the [images.*] names, today ufs-root-booted-slot = e337de53, never typed shas), each row's file and sha256 read from device.toml, WHILE the stock backup boot_a.img is on file and still hashes to its record 2a5cd3b2; it fails for any other content, a missing or changed backup, and says which; (2) stand-in tests from the printed text of rehearsal 5 (research walleye-install-flash-boot-rehearsal-5-stops-at-check-8: boot_a e337de53, backup 2a5cd3b2, declared ec741a98): fails on today's code, passes on the amended; one test each for the failing cases; (3) the walk by state (research walleye-stage2-walk-by-state) gets state (v): boot_a holds an earlier image of ours, slot a flags after a failed boot (unbootable, retry 0) AND after a flash; every step of the command and the rehearsal is walked against it offline and the table in the research row is extended; (4) the by-state audit of item walleye-checks-name-their-sources is NOT done here; dry run, check --host, tests, clippy, fmt, review; no phone

Rank
: 1


<a id="walleye-stage2-checks-should-they-exist"></a>
### Stage 2 as a whole, questions (1) and (2): which of the 29 steps' pre-checks protect anything, and how do fastboot's flash path, update_engine and boot_control write a slot: the table step by step, keep, relax or drop, each with its reason and source

Status
: done

Note
: Answered by research walleye-stage2-checks-should-they-exist (2026-11-23): table of the 29 steps, keep/relax/drop with AOSP sources.

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: research

Proof
: a research row (one table) with sources and lines: (1) SHOULD THEY EXIST: for each of the 29 steps of procedures/install-boot-on-the-pixel-2.rs (and its rehearsal's 17): what it PROTECTS, in terms of the invariants safety really rests on (boot_b and every other partition untouched; the GPT changed only in the flashed slot's attribute bits and the CRCs they imply; the written image verified by read-back; a way back proven and the bootloader's counter as the second path), and keep, relax or DROP with the reason: the pre-checks that assert what boot_a held BEFORE (we overwrite boot_a, keep a backup and verify after writing) are the ones to test hardest: say which of them protect anything; (2) HOW THE WORKING SYSTEM DOES IT: read fastboot's flash path (system/core/fastboot: fb_flash / do_flash, what it verifies), AOSP's update_engine (writes the inactive slot whatever it held, SetSlotAsUnbootable before, SetActiveBootSlot after) and boot_control (markBootSuccessful, setSlotAsUnbootable): they judge a slot by verification and the boot counter, not by its prior contents; cited by file and line (AOSP is Apache-2.0: read for behaviour only); (3) the table also answers WHAT LET EACH STOP THROUGH (checks 18, 9, 16, 18 again, 8): which review or rehearsal could have caught it; no phone

Rank
: 1


<a id="walleye-stage2-state-model-walk"></a>
### Stage 2 as a whole, question (3): every start state the command can meet, all 29 steps (and the rehearsal's 17) walked offline over every combination from captured text, every failing state fixed at once, then ONE rehearsal

Status
: done

Note
: DONE 2026-11-23 (the coordinator): the keep/relax/drop table is applied and the 32-state walk exists (PRs 893, 894); rehearsals 5 and 6 passed 18 of 18 on it (PRs 895, 901); run 8 then passed steps 1-20 and stopped at step 21 for a reason outside the checks (the command line, item walleye-stage2-cmdline-too-long). Left, small: step 29 into 27. | 2026-11-23 (walleye-builder): DONE the model and table-driven harness (40 start states, research walleye-stage2-state-model-table) and the keep/relax/drop table applied (8 marker a note, 9 recorded not asserted, 18 only Android's slot and the current slot, 20 relaxed, rehearsal flags-again a note) plus the one hole found: the slot Android runs from must be successful and bootable at check 13. Reviewed by programmer on the first part; the rest to review. LEFT: step 29 folded into 27; SOURCES.toml for the checks (item walleye-checks-name-their-sources); then ONE rehearsal for real queued for a keeper (walleye-install-flash-boot-rehearsal-5 is that item). No phone.

About
: walleye-bootimage

Opened
: 2026-11-23

Proof
: (1) a STATE MODEL in the code or a table next to the tests: boot_a content in {stock backup, an earlier image of ours (every [images.*] row that was flashed, by name), the declared image, unknown (any other bytes, or unreadable)}; slot a flags in {as stock (retry, successful as the bootloader had them), after one flash (retry reset, successful no, unbootable no), after a failed boot and fall back (unbootable yes, retry 0, successful no), after a flash that cleared unbootable, after a successful stage 2 and its way back}; slot b's flags {successful yes current} and a b that is NOT successful (unknown); the current slot and the priority as far as getvar shows; (2) a table-driven offline harness walks ALL 29 steps and the rehearsal's 17 over every combination of these, from CAPTURED text (research material of runs 1 to 7 and rehearsals 1 to 5: no typed fixture), and says per step and per state: passes, stops (and why), or is not reachable; every state in which a step stops that the research (item walleye-stage2-checks-should-they-exist) says should NOT stop is FIXED in the same change (the check relaxed or dropped, with the research row cited as its source in procedures/SOURCES.toml); a step that must stop (an unsafe state: b not successful, the GPT differs in more than the slot bits, the image does not verify) has a test that it does; (3) after it, the stage 2 command passes its dry run and ONE rehearsal for real is queued (a keeper): no run before it; (4) the earlier item walleye-stage2-check-8-earlier-images is superseded by this one; dry run, check --host, tests, clippy, fmt, review; no phone

Rank
: 1


<a id="walleye-install-flash-boot-rehearsal-6"></a>
### The stage 2 rehearsal once more, 80 s read only, with the WHOLE stdout kept as captured text: the flags and states the walk and the sourced checks need

Status
: done

Note
: proven by rehearsal 6: 18 of 18 passed, whole stdout and slot flags kept in research/walleye-bootimage/2026-11-23/rehearsal-6-*.txt; phone on Android slot b

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: phone

Proof
: procedures/rehearse-install-boot-on-the-pixel-2.rs on main as it is (read only; nothing written; no flash, set_active, erase or oem verb; the rehearsal's own adb excursion as before): the WHOLE stdout and stderr are kept (tee into the research material, not the last 40 lines): every step's printed text, in particular the slot-a and slot-b flags (slot-retry-count, slot-successful, slot-unbootable) at steps 12 and 13 (the state now: a unbootable retry 0 as left by run 7, b successful and current), the six GPT LUN entry counts, the debug image's init gate text; one research row names the file; the file is a CAPTURED FIXTURE for the offline state walk and the sourced-checks gate; the phone left on Android slot b

Rank
: 1


<a id="walleye-android-watchdog-read"></a>
### Android's watchdog driver and the walleye dts read from the reference tree: what arms which watchdog, which one bites, and what a mainline kernel must do about it

Status
: done

Note
: Read 2026-11-23: research walleye-android-watchdog-read-fix; next walleye-wdt0-first-instant-read (phone), then walleye-init-pets-from-first-act.

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: research

Proof
: a research row citing android:PATH@113bd1cfa6f5 from the local reference tree in ~/Projects/linux-phone-oco/linux (tag reference/android-walleye/4.4.302-g113bd1cfa6f5; the phone runs LineageOS android_kernel_google_wahoo lineage-22.1, research walleye-android-kernel-reference-matched; GPL-2.0 so reusable under decision 2026-11-23-walleye-reuse-android-kernel-gpl): (1) drivers/soc/qcom/watchdog_v2.c: how it arms and pets the apps watchdog (bark, bite = bark + 3 s, ipi-ping, pet-time), which registers, which clocks and interrupts, whether it calls TZ (a secure watchdog: scm calls), and what it does at suspend, panic and reboot; (2) the walleye dts under arch/arm64/boot/dts/htc/ and the msm8998 dtsi it includes: the watchdog node (address, interrupts, bark-time, pet-time, qcom,wdog-secure?), and the PMIC PON/wdt nodes (qpnp-power-on: pon-wdt, s3-reset-timer, restart reasons); (3) which of these a bootloader normally arms before the kernel (the msm8998 boot flow: sbl/xbl, abl) and how long a kernel has before the bite, from the code and the downstream docs; (4) our dts and driver against it field by field (research walleye-stage2-watchdog-prechecks-read has our side), and the FIX as a list of the smallest changes with the file and the Android commit each is 'based on' (reuse allowed with authorship kept: the decision); (5) what is NOT KNOWN YET (the bootloader's own arming is closed: say what would show it); no phone

Rank
: 1


<a id="walleye-stage2-cmdline-too-long"></a>
### The bootloader cut our command line at about 1363 characters, so androidboot.slot_suffix was lost: shorten the header cmdline under a budget, let the init find the slot from root=PARTUUID as a second source, rebuild the debug image, rehearse, run

Status
: done

Note
: proven by run 11 (all 29 steps passed with debug image a0a55cd0, header cmdline 149 chars, slot read by the init); the production image b74af863 keeps the same short header

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: phone

Proof
: tests/host/ufs-root-init.sh

Rank
: 1


<a id="walleye-install-flash-boot-rehearsal-7"></a>
### The stage 2 rehearsal for real with the rebuilt debug image declared (short cmdline, the slot from four sources): read only, the whole stdout kept

Status
: done

Note
: proven by research walleye-install-flash-boot-rehearsal-7-passed: 18 of 18, nothing written, phone on Android b

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: phone

Proof
: procedures/rehearse-install-boot-on-the-pixel-2.rs on main after PR 907, read only, nothing written, no flash/set_active/erase/oem verb; rust-script --force; build/images linked; the WHOLE stdout and stderr tee'd into research material: every step passes with the rebuilt [images.ufs-root-booted-slot-debug] (sha256 a0a55cd0..., the full value is in device.toml) declared: the init gate accepts it, the header cmdline is under the budget, the AVB footer verifies, boot_a holds the debug image of run 8 and the stock backup hashes to its record; one research row; the phone left on Android slot b

Rank
: 1


<a id="walleye-image-recipe-z21"></a>
### z21's recipe row in device.toml: lpoco bringup image ensure z21 rebuilds the image in the Nix sandbox and equals the declared sha256

Status
: done

Note
: Done: device.toml [images.z21.recipe] (control z20, dtb by sha256) and [images.z20] (the control, NOT TO BOOT); image ensure z21 serves it from the store equal to the declared sha256 (research walleye-image-recipe-z21-rebuilt-equal); proof tests/host/image-recipe.sh z21 passes, its selftest is a CI job; the host's lpoco is now 0.48.4, so ensure runs here. Rebased from PR 951 onto main.

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: build

Proof
: device.toml [images.z21.recipe] in the form of decision 2026-11-23-image-recipes-on-nix-fixed-output-paths and lab-tools #368 (z20 plus z21's dtb is the proven example in lab-tools): 'lpoco bringup image ensure z21' (lab-tools released, installed on the host: v0.45.0 or later) rebuilds the image from the recipe, checks it against the declared sha256 of [images.z21] and serves it from the store afterwards; the inputs of the recipe are named (kernel_tag of the image: int/walleye/ufs-off-e123d3bff/v7.3/1, the dtb from the board dts at its commit, the ramdisk and header words), no tree path; nothing changes the declared sha256; then the same for the other images an [images.*] row names, one row per item or per change as the builder judges (these are the rebuild-identical proofs that let a build-*.sh retire: item walleye-retire-build-scripts); dry run, check --host, tests, review; no phone

Rank
: 2


<a id="walleye-stage2-step21-slot-source"></a>
### Stage 2's step 21 accepts the booted slot from what the BOOTLOADER supplies, in the working system's own order: androidboot.slot_suffix, else the bootloader's root=PARTUUID mapped through the GPT, else the DT firmware/android slot_suffix, and it must equal fastboot's current-slot

Status
: done

Note
: proven by run 11: step 21 passed on the real phone with the slot from the bootloader's sources

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: phone

Proof
: procedures/install-boot-on-the-pixel-2.rs: one rehearsal, then one run under a fresh go with OUTCOMES, step 21 passes (host proof: cargo test -p walleye-tries run_9s_boot_without_the_slot_word)

Rank
: 1


<a id="walleye-cmdline-tail-cut-cause"></a>
### What cuts the bootloader's own command line after androidboot.pk=g-pxl-p (runs 8 and 9: 1364 and about 1136 characters, the same word), losing androidboot.slot_suffix, want_initramfs, rootwait, ro, init=/init and force_normal_boot

Status
: done

Note
: Answered as ranked candidates, not a cause: research walleye-cmdline-tail-cut-candidates; check C1 queued as walleye-cmdline-cut-check-slot-a

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: research

Proof
: a research row, from source and captured text, not memory: the cut is at the same word in two runs of different length, so it is NOT a length limit: something content-based drops the tail the bootloader adds after androidboot.pk, likely tied to AVB or vbmeta state for an image with no AVB footer or a footer the bootloader cannot verify (the boot_a image of the run carries a footer 'algorithm NONE' made by avbtool 1.4); read: (1) the LineageOS wahoo reference tree android:PATH@113bd1cfa6f5 (what the kernel does with these words, the avb/verity-related cmdline users), (2) AOSP libavb's avb_slot_verify cmdline assembly (what it appends and when: androidboot.vbmeta.*, the slot suffix, the verity/dm-verity words) and the bootloader's use of it, (3) Android b's own line (research/walleye-bootimage/2026-11-23/android-b-cmdline-and-boot-props.txt) against run 8's and run 9's lines (research/walleye-bootimage/2026-11-23/run8-telnet-debug-read.txt and the run 9 material) word by word: which words are present, which are absent, in what order; (4) whether image-avb-footer-in-rust (lab-tools) is the real fix (a footer the bootloader accepts) and what would show it (a chained image, hash descriptor, rollback index); ends in: the cause, or the ranked candidates with the smallest read-only or RAM-only check; no phone

Rank
: 2


<a id="walleye-init-pets-from-first-act"></a>
### Init pets /dev/watchdog from its first instruction through switch_root (Android's pet never depends on userspace)

Status
: dropped

Note
: DROPPED 2026-12-23 by walleye-builder under item walleye-lab-cleanup (the Top Coordinator's go of 2026-12-23 on that item; research walleye-lab-inventory, group own-ufs-root-stage2: the lab's own stage 2 root went out of the lab in this landing, replaced by osfact's step 2 with proven-4-lease). The production stage 2 init it names is gone with its image. Closed by inference, not by a record naming it: research walleye-proven-4-lease-run-36-the-lease-holds-and-lapses has the lease init petting from 5 s and the boot held past 180 s. NOT MEASURED: its proof test walleye-stage2-no-wdt-reset was never written, and no run showed a production stage 2 init petting from its first instruction. | RANKED 2 by the coordinator (2026-11-23): run 9 booted our root with the DEBUG init's petters (every /dev/watchdog* from uptime 1 s); the PRODUCTION init (no walleye.debug word) still pets only inside its partition wait loop and, after the hand-over, in hold.sh, so the image that stays on the phone needs the petter as its first act too, like the debug init and like Android's single non-secure WDT0 (armed at pure_initcall, bark 11 s, bite 14 s, pet 10 s, ipi-ping: research walleye-android-watchdog-read-fix, PR 916). Reuse the debug init's supervisor, no new mechanism. It belongs in the stage 2 image that is NOT the debug image, after step 21's amendment and one stage 2 pass with the debug image. | Research walleye-android-watchdog-read-fix FIX-2/3; blocked on the wdt0 read to choose between FIX-2 and not opening the device.

About
: walleye-bootimage

Opened
: 2026-11-23

Proof
: test walleye-stage2-no-wdt-reset (still to write: a stage 2 boot stays up 120 s with bootreason not watchdog)

Rank
: 2


<a id="walleye-stage2-walk-step21"></a>
### Step 21 and the steps after it in the four-state walk: the offline walk over every start state reaches the new slot's read, with run 9's text as the new slot's answer, and the device tree slot_suffix source has a captured sample or says it has none

Status
: done

Note
: Landed: the walk covers 8-22 and the way back over the 32 states (research walleye-stage2-walk-step21-table). Not sourced yet: this phone's DT slot_suffix and the new slot's GPT (a read-only keeper read would source both).

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: build

Proof
: the table-driven offline walk of research walleye-stage2-walk-by-state (PRs 893, 894) covers step 21 (the new slot's read: the slot from androidboot.slot_suffix, else root=PARTUUID through the GPT, else the DT, equal to current-slot) and the steps after it (the GPT of the new slot, the way back, the flags after), over the four start states (boot_a stock / an earlier image of ours / the declared image / unknown; slot a flags as stock / after one flash / after a fall back / after a successful stage 2), with the new slot's answer taken from CAPTURED text: run 9's new-slot-read.txt (root=PARTUUID answered, slot_suffix absent) and run 8's /proc/cmdline; each state says passes, stops (and why) or unreachable; a test for the DT source: this phone's /proc/device-tree/firmware/android/slot_suffix is NOT PRINTED anywhere yet: either a read-only keeper read is queued (a line in the rehearsal's read-only part) or the test says 'no captured sample' and is marked as not yet sourced; no change to what a run does; dry run, check --host, tests, clippy, fmt, review; no phone

Rank
: 1


<a id="walleye-stage2-check22-xbl-cross-disk"></a>
### Check 22 pairs xbl_a and xbl_b ACROSS sdb and sdc: the bootloader's own set_active changes their slot bits (the boot-LUN switch), and the checker must judge the pair, not each disk alone

Status
: done

Note
: Done: gpt_switch_only_across (flash_boot.rs) pairs xbl_a/xbl_b across sdb and sdc and is on main; stage 2 run 12 passed all 29 steps, check 22 included (research walleye-stage2-run12-production-image-all-29-passed: GPT changed only by the slot switch, 0 slot-bit/type-GUID diffs on 6 disks).

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: build

Proof
: from run 10 (research walleye-stage2-run10-step21-passes-check22-cross-disk-xbl, PR 924): step 21 PASSED (slot _a from root=PARTUUID equal to current-slot, Alpine root sda22, ssh login as root; this phone's DT firmware/android has NO slot_suffix) and check 22 (the GPT of the new slot against the one read before: only the bootloader's own switch may differ) stopped at sdb: 'slot bits of xbl_a changed, no A/B partner': sdb holds only xbl_a, sdc only xbl_b (the boot LUNs), so the switch checker (tools/walleye-tries/src/flash_boot.rs, gpt_switch_only and its entry pairing) which pairs A and B entries per disk refuses a change that is the bootloader's own boot-LUN switch (research walleye-install-stage2-android-verdict: 'the slot attribute bits of the A/B entries, the type GUIDs swapped, the boot LUN set'). THE FIX: pair xbl_a/xbl_b (and any other A/B pair split over boot LUNs) ACROSS sdb and sdc; the change is accepted only when the pair moved together as set_active X describes (X's entry active with its priority and tries, the other's as before or lowered, the GUID swap consistent) and every other byte equals; it still FAILS when only one half moved, when a partition's data (not attribute bits) differs, or when a disk other than the pair changes; the xbl partitions' CONTENT is untouched (the boot chain read-back equals the stored set: the command's own check); tests on the CAPTURED gpt files of run 10 (gpt-before.txt and the new slot's gpt-new-slot.txt in ~/lab-material/walleye/install-boot-*, copied into research material: no typed fixture), one test each for: the pair moved together (passes), one half only (fails), a data byte changed (fails); the earlier captured GPT pairs (run 1 and run 5 reads: only boot_a's entry changed) still pass; the four-state walk extended past step 22; dry run, check --host, tests, clippy, fmt, review; no phone

Rank
: 1


<a id="walleye-flaky-fixture-test"></a>
### The test a_fixture_runs_at_once_while_other_threads_spawn fails now and then with ExecutableFileBusy (ETXTBSY) and blocks landings: make it deterministic

Status
: done

Note
: Seen failing in the 'attended tries prove themselves' check on records-only PRs (885, 925) and on at least one other: each time a rerun passed. It costs a landing each time; small. Rank 3: behind the stage 2 work. | DONE (walleye-builder, 2026-11-24): cause read - the fixture wrote the script through a handle in the test process, so a sibling thread's fork inherited it and its exec of the script failed with ETXTBSY; the /proc wait before could not see a child between fork and its listing. Now a short-lived cat child writes the file and has exited before executable() returns, so the test process never holds a write handle. Measured on the lab: fixture test 200 runs and the whole suite 30 runs, 0 failures; the OLD code also passed 200 of 200 here, so the failure was not reproduced locally (it showed under CI load) and the fix rests on the cause, not on a seen failure. clippy and fmt clean; product code unchanged.

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: build

Proof
: tools/walleye-tries fixture::tests::a_fixture_runs_at_once_while_other_threads_spawn no longer fails with Os { code: 26, kind: ExecutableFileBusy }: the cause is read first (the classic race: a thread forks while another thread holds the freshly written executable open for writing, so the child inherits the write fd and exec fails with ETXTBSY): the fix closes the write fd before any thread can fork (write the file, sync, drop the handle, then spawn), or opens it with O_CLOEXEC and serialises the write with the spawn; the test runs 200 times in a loop in CI or locally without a failure (cargo test -- --test-threads and a shell loop), says so in the PR; nothing about the product code changes; clippy, fmt, review

Rank
: 3


<a id="walleye-check22-one-sided-same-disk"></a>
### Check 22: a one-sided slot-bit change on a same-disk pair passes today; narrow it to the partitions the flash may change and refuse it for every never-list partition

Status
: done

Note
: DONE (walleye-builder 2026-11-24): flash_boot.rs gpt_switch_only_across refuses a one-sided slot-bit change of any same-disk A/B pair but boot_a/boot_b; never-list = boot-chain.toml [boot_chain] ab_stems, compared with the stored read-back's file names (decision 2026-11-24-check22-allows-one-half-only-for-the-flashed-boot); tests on run10 fixtures, a name found twice refuses 'cannot be paired'; 410 tests, clippy, fmt, sweep of real captures no stop; no phone.

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: build

Proof
: from the open review notes of research walleye-check22-pairs-by-name-across-disks (PR 930): (1) a one-sided slot-bit change on a same-disk A/B pair passes (the capture read after the way back needs it, and the flash legitimately resets only boot_a's own entry): narrow that allowance to the entries the flash and the switch may change (boot_<flashed slot>, dtbo and vbmeta of it if the command flashes them, and the pair's partner as the bootloader's switch describes) and REFUSE a one-sided change for every never-list partition (xbl, abl, tz, hyp, keymaster, rpm, pmic, devcfg, aop, qupfw, storsec, cmnlib and the rest named in device.toml's boot chain list), whichever disk they sit on; (2) duplicate A/B names are refused by design (a test says so), not as a side effect; tests on the captured GPT files and doctored copies as in PR 930; no change to what a run does otherwise; dry run, check --host, tests, clippy, fmt, review; no phone

Rank
: 3


<a id="walleye-stage2-production-image"></a>
### The production stage 2 image: the debug init's petters first, no telnet gadget, the kernel from a live list's int/ tag, a short cmdline, the slot from the bootloader's sources; one rehearsal, one run

Status
: done

Note
: proven by run 12: all 29 steps passed with b74af863

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: phone

Proof
: (1) the init for the image that STAYS on the phone: the petter as its FIRST act (reuse the debug init's supervisor over every /dev/watchdog*: item walleye-init-pets-from-first-act, research walleye-android-watchdog-read-fix: Android pets one non-secure WDT0, bark 11 s, bite 14 s, pet 10 s), NO telnet and no debug gadget (the lab's ssh by the Alpine root is the way in), the slot read from the bootloader's sources as in PR 907, the header cmdline under the budget; (2) the kernel taken from the live list's int/ tag (walleye-next-image-from-an-int-tag: int/walleye/ufs-on/v7.3/N, assembled by rhizoid assemble, pushed, read back; the two pm8916_wdt review fixes included) with kernel_tag in the image's [images.*] row; the image built twice identical, declared in device.toml, the stage 2 command and its rehearsal name it by one line each; (3) the rehearsal for real (read only) passes, the four-state walk runs again, then ONE run under a go with outcomes: all 29 steps pass with the production image: STAGE 2 IS DONE for the image that stays; (4) dry run, check --host, tests, clippy, fmt, review; no phone for the builder

Rank
: 1


<a id="walleye-declares-its-kernel-build"></a>
### walleye declares its kernel build so lpoco bringup image ensure can build it from an int/ tag: the board dtbs, our dts patch, the fuel-gauge commits as the recipe's inputs

Status
: done

Note
: DONE 2026-11-25: [kernel_builds.walleye-ufs-off] is in device.toml (the row of research/walleye-bootimage/2026-11-24/kernel-build-row.toml; attended 0.45.7 carries manifest 0.49.1). Proof: tests/host/kernel-build.sh walleye-ufs-off passes; 'lpoco-bringup image ensure walleye-ufs-off' (0.53.2) says 'in the store' at /nix/store/k951219a0339r39c47g38fcparp8sdd0-kernel-88afb4d742ff, whose sha256sum is the declared 88afb4d7...97ac. The dtbs are recipe parts of an image by sha256 (Image.gz holds none). Ufs-on and slpi kernels have their own rows.

Waits
: none

Blocked by
: walleye-lpoco-attended-carries-manifest-0-47

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: build

Proof
: following orchestration's lab-tools #373 and #375/#376 (an [images.NAME.recipe] with no image file: the procedure's boot_once runs 'lpoco-bringup image ensure NAME' and boots the store path; ensure can build the kernel from an int/ tag): this lab's device.toml declares what that build needs beyond the tag: (1) the dtbs: the board dts files under dt/ (msm8998-google-walleye.dts and the variants an [images.*] row names) as recipe inputs, copied into the tree by the recipe (the way build/build-kernel.sh does: one Makefile line), not by hand; (2) the dts patch of the lab (kernel/ topic or dt/ overlay: whatever carries the display reset and the watchdog node), (3) the fuel-gauge commits (topic/walleye-fuel-gauge-rfc, in the live list already) named by the list, not by a script; the build is declared once and reproduces a declared image byte for byte: the proof is 'lpoco bringup image ensure z21' (and one UFS-on image) equal to the declared sha256 on this host; the build-*.sh that an [images.*] row names retire as each image rebuilds (item walleye-retire-build-scripts); dry run, check --host, tests, review; no phone

Rank
: 4


<a id="walleye-install-flash-boot-rehearsal-8"></a>
### The stage 2 rehearsal for real with the production image declared: read only, the whole stdout kept

Status
: done

Note
: proven by rehearsal 8 (2026-11-23 ~21:55): 18 of 18 passed with production image b74af863 declared, nothing written, phone on Android b; research walleye-install-flash-boot-rehearsal-8-passed. Next: walleye-install-flash-boot-run under a go naming b74af863

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: phone

Proof
: procedures/rehearse-install-boot-on-the-pixel-2.rs on main after PR 937, read only, nothing written, no flash/set_active/erase/oem verb; rust-script --force; build/images linked to ~/Projects/walleye-build (the image and walleye-reboot are untracked build outputs: say that the shas equal device.toml's); the WHOLE stdout and stderr tee'd into research material: every step passes with [images.ufs-root-booted-slot-production] (sha256 b74af863e4b49e2b3ff6e656c2f9ba3b92033b1e0f74063c3c2d47b81c83d570) declared: the init gate accepts it, the header cmdline is under the budget, the AVB footer verifies, boot_a holds the debug image of runs 9-11 and the stock backup hashes to its record; one research row; the phone left on Android slot b

Rank
: 1


<a id="walleye-wifi-wcn3990"></a>
### Wi-Fi and Bluetooth: WCN3990 through ath10k snoc, firmware read from the phone's own vendor partition

Status
: open

Note
: ath10k is in mainline. The firmware is the phone's own, read from its partition at boot, never put in a repository. Research walleye-wifi-needs-the-modem: ath10k snoc is a QMI client of the modem's WLFW service, so the modem must run first; blocked on the modem items, then the build: restore wlan_msa_mem from the phone's own dtbo, enable the wifi node, tqftpserv/qrtr, board data.

Blocked by
: walleye-modem-mss-proof

About
: walleye-first-fastboot-boot

Opened
: 2026-11-18

Needs
: build

Proof
: walleye-wlan-scan: wlan0 scans and finds a network; hci0 is up

Rank
: 31


<a id="walleye-ufs-ramp-pin-by-userspace"></a>
### The ramped UFS try pins the clock low with the userspace governor: UFS devfreq on this kernel has no powersave governor (only userspace and simple_ondemand)

Status
: done

Note
: Built 2026-11-23 (walleye-builder), host side only, no phone: step 16 is now 'the UFS host's devfreq clock is pinned low (userspace governor, 50 MHz) and read back, before any load' (tools/walleye-tries/src/ufs/load.rs the_clock_is_pinned_low): reads governors, frequencies, cur_freq, max_freq; writes userspace + userspace/set_freq 50000000 (max_freq 50000000 on a node without userspace); reads back and stops before any load unless cur_freq is 50000000 AND the governor is userspace (or max_freq is 50000000): run 4 found the idle clock already 50 MHz, so the clock alone proves nothing (the review's finding, tested). Reads and keeps the gear after the pin (gear-pinned.txt; the gear before is check 15's gear-before.txt; whether the link drops to G1 and the change succeeds is NOT KNOWN YET). Source: research walleye-ufs-hold-the-clock-read. Tested on run 4's captured log (fixtures/ufs-try2-run4-ramped.out: governors 'userspace simple_ondemand', idle clock 50000000); the node's available_frequencies is not in any capture, so the first run prints it. No governor added to the config. 343 tests, clippy, fmt, lpoco-attended check (ufs-matched ok), check --host ok. NEXT: the keeper reruns the ramped try under the open go.

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: build

Proof
: from the keeper's run of the ramped try (item walleye-try-ufs-match, PR 948): it stopped at step 16 BEFORE any load because /sys/class/devfreq/1da4000.ufshc has no powersave governor, available_governors are userspace and simple_ondemand (captured text in the keeper's log and research material, PR 948); tools/walleye-tries/src/ufs/load.rs (and the procedure's step 16): the pin reads available_governors, available_frequencies, min_freq, cur_freq first (kept in the log), sets the governor to userspace, writes the LOWEST of available_frequencies (min_freq) to userspace/set_freq, reads cur_freq back and the step says 'pinned at N Hz' or says why not and STOPS before any load; the gear reads of the ramp then say what the pin did (the link at the low clock: the gear may stay 1); the ramp 64, 256, 1024 MiB with the shell polled every second and the first silent step as a result is unchanged; stand-in tests from the captured governor text of PR 948 (no typed fixture); a test where userspace is absent stops before any load; dry run, check --host, tests, clippy, fmt, review; no phone

Rank
: 1


<a id="walleye-ufs-hold-the-clock-read"></a>
### How to hold the UFS clock low on our kernel and on Android's: read the sources before the ramped try's pin is amended

Status
: done

Note
: research walleye-ufs-hold-the-clock-read recorded; the amendment is walleye-ufs-ramp-pin-by-userspace

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: research

Proof
: a research row with sources and lines, the Top Coordinator's three reads: (1) OUR kernel: the config of int/walleye/ufs-on/v7.3/1 (the .config the image was built with, and build/walleye*.config): which DEVFREQ_GOV_* are built (the keeper's captured sysfs says available_governors = userspace, simple_ondemand: PR 948) and which UFS options (SCSI_UFS_*, clock scaling); (2) MAINLINE ufshcd (drivers/ufs/core/ufshcd.c at v7.3 in ~/Projects/linux-phone-oco/linux): how clock scaling is turned off or held: the clkscale_enable sysfs attribute (what writing 0 does to the clock and the gear: does it scale UP first, does it leave the current gear), the devfreq governor interface with the userspace governor and a fixed set_freq (what each does to the gear and whether the link is re-trained), and the host-side qcom hooks (ufs-qcom.c: ufs_qcom_clk_scale_notify, gear change, the clk_ignore_unused cmdline word of our image); (3) ANDROID's kernel (the read-only remote 'android', reference tag reference/android-walleye/4.4.302-g113bd1cfa6f5, drivers/scsi/ufs/): how Android holds UFS low or turns scaling off (the sysfs attributes, the devfreq governor, the ufs-qcom clock-scaling code and the DT properties qcom,devfreq/clock-scaling) and what its init.rc and vendor props set (cite android:PATH@113bd1cfa6f5, and the init scripts of the Lineage device tree if present); (4) THE ONE WAY that Android and mainline BOTH support, named, with the exact sysfs writes and what to read back to prove the hold (the clock and the gear), and what it does NOT hold (the link gear may stay 3): the ramped try's step 16 is amended to that and its expectation names this row as its source; (5) NOT KNOWN YET named; no phone beyond a read-only sysfs read if a value is needed (the keeper's PR 948 text is on file); do NOT add a governor to the config just to pass the step

Rank
: 1


<a id="walleye-cmdline-cut-check-slot-a"></a>
### Phone check C1: fastboot boot the production image with current slot a and read whether androidboot.slot_suffix=_a arrives

Status
: done

Note
: proven by procedures/cmdline-cut-c1-on-the-pixel-2.rs run 20261125-085235: CUT at androidboot.pk=g-pxl-p (research walleye-cmdline-cut-c1-slot-a-cuts); C3 next

Blocked by
: walleye-card-read-slow

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: phone

Proof
: the line read in cmdline-cut-checks.md C1: whole tail with slot_suffix=_a, or cut at pk=g-pxl-p; kept by procedures/cmdline-cut-c1-on-the-pixel-2.rs (cmdline.txt, verdict.txt) and recorded as a research row

Rank
: 5

Witness
: person

Go until
: 2026-11-25T08:59:59+01:00


<a id="walleye-cmdline-tail-ram-try"></a>
### RAM-only try: the production image with Android b's header words by fastboot boot, no flash, no flag change: does the bootloader append its tail

Status
: done

Note
: SUPERSEDED, not run: research walleye-cmdline-tail-cut-candidates (PR 945) counted that our header (135, 149 and 373 chars) is cut at pk every time and fastboot-boot images with the same footer got the whole tail, so a header try (this item) tests what is already refuted; the discriminator is item walleye-cmdline-cut-check-slot-a (C1: fastboot boot the production image with current slot a, read /proc/cmdline). Two researchers' rows overlap (PR 945 and PR 957); both stand as sources.

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: phone

Proof
: ONE tested command, rehearsed read-only, a go that lists outcomes (ikb backlog-go --outcomes): fastboot boot of the production image b74af863 rebuilt with Android b's own 299-char header words (research walleye-cmdline-tail-cut-cause-read, candidate 2; the words from android-b-cmdline-and-boot-props.txt), nothing flashed, no set_active, flags untouched; read /proc/cmdline over the debug path of the same image family; OUTCOMES: if the six tail words (slot_suffix, want_initramfs, rootwait, ro, init=/init, force_normal_boot) appear then it proves the header decides the ABL's block (candidate 2); if they are still gone then candidate 2 is dead and slot state or boot path (1, 3) remain; then the way back, the boot chain equal; never xbl, abl, GPT, erase, purge

Rank
: 9


<a id="walleye-vendor-firmware-pull"></a>
### Pull /vendor/firmware (adsp, venus, bdwlan, wlanmdsp, ipa_fws, a540_zap, cpe_9340, BT) from the phone, read only, into ~/lab-material/walleye

Status
: done

Note
: proven by research walleye-android-read-visit-2026-11-24: 136 files, sha256sums

About
: walleye-device-config-sources-read

Opened
: 2026-11-23

Needs
: phone

Proof
: a sha256sums file in ~/lab-material/walleye/vendor-firmware-DATE listing every name the research gives

Rank
: 4


<a id="walleye-go-reads-sha-from-one-place"></a>
### The go and its gate read the image sha from one place: the gate's error says which field it wants, or ikb backlog-go takes the image sha as its own option

Status
: done

Note
: (1) and (2) done: go_decision refuses a short sha naming the field and what was found, test from the captured run-5 row; (3) ikb backlog-go --image-sha256 is asked of idealkb, until it lands the go note carries the full sha

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: build

Proof
: (1) ufs.rs go_decision and the install-boot gate (every procedure with a go_item) refuse with a message naming the field and what was found: 'the go row of ITEM must name the image sha256 (64 hex) of [images.X] in its note: found 461077869fb2 (12 hex)'; (2) a host test from run 5's printed text (the keeper's stop at check 6, PR 964): the short-form note is refused with that message, the full sha accepted; (3) ASKED of idealkb (orchestration): ikb backlog-go --image-sha256 SHA as its own option, kept on the row, so the go and the gate read one field: until it lands the note carries the sha; dry run, tests, clippy, fmt, review; no phone

Rank
: 2


<a id="walleye-procedure-links-build-images"></a>
### A fresh worktree needs build/images linked to ~/Projects/walleye-build: the procedure links it itself, or refuses with the exact fix

Status
: done

Note
: Done: Settings::for_* link build/images -> ~/Projects/walleye-build itself when the folder is absent (settings.rs link_images); a dead link or file in the way is refused with the ln -sfn command naming both paths; where walleye-build is absent (CI) nothing is made. Host tests on tempdirs; a dry run of the UFS procedure in a fresh worktree made the link. The run-5 stop text is in the session log (no phone-printed fixture exists: the test is on the filesystem, not on printed text).

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: build

Proof
: (1) checks 1-2 of the procedures that read build/images (ufs-matched, install-boot, rootfs-boots, the rehearsals) either create the link build/images -> ~/Projects/walleye-build (a symlink inside the worktree, nothing written outside it, nothing in git: build/images is ignored) or refuse with the one command that fixes it, naming the path; (2) a host test: a worktree without the link gets the fix; with it, passes; (3) the run-5 stop text (keeper PR 964: 'a fresh worktree needs build/images linked ... checks 1-2 fail without it') is the fixture; dry run, tests, clippy, fmt, review; no phone

Rank
: 2


<a id="walleye-ufs-pin-100mhz-read"></a>
### Read why 'userspace + set_freq 50 MHz' reads back 100 MHz on our kernel, from our v7.3 source and the captured text, before the pin is changed again

Status
: done

Note
: Done 2026-11-24: research walleye-ufs-pin-100mhz-read (the 100 MHz is clk_round_rate of 50 MHz on GCC_UFS_AXI_CLK, whose mainline table starts at 100 MHz, kept as previous_freq while clock scaling is idle-suspended; the pin was in force), decision 2026-11-24-walleye-ufs-pin-asserts-the-holding-setting; the builder item walleye-ufs-pin-print-its-evidence is unblocked.

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: research

Proof
: a research row with sources: (1) the v7.3 path from 'echo userspace > governor' and 'echo 50000000 > userspace/set_freq' to the ufshcd devfreq target (drivers/devfreq/governor_userspace.c, devfreq.c update_devfreq/min_freq/max_freq clamps, drivers/ufs/core/ufshcd.c ufshcd_devfreq_target, the OPP table or clk-scaling frequencies the driver registers) and what 50 MHz becomes there; (2) run 6's printed text (research walleye-ufs-try-2-run-6-pin-reads-back-100mhz): the clock was 50 MHz at idle (check 15), 100 MHz right after the governor change, max_freq 200 MHz: which line of the source explains each; (3) Android 4.4.302 for the same two writes (android:path@113bd1cfa6f5), same question; (4) says what the step must assert (the node's min_freq read back, not 50 MHz typed), whether 100 MHz is G1 or G3 on this card, and what the next run must capture (available_frequencies, min_freq, max_freq, governor, cur_freq, power_info/gear before and after the write); NOT KNOWN stays NOT KNOWN; no phone

Rank
: 1


<a id="walleye-ufs-pin-print-its-evidence"></a>
### Step 16 prints its evidence in the stop line: available_frequencies, min/max_freq, governor and cur_freq before and after the write, power_info/gear; the asserted value comes from the research

Status
: done

Note
: Built 2026-11-24: step 16 captures pin-before, pin-after-governor-write, pin-after-set-freq (+ pin-write-*, pin-scaling-log-after) and asserts governor userspace, set_freq 50000000 (max_freq on the clamp path), gear HS_GEAR1, cur_freq 50 or 100 MHz; stop line prints every reading. Host test reads run 6's captured text (fixtures ufs-try2-run6-*). Dry run, check --host, tests, clippy, fmt, programmer review done; no phone. The stand-in-free fixture of the new capture format waits for the keeper's next UFS run (item walleye-ufs-pin-capture-fixture).

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: build

Proof
: (1) the step captures to files and prints in its refusal line: governor, available_frequencies, min_freq, max_freq, cur_freq BEFORE the governor write, after the governor write, after set_freq, and power_info/gear before and after; (2) the value it asserts is what the research row walleye-ufs-pin-100mhz-read says (min_freq read from the node, or another way it names), with that row cited in the step's expectation; (3) a host test from run 6's captured text (the 100 MHz refusal) and a stand-in-free fixture of the new capture format once a run prints it; dry run, check --host, tests, clippy, fmt, review; no phone

Rank
: 1


<a id="walleye-gpt-hash-from-android-read"></a>
### Read sda's GPT hash from Android as root (read only): the same dd and sha256sum as the UFS try, expect 6cd7e48c...0174

Status
: done

Note
: proven by research walleye-android-read-visit-2026-11-24: digest equal 6cd7e48c

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: phone

Proof
: from Android b (adb root, read only, no reboot, nothing written): sz=$(cat /sys/block/sda/size); (dd if=/dev/block/sda bs=4096 count=6 2>/dev/null; dd if=/dev/block/sda bs=4096 skip=$((sz/8-5)) count=5 2>/dev/null) | sha256sum, taken in the same visit as walleye-vendor-firmware-pull: expect 6cd7e48c21bc7a1f2cea8c12dc773003ca71a8681f2b3f0c43f428d55d250174; one research row quoting the digest: equal means the debug image and Android read the disk alike and stage 2 is what changed it; different means the debug image reads it differently (stop, tell the coordinator)

Rank
: 4


<a id="walleye-ufs-pin-capture-fixture"></a>
### Save the first run's pin capture (pin-before/-after-*.txt, scaling log) as a fixture and test the step against it

Status
: open

Waits
: the keeper's next UFS try run printing the new capture

Blocked by
: walleye-ufs-pin-print-its-evidence

About
: walleye-bootimage

Opened
: 2026-11-23

Needs
: build

Proof
: host test reading the captured pin-*.txt of that run, no typed stand-in


<a id="walleye-ufs-180s-read"></a>
### Read where the 180 s comes from (the matched image's init, cmdline, a fuse) and what each run was doing at 180 s, before any new run

Status
: done

Note
: Answered by research walleye-ufs-180s-is-the-init-self-reboot: the 180 s is the matched image's z14 init rebooting after 90 beats (no hold); the link read's 170 s HS-G3 wait at idle put each load 4-5 s before it. Decision 2026-11-24-walleye-ufs-procedure-fits-the-image-not-the-image-the-procedure; build item walleye-ufs-procedure-fits-the-180s with its failing (ignored) test.

About
: walleye-ufs-match-android-z

Opened
: 2026-11-24

Needs
: research

Proof
: a research row with sources: (1) unpack the matched image (path under [images.ufs-match], read only, on the lab host) and read its initramfs init and header cmdline for 180, walleye.hold, a fuse, a watchdog timeout, a sleep; also kernel/qcom-wdt and the DT watchdog timeout (bark/bite) the image has; (2) for runs 1-3 and 8: the uptime at the first load sample from the run's files (gear-load.txt, dmesg.txt, ramp logs) against the 180 s, and where each run's last answered sample falls: does the silence always begin within seconds of 180 s; (3) why the link read took 172 s in run 8 (and what runs 1-3 took) and what in the procedure's own step order spends the first 170 s; (4) the smallest change that lets the ramp run its length (hold word on the cmdline, the init's hold file, the procedure moving the load before the slow reads) and what the next run must read back first (uptime at the load start vs the exit time); NOT KNOWN stays NOT KNOWN; no phone

Rank
: 1


<a id="walleye-ufs-procedure-fits-the-180s"></a>
### UFS procedure fits the matched image's 180 s: read the idle link once, no hold claim, each ramp step only before the init's reboot deadline

Status
: done

Note
: Landed: the idle link is read once (up at any gear works); shell_answers_and_the_deadline_is_read keeps the petter's start + 180 s in deadline.txt; each ramp step is refused when uptime + load_limit crosses deadline - 10 s and its start uptime is in gear-load.txt; the hold step and its release are gone. Proof: an_idle_slow_link_is_read_without_spending_the_reboot_budget (un-ignored) and a_step_that_would_cross_the_reboot_deadline_is_refused_and_named pass. Next: walleye-ufs-silent-ramped-pinned-try (phone, a go naming sha256 4610778...df5).

About
: walleye-ufs-match-android-z

Opened
: 2026-11-24

Needs
: build

Proof
: cargo test --lib -- --ignored an_idle_slow_link_is_read_without_spending_the_reboot_budget in tools/walleye-tries passes with its #[ignore] removed; plus a walkthrough test that a ramp step whose load_limit would cross the deadline (petter start uptime + 180 s, read from the image's kmsg) is refused and named, and the run's files keep the uptime at each step's start

Rank
: 1


<a id="walleye-ufs-unpinned-ramp-variant"></a>
### The UFS procedure runs the same read-only ramp UNPINNED (governor as found, no clock pin), gear and clock read at every step, nothing asserted about the gear

Status
: done

Note
: Built and landed: WALLEYE_UFS_PIN=unpinned (default pinned) on procedures/ufs-matched-image-on-the-pixel-2.rs; unpinned writes no clock, reads node+gear before/after every ramp step, records the gear (gear-seen-unpinned.txt), adds 2048 MiB only if time allows; 367 tests, clippy, fmt, check --host ok. Not rehearsed on the phone (keeper). Next: keeper run under a go on walleye-try-ufs-match.

About
: walleye-ufs-match-android-z

Opened
: 2026-11-24

Needs
: build

Proof
: the UFS procedure takes the pin as a choice (its own option, declared with argenv, default pinned as run 9): unpinned it skips step 16's writes (no governor or set_freq write), still reads and keeps governor, cur_freq, power_info/gear at the start of every ramp step and after it; it asserts only what run 9 asserted that is not about the pin (shell answers while the device is on the bus, GPT equal, the step ends before the deadline minus 10 s), and records the gear it saw rather than requiring HS_GEAR1 or HS_GEAR3 (runs 1 to 3 saw HS_GEAR3 under load: research walleye-ufs-try-2-run-1-gpt-equal-result and the gear-load files, cited as the source of 'expect G3, record what it is'); the ramp sizes of run 9 (64, 256, 1024 MiB) and a 2048 only if the time left allows (starts at uptime ~15 s); rehearsed read-only; host test from run 9's captured gear-load/ramp text and run 1's G3 sample as fixtures (text a phone printed); dry run, check --host, tests, clippy, fmt, review; no phone

Rank
: 1


<a id="walleye-lpoco-attended-0-45-2-lands"></a>
### Land rhizoid's bump PR 966 (lpoco-attended 0.44.3 to 0.45.2): rebase on the one-pin pass, checks green, read back from main

Status
: done

Note
: DONE by PR 991 (builder local_2e2bd77d): lpoco-attended 0.45.2 plus 145 checks of the 13 procedures as check_from(what, research:ID, ..); PR 966 closed with a comment pointing at it.

Blocked by
: walleye-checks-name-their-sources

About
: walleye-bootimage

Opened
: 2026-11-24

Needs
: build

Proof
: PR 966 (branch rhizoid/bump/lpoco-attended-0.45.2, opened by rhizoid bump) is rebased on main (the one pin is in tools/walleye-tries since PR 955, so the bump touches that one place and CI's install rev), every procedure's lpoco-attended check passes at 0.45.2 on all 13, tests, clippy and fmt pass, landed with land, read back from main; if it does not rebase, replay the bump in a branch of its own and close 966 with a comment; no phone; lands only when no keeper run is in flight

Rank
: 2


<a id="walleye-declares-ufs-on-kernel-build"></a>
### Declare the ufs-on kernel build ([kernel_builds] for int/walleye/ufs-on/v7.3/1 with the fuel-gauge and ufs-match topics) and the next image's recipe from a declared kernel

Status
: done

Note
: DONE 2026-11-25: [kernel_builds.walleye-ufs-on] in device.toml, sha256 f132e0f2...0baa, two builds equal, tests/host/kernel-build.sh walleye-ufs-on passes (research walleye-ufs-on-kernel-build-declared).

About
: walleye-bootimage

Opened
: 2026-11-24

Needs
: build

Proof
: [kernel_builds.walleye-ufs-on] declared with the tag's rev; two builds equal; tests/host/kernel-build.sh walleye-ufs-on passes; no phone

Rank
: 4


<a id="walleye-lpoco-attended-carries-manifest-0-47"></a>
### A lpoco-attended release that reads manifests with lpoco-manifest 0.47.0 (the [kernel_builds] table), asked of orchestration

Status
: done

Note
: met (orchestration 2026-11-25): lpoco-attended-v0.45.7 carries lpoco-manifest 0.49.1 (tag lpoco-manifest-v0.49.1, its Cargo.toml); walleye-declares-its-kernel-build and the walleye-tries bump may go ahead

About
: walleye-bootimage

Opened
: 2026-11-24

Needs
: build

Proof
: orchestration's lab-tools releases lpoco-attended at a version whose lpoco-manifest is 0.47.0 or newer (today lpoco-attended-v0.45.2 carries 0.46.0; tag lpoco-manifest-v0.47.0 exists, no attended release carries it); rhizoid's bump PR for the pin in tools/walleye-tries/Cargo.toml follows; then the builder puts research/walleye-bootimage/2026-11-24/kernel-build-row.toml into device.toml and the dry run in CI passes; read back from the lab-tools tags (git ls-remote --tags)

Rank
: 4


<a id="walleye-install-rw-write-procedure"></a>
### Stage 3 as ONE command: one bounded rw mount of system_<other> from our kernel, nodiscard, a bounded dd with fsync, umount, fsck, the bootchain read-back equal before and after, and its rehearsal

Status
: done

Note
: UNBLOCKED BY THE UFS RESULTS (runs 9 and 10, PR 982 and 987): sustained reads of 64 to 2048 MiB at the gear the card chooses (HS_GEAR3, 2 lanes, 200 MHz) end rc=0 with the shell answering, GPT equal, inside the image's time; the earlier silence was the matched image's own 180 s self-reboot, not UFS. NOT KNOWN YET: writes (storage-full-speed is partial because writes are untried). The stage 3 image must be built through lpoco bringup image ensure (recipe row, kernel from an int/ tag), so it follows the z21 recipe row and the declared kernel build; its init must not carry the matched image's 180 s self-reboot (use the stage 1 family's hold, HOLD_SECONDS). Order of the builder queue: land 966, z21, kernel build declared, THIS, then the go-consumed gate (before the run). | From the stage 3 verdict (research walleye-install-stage3-android-ufs-comparison-verdict, PR 708): for one rw mount with nodiscard, no fstrim, no mkfs, ufs_bsg unopened and the purge guard kept, our kernel sends the card no command class Android's did not (UNMAP: we send none, Android sent some; write SAME off in both; purge set by neither; the write booster never probed on this UFS 2.1 card; START STOP, background operations and the Hynix SAVECONFIGTIME quirk the same in both; link gear scaling in both; the differences left are power and speed). Not known yet: the Lineage fork's UFS code, the card firmware's own reactions, whether the LUN reports discard support. Runs after the stage 1 boot and UFS try 2 (item walleye-install-rw-write-test). Never: bootloader partitions, the GPT, erase, purge. | 2026-11-24 coordinator: ranked 2, the next builder item (the kernel row waits on a lpoco-attended release, item walleye-lpoco-attended-carries-manifest-0-47, so this image takes its kernel as a part by sha256, the way PR 993's z21 recipe takes z20's, and goes through lpoco bringup image ensure; the declared ufs-on kernel replaces that part when walleye-declares-ufs-on-kernel-build can land). | SPLIT 2026-11-24 (walleye-builder): into walleye-rw-write-image (the init switch and its image row) and walleye-rw-write-plumbing (module, settings, tests); this item is then the procedure file procedures/rw-write-on-the-pixel-2.rs, its rehearsal, and the dry run of all steps. | DONE (walleye-builder, 2026-11-24): procedures/rw-write-on-the-pixel-2.rs (30 steps) and procedures/rehearse-rw-write-on-the-pixel-2.rs (15), RootfsBoot::rw_write / rw_write_rehearsal (the root boot's steps in an rw mode, the rw steps in rw_write.rs), [procedures.rw-write-on-the-pixel-2] and [procedures.rehearse-rw-write-on-the-pixel-2], go item walleye-rw-write-run (needs phone, witness person, names the image's full sha256, no go open). Both dry runs pass; 386 tests, clippy, fmt clean. Nothing run on the phone. Research walleye-rw-write-procedure-built. | REVIEW FIXES: the card after the run is judged by what the run got to (nothing booted: root equal; booted: tables equal; write sent: root changed); the removal judges rm and that the file is gone and comes before fsck; fsck is reported (rc, clean line, marker), never a stop; the way back syncs and remounts ro before sending the phone away; the rw rehearsal's entry is tested to name no boot, write or send-back step.

Blocked by
: walleye-rw-write-image,walleye-rw-write-plumbing

About
: walleye-display-s6e3fa5

Opened
: 2026-11-24

Needs
: build

Proof
: procedures/rw-write-on-the-pixel-2.rs on the current lpoco-attended, a plain checklist, on the UFS-root image's kernel (a variation of the stage 1 boot command whose init mounts the target rw instead of ro: a second image or an init switch named in device.toml, never the same sha as the ro image): gates (battery; the slot Android runs from read by adb and fastboot; the partition is system_<other> by NAME only, from an allow-list); BEFORE: the bootchain read-back (every file sha256) and the GPT of every disk kept; ONE rw mount, ext4 nodiscard (no discard, no fstrim, no mkfs, ufs_bsg never opened, the purge guard kept); a bounded dd with fsync into a file under a directory, then sync, umount, fsck.ext4 -n clean; AFTER: the bootchain read-back equal to BEFORE, the GPT equal, the card's error counters and dmesg free of UFS errors; the way back (the phone resets and returns to Android; the image's written file is removed or the partition restored from the stored backup, whichever the run needs); a rehearsal command of every step but the rw mount; dry run, check --host, stand-in tests, clippy, fmt, review

Rank
: 2


<a id="walleye-go-is-consumed-by-its-run"></a>
### A go for one run ends with that run: the run's record closes the go in the same landing, so a second keeper session cannot reuse it

Status
: done

Note
: Why a second keeper could start (2026-11-24 00:07): the launcher task refuses a second run only while a session of it is RUNNING; local_4cf13bce was idle between turns waiting for the go, so my dispatch of local_ca73871e started a second live session. The phone lease (lpoco lab keeper take) was taken and released in turn, so no two touched the phone at once, but the one go was used twice (run 6, then run 7 by the older keeper which had not seen run 6). The coordinator's rule from now: before starting the keeper, list sessions of the task that are not ended and message the idle one instead of starting another; the author's rule of 2026-11-24 (one agent at a time) agrees. | 2026-11-24 coordinator: ranked 3, right after the stage 3 procedure and before its run. | DONE 2026-11-24 (walleye-builder): the go gate of every phone act (ufs boot, rootfs boot, flash boot) is ufs::go_gate = the go open AND not spent; the final gate right before the boot or the flash spends it (ufs::spend_go: an exclusive marker file ~/.local/state/walleye-go/ITEM@go_until naming the run, so two sessions asking at once cannot both win). A second run is refused with 'no go: the go of ITEM (until T) was used by RUN: the coordinator re-issues it (ikb backlog-go)'; a go given again has a new go_until, so it opens again. DEVIATION from proof (2): the item row has no time the go was given and research rows carry a date only, so the gate does not read a run record; it reads the marker the run itself leaves. Proof (3): host tests ufs::a_go_used_by_one_run_is_refused_to_the_next (run 6 then run 7 of 2026-11-24) and flash_boot::a_second_run_on_the_same_go_is_refused_before_it_flashes (fastboot not called the second time); every stand-in Settings has its own folder so a test never spends a lab go. cargo test 419 ok, clippy -D warnings, fmt. LEFT FOR THE COORDINATOR: proof (1), the keeper rule line in the keeper's brief (docs): a go is spent by the run that reached the final gate, even one that then failed - a retry needs ikb backlog-go with a new --until.

About
: walleye-bootimage

Opened
: 2026-11-24

Needs
: build

Proof
: (1) the keeper's rule in the item's note and the brief: the landing of a run under a go ends that go (ikb backlog-go --until the run's end) and says so in the record; (2) the procedures' go gate refuses a go whose item has a run recorded after the go was set (a research row or session-log entry of the run, read by id), with a message that names it: 'the go of ITEM was set at T and run R used it at T2: the coordinator re-issues it'; (3) a host test from the two keeper sessions of 2026-11-24 (run 6 by local_ca73871e at 00:10, run 7 started by local_4cf13bce at 00:15 on the same go): the second is refused; dry run, tests, clippy, fmt, review; no phone

Rank
: 3


<a id="walleye-rw-write-image"></a>
### The rw-write image: the UFS-root image whose init mounts the target rw, nodiscard, and nothing else

Status
: done

Note
: DONE (walleye-builder, 2026-11-24): build/initramfs-root-rw-write/init (production init + RW-WRITE blocks), tests/host/ufs-root-rw-init.sh (QEMU: word -> rw ext4 root and the write read back from the partition; no word -> overlay; 6 refusals write nothing; seen failing on the production init and on a copy without the /.walleye tmpfs), build/build-ufs-root-rw-write.sh (17 checks, built twice equal), [images.ufs-root-booted-slot-production-rw] sha256 cb79c97535642380d44258931facdaaba97630ea2913e08544a7e37c0531868c, image-recipe.sh passes, image ensure rebuilt it equal from the recipe. Research walleye-rw-write-image-built, decision 2026-11-24-rw-write-is-one-word-in-the-production-init. The hold script syncs before its reset and the test compares the partition tree (review of the programmer: a stray file on the card is seen). Never booted; next walleye-rw-write-plumbing.

About
: walleye-bootimage

Opened
: 2026-11-24

Needs
: build

Proof
: tests/host/ufs-root-rw-init.sh (QEMU, like ufs-root-init.sh: with the word the root is rw and a write lands in the test partition; without it the init is the ro one; a partition outside the allow-list or no slot refuses and writes nothing), image-recipe.sh for the new row

Rank
: 2


<a id="walleye-rw-write-plumbing"></a>
### walleye-tries rw_write: the gates, the before/after measures and the bounded write, tested on text a phone printed

Status
: done

Note
: Split from walleye-install-rw-write-procedure. A module tools/walleye-tries/src/rw_write.rs on the pattern of rootfs_boot.rs (the guard, the card read before and after, the boot chain and GPT equal, the way back) plus: the dd with fsync of a bounded size into a file, sync, umount, fsck.ext4 -n clean, the error counters and dmesg free of UFS errors; its settings keys in device.toml [procedures.rw-write-on-the-pixel-2] and settings.rs. Each expectation names a source (walleye-sources gate, PR 1001); fixtures are text a phone printed (research/ captures of runs 5 to 12), never typed. | DONE (walleye-builder, 2026-11-24): tools/walleye-tries/src/rw_write.rs (the gates, the judges, the one bounded write), settings Try::RwWrite and write_mib, [procedures.rw-write-on-the-pixel-2] in device.toml; 10 tests from captured run text and a known-case write on the host, the settings test reads the table; clippy, fmt clean; research walleye-rw-write-plumbing-built. NOT here: the phone-facing steps and the entry file (walleye-install-rw-write-procedure, now unblocked). The rw side of /proc/mounts is derived from run 4's capture: the first real rw run replaces it.

Blocked by
: walleye-rw-write-image

About
: walleye-bootimage

Opened
: 2026-11-24

Needs
: build

Proof
: cargo test in tools/walleye-tries from captured phone text; clippy, fmt

Rank
: 2


<a id="walleye-kernel-pd-mapper"></a>
### walleye's kernel builds carry CONFIG_QCOM_PD_MAPPER=y: plain Alpine 3.24 has no userspace pd-mapper, the kernel's own has served since 6.12

Status
: done

Note
: From orchestration 2026-11-24, by decision 2026-11-24-plain-alpine-not-nura (root is plain Alpine 3.24, not Nura). No build/*.config sets it today (git grep, c6c018f). qrtr, rmtfs and tqftpserv come from Alpine community; the apk boot.img trigger and firmware rule are lab-tools items layer-apk-bootimg-trigger and layer-firmware-rule-plain-alpine, not this lane's. Next: add it to build/walleye.config, and to the ufs-on kernel declared by walleye-declares-ufs-on-kernel-build; not into the stage 3 rw-write image's kernel part (that kernel stays the sha256 one). | DONE (walleye-builder, 2026-11-24): build/walleye.config (merged by every build-kernel.sh and build-display*.sh build) now sets CONFIG_QRTR=y, CONFIG_QRTR_SMD=y, CONFIG_QCOM_PD_MAPPER=y - defconfig has all three =m, and the symbol 'depends on NET && QRTR' (tests/fixtures/kernel-text/pd-mapper-Kconfig.txt), so QRTR had to follow or the symbol stays =m. tests/host/kernel-pd-mapper.sh: the fragments set it once and =y, no other fragment takes it back, and with a kernel tree the merged defconfig+walleye.config .config read back =y (run on the lab against linux-v7.3: pass); its selftest edits the real fragments five ways, each fails (CI job kernel-config). Not built into an image: the stage 3 rw-write image keeps its sha256 kernel; the ufs-on kernel declaration (walleye-declares-ufs-on-kernel-build) merges the same walleye.config.

About
: walleye-bootimage

Opened
: 2026-11-24

Needs
: build

Proof
: a host check that every walleye kernel config fragment the images use sets CONFIG_QCOM_PD_MAPPER=y, and the built kernel's .config read back

Rank
: 3


<a id="walleye-rw-run-1-why-no-gadget"></a>
### Why the rw-write image booted from memory but no USB gadget came up (run 1, check 14), and an instrument that tells the causes apart before run 2

Status
: done

Note
: Done 2026-11-24 by walleye-research: research walleye-rw-run-1-refused-by-booted-slot (the init's booted-slot guard refused run 1's own line; QEMU R3 counts it), decision 2026-11-24-walleye-rw-run-2-after-image-without-booted-slot, build items walleye-rw-image-without-booted-slot and walleye-rw-write-reads-pstore-on-a-stop, failing test in rw_write.rs (ignored until the first item).

About
: walleye-bootimage

Opened
: 2026-11-24

Needs
: research

Proof
: a research row naming the cause from a capture, and a test that fails before the fix

Rank
: 2


<a id="walleye-rw-image-without-booted-slot"></a>
### The rw-write image again without walleye.booted-slot (it boots from memory with the other slot's root), and check 2 refusing any rw image that carries the word

Status
: done

Note
: DONE (walleye-builder, 2026-11-24): recipe cmdline without walleye.booted-slot; new image sha256 1bfb3667305df216049d7913777503fcc363ac2affba5f1708fa7953ec1b7bcf (was cb79c975), rebuilt by lpoco-bringup image ensure (store h6d3g53lpqbiqw1nfkwh6s2q8mv4ky0b), image info shows the line; the Rust test the_rw_image_command_line_passes_the_inits_slot_guard_when_booted_from_memory un-ignored and passing; ufs-root-rw-init.sh gained R1 on the declared line (fails with walleye.booted-slot put back, passes without). Image name kept (renaming touches every procedure). The go item walleye-rw-write-run must name the new sha256.

About
: walleye-bootimage

Opened
: 2026-11-24

Needs
: build

Proof
: tools/walleye-tries rw_write test the_rw_image_command_line_passes_the_inits_slot_guard_when_booted_from_memory passes with its #[ignore] removed; tests/host/ufs-root-rw-init.sh passes with an R1 case booting the declared recipe's line plus androidboot.slot_suffix=_b; lpoco bringup image ensure rebuilds the new sha256

Rank
: 2


<a id="walleye-rw-write-reads-pstore-on-a-stop"></a>
### The rw write reads pstore from Android at once when no gadget comes up, and names the init's last line

Status
: done

Note
: DONE (walleye-builder, 2026-11-24): rw_write::the_stop_in_the_console names Refused(WHICH) / HandedOver / MountedNotHandedOver / StartedNotMounted / Nothing from console-ramoops text, test the_console_of_a_stop_names_what_the_init_got_to; RootfsBoot::way_back reads /sys/fs/pstore/console-ramoops* by adb root right after the phone is back on Android (before any other reboot), keeps it as pstore-console.txt in the run's folder and says what the init got to; read only, a failed read is NOT KNOWN YET. HONEST LIMIT: the fixtures are the real rw init's kernel-log lines cut from its QEMU proof at loglevel=7 (tools/walleye-tries/fixtures/rw-pstore-qemu-*.txt), not a phone's pstore: none of a refused or handing-over rw boot exists (run 1's was lost) - how a phone's console-ramoops frames those lines is not known yet; run 2 shows it.

About
: walleye-bootimage

Opened
: 2026-11-24

Needs
: build

Proof
: a rw_write unit test on captured console-ramoops text (fixtures: one refused, one handing-over, one empty) that names refused-WHICH, handed-over, mounted-not-handed-over or nothing

Rank
: 2


<a id="walleye-run-uses-ensured-image-not-build-file"></a>
### A run takes its image from lpoco bringup image ensure by sha256, never a file in walleye-build that may be stale

Status
: done

Note
: DONE for the rootfs boot and the rw write (walleye-builder, 2026-11-24): the image step asks lpoco-bringup image ensure when the build file's sha256 is not the declared one, replaces the file (copy hashed again before the rename) when the ensured file equals the declared sha256, and otherwise stops before any phone step. NOT done: the display and touch tries check only the SHA256SUMS beside the file and ensure never refreshes it, so they can still run on a stale build file; the keeper's waits ending by their own pid is not this tool's.

About
: walleye-bootimage

Opened
: 2026-11-24

Needs
: build

Proof
: a test where a stale build file makes the run refuse before any phone step

Rank
: 3


<a id="walleye-rw-fsck-unmounted-from-android"></a>
### From Android slot b, read only: e2fsck -fn on the unmounted system_a (by-name), to judge run 2's mounted-root fsck counts

Status
: done

Note
: Done by the keeper (PR 1021): rc 0, passes 1-4 clean, superblock totals stale. Judged in research walleye-rw-fsck-counts-stale-superblock: not damage. The clean end (umount or remount ro before the reboot) and its proof (e2fsck -fn with no 'wrong' line after the next rw boot) go to walleye-rw-write-way-back-after-bootloader.

About
: walleye-bootimage

Opened
: 2026-11-24

Needs
: phone

Proof
: e2fsck -fn exit 0 with no 'wrong' line, kept as text in research

Rank
: 2


<a id="walleye-rw-write-way-back-after-bootloader"></a>
### rw-write procedure: after step 24 (to the bootloader, fastboot reboot) Android was not back within 240 s at check 26; the way back's leg 1 fastboot reboot brought it

Status
: done

Note
: proven by run 5 (30/30; the way back from the bootloader and the init's own clean end; e2fsck -fn clean)

About
: walleye-bootimage

Opened
: 2026-11-24

Needs
: phone

Proof
: rw write run 3: all 30 steps pass and e2fsck -fn from Android prints no 'wrong' line

Rank
: 2


<a id="walleye-rw-write-run"></a>
### The rw write on the phone: the rw-write image booted once, one bounded file written into the other slot's system partition

Status
: done

Note
: Run 5 proven: 30/30, the init's end reached fastboot by itself, e2fsck -fn from Android b clean (research walleye-rw-write-run-5-30-steps-clean-end-fsck-clean, folder rw-write-20261124-190730).
go until 2026-11-24T19:19:34+01:00, outcomes: used by run 5 (2026-11-24T19:19:34+01:00): 30/30 passed, clean end reached fastboot by itself, e2fsck -fn from Android b clean; stage 3 passes (research walleye-rw-write-run-5-30-steps-clean-end-fsck-clean)

About
: walleye-bootimage

Opened
: 2026-11-24

Needs
: phone

Proof
: procedures/rw-write-on-the-pixel-2.rs passes all 30 steps

Rank
: 2

Witness
: person

Go until
: 2026-11-24T19:19:34+01:00


<a id="walleye-rw-clean-end-who-holds-root"></a>
### The rw boot's clean end: what holds the Alpine root open for writing, and the way Alpine itself ends a rw root, so run 4 leaves system_a cleanly unmounted

Status
: done

Note
: Decision 2026-11-24-rw-root-ends-through-alpines-shutdown-level, research walleye-rw-clean-end-holders-and-alpine-path, test tests/host/rw-root-clean-end.sh (fails today), build item walleye-rw-end-through-openrc-mount-ro.

About
: walleye-bootimage

Opened
: 2026-11-24

Needs
: research

Proof
: a decision row, and a QEMU test where the rw boot's end leaves the root clean (e2fsck -fn no 'wrong' line) that fails today

Rank
: 2


<a id="walleye-procedures-run-own-cli"></a>
### Walleye's procedures and keepers run the CLI its own steps crate builds (cargo run --manifest-path tools/walleye-tries/Cargo.toml), never the host's ~/.local/bin/lpoco-attended

Status
: done

Note
: From orchestration 2026-11-24 (docs item attended-pin-is-one-pin, rank 2, docs #884): the host binary sits in no lab.toml pin, so neither follow nor lpoco host check sees it; run 3's keeper found 0.44.3 refusing main's device.toml and installed 0.45.4 by hand (old kept as ~/.local/bin/lpoco-attended.before-0.45.4). Each lab runs its own crate's CLI; the host binary is then retired by orchestration. Until this lands, 0.45.4 stays. | DONE 2026-11-24 (walleye-builder): bin/attended builds the lpoco-attended the steps crate's Cargo.lock names (once per revision, ~/.cache/walleye-attended/REV) and runs it; check.yml's dry-run job uses it; tests/host/no-bare-lpoco-attended.sh (seen failing on a bare call in bin/check-device-toml.sh's comment, fixed) finds no bare call and runs the CLI through bin/attended; bin/attended check passes all procedures. The host binary can now be retired by orchestration.

About
: walleye-bootimage

Opened
: 2026-11-24

Needs
: build

Proof
: a host test that no procedure, script or keeper brief in this repo calls a bare lpoco-attended; one procedure dry-run through cargo run

Rank
: 3


<a id="walleye-rw-end-through-openrc-mount-ro"></a>
### Build the rw root's clean end: shutdown level mount-ro and a bootloader service, the way back ends through init

Status
: done

Note
: From decision 2026-11-24-rw-root-ends-through-alpines-shutdown-level. Steps: (1) rootfs/runlevels: 'shutdown mount-ro' between killprocs and savecache (the QEMU test then passes); (2) an OpenRC service in the shutdown level after mount-ro: if /run/walleye/to-bootloader exists run walleye-reboot --command bootloader, else reboot -f; it must always reboot (killprocs ends the petters and the hold); its files written to /run only; (3) rootfs build and the rw image rebuilt, sha256 declared, image-recipe.sh passes, and the go names the new sha256; (4) rw_write.rs settle_rw/way back: touch /run/to-bootloader then ask init to end (reboot), wait for fastboot; keep the old way as fallback; Rust test. Nothing on the phone before the keeper's run 4. | DONE 2026-11-24 (walleye-builder): steps 1 and 2: rootfs/runlevels has 'shutdown mount-ro' after killprocs and 'shutdown walleye-end' last; rootfs/overlay/etc/init.d/walleye-end always ends in reboot -f, first running /run/walleye/walleye-reboot --command bootloader when /run/walleye/to-bootloader and the tool are there (the lab pushes both to /run/walleye over ssh: tmpfs, nothing on disk). tests/host/rw-root-clean-end.sh was seen failing, now passes in three scenarios (plain, marker with a failing tool, marker with no tool), each ending in reboot -f and an e2fsck -fn clean. HOW IT REACHES THE PHONE: only through a rebuilt rw image (a new sha256; the overlay and runlevels are in the image's rootfs); system_a is never rewritten whole. NOT DONE: step 3 (rootfs build, rw image rebuilt, sha256 declared, image-recipe.sh, the go naming it) and step 4 (rw_write.rs: push the marker and tool, ask init to end, wait for fastboot, old way as fallback, Rust test). | DONE 2026-11-24 steps 3 and 4 (walleye-builder): HOW IT REACHES system_a: the rw init (build/initramfs-root-rw-write/init) writes etc/init.d/walleye-end and links mount-ro and walleye-end into etc/runlevels/shutdown of the root it mounts rw (idempotent, nothing else of the card; refuses without mount-ro); proven in QEMU by tests/host/ufs-root-rw-init.sh and rw-root-clean-end.sh (3 scenarios, the init's own file sourced). NEW rw image sha256 2477276882987c8e1330f56b91cb07bac2afdcbe97e7b03e72b127f2bb69b54f (ramdisk 7423aa8db6fd141c3eb8fa9f3dc3362107e5f6bd5ee353dbdd59f91aa4b16b15; built twice equal by build-ufs-root-rw-write.sh, 22 checks ok, device.toml updated, image-recipe.sh passes, ensure took it into the store; copies in ~/Projects/walleye-build/NOT-TO-BOOT-ufs-on-images-ufs-root-booted-slot-production-rw/*-clean-end*). The old image 1bfb3667 is replaced: a go must name the new sha256. rw_write way back: the_clean_end_is_tried pushes the tool and marker to /run/walleye, asks init to end (busybox reboot), waits for fastboot, fastboot reboot; not reached -> the old way (settle, bootloader try, forced) runs. 401 walleye-tries tests, clippy, fmt, bin/attended check. Proof still to come from the phone: run 4 (e2fsck -fn from Android, no 'wrong' line); nothing was done on the phone.

About
: walleye-bootimage

Opened
: 2026-11-24

Needs
: build

Proof
: tests/host/rw-root-clean-end.sh passes (fails today); image rebuilt from the recipe equal; then rw write run 4: e2fsck -fn from Android prints no 'wrong' line

Rank
: 2


<a id="walleye-rw-image-header-equals-recipe"></a>
### The rw image is built from its recipe and nothing else: its header's command line equals the recipe's, checked by the image step and check 2 on the image file itself

Status
: done

Note
: Run 4 (PR 1039) stopped at check 14 like run 1: the image booted (2477276882987c8e...b54f, PR 1035) carries 'walleye.root=system_a walleye.booted-slot walleye.rw' in its header (coordinator read with strings, 2026-11-24), while [images.ufs-root-booted-slot-production-rw.recipe] cmdline lacks walleye.booted-slot. It was built by build/build-ufs-root-rw-write.sh, whose command line still adds the word, and device.toml's sha256 was set to that output; image ensure found the sha in the store and did not rebuild from the recipe; check 2 (PR 1016) did not read the image file's header. Fix: (1) the rw image only through lpoco bringup image ensure from its recipe, the build script either removed or made to take the recipe's cmdline; (2) image-recipe.sh rebuilds from the recipe in a clean store and compares the sha256; (3) check 2 reads the header of the file it will boot and refuses walleye.booted-slot or any line unequal to the recipe's. Each test seen failing on 2477...b54f first. Then the new full sha256 for run 5's go. Also: pstore was empty after run 4's self-reboot (unlike runs 4 and 7 of stage 2): the pstore instrument is not proven for the rw image, say so in the run 5 go. | DONE (walleye-builder, 2026-11-24, research walleye-rw-image-header-equals-recipe-built): build/build-ufs-root-rw-write.sh takes the cmdline from the recipe (no walleye.booted-slot); the image 07df9842b0bdd4fe22b1277fff99ca340742ca7ada3d76c260ea6a5a8cc9dd8a (ramdisk 7423aa8d..., control the production image) was built by image ensure from the recipe, equal to the declared sha256, twice (store path deleted between); device.toml declares it; tests/host/image-header-equals-recipe.sh fails on 2477...b54f and passes on it; check 2 (rootfs_boot the_image_is_the_declared_one) refuses a header unequal to the recipe's (rw_write::header_equals_recipe, tested on the captured unpack_bootimg text of 2477, seen failing first). For run 5's go: pstore was EMPTY after run 4's self-reboot (unlike stage 2 runs 4 and 7): the pstore instrument is not proven for the rw image; say so in the go. Not done here: the clean-store rebuild inside image-recipe.sh (ensure is the rebuild; here shown by deleting the store path).

About
: walleye-bootimage

Opened
: 2026-11-24

Needs
: build

Proof
: check 2 refuses 2477...b54f by its header; image-recipe.sh fails on a sha not built from the recipe; a new image whose header equals the recipe, built twice equal

Rank
: 1


<a id="walleye-ci-image-ensure-rebuild"></a>
### Walleye's images are proved by image ensure NAME --rebuild on the lab when a change touching their sha256 or recipe lands

Status
: done

Note
: 2026-11-25 builder: make land-check rebuilds every touched image with the pinned lpoco-bringup 0.51.1 (bin/install-bringup.sh); proof tests/host/land-check-rebuild.sh passes.

About
: walleye-bootimage

Opened
: 2026-11-24

Needs
: build

Proof
: a landing that sets a declared sha256 its recipe does not build is refused on the lab

Rank
: 2


<a id="walleye-wdt0-read-image"></a>
### An image whose init's first act reads WDT0 (0x17817000: EN, STS, BARK, BITE), read only, and keeps the four values where the lab reads them over ssh

Status
: done

Note
: Built 2026-11-24: image ufs-root-booted-slot-production-wdt0 sha256 17a9c21d75ebb046e90abafac322e865d3bcbb7f90a262543e5c6b72a061f642 (device.toml recipe, rebuilt equal by image ensure); proof tests/host/wdt0-init.sh passes; research walleye-wdt0-read-image-built. Never booted. The keeper's one-command try is item walleye-wdt0-try-procedure.

About
: walleye-bootimage

Opened
: 2026-11-24

Needs
: build

Proof
: test walleye-wdt0-state-at-boot (QEMU or a fixture of the init's output: the four registers read, nothing written), the recipe rebuilt equal

Rank
: 2


<a id="walleye-phone-text-captures"></a>
### Capture the phone text the host selftests need: charger, fuel-gauge, part-compare, display-late-probe and boot-chain read-back text, kept under tests/fixtures/phone-text/ with provenance lines

Status
: done

Note
: 2026-11-25 walleye-builder: the selftests that could run on captured text now do (charger-selftest, fuel-gauge-selftest on the ufs-root and Android b reads; bootchain-readback-selftest on the Android b by-name listing); what no phone has printed stays typed in charger-typed-selftest, fuel-gauge-typed-selftest, and the proc-partitions rows. Still missing, kept as walleye-phone-text-captures-rest for a keeper: our kernel's qcom-battery supply text (fg1 image), /proc/partitions read as root, the part reads of part-compare.d/touch.list on both sides, and the display-late reader's phone-side answers.

Blocked by
: walleye-kernel-text-capture-procedure

About
: walleye-bootimage

Opened
: 2026-11-24

Needs
: build

Proof
: each listed fixture file present with its provenance line, and the selftests that use them pass on them

Rank
: 3


<a id="walleye-checks-name-their-sources"></a>
### Every check in procedures/*.rs and every expectation in tests/host/*.sh names its source, host selftest fixtures are text a phone printed kept as files, and a CI gate refuses the rest

Status
: open

Note
: Host part done; left: touch input-devices and events scripts and typed fault cases, waiting on walleye-touch-text-capture (set open by the walleye coordinator 2026-11-25 so the builder queue moves on). | 2026-12-23, walleye-lab-cleanup landing 7: tests/host/pstore-t1-read.sh, pstore-t3-read.sh and ml3-ramoops-read.sh, named in the proof's point (3), are removed with their SOURCES.toml rows (in git history): that stop's readers are no longer on main. The part left here (touch scripts, typed fault cases) reads none of them.

Blocked by
: walleye-touch-text-capture

About
: walleye-bootimage

Opened
: 2026-11-24

Needs
: build

Proof
: (1) SOURCES: every check(..) step of the 13 procedures/*.rs (about 150) and every expectation of the tests/host/*.sh (96 scripts) names its source: a research row id (data/research.json), a doc (path or URL kept as a source row), or a captured-text file under the repo (research/.../ material); the convention is machine-read, and the gate is tools/walleye-sources (CI job checks-have-sources): every tests/host script has its row in tests/host/SOURCES.toml and every capture its row in tests/fixtures/phone-text/SOURCES.toml (a source, or why not yet), and in procedures/*.rs each check_from(..) cites a source that exists and no check(..) stands without one; (2) FIXTURES: every fixture of a host selftest is TEXT A PHONE PRINTED, kept as a file under tests/fixtures/phone-text/ with a provenance line (the run, the date, the research row it came from); a fixture typed as a stand-in is refused by the gate (a typed one is replaced by a captured one or its check is marked as not yet sourced and listed); (3) THE STOPS AS TEST CASES: each of today's stops is refused BEFORE its fix or carries a source AFTER it: stage 2 checks 9, 16 and 18 (the first versions assumed a first run; the amended ones cite research walleye-stage2-flash-resets-flags-documented, walleye-stage2-run-1-gpt-after-flash-finding, walleye-stage2-rerun-2-stops-at-check-9-boot-a-is-the-image, walleye-stage2-rerun-3-stops-at-check-16-flash-changes-nothing, walleye-stage2-run5-stops-at-check-18-flash-resets-unbootable-too), the stage 1 check 17 (norecovery vs noload stand-in; research walleye-rootfs-boots-run-4-check-17-wants-noload-mounts-say-norecovery) and the run 7 pstore read (the pstore readers and the ml3 ramoops reader, removed with item walleye-lab-cleanup, in git history: their source was the claim that pstore survives the reset, which research walleye-pstore-warm-reset-how-it-stands and walleye-ml3-pstore-empty do not support after a hard reset): the gate has a test that the OLD form of each is refused (a fixture of the unsourced form), and the new form passes; (4) nothing changes what a phone run does; dry run, check --host, tests, clippy, fmt, review

Rank
: 6


<a id="walleye-wdt0-try-procedure"></a>
### The WDT0 try as one command: boot the wdt0 image from memory, read the four values over ssh, judge them, restore Android

Status
: done

Note
: DONE 2026-11-25 (walleye-builder): procedures/wdt0-state-on-the-pixel-2.rs (the root boot's steps on the wdt0 image, then the step that reads /run/walleye/wdt0 and the kernel log and judges all four registers read, the readings kept in the run's wdt0.txt) and procedures/rehearse-wdt0-state-on-the-pixel-2.rs (every step but the boot); tools/walleye-tries src/wdt0.rs (the judge, 7 tests: the init's own output for the shape, a rootfs boot's phone read for the no-reading case), RootfsBoot::wdt0 mode, Settings Try::Wdt0, [procedures.wdt0-state-on-the-pixel-2] and the rehearse table in device.toml. cargo test 430 pass; bin/attended check and run --dry-run pass for both (27 and 15 steps). NOT run on the phone: the real rehearsal and the try are the keeper's, queued on walleye-wdt0-first-instant-read. No phone has printed the init's reading yet, so the judge's positive case is the init's own output with stand-in values: it proves the shape, not a state.

About
: walleye-bootimage

Opened
: 2026-11-24

Needs
: build

Proof
: test walleye-wdt0-state-at-boot judges text a phone printed (the fixture of an earlier rootfs boot's ssh read for the shape), the dry run and the rehearsal pass, nothing flashed

Rank
: 2


<a id="walleye-wdt0-first-instant-read"></a>
### Read WDT0 (0x17817000: EN, STS, BARK, BITE) at our kernel's first instant: what does the bootloader arm?

Status
: done

Note
: 2026-11-25 run: EN=0 STS=0 BARK=0x7FFFF BITE=0xFFFFF read from the kernel log (research walleye-wdt0-first-instant-readings); procedure check 17 failed because the init's /run file does not survive the hand-over - the proof test walleye-wdt0-state-at-boot is not passed as written. Next (builder): make the init copy the file where the root keeps it or make check 17 read the kernel log; rehearse; a new go only if a second boot is wanted at all (the values are already in). | 2026-11-25 coordinator: DONE by the answer, not by the procedure: the phone's own kernel log (PR 1066, research walleye-wdt0-first-instant-readings) gives EN=0 STS=0 BARK=0x7FFFF BITE=0xFFFFF at uptime 1 s, so the bootloader leaves WDT0 disarmed (the go's EN=0 outcome). The procedure's check 17 failed on /run being remounted by the root; fixed by walleye-wdt0-check17-reads-kernel-log. Measured once.

About
: walleye-bootimage

Opened
: 2026-11-25

Needs
: phone

Proof
: test walleye-wdt0-state-at-boot passes on the phone's own output: one boot of that image from memory, nothing flashed

Rank
: 2

Witness
: person


<a id="walleye-wdt0-check17-reads-kernel-log"></a>
### WDT0 procedure check 17 reads the four readings from the kernel log (or the init keeps them where the root's /run does not hide them), tested on run 1's printed lines

Status
: done

Note
: 2026-11-25 (walleye-builder): wdt0::judge takes the kernel log's readings when the file is empty (run 1: the root's fresh tmpfs on /run hid the initramfs file); both then say the four values to wdt0.txt. Proof: unit test on run 1's nine printed walleye-wdt0 lines (fixtures/wdt0-run1-dmesg.txt, from lab-material/walleye/wdt0-state-20261125-005519/read.txt) - seen failing without the fix, 433 tests pass, clippy and fmt clean. The init is unchanged: no new image.

About
: walleye-bootimage

Opened
: 2026-11-25

Needs
: build

Proof
: a unit test on run 1's dmesg lines that check 17 passes and wdt0.txt holds the four values

Rank
: 3


<a id="walleye-kernel-text-capture-procedure"></a>
### The stage 2 read-only boot keeps our kernel's text the selftests need (charger, fuel-gauge power_supply, part-compare, display-late-probe, dmesg) as fixture files with provenance lines

Status
: done

Note
: Built 2026-11-25: step 20 of procedures/rootfs-boots-on-the-pixel-2.rs (our_kernels_text_is_captured): one read-only ssh read of the power supplies' facts, the kernel log cut from the login read the clean check judged; each written to tests/fixtures/phone-text/NAME-ufs-root-DAY.cap with the run image sha256, command and date. Proof: cargo test the_kernels_text_is_captured_as_fixtures_with_provenance (436 pass, clippy and fmt clean); bin/attended run rootfs-boots-on-the-pixel-2 --dry-run lists step 20. The fixtures exist only after a real stage 2 boot (next item); the keeper adds their SOURCES.toml rows in the same change.

About
: walleye-bootimage

Opened
: 2026-11-25

Needs
: build

Proof
: the procedure's dry run lists the capture step; a unit test on a stand-in ssh shows each fixture written with its provenance line

Rank
: 3


<a id="walleye-kernel-text-capture-run"></a>
### Run the stage 2 read-only boot to capture our kernel's text as fixtures

Status
: done

Note
: proven by run 20261125-043720 (walleye-ufs-root-kernel-text-2026-11-25): fixtures with provenance and SOURCES rows; card/boot chain/flags equal by the stop-handler's read; check 25 cut by the keeper's timeout

Blocked by
: walleye-kernel-text-capture-procedure

About
: walleye-bootimage

Opened
: 2026-11-25

Needs
: phone

Proof
: tests/fixtures/phone-text holds power-supply-facts-ufs-root-DAY.cap and dmesg-ufs-root-DAY.cap with provenance headers, each with a SOURCES.toml row; the card, boot chain and flags equal after

Rank
: 4


<a id="walleye-phone-text-captures-rest"></a>
### Capture the phone text still missing for the host selftests: qcom-battery supply (fg1 image), root /proc/partitions, a part-compare pair (Android and ours), display-late reader answers

Status
: done

Note
: proven by part-compare-selftest passing on the Android b touch capture fixtures (research walleye-android-touch-capture-2026-11-25); no go involved

About
: walleye-bootimage

Opened
: 2026-11-25

Needs
: phone

Proof
: the part-compare Android capture kept under tests/fixtures/phone-text/ with its SOURCES row, and part-compare-selftest passing on it

Rank
: 5


<a id="walleye-cmdline-cut-check-slot-a-procedure"></a>
### Procedure and rehearsal for check C1: slot a flag set, fastboot boot of the production image, /proc/cmdline read over telnet, slot flag undone

Status
: done

Note
: Built: procedures/cmdline-cut-c1-on-the-pixel-2.rs and rehearse-cmdline-cut-c1-on-the-pixel-2.rs (tools/walleye-tries/src/cmdline_cut.rs; device.toml [procedures.cmdline-cut-c1-on-the-pixel-2]). Proof so far: lpoco-attended check and --dry-run pass, 442 tests pass; the rehearsal's real run on the phone is the keeper's first act, then the C1 run under the author's go. NOT KNOWN YET on the phone: the image's nc and sha256sum (the way back's push), the telnet window with /tmp/stay.

About
: walleye-bootimage

Opened
: 2026-11-25

Needs
: build

Proof
: procedures/cmdline-cut-c1-on-the-pixel-2.rs and its rehearse- pair: lpoco-attended check and --dry-run pass; the rehearsal runs every safe part; the keeper's run is one command

Rank
: 3


<a id="walleye-phone-text-captures-procedure"></a>
### Procedure and rehearsal for the remaining phone-text captures: fg1-image boot reading qcom-battery supply text, root /proc/partitions under our kernel, display-late reader answers

Status
: done

Note
: Superseded 2026-11-25 by research walleye-phone-text-already-printed-fg1-android-partitions: the fg1 qcom-battery text and Android's root /proc/partitions were already printed by earlier runs and are now fixtures with sources; no new boot procedure was built. Our kernel's own /proc/partitions needs no run: the readers read Android's. What still needs the phone is in walleye-phone-text-captures-rest.

About
: walleye-bootimage

Opened
: 2026-11-25

Needs
: build

Proof
: a procedure (a capture variant of rootfs-boots) with its rehearse- pair: check and --dry-run pass; the run writes each capture into tests/fixtures/phone-text/ with its SOURCES row; the keeper's run is one command

Rank
: 3


<a id="walleye-fastboot-reboot-twice-procedure"></a>
### Procedure and rehearsal for the timed fastboot-reboot-twice excursion (stage 1, bootloader only) with its way back

Status
: done

Note
: DONE (walleye-builder 2026-11-25): procedures/fastboot-reboot-twice-on-the-pixel-2.rs and rehearse- pair; check and --dry-run pass. Keeper: rehearse first, then the run (one command each); no go needed.

About
: walleye-bootimage

Opened
: 2026-11-25

Needs
: build

Proof
: a procedure with its rehearse- pair: check and --dry-run pass; each fastboot call's line kept with its time; the keeper's run is one command

Rank
: 3


<a id="walleye-debug-image-recipe"></a>
### A recipe row for [images.ufs-root-booted-slot-debug] so image ensure can make it: the C1 run's image is on no disk of this machine

Status
: done

Note
: Recipe landed; ensure rebuilt a0a55cd0 equal (research walleye-debug-image-recipe-rebuilt-equal); the store now serves it.

About
: walleye-bootimage

Opened
: 2026-11-25

Needs
: build

Proof
: tests/host/image-recipe.sh ufs-root-booted-slot-debug passes and lpoco bringup image ensure ufs-root-booted-slot-debug serves a0a55cd0 (or a new sha256 the row then declares, with the reason); the ramdisk's busybox carries nc and sha256sum (the C1 way back sends the reboot tool over nc)

Rank
: 2


<a id="walleye-card-read-slow"></a>
### The card read before a try (root.the_card_is_read_before) read system_a over adb at ~120 KB/s and could not finish in its 760 s bound: read why, then make the root hash finish within its bound

Status
: done

Note
: proven by rehearsal 14/14 on 2026-11-25 with check 7 in 12 s (research walleye-card-read-on-the-phone-12s)

About
: walleye-bootimage

Opened
: 2026-11-25

Needs
: phone

Proof
: the cause written as a research row from what was measured (the run folders of rootfs-boots run 5 and rw write run 5 say how long the same read took then); the rehearsal of procedures/cmdline-cut-c1-on-the-pixel-2.rs passes check 7 within its own bound

Rank
: 2


<a id="walleye-reboot-send-nc-job-control"></a>
### C1 way back: the backgrounded nc listener is stopped by busybox job control (tty input)

Status
: dropped

Note
: DROPPED 2026-12-23 by walleye-builder under item walleye-lab-cleanup (the Top Coordinator's go of 2026-12-23 on that item; research walleye-lab-inventory, group own-ufs-root-stage2: the lab's own stage 2 root went out of the lab in this landing, replaced by osfact's step 2 with proven-4-lease). Its fix landed (PR 1098) with its host test; its phone proof was to ride the next debug-image run, and the debug image, its procedure (cmdline-cut-c1) and steps module went out in this landing, so no run will carry it. NOT MEASURED: step 16 passing on the phone with no hand. | Fix landed (PR 1098, 447 host tests). Its phone proof rides on the next debug-image run (step 16 passes with no hand; record busybox nc on stdin EOF and any '[1]+ Done' line before the sha256 read); no run of its own is spent on it. Set open, rank 6, by the walleye coordinator 2026-11-25 so the timed reboot-twice try goes first.

Waits
: the next debug-image keeper run (rides on it; no boot of its own)

About
: walleye-bootimage

Opened
: 2026-11-25

Needs
: phone

Proof
: a host test of send_to_the_bootloader with a shell that stops a tty-reading background job (nc </dev/null, no prompt wait after a '&' line) passes; the next debug-image run passes its way back step 16 without a hand

Rank
: 6


<a id="walleye-cmdline-cut-after-c1"></a>
### What C1's cut (slot a, RAM boot, 1141 chars, ends at androidboot.pk) leaves to check: C3 (our image with stock header fields, flashed to boot_a) or nothing while root=PARTUUID holds

Status
: done

Note
: Answered by research walleye-cmdline-cut-after-c1-harmless: the cut is the slot-a bootloader path, any image; C2/C3 void; harmless while root=PARTUUID.

About
: walleye-bootimage

Opened
: 2026-11-25

Needs
: research

Proof
: a research row superseding walleye-cmdline-tail-cut-candidates' plan: the next check named with its outcomes, or the cut recorded as harmless with its reason

Rank
: 6


<a id="walleye-bootchain-selftest-real-partitions"></a>
### bootchain-readback-selftest reads its partition sizes from the real Android /proc/partitions fixture, not typed rows

Status
: done

Note
: proven by tests/host/bootchain-readback-selftest.sh passing (9.8 s) with each name's /proc/partitions row and size taken from tests/fixtures/phone-text/proc-partitions-android-b-2026-11-23.cap (SOURCES row of the selftest names the by-name capture; the proc-partitions capture is named in the script); no typed partition row left. The real xbl is 4052 KiB = 8104 sectors, so the XBL_SECTORS cases now pass at 8104 and refuse 24 (the typed 12 KiB stand-in is gone). Built by walleye-builder 2026-11-25.

About
: walleye-bootimage

Opened
: 2026-11-25

Needs
: build

Proof
: tests/host/bootchain-readback-selftest.sh passes with its rows taken from tests/fixtures/phone-text/proc-partitions-android-b-2026-11-23 (SOURCES row named); no typed partition row left

Rank
: 3


<a id="walleye-display-late-answers-capture"></a>
### Keep the display-late reader answers (telnet up-/hold-/count-) as printed, from the next display-late-probe run

Status
: dropped

Note
: DROPPED 2026-12-23 by walleye-builder under item walleye-lab-cleanup (whose word: the Top Coordinator's ruling of 2026-12-23 on that item, that items closed by inference are dropped, not done; research walleye-lab-inventory, group display-finished). The display-late-probe run it was to ride is not coming (item walleye-display-late-probe-poll-stripes-rc, dropped with it). Not measured: the reader's answers were never captured from the phone; tests/host/display-late-probe-selftest.sh still answers with typed stand-ins, as tests/host/SOURCES.toml says. | Split from walleye-phone-text-captures-rest 2026-11-25: the answers need the late-probe image booted; no boot is spent on them alone, they ride on the next run of tests/host/display-late-probe.sh.

Waits
: the next display-late-probe keeper run (rides on it; no boot of its own)

About
: walleye-bootimage

Opened
: 2026-11-25

Needs
: phone

Proof
: the answers kept as a fixture under tests/fixtures/phone-text/ with its SOURCES row, and display-late-probe-selftest moved onto it

Rank
: 7


<a id="walleye-touch-text-capture"></a>
### Capture the touch text the remaining checks type: /proc/bus/input/devices read-only from Android, and a touch event stream (a finger on the glass: witnessed)

Status
: open

Note
: 2026-12-23 (steward's queue triage, s-w-qt): FREE of the author: the finger was already on the glass. Run 33 (research walleye-touch-guided-run-33-picture-owns-the-glass, the author at the phone under his go) kept both texts on the lab disk: ~/lab-material/walleye/touch-guided-20261203-130318/input-devices.txt (824 bytes, our kernel 7.3.0-proven-2's /proc/bus/input/devices, Synaptics on bus 001d) and events.txt (23760 bytes, the raw event stream of his corner taps and swipe). A builder takes them as fixtures under tests/fixtures/phone-text/ with SOURCES rows naming run 33 and moves the touch checks of walleye-checks-name-their-sources onto them; no new finger is needed. Android's own /proc/bus/input/devices, if a check wants it beside ours, is one read-only adb read for the keeper at its next visit (no person). The witness field still reads person only because no record clears it yet (a gap sent to the coordinator). | From the builder 2026-11-25 (PR 1105): walleye-checks-name-their-sources has only touch input-devices/events and typed fault cases left. The events need a finger on the glass, so the author's word; batch it with the next attended touch step.

About
: walleye-bootimage

Opened
: 2026-11-25

Needs
: build

Proof
: both kept under tests/fixtures/phone-text/ with SOURCES rows; the touch checks of walleye-checks-name-their-sources moved onto them

Rank
: 8

Witness
: person


<a id="walleye-recipe-cmdline-budget-check"></a>
### A host check that every recipe's cmdline stays within the header budget (160 characters), as the retired build-ufs-root scripts checked

Status
: done

Note
: Landed: tools/walleye-cmdline-budget, run by make land-check and CI; passes device.toml today; fails a recipe over 160 (test a_recipe_over_the_budget_fails_naming_it).

About
: walleye-bootimage

Opened
: 2026-11-25

Needs
: build

Proof
: a tests/host check run by make land-check fails on a recipe cmdline over 160 characters (proved on a fake over-long row) and passes on device.toml today

Rank
: 3


<a id="walleye-slpi-image-kernel-pas"></a>
### A UFS-off image that starts remoteproc_slpi: the kernel with the PAS driver built in, the phone's own SLPI firmware in its ramdisk

Status
: done

Note
: DONE 2026-11-25 (walleye-builder): all five proofs pass on the host. (1) kernel built twice equal from int/walleye/ufs-off/v7.3/1 ([kernel_builds.walleye-ufs-off-slpi], cc051a6e...), its IKCFG shows the options =y; no new tag needed (the tag holds the list; lpoco bringup kernel assemble would refuse today: six untagged commits of topic/pmic-wdt-wake-in-suspend). (2) dtb-slpi-carveout.sh passes on the dtb 782de8ee. (3) ufs-off-image.sh passes on [images.slpi] 7c7dff61...c6bd. (4) ensure and ensure --rebuild equal. (5) the ramdisk lists slpi_v2.mdt and b00-b14, firmware outside git (build/initramfs-slpi). Image: ~/Projects/walleye-build/images-slpi/boot-slpi.img. NOT done: qrtr tools in the ramdisk (the first try reads /sys/class/remoteproc state and dmesg). Research walleye-slpi-image-built.

About
: sensors

Opened
: 2026-11-25

Needs
: build

Proof
: (1) the kernel config names the options =y and the tag's .config shows them; (2) tests/host/dtb-slpi-carveout.sh passes on the image's dtb; (3) tests/host/ufs-off-image.sh passes on the image; (4) two builds equal; (5) the ramdisk lists slpi_v2.mdt and .b00-.b14 and no firmware is in git

Rank
: 3

Image sha256
: 7c7dff6158fe86155f7179f2435ec0b070ef98eb280e338d29fb8cfee887c6bd


<a id="walleye-slpi-boot-procedure"></a>
### SLPI boot: a procedure that RAM-boots [images.slpi] and reads remoteproc and qrtr, and qrtr-lookup in its ramdisk

Status
: done

Note
: DONE 2026-11-25 (walleye-builder), parts 1 and 2: qrtr-lookup in the ramdisk, image slpi b9819427 rebuilt equal (PR 1122); procedures/slpi-boot-on-the-pixel-2.rs and rehearse-slpi-boot-on-the-pixel-2.rs over tools/walleye-tries/src/slpi_boot.rs (settings Try::SlpiBoot, device.toml [procedures.slpi-boot-on-the-pixel-2] and its rehearse- twin): gate (battery, sha256, UFS off), stored chain, card read, fastboot, flags, fastboot boot of [images.slpi] from memory, gadget-up, one telnet read (remoteproc states, kernel lines, qrtr-lookup), the answer kept in read.txt, dmesg.txt, verdict.txt, the shared way back to Android slot b, card/chain/flags read again. No go, no ssh, no slot change. lpoco-attended check --host passes on both, the 10 judge tests and the 466 of the crate pass. The judging is tested on a captured log for the negative case and on the kernel's source words for the positive (research walleye-slpi-boot-judged-words); the first real run is the first capture. NOT run on a phone: that is walleye-slpi-boot-qrtr, for the keeper.

About
: sensors

Opened
: 2026-11-25

Needs
: build

Proof
: procedures/slpi-boot-on-the-pixel-2.rs and its rehearse- pair pass on the host (gate, fastboot boot of [images.slpi] from memory, read /sys/class/remoteproc/*/state, the kernel log for remoteproc_slpi and qrtr, qrtr-lookup output, way back to Android slot b); qrtr-lookup is in the image's ramdisk, the image rebuilt twice equal and its new sha256 declared

Rank
: 3


<a id="walleye-slpi-captured-text-judges"></a>
### SLPI: the judge tests and slpi-sensor-service.sh on the captured text, and qrtr service ids 349-362 named from sources

Status
: done

Note
: 2026-11-25 builder: judge tests on the captured read and log (Rust), slpi-sensor-service-selftest.sh on the capture; ids 349-362 not known yet (research walleye-slpi-qrtr-ids-349-362-not-known); next: read sns_smgr.h of the Sensor Manager series against the ids.

About
: sensors

Opened
: 2026-11-25

Needs
: build

Proof
: the SLPI boot judge selftests and tests/health/base/slpi-sensor-service.sh pass on research/walleye-slpi-boot-qrtr/ read.txt and dmesg.txt kept as fixtures (tests/fixtures/phone-text/ with SOURCES rows); a research row names services 349-362 instance 50 from open sources (qrtr, the vendor kernel, Android's own logs), or says not known yet

Rank
: 3


<a id="walleye-image-recipes-other-images"></a>
### A recipe row for each other image an [images.*] row names, each proven by image ensure

Status
: done

Note
: Every boot image that has a control now has a recipe (PRs through 1137). Left on purpose, no recipe: z20, l6, ufs-match are the seeds every chain ends in (no control in the manifest, hand-built kernels no [kernel_builds] row matches); alpine-rootfs* (tools/walleye-rootfs) and walleye-reboot (build-reboot-bin.sh) are not boot images. Research walleye-image-recipes-remaining-are-seeds. A seed's kernel could get a recipe only once a tag rebuilds its kernel equal: then walleye-retire-build-scripts judges build-z20.sh and build-ufs-match.sh.

About
: walleye-bootimage

Opened
: 2026-11-24

Needs
: build

Proof
: tests/host/image-recipe.sh NAME passes for each, and image ensure NAME equals its declared sha256 (the rebuild-identical proofs that let a build-*.sh retire: walleye-retire-build-scripts)

Rank
: 4


<a id="walleye-manifest-schema"></a>
### walleye's device.toml names the pinned schema and its CI checks it

Status
: done

Note
: DONE 2026-11-26 (walleye-builder): device.toml's first line pins lpoco-lab-v0.53.2's schema; bin/check-device-toml.sh and tests/ci/check-device-toml.sh copied from device-template main (PR 44), the script differing by one comment word (bin/attended, for tests/host/no-bare-lpoco-attended.sh). Seen: the 13-case test fails on the old script and passes on the new; the real check reads main's device.toml with v0.53.2 pinned and newest, and refuses a copy with [connection] misspelled [conection], naming the key.

About
: walleye-bootimage

Opened
: 2026-11-18

Needs
: build

Proof
: google-walleye-lab CI fails a branch whose device.toml misspells a table, and passes main

Rank
: 5


<a id="walleye-init-from-roof"></a>
### walleye's boot images take the init lpoco bringup makes; its own init variants retire

Status
: done

Note
: proven by build/selftest-initramfs.sh (2026-11-26, nets 42 and 43) and the first phone boot of an image built by build-initramfs.sh phone: [images.nfc] dab25d7f came up with the gadget serial walleye-first-boot at 172.16.43.1 (research walleye-nfc-boot-run-1, PR 1211)

Blocked by
: walleye-nfc-dts-node-image

About
: walleye-bootimage

Opened
: 2026-11-18

Needs
: phone

Proof
: build/selftest-initramfs.sh passes with the roof's init (passed 2026-11-26, nets 42 and 43); the next keeper boot of an image built by build-initramfs.sh phone shows the gadget serial walleye-first-boot

Rank
: 7


<a id="walleye-install-steps-from-library"></a>
### tools/walleye-tries takes read_slot, mount_is_readonly and adb_write_partition from lpoco-attended 0.45.8; its own copies retire

Status
: done

Note
: Landed 2026-11-26 (walleye-builder): tools/walleye-tries on lpoco-attended 0.46.1; install.rs calls the library's adb_write_partition (phone_on(android), [connections.android] user root, allow-list system_a/system_b) and procedures/install-rootfs-on-the-pixel-2.rs the library's read_slot; its own write_command and partition_for_write retire; rw_write.rs keeps its own ro/rw mount check. Proof: crate tests 471 pass; lpoco-attended 0.46.1 check --host ok for every procedure. The rhizoid branch rhizoid/bump/lpoco-attended-0.46.1 is carried by this change: its PR, if any, is to be closed.

About
: walleye-bootimage

Opened
: 2026-11-25

Needs
: build

Proof
: tools/walleye-tries on an lpoco-attended release that reads [connections] (0.46.1 or later, rhizoid's bump); install.rs calls the library's read_slot and adb_write_partition with phone_on("android") over [connections.android] user = root after walleye's own adb root step, and their own copies are gone; rw_write.rs keeps its own mount check (it asserts rw, the library's mount_is_readonly asserts ro); the crate tests and lpoco-attended check --host for the install and rw-write procedures pass; the allow-list names only the other-slot partitions walleye's recorded decisions write

Rank
: 5


<a id="walleye-steps-claimed"></a>
### walleye claims its bring-up steps in its own base, from its records

Status
: done

Note
: 2026-11-26: every step of docs' chain is claimed by this base (117 rows; the last, test-layer-boots, open). Proof docs research/bringup-steps/2026-11-18/bringup-chain-walleye.sh passes after docs' next feed; not run against this change yet.

About
: walleye-bootimage

Opened
: 2026-11-18

Needs
: build

Proof
: docs' research/bringup-steps/2026-11-18/bringup-chain-walleye.sh passes after make feeds: every step of the chain claimed by google-walleye-lab (done with --proof and --run, or open, or not-needed with --notes)

Rank
: 6


<a id="walleye-transport-procedure"></a>
### A read-mostly procedure for the transport run: the library's android connection reads the slot, then the declared transports are checked

Status
: done

Note
: Built and landed 2026-11-26: procedures/transport-on-the-pixel-2.rs and its rehearse- pair; crate tests, fmt, clippy and bin/attended check --host pass. The adb get-serialno text and fastboot's raw getvar current-slot text are not captured yet: the first real run keeps them in transport.txt.

About
: walleye-bootimage

Opened
: 2026-11-26

Needs
: build

Proof
: procedures/transport-on-the-pixel-2.rs and its rehearse- pair pass lpoco-attended check --host and the crate tests: on Android b, walleye's adb root step, then the library's read_slot(phone_on("android")) answers b (the first live use of [connections.android], decision 2026-11-26-walleye-android-connection-user-root); then the read-only checks of walleye-transport-real-phone-run's proof (adb serial equals [fastboot]'s, reboot bootloader over adb honoured, fastboot lists current-slot b, fastboot reboot returns Android b); nothing written, flashed or set; ends on Android slot b

Rank
: 5


<a id="walleye-way-back-procedure-run"></a>
### One run of procedures/way-back-on-the-pixel-2.rs: the phone on Android, then from its bootloader

Status
: done

Note
: proven by bin/attended run way-back-on-the-pixel-2: exit 0 on Android (nothing sent), and from the bootloader (adb reboot bootloader; fastboot reboot; Android back after 31 s); slot b before and after. Run 2026-11-26 walleye-keeper.

About
: walleye-attend-program-display

Opened
: 2026-11-26

Needs
: phone

Proof
: bin/attended run way-back-on-the-pixel-2 exits 0 with the phone on Android (it says nothing was sent), and again with the phone in its bootloader by adb reboot bootloader (fastboot reboot, Android answers within back_wait); the slot Android runs from is the one it began on

Rank
: 5


<a id="walleye-display-look-step-groups-run"></a>
### One unattended run of procedures/display-stripes-on-the-pixel-2.rs on the step groups (phone_ready l7, leave_known_good), answer limit given

Status
: done

Note
: proven by run 2026-11-26-0830 (bin/attended run display-stripes-on-the-pixel-2 --answer-limit 60): 13 modules loaded, DSI-1 connected enabled, stopped at ask 12 'nobody answered' (exit 1, expected), way back left phone on Android

Blocked by
: walleye-way-back-procedure-run

About
: walleye-attend-program-display

Opened
: 2026-11-26

Needs
: phone

Proof
: bin/attended run display-stripes-on-the-pixel-2 --answer-limit 60 (unattended): boots l7 by phone_ready, loads the modules, reads the connector, stops at the first look with 'nobody answered', and the declared way back leaves the phone on Android (slot as before); exit non-zero for the unanswered look is the expected stop

Rank
: 5


<a id="walleye-adb-root-from-library"></a>
### walleye leaves adb root to the library: [connections.android] user = root runs it once per Phone (lab-tools 0.53.5)

Status
: done

Note
: proven by walleye-adb-root-from-library-run (PR 1191): transport 12/12 with the library asking adb root once, no refusal text; built in PR 1190 (decision 2026-11-26-walleye-adb-root-is-the-librarys)

About
: walleye-bootimage

Opened
: 2026-11-26

Needs
: build

Proof
: the pins move to the lab-tools release carrying adb-connection-user-root (lab-tools #456, release #457, 0.53.5); walleye's own adb root step before the library's install steps is removed (transport.rs, install.rs; android.rs's own root wait kept only where no library Phone is used); a decision amends 2026-11-26-walleye-android-connection-user-root; dry-run, check --host and stand-in tests pass; the keeper's next transport procedure run passes on the phone and its log shows the library's adb root and wait; any refusal text it prints is reported to orchestration if it differs from the stand-in

Rank
: 5


<a id="walleye-display-at-boot-step-groups-run"></a>
### One unattended run of procedures/display-at-boot-on-the-pixel-2.rs on the step groups (phone_ready b2, leave_known_good), answer limit given

Status
: done

Note
: proven by the run 2026-11-26 (research walleye-display-at-boot-step-groups-run-passed): used by run walleye-keeper; no go was open

Blocked by
: walleye-way-back-procedure-run

About
: walleye-attend-program-display

Opened
: 2026-11-26

Needs
: phone

Proof
: bin/attended run display-at-boot-on-the-pixel-2 --answer-limit 60 (unattended): boots b2 by phone_ready, every display module says ok, the connector reads connected, stops at the first look with 'nobody answered', and the declared way back leaves the phone on Android; exit non-zero for the unanswered look is the expected stop

Rank
: 5


<a id="walleye-procedures-on-step-groups"></a>
### The walleye procedures use lpoco-attended's step groups: phone_ready and leave_known_good in place of the repeated gate, boot, shell and way-back lines

Status
: in-progress

Note
: STILL OPEN: UFS ufs-matched only (procedures/ufs-matched-image-on-the-pixel-2.rs: its image is UFS-on and NOT-TO-BOOT, so it keeps its own boot until phone_ready has a gate for such an image). Done and run on the step groups before: the display look, display-at-boot, the delay bisect (any-order covered by its images), the unguided touch count on z21 and PMIC (walleye-pmic-step-groups-run). The procedures of the display look, display-at-boot, the delay bisect and the touch count on z21 went with walleye-lab-cleanup (landings 2 and 5, 2026-12-23; git keeps them): nothing is owed on them. The declared way back: decision 2026-11-26-walleye-way-back-is-a-procedure; PMIC's shape: decision 2026-11-26-walleye-pmic-one-image-two-groups. Rewritten to what stands 2026-12-23 (walleye-builder); the earlier note is in git.

Waits
: only UFS ufs-matched is left: its image is UFS-on and NOT-TO-BOOT, so it keeps its own boot until phone_ready has a gate for such an image (walleye coordinator 2026-11-26)

Blocked by
: walleye-way-back-procedure-run

About
: walleye-attend-program-display

Opened
: 2026-11-26

Needs
: build

Proof
: procedures/ufs-matched-image-on-the-pixel-2.rs on lpoco-attended (v0.37.3 or newer), once phone_ready has a gate for a UFS-on image: its repeated battery/gate/fastboot/boot/wait-for-gadget/shell lines are steps::phone_ready(kernel) and its way back is steps::leave_known_good, with only reads on Android after it; values from device.toml ([kernels], [images.*], [procedures.*]); it still reads as a checklist on one screen; dry run, bin/attended check and the stand-in tests pass; a stop anywhere still leaves the phone on Android by its declared way back

Rank
: 6


<a id="walleye-display-delay-step-groups-run"></a>
### One run of procedures/display-delay-bisect-on-the-pixel-2.rs on the step groups (phone_ready per image, leave_known_good per image, table before the last)

Status
: done

Note
: proven by run walleye-keeper 2026-11-26: 39 of 39 steps passed, five rows, way back to Android after each; result research walleye-display-delay-step-groups-run-result; used by run walleye-keeper

Blocked by
: walleye-way-back-procedure-run

About
: walleye-attend-program-display

Opened
: 2026-11-26

Needs
: phone

Proof
: bin/attended run display-delay-bisect-on-the-pixel-2: each image boots by phone_ready, its row is scored (signs counted, 13 of 13 modules ok), the way back leaves the phone on Android after each image, table.txt holds five rows; same table as the earlier bisect (research walleye-display-delay-bisect-flips-at-25s)

Rank
: 6


<a id="walleye-touch-step-groups-run"></a>
### One unattended run of procedures/touch-events-on-z21.rs on the step groups (phone_ready z21, leave_known_good), answer limit given

Status
: done

Note
: proven by walleye-touch-step-groups-run-result: boot, controller listed, EVENTS-READY, stop at the ask, way back to Android (run walleye-keeper 2026-11-26)

Blocked by
: walleye-way-back-procedure-run

About
: walleye-attend-program-display

Opened
: 2026-11-26

Needs
: phone

Proof
: bin/attended run touch-events-on-z21 --answer-limit 60 (unattended): boots z21 by phone_ready, the touch controller is listed, the reader shows EVENTS-READY, stops at the swipe ask with 'nobody answered', and the declared way back leaves the phone on Android; exit non-zero for the unanswered ask is the expected stop

Rank
: 5


<a id="walleye-pmic-step-groups-run"></a>
### One unattended run of procedures/pmic-watchdog-v1-on-the-pixel-2.rs on the step groups (two phone_ready groups, each ended by leave_known_good), answer limit given

Status
: done

Note
: proven by run walleye-keeper 2026-11-26 (walleye-pmic-step-groups-run-result); reboot and bite tests need the author

About
: walleye-attend-program-display

Opened
: 2026-11-26

Needs
: phone

Proof
: bin/attended run pmic-watchdog-v1-on-the-pixel-2 --answer-limit 60 (unattended): wdt1-a boots by phone_ready, the watchdog probed and S2 reads type 7, it stops at the first ask with 'nobody answered', and the declared way back leaves the phone on Android; exit non-zero for the unanswered ask is the expected stop

Rank
: 5


<a id="walleye-lab-way-back-shell-legs-tests"></a>
### Lab::way_back's shell legs (reboot -f, sysrq trigger, power-hold sentence, shell-answers-phone-stays-away) have tests again, in lab.rs

Status
: done

Note
: Four tests of the shell legs (reboot -f, sysrq trigger, power-hold sentence, shell-answers-phone-stays-away) back in procedures/steps/src/lab.rs, ported from a855d3a pmic the_way_back; cargo test 507 pass.

About
: walleye-attend-program-display

Opened
: 2026-11-26

Needs
: build

Proof
: cargo test in tools/walleye-tries runs four lab.rs tests for those legs, ported from the removed pmic the_way_back module (git show a855d3a:tools/walleye-tries/src/pmic.rs)

Rank
: 8


<a id="walleye-adb-root-from-library-run"></a>
### One keeper run of procedures/transport-on-the-pixel-2.rs: the library's adb root and wait are the only root asked

Status
: done

Note
: proven by bin/attended run transport-on-the-pixel-2: 12/12, library's adb root the only one (research walleye-adb-root-from-library-run-passed); transport.txt not written by this runner

About
: walleye-bootimage

Opened
: 2026-11-26

Needs
: phone

Proof
: procedures/transport-on-the-pixel-2.rs run by the keeper on Android: it passes 12/12 with no step of its own asking adb root, transport.txt kept, the run's log shows the library's adb root and wait; any refusal text it prints is reported to orchestration if it differs from the stand-in; the phone ends on Android

Rank
: 5


<a id="walleye-nfc-dts-node-image"></a>
### walleye's board dts carries the NXP NCI node (nxp,nxp-nci-i2c at 0x28) on the QUP that is Android's i2c@c1b6000, and a test image is built for one try

Status
: done

Note
: Built: [images.nfc] 3ccc7200... (research walleye-nfc-image-built). The try is walleye-nfc-nxp-nci-node (needs phone, proof nfc-present.sh) and also shows walleye-init-from-roof (serial walleye-first-boot).

About
: nfc

Opened
: 2026-11-26

Needs
: build

Proof
: a commit on a wip/walleye/nfc branch of linux-phone-oco/linux adds the node: mainline compatible nxp,nxp-nci-i2c, reg 0x28, interrupt gpio 92 level high, enable-gpios 12, firmware-gpios 93, pinctrl from Android's nfc_active (walleye-nfc-android-dtb-read); the QUP node is named from the msm8998 dtsi by its address c1b6000 and enabled; nxp-nci and nxp-nci-i2c are built (module or in); dtbs_check clean for the node; an [images.*] row with its sha256 and recipe from an int/ tag; the keeper's try runs tests/health/base/nfc-present.sh on it (walleye-nfc-nxp-nci-node)

Rank
: 7


<a id="walleye-wdt-pon-read-after-bite"></a>
### How walleye's PON registers are read after a watchdog bite

Status
: done

Note
: Answered by walleye-pon-read-after-bite-the-way and decision 2026-11-26-pon-reasons-read-in-our-image-after-a-control

About
: walleye-pmic-wdt-v1-image

Opened
: 2026-11-26

Needs
: research

Proof
: a research row answers it, with sources: how PON_REASON1, PON_ON_REASON, POFF_REASON1 and WARM_RESET_REASON1 are read after a bite on this phone, given that the charger screen has no adb and Android's dmesg is already a second boot (a Linux read on the next boot, a pstore line, or Android's own boot reason); the way chosen names what the procedure reads and when

Rank
: 8


<a id="walleye-wdt-s2-type-topic-branch"></a>
### The S2 reset type from a qcom property, as a topic/ branch of linux-phone-oco/linux with the three review blockers fixed

Status
: done

Note
: Done 2026-11-27: topic/pmic-wdt-s2-type on v7.3, tip cbdaf1c7791e, pushed and read back; blocker 3 fixed in the patch, blockers 1-2 and the small fixes are the procedure's (walleye-wdt-pon-bites-procedure). Next: walleye-wdt2-images-from-tag (an int/ tag list holding this topic).

About
: walleye-pmic-wdt-v1-image

Opened
: 2026-11-26

Needs
: build

Proof
: a topic/ branch on a mainline tag carries the patch, checkpatch-clean with a message fit for upstream; the three review blockers on the old branch origin/walleye-wdt-pon-bites-procedure are fixed and named in the commit or the PR; the old .patch file does not come back

Rank
: 8


<a id="walleye-wdt2-images-from-tag"></a>
### The wdt2-hard and wdt2-warm images rebuilt from an int/ tag, their sha256 in device.toml

Status
: done

Note
: Done 2026-11-27: tag int/walleye/ufs-off-wdt2/v7.3/1; images wdt2-hard 6694fef2 and wdt2-warm a9167b4d rebuild equal (research walleye-wdt2-images-built-from-tag); the bites procedure is walleye-wdt-pon-bites-procedure's.

About
: walleye-pmic-wdt-v1-image

Opened
: 2026-11-26

Needs
: build

Proof
: lpoco bringup kernel assemble makes an int/walleye/... tag from kernel/topics.toml with the S2 topic; [images.wdt2-hard] and [images.wdt2-warm] carry recipe and sha256, rebuild identical; the UFS-off gate and AVB pass

Rank
: 8


<a id="walleye-nfc-boot-procedure"></a>
### A procedure boots [images.nfc] from RAM and reads NFC, with the image rebuilt at walleye's net 43

Status
: done

Note
: Done 2026-11-26: procedures/nfc-boot-on-the-pixel-2.rs (steps::phone_ready(nfc), gadget serial check, nfc-present.sh run on the phone, nxp-nci lines and the clock read when it did not probe, steps::leave_known_good last); build-initramfs.sh phone builds at device.toml's net (43); [images.nfc] rebuilt dab25d7f (research walleye-nfc-image-rebuilt-at-net-43). Dry run lists 10 steps; 479 unit tests pass. Run: procedures/nfc-boot-on-the-pixel-2.rs on the lab machine, keeper only.

About
: nfc

Opened
: 2026-11-26

Needs
: build

Proof
: build-initramfs.sh phone builds at walleye's net from device.toml (decision 2026-11-26-walleye-ramdisk-on-net-43); [images.nfc] rebuilt, new sha256, rebuilds equal; procedures/nfc-boot-on-the-pixel-2.rs on the step groups: phone_ready(nfc) boots it, checks the gadget serial walleye-first-boot, runs tests/health/base/nfc-present.sh and reads dmesg for nxp-nci (and the clock if it did not probe), then leave_known_good; dry run, check --host and stand-in tests pass; short, since the roof init has no hold or petter

Rank
: 7


<a id="walleye-nfc-node-oneplus5-form"></a>
### The walleye NFC node takes the OnePlus 5 form (enable on gpio116, pull-ups on 12, 116 and 92), and the NFC boot opens nfc0 to tell VEN, clock and firmware apart

Status
: done

Note
: Done 2026-11-26 (walleye-builder): node in the OnePlus 5 form, [images.nfc] bb881ba1 rebuilt equal from its recipe, UFS-off gate passes, the procedure reads the pins, the bus and the clock around the open and names the cause; opening nfc0 itself waits for walleye-nfc-nfc0-opener-in-ramdisk (no tool in the ramdisk). Research walleye-nfc-oneplus5-image-built.

About
: nfc

Opened
: 2026-11-26

Needs
: build

Proof
: the board dts node nfc@28 follows msm8998-oneplus-common.dtsi's (research walleye-nfc-clock-and-minus-121): enable-gpios on tlmm 116, no firmware-gpios first, pinctrl pulling up 12, 116 and 92; [images.nfc] rebuilt with a new sha256, rebuilds equal, UFS-off gate passes; procedures/nfc-boot-on-the-pixel-2.rs also opens nfc0 (nfctool -d nfc0 -1, or the smallest tool the ramdisk can carry), reads /sys/kernel/debug/gpio for 12, 116, 92 and 93 before and after the open, runs i2cdetect on the bus with nfc0 open, and reads clk_summary for ln_bb_clk3; it prints which cause the answers point to (no ACK: VEN; ACK and no NCI reply: clock; firmware framing: gpio93); dry run and stand-in tests pass

Rank
: 7


<a id="walleye-nfc-nfc0-opener-in-ramdisk"></a>
### A tool that opens nfc0 in the ramdisk (netlink NFC_CMD_DEV_UP), so the NFC boot can tell VEN, clock and firmware apart

Status
: done

Note
: proven by run nfc-boot-20261126-161808: open.txt shows the kernel's answer (DEV_UP acked, rc=0, VEN gpio116 low to high); research walleye-nfc-boot-run-2

About
: nfc

Opened
: 2026-11-26

Needs
: phone

Proof
: walleye-nfc-boot-run-2: the nfc boot prints the opener's answer in open.txt (a cause, or answers) in place of 'not known yet'

Rank
: 7


<a id="walleye-nfc-boot-run-2"></a>
### Second short NFC boot: the OnePlus 5 form of the node, the pins and the bus read around the open

Status
: done

Note
: run by the keeper 2026-11-26 (nfc-boot-20261126-161808): read, dmesg, open, verdict kept; research walleye-nfc-boot-run-2

Blocked by
: walleye-nfc-nfc0-opener-in-ramdisk

About
: nfc

Opened
: 2026-11-26

Needs
: phone

Proof
: procedures/nfc-boot-on-the-pixel-2.rs run by the keeper on image nfc bb881ba1: read.txt, dmesg.txt, open.txt and verdict.txt kept; the research row says what nxp-nci logged with enable on gpio116 and the pins and bus as read

Rank
: 7


<a id="walleye-nfc-read-0x28-after-open"></a>
### NFC: read the PN553 at 0x28 after the open (plain i2c read, VEN high), then the clock if it NACKs

Status
: dropped

Note
: dropped 2026-11-26 by the walleye coordinator: the DEV_UP ack already is the chip's NCI reply over i2c (research walleye-nfc-dev-up-ack-is-the-chips-reply); a plain read adds nothing and races the bound driver. Next is the poll (walleye-nfc-poll-in-tool).

About
: nfc

Opened
: 2026-11-26

Needs
: phone

Proof
: the nfc boot's open.txt has an i2c read of 0x28 (ACK or NACK, as printed) after DEV_UP, and the research row says VEN, clock or firmware

Rank
: 8


<a id="walleye-nfc-poll-in-tool"></a>
### walleye-nfc-up --poll SECONDS: START_POLL after DEV_UP, print the target found or 'no target', and the nfc boot reads it; verdict says the chip answered NCI init

Status
: done

Note
: Built and proved on the host: 15 + 7 tool tests, 492 steps tests, binary ab2cf4c1 twice equal, ramdisk f4b6c1d7, image 019b0dce rebuilt equal twice, UFS-off gate passes (research walleye-nfc-poll-in-tool-built). Not run on the phone: walleye-nfc-poll-run-no-tag is the first run.

About
: nfc

Opened
: 2026-11-26

Needs
: build

Proof
: walleye-nfc-up unit tests with the stand-in kernel cover START_POLL, TARGETS_FOUND and the timeout; the nfc image rebuilt equal twice; tests/host/ufs-off-image.sh passes

Rank
: 7


<a id="walleye-nfc-poll-run-no-tag"></a>
### NFC boot with the poll, no tag near: the poll starts and ends 'no target' in its time (the instrument on its known case)

Status
: done

Note
: proven by research walleye-nfc-poll-no-tag-run: open.txt DEV_UP ack, poll 10 s no target rc=0, back on Android slot b

Blocked by
: walleye-nfc-poll-in-tool

About
: nfc

Opened
: 2026-11-26

Needs
: phone

Proof
: procedures/nfc-boot-on-the-pixel-2.rs run once: open.txt has DEV_UP ack, START_POLL rc=0 and 'no target' within SECONDS; the phone back on Android slot b

Rank
: 8


<a id="walleye-wdt-pon-control-read"></a>
### A no-bite control read of the PON block after a known power-off

Status
: open

Note
: 2026-12-23 (steward's queue triage, s-w-qt): WAITING on the author's hands. The lease, the restart and the slot fall-back act on a booted image; this read starts from a phone powered off by adb reboot -p and needs one power+volume-down hold to reach fastboot, which none of them gives. Its blocker walleye-tests-never-reach-the-authors-notify is done, so the notify path is no longer what holds it; his go comes with his hands, not as a wait of its own. Not moot: walleye-wdt-pon-bites-procedure and the v1 cover letter's cable-out result wait on it. Not tried, a lead for a session first: whether the bootloader's off-mode charging setting or Android's own boot reason (getprop, the second reader in decision 2026-11-26-pon-reasons-read-in-our-image-after-a-control) can stand in for the key press. | 2026-11-28: the procedure's asks now reach the author's phone directly (lpoco-attended 0.46.15, already locked in procedures/steps; his notify file in place, the Top). The first of these two to run is that path's live test: say so in its run's record. | From walleye-pon-read-after-bite-the-way. Phone off by adb reboot -p (cable in, then out), author holds power+volume-down once, lab fastboot-boots the reader image and saves 0xC0..0xCB raw; states what outlives a key press and the bootloader.\ngo until 2026-11-28T02:25:47+01:00, outcomes: If pon-block passes its PON_PERPH_SUBTYPE check and 0xC0/0xC2/0xC5/0xC7 show the power-key (KPDPWR) power-on and no warm-reset reason, then PON registers survive the power-off, the key press and the bootloader, so the bite procedure can read a bite's reason in our image. If the subtype check passes but the reason registers read cleared (zero), then the bootloader or the key path clears them, so the bite read needs another reader (Android's getprop bootreason). If pon-block prints 'none' or the subtype check fails, then regmap debugfs does not show the PON block on this image, so the next reader is Android's getprop. Author's go 2026-11-28: 'ye go PON' (relayed by the Top Coordinator).
go until 2026-11-28T18:34:41+01:00, outcomes: If pon-block passes its PON_PERPH_SUBTYPE check and 0xC0/0xC2/0xC5/0xC7 show the power-key (KPDPWR) power-on and no warm-reset reason, then PON registers survive power-off, the key press and the bootloader, so the bite procedure can read a bite's reason in our image. If the subtype passes but the reason registers read cleared, then the bootloader or the key path clears them, so the bite read needs Android's getprop bootreason. If pon-block prints 'none' or the subtype fails, regmap debugfs does not show the PON block here, so Android's getprop is next. Also the first live test of the ntfy ask path (lpoco-attended 0.46.15): the record says whether each ask reached his phone and his reply was taken. Author's go 2026-11-28: 'ok go PON' (relayed by the Top).

Waits
: the author's hands: one power+volume-down hold on the powered-off Pixel 2, so the lab can fastboot-boot the pon-read image

Blocked by
: walleye-tests-never-reach-the-authors-notify

About
: walleye-pmic-wdt-v1-image

Opened
: 2026-11-26

Needs
: phone

Proof
: the saved raw block names which of 0xC0, 0xC2, 0xC5, 0xC7 differ from the registers after an adb reboot, cable in and out

Rank
: 8

Witness
: person

Go until
: 2026-11-28T18:34:41+01:00


<a id="walleye-wdt-pon-control-procedure"></a>
### The PON control read as one procedure: power-off by adb, the author's one act, fastboot-boot the reader image, save 0xC0..0xCB raw, way back

Status
: done

Note
: Built and landed: procedures/pon-control-read-on-the-pixel-2.rs, image pon-read, /bin/pon-block; dry run passes, steps tests pass, image rebuilds equal. The run is walleye-wdt-pon-control-read (keeper, author's one hold).

About
: walleye-pmic-wdt-v1-image

Opened
: 2026-11-26

Needs
: build

Proof
: procedures/pon-control-read-on-the-pixel-2.rs (or a step group) dry-runs; the reader image's PON read is proven on the host or its image test; every step without the author run for real except the phone; it tells the author what to do at its one hands step and waits for fastboot

Rank
: 7


<a id="walleye-tas2557-try-image"></a>
### A test image with the TAS2557 pair: topic/walleye-tas2557-v3 and the overlay, the phone's own firmware in the ramdisk

Status
: open

Note
: From walleye-tas2557-driver step 3. Not booted without the keeper's queue; the firmware is the phone's own (decision 2026-11-19-walleye-tas2557-firmware-stays-on-the-phone). The supplies are unread: expect dummy-regulator notes in dmesg, not a failure.

Blocked by
: walleye-tas2557-driver

About
: walleye-audio-haptics

Opened
: 2026-11-26

Needs
: build

Proof
: one boot image (UFS-off gate and AVB pass, rebuild identical, programmer review) of a test kernel assembled from a kernel/topics.toml list holding topic/walleye-tas2557-v3 and the audio-adsp-q6 topic, the overlay merged into the walleye dtb, ~/lab-material/walleye/tas2557/tas2557s_PG21_uCDSP.bin (sha256 ffadec7e...) in the ramdisk at the path the driver asks (never git); sha256 line; then the try is queued for the keeper with backlog-needs phone, proof amp-present-0x4c/0x4d

Rank
: 8


<a id="walleye-tas2557-builds-test"></a>
### The proof walleye-tas2557-driver-builds as a Rust program with argenv: the series applies to v7.3, the binding checks, the driver builds W=1, the overlay merges

Status
: done

Note
: 2026-11-26 (walleye-builder): tools/walleye-tas2557-builds (Rust, argenv), 13 tests on the captured texts of research walleye-tas2557-v3-builds; run on the lab: pass for tip 4b5ddbd8f821 (base dtb built with symbols from int/walleye/ufs-on/v7.3/1). Programmer review fixed: binding judged by line shape (the kernel Makefile ends its checks with || true), series must start on its base, no shell in the steps, evidence writes fail the run. Left from the review, not done: the Check{name,needs,step,judge} shape for main.rs, board facts hard-coded in steps.rs, apk add pulls current edge packages (image digest pins little), shared default work dir. The proof walleye-tas2557-driver-builds is now this program.

About
: walleye-audio-haptics

Opened
: 2026-11-26

Needs
: build

Proof
: cargo test in the program passes against the captured outputs of research walleye-tas2557-v3-builds, and its run on the lab prints pass for the topic's tip

Rank
: 9


<a id="walleye-tas2557-builds-review-left"></a>
### walleye-tas2557-builds: the review's leftovers - main.rs as one Check list, board facts out of steps.rs into data, apk add pinned beyond a digest

Status
: open

Note
: From the builder's report on PR 1229 (walleye coordinator 2026-11-26).

About
: walleye-tas2557-driver

Opened
: 2026-11-26

Needs
: build

Proof
: the tool's tests pass after the change and the programmer review finds none of the three

Rank
: 40


<a id="walleye-pon-block-reads-type"></a>
### pon-block also reads the PON TYPE register (0x804), so a reading proves it came from the PON regmap

Status
: done

Note
: Built 2026-11-26 (walleye-builder): pon-block reads TYPE 0x804 (raw) and SUBTYPE 0x805 and prints a block only for 04|05, else a refused line; the value comes from pm8941-pwrkey.c / qpnp-power-on.c (research walleye-pon-subtype-values, decision 2026-11-26-pon-block-judges-the-subtype-prints-the-type), not from 0x804, which no source names. Selftest 2 refusal cases, 5 steps tests; image pon-read rebuilt equal, ramdisk b252dda6, image 3f4fe056, UFS-off gate passes.

About
: walleye-pmic-wdt-v1-image

Opened
: 2026-11-26

Needs
: build

Proof
: pon-block's selftest and tests cover a regmap whose 0x805 reads 04|05 (accepted) and one that reads anything else or fails (refused, printed as such), 0x804 printed raw; image pon-read rebuilt equal; tests/host/ufs-off-image.sh passes

Rank
: 7


<a id="walleye-ufs-opp-table-image"></a>
### A UFS image with an operating-points table for the ufshc node that holds HS-G3, so the link stays at gear 3 under load: the patch candidate the upstreams lane wants measured

Status
: dropped

Note
: dropped 2026-11-26 by the walleye coordinator: decision 2026-11-26-walleye-ufs-stays-on-the-legacy-freq-table (an OPP table of msm8998's clocks caps at G2; research walleye-ufs-opp-g3-needs-201mhz).

About
: walleye-ufs-match-android-z

Opened
: 2026-11-26

Needs
: build

Proof
: an OPP-table image holding G3 under load

Rank
: 8


<a id="walleye-part-builds-reboot-nfc-up"></a>
### Declare [part_builds.walleye-reboot] and [part_builds.walleye-nfc-up] (lab-tools 0.53.7) and retire build-reboot-bin.sh and build-nfc-up-bin.sh

Status
: dropped

Note
: DROPPED 2026-12-23 by walleye-builder under item walleye-lab-cleanup (the Top's ruling of 2026-12-23 on that item: dropped, not marked done; and the coordinator's word of 2026-12-23 naming this one). Why, in the coordinator's word: its chain (the author's NFC tag poll and the PON control read on old images, which it waited on) goes with the cleanup. NOT measured: the reboot and nfc-up parts built and run on the phone. As this landing leaves the repository: build-reboot-bin.sh, build-nfc-up-bin.sh, [images.walleye-reboot] and [images.walleye-nfc-up] stay; the inventory had this item as fold, into walleye-takes-lpoco-lease-petter (lab-tools' restart2 in place of walleye-reboot). | Scope (orchestration 2026-11-27, docs #942, lab-tools part-ramdisk-packs-parts done): declare [part_builds.walleye-reboot] with repo, rev (holding the crate and its Cargo.lock), crate, bin and sha 8f141f1b2973fd8fa1eaa433f55c26ca60538395c12407cb39c24c721ecf17f8 (nix rebuilds it equal twice); measure walleye-nfc-up the same way; retire build-reboot-bin.sh and build-nfc-up-bin.sh. [images.walleye-reboot] and every image packing it change sha once: re-prove nfc and pon-read (rebuild equal, UFS-off gate, one no-tag poll run). The ramdisk stays a script until lab-tools part-busybox-recipe. Research walleye-part-builds-nix-bytes-differ.

Waits
: the author's NFC tag poll and PON control read run (decision 2026-11-27-walleye-tools-keep-scripts-until-ramdisk-packs-parts)

About
: walleye-retire-build-scripts

Opened
: 2026-11-27

Needs
: build

Proof
: lpoco bringup image ensure --rebuild walleye-reboot and walleye-nfc-up each prove the declared sha256; the ramdisks that pack them rebuild equal; tests/host/ufs-off-image.sh passes; the two scripts removed

Rank
: 30


<a id="walleye-wdt-s2-binding-patch"></a>
### The dt-bindings patch for qcom,s2-type in qcom,pm8916-wdt.yaml, first in the series, dt_binding_check clean

Status
: open

Note
: From walleye-wdt-s2-type-topic-branch: the driver patch reads qcom,s2-type (1 warm, 4 shutdown, 7 hard, default 7) and the binding does not name it yet. Upstream only matters if the four bites say a warm type is wanted (walleye-wdt-bite-pon-reasons-read).

About
: walleye-pmic-wdt-v1-image

Opened
: 2026-11-27

Needs
: build

Proof
: a patch on topic/pmic-wdt-s2-type (or its own topic) before the driver patch, dt_binding_check run in the container of docs research/upstream-forks/2026-11-19/dt-checks-in-a-container.md, checkpatch --strict clean but for the sign-off

Rank
: 45


<a id="walleye-topics-retagged"></a>
### Retag walleye's topic branches: each carried commit's subject TAG(item): ..., code unchanged, upstream-item rows for each

Status
: done

Note
: Retagged 2026-11-27 on the fork: topic/pmic-wdt-wake-in-suspend, topic/pmic-wdt-s2-type, topic/ufs-match-android, topic/walleye-fuel-gauge-rfc and the archives archive/pmic-wdt-e123d3bff, archive/ufs-match-android-3644090c7 carry OURS(item): subjects; tip tree hashes equal; old tips kept as tags pre-retag/2026-11-27/*; upstream-item row pmic-wdt-s2-type added (docs #945); lpoco bringup kernel assemble accepted all four lists (ufs-off, ufs-on and the two frozen); the two frozen lists' trees equal their /1 tags. Not retagged (in no list): walleye-drv2624, -panel-s6e3fa5, -audio-adsp-q6, -mdss-reset, -tas2557-v3, ufs-hynix-quirks, pmic-wdt-next-prep.

About
: walleye-pmic-wdt-v1-image

Opened
: 2026-11-27

Needs
: build

Proof
: for each topic in kernel/topics.toml lists (wake-in-suspend, ufs-match-android, pmic-wdt-s2-type, ...): the old tip kept as a tag or branch, tip tree hash equal before and after, git range-diff shows subject lines only; bin/check-fork-tags.sh passes; tad q carried (docs) lists every carried commit's item; lpoco bringup kernel assemble accepts the shipped ufs-off list

Rank
: 7


<a id="walleye-busybox-part"></a>
### The ramdisks' busybox from lab-tools [part_builds] (nixpkgs static aarch64 1.37.0, musl) in place of build-busybox.sh's 1.36.1

Status
: open

Note
: 2026-12-23 (steward's queue triage, s-w-qt): FREE of the author. It waited for the NFC tag poll and the PON control read to run on today's images first, so that their image sha256 would not change under them; neither will run soon on those images - the tag poll moves to research walleye-nfc-peer-to-peer-with-surya and the PON read waits on the author's hands - so the swap goes now and those runs take the rebuilt images (their proof's one unattended RAM boot of a changed image is the check). The cleanup folds walleye-part-builds-reboot-nfc-up into walleye-retire-build-scripts; this goes with it. | From lab-tools 0.53.8 part-busybox-recipe (orchestration 2026-11-27). The ramdisk recipe itself waits on lab-tools part-gen-init-cpio-pin. Same window as decision 2026-11-27-walleye-tools-keep-scripts-until-ramdisk-packs-parts.

Waits
: nothing of the author: a builder's change; this text stands in for an empty waits only because no record clears waits yet

About
: walleye-retire-build-scripts

Opened
: 2026-11-27

Needs
: build

Proof
: [part_builds.busybox] --rebuild proves sha 7593d31b...; the ramdisks rebuild equal; tests/host/ufs-off-image.sh passes; one unattended RAM boot of a busybox-changed image reaches its banner and the way back passes (a version change is tested on the phone)

Rank
: 30


<a id="walleye-ramdisk-by-roof-writer"></a>
### build-initramfs.sh packs with lpoco bringup initramfs build in place of gen_init_cpio, then the ramdisk is a recipe

Status
: open

Note
: 2026-12-23 (steward's queue triage, s-w-qt): FREE of the author, as walleye-busybox-part: the runs it waited for (NFC tag poll, PON control read) no longer run on today's images soon, so the one sha change goes now and they take the rebuilt images. The inventory keeps build/build-initramfs.sh until this lands (it still packs the nfc ramdisk). | From lab-tools part-gen-init-cpio-pin (docs #947, orchestration via the Top 2026-11-27): the cpio is the same, gzip bytes differ, so walleye's image sha changes once - in the same window as decision 2026-11-27-walleye-tools-keep-scripts-until-ramdisk-packs-parts.

Waits
: nothing of the author: a builder's change; this text stands in for an empty waits only because no record clears waits yet

About
: walleye-retire-build-scripts

Opened
: 2026-11-27

Needs
: build

Proof
: the uncompressed cpio equals gen_init_cpio -t 0's for each ramdisk spec; the ramdisks and every image packing them rebuild equal with their new sha256; tests/host/ufs-off-image.sh passes; one unattended RAM boot of a re-shaed image reaches its banner and the way back passes

Rank
: 30


<a id="walleye-modem-mss-dtb"></a>
### The modem variant dtb: remoteproc_mss okay on the phone's running memory layout and the phone's firmware names, with its host test

Status
: done

Note
: dt/msm8998-google-walleye-modem.dts (the board dts plus &remoteproc_mss okay, firmware-name qcom/msm8998/google/walleye/mba.mbn and modem.mdt) builds on the int/walleye/ufs-on/v7.3/1 tree; tests/host/dtb-modem-mss.sh passes on it and fails on the board dtb; its selftest runs 10 known bad cases. Not known yet: where the modem's rmtfs block belongs on this phone (the running fdt names none; rmtfs_mem stays mainline's 0x88f00000).

About
: walleye-modem-mss-proof

Opened
: 2026-11-27

Needs
: build

Proof
: walleye-dtb-modem-mss

Rank
: 21


<a id="walleye-modem-firmware-push-procedure"></a>
### The modem boot as a procedure: boot image modem from memory, push the firmware tar (firmware-recv, nc), modem-up, read the remoteproc state, the kernel's modem lines and qrtr-lookup

Status
: done

Note
: Built: procedures/modem-boot-on-the-pixel-2.rs and its rehearsal (steps/src/modem_boot.rs). The push is a Rust TcpStream copy (no nc on the host); each step checks the init's 180 s window. Host proof: 13 modem_boot tests, 519 steps tests, both dry runs. The rehearsal on the phone is the keeper's: walleye-modem-boot-rehearsal-run, which now gates walleye-try-modem-mss.

Blocked by
: walleye-modem-mss-image

About
: walleye-modem-mss-proof

Opened
: 2026-11-27

Needs
: build

Proof
: walleye-modem-boot-rehearsal

Rank
: 21


<a id="walleye-try-modem-mss"></a>
### The first modem boot on the phone: image modem, the firmware pushed, modem-up; read whether remoteproc_mss runs and where rmtfs's block belongs

Status
: done

Note
: proven by bin/attended run modem-boot-on-the-pixel-2, 21 of 21 passed 2026-11-27 (research walleye-modem-mss-first-boot): remoteproc modem running, qrtr 38 services; used by run 1

Blocked by
: walleye-modem-boot-rehearsal-run

About
: walleye-modem-mss-proof

Opened
: 2026-11-27

Needs
: phone

Proof
: walleye-modem-mss-proof

Rank
: 21


<a id="walleye-modem-boot-rehearsal-run"></a>
### Rehearse the modem boot on the phone: every step but the boot, the push and the read

Status
: done

Note
: proven by bin/attended run rehearse-modem-boot-on-the-pixel-2: all 14 steps passed 2026-11-27 (image, firmware tar sha256, UFS-off gate, boot chain, card 6 disks + system_a hashed before/after, slot flags as before, way back leg 1 in 31 s); next walleye-try-modem-mss

Blocked by
: walleye-modem-firmware-push-procedure

About
: walleye-modem-mss-proof

Opened
: 2026-11-27

Needs
: phone

Proof
: walleye-modem-boot-rehearsal

Rank
: 20


<a id="walleye-modem-up-check"></a>
### A suite check that the modem is up: remoteproc_mss running and qrtr lists the modem's services, read in the modem boot

Status
: done

Note
: check, selftest on captured text, procedure hook landed; the docs tests row (proves present) is orchestration's to add; next: the modem boot run proves walleye-modem-mss-proof

About
: walleye-modem-mss-proof

Opened
: 2026-11-27

Needs
: build

Proof
: tests/health/base/modem-up.sh prints pass|fail|skip with the services counted, passes on the kept files of run modem-boot-20261127-1042 and fails on a stand-in without the remoteproc line; the modem boot procedure runs it; a docs tests row says it proves present

Rank
: 20


<a id="walleye-modem-boot-run-2"></a>
### Second modem boot: modem-up.sh runs live in the boot and passes again (the check measured on a fresh run, not the run it was written from)

Status
: done

Note
: proven by bin/attended run modem-boot-on-the-pixel-2, 21 of 21 passed, run modem-boot-20261127-112433: modem-up-check pass, 38 qrtr services, rmtfs opens equal run 1 (research walleye-modem-mss-second-boot); used by run 2

About
: walleye-modem-mss-proof

Opened
: 2026-11-27

Needs
: phone

Proof
: procedures/modem-boot-on-the-pixel-2.rs run once: modem-up-check.txt prints pass with the services counted; the count and the rmtfs opens are compared with run modem-boot-20261127-1042 in the research row; the phone back on Android slot b

Rank
: 20


<a id="walleye-modem-to-calls-way"></a>
### From modem up to calls: what walleye needs after remoteproc_mss - pd-mapper, tqftpserv, QMI over qrtr (libqmi, ModemManager), IMEI read, the SIM, voice (q6voice/audio)

Status
: done

Note
: Researched 2026-11-27: research walleye-modem-to-calls-how-it-stands, decision 2026-11-27-walleye-calls-signalling-first-audio-last, steps walleye-modem-qmi-ids-read .. walleye-modem-q6voice-port.

About
: modem-calls

Opened
: 2026-11-27

Needs
: research

Proof
: a research row with sources (postmarketOS msm8998 devices, linux-msm, ModemManager QRTR support, the first boot's 38 services) naming the steps in order, each with its proof test, and which needs the author (a SIM placed, a call)

Rank
: 21


<a id="walleye-modem-qmi-ids-read"></a>
### Read the modem over QMI, read only: qmicli over qrtr, DMS get-ids (IMEI) and the qrtr service list, on the existing modem image

Status
: done

Note
: proven by bin/attended run modem-boot-on-the-pixel-2, 22 of 22 passed, run modem-boot-20261127-124252: a 15-digit IMEI read over qrtr://0 (research walleye-modem-qmi-ids-read-run-3); used by run 3

Blocked by
: walleye-modem-qmicli-qrtr-enabled

About
: modem-calls

Opened
: 2026-11-27

Needs
: phone

Proof
: tests/health/base/modem-calls.sh: modem-imei-read passes (a 15-digit IMEI read) on the modem boot's output; the IMEI is kept in ~/lab-material, not git

Rank
: 21


<a id="walleye-modem-sim-registers"></a>
### With a SIM: unlock state, registration on the network, one SMS received

Status
: open

Note
: 2026-12-23 (steward's queue triage, s-w-qt): WAITING on the author's hands, correctly: the card is the one thing nothing else replaces. The SMS need not be his: surya has a SIM of its own (surya-lab item surya-sim-back-measured), so once walleye registers, surya can send the SMS if its modem runs then; otherwise he sends it. | Say before: what to expect (state registered, operator name) and what to check. The author places the SIM and sends the SMS. One card, agreed 2026-12-23 with surya's coordinator: walleye uses surya's test SIM first (surya needs it only after its wipe, for calls, SMS and data on its installed Debian, item surya-sim-back-measured); it stays in the Pixel 2 until walleye's card runs are done, then moves to surya in the same visit as surya's other two hand jobs (a cable in the headphone jack, a hand over the proximity sensor). Walleye tells surya's coordinator when its card runs are done.

Waits
: the author's hands: surya's test SIM card (out of its phone since 17 November) in the Pixel 2's nano-SIM tray; one card for both lanes - walleye first, agreed with surya's coordinator 2026-12-23

Blocked by
: walleye-modem-mm-sees-modem

About
: modem-calls

Opened
: 2026-11-27

Needs
: phone

Proof
: tests/health/base/modem-calls.sh: modem-sim-present and modem-registered pass; an SMS reaches mmcli -m 0 --messaging-list-sms (the author sends it)

Rank
: 23

Witness
: person


<a id="walleye-modem-call-signalling"></a>
### Call signalling without audio: mmcli --voice-create-call, start, hangup; an incoming call is seen

Status
: open

Note
: 2026-12-23 (steward's queue triage, s-w-qt): WAITING on the author's hands for the card only. The number to ring, or the ring, can come from surya's own SIM (surya-lab item surya-sim-back-measured) when its modem runs; otherwise from him. | The author names the number to ring, or rings the phone. Audio is not part of this item. One card, agreed 2026-12-23 with surya's coordinator: walleye uses surya's test SIM first (surya needs it only after its wipe, for calls, SMS and data on its installed Debian, item surya-sim-back-measured); it stays in the Pixel 2 until walleye's card runs are done, then moves to surya in the same visit as surya's other two hand jobs (a cable in the headphone jack, a hand over the proximity sensor). Walleye tells surya's coordinator when its card runs are done.

Waits
: the author's hands: surya's test SIM card (out of its phone since 17 November) in the Pixel 2's nano-SIM tray; one card for both lanes - walleye first, agreed with surya's coordinator 2026-12-23

Blocked by
: walleye-modem-sim-registers

About
: modem-calls

Opened
: 2026-11-27

Needs
: phone

Proof
: tests/health/base/modem-calls.sh: modem-call-signalling passes (the call reaches state active or ringing-out, then terminated)

Rank
: 24

Witness
: person


<a id="walleye-modem-q6voice-port"></a>
### Call audio: diff the q6voice series (sdm845-mainline wip/q6voice, sc7280-mainline PR 27) against walleye's kernel and the Pixel 2 earpiece/mic route; go or no-go for a port

Status
: open

Note
: 2026-12-23 (steward's queue triage, s-w-qt): FREE of the author. The proof is a research row (the series' patch list, walleye's ADSP route for earpiece and mic, its AFE ports, go or no-go): desk work, needing neither a SIM nor a running sound card, so blocked_by is taken away. Decision 2026-11-27-walleye-modem-stock-android-reference-no-sim-goal waits only calls, SMS and data proofs on a SIM; the route is read from stock Android's dtb and the series, and later proven by the lab's ear on the tone path (walleye-tone-heard). Only hearing a call needs the card, and that is the port's test after this research, not this item. | Hours: 25-40 for the port once the tone path works. Upstream: the series is not mainline; contribute back through the carriers.

Waits
: nothing for this research; a SIM card in the Pixel 2's tray is needed only to hear a call, the port's later test (walleye-modem-call-signalling)

About
: modem-calls

Opened
: 2026-11-27

Needs
: research

Proof
: a research row with the series' patch list, the walleye ADSP route (earpiece, mic, AFE ports) and a go or no-go; test call-audio-heard (a person) stays unknown until a call is heard

Rank
: 40


<a id="walleye-modem-qmicli-in-image"></a>
### qmicli (libqmi with QRTR) static aarch64 in the modem image, and the modem boot runs qmicli --dms-get-ids read only

Status
: done

Note
: Built and proven host-side 2026-11-27: qmicli a8dd865f, ramdisk 3bd122c3, image b769917e (device.toml). The real read is walleye-modem-qmi-ids-read on the next modem boot.

About
: modem-calls

Opened
: 2026-11-27

Needs
: build

Proof
: build/modem-tools.nix also gives a static qmicli with qrtr support (sha256 recorded, rebuilds equal); the modem ramdisk and image rebuilt equal with it; UFS-off gate and AVB pass; the modem boot procedure runs qmicli -d qrtr://0 --dms-get-ids after modem-up (-d: libqmi's -p is the proxy flag, decision 2026-11-27-walleye-qmicli-names-the-node-with-d-not-p) and keeps its output only in ~/lab-material (the IMEI never in git, a log or a commit); dry run and steps tests pass

Rank
: 20


<a id="walleye-modem-qmicli-qrtr-enabled"></a>
### qmicli built with libqmi's QRTR transport (qrtr=true, libqrtr-glib), so -d qrtr://0 opens node 0

Status
: done

Note
: Built and proven host-side 2026-11-27: nixpkgs' libqmi ties -Dqrtr to withIntrospection, so the introspection-off build had no QRTR transport; modem-tools.nix now sets qrtr=true with a static libqrtr-glib (introspection and docs off). qmicli acd5b8b5 (nix --rebuild equal), build/check-qmicli-qrtr.sh failed on a8dd865f (0 type names) and passes on it (5), selftest and the ramdisk build run it. Ramdisk 066694b3, image a43788755 (device.toml), twice equal, AVB and UFS-off gate pass, firmware tar unchanged. The re-run is walleye-modem-qmi-ids-read (one modem boot).

About
: modem-calls

Opened
: 2026-11-27

Needs
: build

Proof
: build/modem-tools.nix builds libqmi with its qrtr option on and libqrtr-glib static (named from libqmi 1.38's meson_options.txt and nixpkgs' libqmi expression, cited); a host check of the binary proves QRTR is compiled in (qmicli's own help or version listing qrtr, or the qrtr-glib symbols present) and is shown to fail on today's a8dd865f; ramdisk and image rebuilt equal; UFS-off gate and AVB pass

Rank
: 20


<a id="walleye-modem-mm-runs-where"></a>
### Where ModemManager runs on walleye: in the RAM-boot ramdisk (static or with its libs, D-Bus) or a rootfs booted from RAM or the card, with nothing flashed

Status
: done

Note
: Researched; decision 2026-11-27-walleye-mm-runs-in-a-pushed-alpine-rootfs; steps walleye-modem-mm-rootfs-build, -chroot-in-modem-up, -first-try. Not known yet: whether MM stops on a missing udevd or polkitd (the first try settles it).

About
: modem-calls

Opened
: 2026-11-27

Needs
: research

Proof
: a research row with sources (ModemManager's QRTR plugin and its needs - dbus, glib, libqmi, libmbim, udev; how postmarketOS and other msm8998 ports run it; walleye's own image limits: 32 MiB boot image, the firmware push, the UFS-off gate) choosing one way with its build and test steps, ending in backlog rows; what it leaves open said as not known yet

Rank
: 21


<a id="walleye-modem-mm-rootfs-build"></a>
### Build the Alpine aarch64 ModemManager rootfs tarball on the host

Status
: done

Note
: Built by build/modem-mm-rootfs.nix (nix, aarch64 glibc closure: ModemManager 1.24.2 polkit/systemd off, qrtr on; dbus, libqmi qrtr, eudev udevd, busybox). Tar 194375680 bytes, sha256 70d239a9aca392b977e98c8fe48d147a306043d7c8b4e3d4accdc2e406134a08 in build/modem-mm-rootfs.sha256; nix build --rebuild equal. Proof tests/host/modem-rootfs.sh passes, selftest 7/7 (tar kept out of git, at the builder's AGENT_BUILD, rebuild with the nix command in the file header). Next: walleye-modem-mm-chroot-in-modem-up (note: 185 MiB tar, check RAM/USB push time; unpacked tmpfs bigger).

About
: modem-calls

Opened
: 2026-11-27

Needs
: build

Proof
: tests/host/modem-rootfs-selftest.sh (to write): tar lists ModemManager, dbus-daemon, mmcli, qmicli, udevd and fails when one is missing; sha256 recorded

Rank
: 21


<a id="walleye-modem-mm-chroot-in-modem-up"></a>
### modem-up/firmware-recv: push the rootfs tar, unpack to tmpfs, chroot with binds

Status
: done

Note
: Done: build/initramfs-modem/rootfs-recv (port 9001, tmpfs, unpack) and mm-up (binds, dbus, ModemManager in a chroot), in the ramdisk spec and tests/host/modem-ramdisk.sh; proof tests/host/modem-boot-selftest.sh passes on a fake phone (order read from the log; each stop starts nothing); research walleye-modem-mm-scripts-fit-the-image. The image is NOT rebuilt and the procedure takes no second push yet: items walleye-modem-image-with-mm-scripts and walleye-modem-mm-push-in-procedure.

Blocked by
: walleye-modem-mm-rootfs-build

About
: modem-calls

Opened
: 2026-11-27

Needs
: build

Proof
: tests/host/modem-boot-selftest (extend): fake-phone run shows rootfs received, mounts made, dbus and ModemManager started in order; image still under 32 MiB

Rank
: 22


<a id="walleye-nix-pin-nixpkgs"></a>
### Pin nixpkgs in build/modem-mm-rootfs.nix and modem-tools.nix to a revision

Status
: done

Note
: Done 2026-11-27: build/nixpkgs-pin.nix; rootfs tar and all five tools rebuilt equal to their recorded sha256 from it (cache-warm), none moved.

About
: modem-calls

Opened
: 2026-11-27

Needs
: build

Proof
: build/modem-tools.nix and build/modem-mm-rootfs.nix both build from one named nixpkgs rev (a pinned fetchTarball with its sha256, or the lab's flake input), and each recorded sha256 (modem tools, qmicli, the rootfs tar) rebuilds equal from it; any hash that moves is re-recorded with the image rows that pack it and said in the PR

Rank
: 20


<a id="walleye-modem-image-with-mm-scripts"></a>
### Rebuild the modem image with rootfs-recv and mm-up, and re-prove it

Status
: done

Note
: Built: ramdisk c0f407f8, image e6e846bd in images-modem; both host tests pass; device.toml [images.modem] updated. Not run on the phone.

Blocked by
: walleye-modem-mm-chroot-in-modem-up

About
: modem-calls

Opened
: 2026-11-27

Needs
: build

Proof
: tests/host/modem-ramdisk.sh passes on the new ramdisk, tests/host/modem-ramdisk-selftest.sh passes, the image's size and sha256 recorded in device.toml [images.modem] (build/build-modem-ramdisk.sh, then build-modem-image.sh; the private material stays out of git and the store)

Rank
: 22


<a id="walleye-modem-mm-push-in-procedure"></a>
### modem-boot procedure: the second push (rootfs tar to port 9001), rootfs-recv, then mm-up after modem-up

Status
: done

Note
: Built: the_rootfs_is_the_declared_tar, the_rootfs_is_pushed (port 9001, rootfs-recv), the_modemmanager_is_started (mm-up) after modem-up; rootfs/rootfs_sha256 in device.toml; kept reads mask 14-16 digit ids. Proof: cargo test in procedures/steps (533 pass; rootfs_says/mm_says read from the scripts' own words). The tar must sit in build/images/images-modem/ on the lab before the try; the firmware step's guard still counts only the core (a late boot is refused at the rootfs step, after the push: the first try measures the real push time).

Blocked by
: walleye-modem-image-with-mm-scripts

About
: modem-calls

Opened
: 2026-11-27

Needs
: build

Proof
: cargo test in procedures/steps passes with rootfs_says/mm_says read from the scripts' own words (build/initramfs-modem/rootfs-recv, mm-up), the rehearsal passes with the declared rootfs tar's sha256 checked

Rank
: 23


<a id="walleye-modem-mm-try-prepared"></a>
### Ready the ModemManager try: the rootfs tar placed in build/images/images-modem by its nix build, the firmware step's time guard counting the rootfs push, the push waits named, the receiver log path written once

Status
: done

Note
: Tar placed (sha256 equals the record), firmware guard counts the rootfs push at stated throughput, waits and logs named once; cargo test 535 pass, dry run 25 steps pass. Not measured: the rootfs push time (assumed 2.4 MB/s), the next try reads it.

About
: modem-calls

Opened
: 2026-11-27

Needs
: build

Proof
: the tar at the path device.toml names matches rootfs_sha256 (placed by nix build of build/modem-mm-rootfs.nix, never by hand); a steps test shows the firmware step refuses a boot too late for firmware plus rootfs push (the rootfs tail counted from its size and a stated throughput), and passes one in time; the 20 s and 60 s waits are named constants with their reasons; the receiver's log path is one constant; cargo test passes; a dry run passes

Rank
: 22


<a id="walleye-modem-mm-up-reads-logs-on-stop"></a>
### modem boot: when mm-up stops, read /tmp/dbus.log and /tmp/ModemManager.log (and the rest of the read) before the way back, keep them

Status
: done

Note
: Done on the host: mm-up prints dbus.log / ModemManager.log after its stop words (MM_LOGS), and the procedure keeps the read (read.txt, dmesg.txt, daemon-logs.txt) when mm-up stops, before the way back, within the time left; mm-up's output is redacted for ids (review finding). tests/host/modem-boot-selftest.sh seen failing, then pass; steps tests 537 pass. Image rebuilt: ramdisk fccb1f41, image ce993726 (was e6e846bd), device.toml updated, swap twice equal, gate and dtb tests ok. A real run keeping the logs is walleye-modem-mm-first-try's retry. Not run on the phone.

About
: modem-calls

Opened
: 2026-11-27

Needs
: build

Proof
: tests/host/modem-boot-selftest.sh passes with a fake mm-up that fails; a real run keeps dbus.log of a stopped mm-up

Rank
: 5


<a id="walleye-modem-mm-rootfs-dbus-config"></a>
### ModemManager rootfs: dbus config in /etc (or --config-file to the store), polkit/udev policy for ModemManager

Status
: done

Note
: Built: the rootfs tar (sha256 5484b570, rebuilt equal with nix --rebuild) has /etc/passwd and /etc/group with messagebus, /etc/dbus-1/system.d, and the env's share/dbus-1 with dbus's system.conf and ModemManager's bus policy (system.d/org.freedesktop.ModemManager1.conf), dbus-uuidgen; mm-up makes /etc/machine-id with dbus-uuidgen, makes /run/dbus and starts dbus-daemon with --config-file=/env/share/dbus-1/system.conf. tests/host/modem-rootfs.sh (and its selftest, six new cases seen failing on the old tar) and modem-boot-selftest pass. Modem image rebuilt: images-modem/boot-modem.img sha256 8afd8bc7, ramdisk 23274ac2, firmware tar unchanged. The phone half (dbus socket up in mm-up) is walleye-modem-mm-first-try's run. Not run on the phone.

About
: modem-calls

Opened
: 2026-11-27

Needs
: build

Proof
: host: tests/host/modem-rootfs.sh also fails a tar missing any of /etc/dbus-1/system.conf (or mm-up's --config-file to the nix dbus share), ModemManager's bus policy (dbus-1/system.d/org.freedesktop.ModemManager1.conf, from the ModemManager package), the messagebus user and group in /etc/passwd and /etc/group (or the config's <user> matching one present), /run/dbus made by mm-up, and /etc/machine-id or dbus's own; the rebuilt tar passes and its sha256 rebuilds equal; phone: dbus socket up in mm-up

Rank
: 1


<a id="walleye-modem-mm-first-try"></a>
### First phone try: ModemManager in the chroot; read udev and polkit stops, logs

Status
: done

Note
: proven by bin/attended run modem-boot-on-the-pixel-2, 25 of 25 passed, run modem-boot-20261127-165116: mm-up ran dbus and ModemManager (research walleye-modem-mm-first-try-run-4-mm-up-passes); mmcli -L is walleye-modem-mm-sees-modem's

About
: modem-calls

Opened
: 2026-11-27

Needs
: phone

Proof
: tests/health/modem-mm-starts.sh (to write): ModemManager up and mmcli -L answers within 60 s after modem-up; broken until then

Rank
: 22


<a id="walleye-modem-mm-up-no-system-flag"></a>
### mm-up: start dbus-daemon with --config-file only, not --system

Status
: done

Note
: Built 2026-11-27 (builder/mm-up-no-system): mm-up starts dbus-daemon with --config-file only; modem-boot-selftest's fake chroot refuses --system beside --config-file as run 3's dbus.log did (seen failing with --system, passing without); the modem boot's way back is now RootfsBoot::way_back_measured (way back, then card, boot chain and flags compared with before; unit test + source test, seen failing first). Ramdisk daa0faaa and image f54b8b85 rebuilt (swap and pack twice equal, AVB, UFS-off gate, dtb tests ok), firmware tar unchanged 95ca6961. The proof line names modem-up-selftest.sh; the mm-up test is tests/host/modem-boot-selftest.sh. Phone try: walleye-modem-mm-first-try.

About
: modem-calls

Opened
: 2026-11-27

Needs
: build

Proof
: tests/host/modem-up-selftest.sh passes with no --system in the dbus line, and fails on a fake dbus-daemon that refuses --system with --config-file as the real one did (run 3); a steps test shows a run stopped at mm-up still reads the card, the boot chain and the slots' flags after its way back and compares them with before; ramdisk and image rebuilt equal; a phone try then shows the bus socket

Rank
: 5


<a id="walleye-way-back-measures-in-the-other-boots"></a>
### slpi-boot and reboot-twice end in rehearsal_way_back: a stop after their boot skips the after-reads too

Status
: open

Note
: Found while building walleye-modem-mm-up-no-system-flag: these two entries (slpi-boot, fastboot-reboot-twice) use RootfsBoot::rehearsal_way_back; where the run boots something, use way_back_measured (decision 2026-11-27-walleye-modem-boot-way-back-measures). The third, cmdline-cut, went with the lab's own stage 2 root (walleye-lab-cleanup landing 1, 2026-12-23).

About
: walleye-first-fastboot-boot

Opened
: 2026-11-27

Needs
: build

Proof
: a source test per entry like the modem boot's (the_modem_boot_ends_in_the_way_back_that_measures), the tool's tests pass

Rank
: 45


<a id="walleye-modem-mm-list-in-boot"></a>
### The modem boot runs mmcli -L (and mmcli -m 0 with ids redacted) after mm-up, keeps it, and tests/health/base/modem-mm-starts.sh judges it

Status
: done

Note
: Built: tests/health/base/modem-mm-starts.sh, its selftest, and step modemmanager_lists_the_modem (keeps mmcli.txt, ids masked). Proof: selftest, steps tests and dry run pass; no build/ change. The mmcli words are source-cited stand-ins until walleye-modem-mm-sees-modem's keeper run captures them.

About
: modem-calls

Opened
: 2026-11-27

Needs
: build

Proof
: modem-mm-starts.sh prints pass|fail|skip from mmcli's own words (cited from ModemManager 1.24 source), passes on a stand-in listing one modem and fails on 'No modems were found'; the modem boot keeps mmcli.txt with the IMEI/ids redacted; steps tests and a dry run pass; ramdisk and image rebuilt equal

Rank
: 21


<a id="walleye-modem-tqftpserv-serves-what-the-modem-asks"></a>
### tqftpserv serves what the modem asks: a writable /readwrite (mcfg.tmp loop), wlanmdsp.mbn and ota_firewall/ruleset from the phone's own partitions, read only

Status
: open

Note
: Run 11 (PR 1476): wlanmdsp.mbn is served now; ota_firewall/ruleset is still refused and mcfg.tmp loops 9 times - research first: who writes them on stock Android (rmtfs, tqftpserv's readwrite dir, the modem's own EFS), read off the phone without changing it. | Run 11 (modem-boot-20261129-005757): wlanmdsp.mbn served; check fails: ota_firewall/ruleset still refused (/readwrite, absent: the modem reads it before anything writes it) and mcfg.tmp loop 9. Next: research who writes /readwrite/ota_firewall/ruleset and why mcfg.tmp is rewritten (clean-room: stock Android's /vendor/rfs layout), then seed or serve it.

About
: modem-calls

Opened
: 2026-11-27

Needs
: research

Proof
: tests/host/modem-tqftpserv-clean.sh

Rank
: 24


<a id="walleye-modem-net-port"></a>
### A net port for ModemManager's qcom-soc plugin: the Pixel 2 modem's data interface (IPA/rmnet) in the modem test kernel, or the plugin's way without one

Status
: done

Note
: Researched: decision 2026-11-27-walleye-net-port-from-mainline-ipa; steps walleye-modem-net-port-ipa-node, -ipa-try, fallback -mm-nonet.

About
: modem-calls

Opened
: 2026-11-27

Needs
: research

Proof
: tests/health/base/modem-calls.sh: modem-mm-listed passes (mmcli -L lists one modem)

Rank
: 21


<a id="walleye-modem-mm-sees-modem"></a>
### ModemManager over qrtr lists the modem (mmcli -L), SIM absent state read, MSS stays up 10 minutes

Status
: open

Note
: run 7: ipa bound, rmnet_ipa0 exists, MM: port not candidate; blocked by walleye-modem-mm-net-port-candidate | 2026-12-23, walleye-lab-cleanup: no longer blocked - run 42 (research modem-run-42-stays-up) lists the modem with net port rmnet_ipa0, and that item is dropped as answered. Left here: the 10 minutes with the modem-qrtr-services check, and modem-calls.sh modem-mm-listed itself.

About
: modem-calls

Opened
: 2026-11-27

Needs
: phone

Proof
: tests/health/base/modem-calls.sh: modem-mm-listed passes and modem-qrtr-services still passes after 10 minutes (the OnePlus 5 crash after Wi-Fi/ipa does not show)

Rank
: 22


<a id="walleye-modem-net-port-ipa-node"></a>
### ipa node and CONFIG_QCOM_IPA in the modem test kernel (host build)

Status
: done

Note
: Done 2026-11-27 (walleye-builder): ipa_fws.mdt and .b00-.b04 from the phone's /vendor/firmware pull are in the firmware tar (new sha256 46582cc4, 61532160 bytes; tests/host/modem-firmware.sh now checks a part by NAME, selftest with captured readelf text of ipa_fws.mdt); v7.3 treats a missing interconnects property as NULL paths (research walleye-modem-ipa-interconnects-optional, lines in tests/fixtures/kernel-text/ipa-interconnect-optional-v7.3.txt); kernel int/walleye/ufs-off-modem/v7.3/1 rebuilt with CONFIG_QCOM_IPA=y (sha 0347728b, the Image.gz now holds qcom,msm8998-ipa), the modem dtb built on the tag's tree, the image rebuilt (boot-modem.img 8c632662, ramdisk daa0faaa unchanged, every build-modem-image.sh check ok) in ~/Projects/walleye-build/images-modem. Left: the phone try, item walleye-modem-net-port-ipa-try.

About
: modem-calls

Opened
: 2026-11-27

Needs
: build

Proof
: the modem kernel builds with CONFIG_QCOM_IPA (and rmnet) in build/walleye-modem.config; the modem dts has an ipa node (qcom,msm8998-ipa) whose every value (reg, interrupts, clocks, interconnects, iommus, smem states, memory regions) is cited in its commit from the wahoo GPL dtsi and checked against the OnePlus 5 patch; who loads IPA's firmware (qcom,gsi-loader self or modem, per the v7.3 binding and the vendor) is settled and cited; dt_binding_check/dtbs_check pass for the node; dtb-modem-mss.sh passes; the image rebuilt equal; modem-mm-listed still failing until the try

Rank
: 21


<a id="walleye-modem-net-port-mm-nonet"></a>
### Fallback: ModemManager patched to accept a QMI modem with no net port

Status
: dropped

Note
: DROPPED 2026-12-23 by walleye-builder under item walleye-lab-cleanup (the Top Coordinator's ruling of 2026-12-23 on that item; research walleye-lab-inventory, group modem-runs-40-46-answered), not marked done. The fallback for a phone without a net port is moot: research modem-run-42-stays-up reads the net port rmnet_ipa0. NOT MEASURED: nothing of a ModemManager patch was tried or looked for upstream. | Only if the ipa try shows ipa cannot work here. Check upstream first (issue 386 thread).

Blocked by
: walleye-modem-net-port-ipa-try

About
: modem-calls

Opened
: 2026-11-27

Needs
: research

Proof
: modem-mm-listed passes with a nix-built MM carrying the patch

Rank
: 40


<a id="walleye-msm8998-interconnect-provider"></a>
### An msm8998 interconnect provider for the ipa node's 'interconnects' (v7.3 has none)

Status
: open

Note
: From walleye-modem-ipa-node-values: the msm8998-mainline fork carries bimc, cnoc, snoc, a1noc, a2noc, mnoc providers (qcom,msm8998.h); mainline has clk-smd-rpm's msm8998_icc_clks only. Not needed for the first try (NULL paths); needed for the node to pass the binding and for upstreaming it.

About
: modem-calls

Opened
: 2026-11-27

Needs
: build

Proof
: dtbs_check on qcom/msm8998-google-walleye-modem.dtb names no property of the ipa node; the ipa driver's icc paths are real (not NULL) on the phone

Rank
: 30


<a id="walleye-modem-ipa-review"></a>
### The programmer review PR 1308 skipped: ipa_fws in the firmware tar, the IPA kernel and image

Status
: done

Note
: Reviewed 2026-11-28: no blocking finding; gaps queued (walleye-ipa-checks-selftest-runs, walleye-ipa-check-values-from-fixtures).

About
: modem-calls

Opened
: 2026-11-27

Needs
: build

Proof
: an ideal-agent programmer review of google-walleye-lab #1306 and #1308 recorded; its findings fixed or queued

Rank
: 30


<a id="walleye-modem-net-port-ipa-rebind-after-push"></a>
### modem-up binds ipa again after the firmware is unpacked, then mm-up: dmesg ipa probe ok, a net device, mmcli -L lists the modem

Status
: done

Note
: proven in part by run 7 (research walleye-modem-mm-first-try-run-7-ipa-bound-net-port-not-candidate): ipa probes ok after the firmware, rmnet_ipa0 exists; modem-mm-listed still fails; next walleye-modem-mm-net-port-candidate

About
: modem-calls

Opened
: 2026-11-27

Needs
: phone

Proof
: tests/health/base/modem-calls.sh: modem-mm-listed passes (mmcli -L lists one modem)

Rank
: 20


<a id="walleye-modem-net-port-ipa-try"></a>
### Modem boot with ipa: dmesg ipa probe, a net device, then mmcli -L lists the modem

Status
: dropped

Note
: DROPPED 2026-12-23 by walleye-builder under item walleye-lab-cleanup (the Top Coordinator's ruling of 2026-12-23 on that item; research walleye-lab-inventory, group modem-runs-40-46-answered), not marked done. Answered by research modem-run-42-stays-up: ipa bound, rmnet_ipa0 is there and ModemManager lists 1 modem. NOT MEASURED: its proof's words - modem-calls.sh's modem-mm-listed did not run. | Run 6 (modem-boot-20261127-184720, used by run 6 of this item): 26/26 pass, ipa probe failed -2 for want of ipa_fws.mdt before the push. Blocked by the rebind item.

Blocked by
: walleye-modem-mm-lists-modem-after-init

About
: modem-calls

Opened
: 2026-11-27

Needs
: phone

Proof
: tests/health/base/modem-calls.sh: modem-mm-listed passes (mmcli -L lists one modem)

Rank
: 21


<a id="walleye-modem-mm-net-port-candidate"></a>
### ModemManager takes rmnet_ipa0 as the qcom-soc modem's net port: read MM's candidate rule (udev tags), give the chroot what it needs

Status
: dropped

Note
: DROPPED 2026-12-23 by walleye-builder under item walleye-lab-cleanup (the Top Coordinator's ruling of 2026-12-23 on that item; research walleye-lab-inventory, group modem-runs-40-46-answered), not marked done. Answered by research modem-run-42-stays-up: ModemManager takes rmnet_ipa0 as the net port. NOT MEASURED: its proof's words - modem-calls.sh's modem-mm-listed did not run. | Run 8 (modem-boot-20261127-210717, used by run 8 of this item): udev works but the chroot's udevadm trigger refuses, rmnet_ipa0 not replayed; waits on walleye-modem-mm-udev-replay-by-uevent, then one modem boot

Blocked by
: walleye-modem-mm-lists-modem-after-init

About
: modem-calls

Opened
: 2026-11-27

Needs
: phone

Proof
: tests/health/base/modem-calls.sh: modem-mm-listed passes (mmcli -L lists one modem)

Rank
: 20


<a id="walleye-modem-dog-hb-crash"></a>
### Why the modem crashed once at 40 s with DOG_HB task starvation in the IPA run, and whether IPA causes it

Status
: done

Note
: Answered by research modem-dog-hb-needs-diag (2026-12-20): the DOG_HB is in every run watched past 40 s, with and without IPA and ModemManager; the four 'clean' runs ended their dmesg at 22.6 s and were never watched that far. IPA is not its cause; the likely cause is no DIAG server (decision 2026-12-20-walleye-modem-diag-router-first).

About
: modem-calls

Opened
: 2026-11-27

Needs
: research

Proof
: a research row with sources: run 202446's dmesg and daemon logs against runs without IPA (1042, 112433, which ran clean), the OnePlus 5's ipa autoload block in pmaports (its reason, cited), and what DOG_HB starvation means in the modem's own logs; it says whether IPA, the rebind timing, tqftpserv's mcfg.tmp loop or something else is the likely cause, as not known yet where not measured, ending in backlog rows

Rank
: 21


<a id="walleye-modem-way-back-slow-read"></a>
### Why Android took more than 240 s to return after the IPA modem run (check 22), read before any wait is changed

Status
: done

Note
: Read 2026-11-27: reboot -f hangs with ipa bound (ipa .shutdown = ipa_remove); sysrq b ends it; not fastboot. Research walleye-modem-way-back-slow-read-reboot-f-hangs-with-ipa; next items walleye-modem-image-ends-by-sysrq-b, walleye-modem-ipa-unbind-measure.

About
: modem-calls

Opened
: 2026-11-27

Needs
: research

Proof
: a research row reading run 202446's way-back log: what the phone did between the reboot and adb (a ramdump or crash path after the modem fault, a fastboot pause, a slow first boot), with timestamps, compared with the clean runs' return times; a wait is changed only with that measured reason

Rank
: 20


<a id="walleye-modem-mm-udev-replay-by-uevent"></a>
### mm-up replays the devices by writing add to their uevent files (the chroot's udevadm trigger refuses)

Status
: done

Note
: proven by run modem-boot-20261127-213707 (used by run 9): ModemManager.log shows rmnet_ipa0 allowlisted by plugin tag; modem0 created. mmcli -L still lists none: next item reads why

About
: modem-calls

Opened
: 2026-11-27

Needs
: phone

Proof
: tests/host/modem-boot-selftest.sh passes with a fake phone whose udevadm refuses (it does), and a real modem boot lists rmnet_ipa0 as a candidate (mm-up.txt or ModemManager.log of the run)

Rank
: 19


<a id="walleye-modem-image-ends-by-sysrq-b"></a>
### Modem image ends its window with sync and sysrq b

Status
: done

Note
: Built 2026-11-27: build-modem-ramdisk.sh derives the modem /init from slpi's with one line replaced (build/initramfs-modem/window-end); ramdisk ee017394 (twice equal), image boot-modem.img 9e3e3ab2 (kernel blob byte-equal to 492253d9's, was 492253d9), in device.toml [images.modem]; tests/host/modem-ramdisk.sh and its selftest pass. The run is walleye-modem-image-sysrq-b-run.

About
: modem-calls

Opened
: 2026-11-27

Needs
: build

Proof
: modem-boot-on-the-pixel-2 check 22 (phone back on Android within 240 s) passes on an IPA run, and the host journal shows the image's USB gadget gone 180 s (+-5) after it appears

Rank
: 19


<a id="walleye-modem-ipa-unbind-measure"></a>
### Read whether ipa_remove returns: ipa unbind timed in the modem image

Status
: open

Note
: Coordinator 2026-11-29 (keeper of run 11, PR 1476): the modem-boot procedure has no unbind step, so a builder adds one (write 1e40000.ipa to ipa's unbind, timed, dmesg read, then reboot -f timed, sysrq b the way out); then one keeper run.

Blocked by
: walleye-modem-image-ends-by-sysrq-b

About
: modem-calls

Opened
: 2026-11-27

Needs
: build

Proof
: a research row with the unbind's time and dmesg lines

Rank
: 22


<a id="walleye-modem-image-sysrq-b-run"></a>
### Run the modem image with the sysrq b end on an IPA run: phone back on Android within 240 s

Status
: done

Note
: proven by run modem-boot-20261127-223527: check 22 passes (Android in 30 s), gadget gone 180 s after it appeared (22:36:14 to 22:39:14); research walleye-modem-mm-first-try-run-10-sysrq-b-ends-ipa-run-in-180s

Blocked by
: walleye-modem-image-ends-by-sysrq-b

About
: modem-calls

Opened
: 2026-11-27

Needs
: phone

Proof
: modem-boot-on-the-pixel-2 check 22 (phone back on Android within 240 s) passes on an IPA run, and the host journal shows the image's USB gadget gone 180 s (+-5) after it appears

Rank
: 19


<a id="walleye-modem-mm-primary-port-read"></a>
### Why ModemManager made modem0 over qrtr0 but lists no modem: read run 9's and run 10's daemon logs and ModemManager 1.24.2's qcom-soc / QRTR primary-port code

Status
: done

Note
: Read in research walleye-modem-mm-primary-port-read-why-no-modem-listed: not a missing primary port or qrtr; the ask was too short. Next: walleye-modem-mm-ask-waits-for-init, then walleye-modem-mm-lists-modem-after-init.

About
: modem-calls

Opened
: 2026-11-27

Needs
: research

Proof
: a research row citing the MM 1.24.2 source lines for the qcom-soc plugin's primary port with QRTR (what 'no primary port' and '/dev/qrtr0 missing' mean, whether MM was built with QRTR support - its meson option in build/modem-mm-rootfs.nix), read against the kept logs of runs modem-boot-20261127-213707 and -223527 (~/lab-material); it names what the next phone run must change or capture, as backlog rows; not known yet where the logs do not show it

Rank
: 19


<a id="walleye-modem-mm-ask-waits-for-init"></a>
### The modem boot's mmcli ask waits until a modem is listed or 45 s after modem0 appears, then the daemon log is read to its end

Status
: done

Note
: Built 2026-11-27: the ask loops on the phone's uptime until a modem is listed or MMCLI_ASK_COVERS_S=45 s passed (a try count covered only 11 s when mmcli answers at once: the programmer review found it); MMCLI_S 35->63; mmcli.txt gains ---mmcli-tries (each try with uptime) and ---mmcli-crash (DOG_HB dmesg lines). Proof: the_ask_keeps_asking_for_its_seconds_when_mmcli_answers_at_once (host run against a fake chroot) + the bounds test, 544 pass. Not run on the phone. OPEN: the step's guard now needs 113 s left (was 85) and MMCLI_USUAL_S=3 no longer holds when no modem lists; the earlier guards (firmware_to_end_usual_s) do not count the 45 s, so a boot they accept this step may refuse - check the elapsed time at this step on the next run.

About
: modem-calls

Opened
: 2026-11-27

Needs
: build

Proof
: tests/host check of the ask's bounds in modem_boot.rs (MMCLI_TRIES/MMCLI_S: the loop's worst case covers 45 s and the step's guard still fits the 180 s window)

Rank
: 18


<a id="walleye-modem-mm-lists-modem-after-init"></a>
### MM lists the modem: ask mmcli -L until init settles (45 s) and read MM's log to the end

Status
: dropped

Note
: DROPPED 2026-12-23 by walleye-builder under item walleye-lab-cleanup (the Top Coordinator's ruling of 2026-12-23 on that item; research walleye-lab-inventory, group modem-runs-40-46-answered), not marked done. Answered by research modem-run-42-stays-up: ModemManager lists 1 modem (qcom-soc, primary port qrtr0, state failed for sim-missing). NOT MEASURED: its proof's words - tests/health/base/modem-calls.sh's modem-mm-listed did not run; the listing was read by modem-up-check's modem-mm-starts. | Read done (research walleye-modem-mm-primary-port-read-why-no-modem-listed): 'no primary port' and '/dev/qrtr0 missing' are non-fatal; the ask ended before modem0's init (held 5 s by the PDC list-configs indication arriving before its response). Next: after the ask is lengthened, one modem boot run; capture MM log to the end, mmcli -L, -m 0. If still none, the log names the stopping step.

Blocked by
: walleye-modem-guards-count-the-ask

About
: modem-calls

Opened
: 2026-11-27

Needs
: phone

Proof
: tests/health/base/modem-calls.sh: modem-mm-listed passes (mmcli -L lists one modem)

Rank
: 20


<a id="walleye-modem-guards-count-the-ask"></a>
### The modem boot's earlier guards count the mmcli ask as its real bound (45 s), not MMCLI_USUAL_S = 3

Status
: open

Note
: Coordinator 2026-11-28: the compressed push of decision 2026-11-28-walleye-modem-push-the-rootfs-compressed now comes from osfact (walleye-modem-boot-takes-osfact-push); this item keeps only the guards counting the 45 s ask against osfact's push time.

Blocked by
: walleye-modem-boot-takes-osfact-push

About
: modem-calls

Opened
: 2026-11-27

Needs
: build

Proof
: steps tests: a boot with time enough for firmware, rootfs push, mm-up and a 3 s ask but not a 45 s ask is refused at the firmware step (before any push), and one with time for the 45 s ask passes every guard; MMCLI_USUAL_S replaced by the ask's bound (one constant, its reason named); cargo test passes

Rank
: 18


<a id="walleye-ipa-checks-selftest-runs"></a>
### dtb-modem-ipa-selftest.sh runs in the build, and kernel-modem-ipa.sh guards QCOM_IPA's dependencies

Status
: open

Note
: Reworded 2026-12-03 after #1844 retired build/walleye-modem.config: the IPA dependency guard now reads the defconfig-built modem config (decision 2026-12-03-walleye-modem-config-checks-read-defconfig-modules), not a fragment. Programmer review of #1306/#1308 (2026-11-28) findings 1 and 2: the dtb selftest is never run; the config check misses QCOM_IPA's depends (olddefconfig would make it m silently). kernel-modem-mss.sh checks its dependency symbols - copy that.

About
: modem-calls

Opened
: 2026-11-27

Needs
: build

Proof
: the dtb selftest runs in CI or the modem image's build; kernel-modem-ipa.sh fails on a config with QCOM_AOSS_QMP=m, INTERCONNECT or QCOM_SMEM off (a selftest case each)

Rank
: 32


<a id="walleye-ipa-check-values-from-fixtures"></a>
### The ipa checks read their expected values from the captured text, and the fixtures are verbatim

Status
: open

Note
: Review findings 3, 4, 5, 6: literals typed in check and dts; fixture C2 writes loader: for qcom,gsi-loader and drops lines without markers; the Kconfig help sentence cited is not in the fixture; the dropped iommus mask cell has no captured v7.3 line; tests/host/SOURCES.toml names the .cap only in a comment and lacks NAME=ipa_fws; modem-firmware.sh puts $N in printf/sed (label stays modem); selftest lacks cases for the smp2p-mpss parent, ipa_smp2p_in name, iommus swap, #interrupt-cells.

About
: modem-calls

Opened
: 2026-11-27

Needs
: build

Proof
: a test that every literal of dtb-modem-ipa.sh (333, 432, 0x18e0, 0x18e2, 68) is found in tests/fixtures/kernel-text/msm8998-ipa-sources.txt; fixture block C2 says qcom,gsi-loader; ipa-Kconfig.txt carries the help sentence; the v7.3 #iommu-cells line captured

Rank
: 34


<a id="walleye-osfact-image-witnessed"></a>
### The author sees the osfact-built walleye image on the glass (the witnessed look)

Status
: open

Note
: 2026-12-23 (steward's queue triage, s-w-qt): FREE of the author. What the glass shows is read by a machine: blocked by research walleye-display-seen-by-machine, whose way replaces the person's look in the proof. The author is pinged when the image has everything working and may look if he likes; his look no longer closes it. blocked_by drops walleye-osfact-image-display (the inventory's part D finds it answered by run 4, #1471; the cleanup b-w-lc closes it) and the done walleye-osfact-image-nfc; walleye-osfact-image-modem stays. The witness field still reads person only because no record clears it yet (a gap sent to the coordinator). | 2026-11-28: the procedure's asks now reach the author's phone directly (lpoco-attended 0.46.15, already locked in procedures/steps; his notify file in place, the Top). The first of these two to run is that path's live test: say so in its run's record. | The author looks only when the image has everything found working (his word 2026-11-28 via the Top): display, touch, NFC, modem - checked against walleye's how-it-stands list before his go, anything else found working added as its own item first.

Blocked by
: walleye-osfact-image-modem,walleye-display-seen-by-machine

About
: walleye-bootimage

Opened
: 2026-11-28

Needs
: phone

Proof
: the same one command boots the image from RAM; what the glass shows is read by the way research walleye-display-seen-by-machine proves, and recorded; the way back returns Android on slot b, nothing flashed

Rank
: 30

Witness
: person


<a id="walleye-osfact-image-installs"></a>
### An osfact image installed on walleye with osfact's install command, and booting: the first of walleye's one rolling image

Status
: done

Note
: proven by run 4 (PR 1392, osfact 0.3.0): boot from RAM, root pushed, checked and entered (/sbin/init), touch present (Synaptics S3708AR), way back to Android slot b, nothing flashed; modem and NFC moved to their own items (decision 2026-11-28-walleye-osfact-skeleton-proven-parts-grow-it)

Blocked by
: walleye-install-osfact

About
: walleye-bootimage

Opened
: 2026-11-27

Needs
: phone

Proof
: unattended, within the standing go: the osfact-built Alpine image of walleye boots from RAM by its one command (fastboot boot, never flash), the proven parts' health checks pass on it (modem-up, NFC present, touch), and the declared way back returns the phone to Android slot b with card, boot chain and flags equal; nothing flashed

Rank
: 1


<a id="walleye-modem-boot-takes-osfact-push"></a>
### The modem boot takes osfact's root-to-RAM push (compressed, sha256 checked on the device, entered by chroot) in place of its own rootfs-recv push

Status
: open

Note
: Orchestration 2026-11-28: walleye's pushed-rootfs way (decisions 2026-11-27-walleye-mm-runs-in-a-pushed-alpine-rootfs, 2026-11-28-walleye-modem-push-the-rootfs-compressed) moved into osfact (lab-tools #482, decision 2026-11-28-osfact-enter-by-chroot); walleye adopts it rather than keeping its own.

Waits
: lab-tools osfact skeleton done: osfact-pack-writes-the-ram-root-plan, osfact-install-way-back-confirmed-and-quoted, manifest-device-arch (linux-phone-oco/docs base)

About
: modem-calls

Opened
: 2026-11-28

Needs
: build

Proof
: procedures/steps/src/modem_boot.rs pushes and enters the ModemManager root by osfact's steps (lab-tools #482's install), rootfs-recv and the own push removed; the time guards use osfact's compressed push size; cargo test and a dry run pass; a modem boot then shows mm-up running in the osfact-entered root

Rank
: 19


<a id="walleye-device-arch-declared"></a>
### device.toml declares [device] arch = "aarch64" for osfact, with every reader of device.toml moved to a release that reads it

Status
: done

Note
: Done 2026-11-28: device.toml declares arch = aarch64, serial_env = WALLEYE_SERIAL and the [install] tables (steps, connection, root, way_back), values from the modem boot and the install procedures, cited in the file; its #:schema pin moved to lpoco-lab-v0.54.3; install-bringup.sh already pins lpoco-bringup 0.54.3; the procedures lock lpoco-attended 0.46.9. check-device-toml.sh passes against 0.54.3 and 0.54.4; bin/attended check passes. The install tables' root values (nc -l -p 9001, /sbin/init, 60 s waits) are lab-tools' fixture's proposal for the Alpine image, not yet run on the phone: NOT KNOWN YET until walleye-osfact-image-installs.

About
: walleye-bootimage

Opened
: 2026-11-28

Needs
: build

Proof
: device.toml has arch = "aarch64"; bin/check-device-toml.sh passes against its pinned lpoco-lab (0.54.2 or later) and the newest; make land-check passes with bin/install-bringup.sh's lpoco-bringup (0.54.2 or later); the procedures/steps crate's locked lpoco-attended reads it, so 'the attended tries prove themselves' passes (cargo test and lpoco-attended check); all checks of the PR pass

Rank
: 1


<a id="walleye-mmcli-ask-test-flaky"></a>
### modem_boot::mmcli_tests::the_ask_keeps_asking_for_its_seconds_when_mmcli_answers_at_once is timing-dependent: it failed once in 'the attended tries prove themselves' and passed on rerun

Status
: done

Note
: Done 2026-11-28 (walleye-builder): the ask's clock is a placeholder (mmcli_command_on); the test runs on a fake uptime file moved only by a fake sleep, with fake timeout and chroot - no wall time. 200 runs under stress-ng --cpu 24: 0 failures; with the stop cut to t+2 the test fails (102 vs 104).

About
: modem-calls

Opened
: 2026-11-28

Needs
: build

Proof
: the test runs on a fake clock (or a bound with a margin named from the code), so it passes 200 runs in a row under cargo test with the CPU loaded (stress-ng --timeout), and still fails on the old ask code

Rank
: 17


<a id="walleye-install-osfact"></a>
### bin/install-osfact.sh installs osfact from its pinned lab-tools release (sha256 checked), as bin/install-bringup.sh does lpoco-bringup

Status
: done

Note
: Done 2026-11-28: bin/install-osfact.sh (tag osfact-v0.1.0, asset osfact-x86_64, sha256 and --version checked before the file is kept), proved by tests/ci/install-osfact.sh against a stand-in release (installs, second run keeps, wrong sha256 and wrong --version refused and nothing kept) and run for real against the release: path printed, a 0.1.1 asked for is refused (404). Installed osfact: install now --dry-run read lab-tools' walleye-ram plan; pack now with this lab's device.toml and lab-tools' alpine.toml fixture reached the package build and stopped there (apk: UNTRUSTED APKINDEX signature, no such package alpine-base) - Alpine's keys are the next item's (walleye-osfact-image-installs) to settle, not the installer's.

About
: walleye-bootimage

Opened
: 2026-11-28

Needs
: build

Proof
: bin/install-osfact.sh installs the pinned osfact-vX.Y.Z, refuses a sha256 mismatch and a wrong --version, and is the version rhizoid's edge bumps; osfact pack and osfact install now --dry-run run with it on this lab's device.toml

Rank
: 1


<a id="walleye-osfact-image-modem"></a>
### The osfact walleye image carries the modem: ModemManager, dbus and udev in its root, ipa_fws in its ramdisk, proc/sys/dev in the chroot; modem-up passes on it

Status
: open

Note
: binds readable on main 2026-11-28 (lpoco-attended 0.46.13 on lpoco-manifest 0.56.7, #1401; osfact 0.4.0, #1398): add [install.root] binds (proc, sys, dev) to device.toml, moving device.toml's lpoco-lab pin to a release that reads it if bin/check-device-toml.sh refuses it. | From run 4 (PR 1392). walleye's data: its own Alpine profile (ModemManager, dbus, udev in the package set; today runs use lab-tools' fixture alpine.toml) and ipa_fws in the parts' ramdisk; lab-tools': the binds (osfact-enter-binds). The pieces exist in walleye's modem boot (build/modem-mm-rootfs.nix, the firmware tar, mm-up's binds).

Waits
: lab-tools' install root with services (the Top 2026-11-28: the modem joins by root services, walleye-modem-by-root-services, after lab-tools' switch_root into OpenRC)

About
: modem-calls

Opened
: 2026-11-28

Needs
: build

Proof
: an osfact-packed image (same one command, from RAM, nothing flashed) where tests/health/base/modem-up.sh passes and ModemManager runs; the way back returns Android

Rank
: 20


<a id="walleye-osfact-image-nfc"></a>
### The osfact walleye image carries NFC: the nfc kernel/dtb parts and walleye-nfc-up; nfc-present passes on it

Status
: done

Note
: proven by the osfact display+NFC run 1 (PR 1447): nfc-present passes, nfc0 present, DEV_UP acked in the one osfact image; no tag poll (decision 2026-11-28-walleye-nfc-tag-poll-waits-no-tag)

About
: nfc

Opened
: 2026-11-28

Needs
: phone

Proof
: the keeper's run of bin/attended run osfact-display-nfc-on-the-pixel-2 (shared with walleye-osfact-image-display): the keeper reads nfc/verdict.txt and nfc/open.txt in the run folder - nfc-present passes (nfc0), walleye-nfc-up acks DEV_UP, the no-tag poll ends no target (the run itself passes whatever NFC says); the way back returns Android

Rank
: 19


<a id="walleye-osfact-image-display"></a>
### The osfact walleye image shows the console and a login prompt on the glass, as alpine-rootfs-v5 did

Status
: dropped

Note
: DROPPED 2026-12-23 by walleye-builder under item walleye-lab-cleanup (whose word: the Top Coordinator's ruling of 2026-12-23 on that item, that items closed by inference are dropped, not done; research walleye-lab-inventory, group display-finished). The display half passed in osfact-display-nfc run 4 (research walleye-osfact-display-nfc-run-4-all-20-steps-pass: no SMMU fault, 13 of 13 modules, connected, drm up), and a login on tty1 from an osfact root on this image's kernel was witnessed (research walleye-osfact-0-16-root-login-witnessed; again on proven-2, walleye-proven-2-root-run-29-author-witness-console-font-large). Not measured: run 4 booted from RAM with no root, so no single run of the procedure its proof names showed both the reads and the getty on the glass; panel_bound and crtc_active were not judged. | Not as built (research-stack, the Top 2026-11-28): the five-step cut would answer until ~176 s and stop at whatever came next, telling nothing. After walleye-osfact-judge-and-window-agree, the one run's outcomes are: the shell dead within seconds of the NFC open means the open's aftermath (research walleye-osfact-shell-and-nfc-share-what, #1462); the shell alive ~170 s, clear of the init's reboot, means the harness was the cause. Timeline: docs research/osfact/2026-11-28-stack-whole/timeline.md. | The author, 2026-11-28 (relayed by the Top): he looks at the osfact image only 'if that image has everything that we discovered working and made working'. Display first, then NFC and the modem (one agent at a time).

Waits
: lab-tools' install root for the osfact image (switch_root into the Alpine root with OpenRC and its getty; the stack research's chain), for the glass and login proof; the kernel side passed in run 4 (#1471: 13/13 modules, 0 SMMU faults, drm and fbcon)

Blocked by
: walleye-osfact-judge-and-window-agree

About
: walleye-display-s6e3fa5

Opened
: 2026-11-28

Needs
: phone

Proof
: the keeper's run of bin/attended run osfact-display-nfc-on-the-pixel-2: the display half passes (13 modules ok, no iommu.passthrough, no SMMU fault, DSI-1 connected, drm initialized, CRTC listed); the glass and the getty on tty1 need the Alpine root of an osfact install and stay this item's open proof (the boot from RAM here has no root); the way back returns Android

Rank
: 18


<a id="walleye-modem-image-iommu-passthrough"></a>
### A modem image variant whose cmdline adds iommu.passthrough=1, everything else equal to the proven modem image

Status
: dropped

Note
: dropped 2026-11-28: superseded by the per-device fix (decision 2026-11-28-walleye-iommu-stays-on-per-device-fix, the author's word)

Blocked by
: walleye-iommu-how-android-and-mainline-map-display-and-modem

About
: modem-calls

Opened
: 2026-11-28

Needs
: build

Proof
: the variant's boot.img differs from images-modem/boot-modem.img only in the cmdline (iommu.passthrough=1 added; shown by a header diff); rebuilt equal twice; UFS-off gate and AVB pass; the modem boot procedure takes it by a named image

Rank
: 20


<a id="walleye-modem-ipa-under-iommu-passthrough"></a>
### Does the modem's IPA path still work with iommu.passthrough=1? One modem boot of the variant

Status
: dropped

Note
: dropped 2026-11-28: superseded by the per-device fix (decision 2026-11-28-walleye-iommu-stays-on-per-device-fix, the author's word)

Blocked by
: walleye-modem-image-iommu-passthrough

About
: modem-calls

Opened
: 2026-11-28

Needs
: phone

Proof
: procedures/modem-boot-on-the-pixel-2.rs on the variant: modem-up passes and ipa binds with rmnet_ipa0 present (as run 10 without the flag), or the run shows where IPA or the modem differs; the research row says whether the display's flag and the modem can share one image; nothing flashed, way back to Android

Rank
: 20


<a id="walleye-iommu-how-android-and-mainline-map-display-and-modem"></a>
### How stock Android and mainline map walleye's display and modem through the SMMU, ending in the narrowest setting that keeps the display lit and the modem's SMMU on

Status
: done

Note
: Answered: research walleye-iommu-stock-android-maps-splash-before-attach, decision 2026-11-28-walleye-display-smmu-on-reset-first.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-28

Needs
: research

Proof
: a research row with sources that picks the upstream per-device answer for msm8998's display with the SMMU on (the qcom SMMU identity-domain client list for MDSS, reserved-memory iommu-addresses for the bootloader framebuffer, or the splash handover), read against stock Android's dtb and /proc/cmdline off the phone (read only) and upstream msm8998/sdm845 boards; it names the dts/driver form the display part declares, and what the display run then checks; iommu.passthrough=1 is not an answer (decision 2026-11-28-walleye-iommu-stays-on-per-device-fix)

Rank
: 18


<a id="walleye-display-reset-smmu-on-image"></a>
### Build B-r5 without iommu.passthrough=1: same kernel, dtb (resets = MDSS_BCR) and ramdisk, command line the board's own

Status
: done

Note
: B-r5-smmu 7e67cb5091c9bfbb8ea33a567a0ec70f03d3c9120839c85e49a1c18a06ed96b7 built twice equal ([images.b-r5-smmu]); gate, header check, image check and the new iommu.passthrough host test pass. Not booted: a try needs a procedure for the keeper (follow-up for the coordinator).

About
: walleye-display-s6e3fa5

Opened
: 2026-11-28

Needs
: build

Proof
: tests/host/ufs-off-image.sh and the AVB check pass, rebuild identical, and a host test that the image's command line has no iommu.passthrough

Rank
: 17


<a id="walleye-display-reset-smmu-on-try"></a>
### Try the SMMU-on B-r5 once from slot b at 5 s: faults, rcg warnings and DSI -110 counted

Status
: done

Note
: measured, failing (run 2, PR 1425): with the MDSS_BCR reset and the SMMU on, the boot's console ends at 1.119 s 'c900000.display-subsystem: Adding to iommu group 0' after 'arm-smmu preserved 0 boot mappings'; the reset alone does not keep the live splash safe. Fallback next (decision 2026-11-28-walleye-display-smmu-on-reset-first).

Blocked by
: walleye-display-console-read-in-owed-way-back

About
: walleye-display-s6e3fa5

Opened
: 2026-11-28

Needs
: phone

Proof
: procedures/display-smmu-on-on-the-pixel-2.rs

Rank
: 18


<a id="walleye-display-map-splash-before-attach"></a>
### If the reset alone is not clean with the SMMU on: msm maps the reserved splash region 1:1 in its own domain before attach (stock Android's way), as a patch for dri-devel/iommu

Status
: dropped

Note
: dropped 2026-11-29: not needed, the identity-list fix works (#1435, #1471)

Blocked by
: walleye-display-identity-client-list-try

About
: walleye-display-s6e3fa5

Opened
: 2026-11-28

Needs
: research

Proof
: tests/health/base/display-boot-clean.sh

Rank
: 17


<a id="walleye-display-splash-region-real-address"></a>
### Read where the bootloader's framebuffer really is (stock dtb says 0x9d600000+0x2400000, OnePlus reserves 0x9d400000)

Status
: dropped

Note
: dropped 2026-11-29: the splash map-before-attach fallback is not needed - the identity-list fix keeps the display lit with the SMMU on (#1435, witnessed; #1471)

About
: walleye-display-s6e3fa5

Opened
: 2026-11-28

Needs
: phone

Proof
: a research row naming the framebuffer address and size, from a read-only look (bootloader_log node, the fault iovas of a run, or MDP's SSPP/pingpong base-address registers via devmem in a b-q5 style run)

Rank
: 20


<a id="walleye-modem-ipa-dts-under-smmu"></a>
### IPA node with iommus on the anoc2 SMMU (SIDs 0x18e0 ap, 0x18e2 uc) and the SMMU on: ipa probes and the modem stays up

Status
: open

Note
: Stock gives IPA qcom,smmu-s1-bypass + disable-htw, so stock itself does not depend on translation for IPA; upstream sdm845 ipa runs behind a translating SMMU. Replaces dropped walleye-modem-ipa-under-iommu-passthrough. Read the sdm845 ipa dts and the msm8998 ipa series (pmaports MR 3531) before the node.

About
: modem-calls

Opened
: 2026-11-28

Needs
: research

Proof
: tests/health/base modem test for ipa bound (the one walleye-modem-ipa-* items use) passes with no iommu.passthrough on the command line

Rank
: 21


<a id="walleye-display-smmu-on-procedure"></a>
### A procedure that boots B-r5-smmu from RAM and judges display-boot-clean (no SMMU faults, the panel lit), and the review #1413 skipped

Status
: done

Note
: Built and reviewed; dry run and 554 steps tests pass. Run it from the keeper: procedures/display-smmu-on-on-the-pixel-2.rs (walleye-display-reset-smmu-on-try). First run keeps drm-state.txt: capture it as a fixture to judge CRTC active.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-28

Needs
: build

Proof
: procedures/display-smmu-on-on-the-pixel-2.rs (or a named-image part of the display-at-boot procedure, not the PREFIX+delay bisect) boots [images.B-r5-smmu] from RAM, reads the display-boot-clean signs (dmesg arm-smmu faults counted, DSI-1 connected, the panel bound, a CRTC active), and takes the way back; dry run and steps tests pass; an ideal-agent programmer review of #1413 and this change recorded

Rank
: 17


<a id="walleye-display-image-console-in-ramoops"></a>
### The SMMU-on display image writes its console to ramoops where stock Android's pstore reads it, and the way back shows those lines

Status
: done

Note
: Image b-r5-smmu 0715ecd0 (dtb c6d840a7: stock's ramoops sizes), research walleye-ramoops-stock-layout-image-built; the keeper's next run is walleye-display-reset-smmu-on-try.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-28

Needs
: build

Proof
: b-r5-smmu's dtb has a ramoops node with stock Android's address, size, record, console sizes and ecc (cited from the stock dtb read in research walleye-iommu-how-android-and-mainline-map-display-and-modem) and CONFIG_PSTORE_RAM in its kernel; host checks show both; image rebuilt equal, UFS-off gate passes; the display-smmu-on procedure's way back keeps console-ramoops as a file and judges whether it holds mainline lines

Rank
: 17


<a id="walleye-display-console-read-in-owed-way-back"></a>
### The SMMU-on try's pstore console read runs in the owed way back, so a failed run's console is read too

Status
: done

Note
: built 2026-11-28: the_console_is_owed group (way back reads the pstore) opened before run_group(ready); Android::previous_console shared with rootfs_boot (is_up_as_root); source tests + dry run; reviewed. Next: the SMMU-on try's run, queued by the keeper's own item.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-28

Needs
: build

Proof
: a source test that the read is part of the way back that runs after a failed step (as rootfs_boot's the_stop_is_read_in_the_pstore); one shared Android read for both callers waiting for root with is_up_as_root; the tool's tests pass

Rank
: 17


<a id="walleye-display-identity-client-list-image"></a>
### B-r5-smmu-id: B-r5-smmu's kernel plus one line adding qcom,msm8998-mdss to arm-smmu-qcom's qcom_smmu_client_of_match

Status
: done

Note
: Built 2026-11-28 (research walleye-display-identity-client-list-image-built): topic/iommu-arm-smmu-qcom-msm8998-mdss-identity 310884979b57 (checkpatch clean), tag int/walleye/display-smmu-id/v7.3/1, image b-r5-smmu-id 840755cf, image packed twice equal and rebuilt from its recipe by ensure (kernel and ramdisk are seeds), gates pass. Never booted: its try is walleye-display-identity-client-list-try.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-28

Needs
: build

Proof
: a commit on a topic branch of linux-phone-oco/linux, its subject tagged OURS(item) and checkpatch-clean, fit for upstream (iommu/arm-smmu-qcom: Add msm8998 MDSS to the identity clients); a kernel list assembled to an int/ tag; image B-r5-smmu-id built twice equal, UFS-off gate passes, no iommu.passthrough in its cmdline, ramoops as B-r5-smmu; the display-smmu-on procedure takes it by name; never booted

Rank
: 16


<a id="walleye-display-identity-client-list-try"></a>
### Try B-r5-smmu-id once from RAM: does the console pass 'Adding to iommu group 0' and the display stay clean (smmu_faults 0, rcg 0, dsi_110 0)?

Status
: dropped

Note
: DROPPED 2026-12-23 by walleye-builder under item walleye-lab-cleanup (whose word: the Top Coordinator's ruling of 2026-12-23 on that item, that items closed by inference are dropped, not done; research walleye-lab-inventory, group display-finished). The display with the SMMU on was witnessed on this image (research walleye-display-identity-client-list-run-1-witnessed) and the proven roots boot to a login with the SMMU on (research walleye-proven-2-root-run-28-author-witness-console-font-not-activated); run 1 stopped only at panel_bound. Not measured: a rerun of B-r5-smmu-id with panel_bound read from sysfs never ran. | Coordinator 2026-11-28: the one display+NFC run (procedures/osfact-display-nfc-on-the-pixel-2.rs, same identity-list kernel) goes first and also reads the panel's sysfs link; if its panel-driver text is kept, this rerun is not needed and closes on that capture. | run 1 (research walleye-display-identity-client-list-run-1-clean-panel-sign-blind): SMMU-on passes, signs 0; stopped only at panel_bound (blind on a cmdline without dyndbg). Next: check 10 reads the panel from sysfs (driver bound), then the same one command again

Blocked by
: walleye-osfact-image-display

About
: walleye-display-s6e3fa5

Opened
: 2026-11-28

Needs
: phone

Proof
: procedures/display-smmu-on-on-the-pixel-2.rs

Rank
: 17


<a id="walleye-display-smmu-panel-sign-from-sysfs"></a>
### The SMMU-on procedure judges the panel from sysfs, not from a dyndbg line

Status
: done

Note
: Built 2026-11-28; next keeper run of walleye-display-identity-client-list-try keeps panel-driver.txt, then walleye-display-panel-sign-judge-from-capture.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-28

Needs
: build

Proof
: the display-smmu-on procedure reads /sys/bus/mipi-dsi/devices/*/driver (and the panel's of_node compatible) after the boot and keeps it as panel-driver.txt; until a real run's text exists, the panel_bound sign reports 'not known yet' (not pass, not fail) and the run's verdict says so; steps tests and a dry run pass; no typed fixture (decision 2026-11-23-a-stop-is-read-before-the-fix's stand-in rule)

Rank
: 16


<a id="walleye-display-panel-sign-judge-from-capture"></a>
### The panel_bound sign judged from the captured panel-driver.txt of a real SMMU-on run

Status
: open

Note
: 2026-12-23 (walleye-builder, cleanup landing 2): kept, because the display-smmu-on procedure whose sign it judges stays. No longer blocked: item walleye-display-identity-client-list-try is dropped, and an SMMU-on run's panel-driver.txt is already on the lab (run 20261130-195140, research walleye-display-defconfig-image-run-2-display-boot-clean), which can be the captured text in place of the identity-client run the proof names. | Follows the capture (walleye-display-smmu-panel-sign-from-sysfs) and the keeper rerun.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-28

Needs
: build

Proof
: panel_bound passes on the captured panel-driver.txt of the identity-client run (copied as a fixture with its run id) and fails on that text with the driver link removed; steps tests pass

Rank
: 18


<a id="walleye-tests-never-reach-the-authors-notify"></a>
### Every walleye test spawn sets LPOCO_ATTENDED_NOTIFY to nowhere, so only a real procedure run can reach the author's phone

Status
: done

Note
: Done: procedures/steps/.cargo/config.toml pins LPOCO_ATTENDED_NOTIFY (force) for every cargo test (test the_notify_file_a_test_sees_is_nowhere); bin/attended pins it for check and --dry-run, a real run unchanged; check.yml sets it for every job; proof tests/host/tests-never-notify-selftest.sh (seen failing first, then pass); 566 steps tests pass, clippy and fmt clean.

About
: walleye-bootimage

Opened
: 2026-11-28

Needs
: build

Proof
: procedures/steps' cargo test (via .cargo/config.toml [env] or the test harness), every bin/attended check/dry-run path the CI and tests/ run, and the CI workflow env all set LPOCO_ATTENDED_NOTIFY to a path that does not exist; a test that tries to notify with a stand-in notify file in HOME shows nothing is sent (or the read refuses); the real bin/attended run is unchanged

Rank
: 15


<a id="walleye-osfact-image-display-and-nfc"></a>
### One osfact walleye image carrying the display (B-r5-smmu-id's identity-list kernel and dtb) and NFC (walleye-nfc-up, the nxp-nci node) - packed once

Status
: done

Note
: Done: boot.img 5e294989 (osfact 0.4.1 pack now, twice equal, UFS-off gate, no iommu.passthrough, ramoops as B-r5-smmu), parts in ~/Projects/walleye-build/osfact-display-nfc, [images.osfact-display-nfc], procedures/osfact-display-nfc-on-the-pixel-2.rs (dry run passes in bin/attended check), research walleye-osfact-display-nfc-image-packed-equal, decision 2026-11-28-walleye-osfact-display-nfc-kernel-old-config-nfc-overlay. Never booted.

About
: walleye-bootimage

Opened
: 2026-11-28

Needs
: build

Proof
: osfact pack gives one boot.img with both parts (the identity-list kernel with NFC built in and the nfc@28 node in its dtb, walleye-nfc-up in the ramdisk), built twice equal, UFS-off gate, no iommu.passthrough, ramoops as B-r5-smmu; a procedure (or osfact install's checks) reads the display signs and the NFC signs in one boot, dry run passes; never booted

Rank
: 16


<a id="walleye-osfact-display-dmesg-read-fixed"></a>
### Why dmesg gave no answer in 20 s on the osfact display+NFC image's shell, read from run 1's kept files, and the procedure's display read fixed

Status
: done

Note
: Cause not provable from run 1's files (research walleye-osfact-display-dmesg-silent-read); the display read now keeps partial lines (redacted), probes a new connection and asks dmesg once more there (decision 2026-11-28-walleye-a-dmesg-stall-keeps-its-evidence). Steps tests 571 pass, osfact-display-nfc dry run passes; the rerun's files will say why if it stalls again.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-28

Needs
: build

Proof
: the cause read from run 1's files (research walleye-osfact-display-nfc-run-1-nfc-passes-dmesg-silent and its lab-material folder) and said before the change (decision 2026-11-23-a-stop-is-read-before-the-fix); the display step's read then answers within its bound on a stand-in shell of that output's size (e.g. the log kept to a file on the phone and fetched, or a bounded read); steps tests and a dry run pass

Rank
: 17


<a id="walleye-osfact-display-nfc-order-swapped"></a>
### osfact-display-nfc-on-the-pixel-2 reads the display before it opens nfc0, with uptime at every step and when the shell stops

Status
: done

Note
: Built 2026-11-28: display read before the nfc0 open, uptimes.txt per step, a held display judgement; tests and dry run pass, image unchanged. Next: one keeper run of walleye-osfact-image-display.

About
: walleye-bootimage

Opened
: 2026-11-28

Needs
: build

Proof
: the procedure's display group runs before the NFC open; each step logs the phone's uptime; a dead shell is recorded with the last uptime it answered; steps tests and a dry run pass; the image unchanged (5e294989)

Rank
: 16


<a id="walleye-osfact-nfc-open-step-cut"></a>
### osfact-display-nfc's check 13 cut into its pieces, each its own step with the uptime after it: the nfc0 open, the gpio read, i2cdetect, the clk_summary read last

Status
: done

Note
: The Top 2026-11-28 (hindrance rule): a read-only research row first, then the cut tests the cause - done: research walleye-osfact-shell-and-nfc-share-what. Built (#1459), amended: five steps (state before, open alone, state after with the interrupt count, i2cdetect, clk_summary last) plus the host's USB/ping view on a dead shell. Next: the keeper's run of walleye-osfact-image-display.

About
: walleye-bootimage

Opened
: 2026-11-28

Needs
: build

Proof
: the procedure runs the open, the gpio debugfs read, i2cdetect on blsp2_i2c2 and the clk_summary read as four steps in that order, each logging the uptime it answered, the dead-shell record naming the last step that answered; steps tests and a dry run pass; image unchanged (5e294989)

Rank
: 16


<a id="walleye-osfact-shell-death-wider-read"></a>
### What kills the USB shell at check 13 on the osfact display+NFC image: what the shell and NFC share on msm8998, what stock Android does at the open, and who else saw it

Status
: done

Note
: Answered twice the same day: research walleye-osfact-shell-and-nfc-share-what (the open's aftermath, suspect) and research walleye-osfact-check-13-is-the-harness-own-deadman (research-stack, timed: the judge's 170 s wait for a done line the image never says, then the init's own 180 s self-reboot; it explains each run's stop, the other does not explain run 2's 168 s alive after the open). Decision 2026-11-28-walleye-osfact-judge-and-window-agree; next walleye-osfact-judge-and-window-agree.

About
: walleye-bootimage

Opened
: 2026-11-28

Needs
: research

Proof
: a research row, read only, with sources: what the USB gadget shell and NFC share on msm8998 (blsp2 i2c, the NFC IRQ and gpio93, the USB PHY and its clocks, the watchdog, mmcc clocks under clk_summary), what stock Android's logs and NFC HAL do at the open, whether OnePlus 5 mainline or sdm845 phones saw a freeze on NFC open or a clk_summary read; it names the likeliest cause and what the cut run (#1459's four steps) must record to test it, ending in backlog rows

Rank
: 16


<a id="walleye-osfact-judge-and-window-agree"></a>
### osfact display+nfc: the judge counts the image's done line and the procedure's steps fit inside the init's self-reboot window

Status
: done

Note
: Done 2026-11-28 (walleye-builder): loop_is_done also counts the osfact display-load's 'walleye-display: modules done' (image unchanged, no new sha256); the osfact settings cap device_wait to 50 s (OSFACT_DISPLAY_WAIT_S = 180 - 90 after - 30 shell and one read - 10 slack); test settings::tests::the_osfact_procedure_ends_inside_the_inits_self_reboot_window reads the init's 90 pets of 2 s and the built settings. Steps tests 588 pass, dry run 20 steps pass. Next: keeper reruns walleye-osfact-image-display.

About
: walleye-bootimage

Opened
: 2026-11-28

Needs
: build

Proof
: display_smmu::tests::the_judge_counts_the_done_line_the_osfact_display_load_says un-ignored and passing; a test that the osfact display+nfc procedure's bounds end before the init's 180 s window (as modem_boot's window tests); steps tests and a dry run pass

Rank
: 16


<a id="walleye-modem-by-root-services"></a>
### walleye's modem runs from the booted root's services (udev, udev-trigger, dbus, ModemManager, rmtfs, pd-mapper, tqftpserv) instead of mm-up's udevd and uevent replay in a chroot

Status
: open

Note
: The chroot binds and udev-by-hand (decisions 2026-11-27-walleye-mm-up-starts-udevd-for-the-candidate-tags, -replays-by-uevent-writes) come from entering a root instead of booting it. mm-up stays until this passes.

Waits
: lab-tools alpine-test-root-runs-its-services (docs decision 2026-11-28-test-image-boots-its-root-by-a-real-init)

About
: modem-calls

Opened
: 2026-11-28

Needs
: build

Proof
: walleye-modem-up passes on the osfact image entered by switch_root, with no mm-up step

Rank
: 30


<a id="walleye-nfc-by-neard"></a>
### nfc0 brought up and polled by neard (nfctool) on the booted root, beside walleye-nfc-up's known answer

Status
: done

Note
: proven by run 18 (research walleye-nfc-by-neard-run): nfc-present passes, rc-service neard status started, nfctool -l lists nfc0, poll ends with no target; install.log in research/osfact/2026-12-01-neard-run

About
: nfc

Opened
: 2026-11-28

Needs
: phone

Proof
: tests/host/osfact-neard-run.sh passes; then the keeper's osfact install now: nfc-present, rc-service neard status and nfctool's poll ending with no target in install.log

Rank
: 31


<a id="walleye-declare-self-reboot-window"></a>
### device.toml declares self_reboot_window = 180 on walleye's test images that end themselves (the osfact display+NFC image, the modem image)

Status
: done

Note
: boot_wait 10 and bounds landed; the modem image's boot_wait is not known yet

About
: walleye-bootimage

Opened
: 2026-11-28

Needs
: build

Proof
: device.toml has self_reboot_window = 180 on [images.osfact-display-nfc] (and the modem image), cited from its init's window; the osfact-display-nfc procedure's steps carry .within() (lab-tools #541: Step::within, boot_once opens the window); a dry run whose step bounds pass the window is refused naming the steps, and the real procedure's dry run passes; bin/check-device-toml.sh and bin/attended check pass

Rank
: 16


<a id="walleye-stock-kernel-reference-confirmed"></a>
### Confirm walleye's stock kernel reference: is kernel/msm android-msm-wahoo-4.4-android11 @52750b8f the phone's own stock kernel, or which commit is

Status
: open

Note
: Orchestration 2026-11-29: offline first, no phone - the kernel version string in walleye's final stock factory image's boot.img (the factory images kept in ~/lab-material, or Google's published one, checksum checked), against docs' rhizoid tag reference/android-walleye-stock/android11-52750b8f. If it differs, the research names the matched commit and the coordinator sends it to orchestration, which moves the edge's commit and tag. The phone's /proc/version only if the image is not at hand. | The Top 2026-11-28: rhizoid pins android-walleye-stock = kernel/msm android-msm-wahoo-4.4-android11 @52750b8f as primary, LineageOS only as a labelled extra (decision 2026-11-27-walleye-modem-stock-android-reference-no-sim-goal: stock Android is the reference). After the osfact path.

About
: walleye-bootimage

Opened
: 2026-11-29

Needs
: research

Proof
: a research row: the phone's /proc/version read over adb on stock Android (read only, no Linux boot) or the stock boot.img's version string, matched against 52750b8f's build (its version, the -g<sha> suffix, the build date); it says whether 52750b8f is that kernel or names the commit that is

Rank
: 35


<a id="walleye-osfact-switch-root-handover"></a>
### walleye's osfact ramdisk init hands PID 1 to switch_root as the plan asks, and device.toml declares [install.root_connection] (ssh) with walleye's own key path

Status
: done

Note
: proven by keeper run 2026-11-30 (research walleye-osfact-switch-root-handover-run-passes): sshd answered with the test key at 41 s, test -e /sbin/init passed; used by run 1 (no go was open)

About
: walleye-bootimage

Opened
: 2026-11-29

Needs
: phone

Proof
: the osfact image's init (PID 1) execs switch_root into the pushed root when the plan's enter line asks, tested on a stand-in (the exec line and its order); device.toml has [install.root_connection] for ssh with the key's path on the lab (the key itself a mode-600 file outside the repo, never in git) and way_back.root_command; osfact install now --dry-run lists the switch_root enter and the ssh check; image rebuilt, UFS-off gate passes; then one keeper run proves the handover

Rank
: 11


<a id="walleye-parts-into-topics"></a>
### Each proven part's board node and 'arm64: defconfig: Enable X' move into its topic (display, NFC, modem, touch, UFS); the matching dt/ variant, overlay and build/ fragment retire

Status
: open

Note
: TOUCH part retired 2026-12-03 (builder): build/walleye.config's three RMI4 =y lines and build-z20.sh are gone, kernel-touch-f12.sh fails when a fragment names an RMI4 symbol (decision 2026-12-03-walleye-touch-part-retires-its-config-lines-the-old-board-file-goes-whole); no dt/ touch variant existed, and the touch block of the old board file leaves with that file (item walleye-old-board-file-retires). Left: UFS only - the UFS run (image ufs-on-board 7b401522, built 2026-12-02, research walleye-ufs-image-built; never to boot before the stage's word), then the retirement of dt/msm8998-google-walleye-ufs.dts (build/walleye-ufs-root.config retired 2026-12-01). Display part DONE 2026-11-30. NFC part DONE 2026-12-01 (image nfc-defconfig e2d2ec2b, run 2). MODEM part DONE and retired 2026-12-03 (#1844; image modem-defconfig 02508b7c, run 22). TOUCH part: topic/walleye-touch, proven on the composed base (run 33, guided); its own image touch-defconfig is no row any more. The combined display-and-NFC image row and tests/host/osfact-display-nfc-ramdisk.sh stay (they read built bytes). Kernel clone worktrees of the modem-part and touch /1 tags: see the session log 2026-12-03-walleye-builder-touch-part-retired. | 2026-12-23: walleye-lab-cleanup landing 5 took the rows touch-defconfig and display-panel-series-defconfig out of device.toml (git keeps them; neither was a kept image's recipe control). display-panel-series-defconfig is restored in a landing of its own, for walleye-glass-read-known-case. touch-defconfig stays out: the TOUCH part is proven on the composed base and nothing left in this item boots that image.

Waits
: the UFS run on the phone (image ufs-on-board 7b401522, the lane's UFS stage); nothing is left for a builder before it

About
: walleye-bootimage

Opened
: 2026-11-29

Needs
: build

Proof
: per part: the image from the tag (no dt/ file, no part fragment) passes that part's health check (display-boot-clean, nfc-present, modem-up, touch, ufs-sustained-read); the retired file is gone in the same change

Rank
: 10


<a id="walleye-carried-series-by-message-id"></a>
### Others' series carried by message-id: topic/walleye-fuel-gauge-rfc and topic/walleye-tas2557-v3 remade with b4 shazam MSGID on v7.3, their upstream-item rows naming the lore thread (--bug) and version

Status
: done

Note
: Done 2026-11-30: both topics tree-equal to b4 shazam on v7.3 (tas2557: -v 3 of 20260717233402.414326-1-morf3089@gmail.com; fuel gauge: -P 1-3 of 20251124-pmi8998_fuel_gauge-v1-0-dd3791f61478@ixit.cz, 3 of 8 patches); upstream items tas2557-v3-boiano, fuel-gauge-rfc-heidelberg carry the thread and version; tad q carried names both. Topic commits NOT remade (their tips are named by known-good tags; tree equality is the proof). Left: the tries of Baryshkov's clock/interconnect series, Packett's q6afe fix, pm8916_wdt rebase, the Tested-by drafts (each after a phone pass) - not in this item's proof; tas2557 v4 and the HDMI lore check are their own items.

About
: walleye-bootimage

Opened
: 2026-11-29

Needs
: build

Proof
: b4 shazam of the recorded message-id on v7.3 gives the topic's tree (git diff empty), for both topics; tad q carried names the thread for both

Rank
: 8


<a id="walleye-proven-list"></a>
### walleye's one kernel: [lists.proven] (board, then every proven part's topic, each known-good with its run), tag int/walleye/proven/v7.3/1 built with LOCALVERSION -proven-1, osfact's image of it booted with every proven part's check passing

Status
: done

Note
: Done 2026-12-02 by run 25 (PRs 1755-1757): proven/1 in one boot from RAM - kernel-from-proven-list, display-boot-clean and touch-axes pass, verdict pass, way back equal. Its proof (the parts on proven/1 in one boot) is met. The root's own suite not reporting is item walleye-root-health-suite-reports-on-the-phone (the phone half of walleye-composed-base-health-in-root), not this item's. Next: publish tag int/walleye/proven/v7.3/1 (walleye-proven-1-tag-published).

Blocked by
: walleye-touch-axes-health-check

About
: walleye-bootimage

Opened
: 2026-11-29

Needs
: phone

Proof
: tests/health/base/kernel-from-proven-list.sh passes on the phone together with display-boot-clean and the touch check in one boot of the proven/1 image (the parts on proven/1); nfc-present joins when NFC enters the list, ufs-sustained-read and modem-up when their parts are proven on the base

Rank
: 9


<a id="walleye-board-topic"></a>
### topic/walleye-board on v7.3: msm8998-google-walleye.dts as one upstream-form patch (UFS off, only what v7.3 supports), OURS(walleye-board), its upstream-item row (qcom tree, arm64-for)

Status
: done

Note
: proven by the board images' boots from RAM: board (#1499: shell, gadget, no oops) and board-gpio with the wrapper fix (#1514: 10/10, 0 oops, pmi8998-charger USB online); dtbs_check clean on the topic (#1487). The parts dt/ carried beyond the board (touch, NFC, sensor hub, vibrator, fuel gauge, pmic-wdt enable) move into their own topics in walleye-parts-into-topics, by design (decision 2026-11-29-walleye-kernel-work-in-topics-one-proven-list).

Blocked by
: walleye-board-tps61099-vbus-deferral,walleye-boot-named-image-procedure

About
: walleye-bootimage

Opened
: 2026-11-29

Needs
: phone

Proof
: dtbs_check clean on the topic; the ufs-off image built from int/walleye/LIST/v7.3/N with the board topic first boots by fastboot boot and passes its health checks as the dt/ dtb did

Rank
: 10


<a id="walleye-board-image-from-tag"></a>
### The ufs-off image from int/walleye/ufs-off/v7.3/2 (board topic first): its dtb is the tag's board dts under the lab's overlay wrapper and stubs; sha256 of every part

Status
: done

Note
: Done 2026-11-29 (walleye-builder): the ufs-off image from int/walleye/ufs-off/v7.3/2 (tag published): [kernel_builds.walleye-ufs-off-board] sha 07e7b68a (built equal in Nix's sandbox; differs from the slpi kernel because the version string carries the tag's build clock), dtb edbeda3c (tag's board dts, unedited, under wrapper + 126 stubs, research/walleye-board-image-from-tag/2026-11-29), [images.board] ed1dcc8f recipe on z21, image ensure --rebuild board equal. ufs-off-image.sh passes on the image; the dtb passes dtbo-overlay-merges, overlay-collisions, overlay-clock-gcc, adreno-smmu-disabled. Boots: NOT KNOWN YET - one keeper run queued on walleye-board-topic (image board, in [kernels] test).

About
: walleye-bootimage

Opened
: 2026-11-29

Needs
: build

Proof
: device.toml [kernel_builds] and [images] rows for the tag with sha256 for every part; tests/host/ufs-off-image.sh passes on it; the dtb's overlay merge with the vendor dtbo succeeds (tests/host/dtbo-overlay-merges.sh)

Rank
: 9


<a id="walleye-topics-known-good-tested"></a>
### Every known-good entry in walleye's kernel/topics.toml carries test_run and tested_commit, as real rhizoid needs

Status
: open

Note
: Orchestration 2026-11-29 (lab-tools #547).

About
: walleye-bootimage

Opened
: 2026-11-29

Needs
: build

Proof
: each known-good entry names the run that proved it (test_run, a run id or research row) and the commit it ran (tested_commit), read from the records, not inferred; an entry with no proving run is marked not known yet, not known-good; the lab's checks pass

Rank
: 13


<a id="walleye-dsi-panel-graph-endpoint"></a>
### topic/walleye-board and the panel topic carry the DSI-to-panel graph endpoint Kozlowski's v4 makes required

Status
: done

Note
: Done 2026-11-29 (walleye-builder): the graph endpoint is carried by topic/walleye-panel-s6e3fa5 @ 4585483f5e8e (pushed, read back; old tip at archive/walleye-panel-s6e3fa5-db21bdf17); the board topic needs none (its DSI is disabled). dtbs_check clean against the v4 binding, list ufs-off-panel-series assembles; research walleye-dsi-panel-graph-endpoint-dtbs-check. No ufs-off /3 or [images.board] rebuild: the board topic did not change. Remaining for walleye-parts-into-topics: OURS tags on mdss-reset, the defconfig =m patch, the panel's image and health check, retiring dt/ display variants.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-29

Needs
: build

Proof
: both topics' dts carry the port/endpoint graph between mdss_dsi0 and the panel as the v4 binding requires (cited by message-id from docs research lore-relevant-work-2026-11-29); dtbs_check clean against the v4 binding; the topics' commits checkpatch-clean and tagged; the kernel list assembles

Rank
: 8


<a id="walleye-board-tps61099-vbus-deferral"></a>
### Why the tps61099 charger waits on its VBUS GPIO in the board topic, read and fixed, so a power_supply appears

Status
: done

Note
: proven by the board-gpio boot (PR 1514): with the vendor overlay's /soc@0/tps61099 disabled in the board wrapper (#1509), pmi8998-charger is listed (USB, online, Full), 0 oops; why the regulator found no GPIO is moot with the node off (the spmi-gpio dyndbg lines did not print).

Blocked by
: walleye-board-tps61099-wrapper-and-gpio-read

About
: walleye-bootimage

Opened
: 2026-11-29

Needs
: build

Proof
: the deferral read from the board boot's dmesg (PR 1499's run) and the board dts against the dt/ variant that had a power_supply, cited before any change; the board topic carries the fix, checkpatch-clean and tagged; image rebuilt equal; then the board boot shows power_supply and matches dt/'s health

Rank
: 11


<a id="walleye-boot-named-image-procedure"></a>
### One procedure boots any declared test image by name from RAM and reads the base health, so no keeper boots by hand

Status
: done

Note
: Landed: procedures/boot-image-on-the-pixel-2.rs (WALLEYE_BOOT_IMAGE=NAME bin/attended run boot-image-on-the-pixel-2); dry run and the steps tests pass. A real run on the phone is the keeper's, on any declared image.

About
: walleye-bootimage

Opened
: 2026-11-29

Needs
: build

Proof
: procedures/boot-image-on-the-pixel-2.rs (WALLEYE_BOOT_IMAGE=NAME bin/attended run boot-image-on-the-pixel-2) boots [images.NAME] from RAM by fastboot boot, reads the shell, gadget, dmesg oops count and power_supply, keeps them, takes the way back; dry run and steps tests pass

Rank
: 12


<a id="walleye-alpine-profile-enables-services"></a>
### walleye's own osfact Alpine profile enables its services ([[enable]] links: udev, dbus, sshd, modemmanager, rmtfs, tqftpserv) and the phone's rc-status shows them started

Status
: in-progress

Note
: Keeper run 2026-11-30 (research walleye-osfact-services-run-reads-why): the read works (device.toml's check now sh -c '...': osfact sends each word quoted, a bare && failed run 1). rc-status: udev, udev-trigger, udev-settle, udev-postmount, dnsmasq, sshd, networking, rmtfs started; dbus stopped (checkpath: owner root:messagebus not found: no messagebus user, no /etc/machine-id in the packed root), modemmanager stopped (needs dbus, polkit); tqftpserv failed at boot yet starts by hand (why not known yet: CONFIG_QRTR=m, no log, no syslog in the profile). Proof not met until dbus, modemmanager, tqftpserv start: items walleye-root-messagebus-user, walleye-root-syslog-and-qrtr-order. pd-mapper and neard not known yet (lab-tools). The way back is by hand still (osfact-pack-declares-after).

Blocked by
: walleye-root-syslog-and-qrtr-order

About
: walleye-bootimage

Opened
: 2026-11-29

Needs
: phone

Proof
: tests/host/osfact-services-read.sh passes (done); then on the phone after switch_root the run's install.log holds rc-status -a and each not-started service's status, init script and logs, kept as rc-status.txt; rc-status lists each enabled service started, or the log names why not; pd-mapper and neard not known yet until lab-tools packages them

Rank
: 11


<a id="walleye-board-tps61099-wrapper-and-gpio-read"></a>
### The board image's wrapper disables /soc@0/tps61099, and one variant carries the spmi-gpio dyndbg words so a boot says why the regulator's GPIO is not found

Status
: done

Note
: proven by keeper boot of board-gpio (run boot-board-gpio-20261130-003300): pmi8998-charger power_supply listed; research walleye-board-gpio-boot-charger-registers. Next: fuel gauge (capacity/present/temp absent); the spmi-gpio dyndbg lines did not print, not known yet

Blocked by
: walleye-boot-named-image-procedure

About
: walleye-bootimage

Opened
: 2026-11-29

Needs
: phone

Proof
: the keeper's boot of board-gpio (lpoco lab fastboot boot) shows power_supply, or its dmesg names the GPIO failure from the spmi-gpio debug lines (gpio@c000 try to register 26 pins present or absent)

Rank
: 11


<a id="walleye-panel-binding-maintainer-line"></a>
### The s6e3fa5 panel binding in topic/walleye-panel-s6e3fa5 carries maintainers: Vladimir Kanishchev <grenudi@gmail.com>

Status
: open

Note
: No agent writes his Signed-off-by.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-29

Needs
: build

Proof
: the binding's maintainers: line reads exactly that (decision 2026-11-29-walleye-binding-maintainer-is-the-author); dt_binding_check clean against v4; checkpatch clean but for the absent Signed-off-by, which is his to add; the topic's old tip kept before the rewrite

Rank
: 12


<a id="walleye-receiver-wait-test-flaky"></a>
### modem_boot::tests::a_receiver_that_never_listens_is_named_after_the_wait is timing-dependent: it failed once in 'the attended tries prove themselves' on a data-only PR and passed on rerun

Status
: open

Note
: Seen on google-walleye-lab #1531 (2026-11-30), a data-only change; the second such test after the mmcli ask's.

About
: walleye-bootimage

Opened
: 2026-11-30

Needs
: build

Proof
: the test runs on the fake clock the mmcli ask test uses (walleye-mmcli-ask-test-flaky, #1399), so it passes 200 runs in a row under load and still fails when the wait's naming is broken

Rank
: 12


<a id="walleye-root-messagebus-user"></a>
### walleye's osfact Alpine profile gives the root a messagebus user and group and /etc/machine-id, so dbus starts (and ModemManager can)

Status
: done

Note
: proven by run 14 (research walleye-machine-id-absent-run-dbus-modemmanager-start): rc-status shows dbus and modemmanager started. tqftpserv failing at boot is walleye-root-syslog-and-qrtr-order's.

Blocked by
: walleye-osfact-0-16-1-readme

About
: walleye-bootimage

Opened
: 2026-11-30

Needs
: phone

Proof
: a keeper run's rc-status shows dbus and modemmanager started on the root packed by tests/host/osfact-alpine-profile.sh

Rank
: 8


<a id="walleye-root-syslog-and-qrtr-order"></a>
### walleye's Alpine root keeps a log (syslog) and loads qrtr before tqftpserv, so why tqftpserv failed at boot is read and fixed

Status
: open

Note
: From the services run: tqftpserv failed at boot, started ok by hand afterwards; /var/log empty (busybox syslog not enabled), CONFIG_QRTR=m with no qrtr line in dmesg. Candidates, none proven: the qrtr module not loaded when tqftpserv starts; a race with the remoteproc/smd. Enable syslog and modules-load first, then read.

About
: walleye-bootimage

Opened
: 2026-11-30

Needs
: build

Proof
: tests/host/osfact-alpine-profile.sh passes; a keeper run's rc-status shows tqftpserv started and /var/log holds its lines

Rank
: 11


<a id="walleye-osfact-declare-after-way-back"></a>
### device.toml declares [install] after = "way-back" for the osfact switch_root plan, so a good run returns to Android by itself

Status
: done

Note
: Host side proven 2026-11-30: tests/host/osfact-switch-root-plan.sh pass on osfact 0.10.0 (research osfact-0100-after-way-back-declared). Not measured: the phone's return to Android by itself (back_on) - the next keeper run reads it.

About
: walleye-bootimage

Opened
: 2026-11-30

Needs
: build

Proof
: device.toml has after = "way-back" on the switch_root plan (not a boot-only plan, which 0.10.0 refuses); osfact pack writes it into install.toml; install now --dry-run lists the way back after the root check; then the next keeper run returns to Android with no hand step, confirmed by back_on

Rank
: 10


<a id="walleye-display-panel-series-boot"></a>
### Boot the display image of the panel series' tag once: display-boot-clean without any dt/ display file

Status
: done

Note
: proven by procedures/display-smmu-on-on-the-pixel-2.rs on display-panel-series, run 9 (research walleye-display-panel-series-run-9-stubbed-dtb-clean): 12 modules ok, no SMMU fault, DSI-1 connected, drm up, panel bound. xg1..xg5 not needed. crtc_active and the glass not judged.

Blocked by
: walleye-vendor-overlay-targets-stubbed

About
: walleye-display-s6e3fa5

Opened
: 2026-11-30

Needs
: phone

Proof
: procedures/display-smmu-on-on-the-pixel-2.rs passes on image display-panel-series (12 modules ok, no SMMU fault, DSI-1 connected, drm up, panel bound)

Rank
: 10


<a id="walleye-display-panel-series-dtb-diff"></a>
### Diff the panel-series display dtb against B-r5-smmu-id's known-good one, and the msm module's OF matches, to name why msm does not probe

Status
: done

Note
: Done 2026-11-30: research walleye-display-panel-series-dtb-diff - the display subtrees and msm.ko's OF aliases match, the dtb is not the cause (not known yet); candidate: a silent -EPROBE_DEFER (ubwc config / smem). display-smmu-on now keeps devices_deferred and the display nodes' driver links as devices-deferred.txt; the rerun is item walleye-display-panel-series-boot.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-30

Needs
: build

Proof
: a research row with the dts diff of the display subtree (both dtbs decompiled; mdss/mdp/dsi/panel compatibles, status, clocks, iommus, port/endpoint graph, HDMI children) and the msm.ko alias/OF match table checked against the nodes' compatibles; it names the cause or says not known yet; if named, the topic is fixed, the image rebuilt equal and the UFS-off gate passes

Rank
: 9


<a id="walleye-display-dsi-defer-kernel-diff"></a>
### Why c994000.dsi defers silently on the panel-series kernel but not on B-r5-smmu-id's: diff the two kernels' msm DSI and panel code, and their module lists

Status
: done

Note
: Done 2026-11-30: research walleye-display-dsi-defer-kernel-diff: msm/soc-qcom/base code identical on both tags, the diff is the panel driver and bindings; cause not known yet, narrowed to a silent regulator defer in msm_dsi_host_init (vdd/vdda); the module lists were compared in #1551.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-30

Needs
: build

Proof
: a research row, host only: git diff of drivers/gpu/drm/msm/dsi, the s6e3fa5 panel driver and their bindings between int/walleye/display-smmu-id/v7.3/1 and int/walleye/ufs-off-panel-series/v7.3/2, read for the DSI host's probe path (mipi_dsi_host_register, of_graph/devm_drm_of_get_bridge, regulator and clock gets that can return -EPROBE_DEFER); the two images' module lists compared (13 against 12, from ~/lab-material run files); it names the cause or says not known yet; if named, the topic is fixed and the image rebuilt

Rank
: 9


<a id="walleye-display-dsi-vdd-supply"></a>
### The panel-series topic's DSI node gets the vdd-supply (and vdda) the known-good B-r5-smmu-id dtb has, read on the host, then the image is rebuilt

Status
: done

Note
: Done 2026-11-30 (research walleye-display-dsi-vdd-supply): vdd-supply = vreg_l1a_0p875 (the known-good dtb's, read) is in topic/walleye-panel-s6e3fa5 (tip bae99f27, old tip archived), tag int/walleye/ufs-off-panel-series/v7.3/3, display-panel-series image f43d8bd5 rebuilt equal twice, host checks pass. Whether it clears c994000.dsi's defer is the keeper's run (walleye-display-panel-series-boot).

About
: walleye-display-s6e3fa5

Opened
: 2026-11-30

Needs
: build

Proof
: the known-good dtb's dsi0 vdd-supply/vdda-supply targets read (decompiled) and cited; the topic's board or panel commit carries the same supplies, checkpatch-clean, dtbs_check clean against the v4 DSI binding; the kernel list reassembled and the display-panel-series image rebuilt equal, UFS-off gate passes; the research row says why #1550's diff missed it

Rank
: 9


<a id="walleye-display-dsi-defer-dyndbg-image"></a>
### A display-panel-series variant whose cmdline turns on dynamic debug for msm DSI, the regulator core and the driver core's probe deferral, so one run prints why c994000.dsi defers

Status
: done

Note
: Built 2026-11-30: image display-panel-series-dyndbg, sha256 3a0c8b9f, a recipe of control display-panel-series (header differs only; kernel, dtb, ramdisk are f43d8bd5's, tag /3) with cmdline 'clk_ignore_unused panic=5 androidboot.hardware=walleye androidboot.dtbo_idx=3 log_buf_len=1M dyndbg="file dsi*.c +p;file *regulator/core.c +p;file dd.c +p"' (155 bytes, budget 160: ignore_loglevel and androidboot.console left out). CONFIG_DYNAMIC_DEBUG=y in the kernel.config; rebuilt equal from its recipe by make land-check; UFS-off gate and header-equals-recipe pass; in [kernels] test. Never booted: not known yet.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-30

Needs
: build

Proof
: an image display-panel-series-dyndbg from the same tag (int/walleye/ufs-off-panel-series/v7.3/3) whose cmdline adds dyndbg for drivers/gpu/drm/msm/dsi/*, drivers/regulator/core.c and drivers/base/dd.c (+p) and a bigger log_buf_len, with CONFIG_DYNAMIC_DEBUG checked in its config; rebuilt equal, UFS-off gate passes; the display procedure can name it; the cmdline stays within the header budget (walleye-cmdline-budget)

Rank
: 9


<a id="walleye-display-dsi-defer-drm-debug-image"></a>
### A display-panel-series variant with drm.debug=0x2 (msm's DBG is DRM_DEBUG_DRIVER), so one run prints where msm_dsi_host_init returns -EPROBE_DEFER

Status
: done

Note
: Done 2026-11-30: image display-panel-series-drmdebug (ba3e0afe), the control's header with drm.debug=0x2 and log_buf_len=1M, 100 characters of command line (budget 160); built from its recipe, hash fixed by nix, header-equals-recipe, image-recipe and UFS-off gate pass; in [kernels] test. The display procedure takes WALLEYE_BOOT_IMAGE=NAME (argenv, optional; steps tests 604 ok; dry run walks the image by its key). Boot: item walleye-display-panel-series-boot.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-30

Needs
: build

Proof
: image display-panel-series-drmdebug from tag v7.3/3 whose cmdline carries drm.debug=0x2 and log_buf_len, within the 160-byte header budget (the dyndbg words dropped, as they printed nothing in run 4); rebuilt equal, UFS-off gate passes; the display procedure boots it by its own key without a hand edit

Rank
: 9


<a id="walleye-boot-image-procedure-takes-recipe-images"></a>
### boot-image-on-the-pixel-2 boots recipe-built images (no SHA256SUMS line needed), and the display procedure takes its image by key without a hand edit

Status
: done

Note
: Done 2026-12-01 with walleye-nfc-procedure-takes-an-image-key: host::the_image_is_declared - a recipe image ([images.NAME.recipe]) is ensured by device.toml's sha256 with no SHA256SUMS line; a seed keeps its SHA256SUMS line; boot-image and nfc-boot use it (slpi, modem keep their seeds' check). WALLEYE_BOOT_IMAGE already selected the image in boot-image.

About
: walleye-bootimage

Opened
: 2026-11-30

Needs
: build

Proof
: the procedure's image check reads the sha256 from device.toml's [images.NAME] for recipe images (and SHA256SUMS only for seeds); WALLEYE_BOOT_IMAGE (or a key) selects the display procedure's image without editing it; steps tests and dry runs pass for a recipe image and a seed

Rank
: 10


<a id="walleye-display-dsi-crossover-image"></a>
### display-panel-series-xdtb: the panel-series kernel and ramdisk (tag v7.3/3) with B-r5-smmu-id's known-good dtb

Status
: done

Note
: proven by run 6 (research walleye-display-panel-series-xdtb-run-6-dsi-bound): c994000.dsi bound with the known-good dtb on the panel-series kernel; cause in the dtb. Next: whole-tree dtb diff (coordinator to rank).

About
: walleye-display-s6e3fa5

Opened
: 2026-11-30

Needs
: phone

Proof
: display-smmu-on-on-the-pixel-2 with WALLEYE_BOOT_IMAGE=display-panel-series-xdtb: c994000.dsi bound or still deferred, read from the run's devices_deferred

Rank
: 9


<a id="walleye-display-dsi-whole-tree-dtb-diff"></a>
### Name the panel-series dtb's difference that keeps c994000.dsi deferring: a whole-tree diff against B-r5-smmu-id's dtb, which binds it on the same kernel (crossover run 6)

Status
: dropped

Note
: DROPPED 2026-12-23 by walleye-builder under item walleye-lab-cleanup (whose word: the Top Coordinator's ruling of 2026-12-23 on that item, that items closed by inference are dropped, not done; research walleye-lab-inventory, group display-finished). The cause was found by the crossover instead: the panel series' mdss_dsi0 symbol (research walleye-display-panel-series-xstub-binds), and the stubbed image passed (research walleye-display-panel-series-run-9-stubbed-dtb-clean). Not measured, against its proof's words: the whole-tree diff itself named no difference, no tag was reassembled for it. Why the earlier reads could not see it: research walleye-display-dsi-reverse-bisect-images-built (the normaliser drops __symbols__). | 
2026-11-30 (builder): the host diff is done - research walleye-display-dsi-whole-tree-dtb-diff: the DSI host's whole dependency chain is equal in both dtbs by meaning, so the difference is not named; five groups differ elsewhere. Open until the bisect (item walleye-display-dsi-crossover-bisect-images, then keeper runs) names it and the topic is fixed to match.

Blocked by
: walleye-display-panel-series-boot

About
: walleye-display-s6e3fa5

Opened
: 2026-11-30

Needs
: build

Proof
: both dtbs decompiled and diffed over the whole tree (not only the display subtree): every node c994000.dsi and its phy reference by phandle - regulators and their parents, pinctrl states, clocks/assigned-clocks, power-domains, interconnects, the port/endpoint graph and the HDMI children - and the /chosen, aliases and reserved-memory; the difference named and cited; the panel-series topic fixed to match; tag reassembled, image rebuilt equal, UFS-off gate passes; the research row says why the #1550 and #1554 reads missed it

Rank
: 40


<a id="walleye-display-dsi-crossover-bisect-images"></a>
### Build the crossover bisect images: the panel-series dtb plus one group of the known-good dtb's differences each

Status
: done

Note
: Done 2026-11-30 (research walleye-display-dsi-crossover-images-built): five images display-panel-series-xg1..xg5, each the panel-series image with its dtb plus one group of the known-good dtb's differences (1 panel pinctrl sleep, 2 rpm constraints and rails l6/l28, 3 touchscreen, wdt, fuel gauge with the rails, 4 reserved-memory layout, 5 google,wahoo). tools/walleye-dtb-crossover makes each dtb from build/dtb-crossover/gN-*.dtsi; tests/host/dtb-crossover.sh proves each group removes only its own lines of the captured diff and adds none. Built from the recipe equal to the declared sha256 and rebuilt equal; ufs-off, ramoops, no-iommu-passthrough and recipe gates pass. Boot each with WALLEYE_BOOT_IMAGE=display-panel-series-xgN in item walleye-display-panel-series-boot (keeper).

About
: walleye-display-s6e3fa5

Opened
: 2026-11-30

Needs
: build

Proof
: images built twice equal for each group, gates pass, each [images.NAME] has its recipe dtb sha and its group named; walleye-display-panel-series-boot's procedure takes each by WALLEYE_BOOT_IMAGE

Rank
: 9


<a id="walleye-dtb-crossover-normaliser-native"></a>
### tests/host/dtb-crossover.sh's dts normaliser treats null phandles and power-supplies natively, so its two typed exemptions go

Status
: dropped

Note
: DROPPED 2026-12-23 by walleye-builder under item walleye-lab-cleanup (whose word: the Top Coordinator's ruling of 2026-12-23 on that item, that items closed by inference are dropped, not done). The inventory (research walleye-lab-inventory) kept it, group display-finished: whether tests/host/dtb-crossover.sh is still used decides it. The group try-display-dsi-crossover decides that: the groups the test proved (xg1..xg5) left the repository, so the test did too (decision 2026-12-23-walleye-cleanup-takes-a-groups-readers-with-it); the crossover ended with the display bisect (research walleye-display-panel-series-xstub-binds). Not measured, against its proof's words: the normaliser was not taught null phandles or power-supplies, the two typed exemptions were never removed, and no stand-in with a leaking swap was run. | From the bisect builder (PR 1570, 2026-11-30).

About
: walleye-display-s6e3fa5

Opened
: 2026-11-30

Needs
: build

Proof
: the normaliser reads a null phandle and a power-supplies list as values (not text), the test's two typed exemptions are removed, and the test still proves each of xg1..xg5 removes only its own lines of the captured diff; it fails on a stand-in where a group's swap leaks into another's

Rank
: 30


<a id="walleye-display-dsi-reverse-bisect-images"></a>
### Reverse bisect of the DSI defer: B-r5-smmu-id's working dtb with one piece taken from the panel-series dtb each - the five groups, plus the normaliser's two exemptions (null phandles, power-supplies)

Status
: done

Note
: Built 2026-11-30 (research walleye-display-dsi-reverse-bisect-images-built): xr1..xr6 and xstub in [kernels] test, gates pass, rebuilt equal; xr6 carries only the power-supplies half of the two exemptions (the mmcc list is equal by meaning). Boot xstub first (decision 2026-11-30-walleye-boot-the-symbol-image-before-the-reverse-six).

About
: walleye-display-s6e3fa5

Opened
: 2026-11-30

Needs
: build

Proof
: six images display-panel-series-xr1..xr6 on the panel-series kernel (as xdtb): xr1..xr5 = the working dtb with group N reverted to the panel-series value, xr6 = the working dtb with the null-phandle and power-supplies differences the normaliser exempted set to the panel-series values; each in device.toml [kernels] test, rebuilt equal, gates pass; then one keeper session boots all six, and the one that loses c994000.dsi's bind names a necessary piece

Rank
: 9


<a id="walleye-profile-drops-script-glue"></a>
### walleye's Alpine profile drops its hand script glue now that osfact runs the packages' own install scripts (messagebus, dnsmasq, klogd, shadow, setuid helpers, /sbin/init)

Status
: done

Note
: Done 2026-11-30 on the lab host: rootfs/osfact-alpine.toml retired; walleye packs with lab-tools' osfact/distributions/alpine/distribution.toml (osfact 0.16.0, pinned in bin/install-osfact.sh) plus parts/ core, modem, lab/usb-access and commons qcom/modem-userland; tests/host/osfact-alpine-profile.sh passes (research walleye-alpine-root-from-the-shared-distribution-and-parts). The phone half - the next services run shows dbus and modemmanager started - is item walleye-root-messagebus-user, queued for the keeper.

Blocked by
: walleye-display-dsi-reverse-bisect-images

About
: walleye-bootimage

Opened
: 2026-11-30

Needs
: build

Proof
: rootfs/osfact-alpine.toml gains the [[emulator]] table osfact 0.11.0 needs for a foreign-arch build and drops every [[file]]/[[link_list]]/user entry the install scripts now make; packed twice equal on the lab host; the packed root holds the messagebus user and /sbin/init; then the next services run shows dbus and modemmanager started (closing walleye-root-messagebus-user)

Rank
: 9


<a id="walleye-display-dsi-symbol-image-boot"></a>
### Boot display-panel-series-xstub once: c994000.dsi bound or deferred, and pinctrl-names of the dsi node read

Status
: done

Note
: proven by run 8: c994000.dsi bound, drm up, panel bound (research walleye-display-panel-series-xstub-binds). pinctrl-names not read (not kept by the procedure). Next: builder fixes the board topic / stub generation so the symbol is right in the panel series' dtb.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-30

Needs
: phone

Proof
: procedures/display-smmu-on-on-the-pixel-2.rs with WALLEYE_BOOT_IMAGE=display-panel-series-xstub: c994000.dsi bound or deferred is recorded, and the dsi node's pinctrl-names read

Rank
: 9


<a id="walleye-vendor-overlay-targets-stubbed"></a>
### Every vendor-dtbo target label resolves to a stub in walleye's dtbs, checked on the host for every image; the panel-series image rebuilt with it

Status
: done

Note
: Landed: tools/walleye-dtb-overlay-targets, tests/host/dtb-overlay-targets-stubbed.sh (+ allow, exempt, selftest); display-panel-series image rebuilt equal. Not known yet: that it binds (the keeper's run of walleye-display-panel-series-boot); the 13 exempt images are not rebuilt.

About
: walleye-bootimage

Opened
: 2026-11-30

Needs
: build

Proof
: a host check (tests/host/) lists the fixup targets of the phone's dtbo entry 3 and fails a dtb where any resolves to a node that is not an empty stub; it fails on display-panel-series (mdss_dsi0 real) and passes on xstub and B-r5-smmu-id; the wrapper or board topic gives every target a stub; the panel-series tag reassembled and its image rebuilt equal; every [kernels] test image passes the check

Rank
: 8


<a id="walleye-overlay-targets-allow-list-shrinks"></a>
### The overlay-target check requires a stub to be empty, and each of the 11 allowed real labels is shown harmless or moved to a stub

Status
: open

Note
: From builder report on #1584 and decision 2026-11-30-walleye-overlay-targets-real-labels-by-allow-list: the 11 allowed real labels' vendor patches are not known harmless yet; the empty-stub rule was not done.

Blocked by
: walleye-display-panel-series-boot

About
: walleye-bootimage

Opened
: 2026-11-30

Needs
: build

Proof
: tests/host/dtb-overlay-targets-stubbed.sh fails a stub node with properties or children; each allow-list entry carries what the vendor overlay writes into it and why that is harmless on mainline (source), or the label moves to a stub and leaves the list

Rank
: 24


<a id="walleye-install-from-android"></a>
### osfact 0.12.0 pinned and device.toml declares [install.from_android]: adb probe, reboot to bootloader, fastboot getvar product, a wait

Status
: done

Note
: Done 2026-11-30: bin/install-osfact.sh pins 0.12.0; device.toml declares [install.from_android] (probe adb get-state, reboot adb reboot bootloader, fastboot getvar product, wait 60) and its schema pin is lpoco-lab 0.55.16; osfact check ok; tests/host/osfact-install-from-android.sh fails on main's device.toml and passes on this one (research walleye-osfact-install-from-android-declared). On the phone: not known yet, the next keeper run that installs from Android reads it.

About
: walleye-bootimage

Opened
: 2026-11-30

Needs
: build

Proof
: bin/install-osfact.sh pins 0.12.0 (its CI stand-ins updated); device.toml's [install.from_android] has probe adb -s {serial} get-state, reboot adb -s {serial} reboot bootloader, fastboot -s {serial} getvar product and a wait, as osfact 0.12.0's schema and docs name them; osfact's own config check passes on it; a dry run shows the step before step 1

Rank
: 14


<a id="walleye-tas2557-v4-rebase"></a>
### Rebase topic/walleye-tas2557-v3 onto Boiano's v4 (b4 shazam of the same message-id, no -v, remakes the topic as v4)

Status
: open

Note
: From walleye-carried-series-by-message-id: v4 (tas2781-comlib, no imon/vmon-slot properties) is on lore; v3 is carried and tree-equal today. A topic remake moves its tip: re-run the lists that name it.

About
: walleye-tas2557-driver

Opened
: 2026-11-30

Needs
: build

Proof
: b4 shazam -H 20260717233402.414326-1-morf3089@gmail.com on v7.3 equals the new topic's tree; the tas2557 host builds check passes; tad q carried names v4; the proven list re-run

Rank
: 14


<a id="walleye-mdss-hdmi-children-lore-check"></a>
### Check lore for an existing fix of the msm8998 mdss HDMI children before carrying ours in topic/walleye-panel-s6e3fa5

Status
: open

Note
: Split from walleye-carried-series-by-message-id (#1494 note).

About
: walleye-display-s6e3fa5

Opened
: 2026-11-30

Needs
: research

Proof
: a research row naming the lore search (message-ids found or none), and the topic's binding commit carried by message-id when one exists

Rank
: 14


<a id="walleye-upstream-tries-image"></a>
### Baryshkov's msm8998 clock and interconnect series and Packett's q6afe fix carried by message-id on topics, and one test image that carries them

Status
: done

Note
: Done 2026-11-30 (walleye-builder): four series carried by message-id on topics (Dybcio's icc-rpm fixes is the one the interconnect series needs: it does not build on v7.3 without it), trees equal to the shazam, pushed to the fork; tag int/walleye/ufs-off-upstream-tries/v7.3/1 published; images upstream-tries d26c5f62 and upstream-tries-noclkignore 6fbeaca9 (rebuilt from recipes equal), UFS-off gate, overlay-targets, merges, collisions and clock_gcc pass; outcomes per series in research walleye-upstream-tries-image-built. Next: walleye-upstream-tries-phone-run (upstream-tries first, then -noclkignore; WALLEYE_BOOT_IMAGE names the image). The q6afe fix is not exercised by this image: item walleye-q6afe-fix-exercised.

About
: walleye-bootimage

Opened
: 2026-11-30

Needs
: build

Proof
: each series' lore message-id and version found (lore search recorded) and applied with b4 shazam on v7.3 onto its own topic, tree equal to the shazam; its upstream-item row names the thread (tad q carried lists all three); one test image built from a tag carrying them on walleye-board, passing the UFS-off gate and the overlay-target check; the phone run's outcomes written per series (what each proves)

Rank
: 7


<a id="walleye-upstream-tries-phone-run"></a>
### One keeper run of the upstream-tries images: interconnect and clock series each pass or fail by its written outcome (q6afe: not exercised)

Status
: done

Note
: proven by research walleye-upstream-tries-phone-run-both-images-boot (used by run 10): icc series pass, clock series pass, q6afe not exercised

About
: walleye-bootimage

Opened
: 2026-11-30

Needs
: phone

Proof
: the keeper run's report names per series pass or fail by the outcomes written in research walleye-upstream-tries-image-built (interconnect: image upstream-tries; clock: upstream-tries-noclkignore; q6afe: not exercised, said so), the by-hand reads (interconnect_summary, clk_summary) written into it, with dmesg and the health report kept under ~/lab-material/walleye

Rank
: 7


<a id="walleye-upstream-tested-by-drafts"></a>
### One Tested-by reply per passing thread prepared in ~/kernel-send for the author's one command; upstream-item state prepared, not sent

Status
: done

Note
: Three replies prepared in ~/kernel-send/replies (icc-msm8998-baryshkov, clk-msm8998-fixes-baryshkov, icc-rpm-fixes-dybcio), upstream-items draft: prepared, not sent. q6afe not exercised, so no reply. Headers from the lore threads (b4 mbox). The author sends with his own command.

Blocked by
: walleye-upstream-tries-phone-run

About
: walleye-bootimage

Opened
: 2026-11-30

Needs
: build

Proof
: for each series that passed on the phone: a reply file in ~/kernel-send threaded to its lore message-id (In-Reply-To), Tested-by: Vladimir Kanishchev <grenudi@gmail.com> # Pixel 2 (walleye) with what was run; its upstream-item row says prepared, not sent; no agent sends mail

Rank
: 7


<a id="walleye-q6afe-fix-exercised"></a>
### Packett's q6afe clk vote fix exercised on the phone: the audio topic and the ADSP in one image

Status
: open

Note
: From walleye-upstream-tries-image: the fix is in the kernel (q6afe.ko built) but the board file has no audio nodes and the ramdisk only the display modules, so the upstream-tries image cannot exercise it. Needs topic/walleye-audio-adsp-q6 in a list with the fix and a boot that loads q6afe with the ADSP up.

Waits
: the audio topic (topic/walleye-audio-adsp-q6) in a list with the fix

About
: walleye-bootimage

Opened
: 2026-11-30

Needs
: build

Proof
: an image whose kernel carries topic/q6afe-clk-vote-packett and the audio topic, whose run's dmesg shows q6afe's clock vote answered (no response-type mismatch), per the fix's own commit message

Rank
: 20


<a id="walleye-lab-tools-part-rename"></a>
### The next lpoco-attended/lpoco pin bump renames lab-tools #597's old words in walleye's procedures and health runs

Status
: done

Note
: Already met, read 2026-12-23 at main 0d148185: the pin is lpoco-attended-v0.47.45 (bump #2088 landed with its checks) and device.toml's schema is lpoco-lab-v0.62.8, both holding lab-tools #597 (6994580b is an ancestor of the tag). git grep outside data/, docs/ and research/ finds no --part, unknown_part, [part_builds], recipe parts = or 85-parts.sh; parts/nfc.toml names 85-components.sh. The part() left in procedures/steps (nfc_boot.rs, ramroot.rs, rootfs_boot.rs) and tests/host are the lab's own local closures and shell helpers, not lpoco-attended's part(); walleye calls neither part() nor stage() of that crate. The old words stay only in dated records (research walleye-part-builds-nix-bytes-differ, items walleye-part-builds-reboot-nfc-up and walleye-busybox-part, which say [part_builds] and are [static_builds] when built).

About
: walleye-bootimage

Opened
: 2026-11-30

Needs
: build

Proof
: in the bump's own change: --part -> --stage, part() -> stage(), unknown_part -> unknown_stage, [part_builds] -> [static_builds], recipe parts -> [boot.hooks] inputs, 85-parts.sh -> 85-components.sh; git grep finds none of the old words; the bump's checks pass and it lands

Rank
: 11


<a id="walleye-display-modules-want-per-image"></a>
### The SMMU-on display procedure takes its module count from the image, not one procedure value

Status
: done

Note
: Landed as modules_of_IMAGE in the procedure table (decision 2026-11-30-walleye-display-modules-per-image-flat-key); dry run passes for both images; keeper may rerun walleye-display-defconfig-image-run.

About
: walleye-display-s6e3fa5

Opened
: 2026-11-30

Needs
: build

Proof
: steps tests: a run of display-panel-series-defconfig scores 15 of 15; display-panel-series stays 12; dry run passes

Rank
: 5


<a id="walleye-display-defconfig-image-run"></a>
### Boot the display image from the tag with no part fragment: one keeper run

Status
: done

Note
: proven by run 2 (research walleye-display-defconfig-image-run-2-display-boot-clean, used by run 2): display-boot-clean, 15 of 15 modules, no SMMU fault, DSI-1 connected, drm up, panel driver bound

Blocked by
: walleye-display-modules-want-per-image

About
: walleye-display-s6e3fa5

Opened
: 2026-11-30

Needs
: phone

Proof
: procedures/display-smmu-on-on-the-pixel-2.rs passes on image display-panel-series-defconfig (15 modules ok, no SMMU fault, DSI-1 connected, drm up, panel bound) = display-boot-clean

Rank
: 10


<a id="walleye-gcc-sync-state-pending-consumers"></a>
### gcc-msm8998's sync_state waits on four consumers that never probe in walleye's images (bt_wcn3990, c16f000.serial, mmc, c179000.i2c); find each and let gcc's sync_state run

Status
: open

Note
: Seen on the glass in the author's photo of the defconfig display image (research walleye-display-defconfig-glass-witnessed), 16.6 s. Until sync_state runs, fw_devlink keeps gcc's unused clocks on: may relate to the 4 'status stuck at on' clocks of research walleye-upstream-tries-phone-run-both-images-boot (unread).

About
: walleye-bootimage

Opened
: 2026-11-30

Needs
: research

Proof
: a research row naming, per pending consumer, why it never probes in the display images (no driver built, disabled node, deferred) and the fix (enable, disable the node, or drop the clock reference); then a boot's dmesg shows no 'sync_state() pending' line for gcc-msm8998

Rank
: 30


<a id="walleye-osfact-0-16-1-readme"></a>
### osfact pinned to 0.17.0 (README skipped since 0.16.1, /etc/machine-id absent for OpenRC since 0.17.0); tests/host/osfact-pack-env.sh drops its copy-without-README step; the root rebuilt

Status
: done

Note
: Done 2026-11-30: pin 0.17.0, pack env without the copy, machine-id expected absent; the four osfact host tests pass on the lab (root.tar.gz 4add3a52, packs equal). The keeper reruns walleye-root-messagebus-user next.

About
: walleye-bootimage

Opened
: 2026-11-30

Needs
: build

Proof
: bin/install-osfact.sh pins 0.17.0 (CI stand-ins updated); osfact-pack-env.sh packs straight from the lab-tools checkout at tag osfact-v0.17.0 with parts/README.md in place; the four osfact host tests pass; the packed root has no /etc/machine-id, keeps the messagebus user, and packs twice equal

Rank
: 7


<a id="walleye-nfc-procedure-takes-an-image-key"></a>
### The NFC boot procedure takes its image by WALLEYE_BOOT_IMAGE, as the display procedure does

Status
: done

Note
: Done 2026-12-01: nfc-boot-on-the-pixel-2.rs reads WALLEYE_BOOT_IMAGE (boot_image::override_from_process_env), Settings::for_nfc_boot(image), NfcBoot::kernel(); the dry run walks [images.nfc-defconfig] and, unset, [images.nfc]; a typo'd name is refused before any step. Next: the keeper run walleye-nfc-defconfig-image-run.

About
: walleye-bootimage

Opened
: 2026-12-01

Needs
: build

Proof
: WALLEYE_BOOT_IMAGE=nfc-defconfig procedures/nfc-boot-on-the-pixel-2.rs --dry-run walks every step on [images.nfc-defconfig] (its sha256 from device.toml, not a SHA256SUMS line, for a recipe image); with the variable unset it walks [images.nfc]; the steps tests pass and fail a typo'd name

Rank
: 9


<a id="walleye-nfc-defconfig-image-run"></a>
### One keeper run: the nfc-defconfig image, nfc-present

Status
: done

Note
: run 2 2026-12-01 passed: nfc-present passes, nfc0 opens, NCI init acked (research walleye-nfc-defconfig-image-run-nfc0-opens)

Blocked by
: walleye-nfc-procedure-takes-an-image-key

About
: walleye-bootimage

Opened
: 2026-12-01

Needs
: phone

Proof
: WALLEYE_BOOT_IMAGE=nfc-defconfig procedures/nfc-boot-on-the-pixel-2.rs: the five modules load, nxp-nci probes on 0-0028, nfc-present passes; the run's folder (read.txt, dmesg.txt, verdict.txt) is the research row

Rank
: 1


<a id="walleye-root-nfc-part"></a>
### osfact pinned to 0.18.1 and walleye's root carries an nfc part (neard and nfctool from the shared distribution's repository)

Status
: done

Note
: Done 2026-12-01: osfact pinned 0.18.1; parts/nfc.toml (neard, service neard, health nfc-device; no kernel part: the board topic carries it). osfact check ok; the root packs twice equal (root.tar.gz 8ab351fd) and holds neard, nfctool and /etc/runlevels/default/neard; the four osfact host tests pass. Next: the keeper's walleye-nfc-by-neard.

About
: nfc

Opened
: 2026-12-01

Needs
: build

Proof
: bin/install-osfact.sh pins 0.18.1 (CI stand-ins updated); parts/nfc wants neard (and nfctool) and enables neard; osfact check passes on it; the root packs twice equal and holds neard, nfctool and the neard service link; the four osfact host tests pass

Rank
: 9


<a id="walleye-nfc-init-insmod-errno"></a>
### Walleye init prints insmod's errno; then rerun the nfc-defconfig image

Status
: done

Note
: Cause found and fixed on the host (research walleye-nfc-ramdisk-spec-folder-order); the rerun is walleye-nfc-defconfig-image-run (queued, phone).

About
: walleye-bootimage

Opened
: 2026-12-01

Needs
: build

Proof
: host test: the init's failure line carries the errno; one rerun of nfc-boot with WALLEYE_BOOT_IMAGE=nfc-defconfig names why insmod fails

Rank
: 5


<a id="walleye-nfc-neard-procedure"></a>
### A one-command procedure for the neard run: the osfact NFC image boots its root, neard starts, nfctool polls nfc0

Status
: done

Note
: Done 2026-12-01: device.toml's install check reads nfc0, neard and a bounded nfctool poll; tests/host/osfact-neard-run.sh passes (research walleye-nfc-neard-run-plan). The run: osfact install now with the plan osfact pack now writes (BUILT = the osfact display-and-NFC build). Which image the keeper packs is the keeper's: NOT KNOWN YET that its kernel has nfc0.

About
: nfc

Opened
: 2026-12-01

Needs
: build

Proof
: the procedure's rehearse passes on the host (image sha256 in device.toml, the root holds neard and nfctool, the steps named: boot from RAM, nfc-present, rc-service neard status, nfctool -d nfc0 -p, way back)

Rank
: 9


<a id="walleye-touch-image"></a>
### The touch image from tag ufs-off-touch/1: the QUP node renamed so the overlay cannot overwrite it, the RMI4 modules in the ramdisk

Status
: done

Note
: Done 2026-12-02: image touch-defconfig de62d24f from tag ufs-off-touch/1, no dt/ file and no part fragment, QUP renamed qup@c179000 with the touchscreen on it (tools/walleye-dtb-rename); equal to its recipe (ensure --seed, --rebuild); dtb-overlay-targets-stubbed (30 images), dtbo-overlay-merges, overlay-collisions, i2c-qup-after-merge pass (research walleye-touch-image-built). Next: walleye-touch-procedure-takes-an-image-key, then the keeper run walleye-touch-image-run (witness).

About
: walleye-bootimage

Opened
: 2026-12-01

Needs
: build

Proof
: an image from int/walleye/ufs-off-touch/v7.3/1 with no dt/ file and no part fragment: dtb-overlay-targets-stubbed, overlay-collisions and dtbo-overlay-merges pass, image ensure --rebuild equal, the touch node reads back from the dtb under the name qup@c179000; then the keeper's run reads touch events (witness)

Rank
: 9


<a id="walleye-touch-procedure-takes-an-image-key"></a>
### The touch events procedure takes its image by WALLEYE_BOOT_IMAGE, as the NFC one does

Status
: done

Note
: Done 2026-12-01: procedures/touch-events-on-z21.rs takes WALLEYE_BOOT_IMAGE as the NFC one does (boot_image::override_from_process_env, Settings::for_touch(image), [procedures.touch-events-on-z21] image = z21, the declared-image check that also ensures a recipe image). Proof: dry run with touch-defconfig walks 'boot touch-defconfig once', unset walks z21, a typo'd name is refused before any step; 613 unit tests pass. Left for the keeper run: the reader window is still cut to z21's 180 s self-restart (touch::window_for), which the roof's init (no petter) does not have; a longer window for touch-defconfig is the run's to decide.

About
: walleye-bootimage

Opened
: 2026-12-01

Needs
: build

Proof
: dry run of procedures/touch-events-on-z21.rs with WALLEYE_BOOT_IMAGE=touch-defconfig walks [images.touch-defconfig] and, unset, [images.z21]; a typo'd name is refused before any step

Rank
: 9


<a id="walleye-touch-image-run"></a>
### One keeper run: the touch-defconfig image reads touch events

Status
: dropped

Note
: Dropped 2026-12-01 on the author's word (decision 2026-12-01-walleye-touch-on-the-composed-base-guided-on-screen): touch is tested on the composed base with a guided test on the screen (walleye-touch-composed-guided-run), not on the touch topic's image alone. Run 19 (PR 1683, 1684, 1686): controller listed, reader open, zero events - CONFIG_RMI4_F12 missing (research walleye-touch-run-19-no-f12).

Blocked by
: walleye-touch-topic-enables-rmi4-f12

About
: walleye-bootimage

Opened
: 2026-12-01

Needs
: phone

Proof
: procedures/touch-events-on-z21.rs with WALLEYE_BOOT_IMAGE=touch-defconfig: the reader lists the touch controller, a person's swipe and taps make events, the way back ends in Android

Rank
: 8

Witness
: person


<a id="walleye-modem-image"></a>
### The modem image from tag ufs-off-modem-part/1: the modem drivers as modules in the ramdisk, no dt/ wrapper and no part fragment

Status
: done

Note
: Done 2026-12-01: image modem-defconfig 02508b7c from tag ufs-off-modem-part/1, no dt/ file and no part fragment; rmtfs_mem, qcom_q6v5_mss and ipa as modules in the ramdisk (/modules.list, loaded by the init before the gadget); build-modem-image.sh 25 checks ok, dtb-modem-mss and dtb-modem-ipa pass, dtb-overlay-targets-stubbed 64 of 64, modem-ramdisk with MODULES=1 seen failing on the old ramdisk first (research walleye-modem-image-built). No image ensure --rebuild: no recipe, the ramdisk holds the phone's modem storage. Retirement of build/walleye-modem.config and dt/msm8998-google-walleye-modem.dts waits on the run. Next: walleye-modem-procedure-takes-an-image-key, then the keeper run walleye-modem-image-run.

About
: walleye-bootimage

Opened
: 2026-12-01

Needs
: build

Proof
: an image from int/walleye/ufs-off-modem-part/v7.3/1 with no dt/ file and no part fragment: dtb-modem-mss.sh and dtb-modem-ipa.sh pass on its dtb, the ramdisk holds the modem modules, image ensure --rebuild equal; then the keeper's run passes the modem-up check (witness not needed)

Rank
: 9


<a id="walleye-modem-procedure-takes-an-image-key"></a>
### The modem boot procedure takes its image by WALLEYE_BOOT_IMAGE, as the NFC and touch ones do

Status
: done

Note
: Done 2026-12-01: modem-boot-on-the-pixel-2.rs and its rehearsal read WALLEYE_BOOT_IMAGE (boot_image::override_from_process_env, Settings::for_modem_boot(image), ModemBoot::kernel()); [kernels] test lists modem and modem-defconfig; the dry run walks 'boot modem-defconfig once', unset 'boot modem once', a typo'd name is refused before any step; 615 unit tests pass. Next: the keeper run walleye-modem-image-run with WALLEYE_BOOT_IMAGE=modem-defconfig.

About
: walleye-bootimage

Opened
: 2026-12-01

Needs
: build

Proof
: dry run of procedures/modem-boot-on-the-pixel-2.rs with WALLEYE_BOOT_IMAGE=modem-defconfig walks 'boot modem-defconfig once', unset walks modem, a typo'd name is refused before any step; the unit tests pass

Rank
: 9


<a id="walleye-modem-image-run"></a>
### Boot the modem-defconfig image once: the modules load, the modem starts, ipa binds

Status
: done

Note
: proven by run 22 (walleye-modem-defconfig-image-run-ipa-bound-modem-crashes-at-40s): modules load, ipa bound, remoteproc_mss running at 23 s, way back equal. The modem then crashes with DOG_HB at 40 s (known since run 7), no modem for MM. Open: delete build/walleye-modem.config, dt/msm8998-google-walleye-modem.dts, kernel_builds.walleye-ufs-off-modem and [images.modem] (builder); lpoco lab watch ntfy count not known yet.

Blocked by
: walleye-modem-procedure-takes-an-image-key

About
: walleye-bootimage

Opened
: 2026-12-01

Needs
: phone

Proof
: procedures/modem-boot-on-the-pixel-2.rs with the image modem-defconfig: the init loads rmtfs_mem, qcom_q6v5_mss and ipa (no 'insmod failed' line), modem-up runs, remoteproc_mss reaches running, ipa is bound, the way back is the shared one and the card and boot chain read equal (witness not needed)

Rank
: 9


<a id="walleye-touch-topic-enables-rmi4-f12"></a>
### topic/walleye-touch's defconfig commit enables CONFIG_RMI4_F12 (the 2D touch function), and the touch image is rebuilt

Status
: done

Note
: Done 2026-12-02: topic rewritten (c326b2bc93ce), tag ufs-off-touch/2, image touch-defconfig 4176b4eb equals its recipe; tests/host/kernel-touch-f12.sh passes (research walleye-touch-f12-image-built). Boot and touch events: not known yet, on the composed base (walleye-touch-composed-guided-run).

About
: walleye-bootimage

Opened
: 2026-12-01

Needs
: build

Proof
: a host test, failing first on de62d24f's tag: the touch image's kernel config has CONFIG_RMI4_F12=y (with RMI4_CORE/RMI4_I2C); the new image equals its recipe and the host checks pass; then walleye-touch-image-run with the author

Rank
: 7


<a id="walleye-touch-composed-image"></a>
### The touch image composed on the proven base: board + display + touch (with RMI4 F12) topics, booted into the osfact root that logs in with its services and shows the screen

Status
: done

Note
: Done 2026-12-02: tag int/walleye/ufs-off-display-touch/v7.3/1, image touch-composed ca7ad568 (two osfact packs equal), tests/host/touch-composed-image.sh passes (research walleye-touch-composed-image-built). Never booted: the guided test (walleye-touch-guided-test) comes first, then walleye-touch-composed-guided-run.

Blocked by
: walleye-touch-topic-enables-rmi4-f12

About
: walleye-bootimage

Opened
: 2026-12-01

Needs
: build

Proof
: a host test, failing first: the composed image's dtb holds the panel and the touchscreen on the renamed QUP, its config has the display and RMI4_CORE/I2C/F12, its root is the osfact root with getty on tty1; the image equals its recipe

Rank
: 7


<a id="walleye-touch-guided-test"></a>
### A Rust attended test that guides the author on the phone's screen: one ask at a time on tty1 (each corner, then a left-to-right swipe), waits for matching evdev events in the right area, shows pass/fail per step

Status
: done

Note
: Built 2026-12-01: procedures/touch-guided-on-the-pixel-2.rs (bin/attended run touch-guided-on-the-pixel-2; dry run passes, 16 steps). Pure logic and tests in procedures/steps/src/touch_guided.rs: the event layout and four corner taps are read from captured text (fixtures/touch-corners-run-20261119.txt, lines 928-1174 of the z21 touch run, research walleye-z21-touch-events-pass), a swipe from rewritten values of a captured line (no captured swipe yet: the first run's events.txt is the one to keep as a fixture). The asks go to tty1, each step bounded by step_timeout (device.toml [procedures.touch-guided-on-the-pixel-2]), pass/fail on the glass and in out/guided.txt. Next: walleye-touch-composed-guided-run, with WALLEYE_BOOT_IMAGE naming the composed image once declared.

About
: walleye-bootimage

Opened
: 2026-12-01

Needs
: build

Proof
: its host tests, failing first: on recorded or fake evdev streams a touch in the asked corner passes, one in another corner or none within the timeout fails, a left-to-right swipe passes and a right-to-left one fails; the tty text per step is checked; no Python

Rank
: 8


<a id="walleye-touch-composed-guided-run"></a>
### One attended run: the composed touch image, the guided test on the screen; the author touches what it asks

Status
: done

Note
: Done 2026-12-01 by run 21 (research walleye-touch-guided-run-21-proven): the author did the guided test during the run queued as the unattended rehearsal; five asks passed on his touches in the asked places; way back to Android. Not called back for the same test (the Top, 2026-12-01). Next: touch onto [lists.proven] (walleye-lists-proven-and-steps-rejudged); the touch part retires its old config lines and dt/ block (walleye-parts-into-topics).

Blocked by
: walleye-touch-guided-rehearsal-unattended,walleye-touch-guided-words-drawn-large

About
: walleye-bootimage

Opened
: 2026-12-01

Needs
: phone

Proof
: the guided test passes every step (four corners, the swipe) on the composed image, the way back ends in Android; on no events at all, the Android-derived irq, reset and rails comparison is queued before any re-run

Rank
: 8

Witness
: person


<a id="walleye-composed-base-root-login"></a>
### The osfact root is a named connection with a login (ssh, the test-image key), so lpoco lab suite, health and watch read the composed base

Status
: open

Note
: 2026-12-02 builder: [connections.root] declared in device.toml (ssh, login key, identity = the test-image key, user root, 172.16.43.1); bin/check-device-toml.sh passes against v0.59.25 (pinned) and v0.59.27; lpoco lab manifest check reads it. LEFT, a gap in lab-tools: only 'lpoco lab phone' takes --connection NAME (devlab/src/cli.rs CONNECTION, subcommands Phone); suite, health and watch read the default [connection] and say 'not applicable' while it is telnet, login none. So the proof's third part (suite latest no longer 'not applicable') waits on lab-tools letting suite, health and watch name a connection (a docs row for lab-tools, asked by the coordinator). Rejected: making [connection] itself ssh+key (the ramdisk images answer telnet there) and a device-side wrapper.

Waits
: walleye's lpoco pin at 0.59.29 (rhizoid's hourly bump): lpoco lab suite, health and watch take --connection root there (lab-tools #731)

About
: walleye-bootimage

Opened
: 2026-12-01

Needs
: build

Proof
: bin/check-device-toml.sh passes; lpoco lab manifest check reads [connections.root]; a dry run of lpoco lab suite latest on that connection no longer says 'not applicable' (the run itself is walleye-composed-base-watch-run)

Rank
: 9


<a id="walleye-composed-base-health-in-root"></a>
### The osfact root carries lpoco-health and walleye's own checks (a lab part: the package from our apk repository, tests/health, health.env from device.toml), so the root runs the suite after every boot

Status
: done

Note
: Done 2026-12-02: parts/lab/health.toml (walleye's two base checks and health.env, beside the commons part health/suite of osfact 0.26.4: lpoco-health, its lib, lpoco-health-openrc, the service in default); tests/host/osfact-health-in-root.sh, seen failing first (no part), passes: two packs equal (root.tar.gz 7b3ceda2), the checks byte-equal to tests/health/base, health.env read against device.toml. NOT KNOWN YET: that the suite runs on the phone (the keeper's rc-status and /var/lib/lpoco-health). Left: no image declares this root yet (a new boot.img/rootfs sha256 in device.toml is the next image row); the other 11 base checks and a lab-tools way to take a lab's check folder and health.env from device.toml instead of copies; osfact pin 0.18.1 -> 0.26.4 by its mover.

About
: walleye-bootimage

Opened
: 2026-12-01

Needs
: build

Proof
: tests/host/osfact-alpine-profile.sh (or a new host test) passes: the packed root holds /usr/bin/lpoco-health, its lib, walleye's base checks and an enabled after-boot service; the image equals its recipe

Rank
: 8


<a id="walleye-composed-base-watch-run"></a>
### One keeper run of the composed base under lpoco lab watch: every proven part's check and composed-base pass, the watch says nothing; the report gathered

Status
: open

Note
: docs decision 2026-12-01-bringup-on-the-composed-base (points 1-3). The composed base: osfact's image of [lists.proven] (tag int/walleye/proven/v7.3/N) with the root of the proven parts; the keeper boots it from RAM by osfact's one command, nothing flashed, lpoco lab watch running on the lab. A well boot prints nothing; then the keeper takes one part's check away (lpoco-health off TEST --reason) or boots a known-bad image to see the watch say one line and its ntfy message (lab-tools row health-watch-notifies-a-change), and back to well. Unattended (no witness).

Blocked by
: walleye-composed-base-root-login,walleye-composed-base-health-in-root,walleye-proven-list

About
: walleye-bootimage

Opened
: 2026-12-01

Needs
: phone

Proof
: tests/health/base/composed-base.sh and kernel-from-proven-list.sh pass on the phone with every proven part's check in the same report; lpoco lab watch printed nothing for that boot and one line for the changed one; the way back ends in Android

Rank
: 10


<a id="walleye-modem-on-composed-base"></a>
### The modem joins the composed base: [lists.proven] + topic/walleye-modem, the root with the modem part's services; modem-up passes with every proven part's check, then kernel propose takes it to proven N+1

Status
: open

Note
: docs decision 2026-12-01-bringup-on-the-composed-base (point 4: the modem's isolated run walleye-modem-image-run stays as its first light, needing no person; its proof as a part is on the base). The composition: the proven list plus the modem topic, osfact's image with parts/modem.toml (needs qcom/modem-userland). On a pass: lpoco bringup kernel propose --health with this run's csv tags proven N+1 (lab-tools kernel-proven-list-gate).

Blocked by
: walleye-modem-image-run,walleye-composed-base-watch-run,walleye-ufs-on-the-base-stage-go

About
: walleye-bootimage

Opened
: 2026-12-01

Needs
: phone

Proof
: on the composed base plus the modem: tests/health/base/modem-up.sh and composed-base.sh (modem the one unproven part) pass, every proven part's check passes in the same report, ModemManager runs, the way back ends in Android; then [lists.proven] names topic/walleye-modem known-good with this run

Rank
: 11


<a id="walleye-charger-fg-checks-on-the-base"></a>
### On-phone checks for the charger and the fuel gauge (charger-online, battery-capacity in tests/health/base), and the fuel gauge's topic proposed onto [lists.proven]

Status
: open

Note
: 2026-12-03 (builder): first half done - tests/health/base/charger-online.sh and battery-capacity.sh with host selftests in CI (charger-online-selftest.sh, battery-capacity-selftest.sh, roots from the ufs-root, fg1 and Android captures). Second half not done: the proven kernel builds no charger driver, topic/walleye-fuel-gauge-rfc has no board enable or defconfig line, and its upstream-item row is this lab's while the proven topics' are docs' (research walleye-charger-fg-not-on-the-base-yet). The checks are not in parts/lab/health.toml yet: each enters the root with its part. Before: docs decision 2026-12-01-bringup-on-the-composed-base point 6; the charger rides topic/walleye-board's dts (node, battery, TPS61099 boost pin); then lpoco bringup kernel propose topic/walleye-fuel-gauge-rfc onto [lists.proven] with the next composed run's health csv.

Blocked by
: walleye-charger-online-on-the-proven-root,walleye-fuel-gauge-board-enable

About
: walleye-bootimage

Opened
: 2026-12-01

Needs
: build

Proof
: tests/health/base/charger-online.sh and battery-capacity.sh, failing first against made-up roots in their host selftests (in CI); the fuel gauge topic assembles onto [lists.proven] and builds (dtbs_check, W=1)

Rank
: 10


<a id="walleye-ufs-on-the-base-stage-go"></a>
### The author's stage go for UFS on the rolling base: [lists.proven] + topic/ufs-match-android RAM-booted with UFS read-only and the suite passing, then our root written to the spare slot's system partition by the rw-write procedure, A/B retry falling back to Android

Status
: done

Note
: Step 1 on the glass, the author's witness 2026-12-03 (via the Top, turn recorded): 'nice, i see the output on the screen. scale is right everything looks nice' - beside the suite's report, which the keeper reads. Step 1 is ready (#1864, research walleye-proven-4-ufs-image-built): image proven-4 (tag int/walleye/proven/v7.3/4, boot.img bfc323a9, root c17baf78, lpoco-health 0.59.40; ufshcd_purge_refused in System.map, read by the coordinator). Before the run: cd tools/walleye-proven-image && cargo run --locked -q -- --image proven-4 --lab ../.. --strict. The run: osfact install now --plan research/walleye-bootimage/2026-12-03-proven-4/install-step-1.toml (read-only UFS lines; dry run passes). Not known yet: how long the suite's 1344 MiB read ramp takes; the plan waits 100 s for the report, the init restarts at 180 s; earlier UFS-on images went silent under sustained read - the outcomes of the go tell these apart. Step 1 also reads walleye-root-dnsmasq-serves-a-lease (host drops its lease first) and closes it. THE AUTHOR'S GO, 2026-12-03 (via the Top, turn recorded): 'on ufs if its done properly as we talked before, then yes, go'. Bounds: (a) UFS as topic/walleye-ufs composed onto the proven base, the one unproven part (walleye-ufs-composed-on-proven-image); (b) after proven/3 is proved on the phone; (c) step 1, the read-only RAM boot reading the UFS and its partitions, writing nothing; step 2 only after step 1 passes: the root onto the spare slot; (d) never bootloader, GPT, erase or purge - marking a slot successful writes GPT bits and needs his separate explicit yes; (e) every boot a one-off try that falls back by itself, under the lease; health and watch say well after; (f) unattended unless a step needs his eyes. Each step's result goes to the Top. Was waiting on walleye-composed-base-watch-run: watch is run with step 1 instead. docs decision 2026-12-01-bringup-on-the-composed-base point 6. One go for the stage (per stage, not per step); never the bootloader partitions, a GPT written by our code, erase or purge. Two runs under it: (1) the composed base plus UFS from RAM, read-only: ufs-sustained-read, composed-base and every proven check pass, the bootchain read-back equal; (2) procedures/rw-write-on-the-pixel-2.rs writes our root to system_{other} and boot to boot_{other}, set_active tries it, the bootloader's retry count falls back to Android by itself. Marking the slot successful writes GPT attribute bits: a separate yes from the author, asked when (2) has booted.
go until 2026-12-04T01:26:02+01:00, outcomes: STEP 1 ONLY (read-only RAM boot of proven-4 by research/walleye-bootimage/2026-12-03-proven-4/install-step-1.toml; step 2 is not under this go). If the root's suite report arrives with ufs-sustained-read, composed-base and every proven part's check passing and the bootchain read-back equal, then it proves UFS reads on the composed base and step 2 may be prepared; if the report arrives with ufs-sustained-read failing and the rest passing, it proves the read path fails on its own (its line names bytes and time) - read before any fix; if ssh answers but no report within the plan's wait, then the read ramp outlasts the wait or hangs (dmesg and the ufs lines tell which) - not a pass; if the phone goes silent and falls back at the init's 180 s, then the sustained-read silence of earlier UFS-on images reproduces on this kernel; if the boot never reaches the root, the image (not UFS) is what failed - compare with run 34. In every case: nothing written to the UFS, the way back ends in Android on slot b, idle-android passes. Also read: rc-status (lpoco-health 0.59.40 a oneshot) and walleye-root-dnsmasq-serves-a-lease (host drops its lease first).
go until 2026-12-03T23:46:37+01:00, outcomes: used by run 35 (walleye-proven-4-run-35-ufs-reads-on-the-composed-base): step 1 passed - outcome 1 (the report arrived, ufs-sustained-read, composed-base and every proven part's check pass, boot chain read back equal); step 2 is not under this go
go until 2026-12-14T03:27:08+01:00, outcomes: STEP 2 (run 2 of the stage go), one command: osfact install now --plan ~/Projects/walleye-build/proven-4-lease/pack/install-steps.toml (sha aa3fc813), after tools/walleye-proven-image --image proven-4-lease --strict passes 12 of 12; {other} is the slot Android is NOT on (b today: the keeper reads it before and names it). Writes only system_{other} (rootfs.img 8b06d486, Android's dd) and boot_{other} (boot.img 9cc8c10a, fastboot), activates and starts {other}; never bootloader partitions, a GPT written by our code, erase or purge; {other} is NEVER marked successful (the author's separate yes, asked only after this outcome 1).
if the writes read back equal, {other} starts, the ramdisk answers telnet, the lease is kept, the enter mounts system_{other} read-only under the tmpfs overlay and switch_root hands over, the root's sshd answers, the suite reports with ufs-sustained-read, composed-base and every proven part's check passing, and the way back (walleye-reboot to the bootloader, set_active back, reboot) ends in Android with idle-android passing, then it proves our root boots from the spare slot's UFS partition on the composed base under the lease - the stage's run 2 proof, and the author is asked about marking the slot successful;
if a write's read-back differs, then osfact stops before activate and it proves the write path (Android's dd or fastboot to {other}) is what failed, not the boot; the phone stays on Android, nothing activated;
if after the start the ramdisk's telnet never answers within its wait, then it proves the start from the slot written fails (the bootloader, boot_{other} or the gadget), not the root; the bootloader's retry count on the unmarked slot is to fall back to Android by itself - the keeper waits for adb before any hand step, and reads fastboot getvar slot-retry-count/slot-successful of {other} after;
if an enter line ends non-zero, then osfact stops naming the line, its status and busybox's words, nothing handed over, and it proves the partition root on the real UFS differs from QEMU's (#1941: the node, ext4, or the overlay options); the way back is the hand step (lab-tools osfact-way-back-from-the-image-shell, rank 4) unless the lease's lapse restarts it into the retry count's fall-back first - which happens is read, not assumed;
if every enter line passes but the root's sshd never answers within 60 s, then it proves switch_root or the root's init/sshd failed on the phone - osfact cannot tell which (lab-tools osfact-a-failing-switch-root-says-nothing, rank 2); the console and the lease's lapse are read; hand step as above;
if sshd answers and the suite's ufs-sustained-read fails as a timeout naming the MiB read (#1926's deadline) with the rest passing, then it proves the read path fails under sustained read from a root on the card, on its own - read before any fix;
if sshd answers but no report arrives within check_wait 300 s, then the suite outlasts or hangs (dmesg and the ufs lines tell which) - not a pass;
if the root passes but walleye-reboot does not bring the phone to fastboot within the wait, then it proves the reboot tool (reboot(2) RESTART2 bootloader) fails from this root; hand step.
In every case: the run ends in Android on the slot it started from, idle-android passes, and fastboot getvar of {other} shows it not marked successful. HAND STEP (the author at the bench, only if the keeper asks): hold power and volume-down until the bootloader screen shows, then fastboot set_active <Android's slot> and fastboot reboot. Sources: the author's stage go 2026-12-03 (this row), research step-2-plan-packed, step-2-enter-in-qemu, step-2-slot-start-answers; lab-tools #799, #803; decisions 2026-12-12-ufs-step-2-root-write-and-mount, -root-repacked-with-the-deadlined-check, 2026-12-12-a-start-is-a-declared-step-and-the-way-back-reaches-the-bootloader-first.
THE AUTHOR'S GO ON STEP 2, 2026-12-13 (via the Top, turn 2026-12-13-193500): 'Yes, after reboot' - step 2's phone run under this go, after the lab machine's reboot (up since 19:52 UTC); the two bench limits are accepted for this run: a failed enter's way back is the hand step (osfact-way-back-from-the-image-shell), and a failing switch_root shows only as the root's sshd silent (osfact-a-failing-switch-root-says-nothing). Run 37 was held before any write (#1944); the go's window runs until 2026-12-14T03:27.
go until 2026-12-13T20:10:11+01:00, outcomes: used by run 38 (step-2-run-38-root-boots): step 2 passed - outcome 1 (writes read back equal, a started, telnet, lease kept, enter, sshd, the suite's report with ufs-sustained-read, composed-base and the proven parts' checks passing, way back to Android b with no hand; slot a not marked successful). Not shown: a failed boot's fall-back by the retry count. The author is to be asked about marking the slot successful.
DONE 2026-12-14 (walleye coordinator): both runs of the stage proven. Run 1: run 35 (UFS reads on the composed base, read-only). Run 2: run 38 (#1948, research step-2-run-38-root-boots: our root boots from system_a read-only under the overlay, suite reports, way back with no hand) and run 39 (#1960, research slot-fallback-run-39: slot a's failed boot fell back to Android b by the retry count, 205 s, slot a unbootable and not successful). No slot marked successful (decision 2026-12-13-slot-a-stays-unmarked). Not known yet: why Android's boot reason reads watchdog; whether the now-unbootable slot a starts again after a later set_active.

Blocked by
: walleye-ufs-step-2-prepared

About
: walleye-bootimage

Opened
: 2026-12-01

Needs
: phone

Proof
: run 1: the suite's report on the phone has ufs-sustained-read, composed-base and every proven part pass; run 2: the phone boots our root from the spare slot, ssh answers, the suite passes, and a failed boot returns to Android on the other slot

Rank
: 8

Witness
: person

Go until
: 2026-12-13T20:10:11+01:00


<a id="walleye-composed-base-check-from-lpoco-health"></a>
### The composed-base check comes from lpoco-health (96-composed-base.sh): device.toml [health] gets composed_kernel_mark, and tests/health/base/composed-base.sh is dropped

Status
: dropped

Note
: Taken into walleye-proven-2-repack-awake-and-mark (coordinator 2026-12-02, after run 28).

About
: walleye-bootimage

Opened
: 2026-12-01

Needs
: build

Proof
: on lpoco-health >= 0.59.6 the suite's 96-composed-base.sh runs on walleye (no longer skips) and fails or passes as the local check did; tests/health/base/composed-base.sh is gone in the same change

Rank
: 10


<a id="walleye-touch-composed-boot-unattended"></a>
### Unattended keeper run of the guided touch test on touch-composed (ca7ad568), before the author is called: boot, screen, input axes, asks on the glass

Status
: done

Note
: proven by run 20 (research walleye-touch-composed-boot-unattended-run): boot, touch listed, F12 events with coordinates, asks shown on tty1 (author saw them); his touches were random so no guided step is judged; 180 s self-restart not measured. Next: walleye-touch-composed-guided-run with the author at the glass, on #1700's readable test.

About
: walleye-bootimage

Opened
: 2026-12-01

Needs
: phone

Proof
: WALLEYE_BOOT_IMAGE=touch-composed bin/attended run touch-guided-on-the-pixel-2 with nobody at the glass: the image boots from RAM and comes back to Android; input-devices shows the Synaptics S3708AR with EV_ABS (ABS_MT_POSITION_X/Y), dmesg has an rmi4_f12 line; the panel lights and tty1 shows the first ask; every ask then times out (no one touches) - expected; whether the phone restarts by itself within the window is read off its uptime

Rank
: 7


<a id="walleye-touch-guided-test-readable-his-pace"></a>
### The guided touch test readable from arm's length and at the author's pace: large tty1 font, few words, a target drawn, 'touch anywhere to start', each step waits for its touch, pass/fail shown before the next, an ntfy that says it is coming

Status
: done

Note
: Built 2026-12-01 (cargo test in procedures/steps: 645 pass; the dry run lists the call before the reader). Review fixes: the window is cut again after the wait for his ok; asks after a closed window are not drawn. Known limits: item walleye-guided-start-touch-strays. NOT KNOWN YET until a keeper run: that setfont takes effect on tty1, and the root carrying kbd and font-terminus (item walleye-touch-composed-root-with-console-font).

About
: walleye-bootimage

Opened
: 2026-12-01

Needs
: build

Proof
: host tests, failing first: the procedure sets a large console font on tty1 from the root (e.g. Terminus 32, setfont) before the first ask; each ask is at most a few words with its target drawn where to touch if the console allows; the first step is 'touch anywhere to start' and the clock starts only after it; each step waits for its own touch with a generous timeout and the screen shows PASS/FAIL for it before the next; the ntfy that calls him says the test is coming and roughly when, before it appears; the asks' text and order are checked on fake event streams

Rank
: 7


<a id="walleye-check-device-toml-new-image-complete"></a>
### bin/check-device-toml.sh refuses a declared image missing from [kernels] test or from its folder's SHA256SUMS

Status
: done

Note
: Done 2026-12-03 (decision 2026-12-03-walleye-a-declared-image-is-named-or-excused-and-its-sums-line-read-at-landing): tools/walleye-images-complete, its 17 tests failing first on the stub, CI job images-complete, make land-check; main's device.toml passes (on the lab with the images: all 72). The dry run was read: a landing is refused first, so it does not repeat the check. Left for the lane: wdt2-hard and wdt2-warm are named by no procedure - list or retire.

About
: walleye-bootimage

Opened
: 2026-12-01

Needs
: build

Proof
: its self-test, failing first: a device.toml with an [images.X] not in [kernels] test is refused; an image whose SHA256SUMS lacks its line (or whose line differs from device.toml's sha256) is refused; main's device.toml passes

Rank
: 8


<a id="walleye-touch-composed-root-with-console-font"></a>
### The touch-composed image's root repacked with kbd and font-terminus (lab/console-font), declared with its new sha256

Status
: done

Note
: Done 2026-12-01: osfact 0.18.1 (built from lab-tools tag osfact-v0.18.1 in $AGENT_BUILD) packed the root twice equal with core,modem,nfc,lab/usb-access,lab/console-font; same kernel parts, boot.img unchanged (ca7ad568), rootfs.img cb61c5a8, root.tar.gz 8300aa5f. tests/host/osfact-alpine-profile.sh passes; tests/host/touch-composed-image.sh now checks setfont and ter-v32n.psf.gz, failed first on the old pack, passes on the new. New pack in ~/Projects/walleye-build/touch-composed/pack (old kept as pack-before-font). Never booted: NOT KNOWN YET.

About
: walleye-bootimage

Opened
: 2026-12-01

Needs
: build

Proof
: tests/host/osfact-alpine-profile.sh passes (the root holds usr/sbin/setfont and ter-v32n.psf.gz) and tests/host/touch-composed-image.sh passes on the new pack, its sha256 in device.toml

Rank
: 8


<a id="walleye-guided-start-touch-strays"></a>
### The guided test's start touch: a tap made before the start screen, or a double tap, is taken as the start/ask 1 answer

Status
: open

Note
: From the programmer review of builder/touch-guided-readable: touches queued while the reader waits for EVENTS-READY and the font count as the start touch, and a second tap right after it can answer ask 1. The stand-in phone streams all events at once, so the fix needs a paced stand-in (or a short settle after the start touch).

About
: walleye-bootimage

Opened
: 2026-12-01

Needs
: build

Proof
: a host test: a tap queued before the start screen is shown does not start the test; a double tap at the start does not answer ask 1

Rank
: 12


<a id="walleye-touch-guided-rehearsal-unattended"></a>
### Unattended keeper run of the readable guided test on touch-composed with the font root: setfont takes, the start ask shows large, nobody touches, the way back

Status
: done

Note
: Done 2026-12-01 by run 21: boot, asks on the screen, the way back - and the author did the test (research walleye-touch-guided-run-21-proven; the keeper's run-21 words row beside it). The font clause is not met (setfont/16x32 never read; to his eye still too small) and is superseded by walleye-touch-guided-words-drawn-large, which draws the words on the framebuffer.

About
: walleye-bootimage

Opened
: 2026-12-01

Needs
: phone

Proof
: WALLEYE_BOOT_IMAGE=touch-composed bin/attended run touch-guided-on-the-pixel-2 with nobody at the glass and no ntfy to the author (the call is the attended run's): the root's setfont on tty1 exits 0 and the console's font reads 16x32 (setfont -v or /sys/class/graphics/fbcon); the start ask is on tty1; the start step times out as nobody touches - expected; the way back ends in Android

Rank
: 7


<a id="walleye-touch-guided-words-drawn-large"></a>
### The guided touch test draws its words on the framebuffer itself, large (8-10 mm tall glyphs, a few words per screen), as it draws its marks - not the tty font

Status
: done

Note
: Done 2026-12-02 (builder/touch-words-large, the paused builder's commit finished): the asks are drawn on the framebuffer by procedures/steps/src/touch_words.rs - 5x7 font scaled 20 (capitals 140 px = 8.1 mm), white on black, beside a corner block or a swipe line; host tests measure glyph height, bounds and no overlap with the mark on every screen. Sent as gzip+base64 lines of 800 chars, decoded by the root's busybox into /dev/fb0, each command's answer checked (GLASS-OK). The font setting is gone. Not yet seen on the phone: see walleye-touch-guided-words-on-the-glass.

About
: walleye-bootimage

Opened
: 2026-12-01

Needs
: build

Proof
: host tests, failing first: each ask's words are rendered into the framebuffer image by the Rust test with glyphs at least 8 mm tall on the 1080x1920 ~440 ppi panel (>= ~140 px), a few words per screen, beside its mark; the rendered frames are checked on the host (glyph height, words in bounds, no overlap with the mark); no tty font is needed for the asks

Rank
: 9


<a id="walleye-console-readable-read-today"></a>
### Read the console's row height on today's composed root: the panel's mm (modetest -c) and tty1's rows - and so whether run 21's setfont applied

Status
: done

Note
: Done 2026-12-03 by keeper run 32 (PR 1821, research walleye-proven-2-root-run-32-composed-base-passes): on the proven/2 root (console/readable with modetest, #1832) the suite's console-readable passes - panel 62x110 mm, 40 rows, 2.7 mm a row - a reading, not a skip. Run 21's setfont question is moot: the font now comes from console/readable at boot. Coordinator's closing.

Blocked by
: walleye-console-root-with-modetest

About
: walleye-bootimage

Opened
: 2026-12-01

Needs
: phone

Proof
: console-readable reports a reading (fail with 1.8 or 0.9 mm and 62x110 mm), not a skip


<a id="walleye-console-readable-composed"></a>
### Compose walleye's root with the commons part console/readable and retire parts/lab/console-font: the console readable from the panel's own size

Status
: dropped

Note
: DROPPED 2026-12-23 by walleye-builder under item walleye-lab-cleanup (the Top Coordinator's ruling of 2026-12-23 on that item; research walleye-lab-inventory, group stale-early-items-answered), not marked done. Answered: device.toml's [[composition]] names console/readable (run 29), parts/lab has no console-font and no procedure holds a font command; research walleye-proven-2-root-run-29-author-witness-console-font-large. NOT MEASURED under this item: the row's height on the glass; run 32's console-readable pass (2.7 mm, 40 rows) is walleye-console-readable-read-today's reading. | docs decision 2026-12-01-console-scale-from-the-panels-own-size-at-boot. walleye's panel reports 62x110 mm at 1080x1920 (443 dpi): phoc's rule gives scale 3, ter-v24n doubled, 24x48 cells, 40 rows of 45. The guided touch test then needs no setfont of its own (its font_command and [procedures.touch-guided-on-the-pixel-2] font retire with the lab part); its large asks stay walleye-touch-guided-words-drawn-large's.

Waits
: lab-tools console-scale-step and osfact-part-console-readable (docs backlog): the step and the commons part console/readable released

Blocked by
: walleye-console-readable-read-today

About
: walleye-bootimage

Opened
: 2026-12-01

Needs
: phone

Proof
: console-readable passes on walleye's composed root: a row of tty1 2.7 mm (40 rows on 110 mm)


<a id="walleye-console-root-with-modetest"></a>
### parts/lab/console-font takes libdrm-tests (modetest), and touch-composed's root is repacked, so the console read can read the panel's mm

Status
: done

Note
: From keeper run 22 (PRs 1722, 1723): walleye-console-readable-read-today could not run - its root lacks modetest, and osfact is not installed on the keeper's side; the read item named this repack as a step before it, which is a builder's. docs decision 2026-12-01-console-scale-from-the-panels-own-size-at-boot. | Delivered (orchestration 2026-12-01, lab-tools #695): lpoco-console-scale and lpoco-console-scale-openrc 0.59.13-r0 are in our signed index (alpine/v3.24/lab-tools/aarch64). The repack names osfact's commons part console/readable in place of parts/lab/console-font (retired in the same change), plus libdrm-tests (modetest); the console-readable health check is the proof on the phone. | Coordinator 2026-12-02: console/readable itself goes in with walleye-proven-2-repack-awake-and-mark (the one parts list); this row keeps libdrm-tests (modetest) for the console read. | DONE 2026-12-03 (builder): met on the proven/2 root, not touch-composed's - root.tar.gz a5b24525 holds usr/bin/modetest (commons console/readable: libdrm-tests), its checksums are in ~/Projects/walleye-build/proven-2/SHA256SUMS and two packs were equal (item walleye-proven-parts-name-their-runs); tests/host/proven-2-image.sh 5c now fails a proven root without it (the same line fails on touch-composed's root, which has none). Run 32 read 62x110 mm. touch-composed's root is not repacked: decision 2026-12-03-walleye-console-read-is-on-the-proven-root-touch-composed-not-repacked.

Blocked by
: walleye-proven-parts-name-their-runs

About
: walleye-bootimage

Opened
: 2026-12-01

Needs
: build

Proof
: tests/host/touch-composed-image.sh (or osfact-alpine-profile.sh), failing first on today's pack: the root holds modetest; the new rootfs/root.tar.gz checksums are written where the run reads them; two packs equal

Rank
: 9


<a id="walleye-modem-dog-hb-against-android"></a>
### The modem's DOG_HB at 40 s read against stock Android: what runs before the modem boots (pd-mapper/servreg, tftp, rmt_storage with fsg_oem), then the modem proven on the composed base with those services

Status
: done

Note
: Answered by research modem-dog-hb-needs-diag and decision 2026-12-20-walleye-modem-diag-router-first: by three msm8998 sources the fault is no DIAG server on the AP; the kernel pd-mapper did run, fsg_oem has no partition, UFS is not needed. Carried on by walleye-modem-diag-router-in-image (build) and walleye-modem-run-with-diag-router (phone).

About
: modem-calls

Opened
: 2026-12-01

Needs
: research

Proof
: a failing check first: the modem run's verdict fails while pd-mapper is not running or rmtfs rejects a partition the modem asks for; then a run on the composed base where pd-mapper starts before the remoteproc and rmtfs answers every partition Android's rmt_storage serves shows remoteproc running past 120 s with no DOG_HB

Rank
: 9


<a id="walleye-lists-proven-and-steps-rejudged"></a>
### kernel/topics.toml gets [lists.proven]; every done step is re-judged against the composed base with ikb step --topic and --proven-on proven/N

Status
: done

Note
: Done 2026-12-01 (walleye-builder): [lists.proven] = proven/1 holds the six topics of the composed touch tag (run 21), each with test_run and tested_commit. Steps: touch-input, panel-lit, kernel-reaches-init done on proven/1; battery-gauge-reads, pmic-bound, rootfs-boots, storage-readonly, gadget-enumerates, usb-network, shell-on-console, dmesg-clean, dtbo-accepted back to unknown (not known yet). ikb step refuses a done claim of a topic off the list and one with an image in --proven-on (seen). Left as not topic-bound: banner-on-console (banner2, a one-off mainline image).

Blocked by
: walleye-device-layer-to-docs-0-21-0

About
: walleye-bootimage

Opened
: 2026-12-01

Needs
: build

Proof
: ikb step refuses a done claim whose --topic is not in [lists.proven]; every walleye step claimed done names its topic and proven/N; a step not proven on the composed base goes back to not known yet, never to broken

Rank
: 7


<a id="walleye-ufs-topic-on-the-board"></a>
### The UFS part of parts-into-topics: the board's UFS node, its enable, reset-gpios, the always-on l26 move into topic/walleye-ufs on topic/walleye-board; the overlay and fragment retire

Status
: done

Note
: Done 2026-12-01: topic/walleye-ufs @154117b633db, tag int/walleye/ufs-on-board/v7.3/1 (local). Next: walleye-ufs-image.

About
: walleye-bootimage

Opened
: 2026-12-01

Needs
: build

Proof
: a list ufs-on-board assembles and its dtb builds (W=1); the dtb holds ufshc enabled with reset-gpios on 153, the gpio ranges and l26 always-on (tests/host/ufs-match-android.sh); the overlay and fragment are gone; dtbs_check not run (not known yet); no OPP table (the overlay had none)

Rank
: 7


<a id="walleye-ufs-image"></a>
### The UFS image from tag ufs-on-board/1: a boot image with the topic's dtb, no dt/ file and no part fragment, never to boot before the author's word

Status
: done

Note
: Done 2026-12-02: image ufs-on-board 7b401522 in ~/Projects/walleye-build/NOT-TO-BOOT-ufs-on-images-ufs-on-board, declared with its recipe; research walleye-ufs-image-built. NEVER TO BOOT before the author's word; no keeper run queued.

Blocked by
: walleye-ufs-topic-on-the-board

About
: walleye-bootimage

Opened
: 2026-12-01

Needs
: build

Proof
: an image from int/walleye/ufs-on-board/v7.3/1 in a NOT-TO-BOOT- folder, declared in device.toml with its sha256; tests/host/ufs-off-image.sh refuses it (UFS on), ufs-match-android.sh passes on its tree and dtb, image ensure --rebuild equal

Rank
: 8


<a id="walleye-device-layer-to-docs-0-21-0"></a>
### walleye's device layer follows docs 0.21.0: ideal-knowledge-base's bin/follow.sh --source (a docs clone at v0.21.0) . 0.21.0 moves devicebase.toml's pin and lays records/step.sql and tables.toml's device part

Status
: done

Note
: Moved by #1731 (build: docs 0.21.0, main d21a205f): devicebase.toml reads version = "0.21.0"; ikb help step lists --topic and --proven-on; landed with its checks. Read back from main 2026-12-02 by walleye-builder. Next: walleye-lists-proven-and-steps-rejudged.

About
: walleye-bootimage

Opened
: 2026-12-01

Needs
: build

Proof
: devicebase.toml reads version = "0.21.0"; ikb help step lists --topic and --proven-on; make check / land's checks pass; follow.sh ended 0 (or its 3 is read: a generic file walleye changed)

Rank
: 8


<a id="walleye-proven-1-image"></a>
### The proven/1 kernel built from [lists.proven] (tag int/walleye/proven/v7.3/1, LOCALVERSION -proven-1) and its osfact image (the composed root), declared with its recipe

Status
: done

Note
: Done 2026-12-02: tag int/walleye/proven/v7.3/1 (tree equal to ufs-off-display-touch/1), release 7.3.0-proven-1-00023-g20c66a9f6063 (the mark is before the commit: setlocalversion), [images.proven-1] boot.img 77976778 (kernel 879ea94f, dtb 5d1d1d01, ramdisk 2f037c1e, root equal to touch-composed's), packed twice equal; tests/host/proven-1-image.sh passes. NEVER BOOTED: the keeper's walleye-proven-list run is next; the tag is published when it passes. Research walleye-proven-1-image-built.

About
: walleye-bootimage

Opened
: 2026-12-01

Needs
: build

Proof
: a host test, failing first: the image's kernel release ends in -proven-1 and its config/dtb hold every proven/1 topic (board, watchdog, panel, mdss-reset, identity, touch with RMI4 F12); the image equals its recipe (two packs equal); kernel-from-proven-list.sh's host half passes on it

Rank
: 8


<a id="walleye-proven-1-root-with-health"></a>
### proven/1's image repacked with the root that carries the health suite (#1746), declared with its new rootfs/root.tar.gz sha256, on the osfact pin that has health/suite

Status
: done

Note
: Done 2026-12-02 (builder): proven/1 repacked with osfact 0.26.4 plus health/suite and lab/health, two packs equal; root.tar.gz 7b3ceda2, rootfs.img 7c3150d2, boot.img unchanged 77976778; bin/install-osfact.sh pins 0.26.4. tests/host/proven-1-image.sh (failing first: no /usr/bin/lpoco-health) and osfact-health-in-root.sh pass. Never booted: NOT KNOWN YET; next walleye-proven-list (keeper reads rc-status and /var/lib/lpoco-health).

About
: walleye-bootimage

Opened
: 2026-12-02

Needs
: build

Proof
: tests/host/proven-1-image.sh and osfact-health-in-root.sh pass on the new pack (two packs equal); [images.proven-1]'s root sha256s are the new ones; bin/install-osfact.sh pins the osfact that packs health/suite (0.26.4 per the #1746 builder; moved by its mover if one runs, else here with its check)

Rank
: 8


<a id="walleye-usb-access-drops-dnsmasq-user-root"></a>
### parts/lab/usb-access drops dnsmasq's user=root (and any [[link_list]] glue) now that package scripts run under qemu-user

Status
: done

Note
: proven by walleye-keeper run 34 (research walleye-proven-3-root-run-34-composed-base-passes) on proven/3's root (8c3e20bb): usb0 172.16.43.1, the host at 172.16.43.2 reached the root by ssh, ps shows dnsmasq as user dnsmasq (CapEff 0000000000003000), /var/lib/misc/dnsmasq.leases dnsmasq:dnsmasq, no user=root in etc/conf.d/dnsmasq. The host's lease was the ramdisk's, given before the switch; the root's dnsmasq wrote no lease in the run: that it serves a new lease is not known yet.

Blocked by
: walleye-kernel-takes-q6afe-clk-vote-fix

About
: walleye-bootimage

Opened
: 2026-12-02

Needs
: phone

Proof
: a root run of an image repacked with parts/lab/usb-access as on main: usb0 has 172.16.43.1, the host reaches the root by ssh over usb0 (its lease 172.16.43.2 answered), ps shows dnsmasq as user dnsmasq (grep Cap /proc/PID/status kept for the record) and /var/lib/misc/dnsmasq.leases is dnsmasq:dnsmasq; host part: tests/host/osfact-alpine-profile.sh passes (root.tar.gz 1ee03904)

Rank
: 9


<a id="walleye-touch-axes-health-check"></a>
### tests/health/base/touch-axes.sh: the touchscreen is bound with EV_ABS, ABS_MT_POSITION_X/Y and its rmi4 F12 line; and the proven-1 procedure reads the root's own lpoco-health report after ~150 s

Status
: done

Note
: Built: tests/health/base/touch-axes.sh (selftest of 12 cases from run 19's and run 21's input lists, mutants killed), in the root (parts/lab/health, proven-1 root repacked 1affda71), third check of the proven-1-health procedure. Phone capture next: walleye-proven-1-health-run-touch-axes.

About
: walleye-bootimage

Opened
: 2026-12-02

Needs
: build

Proof
: the check's selftest, failing first: run 19's saved input-devices.txt/dmesg.txt (EV=1, no F12) fails it, run 21's (EV=b, ABS bits, F12) passes it; the root carries it (lab/health part); procedures/proven-1-health-on-the-pixel-2 also reads /var/lib/lpoco-health's report after the after-boot service's 120 s settle (within the 180 s window) and rc-status

Rank
: 8


<a id="walleye-proven-1-health-run-touch-axes"></a>
### One keeper run of proven-1-health with the touch-axes check: its three lines are kept and the verdict is pass

Status
: done

Note
: proven by run 25: checks.txt pass x3, verdict pass, root.txt kept (no report: not known yet), way back equal; research walleye-proven-1-health-run-three-checks-pass

About
: walleye-bootimage

Opened
: 2026-12-02

Needs
: phone

Proof
: bin/attended run proven-1-health-on-the-pixel-2: checks.txt holds pass for kernel-from-proven-list, display-boot-clean and touch-axes; verdict.txt says pass; root.txt holds the root's report after ~150 s; way back equal

Rank
: 8


<a id="walleye-proven-1-tag-published"></a>
### Tag int/walleye/proven/v7.3/1 published, now that run 25 passed proven/1's checks in one boot

Status
: done

Note
: Published 2026-12-02 with lpoco bringup kernel publish; git ls-remote of linux-phone-oco/linux lists int/walleye/proven/v7.3/1 (tag 84a58001, commit 20c66a9f = the release 7.3.0-proven-1-00023-g20c66a9f6063); [lists.proven] entries carry run 21 and run 25 (walleye-proven-1-health-run-three-checks-pass).

About
: walleye-bootimage

Opened
: 2026-12-02

Needs
: build

Proof
: git ls-remote of linux-phone-oco/linux lists int/walleye/proven/v7.3/1 at the commit [lists.proven] proven/1 names; kernel/topics.toml's proven/1 entries carry run 25 beside run 21

Rank
: 8


<a id="walleye-root-health-suite-reports-on-the-phone"></a>
### The root's own health suite reports on the phone: run 25's shell found no rc-status, no /var/lib/lpoco-health and no lpoco-health-boot.log at 150 s - read whether the procedure's shell is the ramdisk's (before switch_root) or the root's, and whether the root's OpenRC started the after-boot service

Status
: done

Note
: proven by keeper run 26 (research walleye-proven-1-root-suite-reports-unhealthy-14-of-41): root.txt holds rc-status with lpoco-health and the suite's report (latest.jsonl, 41 rows)

About
: walleye-bootimage

Opened
: 2026-12-02

Needs
: phone

Proof
: a host check of proven-1's packed root (OpenRC present, /etc/runlevels/default/lpoco-health linked) and of the procedure's shell (which root it reads); then a keeper run where root.txt holds rc-status with lpoco-health and the suite's report

Rank
: 8


<a id="walleye-debian-root-deb-parts"></a>
### walleye packed with osfact's distributions/debian: its device layer and kernel as .deb parts, so osfact 0.28.0 builds walleye's Debian aarch64 root the same bytes twice

Status
: open

Note
: Orchestration 2026-12-02 (lab-tools #707, osfact 0.28.0): osfact builds a foreign-arch Debian root reproducibly on CI; walleye's declaration waits on walleye's side: device layer and kernel as .deb parts. Research lead 2026-12-02 (docs decision 2026-12-02-walleye-debian-beside-alpine-first-on-a-measure): re-ranked to run now in the build lane beside the bring-up, not after the UFS stage and the modem; its old blocker walleye-install-rootfs-debian-min was dropped on 2026-11-20 (a stale block), now blocked by walleye-usb-access-base-neutral. The .deb parts are made locally (lpoco layer pack for the kernel and device layer; lab-tools item lpoco-health-and-ours-as-deb for lpoco-health, console-scale and neard), given to osfact through --built: no apt repository is needed for the lab image. Raised 2026-12-23 (the author, docs turn on debian-as-walleye-base: 'another point to advance in debian direction', said on Alpine dropping step 2's pins; decision 2026-12-02-walleye-debian-beside-alpine-first-on-a-measure stands, the measure comes forward). Read on osfact 0.46.0 by the walleye coordinator: the item still holds as written, with three things named. (1) The lab host has no mmdebstrap (nor debootstrap), so a Debian pack cannot run here as the host is: installing it is root, the author's, unless osfact's redesign (b-of-it--builder--osfact--interworkable-tools) packs Debian in its own container; asked of the Top. (2) A Debian root's pinned .debs meet the same drop as Alpine's: the redesign's kept-packages answer (docs item osfact-keeps-a-root-s-pinned-apks) is for both. (3) Shared parts (modem userland, USB access, health) are agreed with surya's coordinator before either makes them, so none is made twice (surya-moves-to-debian). Order: the modem stays first on the phone; this build runs beside it once the host is free of surya's kernel build. Shared parts agreed 2026-12-23 with surya's coordinator (lc-s-o--lane-coordinator--surya--owner), accepted by the Top: USB access is walleye's (walleye-usb-access-base-neutral) and surya takes it as is; health .debs are lab-tools' (lab-tools' CI job osfact-deb-arm64 packs lpoco-health and lpoco-ffs-acm for arm64 and installs them in trixie under qemu; publishing is left); the Debian modem userland is surya's, from Debian's own packages (qrtr-tools, rmtfs, tqftpserv 1.3-1 from testing; surya-lab #507, research surya-debian-pieces-fit). Walleye keeps its own on top: the rmtfs fsg_oem patch (on rmtfs v1.3, the version both phones have run; trixie's 1.1-4 has run on neither) and diag-router (not in Debian under that name). Split 2026-12-23 (the Top): the .deb parts that do not depend on USB access go ahead now - the kernel (linux-google-walleye) and the device layer (google-walleye-config) packed by lpoco layer pack, each installed and listed in a clean arm64 trixie where the host can (lab-tools' CI has osfact-deb-arm64 under qemu-user; the lab host has no qemu-aarch64 or mmdebstrap). What waits: the root's pack and its first boot - usb0's reader on Debian goes to b-of-it-2--builder--osfact--interworkable-tools after its landing 1b (the Top's pick: a systemd-networkd file beside interfaces, so no package enters the proven Alpine root), and walleye-usb-access-base-neutral then follows it. Built 2026-12-23 (walleye's builder, research deb-parts-packed): lpoco layer pack 0.62.9 writes linux-google-walleye_0.1.0_arm64.deb (19cbeea3: proven-4's kernel as vmlinuz and its dtb 1755e49b) and google-walleye-boot_0.1.0_all.deb (644031e1), two packs equal, kept with SHA256SUMS in ~/Projects/walleye-build/deb-parts; both install and list in a clean trixie container on amd64 with arm64 foreign. Not known yet: the install in an arm64 trixie (no emulator on the host). No google-walleye-config is written ([layer] declares no file): the device layer's .deb is google-walleye-boot. Left: the root's pack and first boot, after usb0's reader on Debian. Since #2102 (osfact 0.54.0): usb0 is a [[network]] fact and Debian packs through osfact's own pinned Debian, so the root's pack now stops only at 'no source gives lpoco-console-scale, lpoco-health, neard'. Also (surya's coordinator 2026-12-23): a small Debian root has no udev (docs osfact-debian-root-has-udev), so nothing would load by itself; surya names udev in its core part until osfact has it - walleye takes the same until then. Sources (orchestration 2026-12-23): lpoco-health's next release carries the arm64 .debs of lpoco-health and lpoco-console-scale with their sha256 (after lab-tools' init-hands-over-to-a-root); neard is not attached by lab-tools (upstream's, GPL-2.0-only; shipping it needs its source beside it and a decision to distribute) - walleye's Debian profile takes neard from Debian's own archive instead. Correction (orchestration 2026-12-23): trixie ships no neard; forky (testing) and sid do, 0.20-3 for arm64 - walleye's Debian profile takes neard from forky, as surya takes its four testing packages (decision 2026-12-23-surya-four-packages-from-testing). lpoco-health-v0.64.2 carries lpoco-health_0.64.2_arm64.deb sha256 648a0d92aab185efa543136ab624b3410a2af5cd08751aeed16d7029802ee5cf and lpoco-console-scale_0.64.2_arm64.deb sha256 c28cc3b5aa74da6b7ccf98269bd57bff84472e3796858d85556c1d54ca30f333.

Waits
: lab-tools: our own packages as an apt source osfact reads (docs osfact-deb-publish-kept-and-repository) and the device .debs whole (docs lpoco-layer-pack-device-debs-whole); usb0's reader is in since #2102

About
: walleye-bootimage

Opened
: 2026-12-02

Needs
: build

Proof
: tests/host/osfact-debian-profile.sh passes on the lab host with OSFACT, LAB_TOOLS, BUILT (walleye's kernel, ramdisk, dtb and the .deb parts: linux-google-walleye, google-walleye-config, lpoco-health, lpoco-console-scale, neard) and OUT; the first boot then shows sshd-keygen making the host keys

Rank
: 10


<a id="walleye-proven-1-root-names-the-wrong-kernel-topic"></a>
### proven/1's root composes kernel topic/pmic-wdt-wake-in-suspend, not the proven list's: composed-base fails

Status
: done

Note
: Done 2026-12-03 by keeper run 32 on proven/2, which supersedes proven/1 as walleye's one kernel: [layer.kernel] tag names the proven tag (tests/host/layer-kernel-tag-is-proven.sh), and the root's composed-base passes naming 'kernel int/walleye/proven/v7.3/2' (research walleye-proven-2-root-run-32-composed-base-passes). No proven/1 run is needed: the item's question - the root naming the proven list's kernel, not a topic - is answered on the newer tag. Coordinator's closing.

Blocked by
: walleye-proven-2-release-mark-and-wakelocks

About
: walleye-bootimage

Opened
: 2026-12-02

Needs
: phone

Proof
: tests/host/layer-kernel-tag-is-proven.sh passes (in CI); then one keeper run of the proven/1 pack (osfact pack, install): the root's own suite has composed-base pass


<a id="walleye-root-carries-lpoco-awake"></a>
### The composed root carries lpoco-awake (its package and OpenRC service), so awake-wakelock-held and awake-service-active can pass

Status
: done

Note
: Done 2026-12-03 by keeper run 32 (PR 1821, research walleye-proven-2-root-run-32-composed-base-passes): the proven/2 root carries health/awake; awake-wakelock-held and awake-service-active pass on the phone (CONFIG_PM_WAKELOCKS by topic/walleye-pm-wakelocks, known-good in #1825). Run 27 had awake-service-active only.

Blocked by
: walleye-proven-2-release-mark-and-wakelocks

About
: walleye-bootimage

Opened
: 2026-12-02

Needs
: phone

Proof
: tests/host/osfact-health-in-root.sh (or a new host test), failing first on today's pack: the root holds lpoco-awake and its service linked into the default runlevel; then the next root-health run's report has both awake checks pass

Rank
: 8


<a id="walleye-proven-1-root-repacked-with-proven-tag"></a>
### proven/1's pack rebuilt with #1766's [layer.kernel] tag, so the root's composition names int/walleye/proven/v7.3/1

Status
: done

Note
: Repacked 2026-12-02 (builder): osfact 0.26.4 pack of ~/Projects/walleye-build/proven-1 parts, twice equal; the root's composition file names int/walleye/proven/v7.3/1; rootfs.img 30353b1b, root.tar.gz 10a6b582, boot.img 77976778 unchanged. layer-kernel-tag-is-proven.sh, osfact-health-in-root.sh and proven-1-image.sh pass. lpoco-awake is not in it (waits on lab-tools, research walleye-root-awake-has-no-openrc-form).

About
: walleye-bootimage

Opened
: 2026-12-02

Needs
: build

Proof
: tests/host/layer-kernel-tag-is-proven.sh and osfact-health-in-root.sh pass on the new pack, two packs equal; the packed root's composition file names int/walleye/proven/v7.3/1; [images.proven-1]'s root sha256s updated

Rank
: 8


<a id="walleye-usb-access-base-neutral"></a>
### parts/lab/usb-access says the lab's way in once for any base: usb0's address read by both inits (ifupdown named as a package, or a networkd file beside interfaces) and dnsmasq run as root without OpenRC's etc/conf.d

Status
: done

Note
: osfact 0.37.0 (lab-tools #757): a systemd root's composed units are switched on at build (systemctl --root preset on ours only, machine-id empty) - a host building walleye's Debian root needs systemctl. osfact 0.36.0 (lab-tools #755): osfact check --distro FILE --index FILES refuses a package none of the given (unpacked, never fetched) indexes holds - walleye's Debian check can take trixie's indexes and ours. Lab-tools #753 (osfact 0.35.0, relayed by the Top 2026-12-03): osfact check with distributions/debian now refuses lab/usb-access - etc/conf.d/dnsmasq is read only by OpenRC; the part needs an init-neutral form before any Debian check or pack uses it (the Debian research's failing test, now caught by osfact itself). 2026-12-03 (builder, item walleye-usb-access-drops-dnsmasq-user-root): the part no longer writes etc/conf.d/dnsmasq and dnsmasq runs as its own user on any base, so osfact-debian-profile.sh passes step (1). Left: usb0's address on a Debian root (ifupdown named as a package, or a networkd file beside interfaces); the Debian pack itself is not known yet on the lab host, which has no mmdebstrap. 2026-12-23 (builder, research usb0-reader-on-debian): osfact 0.48.0 composes this part on Debian with etc/network/interfaces and nothing that reads it (no ifupdown, no networking unit); on Alpine the reader is the distribution's own (networking in [services], ifupdown-ng with alpine-base). The part alone cannot name the reader without adding a package to the proven Alpine root, so the part is not changed. Waits on lab-tools: the reader on the distribution's side (Debian's distribution carries ifupdown and its networking unit on, or Alpine maps ifupdown to ifupdown-ng) and osfact-file-names-its-reader (docs base). Next, once that is released and pinned here: reads_by on the part's interfaces file if osfact asks for it, and osfact-debian-profile.sh step (5) asks osfact; the Debian pack still needs a host with mmdebstrap. The way (the Top's choice, built by b-of-it-2): a part states the address as a fact - [[network]] interface = "usb0", address = "172.16.43.1/24" - and places no file for it; the distribution names the program that sets it (ifupdown on Alpine, networkd on Debian) and osfact writes that program's file. Checked by b-of-it-2: walleye's device.toml and parts with lab/usb-access as it is compose on Alpine to the same bytes as before, and the interfaces file written from [[network]] equals the one the part places. At the bump: lab/usb-access as it is is refused on Debian, naming etc/network/interfaces; the change is one [[network]] table in place of that [[file]]. Done 2026-12-23 in #2102: parts/lab/usb-access.toml states usb0 as [[network]] (172.16.43.1/24) on osfact 0.54.0, places no interfaces file; Alpine composes the same root bytes (8b06d486 equal), and the Debian test holds the root to the network file osfact compose names.

Waits
: the osfact release with [[network]] (b-of-it-2--builder--osfact--interworkable-tools, built and sent to land 2026-12-23) and walleye's bump to it, on the Top's word

About
: walleye-bootimage

Opened
: 2026-12-02

Needs
: build

Proof
: tests/host/osfact-debian-profile.sh passes its step (1) (no part writes etc/conf.d, etc/init.d or etc/runlevels) and tests/host/osfact-alpine-profile.sh still passes

Rank
: 10


<a id="walleye-debian-root-boots-and-reports"></a>
### The Debian root osfact packs for walleye boots on the phone and its health suite reports, beside the Alpine root's report on the same parts

Status
: open

Note
: Docs decision 2026-12-02-walleye-debian-beside-alpine-first-on-a-measure: this run is the measure that makes Debian walleye's first base (failing no more than Alpine, root fits system_a, boot time read). One keeper run with osfact install now, the same way back as the Alpine root's; nothing flashed beyond what that path already writes.

Blocked by
: walleye-debian-root-deb-parts

About
: walleye-bootimage

Opened
: 2026-12-02

Needs
: phone

Proof
: the root's own lpoco-health report from the Debian root: failing checks no more than the Alpine root's on the same composition (14 of 41 on 2026-12-02), sshd-keygen made the host keys, systemctl --failed empty; boot-to-login time read for both roots

Rank
: 12


<a id="walleye-proven-2-release-mark-and-wakelocks"></a>
### proven/2: the kernel release ends exactly in -proven-2 (no scm suffix) and CONFIG_PM_WAKELOCKS is on, by a defconfig topic commit; image built, kernel propose with health

Status
: done

Note
: Done 2026-12-03: run 28 read the exact release and the wake_lock file; run 32 (PR 1821, research walleye-proven-2-root-run-32-composed-base-passes) passed composed-base and awake-wakelock-held on proven-2; topic/walleye-pm-wakelocks is known-good in [lists.proven] with that run and tested_commit 4785a68ed620 (decision 2026-12-03-walleye-a-tag-booted-before-its-record-is-written-known-good-by-hand).

Blocked by
: walleye-proven-parts-name-their-runs

About
: walleye-bootimage

Opened
: 2026-12-02

Needs
: build

Proof
: keeper's root run on image proven-2 (WALLEYE_BOOT_IMAGE=proven-2): composed-base and awake-wakelock-held pass; then topic/walleye-pm-wakelocks becomes known-good with that run

Rank
: 8


<a id="walleye-proven-2-repack-awake-and-mark"></a>
### proven/2 repacked with health/awake, and device.toml [health] composed_kernel_mark = "-proven-" (lpoco-health's 96-composed-base.sh, walleye's own copy dropped); one parts list for every proven image

Status
: done

Note
: Done 2026-12-02: proven/2's root repacked (rootfs.img 12cb9b40, root.tar.gz 3cf1265f, boot.img unchanged) from the one proven list (decision 2026-12-02-walleye-one-proven-parts-list-in-the-pack-env): console/readable in place of lab/console-font, health/awake in; [health] composed_kernel_mark = -proven- (lpoco-lab-v0.59.25 schema); walleye's composed-base.sh and its selftest dropped. Proof: tests/host/proven-parts-one-list.sh failed first on the run-28 pack, now passes; osfact-health-in-root, alpine-profile, root-health-read, switch-root-plan, proven-2-image pass. Open for lab-tools: osfact cannot name an image's parts (the list stays in a shell file). Next: the keeper's root run (walleye-proven-2-release-mark-and-wakelocks).

About
: walleye-bootimage

Opened
: 2026-12-02

Needs
: build

Proof
: host tests, failing first on the run-28 pack: the proven-2 root holds lpoco-awake linked into the default runlevel; the root's health.env has COMPOSED_KERNEL_MARK=-proven-; tests/health/base/composed-base.sh is gone (lpoco-health's check runs); proven-N images take their parts from one list (a test refuses a proven image whose parts differ from it); then the keeper's root run shows composed-base, awake-wakelock-held and awake-service-active pass

Rank
: 8


<a id="walleye-proven-parts-name-their-runs"></a>
### The proven root's parts name the run that proved each (core, lab/usb-access, health/suite, lab/health: run 26; health/awake, console/readable: run 29), and the parts not yet proven on the base (nfc, modem, qcom/modem-userland) leave the proven pack until each comes in one at a time

Status
: done

Note
: proven by run 32 (research walleye-proven-2-root-run-32-composed-base-passes): on the phone the proven/2 repack (root.tar.gz a5b24525) has composed-base, awake-wakelock-held, awake-service-active and console-readable pass; host part landed by the builder 2026-12-03

About
: walleye-bootimage

Opened
: 2026-12-02

Needs
: phone

Proof
: host: tests/host/proven-parts-one-list.sh passes on proven/2's repack (root.tar.gz a5b24525); phone: the keeper's root run of proven/2 shows composed-base, awake-wakelock-held, awake-service-active and console-readable pass

Rank
: 8


<a id="walleye-osfact-version-one-place"></a>
### osfact's version is written in one place (bin/install-osfact.sh): the host tests and the research README read it, so rhizoid's bump moves the pin

Status
: done

Note
: Done 2026-12-02 (builder): git grep finds the tag name osfact-v0.26.4 only in docs records (history); tests and the research README say 'the tag bin/install-osfact.sh pins'. proven-1-image.sh and proven-2-image.sh asserted the pin was exactly 0.26.4 - they now require 0.26.4 or later (sort -V), the true need (health/suite arrived there), so rhizoid's bump no longer fails them. Host run of the two tests needs OSFACT and built parts: not run here, NOT KNOWN YET on a pack; syntax and the version comparison were checked (0.26.4, 0.31.0 pass; 0.9.0 refused).

About
: walleye-bootimage

Opened
: 2026-12-02

Needs
: build

Proof
: git grep finds osfact's tag name only in bin/install-osfact.sh (tests/host/osfact-health-in-root.sh, osfact-root-health-read.sh read it from there; research/osfact/2026-12-02-root-health-plan/README.md names no version, or says where to read it); the host tests pass; rhizoid's next osfact bump lands

Rank
: 8


<a id="walleye-touch-guided-words-on-the-glass"></a>
### The drawn guided-touch screens are seen on the phone: the picture arrives, stays, and the author reads it

Status
: done

Note
: Closed by run 33 (research walleye-touch-guided-run-33-picture-owns-the-glass): the picture after a kernel line to /dev/kmsg is measured - 12 of 12 screens read back equal with fbcon unbound (bind = 0), so the first-screen strip of run 31 has no console left to draw it; the author read the words in run 31 and said 'done, all 5 passed' in run 33; guided.txt passes all 5. Still open from the programmer review, not this item's proof: (3) proven-2-image.sh and touch-composed-image.sh still demand setfont and ter-v32n; (4) run 21's and run 31's events.txt as test fixtures with a no-touch control (run 33's events.txt is a third).

Blocked by
: walleye-touch-guided-picture-owns-the-glass

About
: walleye-bootimage

Opened
: 2026-12-02

Needs
: phone

Proof
: a guided touch run (touch-guided-on-the-pixel-2) on the proven image: GLASS-OK for every screen, the author reads the words, the picture is still there after a kernel line is written to /dev/kmsg; guided.txt passes all 5

Rank
: 9

Witness
: person

Go until
: 2026-12-02T18:53:49+01:00


<a id="walleye-images-declare-self-reboot-hold"></a>
### Images with a self_reboot_window declare self_reboot_hold, so lpoco-attended 0.47.27 sends the hold before an ask inside the window

Status
: done

Note
: Done 2026-12-03 (builder): wdt1-a, wdt1-b, pon-read declare window and hold (init-wdt1 honours /tmp/hold); pmic.rs's hand-sent hold removed; the composed and modem images' inits have no hold, so they declare none and the guided touch test calls the author before the phone leaves Android (decision 2026-12-03-walleye-a-hold-is-declared-only-where-the-init-has-it). Proof: reboot_hold tests (failing first: wdt1-a had no window), bin/attended check failing first at the PMIC ask 10 with the window alone and at touch-guided ask 11 with WALLEYE_BOOT_IMAGE=touch-composed, passing after for the default image and touch-composed, proven-1, proven-2. The pin was already 0.47.27 (#1819). Follow-up: walleye-touch-events-ask-outside-the-window.

About
: walleye-bootimage

Opened
: 2026-12-03

Needs
: build

Proof
: with the lpoco-attended 0.47.27 pin, lpoco attended check passes touch-guided-on-the-pixel-2 and the PMIC procedure (failing first on the old declarations); each declared hold is honoured by that image's init (a host test reads the init: the petter keeps going while /tmp/hold exists); pmic.rs's hand-sent hold removed

Rank
: 8


<a id="walleye-touch-guided-picture-owns-the-glass"></a>
### The guided touch procedure proves the picture owns the glass: fbcon unbound after the clear, the frame read back after a /dev/kmsg line

Status
: done

Note
: Proven by run 33 (research walleye-touch-guided-run-33-picture-owns-the-glass): glass.txt says after: frame buffer device bind = 0, the kernel log is printed on the terminals: yes, and all 12 screens' read-back equal the frame sent; guided.txt passes all 5 on the author's touches; his word: done, all 5 passed. Go used by run 33.

About
: walleye-bootimage

Opened
: 2026-12-03

Needs
: phone

Proof
: a keeper run of procedures/touch-guided-on-the-pixel-2.rs: its glass.txt shows the framebuffer console bind = 0 after the unbind, the kernel log printed on the terminals, and every screen's read-back equal to the frame sent

Rank
: 9

Witness
: person

Go until
: 2026-12-03T13:12:37+01:00


<a id="walleye-host-tests-read-osfact-compose"></a>
### walleye's host tests that grep parts' TOML read osfact compose's resolved composition instead

Status
: open

Note
: From orchestration 2026-12-03 (lab-tools #743): osfact 0.32.0 adds osfact compose --device F --distro F [--commons D] [--with PARTS] --format json (packages, services, files, ramdisk, kernel asks, health ids). About 15 tests in tests/host grep parts' TOML, and also tests/host/proven-2-image.sh (#1777) and tests/host/proven-parts-one-list.sh (#1782), landed after this row (drift round docs #1228). Waits until rhizoid moves the osfact pin to 0.32.0; the pin is held by tag copies in tests/host and research - read those first.

Waits
: osfact pin 0.32.0 (rhizoid)

About
: walleye-bootimage

Opened
: 2026-12-03

Needs
: build

Proof
: each moved test fails first on a made-up composition JSON (osfact schema --kind composition), then passes on main's; git grep finds no part TOML read by a host test

Rank
: 10


<a id="walleye-profile-tests-use-osfact-verify"></a>
### osfact-debian-profile.sh steps (3)-(6) and osfact-alpine-profile.sh's root checks become one osfact verify call

Status
: open

Note
: From orchestration 2026-12-03 (lab-tools #745): osfact 0.33.0 adds osfact verify --root DIR|TARBALL (--composition FILE | --device F --distro F [--commons D] [--with PARTS]); walleye's kept proven/2 root passes all 38. Also move the root checks of tests/host/proven-2-image.sh (#1777) and tests/host/proven-parts-one-list.sh (#1782) onto verify (drift round docs #1228). Related: walleye-host-tests-read-osfact-compose (0.32.0). Debian units enabled only by their package's script (empty machine-id) is osfact's: osfact-systemd-root-first-boot-applies-presets.

Waits
: osfact pin 0.33.0 (rhizoid)

About
: walleye-bootimage

Opened
: 2026-12-03

Needs
: build

Proof
: each test fails first on a root missing one package, service or file (osfact verify exits 2), then passes on the kept roots; sbin/init, the messagebus user and ifup stay as the test's own checks (outside the composition)

Rank
: 10


<a id="walleye-wdt2-images-listed-or-retired"></a>
### The wdt2-hard and wdt2-warm images are either named by a procedure or retired with their device.toml entries

Status
: open

Note
: From walleye's builder 2026-12-03 (google-walleye-lab #1828): neither image is in [kernels] test or named by a procedure; wdt2-warm is excused as 'not known yet why'. Read first whether the PMIC procedure (pmic.rs) still boots them, or whether proven/N covers the pon bites. Also from that run: 8 stale or missing SHA256SUMS lines in ~/Projects/walleye-build were rewritten from the files (each equal to device.toml); modem's old line kept as images-modem/sums-modem.before-2026-12-03.txt.

About
: walleye-bootimage

Opened
: 2026-12-03

Needs
: build

Proof
: tools/walleye-images-complete passes with wdt2-warm's excuse row gone from tests/host/images-outside-test.toml: each image is named by a procedure (the pon bites, decision 2026-11-20-pon-bites-two-images-and-one-ask-before-the-bite) or retired with a note naming what superseded it

Rank
: 11


<a id="walleye-touch-events-ask-outside-the-window"></a>
### touch-events-on-z21 with a composed image: its ask (swipe until the reader window closes) falls inside the image's self_reboot_window

Status
: dropped

Note
: DROPPED 2026-12-23 by walleye-builder under item walleye-lab-cleanup, landing 5 (the Top's ruling of 2026-12-23 on that item: an item closed by inference is dropped, not marked done; research walleye-lab-inventory, group touch-z21-retired). Of the two fixes the item offered, the second is taken: procedures/touch-events-on-z21.rs is out (git keeps it); touch is proven by the guided test (touch-guided-on-the-pixel-2) and by the root's touch-axes check (decision 2026-12-02-walleye-proven-touch-is-an-unattended-axes-check). NOT measured: the proof (bin/attended check of touch-events-on-z21 with touch-composed) never passed; z21's own init (z14's) restarts at 180 s, [images.z21] still declares no window and reboot_hold::INITS has no z21 row, though touch-guided-on-the-pixel-2 still boots z21 by default. | From walleye-images-declare-self-reboot-hold (2026-12-03): on z21 (no window declared) the check passes; with WALLEYE_BOOT_IMAGE=touch-composed, proven-1 or proven-2 lpoco-attended 0.47.27 refuses ask 13, rightly - those inits have no hold. Either the ask becomes a bounded wait for the reader (no person's answer), or the procedure is retired for the guided one. Also open: z21's own init (z14's) restarts at 180 s and [images.z21] declares no window; reboot_hold::INITS takes it when it does.

About
: walleye-bootimage

Opened
: 2026-12-03

Needs
: build

Proof
: WALLEYE_BOOT_IMAGE=touch-composed bin/attended check passes touch-events-on-z21 (it fails today at ask 13)

Rank
: 11


<a id="walleye-kernel-takes-q6afe-clk-vote-fix"></a>
### walleye's kernel takes the q6afe clk-vote fix (CVE-2026-142824, stable 7.3.4 4322459cc7a1): the next proven tag rebases on v7.3.4 or carries the commit

Status
: done

Note
: proven by walleye-keeper run 34 (research walleye-proven-3-root-run-34-composed-base-passes): the root run of [images.proven-3] shows composed-base pass on int/walleye/proven/v7.3/3 and kernel release 7.3.0-proven-3. Left, a builder's: the q6afe entry of [lists.proven] written known-good with run 34 and tested_commit 355b7ba00fde; tests/host/proven-2-image.sh retires or reads only its own seven; device.toml's [images.proven-3] comment still says not booted.

About
: walleye-bootimage

Opened
: 2026-12-03

Needs
: phone

Proof
: a keeper root run of [images.proven-3] (WALLEYE_BOOT_IMAGE=proven-3, the root of ~/Projects/walleye-build/proven-3/pack) shows composed-base pass and kernel release 7.3.0-proven-3; host part passed: tests/host/proven-3-image.sh (the tag is /2 and the stable fix's patch)

Rank
: 9


<a id="walleye-ufs-qcom-v2-gear-per-opp-read"></a>
### ufs-qcom v2 1/3 (gear per OPP) read against walleye's UFS: adopt it, or mark it not relevant with why

Status
: done

Note
: Read 2026-12-20: research walleye-ufs-gear-per-opp-not-relevant - the series changes only the use_pm_opp path, walleye is on freq-table-hz; not relevant now, not carried; decision 2026-11-26 holds. Read again only if it lands in mainline (then an msm8998 OPP table with gear levels is an upstream candidate).

About
: walleye-ufs-match-android-z

Opened
: 2026-12-03

Needs
: research

Proof
: a research row citing the series on lore: whether it changes ufs_qcom_freq_to_gear's path that research walleye-ufs-opp-g3-needs-201mhz found, and so whether decision 2026-11-26-walleye-ufs-stays-on-the-legacy-freq-table still holds; adopt (a topic carrying it) or not-relevant recorded

Rank
: 10


<a id="walleye-proven-root-pinned-by-packages"></a>
### proven roots keep osfact's OUT/packages with their inputs and repack pinned (osfact pack now --pins), so a proven root packs byte-equal later

Status
: open

Note
: From orchestration 2026-12-03 (lab-tools #748, osfact 0.34.0): every root lists its packages in usr/share/osfact/packages, so a proven root's hash changes once with 0.34.0. proven/2 cannot be repacked pinned until the apk repository keeps released versions (lab-tools rank 12). Answers the gap osfact-pack-pins-package-versions (docs #1221).

Waits
: lab-tools-apk-repository-keeps-released-versions (lpoco-health 0.59.28 gone from the apk index)

About
: walleye-bootimage

Opened
: 2026-12-03

Needs
: build

Proof
: two packs of proven/N's inputs with --pins OUT/packages are byte-equal; device.toml names the pins file beside the root's sums

Rank
: 11


<a id="walleye-old-board-file-retires"></a>
### The lab's old board file dt/msm8998-google-walleye.dts (with its -f and -ufs variants) and build-kernel.sh's family retire as a whole, once no image row or procedure needs a rebuild from them

Status
: open

Note
: From walleye's builder 2026-12-03 (touch part of walleye-parts-into-topics, decision 2026-12-03-walleye-touch-part-retires-its-config-lines-the-old-board-file-goes-whole). Read first: which images are still seeds built from this file (z20, z21, slpi, nfc, wdt1, wdt2, pon-read, the display bisects) and whether any open item rebuilds one; build-all.sh, build-pmic-wdt-v1.sh, build-modem-image.sh's DTB_TESTS default, build-upstream-dts-image.sh, gen-overlay-stubs.sh, tools/walleye-tas2557-builds and tests/host/audio-adsp-q6-builds.sh read it. Since 2026-12-03 a kernel build-kernel.sh makes has RMI4 as modules (not loaded by its module-less initramfs), so its dtb's touch node binds nothing. The UFS variant waits for the UFS part. | 2026-12-23, walleye-lab-cleanup landing 4: the inventory's group old-board-file was read and not taken. build-kernel.sh is still needed: build-pmic-wdt-v1.sh (kept for the pon bites) takes its OUT_DIR. The touch dtb tests are still named: build-modem-image.sh's DTB_TESTS default and build-pmic-wdt-v1.sh's loop run touch-gpio-single-claimant and touch-power-after-merge. dt/ is still read by tests/host/audio-adsp-q6-builds.sh (the board dts and its stubs) and tools/walleye-tas2557-builds (the tas2557 overlay). No caller found for build-all.sh (with build-bootimg.sh and check-bootimg.sh under it; build/claim-steps.sh names check-bootimg.sh as the proof of boot-image-packs), tests/host/gpio-diag-boot.sh and touch-gpio-specifier.sh. | 2026-12-23, walleye-lab-cleanup landing 7: build/claim-steps.sh is removed (in git history); the claim that names build/check-bootimg.sh as the proof of boot-image-packs is the row in data/steps.json. | 2026-12-23, walleye-lab-cleanup landing 9: build-all.sh, build-bootimg.sh, check-bootimg.sh, tests/host/gpio-diag-boot.sh and tests/host/touch-gpio-specifier.sh are removed (in git history). touch-gpio-specifier is thereby retired with this note: no check judges the gpio specifier any more; the claimant and the supply after the merge still are, by touch-gpio-single-claimant and touch-power-after-merge. Left: build-kernel.sh (build-pmic-wdt-v1.sh takes its OUT_DIR), the two touch dtb tests, and dt/ with its readers (build-kernel.sh, gen-overlay-stubs.sh, tools/walleye-tas2557-builds, tests/host/audio-adsp-q6-builds.sh).

About
: walleye-bootimage

Opened
: 2026-12-03

Needs
: build

Proof
: git grep finds no reader of dt/msm8998-google-walleye.dts, -f.dts, -ufs.dts or build/build-kernel.sh outside history notes; the dtb tests they fed (touch-gpio-single-claimant, touch-gpio-specifier, touch-power-after-merge) read an image's dtb by its sha256 or are retired with a note; tools/walleye-images-complete and the lab's checks pass

Rank
: 12


<a id="walleye-fuel-gauge-board-enable"></a>
### The fuel gauge is enabled on walleye's board (&pmi8998_fg okay with the battery) and BATTERY_PMI8998_FG built, on top of topic/walleye-fuel-gauge-rfc

Status
: open

Note
: Unblocked 2026-12-03 (orchestration, lab-tools #759; decision 2026-12-03-a-carried-topic-s-upstream-item-row-lives-where): lpoco-bringup 0.59.38 reads both bases - run kernel assemble/propose with --records docs:google-walleye-lab (or LPOCO_RECORDS). The lpoco-bringup pin moves to 0.59.38 by the mover's chore(deps) PR; if none is open, take the bump as the first commit and say so. From walleye's builder 2026-12-03 (#1849): topic/walleye-fuel-gauge-rfc is binding + driver + a disabled dtsi node; no topic enables it on the board or names its symbol, so proposing it alone proves nothing. Its upstream-item row is this lab's (FROMLIST).

About
: walleye-bootimage

Opened
: 2026-12-03

Needs
: build

Proof
: dtbs_check and W=1 clean; the board dtb has the fg node okay; config check finds BATTERY_PMI8998_FG; a keeper root run shows battery-capacity pass

Rank
: 11


<a id="walleye-ufs-composed-on-proven-image"></a>
### The UFS image composed onto the proven base: [lists.proven] (proven/3) + UFS as one unproven part made of both its topics, topic/ufs-match-android (driver half: reset pad, PHY tables, the card's quirk, the purge guard) and topic/walleye-ufs (board half), host-tested

Status
: done

Note
: Done 2026-12-03 (walleye-builder): [images.proven-4], tag int/walleye/proven/v7.3/4 (published), boot.img bfc323a9, root.tar.gz c17baf78; tools/walleye-proven-image --image proven-4 passes its 11 checks on the lab, seen failing first on a tag without topic/ufs-match-android; step 1's plan research/walleye-bootimage/2026-12-03-proven-4/install-step-1.toml rehearsed (osfact install --dry-run, nothing written). Research walleye-proven-4-ufs-image-built, decision 2026-12-03-walleye-ufs-joins-the-proven-list-as-trying-its-board-half-one-block. topic/walleye-ufs was remade to merge with the panel and touch topics (same device tree; old tip archive/walleye-ufs-154117b633db). Never booted: step 1 is the keeper's, under item walleye-ufs-on-the-base-stage-go. Earlier, from the Top 2026-12-03: the UFS part is BOTH topics; lpoco-health >= 0.59.40 in the root; step 1 is the proper composed base, booted from RAM like runs 29 and 32, reading the UFS read-only and reporting through the root's own suite.

Blocked by
: walleye-kernel-takes-q6afe-clk-vote-fix

About
: walleye-bootimage

Opened
: 2026-12-03

Needs
: build

Proof
: the tag from proven/3's list + topic/ufs-match-android + topic/walleye-ufs (both topics, as in list ufs-on-board) builds with no dt/ file and no fragment; a host test, failing first on a tag without topic/ufs-match-android, reads the purge guard in what is built: both topics' tips are ancestors of the tag, the tag's drivers/ufs/core/ufshcd.c has ufshcd_purge_refused and its refusal in the query path (ufs-match-android-selftest.sh's mutations run against the tag's tree), and the built kernel carries it (ufshcd_purge_refused in System.map, or its EPERM path read from the object); host tests read its dtb (UFS node okay, Android-derived values as ufs-on-board's) and its root's composition (every proven part with its run, ufs the one unproven); step 1's rehearsal passes on the host with nothing written

Rank
: 8


<a id="walleye-proven-image-checks-one-tool"></a>
### The proven-N image checks (tests/host/proven-N-image.sh, shell copies per tag) become one Rust tool reading device.toml's [images.proven-N] and the tag

Status
: open

Note
: From walleye's builder 2026-12-03 (#1852): each proven tag gets a shell copy; since ideal-agent 0.3.75 host logic is Rust or one osfact call.

About
: walleye-bootimage

Opened
: 2026-12-03

Needs
: build

Proof
: the tool's own tests, failing first on a made-up image whose tested_commits are not in its tag; it passes proven-1, -2 and -3; the shell copies are gone

Rank
: 12


<a id="walleye-q6afe-known-good-run-34"></a>
### The q6afe entry of [lists.proven] is known-good with run 34 (tested_commit 355b7ba00fde); proven-2-image.sh counts only tag /2's seven; [images.proven-3]'s 'not booted' comment goes

Status
: done

Note
: Done 2026-12-03 (walleye-builder): topic/q6afe-clk-vote-packett is known-good in [lists.proven] with test_run walleye-proven-3-root-run-34-composed-base-passes and tested_commit 355b7ba00fde (its one commit in the tag int/walleye/proven/v7.3/3), written by hand as decision 2026-12-03-walleye-a-tag-booted-before-its-record-is-written-known-good-by-hand. tests/host/proven-3-image.sh wants 8 tested commits (seen failing at 7 before the entry, passing after); proven-2-image.sh counts the seven in tag /2 and asks of any other only that the list's newest tag holds it; proven-1 passes. [images.proven-3]'s comment says booted by run 34. The run shows the kernel carrying the fix boots and holds every proven part; the fix itself is not exercised (no audio part on the base).

About
: walleye-bootimage

Opened
: 2026-12-03

Needs
: build

Proof
: tests/host/proven-3-image.sh wants 8 tested commits and passes; proven-2-image.sh passes counting its seven; kernel propose or the hand entry as decision 2026-12-03-walleye-a-tag-booted-before-its-record-is-written-known-good-by-hand

Rank
: 8


<a id="walleye-root-dnsmasq-serves-a-lease"></a>
### The root's own dnsmasq (user dnsmasq) serves a fresh usb0 lease to the host

Status
: open

Note
: From run 34 (#1857): dnsmasq runs as user dnsmasq, but the host kept the ramdisk's lease and the root's leases file was 0 bytes - whether the root serves a lease is not known yet. Ride the next keeper root run (UFS step 1), not a run of its own. Off the phone queue 2026-12-23 (the walleye coordinator, from run 49's keeper): it was listed first to keepers though its note says it rides the next root run; it goes back on the phone queue as part of that run's go.

Waits
: the next keeper root run made for another reason (it rides that run; no run of its own)

Blocked by
: walleye-ufs-on-the-base-stage-go

About
: walleye-bootimage

Opened
: 2026-12-03

Proof
: a keeper root run where the host drops its lease first: the root's leases file names the host's MAC, ssh by the leased address answers

Rank
: 11


<a id="kernel-gate-in-walleye-land-check"></a>
### The walleye lane's land-check runs the kernel gate (lab-tools' kernel check verb, which runs the pack's rust-ide-check) for each topic with an upstream item and refuses on a finding; trailers: upstream-bound commits carry Assisted-by naming the tools the run record shows, no agent Signed-off-by, no Co-Authored-By (the author: 'yes, obviously')

Status
: open

Note
: Origin: grenudi/rust-ide-one #38 and #39 (decisions 2026-12-03-kernel-tools-by-when-they-help, 2026-12-03-kernel-is-a-pack-of-the-one-composition, 2026-12-03-kernel-trailers-assisted-by; pack kernel). Filed only; nothing started. The lane names which topics are gated; the pack holds how each check runs.

Waits
: lab-tools item kernel-gate-in-lab-tools (docs base, project lab-tools)

Opened
: 2026-12-03

Needs
: build

Proof
: a land-check test that a topic with a new checkpatch finding is refused and the same topic fixed passes; and one that a commit with an agent Signed-off-by is refused


<a id="kernel-b4-config-in-lane"></a>
### The lane's b4 config takes the pack's lines (rust-ide-check b4-config: prep-perpatch-check-cmd set to the gate's own checkpatch command) and adds only the lane's recipients; b4 am for FROMLIST topics; sending stays the author's word

Status
: open

Note
: Origin: grenudi/rust-ide-one #38 and #39 (decisions 2026-12-03-kernel-tools-by-when-they-help, 2026-12-03-kernel-is-a-pack-of-the-one-composition, 2026-12-03-kernel-trailers-assisted-by; pack kernel). Filed only; nothing started.

Waits
: rust-ide-one items kernel-checks-in-the-table, kernel-b4-config-verb

Opened
: 2026-12-03

Needs
: build

Proof
: a test that the config's check command equals the gate's command


<a id="kernel-cocci-library-in-lane"></a>
### A home for our own semantic patches (patch mode, pure SmPL, no script:python) in the lane's repository, each with the fixture it was written against

Status
: open

Note
: Origin: grenudi/rust-ide-one #38 and #39 (decisions 2026-12-03-kernel-tools-by-when-they-help, 2026-12-03-kernel-is-a-pack-of-the-one-composition, 2026-12-03-kernel-trailers-assisted-by; pack kernel). Filed only; nothing started.

Waits
: rust-ide-one item kernel-cocci-named-check

Opened
: 2026-12-03

Needs
: build

Proof
: a test that each .cocci file has a fixture and applies cleanly to it


<a id="walleye-ufs-sustained-read-has-a-deadline"></a>
### tests/health/base/ufs-sustained-read.sh bounds its dd with a deadline of its own and reports a timeout as a fail line

Status
: done

Note
: From walleye's builder 2026-12-03 (#1864): the check waits on its dd with no deadline, so a read that hangs leaves no report at all. Changing it means a repack (new root sha) - after step 1 is judged, not before. 2026-12-12 (walleye-builder): done - the check has a deadline of its own per step (60 s), proven by tools/walleye-proven-image/tests/ufs_check.rs (seen failing first: the old wait held 60 s); parts/ufs.toml carries it, so the next root packed holds it - read there by walleye-proven-image, whose row for that image has no check_as_packed. proven-4 and proven-4-lease keep the check as packed (decision 2026-12-12, check_as_packed).

About
: walleye-bootimage

Opened
: 2026-12-03

Needs
: build

Proof
: the check's host selftest, failing first with a made-up dd that never returns: the check ends within its deadline with a fail line naming the bytes read; the next root carries it

Rank
: 8


<a id="walleye-unproven-part-in-the-manifest"></a>
### [images.proven-4]'s unproven_part moves from tests/host/proven-images.toml into device.toml, and tools/walleye-proven-image reads it from the manifest

Status
: open

Note
: From orchestration 2026-12-03 (lab-tools #765): lpoco-manifest 0.64.0 / lpoco 0.59.41 take [images.NAME] unproven_part (an osfact part name). The plan key stays aside: a run's plan, not an image fact.

Waits
: lpoco-lab pin 0.59.41 (rhizoid)

About
: walleye-bootimage

Opened
: 2026-12-03

Needs
: build

Proof
: the tool's test, failing first on a manifest without the key; proven-images.toml keeps only the plan key; lpoco-manifest 0.64.0 reads device.toml

Rank
: 11


<a id="walleye-suite-reports-well-before-the-restart"></a>
### On a UFS image the root's suite reports well inside the init's 180 s window: why it reported only at ~150 s is read, and the read ramp and osfact's ssh wait fit with margin

Status
: open

Note
: 2026-12-04 (builder): the why is read - research walleye-suite-reports-late-by-the-services-120-s-settle: lpoco-health's after-boot service waits its default 120 s settle from about 30 s of uptime, so the suite starts at 150 s on every composed root; the ramp took 6 s and the suite 22 s; the two 60 s ssh stops were the step-1 plan's own 100 s loop inside one ssh try. Budget: 30 + S + 22 < 120, so S <= 68; S = 30 reports at about 82 s. Waits on lab-tools: the only way to set the settle today is etc/conf.d/lpoco-health, an OpenRC-only file that osfact check and tests/host/osfact-debian-profile.sh step (1) refuse - not added. Next, when lab-tools gives the device a way to declare it: declare 30 s, repack the proven root (with walleye-ufs-sustained-read-has-a-deadline's change, one new root sha), a host test stating the budget from the research row's numbers, and the next UFS plan's check looping under 60 s per try (device.toml's 40 s, never a hand-raised 100). From keeper run 35 (#1870): the ramp ended at 159 s uptime, 21 s before the init restarts at 180 s. Before step 2: its root write must not race the 180 s restart.

Waits
: lab-tools: a device-declared after-boot settle for lpoco-health that any base reads (asked through the walleye coordinator 2026-12-04)

About
: walleye-bootimage

Opened
: 2026-12-03

Needs
: build

Proof
: a host test or the plan states the budget: suite start + read ramp + report < 120 s with the ramp's measured time from run 35; the next UFS run's report arrives before 120 s uptime

Rank
: 11


<a id="walleye-ram-boot-held-by-a-host-lease"></a>
### A RAM boot of the composed base is held by a lease the host renews over usb0, not a fixed 180 s: the keeper reads the live system, and a quiet host or the hard limit still falls back to Android by itself

Status
: done

Note
: proven by run 36 (research walleye-proven-4-lease-run-36-the-lease-holds-and-lapses, 2026-12-04): proven-4-lease from RAM, the static petter took the lease at 5 s and entered the root; osfact 0.38.0 wrote the lease 8 times; the root was read live at 241 s (lease, petter lines, rc-status, health report, dmesg) and answered to 305 s; 71 s after the renewals stopped the phone fell back by itself, boot reason reboot (no watchdog bite), Android slot b, idle-android pass. Host tests met by the builder (research/walleye-bootimage/2026-12-04-proven-4-lease). Not shown by this run: the 900 s hard limit on the phone, a lost renewal. UFS step 2 no longer waits on this.

About
: walleye-bootimage

Opened
: 2026-12-03

Needs
: phone

Proof
: host tests, failing first: the init's watchdog petter keeps petting while the lease's deadline (renewed by the host over ssh, e.g. one write of an uptime deadline) is ahead and the hard limit is not passed, and reboots within N s of the host going quiet or at the hard limit; the lease path is readable by the petter after switch_root; the install plan renews it while the keeper works and lets it lapse at the turn's end; lpoco-attended's self_reboot_hold or osfact's plan carries it as data, not a one-off; a keeper run shows the root live past 180 s with ssh, dmesg, rc-status read live, then the fallback to Android when the renewals stop

Rank
: 7


<a id="walleye-osfact-install-from-android-test-follows-the-pin"></a>
### tests/host/osfact-install-from-android.sh reads the pinned osfact instead of demanding 0.18.1

Status
: done

Note
: Done 2026-12-23 (builder, research from-android-on-the-pin): the test reads the pin from bin/install-osfact.sh's version line and names no release; the capture is renewed with the pinned 0.46.0 (research/osfact/2026-12-23-install-from-android/, two lines differ from the first). Proof (proof.txt there): passes on the pin; fails on a made-up other pin naming both; fails against the first capture naming the diff; the test as it was failed on the pin. Run: OSFACT=$(sh bin/install-osfact.sh) BUILT=folder LAB_TOOLS=lab-tools-at-the-release's-tag OUT=new-folder sh tests/host/osfact-install-from-android.sh.

About
: walleye-bootimage

Opened
: 2026-12-04

Needs
: build

Proof
: the test passes on main's pin (0.38.0) and fails on a made-up mismatch between its expectation and bin/install-osfact.sh

Rank
: 10


<a id="walleye-live-comments-name-no-tool-version"></a>
### Live comments name no osfact version: device.toml and tests/host comments carry it in the image's or part's record instead, so only bin/install-osfact.sh names one

Status
: done

Note
: Done 2026-12-20 (walleye-builder): tools/walleye-version-words in CI (job version-words), failing first on main 2716f2e7 (57 lines in 15 files), passing after 51 were reworded; the lines whole in research version-words-moved. Allowed with a why: tests/ci/install-osfact.sh (made-up 9.8.x releases) and the 0.26.4 floor proven-1/2/3-image.sh hold as code.

About
: walleye-bootimage

Opened
: 2026-12-04

Needs
: build

Proof
: git grep for osfact version words outside bin/install-osfact.sh and rhizoid-records paths finds none (a host test, failing first on today's main); each moved fact is in its image's research or the composition record

Rank
: 9


<a id="walleye-lease-per-image"></a>
### The boot lease is proven-4-lease's: [install.lease] becomes [install.lease.proven-4-lease], packs name the image (osfact pack now --image proven-4-lease), other images' plans carry none

Status
: done

Note
: From orchestration 2026-12-04 (lab-tools #771; osfact 0.39.0, lpoco-manifest 0.65.0; breaking). Done 2026-12-04 by walleye's builder in the one migration change (the coordinator's row of #1888, folded in): rhizoid's bump could not carry it - lpoco-lab 0.59.42 reads only the old table, 0.60.0 only the new, so the check 'device.toml is read by its pinned lpoco-lab and the newest' refused every change - and both pins (device.toml's schema line to lpoco-lab 0.60.0, bin/install-osfact.sh to 0.39.0) moved by hand with the rename, on orchestration's word (docs row manifest-breaking-change-keeps-followers-landing). Proof read: bin/check-device-toml.sh passes with 0.60.0 as pinned and as newest; osfact 0.39.0 packs --image proven-4-lease to the first pack's bytes (boot 9cc8c10a, root.tar.gz 01a95242) with [install.lease] in its plan, and --image proven-4 to a plan with none (research/walleye-bootimage/2026-12-04-proven-4-lease/README.md); procedures/steps reboot_hold's tests tie [install.lease.IMAGE] to that image's own petter line and refuse a table for an image whose init reads none.

About
: walleye-bootimage

Opened
: 2026-12-04

Needs
: build

Proof
: lpoco-lab's manifest check (lpoco-manifest 0.65.0) passes with the lease tied to [images.proven-4-lease]; a pack of proven-4 has no lease in its plan, a pack of proven-4-lease has it; the lab test tying the lease to the image's bounds follows

Rank
: 8


<a id="walleye-ufs-qcom-phy-link-active-read"></a>
### 'scsi: ufs: qcom: Keep the PHY powered while the link is active' (Zapolskiy, 2026-12-03) read against walleye's UFS PM levels: adopt, try or not relevant, with why

Status
: done

Note
: Done 2026-12-04 (coordinator, researcher round): not relevant - walleye's rpm/spm_lvl are the default 3 (link Hibern8), so the PHY never goes off with the link active (research walleye-ufs-qcom-phy-link-active-not-relevant). Singh's ICE v3 5/6: no effect (no ICE node). Step 2 reads the live levels and runtime_status.

About
: walleye-ufs-match-android-z

Opened
: 2026-12-04

Needs
: research

Proof
: a research row citing the patch on lore (docs research lore-2026-12-04-ufs-qcom-phy-link-active): walleye's rpm_lvl/spm_lvl on the proven-4 kernel read from the tree (and from run 35's sysfs if saved); whether link-active with the PHY off can happen there; the call, with why; if adopt/try, a topic carrying it before step 2

Rank
: 8


<a id="walleye-kns-image"></a>
### Image proven-4-kns: proven-4 with its ramdisk copied and the panel module replaced by the spelled-out build of kernel-names-spelled-out; the image on the phone untouched

Status
: dropped

Note
: Dropped 2026-12-10 before any work: the author, via the Top, 'ok, no need for the phone run'. No image was built, no session started, nothing touched on the phone.

About
: walleye-bootimage

Opened
: 2026-12-10

Needs
: build

Proof
: [images.proven-4-kns] declared with boot.img and SHA256SUMS; a host test reads its ramdisk: lib/modules/7.3.0-proven-4/kernel/drivers/gpu/drm/panel/panel-samsung-s6e3fa5.ko has sha256 affb8d9ba4d34031ecc5f4a5a6158447a27c61fe45c41bb24dda9b29a5fc91e4, every other file equal to proven-4's ramdisk, kernel and dtb equal to proven-4's; the root is proven-4's pack; images-complete and the image tool pass

Rank
: 1


<a id="walleye-kns-phone-one-boot"></a>
### Boot walleye once from RAM with image proven-4-kns: display-boot-clean passes and kernel-names-spelled-out's on_the_phone test passes on that boot's /proc/kallsyms

Status
: dropped

Note
: Dropped 2026-12-10 before any work: the author, via the Top, 'ok, no need for the phone run'. No image was built, no session started, nothing touched on the phone.

Blocked by
: walleye-kns-image

About
: walleye-bootimage

Opened
: 2026-12-10

Needs
: phone

Proof
: one RAM boot (the lease plan's way, nothing flashed): the root's suite has display-boot-clean pass; that boot's dmesg and /proc/kallsyms kept in research/walleye-bootimage/DATE-kns-one-boot/; PHONE_RUN_KALLSYMS=that file cargo test --test on_the_phone in grenudi/kernel-names-spelled-out passes (it finds c_ssp_btd__callback__samsung_s6e3fa5_panel__bind_to_device [panel_samsung_s6e3fa5] and no s6e3fa5_probe); the health report at the end; Android on slot b after

Rank
: 1


<a id="walleye-health-selftests-in-rust"></a>
### The charger and fuel-gauge health selftests (tests/host/*-selftest.sh, power-supply-root.sh) become Rust tests that make the root from the phone text

Status
: done

Note
: Done 2026-12-20 (builder): tools/walleye-health-roots - Supplies::read parses a power-supply-facts capture, lay writes it as ROOT/sys/class/power_supply, and tests/battery_capacity.rs (19 cases) and tests/charger_online.rs (8 cases) run the lab's unchanged checks on it; CI's step runs the crate (test, fmt, clippy). The three shell files are gone with their SOURCES.toml rows. The old shell and the Rust lay give byte-equal trees on all three captures (the review's diff -r). Seen failing first on nine one-line mutants of the two checks, three of them the review's junk-before-the-detail cases the first version let through. Left as it was: tools/walleye-proven-image/tests/ufs_check.rs keeps its own copy of the two stand-in words. Before: patrol's sign of 2026-12-04 on #1849; ranked 10 by the walleye coordinator 2026-12-12.

About
: walleye-bootimage

Opened
: 2026-12-04

Needs
: build

Proof
: cd tools/walleye-health-roots && cargo test --locked passes: the 19 battery-capacity and 8 charger-online cases of the shell selftests, each on a root the crate makes from the phone captures (tests/fixtures/phone-text/power-supply-facts-*.cap); seen failing first on a check with one line changed; tests/host/power-supply-root.sh and the two *-selftest.sh are gone, CI runs the crate with fmt and clippy clean

Rank
: 10


<a id="walleye-ufs-topics-known-good-run-35"></a>
### topic/ufs-match-android and topic/walleye-ufs are known-good in [lists.proven] with run 35

Status
: done

Note
: Done 2026-12-12 (walleye-builder): both entries known-good in [lists.proven] with test_run walleye-proven-4-run-35-ufs-reads-on-the-composed-base, tested_commit d0b0b5fe91ac (topic/ufs-match-android) and f8202bcac426 (topic/walleye-ufs), the second parents of tag /4's two last merges. Proof on the lab host: tools/walleye-proven-image --image proven-4 --strict and --image proven-4-lease --strict pass 11 checks each ('10 proven commits and 0 trying topics' tips, each in int/walleye/proven/v7.3/4'); its 21 tests pass; tests/host/proven-1, -2, -3-image.sh pass. The root part ufs stays the image's one unproven part: proven-images.toml rows name its topics (decision of this day). From keeper run 35 (#1870): UFS step 1 passed (outcome 1 of the go).

About
: walleye-bootimage

Opened
: 2026-12-03

Needs
: build

Proof
: both entries known-good with test_run walleye-proven-4-run-35-ufs-reads-on-the-composed-base and their tested_commits in tag /4; the proven-4 image check counts them

Rank
: 7


<a id="walleye-proven-image-ties-topics-to-tag-merges"></a>
### walleye-proven-image ties each known-good topic a proven-images.toml row names to the tag's merges, not only to its presence in [lists.proven]

Status
: open

Note
: From walleye's builder 2026-12-12 (#1922, its programmer review): a row's topics are checked to exist in the list only. Beside walleye-proven-image-checks-one-tool (the proven-N shell copies into the tool).

About
: walleye-bootimage

Opened
: 2026-12-12

Needs
: build

Rank
: 12


<a id="walleye-install-android-table"></a>
### device.toml declares [install.android] (stage, by_name, wait, write_wait), so osfact pack makes walleye's install-steps.toml, and a host test reads the plan: only system_{other} and boot_{other} written, {other} activated

Status
: done

Note
: From orchestration 2026-12-12 (lab-tools #796, docs #1331): osfact packs install-steps.toml from [[install.step]]; without [install.android] pack makes no steps plan. osfact install now --plan writes NAME_{other}, reads each write back, activates {other}, sets the slot back on the way back (proven on a stand-in phone only). Step 2's root is proven-4-lease repacked with the deadlined check (decision 2026-12-12-ufs-step-2-root-repacked-with-the-deadlined-check). The start from the slot written waits on lab-tools' osfact-starts-from-the-slot-it-wrote (answers: research step-2-slot-start-answers). Coordinator 2026-12-12: osfact 0.40.0 is pinned (#1929), so the row is ready; device.toml's lease is already the per-image form ([install.lease.proven-4-lease]). The step 2 keys (the start step, [install.partition_root], [install.way_back.to_bootloader]) are the next row, walleye-step-2-declared, after lab-tools #800's release. Builder 2026-12-12: built and proven on the host, not landed (research install-steps-plan-read): the table, the Rust check in tools/walleye-proven-image and proven-4-lease's steps_plan row are on branch builder/install-android-table; bin/check-device-toml.sh refuses the table under the pinned lpoco-lab 0.60.0, and 0.60.5 reads it. Done 2026-12-12: landed with device.toml's schema line moved to lpoco-lab 0.60.5 by hand on orchestration's word (docs #1336, item device-toml-schema-line-moved-by-rhizoid). Proof: tools/walleye-proven-image tests/steps.rs (10 tests on the captured plan and dry run, each mutant refused) and --image proven-4-lease --strict, 12 of 12; osfact 0.41.0 packs the same plan and dry run words. Never run on the phone: not known yet.

About
: walleye-bootimage

Opened
: 2026-12-12

Needs
: build

Proof
: a host test failing first on today's pin: osfact pack now makes install-steps.toml for proven-4-lease's repack, its dry run lists the three steps, and the plan names no partition but system_{other} and boot_{other} (never bootloader partitions, GPT, erase or purge) and never marks a slot successful

Rank
: 7


<a id="walleye-step-2-declared"></a>
### device.toml declares UFS step 2 whole: a last [[install.step]] start = "{other}" via fastboot, [install.partition_root] for proven-4-lease's repacked root, and [install.way_back.to_bootloader] for walleye-reboot; the dry run of the plan packed --image proven-4-lease lists them

Status
: done

Note
: From orchestration 2026-12-12 (lab-tools #799, docs #1333, #1335; decision 2026-12-12-a-start-is-a-declared-step-and-the-way-back-reaches-the-bootloader-first): (1) a last [[install.step]] start = "{other}" via fastboot, no [install.slot_start]; (2) [install.partition_root] with partition, path, overlay_size_mib, command, check, check_wait - always read-only under a tmpfs overlay, switch-root, needs [install.root_connection]; (3) [install.way_back.to_bootloader] with file, sha256, to, command (the command's first word = to); (4) pack with --image proven-4-lease for the lease. The root is proven-4-lease repacked with #1926's deadlined check (decision 2026-12-12-ufs-step-2-root-repacked-with-the-deadlined-check); answers in research step-2-slot-start-answers. Known gaps, lab-tools': a failed mount or an sshd that never answers ends in the hand step (osfact-way-back-from-the-image-shell, rank 4); nothing proves from the image which slot it started from (osfact-image-proves-its-started-slot, rank 5). Then walleye-ufs-step-2-prepared is this plan, run by the keeper under the author's stage go. Coordinator 2026-12-12: osfact 0.41.0 (carrying lab-tools #799) is pinned (#1932), so the pin wait is cleared. Done 2026-12-13 (builder; research step-2-plan-packed): declared, packed with osfact 0.41.0 into proven-4-lease's built folder (rootfs 8b06d486, its packages file kept), tools/walleye-proven-image --image proven-4-lease --strict 12 of 12, tests/steps.rs and tests/steps_check.rs with mutants. Never run on the phone: not known yet.

Blocked by
: walleye-install-android-table

About
: walleye-bootimage

Opened
: 2026-12-12

Needs
: build

Proof
: a host test failing first on today's device.toml: osfact pack now --image proven-4-lease makes the plan, its dry run lists write system_{other}, write boot_{other}, activate {other}, start {other}, the partition root entered read-only under a tmpfs overlay by switch-root, its check, and a way back that pushes walleye-reboot (its sha256) and sets Android's slot before the restart; the plan writes nothing else and never marks a slot successful

Rank
: 7


<a id="walleye-step-2-mount-proven-in-qemu"></a>
### proven-4-lease's ramdisk takes osfact 0.41.0's partition-root enter in QEMU: the partition mounted read-only, a tmpfs overlay at /mm with the declared options, switch-root into it, and the root's init reached

Status
: done

Note
: Done 2026-12-13 (walleye-builder): tools/walleye-enter-qemu, a Rust tool (not a shell test: practice 21), boots boot.img 9cc8c10a's own kernel and ramdisk on QEMU's aarch64 virt board with rootfs.img 8b06d486 as system_b and sends the pinned osfact 0.41.0's dry-run lines of pack/install-steps.toml (aa3fc813) over the ramdisk's telnet: 4 of 4 checks pass (each line ended 0; system_b's node ext4 read-only under the overlay with the options sent, upper on a 400 MiB tmpfs; OpenRC reached; the partition's sha256 unchanged up to the root's init), and with a made-up overlay option the mount line ends 255 and it fails. Research step-2-enter-in-qemu holds both runs; decision 2026-12-13-the-enter-is-proven-in-qemu-on-the-image-s-own. Run: tools/walleye-enter-qemu, cargo run -- --lab ../.. --qemu "$(nix-build --no-out-link ../../build/qemu.nix)/bin/qemu-system-aarch64". Stays the phone's: the gadget and UFS themselves, the image answering after a start from the slot, the lease across the hand-over, the suite from the partition root, walleye-reboot reaching the bootloader.

About
: walleye-bootimage

Opened
: 2026-12-12

Needs
: build

Proof
: a QEMU host test beside tests/host/ufs-root-init.sh, failing first on a made-up mount option: boot.img 9cc8c10a's ramdisk with a disk image holding rootfs.img 8b06d486 as a partition named system_b; the exact commands osfact 0.41.0's dry run of pack/install-steps.toml (sha aa3fc813) sends for the enter run over its telnet, the overlay mounts with busybox's mount, switch-root reaches /sbin/init, the partition is never written (its sha256 equal after)

Rank
: 6


<a id="walleye-ufs-step-2-prepared"></a>
### UFS step 2 prepared as one command: proven-4's composed root written to system_other and boot to boot_other by the rw-write procedure, a one-off try falling back by itself; dry run and every safe part run first

Status
: done

Note
: Step 2's check also reads /sys/devices/platform/soc/1da4000.ufshc/rpm_lvl, spm_lvl and power/runtime_status after an idle period (research walleye-ufs-qcom-phy-link-active-not-relevant: expected 3 and 3; whether Hibern8 suspend with the PHY off resumes cleanly on MSM8998 is not known yet). The lease (#1890) lets the keeper read them live. The author's stage go (2026-12-03) covers step 2 after step 1 passed (run 35). Marking the slot successful writes GPT bits: his separate explicit yes, asked when step 2 has booted. Reuse walleye-install-rw-write-procedure's work. Also drop the host's usb0 lease first so walleye-root-dnsmasq-serves-a-lease is read. Ranked 7 by the walleye coordinator 2026-12-12: the known-good row landed (#1922), so this is the lane's next build. 2026-12-12 (walleye-builder): looked at, not built - research walleye-ufs-step-2-needs-osfact-to-carry-out-install-steps. osfact 0.39.2 types the three install steps device.toml declares but its plan only RAM-boots, pushes and enters a tmpfs; proven-4's init never mounts the card, so rw-write-on-the-pixel-2.rs cannot run on it, and only osfact keeps the lease. Next step: the coordinator's choice between (a) lab-tools' osfact carrying out write, activate and an enter from a partition - then this item is a plan, its check lines and one host test - and (b) a second install in procedures/steps (not built: it bends around osfact). Three things to settle with it: which root (proven-4 or proven-4-lease), rw or read-only under an overlay, Android's dd or our kernel's write. Coordinator 2026-12-12: option (a), the docs item osfact-carries-out-declared-install-steps (lab-tools rank 1); the three choices settled by decision 2026-12-12-ufs-step-2-root-write-and-mount (proven-4-lease's root, Android's dd as declared, read-only under an overlay). Coordinator 2026-12-13: the plan is declared and packed (#1937, #1938; research step-2-plan-packed): image boot.img 9cc8c10a, root rootfs.img 8b06d486 (proven-4-lease repacked with the deadlined check, its packages file kept), plan pack/install-steps.toml aa3fc813 in ~/Projects/walleye-build/proven-4-lease, checked by tools/walleye-proven-image --image proven-4-lease --strict (12 of 12). Before the go: the overlay mount proven in QEMU (walleye-step-2-mount-proven-in-qemu); then the go's outcomes are written, each with what it proves, and the keeper runs it under the author's stage go. The old lease plan install-lease.toml names pack/; a rerun of run 36's root must name pack-2026-12-04/. Coordinator 2026-12-13: the enter is proven in QEMU (#1941, research step-2-enter-in-qemu). The go is held until lab-tools answers whether osfact stops at a non-zero enter line (orchestration 2026-12-13); then the go's outcomes are written and the keeper runs it. Done 2026-12-13 (walleye coordinator): step 2 is one command, osfact install now --plan ~/Projects/walleye-build/proven-4-lease/pack/install-steps.toml (aa3fc813; boot.img 9cc8c10a, rootfs.img 8b06d486), declared and packed (#1937, #1938), its dry run and plan held by tools/walleye-proven-image --image proven-4-lease --strict (12 of 12), the enter proven in QEMU (#1941), osfact 0.41.0 stopping at a failing enter line (lab-tools #803). The keeper run is walleye-ufs-on-the-base-stage-go's run 2.

Waits
: docs item osfact-stops-at-a-failing-enter-line (lab-tools rank 1, docs #1341) landed and its osfact release pinned (rhizoid's bump, asked of orchestration)

About
: walleye-bootimage

Opened
: 2026-12-03

Needs
: build

Proof
: procedures/rw-write-on-the-pixel-2.rs (or osfact's install plan) on proven-4: dry run passes; host tests show it writes only system_other and boot_other, never bootloader partitions, GPT, erase or purge, and never marks the slot successful; the attended step is one command

Rank
: 7


<a id="walleye-step-2-fallback-by-retry-count"></a>
### A failed boot from the spare slot falls back to Android by the bootloader's retry count, shown once: the plan prepared as one command, its outcomes written, then a keeper run

Status
: done

Note
: proven by run 39 (research slot-fallback-run-39): bin/attended run slot-fallback-on-the-pixel-2 ended 0, verdict.txt pass - Android b back by itself 205 s after our image's start, slot a retry 0, unbootable, not successful after; slots-before.txt and slots-after.txt kept in ~/lab-material/walleye/slot-fallback-20261214-001713/. The command needed WALLEYE_SERIAL in its environment (try 1 stopped at step 7 for want of it, nothing written).

About
: walleye-bootimage

Opened
: 2026-12-13

Needs
: phone

Proof
: bin/attended run slot-fallback-on-the-pixel-2 ends 0 on the phone: verdict.txt says pass (Android back by itself within 420 s on its own slot, no host reboot or set_active before it; slot {other} retry count 0, unbootable, not successful after; slots-before.txt and slots-after.txt kept); the dry run and cargo test --locked slot_fallback pass first

Rank
: 7


<a id="walleye-switch-root-follow-ups-0-41-2"></a>
### After osfact 0.41.2's foreground switch_root: the reviewed dry run renewed for the new handover line, walleye-switch-root's comment names it, and tools/walleye-enter-qemu judges the handover line's status

Status
: done

Note
: Done 2026-12-13 (builder; research switch-root-foreground-read, decision 2026-12-13-the-shim-s-comment-is-corrected-and-the-ramdisk-checks): walleye-proven-image --image proven-4-lease --strict passes 12 of 12 on the pinned osfact with the dry run renewed from a new capture; walleye-enter-qemu --root-init-removed fails at the hand-over line (ended 2, the image's reason) and the run as sent passes 5 of 5 on rootfs.img 8b06d486; no live file names the old handover line - git grep finds it only in research, docs and data, the history of earlier runs. Not known yet: the line's answer on the phone.

About
: walleye-bootimage

Opened
: 2026-12-13

Needs
: build

Proof
: tools/walleye-proven-image --image proven-4-lease --strict passes on osfact 0.41.2 with the dry run renewed from a new capture; walleye-enter-qemu fails first on a made-up root with no /sbin/init (the handover line ends 2 and names the reason) and passes on rootfs.img 8b06d486; git grep finds the old handover line nowhere

Rank
: 8


<a id="walleye-slot-fallback-sets-its-serial"></a>
### slot-fallback-on-the-pixel-2 sets WALLEYE_SERIAL from device.toml [fastboot] serial itself, and the host test's stand-in osfact refuses an install without it

Status
: done

Note
: DONE 2026-12-20 (walleye builder): the procedure's osfact call (procedures/steps/src/slot_fallback.rs, install) sets the variable the plan names in [install] serial_env from device.toml [fastboot] serial, for the dry run and the install, over whatever the caller's environment holds; a plan naming no serial_env or a device.toml with no serial stops at check 2, before the phone is touched. Proof: cargo test --locked slot_fallback failed first (17 of 18, the walk stopped at the install with run 39's own line 'osfact: install now needs the device's serial in $WALLEYE_SERIAL', printed by the stand-in from the captured fixtures/slot-fallback-run39-try1-install-refused.txt), then 19 of 19 with WALLEYE_SERIAL unset and with it set to a wrong value; the stand-in reads the variable's name from the plan as osfact does, and a plan naming another variable gets the serial there. bin/attended run slot-fallback-on-the-pixel-2 --dry-run names the source at step 7; bin/attended check passes. Not run on the phone: the next keeper run of the procedure shows it with the variable unset. From keeper run 39 (#1960).

About
: walleye-bootimage

Opened
: 2026-12-13

Needs
: build

Proof
: cargo test --locked slot_fallback fails first with the stand-in refusing an unset WALLEYE_SERIAL, then passes with the procedure setting it from device.toml; the dry run names the serial's source

Rank
: 8


<a id="walleye-lab-old-local-branches-swept"></a>
### The shared clone's old local branches are swept: each of the ~1879 local branches is gone, or kept with its owner and end named

Status
: open

Note
: From the Top Coordinator 2026-12-20, after decision 2026-12-20-walleye-stale-builder-work-is-covered-by-main (#1971): ~/Projects/linux-phone-oco/google-walleye-lab holds 1879 local branches (build/docs-*, build/ideal-knowledge-base-*, build/idealkb-*, builder/*, others); 66 are merged into origin/main. Those merged, or squash-landed (their PR merged), go; for each other, find its item (tad q find) and keep it only if its work is not on main, else save its patch outside git first and remove it, the way #1971 did. Never a branch a live session's worktree holds (git worktree list). Take it after walleye-ufs-qcom-v2-gear-per-opp-read.

About
: walleye-bootimage

Opened
: 2026-12-20

Needs
: build

Proof
: git branch in the shared clone lists only main and the branches live worktrees hold, or ones named in this item's note with their owner; the sweep's decision row lists what went and how each was found covered

Rank
: 11


<a id="walleye-slot-fallback-reviewed-dry-run-on-the-pin"></a>
### slot-fallback-on-the-pixel-2's reviewed dry-run text is renewed for the osfact pin, so the fall-back runs again on 0.42.0

Status
: done

Note
: Done 2026-12-20 (walleye-builder): procedures/steps/fixtures/slot-fallback-dry-run-reviewed.txt has the pin's line 9 (the activated slot's three flags asked of the bootloader after the activation's read back, said and never judged: lab-tools #811, osfact/src/slot.rs at osfact-v0.42.0), taken from research fallback-on-the-pin's capture; with the image placeholders put back the text equals that capture, and nothing else changed. Proof: cargo test --locked slot_fallback failed first on the old text (line 9), 20 pass with the renewed one - the new test holds the capture and its plan to the gate, and the old 15-line text is refused at line 9; osfact 0.42.0 install now --dry-run of the stripped plan exits 0 and equals the capture; bin/attended run slot-fallback-on-the-pixel-2 --dry-run exits 0 (11 steps, nothing done). Not shown: the fall-back on the phone on this pin - the keeper's run.

About
: walleye-bootimage

Opened
: 2026-12-20

Needs
: build

Proof
: cargo test --locked slot_fallback fails first on today's reviewed text against a 0.42.0 dry-run capture, then passes with the renewed text; the procedure's dry run on the pin exits 0

Rank
: 8


<a id="walleye-step-2-reviewed-dry-run-on-the-pin"></a>
### tools/walleye-proven-image's reviewed step 2 dry run is renewed for the osfact pin, so the steps check passes again on 0.42.0

Status
: done

Note
: Done 2026-12-20 (walleye-builder): research step-2-on-the-pin holds the pin's capture (26 lines; line 9 the tries asked of the bootloader, lab-tools #811); the tool's tests failed first on the old reviewed text at line 9 (6 of 16 in tests/steps.rs), pass with the renewed text; walleye-proven-image --image proven-4-lease --strict passes 12 checks on osfact 0.42.0. tools/walleye-enter-qemu still reads 2026-12-13-switch-root-foreground, whose QEMU runs its tests judge.

About
: walleye-bootimage

Opened
: 2026-12-20

Needs
: build

Proof
: the tool's test fails first on today's reviewed text against a 0.42.0 capture of step 2's dry run, then passes with the renewed text; walleye-proven-image --image proven-4-lease --strict passes on the pin

Rank
: 8


<a id="walleye-enter-qemu-names-its-dry-run-by-record"></a>
### tools/walleye-enter-qemu's comments name its dry-run capture by its record (2026-12-13-switch-root-foreground), not as 'the pinned osfact's'

Status
: open

Note
: From walleye's builder 2026-12-20 (#1976): two comments in tools/walleye-enter-qemu call the 2026-12-13-switch-root-foreground dry run (osfact 0.41.2) 'the pinned osfact's'; the pin is 0.42.0 and the lines that tool judges did not change. Only the wording is behind. Take it with the dry-run renewals after the next osfact pin bump (osfact-packs-a-start-left-to-itself), when the capture is renewed or kept with its why; the pin bump itself is rhizoid's PR and edits no comments.

About
: walleye-bootimage

Opened
: 2026-12-20

Needs
: build

Proof
: the comments name the capture by its research id and say which osfact made it; walleye-version-words passes; the tool's tests pass unchanged

Rank
: 11


<a id="walleye-charger-defconfig-topic"></a>
### A defconfig topic builds the charger's drivers (CHARGER_QCOM_SMB2, QCOM_SPMI_RRADC as modules) and the proven root carries them, so charger-online can pass on the base

Status
: dropped

Note
: Dropped 2026-12-20 by the walleye coordinator, decision 2026-12-20-walleye-charger-stays-built-in-the-root-carries-its-check: its premise does not hold (research charger-built-in, #1978) - every proven kernel 1-4 already builds both drivers in through build/walleye.config lines 29-30. Its work goes on as walleye-charger-online-on-the-proven-root. Kept from it: topic/walleye-charger-defconfig 443eac32cb60 (in no list) and the upstream-item draft walleye-charger-defconfig, for when the fragment's =y lines retire as a whole.

About
: walleye-bootimage

Opened
: 2026-12-03

Needs
: build

Proof
: kernel config check failing first on proven/2's config (neither symbol), passing on the topic's; the next proven tag carries the topic and its root the two modules; a keeper root run shows charger-online pass

Rank
: 10


<a id="walleye-modem-diag-router-in-image"></a>
### diag-router in the modem image: built static by build/modem-tools.nix (linux-msm/diag, pinned), started by modem-up before rmtfs; modem-up also makes /tmp/tqftpserv/ota_firewall/ruleset

Status
: done

Note
: Done 2026-12-20 (builder, session log 2026-12-20-walleye-builder-diag-router-in-the-modem-image): the failing checks seen first (two Rust tests of modem_boot.rs on the three-daemon modem-up; modem-ramdisk.sh on the old ramdisk); diag-router static (linux-msm/diag 29277ef0, sha256 e137ce00) in /bin of ramdisk 04cc37c1, packed twice equal; image modem-defconfig 02be1bdc, swapped twice equal, 25 checks ok; modem-up starts it after qrtr-ns, before tqftpserv and rmtfs, and makes /tmp/tqftpserv/ota_firewall/ruleset; the read names a daemon that ended after modem-up. Next: walleye-modem-run-with-diag-router, the keeper's one run on image 02be1bdc.

About
: modem-calls

Opened
: 2026-12-20

Needs
: build

Proof
: a failing check first: the modem-up check (procedures/steps modem_boot) fails while diag-router is not among the running daemons; then the image builds with diag-router in /bin, packed twice equal

Rank
: 9


<a id="walleye-slot-fallback-takes-the-hand-over-false-plan"></a>
### slot-fallback-on-the-pixel-2 takes osfact's plan with a start step hand_over = false, instead of stripping step 2's plan of its hand-over tables

Status
: done

Note
: Done 2026-12-20 (walleye-builder; decision 2026-12-20-the-slot-fall-back-takes-the-plan-osfact-packs, research slot-fallback-left-to-itself). Proof, host: plan_leaves_the_start_to_itself refuses the plan cut by hand (research fallback-on-the-pin's stripped-plan) and step 2's, and passes install-steps-left-to-itself.toml packed by osfact 0.43.0 from device.toml's start step (also_left_to_itself = true); the pinned osfact's dry run of it lists the start with no hand-over and is the reviewed text; the wait's tries are read from osfact's line after set_active, device.toml declares none (procedures/steps: slot_fallback tests, 722 of 722). Not shown on a phone: osfact's tries line in a real run - item walleye-slot-fallback-run-on-the-packed-plan.

About
: walleye-bootimage

Opened
: 2026-12-14

Needs
: build

Proof
: the procedure's host test fails first on today's stripped plan, then passes on install-steps-left-to-itself.toml packed from device.toml's start step (also_left_to_itself = true); the dry run lists the start with no hand-over; the retry count osfact now says after set_active replaces the declared tries

Rank
: 9


<a id="walleye-modem-diag-control-packet-read"></a>
### Read run 40's logs (modem-boot-20261220-142459): what diag-router's 'unsupported control packet: 28' means, and why the DOG_HB stays while the AP serves QRTR 4097

Status
: done

Note
: Done 2026-12-20: research modem-diag-packet-read, decision 2026-12-20-walleye-modem-tqftpserv-and-whole-logs; next is the build item walleye-modem-image-whole-logs-tqftp, then the keeper's run.

About
: modem-calls

Opened
: 2026-12-20

Needs
: research

Proof
: a research row naming control packet 28 from diag-router's source or Qualcomm's protocol with sources, and a decision on the next image change; or not known yet, with what was read

Rank
: 9


<a id="walleye-modem-image-whole-logs-tqftp"></a>
### Modem image: tqftpserv at eb4b9a0 (past 9ef11c0, the short-WRQ fix), every daemon's stdout line-buffered, diag-router printing each failed write to the modem

Status
: done

Note
: Done 2026-12-20 (builder, research modem-logs-whole-built): image modem-defconfig cf372406a090ef10e733cccd0d5e2f4b6e647c1350dad15afab997e2eef42528 (ramdisk c8fe7f71; kernel, dtb, firmware tar unchanged). tqftpserv eb4b9a0 with /readwrite kept at /tmp/tqftpserv; one linked object sets stdout line-buffered in the four daemons (the builder's choice over a patch in each main), proven on each built file by tools/walleye-modem-logs-whole (seen failing on main's daemons), which the ramdisk build runs; diag-router prints each aio result below 0. The proof's 'second stdout line' is the probe's, not the daemon's own: none of the four prints two stdout lines without a modem, and qrtr-ns prints to stderr only.

About
: modem-calls

Opened
: 2026-12-20

Needs
: build

Proof
: tests/host/modem-ramdisk.sh passes with tools.sha256 naming the new tqftpserv, and a host test (to write) that runs each of the four daemons with stdout to a file and finds its second stdout line there while the daemon still runs

Rank
: 9


<a id="walleye-qrtr-announce-after-recovery"></a>
### After a modem recovery the AP's QRTR services are not announced to it ('failed to announce new service', 'failed while handling packet from 0:-2'): find the failing send and whether upstream knows

Status
: open

Note
: From research modem-diag-packet-read (run modem-boot-20261220-142459, dmesg 44.660 s). Until it is answered a modem run counts its first boot only. Also for the coordinator to file upstream: linux-msm/tqftpserv's log_info prints to stdout and flushes stderr; linux-msm/diag's watch.c never reads an aio write's failed result.

About
: modem-calls

Opened
: 2026-12-20

Needs
: research

Proof
: a research row naming the error kernel_sendmsg returns in announce_servers on walleye after a recovery (read from net/qrtr at the lab's kernel version and lore), and an upstream item or a carried fix when it is a kernel fault

Rank
: 40


<a id="walleye-slot-fallback-run-on-the-packed-plan"></a>
### One keeper run of the slot fall-back on the plan osfact packs: osfact's own line for the slot's tries is read on the phone

Status
: open

Note
: From walleye-builder 2026-12-20 (item walleye-slot-fallback-takes-the-hand-over-false-plan, decision 2026-12-20-the-slot-fall-back-takes-the-plan-osfact-packs, research slot-fallback-left-to-itself). The fall-back itself was shown by run 39; what this run adds is the one thing not known yet on the host: osfact's line for the tries in a phone's own run (its form is quoted from osfact's source, never printed by a phone). If check 8 fails the run sends nothing more and the way back waits for the phone's own fall-back: keep install.log.txt, it is the capture the check is then tested against. Under the stage go walleye-ufs-on-the-base-stage-go, bound (e), as run 39. Rank 20 is the builder's guess, below the modem run: the coordinator's to place.

Waits
: the next slot-a write made for another reason (the walleye coordinator 2026-12-23: the way back works on the pin as it is; a write of slot a and a set_active only to prove this plan is not taken alone)

About
: walleye-bootimage

Opened
: 2026-12-20

Needs
: phone

Proof
: bin/attended run slot-fallback-on-the-pixel-2 passes 12 of 12: check 8 reads the tries from install.log.txt's line 'slot X after set_active: retry count N, ...', tries.txt holds N, and the verdict is run 39's (the started slot unbootable, retry count 0; Android's slot current and good)

Rank
: 20


<a id="walleye-proven-image-asks-osfact-library"></a>
### tools/walleye-proven-image asks osfact's library for the packed plan's steps, instead of comparing declared steps with the plan as text

Status
: open

Note
: From walleye's builder 2026-12-20 (#1996, decision 2026-12-20-the-slot-fall-back-takes-the-plan-osfact-packs): the tool compares the steps as text and now skips one word. Orchestration 2026-12-20: osfact is not on crates.io but has a [lib] target; the tool can take osfact = { git = https://github.com/linux-phone-oco/lab-tools, tag = osfact-v<version> }, and rhizoid moves it once docs has a second osfact [[tool]] edge (dependencies.osfact.tag, value osfact-v{version}, a cargo-check gate, Cargo.lock as also) - orchestration adds that edge when told the manifest path (tools/walleye-proven-image/Cargo.toml). Waits by the walleye coordinator's choice 2026-12-20: osfact's library API is not stable yet (0.43.0 was flagged API-breaking) and the git dependency pulls in osfact's whole tree, while the text comparison works and its tests hold; take it when osfact says its library API is stable, or when the text comparison breaks on a bump.

Waits
: osfact's library API declared stable by lab-tools, or the text comparison failing on an osfact bump

About
: walleye-bootimage

Opened
: 2026-12-20

Needs
: build

Proof
: the tool's tests pass with the steps read through osfact's library; a made-up step mismatch is refused by the library read; rhizoid's osfact edge moves the Cargo tag on the next bump

Rank
: 30


<a id="walleye-modem-tqftpserv-clean-reads-the-new-words"></a>
### tests/host/modem-tqftpserv-clean.sh reads tqftpserv eb4b9a0's log words, from the first run's captured log

Status
: open

Note
: From walleye's builder 2026-12-20 (research modem-logs-whole-built, 3c): tqftpserv eb4b9a0 prints 'FILE opened for writing from N:P' and no '[TQFTP] WRQ:', its errors on stderr; the check skips on such a log. Renew it only from text the phone printed (the keeper's run of walleye-modem-run-with-diag-router keeps tqftpserv.log), never from a typed line. Until then the run's write loop is counted by reading the log.

Blocked by
: walleye-modem-run-with-diag-router

About
: modem-calls

Opened
: 2026-12-20

Needs
: build

Proof
: the check and its selftest judge a capture of a run with image cf372406 or later (tests/fixtures/phone-text): refused requests and a /readwrite write loop are found in the new words; the old capture still judged

Rank
: 12


<a id="walleye-modem-whole-logs-run-41-read"></a>
### Read run 41's whole logs (research modem-whole-logs-run): tqftpserv refusing /readonly/mbn/mcfg/configs/* as an invalid path, the empty ruleset read failing 4 times, diag-router's 11 failed aio writes and packet 28's bytes - which one starves the modem's DOG_HB

Status
: done

Note
: Done 2026-12-22: research modem-run-41-logs-read, decision 2026-12-22-walleye-modem-fsg-oem-and-timed-logs, build item walleye-modem-image-fsg-oem-timed. The read fix for the next go is named there: two reads, the first within 12 s of the first up.

About
: modem-calls

Opened
: 2026-12-20

Needs
: research

Proof
: a research row naming which of the four signs (readonly mcfg refusals, ruleset read, failed aio writes, packet 28) the DOG_HB follows, with sources, and a decision on the next image change; or not known yet, with what was read

Rank
: 9


<a id="walleye-slot-fallback-asks-osfact-not-its-text"></a>
### The slot-fallback step asks osfact for the tries and the plan, not its printed line or an untyped table

Status
: open

Note
: sign seen by patrol (drift round 2026-12-21): procedures/steps/src/slot_fallback.rs:113 tries_said splits osfact's prose line 'slot X after set_active: retry count N' (its test at :1073 holds the form by parsing a research text quoting lab-tools source), and :74 and :132 read osfact's plan file as an untyped toml::Table with its key names typed here (slot_step, hand_over, serial_env, way_back.to_bootloader); #1996, #1970. A relation osfact models (flags_said, its plan type) re-derived from strings: practices 21 and 26. walleye-proven-image-asks-osfact-library covers only the proven-image steps, and its waits is prose with no lab-tools item behind it. Next: ask lab-tools, through orchestration, for the tries and the plan in a typed form (a library type or a plan show command).

About
: walleye-bootimage

Opened
: 2026-12-21

Needs
: build

Proof
: slot_fallback.rs reads the tries and the plan through osfact's types (the library, item walleye-proven-image-asks-osfact-library) or osfact's machine-readable output, no prose split; its tests pass

Rank
: 12


<a id="walleye-charger-defconfig-upstream-item-waits-stale"></a>
### Upstream item walleye-charger-defconfig still waits on a choice made the same day

Status
: done

Note
: Done 2026-12-22 by the walleye coordinator: upstream item walleye-charger-defconfig is held, its waits renewed to the fragment's =y lines retiring (decision 2026-12-20-walleye-charger-stays-built-in-the-root-carries-its-check).

About
: walleye-bootimage

Opened
: 2026-12-21


<a id="walleye-version-words-in-the-tools-list"></a>
### tools/README.md names walleye-version-words and how to ask it

Status
: done

Note
: done 2026-12-22: tools/README.md names walleye-version-words, what it checks, its run (walleye-version-words --root .; FAIL FILE:LINE per refused word, ok|FAIL per table row, the count of live files last when all pass; exit 0|1), its --help (it has one: argenv's declaration in src/cli.rs, read on the built tool) and CI's version-words job. The crate was not changed.

About
: walleye-bootimage

Opened
: 2026-12-21

Needs
: build

Proof
: tools/README.md lists walleye-version-words with how to ask it (its --help, or the CI step when it has none)

Rank
: 11


<a id="walleye-modem-daemons-listed-once"></a>
### The modem step's daemon list stands once: the read command is built from DAEMONS

Status
: open

Note
: sign seen by patrol (drift round 2026-12-21): procedures/steps/src/modem_boot.rs:62, :121, :344 (#1991, #1999): the daemons are typed in the DAEMONS const, again in the shell loop inside the READ_COMMAND string, and twice in build/initramfs-modem/modem-up; daemons_started_by ties them by parsing the script's setsid lines. The tests stop on a mismatch, but it is shell logic in a string and one list under several names (practice 21).

About
: modem-calls

Opened
: 2026-12-21

Needs
: build

Proof
: the daemon list stands once (DAEMONS); the read command and modem-up are built from it or checked against it by a typed test, no shell loop in a string; the step tests pass

Rank
: 12


<a id="walleye-pack-twice-and-compare-is-a-tool"></a>
### Packing an image twice and comparing is one tool, not a script kept per image

Status
: open

Note
: sign seen by patrol (drift round 2026-12-21): research/walleye-bootimage/2026-12-20-slot-fallback-left-to-itself/pack.sh.txt:10 (#1996): a per-image pack script that lives outside git (the walleye-build folder, proven-4-lease), kept as a record, with a loop, cmp chains and an rm -rf of its pack folders gated only by environment variables; it follows the older proven-N/pack.sh pattern, and the count of new .sh missed it for its .txt suffix. Practices 21 (it repeats, so not one-off glue) and 8 (no intent word). Next: one Rust tool, or ask osfact for it.

About
: walleye-bootimage

Opened
: 2026-12-21

Needs
: build

Proof
: one Rust tool (or an osfact verb, asked of lab-tools) packs an image twice and compares, with an intent word; proven-4-lease's pack.sh.txt is replaced by its run record

Rank
: 13


<a id="walleye-agents-owner-line-names-the-old-title"></a>
### AGENTS.md's owner line names the coordinator's title and says who else lands

Status
: done

Note
: done 2026-12-22: AGENTS.md's owner line names lc-w-o--lane-coordinator--walleye--owner (decision abbr-role-domain-purpose) and says the keeper, builder and research launchers and orchestration's rhizoid pin bumps also land here. The 11 Landed-by: unknown landings are orchestration's to look at, not changed here.

About
: walleye-bootimage

Opened
: 2026-12-21

Needs
: build

Proof
: AGENTS.md's owner line names lc-w-o--lane-coordinator--walleye--owner and says that the launchers and orchestration's rhizoid pin bumps also land here

Rank
: 11


<a id="walleye-modem-image-fsg-oem-timed"></a>
### Modem image: rmtfs answers /boot/modem_fsg_oem_1 and _2 from the fsg copy; daemon log lines carry the kernel time; the procedure reads twice, the first with diag-router own state

Status
: done

Note
: Done 2026-12-23 (builder, research modem-fsg-oem-timed-built, decision 2026-12-23-walleye-modem-timed-by-awk-120-s-is-uptime): image modem-defconfig f59a6fbf0745c5a6cfab2d7c88b8dd6914994fdd2f34930e970cc72648071d2d (ramdisk 0a147d4f; kernel, dtb, firmware tar unchanged; cf372406 kept beside it). Proof, on the lab host: tools/walleye-rmtfs-fsg-oem fails on main's rmtfs with its own 'unknown partition' line and passes on the patched one (both names in the built file; storage.c opens each as modem_fsg, 1572864 bytes; a third name refused; the file untouched) - through rmtfs-storage-open, since the built rmtfs binds a QRTR port only root gets; walleye-modem-logs-whole --busybox --log-timed reads every probe line of the four built daemons with a time; the selftest of procedures/steps/src/modem_reads.rs reads 8.79 s after run 41's up with diag-router's syscall, stat and stack, says a late read late, and reads again at 120.40 s. 733 tests of the steps crate, bin/attended check, build-modem-ramdisk.sh (40 ok) and build-modem-image.sh (25 ok) pass. The programmer's review found the first read too long for the phone's shell as one line (cut at 1022 bytes): now two lines, and Shell::run refuses a longer one. Next: the keeper run (walleye-modem-run-with-diag-router), a new go.

About
: modem-calls

Opened
: 2026-12-22

Needs
: build

Proof
: a host test still to write: the built rmtfs, run against the ramdisk rmtfs files, opens /boot/modem_fsg_oem_1 and _2 (no "unknown partition"); each daemon log line starts with a time; the procedure selftest shows a read within 12 s of the first up holding diag-router syscall, stat and stack, and one after 120 s

Rank
: 9


<a id="walleye-host-pack-scripts-on-osfact-0-46"></a>
### walleye's host pack scripts run on osfact 0.46.0: osfact-alpine-profile, -debian-profile, -root-health-read and -switch-root-plan give --image and pass, or name their stop

Status
: done

Note
: Done 2026-12-23 inside walleye-osfact-0-54-migration (research osfact-0-54-on-walleye): the four take IMAGE and give --image on osfact 0.54.0; three pass, osfact-debian-profile.sh stops at 'no source gives lpoco-console-scale, lpoco-health, neard' (no dropped pin; none unpinned: these tests name no pins). Done in #2102 (walleye-osfact-0-54-migration): the four scripts give IMAGE; three pass on 0.54.0; the Debian one stops at our own packages' missing .deb source (docs osfact-deb-publish-kept-and-repository), a named stop, not unpinned.

Waits
: walleye-osfact-0-54-migration: the scripts are fixed there, three pass, the Debian one stops at a missing .deb source of our own packages

About
: walleye-bootimage

Opened
: 2026-12-22

Proof
: each of the four scripts run on the pin: passing, or stopping at a named dropped pin; none passes by unpinning

Rank
: 10


<a id="walleye-step-2-root-pins-kept"></a>
### Copies of step 2's root's pinned apks the 3.24 index dropped are kept on the lab machine, each verified against what the root 8b06d486 holds

Status
: done

Note
: Done 2026-12-23 (the Top Coordinator relaying b-of-it--builder--osfact--interworkable-tools): all 72 packages of root 8b06d486, ssl_client r32 included, are kept in ~/lab-material/walleye/kept-packages/8b06d486/ with SHA256SUMS, each matching its C: line in the root's apk database. Packing from it is osfact's landing 1a (docs item osfact-keeps-a-root-s-pinned-apks); the charger root waits on that.

Waits
: none

About
: walleye-bootimage

Opened
: 2026-12-22

Proof
: every package the 3.24 index dropped from step 2's root is in kept-apks with its sha256, and its control checksum equals the C: line of the root 8b06d486's lib/apk/db/installed; any that the CDN no longer serves, or that does not match, is named

Rank
: 9


<a id="walleye-modem-run-with-diag-router"></a>
### One modem run with diag-router: remoteproc up past 120 s with no DOG_HB; qrtr-lookup read for service 4097 on the AP, diag-router's and tqftpserv's logs kept

Status
: done

Note
: proven by run 42 (research modem-run-42-stays-up), run modem-boot-20261223-005640: the modem run's verdict passes on the first boot - no 'fatal error received' line in the read begun at 121.00 s of uptime, remoteproc running, 61 QRTR services, ModemManager lists the modem. Outcome 1 of go 3; go 3 used by run 42. Next, the coordinator's: the rmtfs fsg_oem entry goes upstream.

About
: modem-calls

Opened
: 2026-12-20

Needs
: phone

Proof
: the modem run's verdict (it says CRASHED today, run modem-boot-20261201-205923) passes on the first boot: no 'fatal error received' line in a dmesg read after 120 s

Rank
: 9


<a id="walleye-modem-after-up-read"></a>
### What follows the modem staying up on walleye: ModemManager lists it failed/sim-missing - is a SIM in the phone's tray, and what does the modem need to go online and register

Status
: done

Note
: Answered by research modem-after-up-read and decision 2026-12-23-walleye-modem-read-mode-and-chosen-radio: no SIM (tray empty, slot 2 the eSIM), sim-missing is ordinary, the fault is factory-test mode; next walleye-modem-mode-reads-built (build) then walleye-modem-mode-and-radio-read (phone).

About
: modem-calls

Opened
: 2026-12-23

Needs
: research

Proof
: a research row answering whether a SIM is in walleye, what ModemManager's failed state needs, and a decision on the next phone step with outcomes; or not known yet with what was read

Rank
: 9


<a id="walleye-modem-mode-reads-built"></a>
### The modem run reads the operating mode, bands, slots and /chosen/radio, and checks the mode: a failing modem-operating-mode check until the modem leaves factory-test

Status
: done

Note
: Done 2026-12-23 (research modem-mode-reads-built): tests/health/base/modem-up.sh has modem-operating-mode - fail on run 42's recorded factory-test, pass on online or low-power, proven by tests/host/modem-up-selftest.sh on a cut of run 42's read; the procedure asks the mode after ModemManager's list and again in the second read, and reads bands, capabilities, slots (private), system info and /chosen/radio as hex; its dry run lists the new step as check 20 of 28. No image rebuilt. qmicli's own answer is not captured yet: the keeper's run of walleye-modem-mode-and-radio-read is its capture, and the selftest's qmicli cases are renewed from it.

About
: modem-calls

Opened
: 2026-12-23

Needs
: build

Proof
: modem-up-check prints 'fail modem-operating-mode' on run 42's recorded answer (factory-test) and pass on online or low-power, proven on the host from recorded answers; the procedure's dry run lists the new reads

Rank
: 9


<a id="walleye-tables-toml-not-own"></a>
### idealkb.toml no longer lists tables.toml under own, so ikb follow lays idealkb's part of it and ikb compose works in this base

Status
: open

Note
: From the Top Coordinator 2026-12-23, relaying b-ikb's finding: ikb compose fails here ('SELECT page, query, param FROM composed_pages', no such column) because idealkb.toml's own lists tables.toml, so follow lays none of idealkb's part of that file and the base lacks composed_pages, turns and hardware as idealkb declares them (their records are laid). ikb 0.12.3 (ideal-knowledge-base #186) names this by itself. Fix: take tables.toml out of own (and its [why] line); this base's lines outside the idealkb markers stay, compared first with idealkb's backlog fields (records/backlog.sql is the other own file, a candidate to drop: backlog tables-own-drift). Not blocking: the author's turns are recorded and read here (tad q row reads turn 2026-12-22-233513). Surya repeated first (surya-lab #521, research surya-tables-laid-by-idealkb): compare first; outside the markers take out this base's copies of turns and hardware and the four rules the release now has; own = [] (records/backlog.sql too, if only its help differs); then idealkb's bin/follow.sh . VERSION - it ends 3 the first time and 0 the second. Read here 2026-12-23 by the coordinator: data/hardware.json has 4 rows, all about backlog item walleye-first-fastboot-boot, none about a part - so the release's rule hardware.about -> backlog holds for them. land refuses idealkb.toml while it has the key machine (the schema lacks it; told to idealkb's owner): LAND_SCHEMA_OK=1, with their item named in the commit. Take it on idealkb 0.40.2, not 0.40.1 (surya's coordinator 2026-12-23): there the hardware.about rule is out of the marked part, so hardware rows about a part stay valid, and the schema knows the key machine, so land needs no LAND_SCHEMA_OK override. Raised 2026-12-23: idealkb 0.41.1 (orchestration, ikb's owner's answer) adds the backlog field waits_kind (hands, money, post, direction, none) and the query author-waits; a base keeping tables.toml as its own adopts new fields by hand, so this item is the way walleye takes them. After the fix, give each open item's wait its kind from its waits text (the triage of 2026-12-23 named which of the four each remaining wait is), or take the wait away if it is none of the four.

About
: walleye-bootimage

Opened
: 2026-12-23

Needs
: build

Proof
: ikb compose runs in google-walleye-lab; ikb follow lays idealkb's part of tables.toml; tad q next, phone-queue and the turns read as before; the base's own lines outside the markers kept

Rank
: 9


<a id="walleye-modem-redacts-iccid-digit-arrays"></a>
### The modem run's redaction masks the ICCID in ModemManager's digit-array form (iccid = '{ [0] = ...'), and any fixture cut from its logs leaves those lines out

Status
: done

Note
: Done 2026-12-23 (research modem-iccid-arrays-read): redact_ids masks every iccid = '{ ...}' array whole (a cut line to its end), failing first on the shown form; a test refuses a phone-text fixture holding such an array. Read first: no run folder holds an ICCID digit - libqmi prints each byte as '###' - so nothing was masked in place (0 lines in each of the 22 folders; the four files with the hidden form are named in the research). modem-up-selftest.sh is no CI job because CI has no lab-tools clone for lib.sh (four more selftests the same); it runs on the lab host. Open beside it: a plain 19-20 digit ICCID or 32 digit EID is outside the 14-to-16 rule.

About
: modem-calls

Opened
: 2026-12-23

Needs
: build

Proof
: a host test: redact_ids on a line of that digit-array form leaves no digit of it; the selftest fixtures carry no such line; run 42's two files masked in place or their lines named as kept private

Rank
: 9


<a id="walleye-gadget-up-waits-for-the-host-address"></a>
### tests/host/gadget-up.sh pings the phone only once the host's own address on the gadget link is set, bounded, instead of as soon as the gadget enumerates

Status
: done

Note
: Done 2026-12-23 (builder, research gadget-up-host-address): gadget-up.sh waits up to 20 s (GADGET_ADDR_WAIT) until the host's route to the phone goes through the gadget's own interface, then pings; at the bound it names the host address. Proof: procedures/steps/tests/gadget_up_waits_for_the_host_address.rs (a route two rounds late passes, one that never comes stops at the bound, no interface is named), the crate's step tests pass. On the real link it shows at check 13 of the keeper's next modem run. Next change of substance to the script moves it into the Rust steps.

About
: walleye-bootimage

Opened
: 2026-12-23

Needs
: build

Proof
: a host test: gadget-up on a link whose host address comes 3 s after enumeration passes; on one whose address never comes it stops at its bound naming the host address, not the ping; the procedures' step tests pass

Rank
: 8


<a id="walleye-redaction-masks-plain-iccid-and-eid"></a>
### redact_ids masks a plain ICCID (19-20 digits) and an EID (32 digits) as well as the 14-16 digit rule, without masking band masks

Status
: done

Note
: Done 2026-12-23 (research redact-ids-by-field): redact_ids masks each id after its field name in qmicli's and ModemManager's forms and the bytes of the TLVs that hold one; the 19-digit band mask of run 42 stays; every kept-read writer of the modem step already goes through redact_ids. Proof: cargo test in procedures/steps (id_fields::tests, 18; the crate 777). Open beside it, for the coordinator: the first run with a card is the rule's first real text - read its kept files for what got through before showing the folder; SMS sender numbers and mmcli -K are not covered.

About
: modem-calls

Opened
: 2026-12-23

Needs
: build

Proof
: a host test: lines in qmicli's and ModemManager's own forms carrying an ICCID (19-20 digits), an EID (32), an IMSI, an MSISDN, LAC/TAC/cell id and TMSI/GUTI after their field names are masked; a band-mask line of the same length is not; the kept-read writers call it

Rank
: 7


<a id="walleye-host-selftests-in-ci"></a>
### CI checks lab-tools out, so modem-up-selftest.sh and the four other selftests that need its lib.sh run as jobs, or each says why not

Status
: open

Note
: From walleye's builder 2026-12-23 (#2037, #2043): tests/host/modem-up-selftest.sh and four more selftests need lab-tools' lib.sh and are no CI job; they ran only by hand. Check out lab-tools at the pinned version in CI (as the land check does) and add each as a job.

About
: walleye-bootimage

Opened
: 2026-12-23

Needs
: build

Proof
: the five selftests are CI jobs and pass on main; a broken fixture fails its job

Rank
: 12


<a id="walleye-charger-online-on-the-proven-root"></a>
### charger-online runs on the newest proven root: a root part carries tests/health/base/charger-online.sh, its comment says the kernel builds the charger in, and one keeper run reads it

Status
: done

Note
: Done 2026-12-23: proven by keeper run 47 (research charger-root-run-47) under go 1, used by run 47 (ended 2026-12-23T09:22:37+01:00): the root's health report has charger-online pass - pmi8998-charger: type USB, online 1 - on 7.3.0-proven-4 from RAM with the lease plan e239d309, nothing flashed, Android b back. Outcome (a). Not known yet: online 0 without a cable.

About
: walleye-bootimage

Opened
: 2026-12-20

Needs
: phone

Proof
: host: the root packed from the kept packages lists charger-online.sh and tools/walleye-health-roots' tests (tests/charger_online.rs, which replaced charger-online-selftest.sh in #1980) pass; phone: a keeper root run's health csv has a charger-online line, pass or a named fail

Rank
: 10


<a id="walleye-petter-comment-says-it-ran"></a>
### device.toml's comment on the static petter (line ~548) says it ran on the phone in runs 36, 38 and 39, not 'NEVER BOOTED'

Status
: open

Note
: Seen by the walleye coordinator 2026-12-23 while answering orchestration on lease-petter-shared: device.toml:548 still says the static petter was never run and 'NEVER BOOTED: NOT KNOWN YET', but research walleye-proven-4-lease-run-36-the-lease-holds-and-lapses has it running on the phone ('lease taken at 5 s', the root entered at 7.9 s, the boot held past 180 s), and runs 38 and 39 booted the same image. A stale comment; the measure is in the records.

About
: walleye-bootimage

Opened
: 2026-12-23

Needs
: build

Proof
: device.toml's comment names the run that proves the petter on the phone (research id), and no comment says NEVER BOOTED for it

Rank
: 11


<a id="walleye-rmtfs-check-text-file-busy"></a>
### tools/walleye-rmtfs-fsg-oem's test writes rmtfs-storage-open and runs it without the race that gives 'Text file busy' (ETXTBSY)

Status
: done

Note
: Done 2026-12-23 (walleye-builder). (1) ETXTBSY: tests/asks.rs wrote its stand-in with std::fs::write and ran it; a child another test's thread forks at that moment holds the write descriptor until its exec. Reproduced on the lab host: 13 of 50 runs failed before. Now the stand-in is copied into place by cp, a process of its own, so no thread of the test holds its descriptor: 0 of 50 after. (2) walleye-modem-logs-whole: the probe asked whether the program still ran at the moment it read ready, so a program on its way out could read as running - a false pass of the tool itself, shown by a new test (a program that says its lines, lingers 50 ms and ends: judged good before). The probe now counts a program as running only if it still runs 250 ms after the read (SETTLE: a choice, not a measure; it narrows the race and cannot close it - a program taking longer than that to end after ready still reads as running); a full check takes about 2 s more. The complaining stand-in of tests/probe.rs is built by cc like the others, never a script the test writes and runs. 0 of 50 runs failed before and after on the lab host for that crate (the CI failure was not reproduced here). Reviewed by the programmer subagent: no code findings. Follow-up: walleye-proven-image-fake-dd-text-file-busy.

About
: modem-calls

Opened
: 2026-12-23

Needs
: build

Proof
: the crate's tests pass 50 times in a row in parallel on the lab host and in CI; no test executes a file another thread may still hold open

Rank
: 9


<a id="walleye-modem-mode-and-radio-read"></a>
### Read, changing nothing: /chosen/radio and the SIM state on stock Android, then on a modem run the operating mode twice, bands, slots and /chosen/radio under our kernel

Status
: done

Note
: RUN 44 (2026-12-23, research modem-run-44-our-radio): proven by the run - both sides read. Go 2 used by run 44, ended 2026-12-23T05:28:13+01:00. OUTCOME (a): our kernel's /chosen/radio holds stock's seven values byte for byte (the bootloader writes them into our dtb); mode factory-test at 84 s and at 120 s, bands none, slot 1 absent and active, slot 2 present and inactive; way back and card equal before and after. Next: build walleye-modem-htc-radio-smem from /chosen/radio. | RUN 43 (2026-12-23, research modem-run-43-stock-radio): the stock side is read - /chosen/radio exists on stock (run mode 0, pid 0x1bc, rom_ver 1.02.0.100, sku_id in the material), SIM ABSENT - so (c) is out. Our side not read: the run stopped at check 13, gadget-up pinging before the host had its lease (2.2 s late); nothing judged, the go below is used by run 43. Left: one modem run under a new go. | Decision 2026-12-23-walleye-modem-read-mode-and-chosen-radio. Stock side over adb, read only, no Linux boot: the files under /proc/device-tree/chosen/radio (or /sys/firmware/devicetree/base/chosen/radio), getprop gsm.sim.state and gsm.version.baseband. Outcomes: (a) ours has the properties with stock's values -> build walleye-modem-htc-radio-smem from them; (b) ours lacks them, stock has them -> the same build, carrying stock's read values, the gap named; (c) stock refuses the read -> ours alone decides, and the stock side is not known yet; (d) the mode is no longer factory-test at the last read, or the bands are not zero -> the early read was too soon: drop the SMEM lead, go on to the no-SIM proofs (system info, a scan). Go (walleye coordinator 2026-12-23, after #2037, research modem-mode-reads-built): the stock side first, over adb on the phone's own Android (slot b, as it is now), read only: no setprop, no reboot into anything but our RAM image, nothing written. Then one modem run of image [images.modem-defconfig] sha256 f59a6fbf0745c5a6cfab2d7c88b8dd6914994fdd2f34930e970cc72648071d2d (not rebuilt by #2037; the keeper refuses any other image), fastboot boot from RAM only, bin/attended run modem-boot-on-the-pixel-2 as #2037 left it (28 steps). Instrument: modem-up's modem-operating-mode check, failing on run 42's factory-test read (tests/host/modem-up-selftest.sh on a cut of it), the known case. Outcomes (a)-(d) as above; also (e) the image does not boot or the way back does not reach Android: stop, nothing judged. Judged by the first boot only. Identifiers (ICCID, IMEI, ids) stay in the run's material folder, never in git or a record - ModemManager's debug log prints the ICCID as a digit array that redact_ids does not mask yet (item walleye-modem-redacts-iccid-digit-arrays). Run 43 (#2041, research modem-run-43-stock-radio) read the stock side: /chosen/radio exists (run mode 0, factory_reset 0, radio_dbg_flag 0, htc_smem_pid 0x1bc, rom 1.02.0.100; sku_id in the material folder only), gsm.sim.state ABSENT - outcome (c) is out; our side stopped at check 13 (gadget-up before the host's lease), the go used. Go 2 (walleye coordinator 2026-12-23, after #2046): the stock side is not read again. One modem run of image [images.modem-defconfig] sha256 f59a6fbf0745c5a6cfab2d7c88b8dd6914994fdd2f34930e970cc72648071d2d only, fastboot boot from RAM, bin/attended run modem-boot-on-the-pixel-2 as #2037 and #2046 left it, on pins osfact 0.48.0, lpoco-lab 0.62.0 (#2045, #2040). Only with surya's lane clear of fastboot on the shared USB (asked of surya's coordinator before the start). Judged by the first boot only. Outcomes: (a) our /chosen/radio has stock's values -> build walleye-modem-htc-radio-smem from them; (b) ours lacks them -> the same build carrying stock's values, the gap named; (d) the mode is no longer factory-test at the last read, or bands are not zero -> drop the SMEM lead, go on to the no-SIM proofs; (e) check 13 (gadget-up) stops again: its 20 s wait named the host address - a host-side fix, nothing judged; (f) the image does not boot or the way back does not reach Android: stop, nothing judged. Identifiers stay in the material folder.

About
: modem-calls

Opened
: 2026-12-23

Needs
: phone

Proof
: a research row with both sides' /chosen/radio values (or 'not readable' with the refusal), the mode at 60 s and at the last read, the bands and slot status; the way back and the card equal before and after

Rank
: 9


<a id="walleye-modem-and-gadget-checks-grow-in-shell"></a>
### The modem and gadget checks' new logic stands in shell: functions, awk and wait loops in kept checks, and shell loops kept in Rust strings

Status
: open

Note
: sign seen by patrol (drift round 2026-12-23, practice 21: logic is Rust; a kept check is no one-off): tests/health/base/modem-up.sh:53-72 new functions mode_asked/mode_logged with an awk parser of the logged QMI lines (#2037); procedures/steps/src/modem_reads.rs:50-72 the consts FIRST, SECOND, CHOSEN_RADIO, REST, DIAG_ROUTER hold shell until/while/for loops as strings, which the count of new .sh misses (#2025, #2037); tests/host/gadget-up.sh:37-45 a wait loop reading ip route get by a case pattern (#2046); build/initramfs-modem/log-timed.awk new, 11 lines (#2025; it has its decision 2026-12-23-walleye-modem-timed-by-awk-120-s-is-uptime, so the weakest of these). Next step: the lane says which of these stay phone-side glue and which move into the Rust that already drives them. Decided 2026-12-23 (decision 2026-12-23-walleye-gadget-up-moves-to-rust-phone-reads-stay-glue): gadget-up moves into the Rust steps; the phone-side pieces stay as glue with that decision's reasons.

Opened
: 2026-12-23

Needs
: build

Proof
: tests/host/gadget-up.sh is gone; one Rust step waits for the host's route through the gadget and pings, its host test (from run 43's journal lines) passing; the four procedures call it; their step tests pass

Rank
: 12


<a id="walleye-install-test-reads-the-pin-by-sed"></a>
### osfact-install-from-android.sh reads osfact's pin out of bin/install-osfact.sh by sed, where rhizoid models the pin

Status
: done

Note
: Done 2026-12-23 (walleye-builder, research pin-asked-of-installer, decision 2026-12-23-osfact-pin-asked-of-the-installer): sh bin/install-osfact.sh pin prints the pin and installs nothing; osfact-install-from-android.sh and proven-1/2/3-image.sh ask it, no sed reader is left in tests/ or bin/. Proof: tests/ci/install-osfact.sh (failing first, then ok) and research/osfact/2026-12-23-pin-asked-of-the-installer/proof.txt (pass on the pinned 0.48.0, fail on a copy pinning 0.0.0). proven-1/2/3 syntax-checked only.

Opened
: 2026-12-23

Needs
: build

Proof
: tests/ci/install-osfact.sh


<a id="walleye-takes-lpoco-lease-petter"></a>
### Walleye's next rebuilt image runs lab-tools' lpoco-lease-petter and restart2 in place of tools/walleye-petter and tools/walleye-reboot, which are then removed

Status
: open

Note
: Agreed with orchestration 2026-12-23. At walleye's next image that is rebuilt anyway, not a rebuild of its own: the init's line gains --lease /run/walleye/lease, --watchdog DEVICE and --watchdog-driver qcom_wdt (LEASE_PETTER_* env), none of which has a default in the shared petter. Before the line changes, read on the phone which /dev/watchdogN's sysfs names the driver qcom_wdt (the SoC watchdog, qcom,kpss-wdt at /soc@0/watchdog@17817000; /dev/watchdog may be the PMIC's, and opening that arms it): lease-petter refuses a watchdog whose sysfs names no driver (orchestration's decision; build/initramfs-mainline/init-wdt1:31-40 read such a one by its '.watchdog' link). The petter's phone proof today: run 36 (research walleye-proven-4-lease-run-36-the-lease-holds-and-lapses). Then remove tools/walleye-petter, tools/walleye-reboot and their build scripts, with Takes-out lines. One difference from walleye-petter (orchestration 2026-12-23): when lpoco-lease-petter holds no watchdog (driver mismatch, no driver link, no device) it reads no lease, and the boot ends at --window even while the host renews; walleye-petter would let a renewing host hold such an unguarded boot to --hard-limit. With walleye's correct line (--watchdog-driver qcom_wdt on the right device) nothing changes; so a lease run that ends at the window while the host renews means the watchdog line is wrong, and is read as that. Also (orchestration 2026-12-23): lpoco-lease-petter needs /proc, /sys and /dev mounted before it starts (it opens the watchdog through an O_PATH handle checked against sysfs, via /proc/self/fd); build/initramfs-osfact-lease/init mounts all three (lines 18-20) before the petter's line (28), so nothing new. When it holds nothing its log line starts 'UNGUARDED:'. Correction (orchestration 2026-12-23, the log contract held by a test): with --root several UNGUARDED lines before the hand-over are normal (the root's /dev is empty until then), so the move's run judges the LAST lpoco-lease-petter line, written on each change and every 60 s: it must be '<4>lpoco-lease-petter: GUARDED: <watchdog path> qcom_wdt <node>' - search for 'lpoco-lease-petter: GUARDED: ' (a bare GUARDED also matches UNGUARDED). The form it takes (orchestration 2026-12-23): lab-tools' init-starts-a-program lands [[boot.start]] in osfact's generated init, with on_exit = "restart" in the petter's own order (log line, sysrq s, b, reboot(2) last). Walleye keeps its hand-written init until its held lpoco-bringup, lpoco-lab and osfact edges are released and its pins move; then walleye's line becomes after = its watchdog module, run = [lpoco-lease-petter --lease /run/walleye/lease --watchdog DEVICE --watchdog-driver qcom_wdt ...], on_exit = "restart" - one way for both phones. Folded in 2026-12-23 (from the dropped walleye-part-builds-reboot-nfc-up, the inventory's verdict): build/build-nfc-up-bin.sh and the reboot and nfc-up part builds move with the restart tool - to lab-tools' restart2 and the shared part, or removed if the composed root no longer needs them; pon-control-read stays (inventory: keep) until walleye-wdt-pon-control-read is run or dropped.

Waits
: lab-tools' release of lpoco-lease-petter and restart2 (docs items lease-petter-shared, reboot-to-a-word-shared)

About
: walleye-bootimage

Opened
: 2026-12-23

Needs
: build

Proof
: the rebuilt image's lease run holds past its window with lpoco-lease-petter (its log names the lease and qcom_wdt) and falls back when the lease lapses; tools/walleye-petter and tools/walleye-reboot are gone from main

Rank
: 14


<a id="walleye-modem-htc-radio-smem"></a>
### Write the HTC radio SMEM item (VENDOR0) before the modem starts, from /chosen/radio as stock's kernel does, clean-room; then a run shows whether the modem leaves factory-test

Status
: done

Note
: RUN 45 (2026-12-23, research modem-run-45-radio-item, folder modem-boot-20261223-072408): go 1 used by run 45, ended 2026-12-23T07:29:34+01:00. Image af5cbe0d hashed before the boot, RAM only, 28 of 28 steps pass. The item is written (dmesg 1.04 s: 'radio item written: pid 0x1bc, run mode 0') and the modem is no longer in factory-test: DMS mode 'shutting-down' at 84 s and 120 s, HW restricted no; band capabilities now listed (GSM, WCDMA, LTE 1..66; run 44: none); modem up, no DOG_HB, 62 QRTR services, ModemManager failed sim-missing. NO LETTER FITS: not (a) (the mode is neither online nor low-power, modem-operating-mode fails), not (b) (it did not stay factory-test). The proof is not met and the lead is not closed: the item stays open, the coordinator's to place - what 'shutting-down' means here, and whether the next step is research or a read on stock. | Built 2026-12-23 (walleye-builder, research htc-radio-smem-built, decision 2026-12-23-walleye-htc-radio-item-by-a-built-in-driver): image [images.modem-radio] af5cbe0de7192598dddb1e6a62c3e44559f421b2a4e5a33fa0446b500a749b92, tag int/walleye/ufs-off-modem-radio/v7.3/1, driver topic/htc-radio-smem. Next step, the keeper's: WALLEYE_BOOT_IMAGE=modem-radio bin/attended run modem-boot-on-the-pixel-2 once; read dmesg for 'htc-radio-smem soc@0:htc_radio_smem: radio item written: pid 0x1bc, run mode 0' (another htc-radio-smem line says why not; none: the node did not bind) and the modem-operating-mode check. Pass: the mode is not factory-test. If the item is written and the mode stays factory-test, the lead is closed in the run's research row. Beside run 44 the image also differs by its compiler (clang 23.1.7, was 23.1.5) and by today's walleye.config (no RMI4 lines). Go 1 (walleye coordinator 2026-12-23, after #2067): one modem run of image [images.modem-radio] sha256 af5cbe0de7192598dddb1e6a62c3e44559f421b2a4e5a33fa0446b500a749b92 only (kernel tag int/walleye/ufs-off-modem-radio/v7.3/1; the keeper refuses any other image), fastboot boot from RAM, WALLEYE_BOOT_IMAGE=modem-radio bin/attended run modem-boot-on-the-pixel-2, once; judged by the first boot. The shared USB: surya idle in fastboot (18d1:d00d, serial fcbd04b4, port 3-2) counts as clear, as every fastboot call names FA81N1A00790; the keeper decides this from lsusb and fastboot devices itself; if a check refuses for two phones, or surya leaves fastboot for a running system during the run, stop: (f). Instrument: modem-up's modem-operating-mode check (failing on runs 42 and 44's factory-test, the known case) and the dmesg line 'htc-radio-smem ... radio item written: pid 0x1bc, run mode 0'. Beside the item the image differs from run 44's by compiler (clang 23.1.7, was 23.1.5) and today's walleye.config (no RMI4 lines). Outcomes: (a) the item is written and the mode is online or low-power at a read: the item is the likely cause (the compiler and config changes not ruled out, inferred); next the no-SIM proofs (system info, a scan) and the upstream item's wording from the run. (b) the item is written and the mode stays factory-test: the SMEM lead is closed as walleye-modem-htc-radio-smem's proof allows; research reads what else stock sets before the modem. (c) no 'radio item written' line (the driver did not probe or refused): a build fix, the mode not judged. (d) a DOG_HB or the modem not up past 120 s where run 44 stayed up: the new kernel or its config regressed it; stop the lead, read the difference. (e) check 13 (gadget-up) stops: host side, nothing judged. (f) the image does not boot or the way back does not reach Android: stop, nothing judged. Identifiers stay in the material folder. Done 2026-12-23 by decision 2026-12-23-walleye-radio-item-moves-the-modem-out-of-factory-test (run 45, #2072, research modem-run-45-radio-item): the item written at 1.04 s, the modem out of factory-test, bands listed; the mode reads shutting-down - the next read is walleye-modem-shutting-down-read.

About
: modem-calls

Opened
: 2026-12-23

Needs
: phone

Proof
: modem-up-check: pass modem-operating-mode on a keeper run of the new image (the mode is not factory-test); or the run's research row says the item was written and the mode stayed, and the lead is closed

Rank
: 8


<a id="walleye-modem-shutting-down-read"></a>
### What the modem's 'shutting-down' operating mode means on walleye with the radio item written and no SIM in slot 1, and what moves it to online or low-power

Status
: done

Note
: Research modem-shutting-down-read, decision 2026-12-23-walleye-modem-mode-is-ours-to-set: mode 5 is the modem's own waiting mode, nothing of ours set it; next walleye-modem-set-mode-step (build), then walleye-modem-set-mode-run (phone).

About
: modem-calls

Opened
: 2026-12-23

Needs
: research

Proof
: a research row naming what sets shutting-down here, with sources, and a decision on the next phone step; or not known yet with what was read

Rank
: 9


<a id="walleye-modem-ramdisk-drops-qrtr-ns"></a>
### The modem ramdisk starts no userspace qrtr-ns, at its next rebuild that happens anyway

Status
: open

Note
: From surya's coordinator 2026-12-23: beside the kernel's built-in name service (CONFIG_QRTR=y here), qrtr-ns finds the port taken, logs 'nameserver already running, going dormant' and sleeps (linux-msm/qrtr 7bd5cf3, v1.0 and later); its authors dropped it (3edda0e, 2025-11-21). On walleye it does nothing. Take it out of build/initramfs-modem/modem-up (and DAEMONS, and the tests that list it) when the modem image is rebuilt for another reason; qrtr-lookup stays.

About
: modem-calls

Opened
: 2026-12-23

Needs
: build

Proof
: the rebuilt modem image starts no qrtr-ns; its run's qrtr-lookup lists the services as before (61-62)

Rank
: 13


<a id="walleye-modem-set-mode-step"></a>
### The modem run sets the operating mode once: low-power, then online, each answer kept and the outcome (a-e) named

Status
: done

Note
: Done 2026-12-23, host only: the modem run sets low-power then online once after its state read and before the 120 s read (procedures/steps/src/modem_set.rs), keeps set-mode.txt, set-mode-outcome.txt and verdict.txt, and reads stock's radio state before the boot and after the way back (stock_radio.rs). Proof: cargo test modem_set, both_sets_fit_after_the_state_read_of_run_45; dry run 31 steps. Research modem-set-step-built. Next: walleye-modem-set-mode-run, on the walleye coordinator's go.

About
: modem-calls

Opened
: 2026-12-23

Needs
: build

Proof
: a host test of the modem run's set step on kept answers: low-power then online asked once each, each answer and the read after it kept, outcome letter a-e named

Rank
: 9


<a id="walleye-modem-set-mode-run"></a>
### Run the modem image once from RAM with the set step: does the modem leave 'shutting-down' for low-power and online?

Status
: done

Note
: proven by run 46 (research modem-run-46-set-mode): outcome (a), both sets accepted, modem-operating-mode passes with online at the 120 s read; go 1 used by run 46 (ended 2026-12-23T08:58:53+01:00)

Blocked by
: walleye-modem-set-mode-step

About
: modem-calls

Opened
: 2026-12-23

Needs
: phone

Proof
: tests/health/base/modem-up.sh: modem-operating-mode passes on the run's kept read (LPOCO_MODEM_READ), or the run's research row names outcome b-e with the refusal's word

Rank
: 9


<a id="walleye-modemmanager-reads-mode-5"></a>
### ModemManager in the modem root reads 'shutting-down' as power state off (31cbf9c1, MR 1448, after 1.24.2)

Status
: open

Note
: From research modem-shutting-down-read: 1.24.2 logs 'couldn't load power state: Unhandled power state: shutting-down (5)'. A release that carries 31cbf9c1 when one exists (1.24.2 is the newest stable tag read; 1.25.x-dev carries it - not checked per tag), else the one commit carried on 1.24.2 in the nix build. Not a gate for walleye-modem-set-mode-run.

About
: modem-calls

Opened
: 2026-12-23

Needs
: build

Proof
: the image's ModemManager logs no 'Unhandled power state' on a kept read with mode shutting-down (a host test on its source's mapping, then the next modem run's log)

Rank
: 12


<a id="walleye-proven-image-fake-dd-text-file-busy"></a>
### tools/walleye-proven-image's tests write a fake dd and have sh run it: the same 'Text file busy' race as the rmtfs check's

Status
: open

Note
: From walleye's builder 2026-12-23 (the programmer's review of walleye-rmtfs-check-text-file-busy): tests/ufs_check.rs:43 writes a fake dd in the test's own process and sh then executes it; six tests call that helper and run in parallel. Not seen failing. Fix as there: the file copied into place by cp, or built once before the tests.

About
: walleye-bootimage

Opened
: 2026-12-23

Needs
: build

Proof
: the crate's tests pass 50 times in a row on the lab host; no test executes a file its own process wrote

Rank
: 12


<a id="walleye-modem-card-reads-step"></a>
### The modem run reads a SIM card when one is in: card seen, PIN state, then online, then registration, network, band and signal - read only, no PIN entered, no call, SMS or data

Status
: done

Note
: Done 2026-12-23 (research modem-card-reads-built): after the set-mode step the run asks UIM get-card-status once and names the outcome (absent / present and ready / PIN-locked with the tries left, nothing entered, the author asked / PUK asked / in error / not ready / not known yet); with a card in that asks for no code it reads NAS get-serving-system, get-signal-info, get-rf-band-info and mmcli -m 0 at once and again at 140 s of uptime; every kept read goes through redact_ids and stays private. Proof: cargo test in procedures/steps (modem_card::tests; the step holds no verify-pin, call, SMS or connect), the dry run lists the reads (checks 23 and 25). DIFFERS FROM THE NOTE: the reads are by phone uptime inside the 180 s window (about 88 s and 140 s), not 60 s and 90 s after online, which does not fit; the image is unchanged (modem-radio af5cbe0d). The forms are source-read: the first run with a card (walleye-modem-first-card-run) is their capture.

Blocked by
: walleye-redaction-masks-plain-iccid-and-eid

About
: modem-calls

Opened
: 2026-12-23

Needs
: build

Proof
: host tests on qmicli 1.38's own output forms: card present / absent / PIN-locked each give their named outcome; the step sends no verify-pin, no call, no SMS and no connect (a test of the commands it holds); the dry run lists the reads

Rank
: 8


<a id="walleye-modem-first-card-run"></a>
### First modem run with a SIM in the Pixel 2: is the card seen, does it ask for a PIN, then online - does it register, on what network and band, how strong

Status
: open

Note
: By hand, the author, before the run (asked by the Top): with the Pixel 2 in Android on the lab's USB, power it off (hold power, Power off); open the nano-SIM tray on its left edge with the SIM tool and put the card in (the tray is physical slot 1; slot 2 is the embedded SIM, left alone); push the tray in and power it on into Android; leave it on the cable. Tell the walleye coordinator the card is in, and whether it has a PIN (never its digits). The keeper's go is written after walleye-modem-card-reads-step lands. Read only: no PIN entered, no call, no SMS, no data. Order: the charger root run (k-w-crr) first; this run when the card is in. Before its boot (from run 47, #2091, research charger-root-run-47): read both slots' flags over fastboot (getvar slot-successful, slot-unbootable, slot-retry-count for a and b, current-slot) and compare them with run 46's after-read - run 47's after-read could not be made (Android's bootctl answered 'Failed to get bootctl module'; the plan has no slot step, and current slot read _b). A difference stops the run before the boot: read and report, nothing judged. After the run (from #2093, research redact-ids-by-field): the run is the redaction's first real text, so before any of its files is shown or copied out of the 0700 folder, the keeper reads the kept files for identifiers that got through (an ICCID, IMSI, MSISDN, IMEI, cell or area id in clear) and names each in the research, masked; none is shown. Not covered by the rule: SMS sender numbers, CDMA base station id and position, mmcli -K output - this run sends no SMS and keeps no mmcli -K; TMSI/GUTI have no print form at these versions. The card status answers' raw TLV bytes are no longer kept: the card's state is read from qmicli's parsed lines. The reads as built (#2096, research modem-card-reads-built): after the set-mode step, UIM get-card-status once, its outcome named (absent; present and ready; PIN-locked with tries left - nothing entered, the author asked; PUK asked; in error; not ready; not known yet); with a ready card, NAS serving-system, signal-info, rf-band-info and mmcli -m 0 at once (about 88 s of uptime) and again at 140 s, inside the 180 s window; private files card-status.txt, card-status-later.txt, network-first.txt, network-later.txt, the public sentence card-outcome.txt. Every card and registration form is read from source (libqmi 1.38.0, ModemManager 1.24.2), none captured yet: after the leak read, this run's kept files (masked) become the host tests' fixtures. Now it waits only on the card in the tray. One card, agreed 2026-12-23 with surya's coordinator: walleye uses surya's test SIM first (surya needs it only after its wipe, for calls, SMS and data on its installed Debian, item surya-sim-back-measured); it stays in the Pixel 2 until walleye's card runs are done, then moves to surya in the same visit as surya's other two hand jobs (a cable in the headphone jack, a hand over the proximity sensor). Walleye tells surya's coordinator when its card runs are done.

Waits
: the author's hands: surya's test SIM card (out of its phone since 17 November) in the Pixel 2's nano-SIM tray; one card for both lanes - walleye first, agreed with surya's coordinator 2026-12-23

Blocked by
: walleye-modem-card-reads-step

About
: modem-calls

Opened
: 2026-12-23

Needs
: phone

Proof
: the run's kept reads say the card's state, its PIN state, the mode after online, and registered or searching with network, RAT, band and signal; or name which of those was not read

Rank
: 8


<a id="walleye-modem-lease-held-image"></a>
### A modem image held by the host's lease instead of the fixed 180 s window, so a run can watch registration for minutes

Status
: open

Note
: From walleye's builder 2026-12-23 (#2096): with online set at about 86 s and the init's restart at 180 s, a card run reads registration only at about 88 s and 140 s. A longer watch needs the modem ramdisk to carry the lease petter (as proven-4-lease's init does, build/initramfs-osfact-lease/init) so the host holds the boot. Only if the first card run shows registration still searching at 140 s; otherwise not needed.

Waits
: the first card run's outcome: needed only if registration is still searching at 140 s

About
: modem-calls

Opened
: 2026-12-23

Needs
: build

Proof
: a modem image whose init runs the lease petter; a keeper run holds it past 180 s by the lease and reads registration at least once a minute to 600 s

Rank
: 12


<a id="walleye-osfact-0-54-migration"></a>
### walleye moves to osfact 0.54.0, the last release before the install command moves: device.toml and parts migrated, and root 8b06d486 proven byte-equal from its kept packages

Status
: done

Note
: 2026-12-23 (research osfact-0-54-on-walleye; the bump is #2101): migrated and proven but for one script. osfact check 0.54.0 took device.toml unchanged; parts/lab/usb-access.toml says usb0 as [[network]]. Proof: root 8b06d486 from its kept packages byte-equal on 0.54.0, with lab/usb-access as it was and with [[network]] (the declaration before #2020); main's declaration gives 50fa1f0a, pack-charger-kept's. osfact-alpine-profile, -root-health-read and -switch-root-plan (capture renewed) pass with IMAGE. Left: osfact-debian-profile.sh stops at 'no source gives lpoco-console-scale, lpoco-health, neard'; the coordinator closes this item with that stop accepted, or keeps it until the .deb exist. Done 2026-12-23 (#2102, research osfact-0-54-on-walleye): root 8b06d486 comes out byte-equal on 0.54.0 from its kept packages, with lab/usb-access as it was and with [[network]]; only parts/lab/usb-access.toml changed; three host pack scripts pass. Accepted by the coordinator: osfact-debian-profile.sh stops at 'no source gives lpoco-console-scale, lpoco-health, neard' - our own packages are built as .deb (lab-tools #719, ours-as-deb-arm64) but published in no source osfact reads: docs item osfact-deb-publish-kept-and-repository (lab-tools), which walleye-debian-root-deb-parts waits on.

Waits
: our own packages as .deb (lpoco-health, lpoco-console-scale, neard): lab-tools' to make, asked through the walleye coordinator - the last of the four host pack scripts stops there

About
: walleye-bootimage

Opened
: 2026-12-23

Needs
: build

Proof
: the bump lands with the migration; the four host pack scripts pass on 0.54.0; the proven root from its kept packages is byte-equal to 8b06d486 (or each difference named with its cause, read and accepted by the coordinator before landing)

Rank
: 9


<a id="walleye-proven-kernel-keeps-modules"></a>
### The next proven kernel build keeps its modules, so linux-google-walleye carries them

Status
: open

Note
: From #2099 (research deb-parts-packed) and the Top 2026-12-23: proven-4's build kept no modules though its config has 1503 =m, so the Debian kernel package has none. Planned with the next kernel build walleye makes anyway (not a rebuild of its own): keep the built modules beside the kernel, with their sums. Docs item lpoco-layer-pack-device-debs-whole (lab-tools) carries them into the package. A trap (surya's coordinator 2026-12-23): lpoco layer's --kernel-build modules/ must hold the release's own content - a folder named by the release inside it installs without a word, one level too deep, and modprobe then finds nothing. The proof asks for one module by name (modprobe -n or modinfo of a named module, e.g. qcom_q6v5_mss), not only 'installed'.

Waits
: the next kernel build walleye makes for another reason

About
: walleye-bootimage

Opened
: 2026-12-23

Needs
: build

Proof
: the next proven kernel's build keeps its modules with sums; lpoco layer pack's linux-google-walleye lists them

Rank
: 13


<a id="walleye-debs-install-in-arm64-trixie"></a>
### walleye's two .debs install in an arm64 trixie on the lab host, in a user namespace as surya's debian/check.sh does, nothing installed on the host

Status
: done

Note
: Done 2026-12-23, research debs-in-arm64-trixie (research/walleye-bootimage/2026-12-23-deb-parts-arm64/install-arm64-trixie.txt): both .debs installed by apt and listed ii in an arm64 trixie under a user namespace, surya's enter-arm64.sh run unchanged; dpkg -L shows vmlinuz and the dtb under /usr/lib/modules/7.3.0-proven-4; the host unchanged. No script was copied into this lab: the shared tool is proposed to lab-tools through the coordinator.

About
: walleye-bootimage

Opened
: 2026-12-23

Needs
: build

Proof
: both .debs install and are listed in an arm64 trixie under that user namespace; dpkg -L shows the kernel and the dtb at their paths

Rank
: 11


<a id="walleye-pages-follow-the-data-check"></a>
### A check refuses a landing whose rendered pages (docs/) are behind its data (data/), so the base's pages never lag its records

Status
: open

Note
: Seen by walleye's builder 2026-12-23 (#2106): main's rendered pages were behind its data from #2099 on - research deb-parts-packed and later rows landed as data only, every check passing - until #2106's render caught them up. Records written with ikb --skip-render, or by tools that write data without tad canon, can land this way. Look first whether idealkb or tad already offers the check (tad canon --check or the like) and whether the lab's land-check runs it; if the tool lacks it, it is the tool owner's (idealkb, through the Top), filed the same turn.

About
: walleye-bootimage

Opened
: 2026-12-23

Needs
: build

Proof
: a landing whose docs/ differs from what tad canon renders from its data/ fails its check (shown failing first on a made-up stale page); main passes

Rank
: 11


<a id="walleye-lab-inventory"></a>
### An inventory of the walleye lab, nothing removed: every folder, image, procedure, ramdisk, tool, host test and open item, with what it serves today, who uses it, what replaced it, and one verdict

Status
: done

Note
: Done 2026-12-23 (research walleye-lab-inventory, table research/walleye-bootimage/2026-12-23-lab-inventory/inventory.tsv): 675 entries, keep 430, remove 219, fold 15, move to lab-tools 11; the unsure entries named in its README. Next: walleye-lab-cleanup, one group per landing, largest own-ufs-root-stage2 (41). | From the author's turn 2026-12-23 ('walleye would probably need the same reinventarization, cleanup, realignment') and the Top's order. A steward's read, not by the builders who wrote the things. Verdicts: keep, move to lab-tools, fold into a part or topic, or remove. Kept whatever a still-open proof, the proven images (proven-4-lease, modem-defconfig, modem-radio, pack-charger-kept) or the way back (slot fall-back) needs. Counted by the Top on main (to check, not to take on trust): device.toml 1581 lines with about 30 [procedures.*] tables and images from z20, z21, wdt1, wdt2; build/ 147 files, 18 ramdisk folders (initramfs-vendor, -vendor3, -vendor4 named only by build/README.md); procedures/ about 38 programs, ten rehearse-*; 9828 lines of shell outside research/; 142 open items, ranks to 999, several answered by the modem work (sim-registers, modem-by-root-services, tqftpserv). Then the cleaning, in small landings one kind at a time (walleye-lab-cleanup), and one layout for both phones (agreed with surya's coordinator, written in docs, carried into device-template).

About
: walleye-bootimage

Opened
: 2026-12-23

Needs
: research

Proof
: a research row with the inventory table (or a file it names) - every entry with its use, users, replacement and verdict - and counts by verdict; the unsure entries named

Rank
: 9


<a id="walleye-lab-cleanup"></a>
### The walleye lab is cleaned by its inventory, one group per landing: the remove verdicts taken out, the queue's answered items dropped or folded, device.toml left to the phone's facts

Status
: done

Note
: Done 2026-12-23. The inventory's remove groups are out or named as kept with their reason, in nine landings (#2114, #2123, #2131, #2136, #2142, #2147, #2156, #2159, #2164), with the wrongly removed display-panel-series-defconfig image restored (#2152) and the open items that named removed things rewritten (#2154); the queue step is in #2164. Counts, the inventory's base to the end: device.toml 1581 to 915 lines; [procedures.*] 36 to 18; [images.NAME] 75 to 34; tracked files 1652 to 1509; open items 143 to 119. After each landing: CI green, the dry runs of modem-boot (modem-radio), slot-fallback and the charger root's plan pass, and the root packs byte-equal - the declaration at 63907c77~1 to 8b06d486 from its kept packages, main's to 50fa1f0a, each built twice equal; for landing 9 the pack ran once on ed416551 after the host was free. Kept whole, each with its reason in its landing's log: groups proven-image-tool, gadget-up-into-rust, try-reboot-twice, try-slpi-boot, try-ufs-matched; old-board-file's build-kernel.sh and two touch dtb tests; dt/; rootfs/pins. By the coordinator's word (#2166): images and kernels stay in device.toml with their readers until the shared layout moves them; the fold and move-to-lab-tools rows go to orchestration later; the checks that no longer run are item walleye-cleanup-checks-not-replaced. Nothing on the lab disk or the phone was touched.

About
: walleye-bootimage

Opened
: 2026-12-23

Needs
: build

Proof
: every remove-verdict group of the inventory is out or named as kept with its reason; the queue holds no item the record answers; device.toml holds the phone's facts, the [procedures.*] tables, and the images and kernels its readers need ([images*], [kernel_builds.*], [kernels]: read by the steps crate, lpoco bringup image ensure and the lab's image tools; they move only with their readers, by the shared lab layout); after the last landing the three dry runs pass and 8b06d486 packs byte-equal

Rank
: 9


<a id="walleye-steps-shed-the-stage-2-kinds"></a>
### The steps crate sheds the stage 2 kinds no procedure runs: RootfsBoot's rw-write and wdt0 kinds, flash_boot's install run, and their Try variants

Status
: open

Note
: From walleye's builder 2026-12-23 (walleye-lab-cleanup, landing 1): the procedures rootfs-boots, rw-write, wdt0-state, cmdline-cut-c1 and install-boot went with the lab's own stage 2 root, but the way back (slot-fallback-on-the-pixel-2) and the modem boot still use rootfs_boot.rs and flash_boot.rs, so those modules stayed whole. Left behind as production code nothing runs: RootfsBoot::rw_write, ::rw_write_rehearsal, ::wdt0, ::wdt0_rehearsal and what only they reach in rw_write.rs and wdt0.rs; FlashBoot's install steps the fall-back does not call; Try::RootfsBoot, RwWrite, Wdt0 and FlashBoot with their arms in Settings::read, read only by the modules' tests through stand_in. Find what the kept procedures reach with the IDE (incomingCalls from procedures/*.rs), move the tests' stand-ins to a kept Try, then remove the rest. Also: procedures/steps/fixtures/rootfs-boots-run4-evidence.txt is read by nothing (so already before this landing); rw_write.rs and rootfs_boot.rs tests now read the rw image's recipe from tests/fixtures/device-toml/at-463f383b.device.toml - they go with the rw kind. Take it after walleye-lab-cleanup's last group landing, so it is done once. | From the programmer review of this landing: Try::Wdt0 and its arm went already (nothing read them); the three tests flash_boot::tests::the_init_gate_*_image_of_the_lab open the ufs-root, -booted-slot and -debug images by their path on the lab disk, whose tables and recipes are gone - once those files go they say NOT KNOWN YET and pass: they go with this item; wdt0.rs and rw_write.rs name their removed init and test as what they were (a line at the top of each). | 2026-12-23, landing 4: the two install stage 1 procedures went, so Try::Install with its arm in Settings::read is stand-in-only too, and of install.rs the kept modules use only parse_current_slot, other_slot, slots_agree and recorded_sha256 (references by the IDE): the Install struct, its steps and what only they reach are run by the module's own tests alone. | 2026-12-23, walleye-lab-cleanup landing 9: rootfs/overlay and rootfs/runlevels are removed, so the rw root's clean end has no root left that could answer it: reboot_tool.rs SEND_FOR_SHUTDOWN_COMMAND, END_COMMAND and SHUTDOWN_ON_PHONE and RootfsBoot::the_clean_end_is_tried (run only when rw is set, which only stand-ins do), and their comments that still describe the walleye-end service and the shutdown level as current. They go with the rw kind.

About
: walleye-bootimage

Opened
: 2026-12-23

Needs
: build

Proof
: no Try variant of settings.rs is read only through Settings::stand_in; cargo test, fmt and clippy of procedures/steps pass; the dry runs of slot-fallback-on-the-pixel-2 and modem-boot-on-the-pixel-2 pass; bin/attended check passes

Rank
: 12


<a id="walleye-modem-run-reads-the-tray-first"></a>
### The modem run's first step reads the SIM tray on stock Android and stops there, setting nothing, when it is empty

Status
: done

Note
: Done 2026-12-23 (decision 2026-12-23-walleye-modem-run-stops-on-an-empty-tray): check 1 of procedures/modem-boot-on-the-pixel-2.rs reads gsm.sim.state over adb; ABSENT stops the run naming the empty tray. Host-proven (steps/src/sim_tray.rs tests on the phone's own printed line, the entry-order test, the dry run). READY/LOADED not printed by this phone yet; the UICC slot status is not read. Next: walleye-modem-first-card-run's waits line can go (the coordinator's).

About
: modem-calls

Opened
: 2026-12-23

Needs
: build

Proof
: a host test: a stock read of gsm.sim.state=ABSENT stops the run before its first fastboot step and names the empty tray; READY (or LOADED) lets it go on; the dry run lists the read first

Rank
: 8


<a id="walleye-userdata-holds-surya-way-back"></a>
### Read whether the Pixel 2's userdata could hold a second copy of surya's way back (stock image ~2.8 GB and two U-Boot images), and set the rule before anything is copied

Status
: done

Note
: Asked by surya's coordinator 2026-12-23: the lab machine has one disk, so surya's way back outlives nothing today. A keeper read only, over adb on stock Android: free space on /data (df), and whether anything of walleye's procedures wipes userdata (none of ours sends fastboot -w; a factory reset or -w would). Not decided yet: whether walleye's phone may hold another phone's files (the keeper's lease covers walleye's own) - the coordinator decides after the read, with the copy itself as a separate keeper item with its own go (sha256 read back, no private data, not published). A second disk on the lab machine may be the better home: money, the author's, through the Top. The Top 2026-12-23: no disk is bought for now; the Pixel is the only other medium, so go on with it if the read allows. Three questions: (1) room for about 8 GB on /data beside what walleye's runs need; (2) whether anything in walleye's plan wipes or formats userdata before surya's own system stands - from the records: walleye's step 2 and slot fall-back write system_a and boot_a only, its Debian root is planned on system_a, and no procedure sends fastboot -w or erases userdata (the coordinator's read; [flash]'s defaults speak of 'the image on userdata' for an A-only phone, not walleye's path); (3) whether Android keeps a file whole over its restarts. Go 1 for the keeper (read only, nothing copied, nothing set): over adb on stock Android, slot b as it is, df -h /data and du of /data/local/tmp; the phone is not rebooted for this item. Outcomes: (a) 8 GB or more free beside walleye's own use - the copy item is filed (encrypted, its sha256 read back from the phone, a row in both bases saying the copy lives there); (b) less than 8 GB - say how much, and the disk goes to the author with its price; (c) adb does not answer: stop, nothing judged. Question (3) is the copy item's own first step (write, restart, read the sum back). Done 2026-12-23: run 48 (#2124, research walleye-userdata-read) - outcome (a), /data 18.5 GiB free of 51 G, /data/local/tmp empty, file-encrypted; nothing in the lab wipes userdata. The coordinator's decision: yes - the copy is walleye-keeps-surya-way-back-copy (#2127), waiting on surya's encrypted archive.

Waits
: the walleye coordinator's decision (yes with the copy item filed, or no): the read is done, research walleye-userdata-read, outcome (a) 18.5 GiB free

About
: walleye-bootimage

Opened
: 2026-12-23

Needs
: phone

Proof
: a research row with /data's free space and what could wipe it, and a decision: yes (with the copy item filed) or no (with the reason)

Rank
: 7


<a id="walleye-profile-tests-ask-osfact"></a>
### walleye's osfact profile tests (alpine, debian) become one Rust test that asks osfact's model instead of re-reading parts' text

Status
: open

Note
: Handed from docs 2026-12-23 (orchestration; opened there 2026-12-02 from research agents-route-around-the-model, decision 2026-12-02-ask-the-model-raise-the-gap). Still true: tests/host/osfact-alpine-profile.sh and osfact-debian-profile.sh read parts' text and pack (#2102 made them give --image on osfact 0.54.0). Waits like walleye-proven-image-asks-osfact-library on osfact's library being stable; take the two together.

Waits
: osfact's library declared stable (as walleye-proven-image-asks-osfact-library waits)

About
: walleye-bootimage

Opened
: 2026-12-23

Needs
: build

Proof
: one Rust test asks osfact's model for the profile's parts and fails on a made-up broken part; tests/host/osfact-alpine-profile.sh and osfact-debian-profile.sh are gone

Rank
: 13


<a id="walleye-shell-logic-to-rust"></a>
### walleye's logic-in-shell (tests/host, tests/ci, build/, bin/) moves into Rust after the cleanup; no new shell logic is added (ideal-agent shell-logic in CI)

Status
: open

Note
: Handed from docs 2026-12-23 (orchestration; opened there 2026-12-02 from research agents-route-around-the-model, the author's word that day: 'after that que a refactor of all the shell cruft they made into proper way to do what they did'). Still true: the inventory (#2110) counts 9750 lines in 217 *.sh outside research/. After walleye-lab-cleanup removes the finished tries' shell, what is left moves to Rust where a Rust program already drives it (decision 2026-12-23-walleye-gadget-up-moves-to-rust-phone-reads-stay-glue: phone-side reads in the busybox ramdisk stay glue, marked); osfact's profile tests first (walleye-profile-tests-ask-osfact).

Blocked by
: walleye-lab-cleanup

About
: walleye-bootimage

Opened
: 2026-12-23

Needs
: build

Proof
: ideal-agent shell-logic over walleye finds only phone-side shell, each marked; --since origin/main passes in CI

Rank
: 13


<a id="walleye-modem-run-takes-the-card-expectation"></a>
### The modem run takes the card expectation from its go (required or none), so a cardless run is not stopped by the tray check

Status
: done

Note
: Done 2026-12-23 (decision 2026-12-23-walleye-modem-run-is-told-the-card): WALLEYE_MODEM_CARD=required stops on ABSENT, none goes on and the card step reads nothing, no word stops at check 1 naming both; the tray's line kept in sim-tray.txt. Host-proven (steps tests with the phone's own ABSENT and a stand-in adb; dry runs with either word and none, 34 steps). Not measured on the phone. With none a failed tray read also goes on. The comment above [images.modem-radio] in device.toml still shows a run command without the word.

About
: modem-calls

Opened
: 2026-12-23

Needs
: build

Proof
: host tests: required+ABSENT stops, none+ABSENT goes on with no card read, the word missing stops naming it; the dry run lists the read first in both

Rank
: 8


<a id="walleye-steps-shed-the-display-looks"></a>
### The steps crate sheds what no procedure runs since the cleanup: the display looks, the delay bisect, the unguided touch count and the login on the glass

Status
: open

Note
: From the cleanup's landing 2 (walleye-lab-cleanup, 2026-12-23): the display-stripes and display-at-boot procedures went with image l7, but procedures/steps display.rs and display_boot.rs stayed whole, because display_delay, display_smmu and ramroot import display_boot, and display_boot imports display. Left behind as code nothing runs: the Display and DisplayBoot structs with their looks and what only they reach, and Try::Display and Try::DisplayBoot with their arms in Settings::read, read only through stand_in. What the delay bisect, the SMMU-on try and the login on the glass use of display_boot (the loop-done line and readers, the ok-line reader, the DRM class readers) stays; ask the language server for the rest. Take it with walleye-steps-shed-the-stage-2-kinds, after walleye-lab-cleanup's last group landing. | 2026-12-23, landing 5: the delay bisect and the touch count on z21 went (their procedures and tables). Also left behind as code nothing runs: in display_delay.rs the DisplayDelay struct with its steps, DelayImage, Settings::delay_images and Try::DisplayDelay with its arm (display_smmu and ramroot import score and Row, which stay, and score itself calls display_boot's ok_lines and loop_is_done, so those stay); in touch.rs Touch::reader_is_started, and Try::Touch beside Try::TouchGuided in the arm they share (the rest of touch.rs is the guided test's). Try::Touch is also the general stand-in of tests in lab.rs, reboot_twice.rs, transport.rs and settings.rs: give those another variant first. | 2026-12-23, walleye-lab-cleanup landing 7: the login on the glass went (procedure, table, images b-a5 and alpine-rootfs-v5, tools/walleye-ramroot, Settings::for_ramroot and RAMROOT_PROCEDURE). Also left behind as code nothing runs: ramroot.rs's Ramroot struct with its steps and Try::Ramroot with its arm, read only through stand_in; boot_image imports ramroot::trouble, so that stays (move it or keep the module). What the note above says the login on the glass uses of display_boot has no user left but ramroot's own dead code. | 2026-12-23, walleye-lab-cleanup landing 8: the NFC boot procedure and the transport rehearsal went (entries, tables, Settings::for_nfc_boot, for_rehearse_transport, Try::NfcBoot, the two procedure names). Also left behind as code no procedure runs, in kept modules: in nfc_boot.rs NfcBoot's author_is_told, kernel, the_image_is_the_declared_ufs_off_image, phone_is_in_fastboot, the_gadget_is_up, way_back and the_nfc0_is_opened_and_the_pins_read, and expect() (the osfact display-and-NFC procedure runs new, battery_is_good, the_nfc_is_read and the five pieces of the open read); in transport.rs expect_rehearsal and the rehearsal argument of author_is_told. Comments in files the root's part copies byte for byte (tests/health/base/touch-axes.sh, charger-online.sh, and parts/lab/health.toml) still name the proven-health procedure's 700-character line: change them only with a change that repacks the root anyway.

About
: walleye-bootimage

Opened
: 2026-12-23

Needs
: build

Proof
: no Try variant of settings.rs for the two display looks, the delay bisect, the unguided touch count or the login on the glass; cargo test, fmt and clippy of procedures/steps pass; bin/attended check passes; the dry run of modem-boot-on-the-pixel-2 passes

Rank
: 13


<a id="walleye-display-seen-by-machine"></a>
### How a machine sees the Pixel 2's glass: what the kernel and the panel read back, or a camera, so no look waits on a person

Status
: done

Note
: Answered 2026-12-23 by rl-w-gbm (research walleye-glass-by-machine, decision 2026-12-23-walleye-glass-read-by-the-panel-s-own-answer): the ways are read and said not measured; the try on a known case is the keeper-s, items walleye-glass-read-procedure (build) then walleye-glass-read-known-case and walleye-glass-android-reference-read (phone); walleye-panel-power-mode-read (build) adds the 0x0A read. The look items are freed when the known case has passed, not before. A webcam, about EUR 20-40, is the author-s choice.

About
: walleye-display-s6e3fa5

Opened
: 2026-12-23

Needs
: research

Proof
: a research row with sources: the ways a machine can tell lit from dark glass on walleye (fb readback, DCS power mode, pipe CRC, DSI errors, writeback, a camera and its cost), each said measured or not, the cheapest one tried on a known case (Android's screen on, then off), and the look items it frees

Rank
: 5


<a id="walleye-nfc-peer-to-peer-with-surya"></a>
### NFC with no tag and no person: walleye and surya lying together, one polls and the other answers as a target

Status
: open

Note
: Filed 2026-12-23 by the steward's queue triage (s-w-qt), at the Top Coordinator's call: there is no NFC tag in the lab (decision 2026-11-28-walleye-nfc-tag-poll-waits-no-tag), but surya has NFC too, and both phones are on the lab machine's USB (read 2026-12-23: walleye as 18d1:4ee7, surya in fastboot as 18d1:d00d). QUESTION: can walleye and surya, lying back to back, prove walleye's NFC (the PN553 on nxp-nci) with no person: walleye's poll finds surya as a target, or the reverse? To read at their source, none measured yet: surya's NFC chip and whether its kernel (or its Android) can listen - card emulation, or an NFC-DEP target over LLCP; what the Linux NFC subsystem offers on each side (nxp-nci is NCI; the netlink NFC API, nfctool or neard for a poll and for a target); which side's stack runs where (our image on walleye, Android or our root on surya); whether lying together is a placement made once and kept (whose hands, the author's only once if at all - say it), and the run's shape: both phones' keepers, one lease each, surya's keeper asked through its lane. Bounded: the owning bases (walleye, surya) and the commons first, then one round of a researcher.

About
: nfc

Opened
: 2026-12-23

Needs
: research

Proof
: a research row with sources: surya's NFC chip and stack, whether one phone's poll sees the other as a target with no person (which side listens, with what), the placement it needs and who makes it, and the shape of the two-keeper run; then the tag poll of walleye-nfc-nxp-nci-node is that run

Rank
: 22


<a id="walleye-glass-read-procedure"></a>
### A procedure that reads the glass by machine: fb0 hash, pipe CRC, TE rate, DSI errors, lit then blanked

Status
: done

Note
: BUILT 2026-12-23 (walleye-builder): procedures/glass-read-on-the-pixel-2.rs (19 steps: the display image [procedures.glass-read-on-the-pixel-2] image = display-panel-series from RAM, the display try's signs, a still frame sent and read back, the DSI output found in the DRM state, three readings lit / blanked / lit again, side by side, the way back, the console) and its rehearsal procedures/rehearse-glass-read-on-the-pixel-2.rs against fake phones (steps/src/glass_fake.rs): 25 of 25 steps passed on the lab host, no phone reached; the steps crate's tests, fmt, clippy and `bin/attended check` pass. Each reading keeps what the phone printed after every answer (reading-N-LABEL.txt) and says its signs as numbers or "not known yet". Formats: research walleye-glass-read-kernel-formats (read in source, not measured; the debugfs folder is encoder-K, DPU prints no underrun line, the CRC source is auto). GAP for the known case (found by the review, read in source): blanked through fb0/blank the CRTC is off and the kernel's encoder counts no TE, so the blanked reading's vsync rate is "not known yet" by construction (the raw counter is shown beside it); the outcomes of item walleye-glass-read-known-case that compare the blanked rate cannot occur. A run still shows, lit: the rate (60 or about half), whether the CRC gives lines on this command-mode panel, the error counts - and whether the blanked counter really stands still. Next: the lane coordinator rewrites the known case's outcomes (or the decision's blanked comparison); the keeper's first run keeps the phone's own CRC and status text, which then replaces the fake's lines as fixtures. IMAGE: while this was built, cleanup landing 5 (#2142) took display-panel-series-defconfig - the image the author saw lit, which the known case names - out of device.toml; the procedure is declared on display-panel-series (the SMMU-on try's, display-boot-clean in run 9, 12 modules), and WALLEYE_BOOT_IMAGE=NAME runs any other declared image with no edit. Whether the witnessed image comes back for the known case is the lane coordinator's.

About
: walleye-display-s6e3fa5

Opened
: 2026-12-23

Needs
: build

Proof
: procedures/rehearse-glass-read-on-the-pixel-2.rs

Rank
: 5


<a id="walleye-glass-read-known-case"></a>
### Keeper: read the glass by machine on a known case - a display image of the witnessed kind, lit, blanked, lit again

Status
: done

Note
: Unattended, from RAM, nothing flashed, way back as always. OUTCOMES: if lit gives about 60 vsync per second and blanked gives about 30 or none (or the CRC read stops), then the TE rate tells lit from blank on this panel and is the sign the look items take. If both give 60, the panel pulses TE while display-off: TE proves only sleep-out, and 0x0A (item walleye-panel-power-mode-read) becomes the deciding sign. If both give about 30, TE does not reach the pingpong: read the TE pin state and the tearcheck setup. If the CRC is stable on the still frame and changes with the picture, sign b holds on msm8998 command mode; if crc/data stays empty, the MISR does not update here: not known why, recorded, sign b dropped. Any dsi_err_worker or underrun line is recorded with its count. The result is a research row; then the coordinator rewrites the proofs of walleye-osfact-image-witnessed, walleye-display-at-boot, walleye-display-look-b2, walleye-display-backlight-sysfs-write and walleye-display-stripes-try-held to this reading. REWRITTEN 2026-12-23 by the walleye coordinator (the outcomes above for 'blanked' cannot occur: research walleye-glass-read-kernel-formats - once blanked through fb0/blank the CRTC is off, DPU turns the tearcheck off and unregisters the TE interrupt, so the encoder's vsync count stands still whatever the panel does). Go 1: one run of procedures/glass-read-on-the-pixel-2.rs (#2140, 19 steps), WALLEYE_BOOT_IMAGE=display-panel-series-defconfig (sha256 f954ffb397604537d715d536547003586628c26d2ba1eb2639c34ab1483f91b0, int/walleye/ufs-off-panel-series/v7.3/4 - the image the author saw lit; the keeper refuses any other image), from RAM, nothing flashed, the way back as always; the shared USB clear as earlier goes (surya idle in fastboot counts, every fastboot call names FA81N1A00790). Instrument: the encoder-K vsync count and the lm/auto CRC from debugfs, the DSI error counts; the known case is this image lit. OUTCOMES, lit: (L1) about 60 vsync/s - TE reaches the pingpong when lit; (L2) about 30 or fewer - read the TE pin state and the tearcheck setup next; (C1) crc lines stable on the still frame and changing with the picture - sign b holds on msm8998 command mode; (C2) crc empty - the MISR does not update here, sign b dropped, not known why; (E) any dsi_err_worker or underrun line, its count recorded. Blanked: (B1) the counter stands still - as the source says; blanked is then told only by DCS 0x0A (walleye-panel-power-mode-read, reference 0x9c lit from run 49), so the lit/blanked comparison moves to that item; (B2) the counter moves - the source reading was wrong, recorded. (F) the image does not boot or the way back fails: stop, nothing judged. The kept reading-N-LABEL.txt files replace the procedure's fake fixtures. Then the coordinator rewrites the look items' proofs. Run 51 (#2157, research walleye-glass-known-case-run-51) stopped at check 10 with no reading: the procedure counted 12 modules, the image loads 15; fixed at the root in #2160 (decision 2026-12-23-walleye-modules-expected-from-the-image: every module on the image's own /display-modules.list must say ok; the dry run expects 15 for this image). Go 2 (walleye coordinator 2026-12-23): as go 1 in every condition and outcome, on main after #2160; the dry run must list 'all 15 modules of the image's own list' at check 10 before the boot, else stop: nothing judged. Go 2 used by run 52 (research walleye-glass-known-case-run-52, ended 2026-12-23T20:29:13+01:00): proven by procedures/glass-read-on-the-pixel-2.rs, all 19 steps passed - L1 twice (59 vsync/s), B1 as far as read, E 0, C not settled (stable lit, no line after unblank). The go is closed: no further run under it.

Blocked by
: walleye-glass-read-procedure

About
: walleye-display-s6e3fa5

Opened
: 2026-12-23

Needs
: phone

Proof
: procedures/glass-read-on-the-pixel-2.rs

Rank
: 6


<a id="walleye-glass-android-reference-read"></a>
### Keeper: Android-s own answer for the glass - DCS 0x0A through the stock debugfs and battery current, screen on then off

Status
: done

Note
: Done by walleye-keeper run 49 under go 1 (walleye coordinator 2026-12-23), used by run 49, ended 2026-12-23T16:21+01:00: proven by research walleye-glass-android-ref - on stock Android slot b, DCS 0x0A reads 0x9c with the screen on (the reference), no value with it off (DSI clock -110); battery current flat while Full on USB (white 10351 uA, off 10156 uA, step 977): dropped as a sign in that state, no item for our kernel from it. Open for the coordinator: USB input current differed (off 88 mA, white 400 mA) but the two white readings disagree and the white picture was not confirmed - not known yet.

About
: walleye-display-s6e3fa5

Opened
: 2026-12-23

Needs
: phone

Proof
: a research row with the captured readings, screen on and screen off

Rank
: 6


<a id="walleye-panel-power-mode-read"></a>
### The s6e3fa5 driver reads DCS 0x0A after display-on and on demand, so the panel says whether it shows

Status
: open

Note
: BUILT 2026-12-23 (walleye-builder), host half of the proof passed; the phone half is the keeper's. Kernel: topic/walleye-panel-s6e3fa5 @ f2ea0c8d8aa3 reads DCS 0x0A after display on (in prepare: the driver has no enable, display on is prepare's last write) and says a panel that does not show; the on-demand read is the carried topic/panel-power-mode-debugfs @ 48fd46906737 (decision 2026-12-23-the-panel-s-on-demand-power-mode-read-is-a), file /sys/kernel/debug/dri/N/DSI-1/panel/power_mode, one line 'panel=prepared|unprepared rc=N power_mode=0xNN|unread'. Tag int/walleye/ufs-off-panel-series/v7.3/5, published. Image display-panel-power-mode a76e7d74 (control display-panel-series-defconfig), twice equal, ensured from its recipe (research walleye-panel-power-mode-image-built). Host check: cargo run --manifest-path procedures/steps/Cargo.toml --example panel_holds_power_mode_read -- IMAGE passes it and fails the control. The glass read asks the file in every reading (signs panel_prepared, panel_power_mode, panel_display_on, panel_sleep_out). THE TRY, unattended, from RAM, nothing flashed: WALLEYE_BOOT_IMAGE=display-panel-power-mode procedures/glass-read-on-the-pixel-2.rs. OUTCOMES: if lit says panel_power_mode with display_on 1 and sleep_out 1 (stock Android said 0x9c), the panel's own answer is a sign and the item is done; if it says rc=-110 or another errno (not known yet, with the return code), DSI reads do not return on our host: recorded as such, the log's 'Failed to read the power mode' and any dsi_err_worker line kept, and the read path is the next research; if the file is missing, the image is not the one built here; if the image does not come up as its control did (display-boot-clean), the read in prepare is the first suspect: the control image is the comparison. Blanked is expected to say panel_prepared 0 (read in source, not measured). GO 1 (walleye coordinator, 2026-12-23): run THE TRY once, as written, with its outcomes as written. Conditions, all measured by the keeper: the lease free (lpoco lab keeper status); the Pixel 2 FA81N1A00790 on Android slot b, battery at or above 3700 mV; surya's way-back archive at /data/local/tmp/surya-way-back/ sums f1a46ab7... before and after; the dry run lists all modules of the image's own /display-modules.list before the boot, else stop with nothing judged. Nothing flashed, no slot state written, no erase. Outcomes are placed as the note names them; an outcome none names is recorded as not known yet with its readings, and the keeper stops there. The way back ends in Android slot b. Walleye's coordinator tells surya's 'run starts' and 'run ended'.

About
: walleye-display-s6e3fa5

Opened
: 2026-12-23

Needs
: phone

Proof
: WALLEYE_BOOT_IMAGE=display-panel-power-mode procedures/glass-read-on-the-pixel-2.rs: the lit readings say panel_power_mode with panel_display_on 1 and panel_sleep_out 1 (host half passed 2026-12-23: panel_holds_power_mode_read on image a76e7d74)

Rank
: 7


<a id="walleye-keeps-surya-way-back-copy"></a>
### The Pixel 2's /data holds a second copy of surya's way back (stock image and two U-Boot images), its sha256 read back from the phone, kept whole over a restart

Status
: done

Note
: Run 50 (research walleye-way-back-copy), go 1 used by run 50, ended 2026-12-23T16:55+01:00: outcome (a). The copy is at /data/local/tmp/surya-way-back/surya-way-back.tar.zst on the Pixel 2, 688858621 bytes, sha256 f1a46ab7ae5697d3ddcbd2eeeef0c63cfbfcdf7e3d4a7cccda968f2fddb0d98d read on the phone before and after one Android restart (slot b both times). walleye's row is research walleye-way-back-copy. Left: surya-lab's row (the coordinator's to send), then done. No further phone step. Done 2026-12-23: run 50 (#2143, research walleye-way-back-copy), outcome (a); surya-lab's row is on its main (research surya-way-back-two-places, item surya-stock-image-second-copy done). The rule: decision 2026-12-23-walleye-userdata-holds-surya-way-back-tell-surya-before-a-wipe.

Waits
: surya-lab's row naming the copy's path and sum: the walleye coordinator sends both to surya's coordinator; the phone's half is proven by run 50

About
: walleye-bootimage

Opened
: 2026-12-23

Needs
: phone

Proof
: the sha256 read on the phone equals f1a46ab7... before and after one Android restart; a row in google-walleye-lab and in surya-lab names the copy's path and sum

Rank
: 12


<a id="walleye-image-install-migration"></a>
### walleye moves its held osfact, lpoco-bringup and lpoco-lab edges to image-install v0.1.0, as one migration of its own, after the cleanup groups that touch the procedures' install calls

Status
: open

Note
: MIGRATED ON THE HOST 2026-12-23 (walleye-builder), research walleye-image-install-migrated: pins osfact 0.61.0, lpoco-bringup and lpoco-lab 0.65.1 (rhizoid's bumps), image-install 0.1.0 declared by bin/install-image-install.sh (no rhizoid edge yet: orchestration's graph); the install calls moved by lab-tools' table; device.toml as it was. Shown: 8b06d486 packs byte-equal from its kept packages; the plans are byte-equal; the dry runs of the proven and charger plans equal the old ones; modem-boot (modem-radio) lists the same 34 steps, the slot fall-back the same 12. LEFT: one keeper run from RAM, nothing written, under the coordinator's go. Beside it, on main too: walleye-proven-image fails 1 of 12 on the real pack (its reviewed dry-run text lacks the started_slot line).

Blocked by
: walleye-lab-cleanup

About
: walleye-bootimage

Opened
: 2026-12-23

Needs
: phone

Proof
: one keeper run from RAM, nothing written, passes on the migrated pins (host half shown 2026-12-23: research walleye-image-install-migrated)

Rank
: 10


<a id="walleye-rendered-pages-marked-generated"></a>
### walleye's .gitattributes marks exactly the pages its render writes as linguist-generated, and a check holds the marks equal to what the render writes, so land settles them by main's side

Status
: open

Note
: From orchestration 2026-12-23: land 0.3.128 settles files marked linguist-generated (or merge=binary) in a rebase by main's side, then runs make land-regen. Walleye's backlog landings were refused again and again today on the rendered docs/backlog.md (#2117 five times, #2115, #2130, #2125), never on data. Mark in walleye's own .gitattributes exactly the pages the render writes - never a blanket docs/**, since hand-written pages live there too; add a land-regen target; add a check that the marks equal what the render writes (docs' way: RENDERED in its Makefile, compared by make verify with .gitattributes). Data conflicts stay visible: no union merge. The host's land moves to 0.3.128 through lab-machine.

About
: walleye-bootimage

Opened
: 2026-12-23

Needs
: build

Proof
: make verify fails on a made-up page marked but not rendered, and on a rendered page not marked; two backlog landings made at once both land, the second rebased by land with docs/ settled from main's side and regenerated

Rank
: 8


<a id="walleye-open-items-name-what-exists-check"></a>
### A CI check refuses a landing that leaves an open item naming a device.toml table or a file the landing removes

Status
: open

Note
: From the Top 2026-12-23: the cleanup removed things open items still named - display-panel-series-defconfig (the glass known case's image), walleye-ufs-on, ufs-root, touch-defconfig, alpine-rootfs, two procedures, build/initramfs/selftest.sh, tools/walleye-rootfs - found by the Top's check run backwards (87 tables, 63 files). An item naming what no longer exists is a trap for whoever takes it. The check: for each [images.*], [procedures.*], [kernel_builds.*] table and each tracked path the change removes (git diff --name-status against the base, and the tables gone from device.toml), search the open items' title, note, proof and waits; refuse with each item and name found. Rust, not shell (practice 21), beside the lab's other CI tools; if exact names give false hits, the check names them and a short allow list with reasons holds them. Until it lands, each cleanup landing prints those items (the cleanup builder does it by hand).

About
: walleye-bootimage

Opened
: 2026-12-23

Needs
: build

Proof
: the check refuses a made-up change removing a table an open item names, passes one where the item is rewritten in the same change, and runs in CI on every PR

Rank
: 8


<a id="walleye-module-count-from-the-image"></a>
### A procedure checks the modules an image loads against the image's own list, not a count kept beside it; the dry run compares them before anything boots

Status
: done

Note
: Done 2026-12-23 (builder/walleye-module-count-from-image): display-smmu-on, osfact-display-nfc, glass-read and its rehearsal expect the image's own /display-modules.list (research walleye-module-list-read-from-image). Proof: cargo test in procedures/steps (15-module image expects 15; a list naming a module the ramdisk lacks is refused), CI's attended-tries refuses a made mismatch in a dry run, no modules or modules_of_ key in device.toml and no count in Settings. git grep still finds modules_of_ in the past manifests under tests/fixtures/device-toml and in the records' history, kept as captured. The glass read known case (run 51) can be run again: its dry run with WALLEYE_BOOT_IMAGE=display-panel-series-defconfig expects 15.

About
: walleye-bootimage

Opened
: 2026-12-23

Needs
: build

Proof
: host tests: a procedure on an image whose ramdisk lists 15 modules expects 15 with no number in any table; a made-up mismatch is refused by the dry run before the boot; git grep finds no modules_of_ key and no module count in Settings

Rank
: 7


<a id="walleye-glass-read-settles-the-crc"></a>
### The glass read settles its CRC sign: why the CRC gives no line after unblank, and whether it changes with the picture

Status
: open

Note
: From run 52 (#2162, research walleye-glass-known-case-run-52), the glass read's known case: L1 (59 vsync/s lit, twice), B1 as far as read (the counter stood at 463 while blanked; the blanked window was 0.09 s), E 0 of every kind - but C is not settled: the CRC was stable while lit (95 lines, one value), gave no line in 5 s after unblank, the open during blank gave EIO, and the picture never changed, so C1 (changes with the picture) was not tried. Read first (dpu debugfs crc, what an unblank does to the CRC source), then a procedure change if needed: the read draws a second picture (a fb0 write) and reads the CRC again, so C1 or C2 is told. Also from run 52: fb0/blank read 4 while lit before any write; pstore empty again; the run's kept reading files become the procedure's fixtures in place of the fakes.

About
: walleye-display-s6e3fa5

Opened
: 2026-12-23

Needs
: research

Proof
: a research row naming why the CRC goes silent after unblank, and a run (or the reading of the source) telling C1 from C2; the procedure's fixtures are run 52's readings

Rank
: 12


<a id="walleye-cleanup-checks-not-replaced"></a>
### Each check the cleanup removed with nothing in its place is either replaced where a kept thing needs it, or named as not needed with why

Status
: open

Note
: From the cleanup's end (b-w-lc2 2026-12-23): no longer run - dtb-crossover-reverse's 's1 stub changes no property' (landing 3; the stub is still checked on every image's dtb); tests/host/dtb-overlay-stub-refs.sh (7, no caller); nothing checks build/initramfs-osfact-nfc/init equals the slpi init (9); step claim boot-image-packs no longer judges header offsets, size and dt ids; no open item reads CARDRESET or the watchdog's bootstatus; display-boot-clean.sh is run on the phone by no procedure (8; the glass read covers the display). Also found: tests/host/osfact-display-ramdisk.sh fails on walleye-build/osfact-display/parts' ramdisk, before and after the cleanup; touch-axes.sh, charger-online.sh and parts/lab/health.toml still mention the removed procedure's 700-character limit (packed into the root: at the next repack). For each: replace in the kept procedure or check that needs it, or record not needed with the reason.

About
: walleye-bootimage

Opened
: 2026-12-23

Needs
: build

Proof
: each listed check is replaced by a named check that runs (CI or a procedure), or recorded as not needed with its reason; osfact-display-ramdisk.sh passes or its image is named as not kept

Rank
: 12


<a id="walleye-proven-5-charger"></a>
### proven/5 is proven-4 plus the charger check alone: the root 50fa1f0a (pack-charger-kept, run 47) named the newest proven composition

Status
: open

Note
: Piece 3 of docs decision 2026-12-23-one-lab-layout-and-the-flow-to-the-default (design research/bringup/2026-12-23/one-flow-and-lab-layout.md; its section 13, the Top's reading, wins where they differ): one change per proven step. After walleye-image-install-migration lands. The charger root 50fa1f0a is proven-4's root plus charger-online.sh, packed byte-for-byte from its kept packages, passed on the phone in run 47. Proven/5 takes it whole with proven-4's kernel; proven/6 is the modem, proven/7 the glass read.

About
: walleye-bootimage

Opened
: 2026-12-23

Needs
: build

Proof
: [images.proven-5] declared with proven-4's kernel and root 50fa1f0a, its image built twice equal; one keeper run from memory, nothing written: every proven-4 check and charger-online pass in one health report, the way back to Android slot b

Rank
: 11


<a id="walleye-proven-6-modem"></a>
### proven/6 is proven/5 plus the modem: topic/walleye-modem and topic/htc-radio-smem, parts/modem.toml, a boot-time service that sets it online

Status
: open

Note
: Piece 3 of docs decision 2026-12-23-one-lab-layout-and-the-flow-to-the-default (design research/bringup/2026-12-23/one-flow-and-lab-layout.md; its section 13, the Top's reading, wins where they differ), after walleye-proven-5-charger. Kernel: [lists.proven] plus the two topics, never assembled with display, touch and UFS yet; modules kept (walleye-proven-kernel-keeps-modules). Root: the modem userland as packages or a part (rmtfs v1.3 with fsg_oem, tqftpserv eb4b9a0 or later, diag-router, qrtr-tools, no userspace qrtr-ns, firmware from the phone's own partitions), and a boot-time service setting low-power then online, which runs 46 did from a procedure step (ModemManager never enables a sim-missing modem; walleye-modemmanager-reads-mode-5). Builds on walleye-modem-on-composed-base.

About
: walleye-bootimage

Opened
: 2026-12-23

Needs
: build

Proof
: one keeper run from memory, nothing written: every proven/5 check plus modem-up.sh pass in one report, the modem online without a host step, the way back to Android slot b

Rank
: 13


<a id="walleye-proven-7-glass-health"></a>
### proven/7 is proven/6 plus the glass read as a health check on the phone: vsync rate and DSI/underrun errors from debugfs while lit

Status
: open

Note
: Piece 3 of docs decision 2026-12-23-one-lab-layout-and-the-flow-to-the-default (design research/bringup/2026-12-23/one-flow-and-lab-layout.md; its section 13, the Top's reading, wins where they differ), after walleye-proven-6-modem. The glass read is proven as a host procedure (run 52, #2162); as a health check it reads the encoder's vsync rate and the error counts in the root itself, with debugfs mounted. Later the panel's 0x0A in our driver (walleye-panel-power-mode-read); the CRC sign stays with walleye-glass-read-settles-the-crc.

About
: walleye-display-s6e3fa5

Opened
: 2026-12-23

Needs
: build

Proof
: a tests/health/base check reads TE about 60/s and 0 DSI and underrun errors on the phone; one keeper run from memory passes it with every proven/6 check

Rank
: 14


<a id="walleye-fastboot-boot-touches-slot-state"></a>
### Does fastboot boot touch slot state on the Pixel 2? It must not mark N's slot before walleye's first write

Status
: done

Note
: Answered by research fastboot-boot-slot-state and decision 2026-12-23-ram-boot-leaves-marks-refused-image-does-not: a RAM boot that starts changes no flag (22 kept pairs); a refused image marked the current slot unbootable once; no read run needed. Follow-up: walleye-ram-boot-slot-rules.

About
: walleye-bootimage

Opened
: 2026-12-23

Needs
: research

Proof
: a research row: getvar slot-* read before and after a fastboot boot (from kept records, or one keeper read run writing nothing), saying whether any changes, with the source

Rank
: 12


<a id="walleye-images-read-by-nothing-go"></a>
### The 6 images in device.toml read by nothing live go first; the others as the lab-layout design's section 3 sorts them, only where work touches device.toml

Status
: open

Note
: From docs decision 2026-12-23-one-lab-layout-and-the-flow-to-the-default (design research/bringup/2026-12-23/one-flow-and-lab-layout.md; its section 13, the Top's reading, wins where they differ). The design names the six; take its list. device-template comes after Sunday.

About
: walleye-bootimage

Opened
: 2026-12-23

Needs
: build

Proof
: the six [images.*] tables are out of device.toml, CI green, the three dry runs pass, 8b06d486 byte-equal

Rank
: 15


<a id="walleye-ram-boot-slot-rules"></a>
### The flow holds the two slot rules of a RAM boot: none while the current slot is unmarked, and a current slot found unbootable after one is a named outcome with its way back

Status
: open

Note
: From decision 2026-12-23-ram-boot-leaves-marks-refused-image-does-not (research fastboot-boot-slot-state). Today every procedure stops on any flag difference; nothing refuses a RAM boot when fastboot says the current slot is not successful, and the 2026-11-17 outcome (current slot unbootable, the other slot current) has no name or way back in a plan. Where it lives (walleye's steps crate, or osfact's RAM-boot plan for both phones) is the coordinator's to route: the rule is the same on surya if its bootloader has slots. Fixtures: research/walleye-first-fastboot-boot/2026-11-17-on-b/getvar-before.txt (after) and research/google-walleye/2026-11-17/getvar-all.txt (before).

About
: walleye-bootimage

Opened
: 2026-12-23

Needs
: build

Proof
: a host test in the owner's crate: with the 2026-11-17 readings as fixtures the after-read names the outcome 'current slot marked unbootable by a refused image'; with current slot not successful the plan refuses to send a RAM boot

Rank
: 13
