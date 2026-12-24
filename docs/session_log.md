<!-- Generated from data/ by tad. Do not edit by hand. -->

# Session Log

<a id="2026-11-17-device-base"></a>
### The device base, from device-template

Entry date
: 2026-11-17

Done
: google-walleye-lab gets its own open tad base from linux-phone-oco/device-template (#4, #5): tables.toml, idealkb.toml (0.9.1), devicebase.toml (parts = 1), generic, records/, queries/, Makefile, bin/install-tad.sh and install-ikb.sh, the tad CI; AGENTS.md and oco.toml now point recording here. device.toml is unchanged (devlab's). Rows of this lane move here from docs next, under the keeper lease (docs decision 2026-11-17-commons-and-device-bases).

Considered
: Recording this in docs as before; the base is the place from now on, so its first row is its own making.

---


<a id="2026-11-17-the-first-walleye-images-built"></a>
### The first walleye images built

Entry date
: 2026-11-17

Done
: Built v7.3 + own msm8998-google-walleye.dts (clang, defconfig + fragment), a busybox gadget initramfs with a QEMU x86_64 self-test, and two v0 boot images (taimen and Lineage offset sets) with a counting check; all through oco-agent jobs, nothing touched the phone. Lab PR 3. Images and SHA256SUMS in ~/Projects/walleye-build/images; reproduce with build/build-all.sh.

Considered
: qemu-system-aarch64 for the initramfs proof (not installed; installing is a change to the lab machine); porthole's cmdline pieces qcom_wdt.arm_on_probe and watchdog.open_timeout (they need porthole's patches, mainline ignores them).

Rejected
: a new kernel clone (reused surya's shared clone as a worktree, as surya does); python for the boot image check (shell + mkbootimg/unpack_bootimg/fdtget)

About
: walleye-kernel-dts

---


<a id="2026-11-17-walleye-builder-stock-ids"></a>
### Stock boot.img read; variants e and f built

Entry date
: 2026-11-17

Done
: Downloaded LineageOS walleye boot.img and dtbo.img (the author's word, decision walleye-control-image-download), verified sha256, unpacked on the host, read header and dtb ids (research walleye-stock-ids-recorded). Built e and f; check-bootimg counts 20 ok for each of a-f (lab PR 6).

Considered
: Building f with the stock board-id/pmic-id as asked: none exist in the stock dtb; chose qcom,board-id <8 0> from its qcom,mtp compatible, no pmic-id, labelled a guess.

Rejected
: qcom,board-id from the dtbo table id 0x1bc: Google's overlay id, not a Qualcomm platform id. Changing the os word: a was the only silent OKAY.

About
: walleye-loaderror-stock-ids

---


<a id="2026-11-17-1900-walleye-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-17

Done
: Control, e and f tried on slot b by fastboot boot: all Load Error, flags unchanged. Phone in fastboot, slot b current and good, a untouched reserve, stock Android unchanged, nothing written.

Considered
: next: the author's word on a dtbo stub (a write) or on slot a flags; nothing more to try from the host side without it

---


<a id="2026-11-17-walleye-how-the-phone-stands-2"></a>
### How walleye stands

Entry date
: 2026-11-17

Done
: Control boot.img refused with Load Error on slot a too (slot state is not the cause); phone back on slot b via set-active, both slots bootable (retry 1 each), fastboot reachable, nothing written; lease released

Considered
: next: walleye-boot-refused-why - remaining causes need a dtbo/vbmeta write (walleye-loaderror-dtbo-stub waits on the author's word); never repeat the slot-a control

---


<a id="2026-11-17-walleye-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-17

Done
: First state restored and control accepted; phone in fastboot, unlocked, slot a active and successful, b untouched (retry 1); nothing flashed

Considered
: next: walleye-own-images-first-state (our image e, then b, by fastboot boot from this state); lease released

---


<a id="2026-11-17-walleye-images-g-h-i"></a>
### Images g, h, i: the gadget at 172.16.43.1

Entry date
: 2026-11-17

Done
: build-initramfs.sh takes NET (default 42: files used as they are, so a-f stay byte for byte; 43 rewrites 172.16.42 to 172.16.43 and ECM MAC byte 2a to 2b into WORK_DIR/net43). Built g=e, h=b, i=f; check-bootimg counts the address in /init and the lease; selftest PASS at NET 42 and 43. sha256 g cc3cc1af..., h 3090bbcd..., i 5fdcd4ca...; images/SHA256SUMS and DIFFERENCES.txt updated.

Considered
: Editing init in place to 43; an address file inside the ramdisk

Rejected
: Both: they change the a-f ramdisk bytes while a keeper is trying e and b

About
: walleye-initramfs-usb-gadget

---


<a id="2026-11-17-builder-vendor-gadget2-image"></a>
### Builder: vendor-gadget2 image

Entry date
: 2026-11-17

Done
: Found the panic cause in the stock kernel's config, built an xz ramdisk + init for the vendor kernel, vendor-gadget2.img (control with only the ramdisk swapped, AVB footer), 10 checks ok, landed google-walleye-lab PR 12, queued the try.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-17-2030-walleye-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-17

Done
: s0n (no footer) tried from the healthy state: left fastboot, off USB like s0; the phone is OFF USB and needs a hand power hold (Power 10-30 s), then boots Android on a (a active+successful); nothing flashed

Considered
: next: after the hand reset, the parts bisect (s2 kernel, s3 dtb) one at a time; the footer is ruled out

---


<a id="2026-11-17-walleye-vendor-gadget3"></a>
### vendor-gadget3 built

Entry date
: 2026-11-17

Done
: vendor-gadget3.img: vendor-gadget2 with only /init changed (early kmsg marker, 240 s self-reboot timer cancelled by /tmp/hold, reboot -f then sysrq b). Checked the stock config: MAGIC_SYSRQ=y, enable mask 0x1, PSTORE_RAM y. 14 checks ok incl. ramdisk equal to gadget2's apart from /init. Landed google-walleye-lab 0f14a92. Try queued.

Considered
: timer in the telnet shell only (dies with no shell); a watchdog (none known in the vendor config)

Rejected
: putting the timer after the gadget setup: a failed gadget would then never return

About
: walleye-first-fastboot-boot

---


<a id="2026-11-17-2035-walleye-gadget3-try"></a>
### vendor-gadget3 tried twice from the first state: kernel_panic, back on a, gadget not shown

Entry date
: 2026-11-17

Done
: devlab fastboot boot now vendor-gadget3.img (sha 608afa37...) from the first state (a current+successful, b unbootable, retry 1), twice. Try 1: left fastboot after 12 s, Android on a after 107 s. Try 2 (gadget-up watcher and lsusb log running): left after 12 s, Android on a after 76 s. ro.boot.bootreason=kernel_panic after both; no 240 s timer reboot. walleye-gadget-up not passed: its watcher output was lost when my cleanup killed the shell, so no pass is claimed; the lsusb log shows 18d1:d001 fastboot-class devices at 20:33:41-20:34:41 (strings not read: not known yet whether ours). After: a active, Android booted (sys.boot_completed 1). Nothing flashed.

Considered
: next: a third try with the watcher kept alive (GADGET_WAIT=120, own job, output to a file) and the d001 device serial/product read at once; panic cause unseen - a deeper question if a clean watcher also shows nothing.

---


<a id="2026-11-17-rows-moved-from-docs"></a>
### Walleye's rows moved here from docs

Entry date
: 2026-11-17

Done
: Under the lease orchestration-move: 41 backlog items (device google-walleye or project google-walleye-lab, lab-tools' own items stay in docs), 20 research, 7 decisions, 10 log entries and their research/ material, replayed from docs through this base's records; 21 parts seeded from docs' support_status of google-walleye (all unknown). Kept as they were, except: an about naming the device or a docs subject (android-reference) is left empty (the base is the device's; across bases: docs about-across-bases); six decision ids gain their date (2026-11-17-...) as this base's ids require. Added queries/lane-next.sql (--needs phone|research|build) for the research and build launchers. From now on walleye records here, through ikb; docs keeps what helps every device.

Considered
: Moving lab-tools' items with device google-walleye too: they are the conveyor's, helping every device.

---


<a id="2026-11-17-2055-walleye-gadget3-third-try"></a>
### vendor-gadget3 third try: panic before the gadget

Entry date
: 2026-11-17

Done
: Took the lease, watcher first (own job, 130 s), fastboot boot of vendor-gadget3 from the first state; read the result; phone back on Android a, fastboot reachable, slot a good.

Considered
: next: a builder makes a kmsg-only init image (separates ramdisk unpack from gadget bring-up)

About
: walleye-first-fastboot-boot

---


<a id="2026-11-17-walleye-vendor-gadget4"></a>
### vendor-gadget4 built

Entry date
: 2026-11-17

Done
: vendor-gadget4.img: the control with only the ramdisk swapped, an idle init (kmsg marker, proc, alive markers, reboot -f at 120 s, sysrq b fallback; no gadget). 14 checks ok, AVB verifies, size 33554432. sha256 vendor-gadget4.img db23f804a975d4077568cba458814a8af834846a59b2f8d90662ec21e6abbf1b; initramfs-vendor4.cpio.xz 0900a9db50731a4b0fb9e0a9428e3f91e4d8b993a69178d4605b480f9d09bcd4 (in ~/Projects/walleye-build/images, SHA256SUMS). Expected: a panic at ~75 s means not our gadget; a return at ~120 s means the gadget bring-up panics.

Considered
: alive markers every 30 s (pstore/console trail if it panics)

Rejected
: mounting configfs/pstore in the idle init: it would blur the split

About
: walleye-first-fastboot-boot

---


<a id="2026-11-17-2105-walleye-how-the-phone-stands-3"></a>
### gadget4 try: the panic is the gadget bring-up

Entry date
: 2026-11-17

Done
: Took the lease; from the first state fastboot boot of vendor-gadget4.img: left fastboot 15 s, back on Android a at 156 s, bootreason reboot, boot_completed 1. Left in fastboot, slot a active and successful, b unbootable retry 1 (unchanged); nothing flashed.

Considered
: next: split the gadget bring-up of gadget3 into steps (configfs, functions, UDC bind), a try for each

About
: walleye-first-fastboot-boot

---


<a id="2026-11-17-walleye-vendor-gadget5"></a>
### vendor-gadget5a/b/c built

Entry date
: 2026-11-17

Done
: Three images for the gadget bring-up bisect, each the control with only the ramdisk swapped, gadget4's init (kmsg marker, 30 s alive markers, reboot -f at 120 s, sysrq b) plus one step: 5a configfs + gadget dir (ids, strings); 5b + ncm function and config symlink; 5c + UDC bind, usb0 172.16.43.1, telnetd. build/build-vendor-gadget5.sh: 14 checks each, all ok, AVB verifies, size 33554432, ramdisk differs from gadget4's only in /init. Files in ~/Projects/walleye-build/images, SHA256SUMS. sha256: vendor-gadget5a.img a89fc3d027fe50c7990d6ba6de13bd7976000d63a5d6dd7a6be92db60fd92a87; vendor-gadget5b.img 2e19c15c8ce00f0f24b2477f5a4617948b4e27a6e079832c49772548bffdc26e; vendor-gadget5c.img d09280cce8860a45c8c76701f319686b40948fa2d264341145255d6f31746662; initramfs-vendor5a.cpio.xz eeb644653738c001611363c6b7c8f542a96dbe4537b18cccbdea0880a101a81c; 5b 163c6ef6940e25b13e8dc89bee745459ec59588de6560866b0628f40b9734ad8; 5c 5a9f77fb0ff759b8e4e2218c9fc0d46506de5f15ad1e4d6b8d1f8fc003217073. Outcome table (tries from the first state, each in order a, b, c, stop at the first panic): panic = bootreason kernel_panic, back on Android a in ~75 s; no panic = phone returns by itself at ~120 s with bootreason reboot. First panic at 5a: configfs mount or gadget dir creation; at 5b: the ncm function or config; at 5c: the UDC bind (the dwc3 controller) or the network/telnetd part. 5c without a panic: the gadget is up and gadget-up.sh (read-only ping/telnet to 172.16.43.1) can pass during the 120 s. No hands expected in any outcome: the init returns by itself, a panic falls back by itself.

Considered
: one script for all three (a loop), one init file per step so each image's source is readable alone

Rejected
: a single image with a step chosen at run time (no way to pass it: the kernel command line is the control's and must stay)

About
: walleye-first-fastboot-boot

---


<a id="2026-11-17-2125-walleye-gadget-bisect"></a>
### Gadget bisect: 5b panics

Entry date
: 2026-11-17

Done
: Took the lease; tried vendor-gadget5a (no panic, back at 156 s) and 5b (kernel_panic, back at 75 s) from the first state on the active slot a as the earlier gadget tries did; stopped at the first panic. Phone left in fastboot, a active+successful, b unbootable retry 1 (unchanged), nothing flashed.

Considered
: next: builder splits 5b: mkdir ncm function only, then the config symlink; or acm/rndis instead of ncm

About
: walleye-first-fastboot-boot

---


<a id="2026-11-17-walleye-vendor-gadget5b-split"></a>
### vendor-gadget5b1..b4 built

Entry date
: 2026-11-17

Done
: Four images, each the control with only the ramdisk swapped, gadget5a's init plus one ncm step: b1 mkdir functions/ncm.usb0; b2 + dev_addr, host_addr; b3 + configs/c.1 and its string; b4 + symlink (= 5b). build/build-vendor-gadget5b.sh, 15 checks each ok (header = control's, kernel = control's, xz ramdisk, AVB verifies, 33554432 bytes, ramdisk differs from gadget4's only in /init, exact step parts). sha256: 5b1 a50624ada0e1c1a2 5b2 2d1bacd3056d28ba 5b3 95f5a5ec86925374 5b4 b923eeb243d3cb50 (full in images/SHA256SUMS). Closed walleye-kmsg-only-init: gadget4 was already built and tried.

Considered
: three images as the backlog said

Rejected
: Three images b1..b3 with config dir and symlink together: a panic in b3 would not say which of the two.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-17-walleye-vendor-gadget-n"></a>
### vendor-gadget-n1, n2 built

Entry date
: 2026-11-17

Done
: Two images, each the stock control with only the ramdisk swapped (xz), vendor-gadget5a's init plus the ncm step without any write to the function's settings (walleye-ncm-panic-why): n1 = 5b4 minus the dev_addr/host_addr writes (function, config with its string, symlink; no bind); n2 = n1 + UDC bind, ip link set usb0 address, telnetd on 172.16.43.1. build/build-vendor-gadget-n.sh, 17 checks each ok (header and kernel = control's, AVB verifies, 33554432 bytes, ramdisk differs from gadget4's only in /init, exact step parts, grep for dev_addr|host_addr|qmult|ifname finds none). All earlier images (a-i, gadget1-5c, 5b1-b4, s0-s3) byte for byte as before (sha256sum -c: 0 differ); rebuilt twice with the same hashes. Files in ~/Projects/walleye-build/images, in SHA256SUMS there. sha256: vendor-gadget-n1.img b2e96b420e566d35acc415e964690feed9ecf7d67d0fbcebc8dbe467c67793b2, vendor-gadget-n2.img b007d1e3b54c9da90ed8dc5cb44ee098c9c06776a3ffc39ea64d98a0e4282a31; ramdisks initramfs-vendor-n1.cpio.xz f64aa41a5bfcd792ebb6cf06d4b52257ede6c7e2b77c843d027102bbacdc128d, initramfs-vendor-n2.cpio.xz d10d20db747081618fc4d1e01c75524ed82405387a1620a1c48fdf2c170ccfa4.

Considered
: n2's bind is announced inside its if (not at a line start), so the check counts 4 announcements, not 5. The usb0 address is set by ip link (busybox has CONFIG_IP and FEATURE_IP_LINK); ifconfig hw ether is the fallback if ip is refused.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-17-2230-walleye-ncm-split"></a>
### ncm split: b2 panics

Entry date
: 2026-11-17

Done
: Took the lease; tried vendor-gadget5b1 (returns, reboot) and 5b2 (kernel_panic at 75 s) by fastboot boot from the first state; phone left in fastboot, a active, nothing flashed

Considered
: b3, b4 not tried (stop at the first panic); next: the noattr try with vendor-gadget-n1, n2

About
: walleye-first-fastboot-boot

---


<a id="2026-11-17-2240-walleye-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-17

Done
: Fastboot, unlocked, slot a active and successful, b unbootable retry 1; nothing flashed; ncm split done (b2 panics), lease released

Considered
: next: walleye-try-ncm-noattr (n1 then n2, from the first state: Android on a, then adb reboot bootloader)

About
: walleye-first-fastboot-boot

---


<a id="2026-11-17-2155-walleye-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-17

Done
: n1 returned; n2 enumerated with our strings and no panic; host cdc_ncm bind failed (MAC string not served). Fastboot, unlocked, slot a active+successful, b unbootable retry 1; nothing flashed; lease to be released

Considered
: next: walleye-gadget-host-bind (ecm / rndis images, builder), then ffs-helper if those fail

About
: walleye-first-fastboot-boot

---


<a id="2026-11-17-walleye-vendor-gadget-m1"></a>
### vendor-gadget-m1 built: the mass-storage log window

Entry date
: 2026-11-17

Done
: Built vendor-gadget-m1.img (the stock control's boot.img, only the ramdisk swapped; init-m1): a mass_storage gadget (functions/mass_storage.0, lun.0 ro=1 removable=1 cdrom=0 nofua=0, file = a 2 MiB file in the ramdisk), no ncm and no network, every lun attribute written only if it exists and each configfs step announced in kmsg first; every 5 s the first 64 KiB of the file is rewritten in place (beat, uname, cmdline, mounts, udc, dmesg tail; NUL padded); reboot -f at 180 s then sysrq b. build/build-vendor-gadget-m.sh: 22 checks ok. tests/host/massstorage-read.sh finds the LUN by our USB strings (sysfs), reads 64 KiB with O_DIRECT, prints the text, one pass/fail/skip line. sha256 vendor-gadget-m1.img a3cf08d388ab72c5e1532e7ae60c87c48e54524fda6ca2d9be7bf4aeb81f360a, initramfs-vendor-m1.cpio.xz dd59bce15a988dac7488b079deb6558fba2da24b620aa543ea4801f5ecfbc29e, in ~/Projects/walleye-build/images and its SHA256SUMS. Not measured yet: the host reader against a real LUN (the phone was not touched), whether this kernel exposes every lun attribute.

Considered
: Writing the window by dd in place with NUL padding (no stale tail) against rewriting the file whole (the LUN would be reopened).

Rejected
: An inquiry_string attribute to name the LUN: not in the brief's attribute list, the host finds the LUN by the usb strings instead.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-17-builder-vendor-gadget-n3-image"></a>
### Builder: vendor-gadget-n3 image (FunctionFS ACM console)

Entry date
: 2026-11-17

Done
: Built the static aarch64 helper build/ffs-acm/ffs-acm.c (descriptors V2 FS/HS/SS then strings to ep0, only then the UDC bind; one class 2/2/1 interface with 3 endpoints; pty shell bridged to ep2/ep3 by two forked pumps; setup requests for line coding answered, others stalled; no function attribute written), init build/initramfs-vendor5/init-n3 (functions/ffs.acm, devpts, functionfs mount, helper in the background, self-reboot at 180 s) and build/build-vendor-gadget-n3.sh (21 checks, all ok). Images in ~/Projects/walleye-build/images, added to SHA256SUMS: ffs-acm fea51dd8fc5057ced8ac358607210676612c68209edb4a86a61c64086fef1f04; initramfs-vendor-n3.cpio.xz 0be5a7f05f878a8be608a333d410a5619fc10940bd85cbe1635444a196337a9e; vendor-gadget-n3.img 6672eb844fb5435ebb336e33a0b59db069bc2e62a6e01f98d760f5646b1d214c. tests/host/ffs-acm-up.sh fails without the phone, as it must. Not run on the phone.

Considered
: CORRECTION (walleye-coordinator, 2026-11-17): the builder wrote here that the lab has no aarch64 Rust target - that is wrong. The lab has one: lpoco-health is built static for aarch64-unknown-linux-musl with the toolchain in ~/.local/share/devlab-cross (rustup + aarch64-linux-gnu-gcc as the linker; see lab-tools health/build.sh). The C helper of this image is therefore a PROBE only; before the helper is kept or reused it is rewritten in Rust (backlog walleye-ffs-helper-rust). The helper takes no arguments and reads no environment, every path is a constant, so there is nothing for argenv to declare. Threads: rejected for two fork pumps.

Rejected
: Mass-storage window in n3: n3 changes one thing (the channel) from n2. Not tested under qemu: FunctionFS needs a UDC.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-17-2155-walleye-m1-try"></a>
### m1 try: gadget enumerates as mass storage, the host cannot read it

Entry date
: 2026-11-17

Done
: Took the lease; fastboot booted vendor-gadget-m1 (sha a3cf08d3...) from the first state: left fastboot at 12 s, enumerated 1d6b:0104 with our strings at 18 s, no panic, class 08 interface up, phone returned by itself to Android on a. Read of the log window failed: no usb_storage module on the host for kernel 7.3.3 (modules dir has 7.3.4 and 6.18.60-lts). Phone put back in fastboot (adb reboot bootloader): a active+successful, b unbootable retry 1, unchanged; nothing flashed.

Considered
: next: the host loads usb_storage (reboot into 7.3.4 - a host change, not mine), then repeat the m1 try and read the window; or the FunctionFS ACM helper, which needs no host storage driver

About
: walleye-first-fastboot-boot

---


<a id="2026-11-17-2200-walleye-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-17

Done
: Phone in fastboot, unlocked; slot a active and successful, b unbootable retry 1 (unchanged); stock Android on a; nothing flashed. m1 enumerates as our mass-storage gadget with no panic; its log window is unread because the lab host has no usb_storage module for kernel 7.3.3.

Considered
: next: walleye-try-massstorage again once the host has usb_storage (reboot into 7.3.4), or the FunctionFS ACM helper

---


<a id="2026-11-17-2210-walleye-how-the-phone-stands-4"></a>
### How the phone stands

Entry date
: 2026-11-17

Done
: n3 tried once: enumerates 1d6b:0104 with ACM class interface after 18 s, no panic; host lacks cdc_acm for running kernel 7.3.3 so ffs-acm-up fails; phone back on Android a by self-reboot, now in fastboot, slot a good, nothing flashed

Considered
: next: reboot the lab host into 7.3.4 (host owner), then retry n3 and the ACM test

About
: walleye-first-fastboot-boot

---


<a id="2026-11-17-walleye-builder-n3r"></a>
### Builder: vendor-gadget-n3r (Rust FunctionFS ACM helper)

Entry date
: 2026-11-17

Done
: Rewrote the helper in Rust (build/ffs-acm-rs, libc crate, panic=abort, static musl, linked by aarch64-linux-gnu-gcc as lab-tools health/build.sh does): same steps as the C probe, descriptors and strings checked byte for byte against the probe's by a unit test (tests/c-probe-blobs.bin). build-vendor-gadget-n3r.sh makes vendor-gadget-n3r.img: n3 with only /bin/ffs-acm swapped (init byte for byte, checked against initramfs-vendor-n3); 21 checks ok; second build gave identical hashes. Hashes in images/SHA256SUMS. No arguments or environment read, so no argenv. Phone not touched.

Considered
: nix crate instead of libc: more code for the same fork/ioctl calls

Rejected
: Replacing n3's C helper: it stays as the probe; n3r is a separate image so the try can compare

About
: walleye-first-fastboot-boot

---


<a id="2026-11-17-2230-walleye-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-17

Done
: m1 tried once from the first state: runs, enumerates, usb-storage binds /dev/sda; host read refused (no disk group). Phone back in fastboot, unlocked, slot a active+successful, b unbootable retry 1; nothing flashed

Considered
: next: host read access then retry m1; rejected: changing host groups or using sudo myself (system setting, the author's)

---


<a id="2026-11-17-2245-walleye-overlay-stubs-build"></a>
### Overlay stubs build: s3o image

Entry date
: 2026-11-17

Done
: Generated the 130-stub compat dtsi from the dtbo entry 3 fixups, built our dtb with -@, host overlay-merge test passes, built image s3o (control + our new dtb) with checksums, queued the phone try.

Considered
: Stubs at the stock paths (would need a /soc node beside our soc@0); flat stubs under one parent node chosen: fdtoverlay and libufdt need only the symbol and a node.

Rejected
: Replacing s3 with the new dtb: s3's result stays reproducible, so the new image is s3o beside it.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-17-2310-walleye-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-17

Done
: s4 tried once: overlay symbols fix the s3 hang (left fastboot, Android a at 36 s, reboot). Phone in fastboot, unlocked, slot a active+successful, b unbootable retry 1; nothing flashed; lease released

Considered
: next: our kernel with the symbols dtb (vendor-gadget with s3o dtb); read why the stock kernel resets with our dtb

About
: walleye-first-fastboot-boot

---


<a id="2026-11-17-walleye-builder-mainline-light"></a>
### Builder: ml1 and ml2 images (first light of our mainline kernel)

Entry date
: 2026-11-17

Done
: Built v7.3 + walleye.config (+QCOM_WDT, MASS_STORAGE, RD_XZ) into out-ml; added the watchdog node to the dts, build/initramfs-mainline/init-ml, build/build-mainline-light.sh (32 checks, rebuild gives the same hashes) and tests/host/mainline-light-up.sh. Images in ~/Projects/walleye-build/images-ml: boot-ml1.img 41d8efc0c6e5c3ed3086e66f605c39ddc4a0bcb8a0e266a2cbbd010738cc636b, boot-ml2.img 63b2977f1f21c5de40b2c8efcbb0f033860ad5fae2c3ee9eca052f77f5979add, initramfs-mainline-light.cpio.xz 9feb844211c3e5b636b2481eb920d36cdf698eaf4441090574edd943a69b7e01 (SHA256SUMS beside them). Not run: the init under QEMU (syntax checked only), dtc W=1 on the new node. An early hang (before the watchdog opens) still needs the author's power hold.

Considered
: ml2 pack: raw Image in an lz4 frame (-9 -BI -B7) as build-bisect.sh does

About
: walleye-first-fastboot-boot

---


<a id="2026-11-17-walleye-keeper-ml-light"></a>
### ml1 and ml2 first-light tries

Entry date
: 2026-11-17

Done
: ml1 then ml2, each once from the first state; both fail the light test; phone back in fastboot, slot a current and successful, nothing written

Considered
: next: read ramoops (author unlock) or UART; watchdog node address check

About
: walleye-first-fastboot-boot

---


<a id="2026-11-17-walleye-how-the-phone-stands-ml"></a>
### How the phone stands

Entry date
: 2026-11-17

Done
: Phone in fastboot (FA81N1A00790), slot a current+successful, b unbootable retry 1; stock Android on a is what runs; no kernel kept

Considered
: next: panic read by ramoops or UART, decided by the walleye coordinator

About
: walleye-first-fastboot-boot

---


<a id="2026-11-17-walleye-builder-rust-ci"></a>
### Builder: Rust CI for ffs-acm-rs

Entry date
: 2026-11-17

Done
: Added a rust job to check.yml (fmt --check, clippy --all-targets -D warnings, test in build/ffs-acm-rs); all three pass on the lab first. Split walleye-code-hygiene-rust-ci: CI part done; C probe removal left open, blocked by walleye-ffs-rust-try because the coordinator's note says remove it only after n3r is tried and that try has not happened. No image built, nothing queued for the phone, phone not touched.

Considered
: removing the C probe now: n3 retry and n3r try are still open

Rejected
: Removing the C probe now: it would break the order the coordinator set

About
: walleye-first-fastboot-boot

---


<a id="2026-11-17-walleye-builder-ml3"></a>
### Builder: ml3, ramoops at the phone's own region

Entry date
: 2026-11-17

Done
: Moved the dts ramoops node to 0xa1100000 (2 MiB, record 0x80000, console 0x20000, no pmsg); rebuilt the dtb (build-kernel.sh, out-ml); build/build-ml3.sh made ~/Projects/walleye-build/images-ml3/boot-ml3.img with 10 checks ok: node by fdtget, old node gone, no carve-out overlap, PSTORE_CONSOLE and PSTORE_RAM =y, ramdisk and kernel bytes equal ml1's, only the dtb part differs. sha256 boot-ml3.img 5c2574706882f5c8f40b134bdf501e22c092093e494b5aad25efdabe4ba105c4; initramfs 9feb844211c3e5b636b2481eb920d36cdf698eaf4441090574edd943a69b7e01 (same as ml1); ml1 41d8efc0..., ml2 63b2977f... unchanged. Queued walleye-try-ml3-ramoops.

Considered
: A new kernel build dir: not needed, the kernel is unchanged and only the dtb is rebuilt.

Rejected
: Reading ramoops parameters from the phone: builders never touch it.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-17-walleye-keeper-m1-window"></a>
### m1 window read: lpoco-host acceptance passes

Entry date
: 2026-11-17

Done
: Took the lease; one m1 try from slot a; read the window on host 7.3.4 as the lab user (pass). Phone back in fastboot via adb reboot bootloader: a active+successful, b unbootable retry 1; nothing flashed.

Considered
: next: walleye-ffs-rust-try (n3r, ttyACM readable now); then ffs-helper-try n3 may close

About
: walleye-first-fastboot-boot

---


<a id="2026-11-17-walleye-how-the-phone-stands-m1"></a>
### How the phone stands

Entry date
: 2026-11-17

Done
: Phone in fastboot (FA81N1A00790), unlocked, slot a active+successful, b unbootable retry 1; stock Android on a; no kernel kept; nothing flashed. m1 window readable by the lab user; the vendor kernel runs our init.

Considered
: next: walleye-ffs-rust-try (n3r), then the vendor kernel's reserved-memory/ramoops facts for mainline

About
: walleye-first-fastboot-boot

---


<a id="2026-11-17-2340-walleye-ml3-try"></a>
### ml3 try: pstore empty

Entry date
: 2026-11-17

Done
: Took the lease; booted boot-ml3.img once from the first state (slot a, b unbootable by the first state, nothing flashed); no USB light; Android back on a after 72 s; adb root read /sys/fs/pstore (empty) and the ramoops parameters (0xa1100000, matches); wrote tests/host/ml3-ramoops-read.sh (fails); left the phone in fastboot on slot a, good, lease to release.

Considered
: Reading raw DDR at 0xa1100000 (no /dev/mem on this kernel); a ml4 with earlycon on the msm serial (blind without UART).

Rejected
: Re-trying ml3: the result is deterministic; ml1/ml2/ml3 all end alike.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-17-2330-walleye-ml4-build"></a>
### ml4 built

Entry date
: 2026-11-17

Done
: build/build-ml4.sh, build/initramfs-mainline/init-ml4, tests/host/ml4-bin-table.sh; images-ml4 with checksums; walleye-try-ml4 queued for the phone

Considered
: reusing build-mainline-light.sh (its checks assert ml1's init, so a separate script)

Rejected
: not petting the watchdog in the sleep: scores 6-7 would be cut by the 30 s reset and bins would saturate

About
: walleye-first-fastboot-boot

---


<a id="2026-11-17-2345-walleye-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-17

Done
: n3r tried once on slot b: gadget enumerates (1d6b:0104, walleye-first-boot) but cdc_acm refuses it: Zero length descriptor references (-22); ffs-acm-up fails. Phone fell back to Android by itself, rebooted to fastboot: unlocked, slot b active+successful, a good; nothing flashed; lease released

Considered
: next: n3r2 with CDC functional descriptors (header, call-mgmt, ACM) in the helper; amends walleye-ffs-acm-single-interface - asked of the coordinator

About
: walleye-first-fastboot-boot

---


<a id="2026-11-17-2350-walleye-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-17

Done
: ml4 tried twice from the first state (slot b, nothing flashed): back as Android at 75 s and 76 s, pstore empty. Phone in fastboot, unlocked, current slot b, a and b successful, lease walleye-keeper released at landing.

Considered
: next: tell score 7 from the watchdog (ml5 with a long score-independent sleep) - for the walleye coordinator

About
: walleye-first-fastboot-boot

---


<a id="2026-11-17-walleye-ml5-build"></a>
### ml5 built

Entry date
: 2026-11-17

Done
: build-ml5.sh, init-ml5a, init-ml5b, ml5-bin-table.sh; images in walleye-build/images-ml5 with SHA256SUMS; try walleye-try-ml5 queued

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-0010-walleye-ml5-try"></a>
### ml5 try: kernel never reaches init

Entry date
: 2026-11-17

Done
: Took the lease; booted ml5a twice (Android back after 75 s, 75 s) and ml5b twice (75 s, 78 s) by fastboot boot from slot b (both slots good, nothing flashed). ml5a base 75 s is the ~70 s bin: the mainline kernel never reached init, as ml1-ml3; ml5b - ml5a = 0 and 3 s, so no init ran. Phone left in fastboot, slot b active and successful, a successful; lease released.

Considered
: UART/earlycon before init; a vendor-kernel-side check, for the coordinator.

Rejected
: Re-trying ml5: four tries agree, deterministic.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-walleye-pk-build"></a>
### pk1 and pk2 built

Entry date
: 2026-11-17

Done
: build/pk-kernel.sh, build/build-pk.sh; images in walleye-build/images-pk with SHA256SUMS (research/walleye-first-fastboot-boot/2026-11-18-pk); try walleye-try-pk queued

Considered
: porthole's own cmdline and stub dtbo: not taken, to keep ml5a's image the only other difference

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-0030-walleye-pk-try"></a>
### pk1/pk2 try: kernel never reaches init

Entry date
: 2026-11-17

Done
: Booted pk1 twice then pk2 twice by fastboot boot from slot b (both slots good, nothing flashed). Android back after 75, 75, 75, 75 s: the ~70-78 s no-init bin, same as ml5a (75 s). porthole's v7.2.2+262-patch kernel (taimen/walleye dtb) does not reach init either; pk1 = pk2 so the dtb makes no difference. Returned to fastboot by adb reboot bootloader after each.

Considered
: Four tries agree, deterministic. Next for the coordinator: the failure is before init for every mainline kernel and both dtbs, so UART/earlycon or ramoops read (decision walleye-panic-read-order).

Rejected
: Re-trying pk1/pk2: four identical times

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-0035-walleye-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-17

Done
: Phone in fastboot, unlocked, slot b current, a and b both successful, retry 0; nothing flashed; lease released

Considered
: next: coordinator decides the no-init vector (ramoops read / UART) for the mainline kernels

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-walleye-nocon-build"></a>
### pk3 and ml6a built

Entry date
: 2026-11-18

Done
: build/build-nocon.sh; images in walleye-build/images-nocon with SHA256SUMS (research/walleye-first-fastboot-boot/2026-11-18-nocon); try walleye-try-no-earlycon queued

Considered
: keeping androidboot.console=ttyMSM0: it is a stock androidboot word, not a kernel console=, and the item says keep the stock androidboot pieces

Rejected
: building the images twice with different tools: one script on the recorded images keeps every other byte equal

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-1200-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-17

Done
: Ran the no-earlycon tries; phone in fastboot, unlocked, slot b current, a and b successful, retry 0; nothing flashed; lease to be released

Considered
: next: coordinator decides the log channel (ramoops read / UART) for pk3 vs ml6a

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-walleye-pk456-build"></a>
### pk4, pk5, pk6 built

Entry date
: 2026-11-17

Done
: build/build-pk456.sh: one swap each between pk3 and ml6a, no earlycon; 31 checks ok, rebuild identical; hashes in research/walleye-first-fastboot-boot/2026-11-18-pk456; try walleye-try-bisect-pk queued for the keeper

Considered
: Splitting each kernel blob at the dtb that ends it (as check-bisect.sh) and repacking with pk3's header and AVB props

Rejected
: Rebuilding the kernels or dtbs: the swap uses the recorded images' own bytes, so nothing else can differ

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-walleye-dtb-bisect-build"></a>
### d1..d6 built (our dtb bisect)

Entry date
: 2026-11-18

Done
: build/build-dtb-bisect.sh: six images, each pk4 with a node group removed from our dtb by fdtput; 90 checks ok, rebuild identical; hashes in research/walleye-first-fastboot-boot/2026-11-18-dtb-bisect; try walleye-try-dtb-bisect queued for the keeper

Considered
: Diffing the decompiled dtbs by path and property first, so each group is a node we have and porthole lacks or places differently

Rejected
: Removing spmi@800f000 as a group: the vendor dtbo overlay needs it, so that image would fail at the bootloader's merge and test nothing; adding our nodes to porthole's dtb (pk5 + group) in this round: removal from the dead dtb needs no kernel or dts rebuild and the reverse direction waits for a null result

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-walleye-pk5l-build"></a>
### pk5l built (first mainline userspace image)

Entry date
: 2026-11-18

Done
: build/build-pk5l.sh, init-pk5l, tests/host/mainline-acm-up.sh; 39 checks ok, rebuild identical; hashes in research/walleye-first-fastboot-boot/2026-11-18-pk5l; try walleye-try-pk5l queued rank 1

Considered
: One gadget config with both functions so a single bind gives console and window; petting the watchdog with a held-open fd 3 and a hold file to stay up

Rejected
: Two images (ACM only, window only): a failure of one function would then hide the other; a getty/login: a respawned ash on the tty is the least that answers

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-1700-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: pk5l tried twice from fastboot, no ACM, fell to Android both times (57 s, 42 s); phone in fastboot, slot b current, a and b successful, nothing flashed, stock kernel

Considered
: next: walleye-try-dtb-bisect (d1..d6); pk5l's init may not start at all, a console-less sign is the return time only

---


<a id="2026-11-18-walleye-pk5l2-build"></a>
### pk5l2 built (ramoops in the phone's own region)

Entry date
: 2026-11-18

Done
: build/build-pk5l2.sh: pk5l's kernel blob split, the dtb's ramoops node edited with fdtput to 0xa1100000/2 MiB (record 0x80000, console 0x20000, pmsg 0), reassembled with pk5l's ramdisk, header and footer; 20 checks ok, rebuild identical; try walleye-try-pk5l2 queued rank 1

Considered
: dtc round trip to rename the node to ramoops@a1100000

Rejected
: dtc dts round trip: it re-emits the whole dtb, so more than the ramoops node would change; fdtput keeps size and every other byte

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-1800-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: pk4 and d1..d6 twice each, all back as Android at 75 s; phone in fastboot, slot b current, a and b successful, nothing flashed, stock kernel; lease released

Considered
: next: research/build item to diff our dtb vs porthole's and build d7+

---


<a id="2026-11-18-walleye-taimen-walleye-build"></a>
### Overlay analysed, taimen-to-walleye images built

Entry date
: 2026-11-18

Done
: Merged the dtbo overlay into pk5's and our dtb and diffed: inert on ours beyond one i2c node. Diffed porthole's taimen and walleye dtbs: 15 nodes disabled, ~100 absent. Built w1..w5, wr, wa (399 checks, identical rebuild; programmer review fixed phandle check, header, stale sums).

Considered
: Overlay-label neutralizing images L1..Ln as the item said

Rejected
: L1..Ln: the analysis falsified their premise

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-2000-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: wa tried 3 times (42, 63, 63 s); phone in fastboot, slot b current, a and b successful, nothing flashed, stock kernel; lease released

Considered
: next: decide whether 63 s is a new return class (a ramoops read, or wa x2 more); then w1..w5, wr twice each as planned

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-2100-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: w1..w5, wr x2 each tried (42-63 s, all alive); phone in fastboot, slot b current, a and b successful, nothing flashed, stock kernel; lease released

Considered
: next: bisect properties between taimen dtb and pk2's dtb (not nodes)

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-walleye-property-bisect-build"></a>
### wp1..wp5 and wpa built (property bisect)

Entry date
: 2026-11-18

Done
: Diffed wa and pk2 property by property (phandles resolved): five groups, nothing in memory/reserved-memory/chosen/cpus/timer/psci. Built wp1..wp5, wpa with build/build-property-bisect.sh (68 checks ok, rebuild identical); queued walleye-try-property-bisect for the keeper

Considered
: wa vs pk2 differ in phandle numbering, node order and dtb size too; wpa tests whether any property matters. Mirror images from our dtb after the first results

Rejected
: Binary halves: five groups, singles are as cheap

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-2200-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: wpa x2 tried (60 s each, alive); phone in fastboot, slot b current, a and b successful, nothing flashed, stock kernel; lease released

Considered
: next: bisect phandle order and dtb size between taimen dtb and pk2's dtb (not properties)

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-walleye-pk5g-build"></a>
### g1..g3 built (mainline gadget staged on pk5)

Entry date
: 2026-11-18

Done
: build/build-pk5g.sh and init-pk5g: three images on pk5's kernel/dtb/header, ramdisks differing in /stage; 58 checks ok, rebuild identical; try walleye-try-pk5-stages queued

Considered
: three separate inits (rejected: one init + /stage keeps the diff to one file); 60 s holds so alive and dead are 30+ s apart

Rejected
: ACM and a shell loop in these steps: pk5l had them and ended early

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-2300-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: phone is gone from USB (no fastboot, no adb; devlab fastboot state: off or needs hands); pk5g stages g1..g3 (backlog walleye-try-pk5-stages) not started; nothing flashed, stock kernel, last known slot b current, a and b successful

Considered
: next: a hand power-cycle (or cable reseat) brings it back to Android/fastboot; then take walleye-try-pk5-stages

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-walleye-battery-watch-built"></a>
### walleye battery watch built

Entry date
: 2026-11-18

Done
: tests/host/battery-ok.sh (fastboot getvar battery-voltage or adb dumpsys battery; exit 1 below 3700 mV, skip when unread), tests/host/idle-android.sh (end state: Android booted, not in fastboot), tests/host/battery-selftest.sh (fake fastboot/adb, seen failing first, then pass); keeper rule added to AGENTS.md. Phone not touched.

Considered
: reading the phone for real in this run

Rejected
: reading the live phone now: builders never touch a phone; the selftest uses fake fastboot and adb

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-2330-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: g1,g2,g3 tried twice each (research walleye-pk5-stages-tried); phone back in Android on slot b (idle-android pass, battery 4377 mV), nothing flashed, stock kernel; lease released

Considered
: next: g3 never enumerated and g2 returns at 138 s; find what differs from expectation (UDC name, ordering, dtb usb node)

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-walleye-t1-build"></a>
### T1 image built

Entry date
: 2026-11-18

Done
: build/build-t1.sh, init-t1, tests/host/pstore-t1-read.sh; boot-t1.img built from pk5, queued for the keeper

Considered
: Basing T1 on pk5l2 (its ramdisk is the ACM gadget; pk5 is the alive base)

Rejected
: Basing on pk5l2: sysrq c gives a deliberate end only if the init ran, and pk5l never showed it

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-2345-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: walleye-try-pk5-stages was already done and recorded by an earlier keeper (2330, #114); I found the phone off USB, then in Android, read fastboot state (b current, a and b successful), and ran g1 x2 and g2 x1 again: same result, no 1d6b:0104. Phone in Android on b, nothing flashed, stock kernel, lease released

Considered
: next: walleye-pstore-t1-try says run only after a kernel has shown life; none has, so it is a turning point for the coordinator

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-0400-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: T1 tried on b (fastboot boot only, nothing flashed): back in Android after 159 s; battery 4384 mV/100% before. /sys/fs/pstore empty, no ramoops dir: our marker and panic text did not survive (cause B). Phone in Android on b, stock kernel, adb root, slots a and b good; lease released

Considered
: next: coordinator decides what follows cause B (pstore not retained across the sysrq c reset; another way to see the kernel's output)

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-walleye-t3-build"></a>
### T3 image built

Entry date
: 2026-11-18

Done
: build/build-t3.sh, init-t3, tests/host/pstore-t3-read.sh; boot-t3.img built from pk5, queued for the keeper (backlog walleye-pstore-t3-wdog-bite). Phone not touched.

Considered
: Setting the 10 s timeout with busybox watchdog -T and one ping (-t 3600); the dtb's timeout-sec 30 alone

Rejected
: Opening /dev/watchdog with 'exec 3>' in sh: leaves the default 30 s (dtb) and a failed open would end init; busybox watchdog has the ioctl for the timeout

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-2359-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: T3 tried once: pstore empty, back as Android on b at 42 s, nothing flashed, stock kernel, fastboot reachable (slots a,b successful)

Considered
: next: turning point for the coordinator - empty pstore after an alive kernel with an unpetted watchdog does not tell no-bite from lost region; needs UART or another witness of init before more tries

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-walleye-vf1-build"></a>
### vf1 built

Entry date
: 2026-11-18

Done
: Built vf1 (init-vf1, build-vendor-facts.sh, vendor-facts-read.sh, selftest), reviewed by the programmer subagent, fixed, queued walleye-try-vf1 for the keeper.

Considered
: Copying the raw /sys/firmware/fdt for dtc: rejected, it carries the properties we drop by name; the per-property copy is enough.

Rejected
: A tar of live /proc and debugfs paths (sizes read as 0).

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-0430-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: vf1 tried twice from the first state: gadget up, LUN readable, header empty both times; phone back as Android on b, stock kernel, flags a and b successful, fastboot reachable, nothing flashed; host on 7.3.4 with usb_storage

Considered
: next: turning point for the coordinator - a first-round marker written at once by the vf1 init (or the dump step read) so an empty header can be told from a dead init; meanwhile the queue's other items wait on the author (unlock, UART)

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-walleye-vf2-build"></a>
### vf2 built

Entry date
: 2026-11-18

Done
: init-vf2, build-vendor-facts-vf2.sh, reader and selftest extended; programmer review's five findings fixed; try queued

Considered
: a second 2 MiB window for the text (rejected: the LUN size cannot change after bind; one 8 MiB window with a 64 KiB text region)

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-0510-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: vf2 tried twice from the first state: init alive, steps run, beat ticks; phone left in fastboot on slot b, a and b successful, stock kernel, nothing flashed

Considered
: next: turning point for the coordinator - a poller that saves the whole 64 KiB text region every 2 s to files (not only the end) and fetches the blob the moment its header appears, since the phone leaves USB after ~45-60 s; reader's single-shot read is racy

---


<a id="2026-11-18-walleye-vf3-build"></a>
### vf3 built

Entry date
: 2026-11-18

Done
: init-vf3, build-vendor-facts-vf3.sh, vendor-facts-poll.sh and its selftest; programmer review's findings fixed; try queued

Considered
: appending with dd bs=1 seek bytes (rejected: slow; 4096-aligned rewrite of the last partial block instead); one nested dt/ directory tree in the poller (rejected: a block named dt/soc blocks dt/soc/spi; flat names with %)

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-2400-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: vf3 twice from the first state: no gadget ever, no blocks, back as Android at 78 s both times (dead-init class). Phone left in fastboot on slot b, flags a and b successful, stock kernel, nothing flashed, battery 4377 mV

Considered
: next: turning point for the coordinator - vf2 init was alive, vf3 (gadget first, then progressive dump) is not; diff vf2 vs vf3 init, find what kills it before the gadget bind

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-walleye-vf4-build"></a>
### vf4 built

Entry date
: 2026-11-18

Done
: init-vf4 (vf2's first 86 lines byte for byte to the bind, then vf3's progressive dump from byte 65536), build-vendor-facts-vf4.sh, poller parametrised (VF_MARK/VF_HEAD/VF_BLOCKS, steps.txt), vendor-facts-poll-selftest-vf4.sh; try queued

Considered
: Keeping vf2's blob code after the bind as dead code so the diff has additions only: rejected, the diff is checked as 'identical up to the bind, first hunk after it'. A second poller for vf4: rejected, one poller with a layout by environment.

Rejected
: Moving the gadget earlier again (vf3's order) before knowing whether the early bind killed it.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-0535-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: vf4 tried twice (poller first): no gadget, 0 blocks, empty beat log, back as Android at 78 s both; phone in Android on b, stock kernel, nothing flashed, fastboot reachable earlier (a and b successful)

Considered
: next: turning point for the coordinator - vf4 (vf2's first 86 lines + progressive dump) died like vf3 though vf2 lived: diff vf2 init vs vf4 init before the bind, or retry vf2 to see whether its 43 s gadget repeats; other queue items wait on the author (unlock, UART)

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-0610-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: vf control done: vf2 twice alive (gadget up, empty header), vf4 twice dead unwatched; phone back as Android on b, stock kernel, flags a and b successful, nothing flashed, fastboot reachable

Considered
: next: turning point for the coordinator - vf4 dies without the poller, so its progressive dump after the bind is the suspect; bisect the dump (vf4 with a vf2-like tail) or write a first-round marker at once

---


<a id="2026-11-18-walleye-vfx-build"></a>
### vfa..vfd built (one hardware source per image)

Entry date
: 2026-11-18

Done
: init-vfx (m1 plus one payload before the bind, chosen by /etc/walleye-vf), build-vendor-facts-vfx.sh (4 images, 23 checks each, rebuild identical), window-payload-read.sh and its selftest (18 ok); try queued as walleye-try-vfa

Considered
: Four init files: one init and a one-word file instead, so the four images differ in that file alone and the diff against m1 is one block. The beat in the window's last 4 KiB so a running init is told from a hung one without touching the payload. Header written first with no part, so a read that kills the kernel is told from a never-started init.

Rejected
: Keeping m1's 64 KiB text rewrite every 5 s: it would overwrite the payload. A tar or gzip of the payload, progressive appends and a poller: the dump after the bind is the suspect (vf3, vf4 dead).

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-0650-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: vfa twice, vfb, vfc once, vfd twice tried from the first state through devlab fastboot boot; phone is Android on slot b, stock kernel, a and b successful, nothing flashed, fastboot reachable; the live fdt, iomem, interrupts, cmdline and regulator summary are in the material path

Considered
: next: build mainline USB nodes from the vfa fdt (porthole/taimen dtb bisect can now be compared against the live walleye fdt); vfb's clk_summary needs a look at why the read fails (debugfs path); fix battery-ok.sh to time out while Android runs; queue's other items wait on the author (unlock, UART)

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-walleye-fdt-compare-build"></a>
### fdt compare and x1..xa built

Entry date
: 2026-11-18

Done
: Decompiled and normalized our, the alive, wpa and the running fdt; listed what ours lacks; built x1..x7 and xa with build-fdt-bisect.sh (114 checks, rebuild identical, programmer-reviewed); wrote the USB read of the running fdt; queued the try.

Considered
: A phandle-rewriting merge tool; splicing at source level.

Rejected
: Both: see the decision 2026-11-18-walleye-bisect-from-alive-by-fdtput.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-walleye-battery-ok-timeout-built"></a>
### battery-ok.sh timeout built

Entry date
: 2026-11-18

Done
: battery-ok.sh reads adb first, then fastboot, every call bounded (timeout -k 1 6); neither answers: skip, exit 2, 14 s worst. Selftest has hanging fake adb/fastboot. Programmer review: fixed exec bit, -k, missing timeout(1), selftest outer guard.

Rejected
: fastboot first: hangs the Android case the first 7 s for nothing; a longer timeout: keeps total under the 15 s bound

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-0700-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: fdt bisect x1..xa twice each from slot b: x1 and xa dead, others alive; phone back as Android on b, stock kernel, nothing flashed, fastboot reachable via adb reboot bootloader

Considered
: next: our dtb plus gpio-reserved-ranges <0 4>,<81 4>, try twice (alive expected); the earlier vf1 empty-header turning point may be this same cause

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-walleye-y-build"></a>
### y1 and y2 built (our dts with gpio-reserved-ranges)

Entry date
: 2026-11-18

Done
: Added &tlmm gpio-reserved-ranges <0 4>, <81 4> to our dts; build/build-y.sh builds boot-y1.img and boot-y2.img (49 checks, rebuild identical, hashes in the research material); programmer review; try queued as walleye-try-y.

Considered
: Taking the pshold/watchdog nodes along; rebuilding the whole kernel (only the dtb changes, Image.gz is ml6a's byte for byte).

Rejected
: Both, see decision 2026-11-18-walleye-our-dts-gets-gpio-reserved-only.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-0800-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: Tried y1 twice (alive, Android back 36 s) and y2 twice (gadget 1d6b:0104 at 18 s, ttyACM0): our dtb with gpio-reserved-ranges boots mainline to USB. Phone is Android on slot b, stock kernel, nothing flashed, fastboot reachable via adb reboot bootloader.

Considered
: next: read the ACM shell on y2 (dmesg, the facts the vendor dump was after); give mainline USB its nodes properly; consider restart@10ac000 and the apps watchdog from the fdt compare; upstream the gpio-reserved-ranges commit

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-1900-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: walleye-keeper wrote tests/host/mainline-shell-read.sh (reads y2's ttyACM: dmesg first, facts, device lists, touch /tmp/hold, redacted, saved outside git) and mainline-shell-selftest.sh (fake phone on a socat pty; 8 ok); host only, phone untouched: Android on slot b, stock kernel, nothing flashed, fastboot reachable via adb reboot bootloader. Item walleye-first-mainline-shell stays open: the real read needs a y2 try

Considered
: next: try y2 (our dtb + gpio-reserved-ranges) twice from slot b with WAIT=60 mainline-shell-read.sh running, then write the research row of what the dmesg shows

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-0830-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: Reader fixed (echo-matching marker, ANSI strip) and run on y2: first mainline dmesg read. Phone in fastboot, slot b current, a/b successful, stock kernel, nothing flashed.

Considered
: next: PMIC spmi reg nodes (pm8998/pmi8998), smmu timeout, then charger/display

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-walleye-research-bringup-order"></a>
### walleye-research: the bring-up order plan

Entry date
: 2026-11-18

Done
: Read the first mainline map, the vendor hardware inventory and the mainline path; checked public sources for the charger, fuel gauge, haptics, amps and panel; wrote the plan material, one research row, one decision and eleven queued items with proofs.

Considered
: UFS gated by the PMIC (the brief's guess) - the vendor tree puts its rails on the RPM, so no. Display first.

Rejected
: Queuing a phone try: the phone is off USB (walleye-phone-needs-hands); the first tries come from the builds.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-walleye-builder-pmic"></a>
### walleye builder: PMIC nodes, z1 built

Entry date
: 2026-11-18

Done
: walleye-pmic-spmi: dts includes pm8998/pmi8998, build-z.sh builds z1 (16 checks, rebuild identical), pmic-dmesg-check with selftest (12 ok; programmer review fixed the loose overlay filter, added 0-01 and the probe-failed line, the check says registered, not working), the reader also lists /sys/bus/spmi/devices; queued walleye-try-z for the keeper.

Considered
: Own pmic nodes named like the overlay's; zero-line proof.

Rejected
: See decision 2026-11-18-walleye-pmic-from-mainline-dtsi.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-0900-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: z1 tried once from slot b: alive, ttyACM0 up, reader denied the tty so the PMIC dmesg was not read; phone back as Android on b, stock kernel, nothing flashed, adb up, fastboot reachable on demand

Considered
: next: fix tty access for the keeper session (getfacl during the try; uaccess tag only reaches the seat user), then try z1 again with the reader waiting; coordinator to decide who fixes access (host prepare is lab-tools')

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-walleye-builder-dmesg-clean-z2"></a>
### walleye-builder: dmesg-clean, z2 built

Entry date
: 2026-11-18

Done
: Found the smmu -110 cause (gpucc =m, no modules), set it =y, rebuilt the kernel, built boot-z2.img with 19 checks, wrote dmesg-clean-check.sh and its selftest (seen failing on the first map), queued walleye-try-z2 for the keeper.

Considered
: Pointing the overlay's clock_gcc label at the real gcc by fdtput for the serial fault.

Rejected
: Putting all three fixes in one image: one change per image.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-0930-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: z1 tried twice from slot b with the reader: gadget and ttyACM0 up at 18 s, ACL held, shell silent; phone back as Android on slot b, stock kernel, nothing flashed, fastboot reachable via adb reboot bootloader; walleye-try-z back to open

Considered
: next: does y2's ttyACM0 answer at all (y2 once with the reader)? else read facts through the mass_storage window; walleye-try-z2 after

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-0945-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: y2 once then z1 once with the same reader: both silent (gadget 18 s, ttyACM0, no bytes); phone back as Android on slot b, stock kernel, nothing flashed, adb up, fastboot via adb reboot bootloader

Considered
: next: builder makes a banner init (ttyGS0 every 2 s, kmsg marker per step) on y2 first then z1; keeper reads with plain cat before any reader; control item walleye-try-y2-control done

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-walleye-builder-dmesg-clean-z3"></a>
### walleye-builder: dmesg-clean, z3 built

Entry date
: 2026-11-18

Done
: Read the first dmesg: the four phandle lines and the serial wait are one cause (the clock_gcc stub has no #clock-cells). Wrote tests/host/overlay-clock-gcc.sh (all four users; seen failing on z2's dtb), build/build-z3.sh (z2 + the clock_gcc symbol on the real gcc, 15 checks, rebuild identical, reviewed by the programmer agent and its findings fixed), queued walleye-try-z3.

Considered
: Pointing the symbol at gcc by fdtput after the compile; the shell being silent on the phone, so the try may learn nothing until the banner init exists.

Rejected
: Disabling overlay nodes; a fake #clock-cells on the stub; folding other fixes into z3.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-0950-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: y2 tried with the old reader: silent too, only the tty echo arrives; phone back as Android on slot b, stock kernel, nothing flashed, fastboot reachable via adb reboot bootloader

Considered
: next: banner init (builder) and a raw cat of ttyACM0; devlab suite/phone unavailable: no password file at ~/.config/devlab/google-walleye/password (not created)

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-walleye-builder-charger-c1"></a>
### walleye-builder: charger c1 built

Entry date
: 2026-11-18

Done
: Enabled pmi8998's charger and a simple-battery (2700 mAh, 4.4 V) in dt/, built the two drivers in, wrote build/build-c1.sh (z3 + new kernel + our dtb, 27 checks, rebuild identical), tests/host/charger-check.sh with its selftest, and one reader step that saves each power supply's type/online/voltage; queued the try.

Considered
: Building c1 on z3, which still waits for its own try (the silent shell): the charger try reads the same way, so both wait on the banner init and reader work.

Rejected
: Modules for the charger (the initramfs carries none); a fuel-gauge node now (capacity stays not known yet); changing the PMIC's JEITA bounds.

About
: walleye-charger-smb2

---


<a id="2026-11-18-walleye-builder-banner"></a>
### walleye-builder: the banner image

Entry date
: 2026-11-18

Done
: Built boot-banner.img (y2 + init-banner), build/build-banner.sh with 40 checks, tests/host/banner-check.sh and banner-selftest.sh; queued walleye-try-banner for the keeper; marked walleye-build-banner-init done.

Considered
: Building on z3 instead of y2 (the item says y2: one change per image, and the banner tells reader from phone first).

Rejected
: A shell on ttyGS0 in the banner image: the banner must not depend on anything reading it. A held-open tty fd: a plain open-write-close per line is simpler and survives the host reopening the port.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-1012-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: banner try once from b: banner seen (root read); phone back as Android on b, stock kernel, nothing flashed, fastboot reachable via adb reboot bootloader

Considered
: next: re-read the earlier empty tries as a permission problem; redo the dtb gpio-reserved-ranges try with a reader that can open ttyACM0 (root-exec, or mll into uucp / a udev rule, the author's host change)

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-walleye-builder-reader-eacces"></a>
### walleye-builder: reader retries denied tty, root-exec fallback

Entry date
: 2026-11-18

Done
: mainline-shell-read.sh retries the tty open while Permission denied (ACCESS_WAIT 20 s, 0.5 s steps); on lasting EACCES only, falls back to lab-agent root-exec for that one resolved /dev/ttyACM* node (stty, one-command writes, reads), prints the path used, logs each root use in OUT/root-exec.log. Selftest 21 ok (9 fail on old reader). Programmer review applied: positional node arg, EACCES-only, resolved-node check, timeouts, same stty on both paths, uid-0 guard.

Considered
: root cat in background as reader (tighter, not done)

Rejected
: chmod/chown/usermod, rule change: lab-prepare stays the author's; block readers unchanged: they skip on -r, not the same open

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-banner-serial-fix-built"></a>
### banner2 built: the serial fix

Entry date
: 2026-11-18

Done
: init-banner serial walleye-banner -> walleye-first-boot; build/check-init-serials.sh (every init, no unread form skipped); build-banner.sh runs it and takes BANNER_NAME; boot-banner2.img built twice identical, 41 checks; programmer review applied; walleye-banner-serial-fix done, walleye-try-banner2 queued for the keeper.

Considered
: check inside build-banner.sh only for init-banner

Rejected
: a name-guess grep over serial forms: it silently skipped gst/unquoted forms; now any unread serialnumber line fails

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-1030-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: banner2 tried once from slot b: banner read as lab user, proof passes. Phone back as Android on b, stock kernel, nothing flashed, fastboot reachable via adb reboot bootloader

Considered
: next: z3 and c1 tries with the reader (our dtb plus gpio-reserved-ranges) twice each

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-1120-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: z3 tried twice from slot b (fastboot boot from memory, nothing flashed): both times the image came up as USB 1d6b:0104 at 18 s, but mainline-shell-read.sh got Permission denied opening /dev/ttyACM0 and saved an empty dmesg, so nothing is learned about the dmesg. Inside this keeper session (sandboxed Bash) a plain open of /dev/ttyACM0 is denied although getfacl shows user:mll:rw-; probably the sandbox, not the udev ACL. Phone is back as Android on slot b, stock kernel, both slots good, battery 4357 mV

Considered
: next: run the z3 reader with the sandbox off (needs the author's or coordinator's ok), or from a terminal tab of the user; walleye-try-z3 stays open. Not done: no third try, no root-exec (withdrawn)

---


<a id="2026-11-18-1135-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: z3 try 1 booted once from b (gadget at 18 s); reader job never picked up by lab-agent, so no dmesg; phone Android on b, stock kernel, nothing flashed, fastboot reachable via adb reboot bootloader

Considered
: next: the coordinator fixes why submitted jobs are not picked up (agent running, jobs not seen), then z3 twice, c1 twice; z3-try stays open

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-1140-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: z3 booted once from slot b: gadget up at 18 s, back in Android on slot b, stock kernel, nothing flashed, fastboot reachable via adb reboot bootloader; reader denied /dev/ttyACM0 so no dmesg

Considered
: next: make /dev/ttyACM0 readable for mll (udev rule/group; host change, coordinator's), fresh reader, then z3 twice and c1 twice

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-1148-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: walleye-keeper took walleye-try-z3 and booted z3 once from slot b (fastboot boot, nothing flashed) while the coordinator's tty watcher ran: the node was rw for mll all along; the reader saw silence; the Permission denied was the final write to the vanished node. Phone back as Android on b via adb, stock kernel, flags b/a successful, fastboot reachable via adb reboot bootloader. Item left open with the finding.

Considered
: next: read what z3's ramdisk init does on ttyGS0 (banner, shell, another tty) before any further try; a plain cat of the node during a try would show whether anything is sent. Earlier next (dtb plus gpio-reserved-ranges, twice) still stands.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-walleye-builder-reader-drop-root-exec"></a>
### walleye-builder: reader drops the root-exec fallback

Entry date
: 2026-11-18

Done
: mainline-shell-read.sh no longer calls lab-agent root-exec (grep finds none in tests/host and build); the 20 s retry on Permission denied stays; a still-denied tty now fails with owner, group, ACL, the usb parent's serial and who holds the port. Selftest: root-exec cases replaced by a still-denied case (fails cleanly, lab-agent never called, nothing written to the phone); 19 checks ok, seen failing first.

Considered
: keeping root-exec as a logged last resort

Rejected
: root-exec fallback: the no-root decision stands (2026-11-18-walleye-banner-serial-not-root-exec), the cause was the image's serial

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-z4-the-acm-shell-that-answers"></a>
### z4: the ACM shell that answers

Entry date
: 2026-11-18

Done
: init-z4, build-z4.sh, one-fd reader, hang-up fake in the selftest, README; programmer review fixed three bugs; boot-z4.img 4115db3e2c678919cb3d3bd725d5065bbbbac1e6026732989c1eca3590043b20; try queued

Considered
: cttyhack, setsid -c

Rejected
: cttyhack (review)

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-1155-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: Android on slot b, stock kernel, nothing flashed, fastboot reachable via adb reboot bootloader, slots a/b successful; z4 tried once: gadget up at 18 s but the ACM shell stayed silent (dmesg empty)

Considered
: next: z4's console block not seen on the phone; read the kmsg counter / pstore as root-less route, or decide vector with coordinator; item walleye-try-z4 left open

---


<a id="2026-11-18-z5-banner-reports-shell"></a>
### z5: the banner reports the shell's state

Entry date
: 2026-11-18

Done
: Built z5 (init-z5, build-z5.sh, banner-shell-check and two selftests), reviewed by the programmer agent, fixed its findings, queued walleye-try-z5.

Considered
: Redirecting the shell's own stderr to a file (loses the prompt and errors on the tty); a probe start whose output goes to a file instead

Rejected
: Having the banner run stty itself each beat: extra tty ioctls on the banner path; the console block records the tty flags once after its own stty

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-0800-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: z5 tried once from slot b (research walleye-z5-tried): shell alive, tty full of prompts and errors; phone back as Android on b, stock kernel, nothing flashed, fastboot reachable via adb reboot bootloader, battery 4376 mV

Considered
: next: z6 = z5 with the tty set raw/no-echo before the shell starts (hypothesis: the banner echoes into the shell); the earlier x1 gpio-reserved-ranges item stays open

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-1325-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: z5b tried once from slot b: gadget up at 18 s; reader job never ran (lab-agent GitHub token 401). Phone is Android on slot b, stock kernel, nothing flashed, fastboot reachable via adb reboot bootloader, battery 4376 mV

Considered
: next: author renews lab-agent token (lab-agent connect), then z5b again with the same job script; the x1 gpio-reserved-ranges item stays open

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-z6-command-loop-built"></a>
### z6: a command loop instead of the silent ash

Entry date
: 2026-11-18

Done
: Built init-z6 (z5 with the console block replaced by a read/exec loop on one fd), build-z6.sh, the pty selftest z6-loop-selftest, banner-loop-check and its selftest; the reader leaves banner lines out. Reviewed by the programmer agent. Queued walleye-try-z6.

Considered
: Reading with < /dev/ttyGS0 per line as the item sketched; an end marker printed by the loop.

Rejected
: Reopening the tty per line (bytes arriving between closes can be lost, and a close with hangup could end the session): the port is opened once, as z4 decided. An own end marker (__END_n__): the reader's command already carries its marker, a second one would only add a line to each answer.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-0900-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: z6 tried once from slot b (research walleye-z6-tried): FIRST working mainline shell - commands answer, dmesg 590 lines (Linux 7.3.0), SPMI pm8998/pmi8998 devices 0-00..0-03 present, pmic-dmesg-check passes; no drm, no power_supply class. Phone is Android on slot b, stock kernel, nothing flashed, flags a and b successful, fastboot reachable via adb reboot bootloader, battery 4381 mV.

Considered
: next: read the 14 deferred/fail lines of the z6 dmesg (research/.../2026-11-19-z6-try1/read/dmesg.txt) and the PMIC children (charger, fuel gauge); the shell makes dmesg-driven bring-up possible: next item by the bring-up order (PMIC, clean probes, charger, UFS read-only). The earlier x1 gpio-reserved-ranges item is answered by y/y2 (in our dtb). Procedure that worked: stty loop + banner capture + one-fd reader as plain background processes started before fastboot boot now IMAGE.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-walleye-research-z6-dmesg-map"></a>
### walleye-research: z6 dmesg map

Entry date
: 2026-11-18

Done
: Read the z6 dmesg, grouped five faults, recorded research walleye-z6-dmesg-mapped, decision 2026-11-18-walleye-z6-dmesg-fix-order, reranked dmesg-clean/try-c1/ufs-readonly, queued dtbo-overlay-id (PR 218).

Considered
: fw_devlink=permissive; powering the GFX rail.

Rejected
: Both: hide or premature.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-z7-dmesg-clean-built"></a>
### z7: the GPU smmu off

Entry date
: 2026-11-18

Done
: Built z7 (build-z7.sh), the dts line, adreno-smmu-disabled check and selftest, dmesg-clean-check's gpu_gx count and known-overlay tolerance. Queued walleye-try-z7.

Considered
: Building z7 from the dts (would also bring the charger node, a second change).

Rejected
: A second change in the same image; one change per image keeps a try readable.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-1000-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: z7 tried once from slot b: dmesg clean of the gpu_gx WARN and smmu deferral (323 lines). Phone is Android on slot b, stock kernel, nothing flashed, flags a and b successful, fastboot reachable via adb reboot bootloader, battery 4385 mV.

Considered
: next: per decision 2026-11-18-walleye-z6-dmesg-fix-order - c1 on the z7 init with debugfs and facts, then UFS read-only, USB net, touch, display; the psci PC-mode and misaligned-image Firmware Bug lines remain (vendor-overlay noise left)

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-c2-built"></a>
### c2 built

Entry date
: 2026-11-18

Done
: build/build-c2.sh: z7 + the charger kernel + the charger/battery dtb; images-c2 hashed; try queued, try-c1 closed as superseded

Considered
: re-applying the c1 diff by hand on z7's sources: the dts already carries both the charger and the smmu line, so the dtb is a plain build of the dts

Rejected
: a dtb diff against z7 by line count: z7's dtb is an older dts's and phandles shift; the check normalises values and compares the sorted lines

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-1100-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: c2 tried once from slot b: command loop ok, charger deferred on tps61099 supplier (no driver), no power_supply class. Phone is Android on slot b, stock kernel, nothing flashed, flags a and b successful, fastboot reachable via adb reboot bootloader, battery 4376 mV.

Considered
: next: item walleye-charger-wait-tps61099 (dts choice: drop the supply link, stub tps61099, or fw_devlink=permissive) to the walleye coordinator; then c3; else the z7 order (UFS read-only, USB net, touch, display)

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-z8-built-c2-plus-pmic-watchdog"></a>
### z8 built: c2 plus PMIC watchdog

Entry date
: 2026-11-18

Done
: Built kernel (v7.3 + e123d3bff, PM8916_WATCHDOG=y, dts pm8998_wdt okay wakeup-source), build/build-z8.sh with all checks ok (rebuilt twice, same hashes), programmer review applied. boot-z8.img sha256 797778f27d7aa0c8e93cbe6d101678132da3f94bc5536c672f4f740767dce0b5, dtb 1cb054698d37202a64c0408975023374ee429605cd08b04727f491a62c43946b, in ~/Projects/walleye-build/images-z8/. Not tried on the phone.

Considered
: tying Image.gz to the commit: only the compatible string is checked; not known yet beyond that.

About
: deep-sleep

---


<a id="2026-11-18-1500-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: Took the lease; phone is Android on slot b, stock kernel, adb up (FA81N1A00790), nothing changed this run. phone-next offered only walleye-debug-without-display, which is blocked_by walleye-first-fastboot-boot, has no built image or test, and the pstore chase is paused by decision 2026-11-18-walleye-vendor-kernel-as-instrument; unattended, so not started. lpoco lab suite latest fails: no devlab password file for google-walleye (needs PHONE_PASS or ~/.config/devlab/google-walleye/password).

Considered
: next: walleye-charger-wait-tps61099 (needs research; decision 2026-11-18-walleye-charger-supplier-permissive-then-modelled already says permissive devlink first, then a modelled fixed regulator) - build c3 with fw_devlink=permissive, then a try on slot b; the queue's phone item should be that try once c3 is built. Also: phone-next lists a blocked item; its blocked_by is not honoured by the query.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-c3-built"></a>
### c3 built

Entry date
: 2026-11-18

Done
: build/build-c3.sh (failed first on a missing input), built through lpoco-lab job start, log read; try queued as walleye-try-c3; walleye-charger-supplier stays open for c4.

Considered
: lpoco-bringup image swap --cmdline (would work; c2's own script pattern kept for its AVB salt/props checks)

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-1510-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: PMIC watchdog: z8 had none (qcom-pon =m); z9 (=y) bit unpetted, gone 20 s after arming (pmic-wdt-bites pass, landed PR 236). Phone is OFF/not on USB since 14:54 after the bite: not Android, not fastboot - needs the author's hands (hold power ~15 s). Slots untouched (b current, a and b successful as of 14:49). Nothing flashed.

Considered
: next: author power cycle (item walleye-needs-power-cycle-after-pmic-bite), then check fastboot; lane coordinator to decide the PMIC bite's reset type before another bite; c3 try (c2 + fw_devlink=permissive, PR 235) still queued; wake-in-suspend waits for walleye to suspend at all

---


<a id="2026-11-18-1530-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: c3 tried once from slot b: charger probes with fw_devlink=permissive (charger-check pass). Walleye is HUNG in c3 (silent, USB 1d6b:0104, no adb/fastboot) since 15:13; may recover slowly as after z9, else needs the author's power hold. Nothing flashed, slot b active.

Considered
: next: item walleye-c3-hung-wait-then-power-cycle first; then c4 (tps61099 fixed regulator, walleye-charger-supplier). PMIC bite proof stays barred by decision 2026-11-18-walleye-no-pmic-bite-until-reset-type

---


<a id="2026-11-18-1535-c4-built"></a>
### c4 built

Entry date
: 2026-11-18

Done
: walleye-builder: read c3's try (charger probes with fw_devlink=permissive), read the tps61099 facts from the vfa fdt and the dtbo, modelled it in our dts, built boot-c4.img through lpoco-lab job start (log read from the journal; 26 checks ok, rebuilt identical), programmer review, queued walleye-try-c4.

Considered
: A regulator-fixed at the overlay's node; the build in the v7.3+wdt tree (it would add z8's watchdog to the dtb).

Rejected
: Both - see decision 2026-11-18-walleye-tps61099-fixed-regulator-supplier-disabled.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-walleye-builder-c5-and-c6-built"></a>
### walleye builder: c5 and c6 built

Entry date
: 2026-11-18

Done
: Built c5/c6 as one image (charger as a module, loaded late by command line): build-c5.sh, job-c5.sh, init-c5, c5-loader-selftest; 40 checks ok, rebuild identical, programmer review fixed.

Considered
: Building c5 and c6 as two inits; one image keeps them equal but the command line.

Rejected
: Cap of 150 s for the delay: the 180 s self-reboot could race a late bind; 120 s used.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-phone-state-check-over-several-witnesses"></a>
### Phone-state check over several witnesses

Entry date
: 2026-11-18

Done
: Built tests/host/phone-state.sh: verdict android|fastboot|mainline-answering|mainline-silent|not-known|gone over adb, fastboot, sysfs usb, the gadget's own tty; never 'hung'. Selftest with fakes, programmer review fixed (tty echo/hupcl, tty node bound to the gadget, adb recovery states, age dropped). AGENTS.md rule added.

Considered
: Age of the listing from sysfs mtime

Rejected
: Age witness: sysfs mtimes are lazy and say nothing of enumeration time, so it is shown as not known yet; usb reset probe left out of the first version as the item says

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-1610-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: Took walleye-try-c5: tried once from slot b, restart gate passed (180 s). Phone is Android on slot b, stock kernel, nothing flashed, flags a and b successful, fastboot reachable by adb reboot bootloader, battery 4378 mV.

Considered
: next: walleye-try-c6 (charger module loaded 40 s after enumeration) - the gate passed, so it may run; it needs a PMIC-side deadman decision first if its try is longer than 180 s (decision restart-gate-before-charger-try); else walleye-dtbo-minimal-try

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-walleye-wire-phone-state"></a>
### Wire phone-state into restart-check and readers

Entry date
: 2026-11-18

Done
: restart-check.sh consults phone-state.sh when the journal has no disconnect; five readers print its verdict not 'hung'; selftest 11 ok

Considered
: consult by default without NOW

Rejected
: consulting phone-state against a recorded journal: today's phone proves nothing about it (programmer review)

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-google-walleye-lab-follows-docs-device-layer"></a>
### google-walleye-lab follows docs' device layer

Entry date
: 2026-11-18

Done
: Copied device-template #26: devicebase.toml pin (docs 0.17.0), device:begin/end markers around the device tables, generic list removed, idealkb.toml why text, AGENTS.md line. follow.sh against docs v0.17.0 found the device part and every device statement already identical, so nothing else moved.

Considered
: Running follow.sh first with no markers: it would append a second copy of the device tables at the file's end.

Rejected
: Keeping our own generic list: docs' device-layer/ is the one owner.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-1840-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: Phone is Android on slot b, stock kernel, nothing flashed, adb up. Took walleye-pmic-wdt-read-s2-regs: wrote tests/host/pmic-wdt-s2-regs-read.sh (read only), booted z9 from memory via lpoco lab fastboot boot now; it answered (1d6b:0104, uname 7.3.0-00004-ge123d3bff47d-dirty; spmi regmaps 0-00..0-03 named pmic-spmi under debugfs). First run: no PON register lines read. Second run (NOREBOOT) answers came back as blank lines only. Registers NOT yet read; item stays open. Phone left the mainline image by itself after about 15 min (off USB for part), back on Android b.

Considered
: next: debug the tty reader (answers blank; compare with mainline-shell-read.sh which worked; check the regmap registers format); retry z9; walleye-pmic-wdt-readback-image is the fallback; dtbo item stays held

About
: deep-sleep

---


<a id="2026-11-18-walleye-builder-z10"></a>
### walleye-builder: z10

Entry date
: 2026-11-18

Done
: Built z10 from z9 (build/build-z10.sh, 27 checks), init-z10 with /bin/pon-regs, the selftest and the phone test pmic-wdt-pon-regs-banner; programmer review applied; queued the keeper's try.

Considered
: A kernel change (S2 type by dt property with read-back) as the backlog first said: needs a kernel build and a push of the series, and the registers must be read before any type is chosen.

Rejected
: Kernel route now: the coordinator's order was the registers in the banner, reads only; the property comes after the values are known.

About
: deep-sleep

---


<a id="2026-11-18-1915-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: Phone is Android on slot b, stock kernel, adb up, nothing flashed, flags unchanged. z10 tried once from memory: no PON register values (banner 'not read yet'); item walleye-pmic-wdt-z10-read-pon-regs stays open.

Considered
: next: why init-z10 never read the registers; walleye-pmic-wdt-read-s2-regs; walleye-dtbo-minimal-try question to coordinator still open

About
: deep-sleep

---


<a id="2026-11-19-walleye-builder-z11"></a>
### walleye-builder: z11, UFS read-only

Entry date
: 2026-11-18

Done
: Took walleye-ufs-readonly (first ready row). dts: l20/l26 rails, ufshc and ufsphy okay; config: UFS host and QMP UFS phy =y; init-z11 (z10 + ufs-lsblk, ufs-hdr, WALLEYE-BANNER-UFS); build-z11.sh with its checks; ufs-lsblk-selftest.sh and ufs-lsblk-check.sh (test walleye-ufs-lsblk). Built images-z11/boot-z11.img b4399ea3...; queued walleye-try-z11 for the keeper.

Considered
: Bringing the dtb change as a z9-style dtb-only image (rejected: the UFS host is =m in z9's kernel, so the kernel must change too).

Rejected
: Anything that writes or mounts: not in this image.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-walleye-builder-z12"></a>
### walleye-builder: z12, Hynix UFS quirks

Entry date
: 2026-11-18

Done
: Took walleye-ufs-hynix-quirks. Kernel topic/ufs-hynix-quirks 12dca401a; build-z12.sh (15 checks); z12 sha256 f959c448 built, not run.

Considered
: Sony's pre-link-startup lane limit via Kconfig

Rejected
: Model-specific tables: the card's model is unknown

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-2330-how-the-phone-stands-ufs"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: Android on slot b, stock kernel, nothing flashed, adb up. Item walleye-ufs-card-identity closed on the getvar-none branch (one fastboot visit, rebooted back).

Considered
: next: coordinator to say whether the exact UFS model needs a recovery root shell, since z11/z12 wait on it; walleye-pmic-wdt-z10-read-pon-regs is parked. Note: the earlier 2300 entry says the phone was off USB; it is back on Android now.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-walleye-builder-z13"></a>
### Hynix quirks review fixes, z13 built

Entry date
: 2026-11-18

Done
: Fixed findings 1,4,5,6 of walleye-z12-built; a second programmer review caught that the raw-path guard keyed on msgcode was bypassable, moved it to ufshcd_issue_devman_upiu_cmd by transaction code; z13 built, checks ok.

Considered
: Propagating DME write errors (would fail the UFS probe)

Rejected
: Keeping the PA_AVAILTXDATALANES write: read-only per spec, would warn every boot. Guarding in ufs_bsg alone: bypassable.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-1300-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: Phone is Android (LineageOS userdebug) on slot b, stock kernel, nothing flashed or written; adb root was enabled (adbd restarted as root, disposable per decision 2026-11-18-walleye-android-disposable-no-bricking). Item walleye-ufs-card-identity-root done: UFS is SK hynix H28U74301AMR fw D003 64 GB (research walleye-ufs-card-identity-root).

Considered
: next: coordinator takes the UFS identity to the top coordinator for the UFS-probe decision; then walleye-pmic-wdt-read-s2-regs (read only); walleye-charger-wait-tps61099 dts choice; walleye-pmic-wdt-z10 stays parked

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-walleye-builder-z14"></a>
### walleye builder: z14 USB networking built

Entry date
: 2026-11-18

Done
: Built z14 (z7 + ECM/usb0/udhcpd/telnetd in the init), 26 checks, rebuild identical; queued walleye-try-z14 for the keeper; walleye-usb-net in progress until the try

Considered
: Dropbear static for ssh (no key on the lab host, no sshd in earlier images); NCM (panicked on the vendor kernel; ECM is in this kernel and is what the first images used)

Rejected
: ssh in the initramfs now: needs a key and a second build; telnet on the private cable is what gadget-up.sh proves

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-walleye-steps-claimed"></a>
### Walleye's steps claimed on the bring-up chain

Entry date
: 2026-11-18

Done
: Added steps = 1 to devicebase.toml; wrote build/claim-steps.sh (ikb step per step) and ran it: 113 claims (17 done, 3 partial, 1 failing, 92 open), each draft claim of docs checked against this base's research, backlog and decisions. Corrected two: charger-online partial (c3 online 1, restart gate open), watchdog-way-back failing (z9 bite, no way back). In a scratch copy of docs the feed reads them, bringup-chain-walleye.sh passes, daily-phone.sh google-walleye fails honestly (66 of 82 not done). Programmer review: no blocking problem; fixed the claim date (re-run identical) and the charger note. Open: research row walleye-c3-tried says z9 came back after 10 min, the z9 row says not - the c3 row's wording is for the keeper to correct.

Rejected
: unknown for untried steps (the chain test refuses it); copying the draft whole (two claims contradicted the records)

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-1400-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: walleye-try-z14 done: z14 once from slot b, USB networking works (172.16.43.1 ping + telnet root shell); gadget-up.sh falls back to telnet when host lacks nc. Phone back as Android on slot b, stock kernel, nothing flashed, fastboot reachable.

Considered
: next: walleye-ufs-android-live / walleye-bootchain-readback (read only); z14 gives a network shell for probe reading

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-2330-how-the-phone-stands-ufs-readback"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: walleye-ufs-android-live done: read-only adb root readback of Android's UFS bring-up recorded. Phone: Android on slot b, stock kernel, nothing flashed, fastboot reachable.

Considered
: next: walleye-bootchain-readback (read only, needs a test written first)

---


<a id="2026-11-19-1600-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: walleye-try-z15 part 1: z15 once from slot b over the network shell; touch probe absent because i2c@c179000 keeps the downstream compatible qcom,i2c-msm-v2. Phone back as Android on slot b, stock kernel, nothing flashed, fastboot reachable, slots a and b successful.

Considered
: next: walleye-build-z16-i2c-compatible (builder); z15 part 2 waits for the author; then walleye-ufs-android-live / walleye-bootchain-readback (read only)

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-walleye-builder-z16"></a>
### walleye-builder: z16 built

Entry date
: 2026-11-18

Done
: Read z15 part 1; found the overlay overwrites the qup node by name; wrote tests/host/i2c-qup-after-merge.sh (fails on z15, passes on z16) and build/build-z16.sh (26 checks, rebuild identical); recorded research, decision, the phone try queued.

Considered
: compatible edit, dtbo edit, soc symbol repoint, dtc round trip

Rejected
: all four, see the decision

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-1700-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: z16 part 1 once from slot b: i2c bus and rmi4_i2c bind, probe fails -5 (controller silent). Phone back as Android on slot b, stock kernel, nothing flashed, fastboot reachable, slots a and b successful.

Considered
: next: walleye-build-z17 touch power/reset (builder): check vdd/vio supplies, reset gpio89, delay against vendor tree; z15/z16 part 2 waits for the author; then walleye-ufs-android-live / walleye-bootchain-readback (read only)

---


<a id="2026-11-18-walleye-research-ufs-android-way"></a>
### walleye-research: UFS the Android way

Entry date
: 2026-11-18

Done
: Compared Google's wahoo 4.4 UFS/PHY/dts with z13 and the live readings by extracted lists (PHY tables, quirks, dts props) and by hand (reset, power-up, link startup). Finding: Android resets the card and uses one quirk and 2 lanes; z13 does neither. Queued walleye-ufs-android-regs (phone, read-only) and walleye-ufs-match-android-z (build).

Considered
: Reading msm-4.4 against v7.3 line by line (the author said no: diverged too far); the Lineage fork's UFS files (not read: Google's stock branch is the pairing with the stock bootloader).

Rejected
: Claiming a match or a safe probe: abl's hand-over, the HW version and the erase cause are unread.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-1800-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: Android on slot b, stock kernel, nothing flashed, fastboot reachable; read UFS host regs read-only on live Android (research walleye-ufs-android-regs-read); HW_VERSION and PHY unreadable, no /dev/mem

Considered
: next: walleye-bootchain-readback (read only, rank 4); a reader for 0x1da7000 PHY; walleye-build-z17 touch power (builder)

---


<a id="2026-11-18-walleye-builder-z17"></a>
### walleye-builder: z17 built

Entry date
: 2026-11-18

Done
: Read z16's probe -5 and the phone's own dtbo overlay: the touch power switch is pmi8998 gpio 2, never driven by z16. Wrote tests/host/touch-power-after-merge.sh (fails on z16, passes on z17) and build/build-z17.sh (rebuild identical), the same regulator in the dts; programmer review fixed; research walleye-z17-built, try walleye-try-z17-part1 queued.

Considered
: Rebuilding the dtb from the dts: the kernel tree clone is stale; z16 was a dtb edit too, so z17 edits z16's dtb with fdtput. Driving gpio 75: its job is not known yet.

Rejected
: A gpio hog instead of a regulator: the supply belongs to the touch node's vdd so the driver's own order and delay apply.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-1900-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: Android on slot b, stock kernel, nothing flashed, fastboot reachable, slots a/b successful. Tried z17 once: touch still silent, rmi4 defers on regulator-touch-power because pmi8998@3 lacks reg (research walleye-z17-part1-tried)

Considered
: next: build z18 (pmi8998@3 reg, builder); walleye-ufs-android-regs and walleye-bootchain-readback remain

---


<a id="2026-11-18-walleye-builder-z18-stopped"></a>
### walleye-builder: z18 not built, its premise is false

Entry date
: 2026-11-18

Done
: Read z17's dtb, the overlay merge, the dmesg and v7.3 spmi.c: pmi8998@3 of ours has reg; the reg-less lines are the overlay's nodes and are skipped. Recorded research walleye-z18-premise-falsified and a decision; the item stays open with the next step.

Considered
: Building z18 as the item says; a facts-reading init on z17's image next.

Rejected
: A no-effect build and a phone try.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-2130-how-the-phone-stands-z17-facts"></a>
### How the phone stands (after z17 facts)

Entry date
: 2026-11-18

Done
: Android on slot b, stock kernel, nothing flashed, a/b successful, fastboot reachable. z17 facts read once (no write): pmi8998 gpiochip2 exists, touch regulator still 'can't get GPIO'

Considered
: next: why gpiod_get fails on an existing chip (full dmesg order: pmic@2 gpio probe vs regulator-fixed); walleye-ufs-android-regs needs a reader decision; bootchain-readback remains

About
: walleye-first-fastboot-boot

---


<a id="2026-11-18-walleye-builder-overlay-collisions"></a>
### walleye-builder: overlay collisions test, fix, z19

Entry date
: 2026-11-18

Done
: Wrote the collision test and its selftest, found pcie0 (and the dts lacking z16's rename), fixed both in the dts, built z19 from z17 (rebuild identical), CI selftest job, build-all gate; programmer review fixed the gate's path.

Considered
: Comparing fragments by hand (fdtoverlay plus a flat diff is the same by-name merge); the phone's own dtbo (needs adb root; a builder never touches the phone).

Rejected
: Allow-listing pcie.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-walleye-research-touch-gpio"></a>
### walleye-research: touch gpio defer

Entry date
: 2026-11-18

Done
: Read v7.3 gpiolib, pinctrl and spmi-gpio source against the built z17 dtb: the specifier is valid (tests/host/touch-gpio-specifier.sh passes), the failure is a persistent -EPROBE_DEFER at an unnamed leaf; queued a read-only phone read and a dyndbg diagnostic build.

Considered
: dts hog, pinctrl-0 node, label rename, replacing the regulator, unbind/bind re-probe

Rejected
: all guesses or writes: see decision 2026-11-19-walleye-touch-gpio-diag-first

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-2000-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: Android on slot b, stock kernel, nothing flashed or booted; read UFS via debugfs (read only); fastboot reachable per last stand, adb root on

Considered
: next: walleye-try-z19, then walleye-bootchain-readback; UFS HW_VERSION/PHY need a reader (coordinator)

---


<a id="2026-11-19-walleye-builder-gpio-diag"></a>
### walleye-builder: gpio diag kernel, z20

Entry date
: 2026-11-18

Done
: Built z20: z19 with a dynamic-debug and DEBUG_GPIO kernel (EXTRA_CONFIG hook in build-kernel.sh, build/walleye-diag.config), command line plus dyndbg by full kernel paths; test first (fails on z19), checks ok, rebuild identical; the programmer review found the short path pinctrl/core.c matching nothing - fixed, test made exact; queued walleye-try-z20 for the keeper.

Considered
: drivers/base/dd.c +p (every deferral of every device: too loud); module-style short file names

Rejected
: A debugfs leaf read first (the coordinator's fallback, redundant once the diag kernel prints the gpio errno); a new kernel branch for the config (the tree is z15's, only a config fragment differs).

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-2100-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: Android on slot b, stock kernel, nothing flashed; z20 tried once and done (touch gpio leaf = shared-gpio proxy, research walleye-z20-tried-touch-gpio-leaf); a and b successful, none unbootable

Considered
: next: walleye-touch-gpio-shared-proxy (build), then walleye-try-z19 and walleye-bootchain-readback; UFS HW_VERSION/PHY still need a reader (coordinator)

---


<a id="2026-11-18-walleye-part-compare-tool-built"></a>
### walleye: part-compare tool built

Entry date
: 2026-11-18

Done
: Built tests/host/part-compare.sh with per-part lists (touch first), selftest on fake captures and transports; programmer review fixed 10 defects before landing; no phone touched.

Considered
: One telnet session per command (kept: simple, same as touch-read.sh); a dt phandle resolver (left as a documented limit).

Rejected
: grep -P and bash-only constructs: host and phone shells are dash/busybox/toybox; Python: forbidden.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-0100-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-18

Done
: Android on slot b, stock kernel, nothing flashed; z20 tried a second time for the touch compare (fell back by itself at 180 s; a and b successful, none unbootable); touch-android-compare done (research walleye-touch-android-compare-result)

Considered
: next: walleye-touch-gpio-shared-proxy (build) then add the synaptics node (tlmm 125/89/75, pmi gpio 2); walleye-ufs-android-regs still needs a mem reader (coordinator); walleye-try-z19 and walleye-bootchain-readback remain

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-walleye-builder-z21"></a>
### walleye-builder: one claimant for the touch gpio

Entry date
: 2026-11-19

Done
: Found the second claimant of pmi8998 gpio 2 (overlay synaptics_dsx@20 under our stub i2c_5); test first (fails 2 on z19/z20 dtbs); stubs container disabled in generator and dtsi; a UFS-on z21 repack built, then withdrawn (NOT-TO-BOOT) when main's UFS gate arrived; no phone try queued; programmer review applied.

Considered
: Queuing the UFS-on z21; folding the UFS gate into this change

Rejected
: Booting any UFS-on image; the gate is its own item (walleye-ufs-off-gate).

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-walleye-builder-ufs-off-gate"></a>
### walleye-builder: UFS off by a gate, then z21

Entry date
: 2026-11-19

Done
: dts: ufshc/ufsphy disabled, variant dts for z11-z13; gate tests/host/ufs-off-image.sh (every appended dtb, alone and merged with dtbo entry 3, plus command line incl. additional args) with selftest and CI job; build/ufs-gate.sh wired into 56 build scripts and build-all; inventory and NOT-TO-BOOT marks on 58 images; z21 rebuilt UFS-off, gate fails z20 and passes z21; programmer review fixes: extra_cmdline, merge failure fails, unit-address match, image removed on failure.

Considered
: Gate on stock-kernel repacks (vendor-gadget, vendor-facts, bisect s0): they fail by design, they need a UFS-off dtb before they build again - not done here.

Rejected
: Matching empty vendor stub nodes named ufs* (they are not devices: first try made 96 images ON); renaming the images directories (scripts refer to them), markers beside the images instead.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-2200-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Android on slot b, stock kernel, nothing flashed, adb up, 4381 mV; z21 tried once and done: touch binds (rmi4 0-0020, Synaptics S3708AR input1), no gpiolib_shared deferral

Considered
: next: touch events need a touch (touch-read.sh with a person) and part-compare capture touch ours (z21 again with NOREBOOT=1); walleye-ufs-android-regs still needs a mem reader (coordinator); then walleye-try-z19/bootchain-readback

---


<a id="2026-11-19-2230-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Android on slot b, stock kernel, nothing flashed, 4379 mV; z21 tried a second time for the touch part-compare capture, captured and diffed

Considered
: next: read the gpio section of compare-touch-diff-z21.txt (pmi8998 gpio 2 on ours vs Android) ; walleye-ufs-android-regs still needs a mem reader (coordinator); then z19, bootchain-readback

---


<a id="2026-11-19-licences-for-google-walleye-lab"></a>
### Licences for google-walleye-lab

Entry date
: 2026-11-19

Done
: Copied device-template #33's model; annotated per path; SPDX dual licence on our own dts and the stub generator; licence-check fails on main (no REUSE.toml), passes on the branch; programmer review found the C probe relicensed against its own GPL header - fixed.

Considered
: build-pk.sh's generated dts wrap porthole's board files: left GPL-2.0-only.

Rejected
: Writing our own coverage check: orchestration's order is the shared script.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-0235-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Nothing changed. Android on slot b, stock kernel, nothing flashed (as the 22:30 hand-over). Keeper run 02:32 took no item: walleye-try-z21-touch-events needs a person at the phone and the run is unattended; lpoco lab cannot reach the phone: ~/.config/devlab/google-walleye/password is missing (no google-walleye dir at all). walleye-ufs-android-regs still waits on a mem reader.

Considered
: next: coordinator provides the walleye password file (mode 600) and, if the author is at the phone, a fresh go for z21 touch events; then z19, bootchain-readback

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-walleye-night-pause"></a>
### walleye lane: paused for the night, touch events still not known

Entry date
: 2026-11-19

Done
: The author paused for the night (relayed by the top coordinator): no new keeper, builder or research session until he or the top coordinator says resume; scheduled runs are disabled; no builder was running. Pixel 2 left on Android slot b, nothing flashed. Touch events on z21: Synaptics S3708AR bound (event1); the author swiped after the 20 s reader had closed; record corrected (research walleye-z21-touch-events-window-missed); go closed; the retry recipe sits in the item walleye-try-z21-touch-events (reader first and 90 s or more, /tmp/hold, ready at once, go of 90 minutes or more).

Considered
: Briefing a keeper directly as a subagent for the retry: held, since the author is away.

Rejected
: Reopening the go tonight: the author is not at the phone.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-walleye-builder-display"></a>
### walleye-builder: the display driver compiled from the phone's own panel facts, image built

Entry date
: 2026-11-19

Done
: Took the unlanded display branch of earlier runs; it did not compile (reset and on functions deleted). Read the S6E3FA5 node of the phone's dtbo and restored them with its sequences; built Image.gz and the display dtb, then boot-display.img on z21's ramdisk; every check ok incl. the UFS-off gate. Queued walleye-try-display (witness: person). Not lit: untried.

Rejected
: Lighting the panel with the OnePlus 5 init: not the Pixel 2's own.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-walleye-builder-pmic-wdt-v1-images"></a>
### walleye-builder: the PMIC watchdog v1 images, A on next and B on v7.3

Entry date
: 2026-11-19

Done
: Rebuilt the upstreams lane's next tree from the tag next-20261118 plus the six patches (clean), built kernel A there and kernel B on v7.3 + topic 8b2283da3, wrote init-wdt1 (unarmed at boot; wdt-state, wdt-bite, wdt-reboot; SoC petter by identity; banner lines PON and WDT), its host selftest (seen failing on init-z14, passing on init-wdt1) and build/build-pmic-wdt-v1.sh (81 checks, rebuild identical). Found that the clock_gcc symbol must be fixed after the build and that the display image lacks it (backlog walleye-display-image-clock-gcc). Hashes in the try item and in research walleye-pmic-wdt-v1-images-built. A programmer review found seven issues (arming not read back, the self-reboot racing the bite, a racy selftest, a petter check by text only, and more); all fixed, the selftest now catches five mutations of the init, and the images were rebuilt (87 checks ok, rebuild identical).

Considered
: Waiting for the lane's own next tree (not on this machine); arming from the init after a delay; a dts property for the reset type (the driver always sets hard 0x07).

Rejected
: Using /dev/watchdog for the petter (may be the PMIC device, opening arms it). Calling the guard 'the dts type' (there is none).

About
: walleye-pmic-wdt-proof

---


<a id="2026-11-19-display-image-rebuilt-with-the-real-gcc"></a>
### Display image rebuilt with the real gcc

Entry date
: 2026-11-19

Done
: build-display-image.sh now sets /__symbols__/clock_gcc to /soc@0/clock-controller@100000 on the dtb it packs, as build-pmic-wdt-v1.sh does, checked before (the empty stub) and after, and runs overlay-clock-gcc.sh on it; the test was seen failing on the old image's dtb first. New hash b70feabf44a81fc3ad17c9905305b3c8379197d4d824581de2272acec2515cc8 (old 21a1134e retired); walleye-try-display note updated. No phone touched.

Considered
: fixing in build-display.sh (the dtb is built there): the image script already owns the packing and the checks, and the pmic script does it the same way

Rejected
: none

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-walleye-layer-declared"></a>
### walleye's device layer declared in device.toml

Entry date
: 2026-11-19

Done
: Added [layer] (name google-walleye, no needs, kernel linux-phone-oco/linux topic/pmic-wdt-wake-in-suspend with build/walleye.config and the walleye dtb, boot android-bootimg, firmware extract-from-partitions) and [boot] (header v0, base 0, kernel 0x8000, ramdisk 0x1000000, tags 0x100, page 4096, 32 MiB partition, msm-id, dtb appended, AVB footer). Checked with lpoco-manifest's own parser (Manifest::parse from lab-tools main 51e5e87, a scratch example): ok; a bad boot method is refused.

Considered
: The cmdline is the plain Android one of the z-line without the diagnostic dyndbg words.

Rejected
: Declaring UCM or udev files: walleye has none, none invented. Naming firmware partition files: the schema holds a method only, so the sources are said in a comment. Declaring [boot.gadget] here: that is walleye-init-from-roof.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-walleye-builder-init-gaps"></a>
### walleye-builder: the generated init compared with ours

Entry date
: 2026-11-19

Done
: Declared [boot.gadget] in device.toml; generated the init and files with lpoco-bringup 0.24.0 and compared them with init-z14 and init-wdt1; recorded the gaps (research walleye-generated-init-gaps); sent them to the coordinator for orchestration

Considered
: Switching build/ to the generated init with the missing parts bolted on in walleye's own scripts

Rejected
: Retiring the init variants now: the generated init has no petter, no hold, no raw command loop and no banner, so the phone tries would lose their 180 s self-reboot; item stays open until the roof covers them

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-walleye-builder-upstream-dts"></a>
### walleye-builder: the Pixel 2 board dts as an upstream series

Entry date
: 2026-11-19

Done
: Polished the candidate into a two-patch series on v7.3; binding, W=1 dtbs and relaxed style clean, strict 76 to 2, checkpatch 0 errors; programmer review applied in part; nothing mailed.

Considered
: A separate msm8998.dtsi wdt patch

Rejected
: Wdt patch without a bite proof; dual licence

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-walleye-builder-upstream-dts-image"></a>
### walleye-builder: image of the exact upstream board dts

Entry date
: 2026-11-19

Done
: Built boot-upstream-dts.img (sha256 a8e4364813f3c82a35b9e5edcffb6650eac710e780119b27fa32dc2fa9521377): z21 with the dtb of the series' dts unedited plus a wrapper with overlay stubs and two deleted nodes; build/build-upstream-dts-image.sh, 31 checks, rebuilt identical, programmer review applied (tree-clean check, FDT_ERR_NOTFOUND check, tool failures stop the build). No phone touched.

Considered
: Editing the series' dts to carry the stubs

Rejected
: Editing the series' dts: the stubs and deletions are the stock bootloader's merge, not upstream's; kept in a wrapper

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-0820-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Android on slot b, stock kernel, nothing flashed, 4369 mV; upstream board dts image tried once, booted to the usb0 shell, back on Android

Considered
: next: z19 try, bootchain-readback (read only), c4; read z21 gpio diff; z21 dmesg capture was truncated - recapture if a probe diff is wanted

---


<a id="2026-11-19-walleye-builder-bootchain-readback-scripts"></a>
### walleye-builder: boot-chain read-back reader, check and selftest

Entry date
: 2026-11-19

Done
: Wrote bootchain-readback.sh (read only, refuses without adb device, battery rule, clean DIR outside repositories, then runs its check), bootchain-readback-check.sh (32 names, measured size, sha256, modes, second read equal), bootchain-readback-selftest.sh with a fake adb that logs every call; CI job. Programmer review: five findings fixed (repository below a missing parent, reader trusting a failed su, call log, same DIR twice, echo of phone text).

Considered
: Sizes from the phone's own by-name and /proc/partitions rather than a hard-coded table; xbl 8104 sectors optional because its sector size is not recorded.

Rejected
: Hard-coded sizes: only xbl is measured. Plain adb exec-out dd: the brief names su -c.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-2330-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Android on slot b, stock kernel, nothing flashed, adbd back to shell; bootchain read back (32 partitions, twice, identical sha256) and item walleye-bootchain-readback done

Considered
: next: z21 touch gpio section of compare-touch-diff-z21.txt; walleye-ufs-android-regs needs a mem reader (coordinator); pmic-wdt items stay parked

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-walleye-builder-boot-image-align"></a>
### walleye-builder: the misaligned-image line is the bootloader's

Entry date
: 2026-11-19

Done
: Took walleye-boot-image-align (rank 9). Read the z7 dmesg and build-bootimg.sh: our kernel offset 0x8000 is the stock/taimen/LineageOS value, so the warning comes from where the bootloader loads the Image. Item closed as recorded-as-the-bootloader's; no phone touched, no image built. Left for the next builder: ffs-acm retirement, bisect series, fuel gauge, wifi.

Considered
: Whether a 2 MiB-aligned kernel offset is worth one keeper try.

Rejected
: Moving the offset to 0x200000: changes the load address on an unread bootloader and may overlap the ramdisk at 0x81000000, to silence one cosmetic line.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-walleye-builder-retire-ffs-acm"></a>
### walleye-builder: the lab's own FunctionFS helpers retired

Entry date
: 2026-11-19

Done
: Removed the C probe, the Rust helper, their build scripts, the n3/n3r image scripts and init-n3, the rust CI job and the GPL-2.0 REUSE annotation for the probe; README licence line now has no exception. Checks pass.

Considered
: Taking the helper from the lpoco-ffs-acm crate for some image: no current image needs one (mainline uses native configfs ACM/NCM/ECM). Keeping tests/host/ffs-acm-up.sh.

Rejected
: Keeping init-n3 without its scripts: nothing builds from it; git history holds it. Removing ffs-acm-up.sh: it is the proof of a done row.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-walleye-builder-series-files"></a>
### walleye-builder: the bisects as lpoco-bringup series files

Entry date
: 2026-11-19

Done
: Six series files in build/series; lpoco-bringup 0.24.0 image bisect reproduced 35 of 35 recorded images byte for byte; removed build-bisect.sh, check-bisect.sh, build-pk456.sh; README names the series. Not run on any phone.

Considered
: Leaving the dtb scripts whole

Rejected
: Deleting the dtb scripts: they make the dtbs

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-walleye-builder-fuel-gauge"></a>
### walleye-builder: the fuel gauge image

Entry date
: 2026-11-19

Done
: Fetched the RFC, applied patches 1-3 on v7.3 plus the wdt topic, enabled the node, wrote the check and its selftest, built fg1 (37 checks, rebuild identical), dropped the pmi8998_fg overlay stub, queued the keeper's try (walleye-try-fuel-gauge).

Considered
: All eight patches; a table of the vendor profile.

Rejected
: Both, see the decision.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-20-0030-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Android on slot b, stock kernel, nothing flashed, adbd up; fg1 tried once: fuel gauge pass (capacity 99 %, 4374 mV = fastboot); item walleye-try-fuel-gauge done

Considered
: next: z21 touch gpio section of compare-touch-diff-z21.txt; walleye-ufs-android-regs needs a mem reader (coordinator); pmic-wdt items stay parked; upstream the fuel gauge result to the RFC thread is the author's

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-walleye-unattended-night"></a>
### walleye lane: the unattended night, 2026-11-19

Entry date
: 2026-11-19

Done
: Landed with the lane's builders and keepers (lab PRs 357-392): touch record corrected (the author swiped, window missed; retry recipe in the item); PMIC watchdog v1 images A (next) and B (v7.3 + topic 8b2283da3) built and gated, attended try queued with its plain-words ask, type 0x07 as the series sets; display image rebuilt with the clock_gcc fix (try waits for the author); device layer declared in device.toml; own ffs helpers and bisect scripts retired for the shared tools; the exact upstream board dts booted once to the usb0 shell (research walleye-upstream-dts-tried-boots), finding: the series' dtb needs overlay stubs to merge with the phone's dtbo; boot chain read back (32 partitions twice, identical sha256, files outside git); fuel gauge fg1 proven (capacity 99, 4374 mV = fastboot); boot image alignment is the bootloader's; four generated-init gaps written for orchestration (init adoption waits). The phone ended on Android slot b, nothing flashed. Waits for the author: touch retry, display try, PMIC v1 try (reboot test then bite), UFS (his go).

Considered
: Retrying the touch run at once: the author was gone; the retry has its recipe.

Rejected
: Booting any UFS-on image or the old z19/c4 tries: gate and decisions say no.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-walleye-research-ufs-reader"></a>
### walleye-research: how to read UFS_HW_VERSION on live Android

Entry date
: 2026-11-19

Done
: Read the vendor wahoo 4.4 UFS source: register is 0xE4 (earlier rows said 0xE0), version is 3.0.0 or 3.1.0 for certain, no read-only path on Android. Decided: no module; the matched image reads it in its own probe. Closed items walleye-ufs-regs-reader and walleye-ufs-android-regs.

Considered
: A read-only module, debugfs reset_controller, vendor kernel as instrument, skipping

Rejected
: module and reset_controller (cost, bus-hang, write)

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-walleye-builder-ufs-match"></a>
### walleye-builder: the matched UFS image, built and never booted

Entry date
: 2026-11-19

Done
: Built walleye-ufs-match-android-z: kernel topic/ufs-match-android (quirks, PHY tables by host version, RST_n gpio 153), z21 plus a UFS overlay, image NOT-TO-BOOT-ufs-on-ufs-match.img. The programmer review found 7 points; stop-at-init, the leaked tag, the weak tests, the dirty-Image and queue-name points are fixed, the scope points recorded. The kernel branch is local in ~/Projects/walleye-build/wt-k-ufsm (not pushed). Nothing touched a phone; the try is walleye-try-ufs-match, waiting for the author's go.

Considered
: pinctrl states for the reset; a board-file variant dts instead of an overlay (z21's dtb had drifted from the board file)

Rejected
: a full match of Android's path (link-startup pre-change, ICE not carried)

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-walleye-builder-display-bisect-images"></a>
### walleye-builder: the display bisect images d0, d1, d2

Entry date
: 2026-11-19

Done
: Three boot images on z21's boot.img: d0 the display kernel with z21's dtb, d1 mdss and the display controller only, d2 plus DSI and its PHY, no panel node; a series file, a parts script and a count script (21+ checks ok; a z21-kernel negative run fails it), UFS-off gate passes on each, sha256 recorded. A programmer review found the count script too trusting; it now reads the display kernel and the stage dtbs itself. Not run on any phone.

Considered
: Whether the stale-looking dtb in images-display is read: build-display-image.sh reads it as raw input and fixes clock_gcc itself

Rejected
: Rebuilding the dtbs from source: the image's own bytes are the proof of the stage

About
: walleye-display-s6e3fa5

---


<a id="2026-11-19-1200-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Android on slot b, stock kernel, nothing flashed, flags clean. Display try 1 (keeper local_a27ce56b, on the Top Coordinator's go): boot-display.img left fastboot at 11:40:18, Android was back at 11:41:07 (49 s by the host log, 63 s by the keeper), no gadget ever enumerated, no shell, no pattern. The author saw the Google logo, then black, then Lineage within a minute (research walleye-display-try1-author-saw). Cause hunt: research walleye-display-try1-no-shell-what-is-known (clock_gcc fix is in the image; only the display nodes and DRM differ from z21). Display bisect images d0, d1, d2 built (PR 404); the try walleye-try-display-bisect runs next, unattended, read from the console (decision 2026-11-19-walleye-display-console-before-eyes).

Considered
: The keeper's line 'no root, no mainline shell password' is not the gap: the mainline shell is telnet without password and the kernel never reached the gadget, so the keeper's branch keeper/walleye-display-try-1 (which replaces this entry with that wording) is not merged; ramoops needs unlock and root and every mainline try left pstore empty.

About
: walleye-display-s6e3fa5

---


<a id="2026-11-19-2350-how-the-phone-stands"></a>
### How the phone stands (display bisect)

Entry date
: 2026-11-19

Done
: Android on slot b, stock kernel, nothing flashed, adb up; display bisect: d0 shell ok, d1 loses it (Android in 57 s), d2 not tried; item walleye-try-display-bisect done

Considered
: next: split d1's mdss vs display controller nodes (builder); z21 touch gpio section; walleye-ufs-android-regs needs a mem reader; pmic-wdt items parked

About
: walleye-display-s6e3fa5

---


<a id="2026-11-19-walleye-builder-display-late-probe-image"></a>
### walleye-builder: the display late-probe image and its host script

Entry date
: 2026-11-19

Done
: Image boot-display-late.img on z21's header, command line and footer: display path (drm, msm, the S6E3FA5 panel driver and their helpers, 9 modules) as modules with depmod output and an ordered /display-modules.list in the ramdisk, netconsole built in, d1's dtb with the display nodes on (clock_gcc on the real gcc), init-late (z14's init, self-reboot held by /tmp/hold). build-display-late.sh and build-display-late-image.sh (every check stops the build, 36+ checks, UFS-off gate and AVB footer among them). tests/host/display-late-probe.sh loads the list one module at a time, writes each step to the host before the load, streams the log by netconsole and a TCP /dev/kmsg stream, proves each channel by a marker; its selftest runs against a fake phone (19 checks, including a phone that dies at msm.ko). Not run on any phone. Sums in the keeper's folder: boot-display-late.img 673c9582...aff4ed.

Considered
: A new init with the loader inside (the host drives the steps instead); netconsole only (the TCP stream is the second channel); the older display worktree as the kernel tree

Rejected
: The older display worktree: its dts no longer compiles (pmi8998_fg label). /tmp for the work: it is a full 16 GB tmpfs, TMPDIR goes on /home

About
: walleye-display-s6e3fa5

---


<a id="2026-11-19-1305-walleye-keeper-late-probe-stands"></a>
### How the phone stands (late probe tried)

Entry date
: 2026-11-19

Done
: Android on slot b, stock kernel, nothing flashed, adbd up, battery 4384 mV; display late-probe image tried once: no mainline gadget, Android back at 57 s (research walleye-display-late-probe-try1-no-gadget); item walleye-try-display-late-probe stays open

Considered
: next: late-probe kernel with the display nodes disabled in the dtb to tell dtb from kernel; ramoops read of the death; z21 touch gpio section; UFS needs a mem reader (coordinator)

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-walleye-builder-display-dtb-bisect-images"></a>
### walleye-builder: the display dtb bisect images f0..f3

Entry date
: 2026-11-19

Done
: build-display-dtb-bisect-dtbs.sh (Image.gz cut from the late-probe image; f0..f3 dtbs by fdtput on z21's dtb; f1..f3.diff), series build/series/display-dtb-bisect.toml, check-display-dtb-bisect.sh, README section. Programmer review: loose value checks became exact added-line comparisons, parts sums verified by the check, scripts 755. Sums in ~/Projects/walleye-build/images-display-dtb-bisect/SHA256SUMS-display-dtb-bisect. Not run on any phone.

Considered
: Taking the groups from the late-probe image's own dtb (lacks z21's touch-power regulator, shifted phandles); cutting from z21's dtb keeps f0 byte for byte z21's

Rejected
: Rebuilding the dtbs from the display dts: phandles shift and f0 would not be z21's bytes

About
: walleye-display-s6e3fa5

---


<a id="2026-11-20-0100-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Android on slot b, stock kernel, nothing flashed, adbd up (idle-android pass); display dtb bisect tried once each: f0,f1,f2 shell up, f3 no gadget; item walleye-try-display-dtb-bisect done

Considered
: next: walleye-display-f3-node-split (builder), then its tries; z21 touch gpio section; walleye-ufs-android-regs needs a mem reader (coordinator); pmic-wdt items parked; upstream the fuel gauge result is the author's

About
: walleye-display-s6e3fa5

---


<a id="2026-11-19-walleye-builder-display-f3-split-images"></a>
### walleye-builder: the f3 split images g1..g3

Entry date
: 2026-11-19

Done
: Series display-f3-split.toml, parts script and check; g1 cmdline +iommu.passthrough=1, g2 f3 without mdss iommus, g3 mdss alone (display controller explicitly disabled); gate and AVB pass, rebuild identical, programmer review fixed two check gaps

Rejected
: leaving the display controller without status in g3: absent means enabled, which would not be mdss alone

About
: walleye-display-s6e3fa5

---


<a id="2026-11-20-0200-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Android on slot b, stock kernel, nothing flashed, adb up (boot_completed 1); display f3 split tried once each: g1 and g2 shell up, g3 no gadget; item walleye-try-display-f3-split done

Considered
: next: builder - late-probe image with the g2 dtb or g1 cmdline (then walleye-try-display-late-probe); z21 touch gpio section; walleye-ufs-android-regs needs a mem reader (coordinator); pmic-wdt items parked

About
: walleye-display-s6e3fa5

---


<a id="2026-11-19-walleye-builder-display-late-probe-l-images"></a>
### walleye-builder: late-probe images L1 and L2

Entry date
: 2026-11-19

Done
: Built L1 (late image + iommu.passthrough=1) and L2 (late image, mdss iommus removed) with lpoco-bringup image bisect; build-display-late-l-dtb.sh, display-late-l.toml, check-display-late-l.sh; all checks pass, rebuild identical; try item walleye-try-display-late-probe now unblocked.

Considered
: Deriving from f3 (z21's dtb plus display nodes): rejected, f3 lacks the panel node the late probe needs.

About
: walleye-display-s6e3fa5

---


<a id="2026-11-19-walleye-builder-touch-program"></a>
### walleye-builder: the touch try as one program

Entry date
: 2026-11-19

Done
: tests/attended/touch-try.rs (13 named steps) over tools/walleye-tries; found z21's init has no hold; window follows the restart; reader open and EVENTS-READY before the author is asked; Android awaited before the count; CI job runs the crate's tests; unattended run queued for the keeper.

Considered
: A keeper-side shell recipe; an unattended switch in the program; a hold with a deadman (removed after review).

Rejected
: All three: the one program on the shared runner covers it.

About
: walleye-attend-program-touch

---


<a id="2026-11-19-1415-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Android on slot b, stock kernel, nothing flashed, adb up (boot_completed 1, 4385 mV). Display late-probe L1 tried once: shell up, all 13 display modules load with the shell alive, msm probes to the dpu mmap, no drm card, no panel line (research walleye-display-late-probe-l1-modules-load-no-drm-card); item walleye-try-display-late-probe done. My own timeout 200 cut display-late-probe.sh at step 7; steps 7-13 by hand; use 400+ next time.

Considered
: next: walleye-display-why-no-drm-card (read-only reads on L1); then walleye-tas2557-firmware-source and walleye-haptics-i2c-answers (ready, read-only from Android); L2 not needed; builder: z21 touch gpio section; walleye-ufs-android-regs needs a mem reader (coordinator)

About
: walleye-display-s6e3fa5

---


<a id="2026-11-19-walleye-builder-pmic-program"></a>
### walleye-builder: the PMIC watchdog try as one program

Entry date
: 2026-11-19

Done
: tests/attended/pmic-try.rs (23 steps) over tools/walleye-tries/src/pmic.rs: gates, reboot test first, bite last, prompts in the author's plain words, A then B fallback; shared phone/host helpers extended (run_partial, image_is_the_built_one); 29 tests with stand-in phone and host programs.

Considered
: Holding the init's restart with /tmp/hold at the S2 check (chosen after review); judging the bite by bootreason (recorded only: format unknown).

Rejected
: Copying touch's plumbing is accepted for now; a shared Lab type is queued (walleye-tries-shared-lab-plumbing).

About
: walleye-attend-program-pmic

---


<a id="2026-11-20-0230-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Android on slot b, stock kernel, nothing flashed, adb up (idle-android pass); L1 tried once (nothing flashed): the DRM master waits for c994000.dsi, deferred silently, its node has no vdd-supply; item walleye-display-why-no-drm-card done

Considered
: next: builder - L3 = L1 + vdd-supply on the dsi node (the 0.9 V rail read from the phone), then walleye-try-display-late-probe; touch gpio z21 section; walleye-ufs-android-regs needs a mem reader; pmic-wdt parked; ready for a keeper: walleye-attend-touch-unattended-run, walleye-tas2557-firmware-source, walleye-haptics-i2c-answers

About
: walleye-display-s6e3fa5

---


<a id="2026-11-20-walleye-builder-display-late-probe-l3-image"></a>
### walleye-builder: late-probe image L3 (vdd-supply on the dsi node)

Entry date
: 2026-11-19

Done
: Built L3 = L1 + vdd-supply (l1a) on dsi@c994000 with lpoco-bringup image bisect; build-display-late-l3-dtb.sh, display-late-l3.toml, check-display-late-l3.sh; gate, AVB pass, rebuild identical; programmer review applied. sha256 9360c0579f1350128b8f43573d9900f8c74e08e0dac21e15089a628f20924e08.

Considered
: A rail read from the dtbo: it names none; l1a chosen by analogy (PHY vdds, driver's 0.9 V).

About
: walleye-display-s6e3fa5

---


<a id="2026-11-19-drv2624-ported-from-porthole"></a>
### DRV2624 ported from porthole

Entry date
: 2026-11-19

Done
: Took porthole's patch 0018 onto v7.3 as an atomized series: binding (written here), driver (authorship kept), two fix commits after a programmer review (unbind work cancel, range checks, READ_ONCE, GPIOLIB), walleye dts node whose values match the stock overlay; per-chip record; host proof test seen failing and passing; no phone touched.

Considered
: Building a boot image and a try in this item (left to the next item, the part's i2c answer is read first).

Rejected
: Keeping porthole's patch verbatim with all fixes in the same commit: authorship and our changes must be separate commits. Adding a haptics table to device.toml now: the manifest model is lab-tools' (docs #638), not invented here.

About
: walleye-audio-haptics

---


<a id="2026-11-19-2330-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Android on slot b, stock kernel, nothing flashed, adb up (idle-android pass). L3 tried once from memory: shell up, 13 display modules load, c994000.dsi still deferred silently, no DRM card. Item walleye-try-display-late-probe-l3 done; lease released.

Considered
: next: builder/research - which msm dsi host get defers (source read, then L4 with dev_err_probe or another vdd rail); keeper next: walleye-attend-pmic-unattended-run, walleye-tas2557-firmware-source, walleye-haptics-i2c-answers

About
: walleye-display-s6e3fa5

---


<a id="2026-11-19-touch-program-enters-fastboot-itself"></a>
### touch program enters fastboot itself

Entry date
: 2026-11-19

Done
: Added host::to_fastboot and Touch::phone_is_in_fastboot and the step in touch-try.rs; after programmer review: no serial fails fast, adb state is checked before the reboot, the timeout and no-serial cases have tests.

Considered
: Reusing pmic.rs back_to_fastboot directly (it is private to Pmic; the shared-plumbing item will move both onto host.rs).

Rejected
: Reading the serial with unwrap_or_default: an empty serial reboots whatever adb sees.

About
: walleye-attend-program-touch

---


<a id="2026-11-20-walleye-builder-display-late-probe-l4-image"></a>
### walleye-builder: late-probe image L4 (pinctrl labels on real tlmm groups)

Entry date
: 2026-11-19

Done
: Built L4 from L3 (dtb: four overlay labels repointed to tlmm groups, stubs removed; display dts changed to match); scripts, series, check; test fails on L3 and passes on L4; gate, AVB pass; rebuild identical; programmer review applied. sha256 1dfeebe2c1b6867a0f3fb9f18094e3755e9933cee668dbb177d5af27ed1750d9.

Considered
: Changing gen-overlay-stubs.sh: not needed, it stubs only labels our dtb lacks; the display dts deletes the four generic stubs instead (the main dts keeps them).

Rejected
: A full kernel/dtb rebuild for the image: the L1..L3 line patches the previous image's dtb, so L4 differs from L3 in the dtb only.

About
: walleye-display-s6e3fa5

---


<a id="2026-11-19-1535-walleye-keeper-pmic-unattended-run"></a>
### PMIC program unattended run

Entry date
: 2026-11-19

Done
: Ran tests/attended/pmic-try.rs --log with stdin /dev/null on the lab machine: checks 1-3 (battery good, both images are the built ones, UFS off in both) pass; the run stopped at ask 4 (TWO_TESTS words) with 'nobody answered' before any boot, arming or bite. Phone untouched; idle-android passes afterwards (Android, adb device).

Considered
: Finding: the program asks the author BEFORE booting image A, so the shell, S2 type read and /tmp/hold steps (the item's 'must pass') do not run unattended; only the gates do. To exercise them unattended the program needs the first ask moved after the boot-A/shell/S2 checks, or a --no-ask-until-arm mode: builder work (tools/walleye-tries). Touch item walleye-try-z21-touch-events skipped: attended, its go expired (04:04 on 2026-11-19), author not present on this scheduled run.

About
: walleye-attend-program-pmic

---


<a id="2026-11-19-1540-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Android on slot b, stock kernel, nothing flashed, adb up, idle-android pass. Only the PMIC program's gates ran (no boot).

Considered
: next: builder reorders pmic-try asks (boot A before the first ask) then keeper reruns walleye-attend-pmic-unattended-run; walleye-tas2557-firmware-source, walleye-haptics-i2c-answers; touch needs a fresh go

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-adsp-q6-and-quaternary-mi2s-ported-from-porthole"></a>
### ADSP, q6 and Quaternary MI2S ported from porthole

Entry date
: 2026-11-19

Done
: Took porthole 0023, 0043, 0075, 0081-0083, 0085, 0159 onto v7.3 as eight patches with authorship kept (0006-0008 refitted at fuzz 3) and a ninth, the walleye dts (ADSP on, protection domain deleted on all seven services, LPASS SMMU, MultiMedia dais, Quaternary MI2S RX on SD1, pin groups); kernel/audio-adsp-q6/ with the part's record; host proof test tests/host/audio-adsp-q6-builds.sh seen failing (bad checksum) and passing; programmer review fixed: missing voice-service deletes, lost credits, test gaps, trap. No phone touched, dt/ unchanged.

Considered
: Porting 0084 whole (sound card and WCD934x codec nodes too); changing dt/ now.

Rejected
: The sound card node here: it names the TAS2557 amp and the codec, whose items come first. Porthole's pin labels: they collide with the overlay stubs, renamed. Marking the item done: its proof is a card in /proc/asound/cards on the phone, not reached.

About
: walleye-audio-haptics

---


<a id="2026-11-20-walleye-builder-display-late-probe-l5-image"></a>
### walleye-builder: late-probe image L5 (tlmm 94 reset gpio single claimant)

Entry date
: 2026-11-19

Done
: Found the second claimant of tlmm 94 (the vendor overlay's qcom,platform-reset-gpio on dsi0), wrote tests/host/display-reset-gpio-single-claimant.sh (fails on L4, passes on L5), built L5 by moving the mdss_dsi0 label onto a disabled stub; gate and AVB pass, rebuild identical, programmer review applied. sha256 fb813a9a702e11a2b3d6bd0b981dceecfb21fe0ca7947a03ebe45d62ed6c2ef5.

Considered
: Loading gpio-shared-proxy.ko from the shell: would work around, not remove, the second claimant.

Rejected
: Disabling dsi0: the panel is its child. Editing the overlay: the bootloader merges the phone's own.

About
: walleye-display-s6e3fa5

---


<a id="2026-11-19-walleye-builder-pmic-first-ask"></a>
### pmic-try: first ask after boot

Entry date
: 2026-11-19

Done
: Moved the TWO_TESTS ask in tests/attended/pmic-try.rs to after boot image A, the shell and the S2 type read; the reboot-test-first, bite-last order and the words are unchanged.

Considered
: Moving the REBOOT ask too: no, it already follows the checks.

Rejected
: Splitting TWO_TESTS wording: it reads fine after boot.

About
: walleye-attend-program-pmic

---


<a id="2026-11-19-walleye-builder-image-l6-stripe-drawer"></a>
### walleye-builder: image L6 (stripe drawer)

Entry date
: 2026-11-19

Done
: Built the stripe drawer and image L6 from L5; programmer review fixed a struct size, logging and release; selftest, gate, rebuild identical.

Considered
: modetest; a libdrm dumb-buffer program

Rejected
: modetest: no aarch64 build; libdrm program: a library to cross-build where fbdev needs only ioctls

About
: walleye-display-s6e3fa5

---


<a id="2026-11-19-walleye-drv2624-image-built"></a>
### DRV2624 test image built

Entry date
: 2026-11-19

Done
: build/build-drv2624.sh and walleye-drv2624.config; boot-drv1.img built from z21 with the series applied in a new kernel tree, checks and review done, no phone touched.

Considered
: Driver as a module in the ramdisk.

Rejected
: A module: the initramfs carries no modules, so built in as for every image.

About
: walleye-audio-haptics

---


<a id="2026-11-20-0100-walleye-keeper-pmic-run-two"></a>
### PMIC program run 2: boot A and shell pass, check 6 fails

Entry date
: 2026-11-19

Done
: Ran tests/attended/pmic-try.rs unattended (stdin /dev/null) after the builder moved the first ask. First attempt stopped at step 4: phone idle on Android, not in fastboot; I ran adb reboot bootloader and reran. Gates 1-3, boot image A, shell answers pass; check 6 stopped: wdt-state pmic=none. Read from the shell: pm8916-wdt probed, /dev/watchdog0/1 exist, but the watchdog class devices have no identity attribute (no WATCHDOG_SYSFS), so the identity match fails. Nothing armed, nothing flashed. The image's own 180 s self-reboot returned the phone to Android slot b, boot_completed 1, adb up.

Considered
: next: builder walleye-wdt-state-without-sysfs-identity, then rerun; program could enter fastboot itself from Android

About
: walleye-attend-program-pmic

---


<a id="2026-11-19-walleye-tries-one-lab-type-for-the-shared"></a>
### walleye-tries: one Lab type for the shared plumbing

Entry date
: 2026-11-19

Done
: Moved shell, script, serial, battery, android-back and to-fastboot into walleye_tries::lab::Lab; touch and pmic hold one. host::in_fastboot returns Result so an unrunnable fastboot fails at once; serial_of moved to host; unreadable device.toml named. pmic-try.rs starts with a phone-is-in-fastboot step (no adb reboot bootloader by hand). 32 tests pass, clippy clean.

Considered
: Closure-returning methods on Lab itself (would change both entry files)

Rejected
: Kept thin delegating step methods on Pmic and Touch so entry files stay unchanged

About
: walleye-attend-program-pmic

---


<a id="2026-11-19-wdt-state-and-the-petter-find-watchdogs-by"></a>
### wdt-state and the petter find watchdogs by device link when sysfs has no identity

Entry date
: 2026-11-19

Done
: init-wdt1: the petter and wdt-state take the identity file when present, else the device link (*:watchdog = PMIC pon@800, *.watchdog = qcom_wdt SoC). Host selftest +4 cases without identity files, incl. PMIC-only chooses nothing (all pass); target busybox has CONFIG_READLINK. Programmer review: no blocking findings; open risk: the real readlink names are assumed from the item note, to be confirmed on the phone. Images rebuilt into ~/Projects/walleye-build/images-wdt1-sysfsless: A 9dfea09637a813fa677449780ac475a3b859e81135a056fadd8811dadc2f40b4, B 15f5e97d1ac4185fd4a3a5dae3b874cd5ee0267e694a4b454f9889d7efefe933 (earlier images-wdt1 untouched). Item stays open: its proof is the phone try.

Rejected
: enabling WATCHDOG_SYSFS: a ramdisk change is smaller and keeps the kernel as mailed

About
: walleye-attend-program-pmic

---


<a id="2026-11-19-tries-read-device-toml"></a>
### Tries read device.toml

Entry date
: 2026-11-19

Done
: walleye-try-settings-into-device-toml: settings.rs rewritten over dev()/proc(), entry files on lpoco-attended v0.32.0, device.toml keys added, stand-in tests on Settings::stand_in; 31 tests, clippy, fmt, both --dry-run pass, a missing key fails the dry run naming it. The real run needs build/images linked to ~/Projects/walleye-build in the lab clone.

Considered
: Checking the declared sha256 in code too: the SHA256SUMS check already verifies; left.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-battery-floor-into-device-toml"></a>
### Battery floor into device.toml

Entry date
: 2026-11-19

Done
: Declared [health] battery_floor_mv and battery_source; programs read the floor with dev(); battery-ok.sh reads floor and tool names from the manifest, BATTERY_MIN_MV gone.

Rejected
: Keeping a 3700 default in the script: a missing floor would pass blind; it is skip now. Rewriting battery-ok.sh in Rust: the author said shell stays.

About
: walleye-attend-program-touch

---


<a id="2026-11-20-0300-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Android on slot b, stock kernel, nothing flashed, adb up (idle-android pass). Touch program's unattended run done (z21 booted once from memory, EVENTS-READY, no author, phone back on Android). Gap: touch-try.rs lacks an enter-fastboot step (item walleye-touch-program-enter-fastboot). lpoco lab suite latest does not apply: this phone has no login.

Considered
: next: builder - touch-program-enter-fastboot, L3 dsi vdd-supply, z21-hold-init; keeper next: walleye-attend-pmic-unattended-run, walleye-tas2557-firmware-source, walleye-haptics-i2c-answers

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-1600-walleye-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: L4 tried once from slot b, nothing flashed: dsi binds, panel defers on reset-gpios (shared-GPIO proxy), no DRM card. Phone on Android slot b, stock kernel, idle-android pass.

Considered
: next: touch try (go open 2026-11-19); an L5 for the tlmm 94 proxy (walleye-display-late-probe-l5-gpio-shared-proxy); then walleye-attend-pmic-unattended-run. Suite not read: no login (no Linux userland on this phone, so no password file is needed).

About
: walleye-display-s6e3fa5

---


<a id="2026-11-19-2000-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Android on slot b, stock kernel, nothing flashed, adb up. Tried walleye-tas2557-firmware-source: shell user cannot read the vendor firmware (permission denied); stopped, recorded on the item. Suite not read: no login (no Linux userland on this phone, so no password file is needed).

Considered
: next: tas2557 firmware from the factory image's vendor.img on the host (no phone); keeper walleye-attend-pmic-unattended-run; walleye-haptics-i2c-answers

About
: walleye-first-fastboot-boot

---


<a id="2026-11-20-0100-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Android on slot b, stock kernel, nothing flashed, idle-android pass. L5 tried once from memory: panel binds, DRM card0 with DSI-1 connected 1080x1920, shell alive, 13 modules load. Item walleye-try-display-late-probe-l5 done; lease released. Suite not read: no login (no Linux userland on this phone, so no password file is needed).

Considered
: next: builder/coordinator - panel enable and a frame (modetest or fbcon) one try, then ask the author to look; keeper next: walleye-modem-mss-proof, walleye-attend-pmic-unattended-run, walleye-tas2557-firmware-source, walleye-haptics-i2c-answers

About
: walleye-display-s6e3fa5

---


<a id="2026-11-19-2330-walleye-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Re-read the TAS2557 firmware pull on the host: sha256 ffadec7e...b8107b0 and 101481 bytes still match the 2026-11-19 note; no porthole copy exists on this host, so the hash-match proof of walleye-tas2557-firmware-source still has nothing to compare to. Phone not touched this run: lpoco lab phone and suite do not apply (this phone has no login, no password file is needed). Phone as the last hand-over left it: Android on slot b, stock kernel, nothing flashed.

Considered
: next: walleye-try-display-stripes-unattended (rank 2, unattended) and walleye-attend-pmic-unattended-run; the firmware item waits on a porthole hash to compare

About
: walleye-audio-haptics

---


<a id="2026-11-20-0430-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Android on slot b, stock kernel, nothing flashed, adb up (idle-android pass), battery 4333 mV; L6 tried once: stripes drawn by fbdev, connector connected/enabled, panel init commands sent without error; item walleye-try-display-stripes-unattended done in part (glass, drawer exit code unread). Suite not read: no login (no Linux userland on this phone, so no password file is needed).

Considered
: next: builder walleye-display-stripes-script-detach, then rerun the L6 try for the exit code and hold; attended look only after; keeper walleye-attend-pmic-unattended-run waits on the builder's ask move

About
: walleye-display-s6e3fa5

---


<a id="2026-11-20-0110-walleye-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Android on slot b, stock kernel, nothing flashed, adb up (boot_completed 1). PMIC try run 2 booted image A from memory and ended by its self-reboot; no arming. Suite not read: no login (no Linux userland on this phone, so no password file is needed).

Considered
: next: builder walleye-wdt-state-without-sysfs-identity (and walleye-display-stripes-script-detach), then keeper reruns walleye-attend-pmic-unattended-run; L6 stripes exit code still unread

About
: walleye-first-fastboot-boot

---


<a id="2026-11-20-0400-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Android on slot b, stock kernel, nothing flashed, adb up, idle-android pass. Touch program unattended run 2 clean (no hand step). Suite not read: no login (no Linux userland on this phone, so no password file is needed).

Considered
: next: keeper walleye-attend-pmic-unattended-run, walleye-tas2557-firmware-source, walleye-haptics-i2c-answers; builder z21-hold-init, L3 dsi vdd-supply; no password file is needed: this phone has no login for lpoco lab suite or phone (AGENTS.md, lab PR 505)

About
: walleye-attend-program-touch

---


<a id="2026-11-19-1540-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Android on slot b, stock kernel, nothing flashed, adb up. Touch try on z21 attended run passed (3593 EV_ABS events, Synaptics S3708AR). Suite not read: no login (no Linux userland on this phone, so no password file is needed).

Considered
: next: keeper walleye-attend-pmic-unattended-run (needs builder to move the TWO_TESTS ask), walleye-tas2557-firmware-source and walleye-haptics-i2c-answers (read over adb and the mainline shell, no password file); builder z21-hold-init; password file for lpoco lab

---


<a id="2026-11-19-1610-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Android on slot b, stock kernel, nothing flashed, adb up and now left rooted-debugging as the author set it. TAS2557 PG21 firmware pulled read-only to ~/lab-material/walleye/tas2557 (mode 600, never git). Suite not read: no login (no Linux userland on this phone, so no password file is needed).

Considered
: next: walleye-attend-pmic-unattended-run, walleye-haptics-i2c-answers, walleye-tas2557-driver; builder z21-hold-init; no password file is needed: this phone has no login for lpoco lab suite or phone (AGENTS.md, lab PR 505)

About
: walleye-audio-haptics

---


<a id="2026-11-20-0600-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Android on slot b, stock kernel, nothing flashed, adb up, 4370 mV. drv1 tried a second time: DRV2624 bound at 0-005a, id 0x03; item walleye-haptics-i2c-answers done. Suite not read: no login (no Linux userland on this phone, so no password file is needed).

Considered
: next: builder walleye-display-stripes-script-detach, then L6 rerun (walleye-try-display-stripes-unattended-2, unattended); the haptics effect try (play an effect, rail unmeasured) wants a builder row; no password file is needed: this phone has no login for lpoco lab suite or phone (AGENTS.md, lab PR 505)

About
: walleye-audio-haptics

---


<a id="2026-11-19-1830-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Android on slot b, stock kernel, nothing flashed, adb up, 4383 mV, idle-android pass. Took walleye-try-display-stripes-unattended-2: L6 booted by fastboot from memory, drawer detached ran 60.3 s, exit 0, done. Suite not read: no login (no Linux userland on this phone, so no password file is needed).

Considered
: next: builder walleye-display-late-probe-poll-stripes-rc; then walleye-attend-program-display (attended look); the PMIC unattended run (walleye-attend-pmic-unattended-run) is ready; no password file is needed: this phone has no login for lpoco lab suite or phone (AGENTS.md, lab PR 505)

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-2000-walleye-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Android on slot b, stock kernel, nothing flashed, adb up, battery 4376 mV. drv1 tried once: DRV2624 answers at 0-005a (i2c-0), id 0x03, input registered. Item walleye-haptics-i2c-answers in progress (test itself not run). Suite not read: no login (no Linux userland on this phone, so no password file is needed).

Considered
: next: close the haptics item on the dmesg evidence or one more try that lists 0-005a/driver and the supply; then the next ready row is walleye-modem-mss-proof. The drv1 init restarts at 180 s even with /tmp/hold touched.

About
: walleye-audio-haptics

---


<a id="2026-11-19-late-probe-poll-stripes-rc"></a>
### display-late-probe polls for stripes-rc

Entry date
: 2026-11-19

Done
: display-late-probe.sh waits STRIPES_SECONDS then polls the drawer log every STRIPES_POLL (3) s for up to STRIPES_GRACE (40) real s for stripes-rc; selftest has a late drawer (seen failing before the change) and a never-reporting one (bounded fail). Real L6 run queued for the keeper.

Considered
: a longer fixed sleep

Rejected
: a longer fixed sleep: still a guess, and slow on every pass

About
: walleye-display-s6e3fa5

---


<a id="2026-11-19-walleye-keeper-pmic-run-three"></a>
### PMIC program run 3: steps 1-7 pass on the rebuilt pair

Entry date
: 2026-11-19

Done
: Ran tests/attended/pmic-try.rs for real with the rebuilt images (images-wdt1-sysfsless, sha256 checked; a build/images link to ~/Projects/walleye-build made in the worktree, untracked). Checks 1-3 pass; step 4 fastboot, step 5 image A booted with its banner, check 6 shell answers, check 7 pass: watchdog1 probed, S2 type 0x07, firmware type 0x1. Run stopped at ask 8 (nobody answered), as designed. wdt-state in the ramdisk read pmic=watchdog1 soc=watchdog0 s2-enabled=no without sysfs identity: the fix works on the phone. Way back: the ramdisk has no self-reboot and plain reboot did not leave it; reboot -f then sysrq b over the telnet shell took the phone to Android slot b.

Considered
: Image A's ramdisk stays up until told: the program's end after an unanswered ask leaves the phone in the test ramdisk, off adb and fastboot; a way back (reboot -f / sysrq b via the shell) is not in the program: a builder row. lpoco lab suite has no password file (no login on this phone).

About
: walleye-attend-program-pmic

---


<a id="2026-11-20-1200-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Android on slot b, stock kernel, nothing flashed, adb up, 4385 mV, boot completed. PMIC program run 3: steps 1-7 pass on the rebuilt images; items walleye-attend-pmic-unattended-run and walleye-wdt-state-without-sysfs-identity done.

Considered
: next: the author's one command tests/attended/pmic-try.rs (reboot and bite tests); a builder row so the program takes the phone out of the test ramdisk when an ask goes unanswered (reboot -f then sysrq b over the shell); then the display stripes poll and L6 rerun; next ready: walleye-modem-mss-proof (20), walleye-slpi-boot-qrtr (21)

About
: walleye-first-fastboot-boot

---


<a id="2026-11-20-1300-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Android on slot b, stock kernel, nothing flashed or written; adb root restarted adbd (Android is throw-away). Read-only pull of modem_a/b, fsg, fsc, modemst1/2 into ~/lab-material/walleye/modem-2026-11-19; modem_b holds mba.mbn and modem.mdt+b00-b27. walleye-modem-mss-proof host step done.

Considered
: next: builder row for a remoteproc_mss test image (dts node, rmtfs, firmware in ramdisk), then one try on slot b; suite latest needs the phone password file at ~/.config/devlab/google-walleye/password (not present), so no suite run this time; next ready: walleye-slpi-boot-qrtr (21)

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-walleye-builder-display-procedure"></a>
### Display try as one Rust procedure

Entry date
: 2026-11-19

Done
: procedures/display-stripes-on-the-pixel-2.rs on lpoco-attended v0.32.1 with steps in tools/walleye-tries/src/display.rs: gate, fastboot, boot L6, wait_for_gadget (library), shell polled and hold set with an on-phone deadman, modules loaded in list order with rc and liveness each, connector poll, expectation said, detached drawer polled to 'drew', look_for, drawer end rc 0 (60 s grace before the hold is released), Android back. Phone not touched. 48 stand-in tests, clippy, fmt, lpoco-attended check and --dry-run pass; programmer review found 5 defects, fixed.

Considered
: library boot_once/back_to_known_good/read_dmesg/check_probe go through devlab phone, which needs a login this phone lacks: used wait_for_gadget and look_for only

Rejected
: tests/host/display-late-probe.sh (reads the drawer result too early); a fixed sleep for the hold

About
: walleye-display-s6e3fa5

---


<a id="2026-11-19-2130-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Real unattended run of procedures/display-stripes-on-the-pixel-2.rs: steps 1-12 passed, stopped at look_for with 'nobody answered'; phone restarted by the image's deadman into Android on slot b (adb device up). Stock kernel, nothing flashed or written. Log: ~/Projects/walleye-build/display-real.log (first try failed at once on a --log path with AGENT_BUILD unset; nothing ran).

Considered
: next: the program's stop at look_for leaves the phone in the test image until the deadman - it should reboot itself back when nobody answers (for the lane coordinator); suite latest needs ~/.config/devlab/google-walleye/password; next ready: walleye-slpi-boot-qrtr (21)

About
: walleye-display-s6e3fa5

---


<a id="2026-11-19-pmic-program-the-way-back-as-the-last-act"></a>
### PMIC program: the way back as the last act

Entry date
: 2026-11-19

Done
: tools/walleye-tries watch.rs: a real run of pmic-try.rs is watched by a parent that re-runs the program as a child, then runs Lab::way_back (already Android: nothing; fastboot: fastboot reboot; test shell: reboot -f, then echo b > /proc/sysrq-trigger; else the power-hold sentence, exit non-zero) and exits with the child's code, only if the child acted on the phone (marker file). 61 stand-in tests, clippy, fmt, dry-run lists the step. Programmer review applied: marker, no duplicate in the child, serial error falls through, signal exit codes.

Considered
: library back_to_known_good (systemd userland: does not fit the telnet shell); atexit hook; a library on_stop hook (lab-tools, not mine)

Rejected
: in-process wrapping of steps: the runner calls process::exit on a failed step or unanswered ask and Ctrl-C kills the process, nothing runs after

About
: walleye-attend-program-pmic

---


<a id="2026-11-19-walleye-pmic-program-ab-and-witnesses"></a>
### PMIC program: Image type, A-to-B fallback test, boot reason and slot read

Entry date
: 2026-11-19

Done
: pmic.rs: an Image type (A, B) replaces loose paths; a stand-in test that A not showing a banner leads to B and says so (and keeps B for the second boot; both failing names image B); a new step after the bite pass reads ro.boot.bootreason and ro.boot.slot_suffix from Android and records them (unread when adb gives nothing). 64 tests pass, clippy -D warnings and fmt clean, --dry-run passes (26 steps). Default images already are the rebuilt sysfsless pair via device.toml [images.wdt1-a/b].

Rejected
: a failing step when the slot or reason is unread: the bite's own witnesses stand, so it is said, not judged

About
: walleye-attend-program-pmic

---


<a id="2026-11-19-1855-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Android on slot b, stock kernel, nothing flashed. Ran the display stripes procedure once under the go; stripes drawn, no witness answer came back, so the procedure itself timed out waiting for the relay (research walleye-display-stripes-try2-no-answer); the author did look and answered at once, his words in research walleye-display-stripes-look-result: the glass lights, fbcon text visible, the stripes flashed briefly.

Considered
: next: re-run when the author is confirmed at the glass and a relay is live (ask him to answer straight to the keeper); else walleye-slpi-boot-qrtr (21)

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-walleye-builder-display-at-boot"></a>
### Display at boot image B1 built

Entry date
: 2026-11-19

Done
: init-display, build-display-at-boot-image.sh, tests/host/display-at-boot-init.sh (behavioural, mutants fail); B1 built, rebuild identical, reviewed

Considered
: building the modules into the kernel (a new kernel build)

Rejected
: built-in DRM: it moves the display probe before the shell, which is what lost the shell in d1; init-loaded modules keep the shell alive

About
: walleye-display-s6e3fa5

---


<a id="2026-11-19-walleye-builder-ufs-match-prints"></a>
### walleye-builder: the matched UFS image prints the host and PHY registers, read-only

Entry date
: 2026-11-19

Done
: walleye-ufs-match-prints: HCS/HCE at the version read, PCS+0x130 after PCS ready; image rebuilt (sha256 in the backlog note), identical rebuild, build-ufs-match.sh counts the two new strings (5). Programmer review clean; its one point (the PHY value is post-init, not a leftover) is in the commit message and the note. Never booted.

Considered
: reading the PHY before phy_init (clocks are off there: a fault risk)

Rejected
: none beyond that

About
: walleye-ufs-match-android-z

---


<a id="2026-11-19-walleye-research-ufs-solution-extracted"></a>
### walleye-research: the UFS solution extracted from Android

Entry date
: 2026-11-19

Done
: Closing table of Android's UFS path against the matched image after the gaps (walleye-ufs-solution-table); go note refreshed with the rebuilt image's sha and all gap findings.

Considered
: Naming the image 'sha pending': not needed, the prints build landed (#555).

About
: walleye-ufs-match-android-z

---


<a id="2026-11-19-walleye-builder-the-ufs-try-as-one-rust"></a>
### walleye-builder: the UFS try as one Rust procedure

Entry date
: 2026-11-19

Done
: walleye-attend-program-ufs: procedures/ufs-matched-image-on-the-pixel-2.rs over lpoco-attended v0.32.1, steps in tools/walleye-tries/src/ufs.rs, values in device.toml ([images.ufs-match], [procedures.ufs-matched-image-on-the-pixel-2]). The UFS-on boot step holds its own gate (sha256 and go rechecked right before the boot); the go is read from the item's row and must name the image's sha256; read only, watcher runs the way back. Not yet run for real: queued for the keeper without a go.

Considered
: go read by tad row parsing; a watcher parent for the way back (as the PMIC try)

Rejected
: date -d on go_until (reads 'tomorrow' as a go that never ends: strict date shape only); weakening or skipping tests/host/ufs-off-image.sh (untouched); the go check only as an earlier step (the boot step rechecks)

About
: walleye-ufs-match-android-z

---


<a id="2026-11-19-2130-walleye-keeper-banner-shell-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Took walleye-attend-program-ufs. lpoco-attended run ufs-matched-image-on-the-pixel-2 (no go) stopped at check 1 (battery: no voltage from adb or fastboot), phone untouched. The phone is NOT on Android as the last hand-over said: USB shows 1d6b:0104 'Pixel 2 walleye (mainline banner shell)' serial walleye-first-boot (enp10s0f3u2i2 172.16.43.2), not fastboot, no adb. Nothing flashed or written. Suite cannot run (no ~/.config/devlab/google-walleye/password).

Considered
: next: whoever left the banner-shell image on brings the phone back to Android by its way back, then re-run the UFS no-go run; item stays in-progress.

About
: walleye-attend-program-ufs

---


<a id="2026-11-19-2100-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: walleye-attend-program-ufs proven: real unattended run of the UFS procedure stopped at 'no go' and the phone came back to Android; nothing flashed, slot b, stock kernel, Android running (adb up)

Considered
: next: walleye-ufs-card-fw-rev-read (1, read-only adb root), walleye-display-at-boot try (4), pmic unattended run 4 (3); suite latest needs the phone password file (not present)

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-2300-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Took walleye-tas2557-firmware-source (rank 1). Re-checked: pulled blob ~/lab-material/walleye/tas2557/tas2557s_PG21_uCDSP.bin sha256 ffadec7e...06b8107b0 intact. Porthole's tree on the host carries only patches and an APKBUILD that installs the file from a package source dir that is not on the host and pins no hash for it, so the hash-match proof still has no reference. Phone untouched: Android on slot b, stock kernel, nothing flashed.

Considered
: next: item stays open; the proof needs porthole's TAS2557 firmware hash (its docs/BLOBS.md, not on host) or a second pull of tas2557s_uCDSP.bin; the driver try can use the pulled file meanwhile. Next keeper item: walleye-attend-pmic-unattended-run waits on a builder change; then walleye-modem-mss-proof.

About
: walleye-audio-haptics

---


<a id="2026-11-20-1400-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Android on slot b, stock kernel, nothing flashed; B1 tried once unattended from fastboot (13/13 display modules ok, DSI-1 connected, backlight write fails -110, glass not looked at); phone returned by the init's deadman. Tooling note: the run needs build/images linked to ~/Projects/walleye-build and the phone password file is still missing (suite and phone root unavailable).

Considered
: next: author's look at B1 (one command), then the backlight -110 on the dsi cmd dma (research row); next ready: walleye-ufs-card-fw-rev-read (1), walleye-attend-pmic-unattended-run-4 (3)

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-2045-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Android on slot b, stock kernel, nothing flashed or changed. Read the UFS card read-only with adb root: SK hynix H28U74301AMR rev D003 (research walleye-ufs-card-revision); risk not known. walleye-ufs-card-fw-rev-read done.

Considered
: next: add the card line to research walleye-ufs-go-note's risk paragraph (coordinator or next keeper); walleye-display-at-boot waits on the author's look (one command); next ready: walleye-attend-pmic-unattended-run-4 (3). Phone password file still missing (suite unavailable).

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-2130-walleye-keeper-how-the-phone-stands-pmic-run4"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: PMIC program unattended run 4 passed: stopped at the first ask, phone left on Android slot b, stock kernel, nothing flashed. Tooling: build/images must link to ~/Projects/walleye-build (the dir itself); the phone password file is still absent (suite not read: no login).

Considered
: next: author's look at B1 display (one command); then PMIC attended try walleye-try-pmic-wdt-v1 (one command); ready: display-at-boot, slpi-boot-qrtr(21)

About
: walleye-attend-program-pmic

---


<a id="2026-11-19-1957-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Nothing changed: Android on slot b, stock kernel, nothing flashed, in Android per phone-state (adb device). Top ready item walleye-display-at-boot waits only on the author's look (attended, no go open); walleye-try-ufs-match's go window not read as open and it is risk-unknown, so not run; the sysfs-backlight item has no prepared program. Suite and phone root still unavailable (no phone password file).

Considered
: next: author's look at B1 (one command procedures/display-at-boot-on-the-pixel-2.rs); a prepared B1 backlight-write program for walleye-display-backlight-sysfs-write; phone password file at ~/.config/devlab/google-walleye/password

About
: walleye-display-at-boot

---


<a id="2026-11-19-2140-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Android on slot b, stock kernel, nothing flashed. Matched UFS image tried once read only: version 3.1.0, PHY table ok, link stuck HS_GEAR1 HIBERN8; phone back on Android by itself. B1 display still waits on the author's look.

Considered
: next: why the link stays in HS_GEAR1/HIBERN8 (research); walleye-display-at-boot author's look; the coordinator decides a second UFS try

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-walleye-builder-display-look-b2"></a>
### Display look image B2 and the procedure built

Entry date
: 2026-11-19

Done
: tools/walleye-stripes: plan() and KDSETMODE on /dev/tty0 (KD_GRAPHICS while held, KD_TEXT after, also after a failed draw), console state in its log; build/build-display-look-image.sh builds B2 = B1 + the drawer (control byte-for-byte, AVB, UFS-off gate, rebuild identical, b9dbd162...); walleye-tries display_boot: backlight write, stripes held, console checks, 5 new tests; procedures/display-at-boot-on-the-pixel-2.rs on B2 with two look_for; all pins to lpoco-attended v0.35.1

Considered
: shipping B1's look first and the stripes after: the drawer part was cheap (one plan function, one ioctl)

Rejected
: a separate L7 image for the KD fix: B2 carries it and is what the author looks at; running the aarch64 drawer on the host to test: not possible, its logic is the plan tests and the strings check in the image build

About
: walleye-display-s6e3fa5

---


<a id="2026-11-20-1500-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Android on slot b, stock kernel, nothing flashed; B2 tried once unattended from fastboot by the real procedure (13/13 modules ok, DSI-1 connected, panel init and backlight -110 as in B1, stopped at look 1 'nobody answered'); phone returned to Android only by the init's 600 s deadman, not by the run.

Considered
: next: the procedure's way back when it stops at an ask (so the bar's 'phone back on Android' holds without waiting 10 min), programmer review, then tell the Top Coordinator: ready, one command; the -110 on the dsi cmd dma (research walleye-display-backlight-timeout); next ready after: walleye-ufs-card-fw-rev-read, walleye-attend-pmic-unattended-run-4. Tooling: phone password file missing.

---


<a id="2026-11-19-walleye-builder-l7"></a>
### Builder: image L7 and the display look with a way back

Entry date
: 2026-11-19

Done
: Built L7 (L6 + the KD_GRAPHICS drawer, build/build-display-l7-image.sh, control byte for byte, rebuild identical); rewrote procedures/display-stripes-on-the-pixel-2.rs as the watched look (look 1 kernel log, look 2 stripes held) on lpoco-attended 0.35.1; display.rs gained the console-mode checks, the two expect texts, the touch mark and the way_back step; 117 tests, clippy, fmt, dry-run (18 steps), check --host ok; programmer review; queued the keeper's unattended run for real.

Considered
: Making B2 the base of the look (init-display loads the modules itself): B2 is not a good look yet (DSI -110, SMMU faults, pclk0 rcg warning), so L6's load order leads.

Rejected
: A new L6-style build script copy per image: this one takes its control from L6's own ramdisk, so the next drawer change needs no new control.

About
: walleye-display-s6e3fa5

---


<a id="2026-11-19-2240-keeper-l7-run"></a>
### Keeper L7 stripes run: 18/18, looks answered by a file

Entry date
: 2026-11-19

Done
: Took walleye-display-look-l7 (rank 1): dry-run 18 steps ok, then the real run with --answer-limit 120: 18/18 passed, the way back left the phone on Android (idle-android passes). Both looks were answered ok by a file written by user 1000, not by the keeper, so the unanswered-stop was not exercised. Android on slot b, stock kernel, nothing flashed.

Considered
: next: re-run with nobody answering, or ask the author whether he answered and what he saw on the glass; then the others by rank. Tooling: build/images -> ~/Projects/walleye-build needed per worktree; phone password file missing.

About
: walleye-display-s6e3fa5

---


<a id="2026-11-19-walleye-builder-ufs-link-works-slow"></a>
### walleye-builder: the UFS link check reads, it does not fail on a low gear

Entry date
: 2026-11-19

Done
: the_link_is_read replaces the HS-G3 check: three results (full speed, works slow, down); try 1's real link.txt reads as works, slow; stand-in tests for gear 1, gear 3, down and BROKEN; check and dry-run pass

Rejected
: failing on any gear below 3 (try 1's only FAIL, the card read fine); treating only OFF as down (the reviewer: BROKEN is down too)

About
: walleye-ufs-match-android-z

---


<a id="2026-11-19-2245-keeper-l7-unanswered-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Android on slot b, stock kernel, nothing flashed; L7 unanswered run for real passed (unanswered look 1 -> phone back by the watcher in ~24 s); item walleye-display-look-l7-unanswered-run done

Considered
: next: walleye-display-backlight-sysfs-write has nothing left to run (record done, look bundled); next ready: walleye-display-look-b2, walleye-slpi-boot-qrtr, walleye-nfc-nxp-nci-node. Tooling: phone password file ~/.config/devlab/google-walleye/password still missing (lpoco lab phone sh / suite unavailable).

About
: walleye-first-fastboot-boot

---


<a id="2026-11-19-2130-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Took the lease, read the queue. Android on slot b, stock kernel, nothing flashed, not in fastboot (lpoco lab fastboot state). Took no item: the first ready row (walleye-display-backlight-sysfs-write) is already recorded and waits on the author's look; the rank-1 walleye-display-delay-bisect has no image, procedure or tad records yet, and lpoco lab phone/suite cannot run: ~/.config/devlab/google-walleye/password is missing (a secret, not made by a keeper). Nothing on the phone changed.

Considered
: next: someone makes the delay-bisect procedure (one RAM boot per delay 5/15/25/35/50 s, read-only reads first) and a way back by the watcher on an unanswered ask (decision 2026-11-19-walleye-l7-way-back-by-the-watcher); the phone password file written by the author or coordinator; then a keeper takes walleye-display-delay-bisect.

About
: walleye-display-s6e3fa5

---


<a id="2026-11-19-ci-checks-device-toml-with-the-newest-lpoco-lab"></a>
### CI checks device.toml with the newest lpoco-lab

Entry date
: 2026-11-19

Done
: Copied device-template PR 36's check (script, its stand-in test, the device-toml job) into this lab's CI; ran the test, the real check on main's device.toml and on a copy with an unknown key.

Considered
: Writing it again here; a pinned lpoco version (lab.toml is private, the host follows releases).

Rejected
: Pinning a version: the host follows each release within minutes, so the newest release is the reader that matters.

About
: walleye-attend-program-touch

---


<a id="2026-11-19-walleye-builder-delay-bisect-build"></a>
### Delay bisect build

Entry date
: 2026-11-19

Done
: init-display-delay, build-display-delay-images.sh (five images, all checks pass, rebuilt identical), tests/host/display-delay-init.sh, walleye-tries display_delay.rs (scoring from the reached line, settled read, every module must say ok), procedures/display-delay-bisect-on-the-pixel-2.rs, device.toml keys, README; programmer review: 3 findings fixed

Considered
: Reading the mmcc/autorefresh registers before the load (optional in the bisect item): left to the keeper run

About
: walleye-display-s6e3fa5

---


<a id="2026-11-19-2345-how-the-phone-stands-after-delay-bisect"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: Android on slot b, stock kernel, nothing flashed. The display passes on mainline (L7 looks seen by the author). Delay bisect ran unattended for real, 5 RAM boots: the signs (SMMU faults, rcg warning, DSI -110) show at 5 s and 15 s and are zero from 25 s; item done. The older hand-over 2026-11-20-1500 predates L7 and is stale.

Considered
: next: narrow 15-25 s or reserve the splash region with simple-framebuffer (decision 2026-11-19-walleye-display-early-load-splash-handover); then walleye-slpi-boot-qrtr, walleye-nfc-nxp-nci-node. Tooling: phone password file ~/.config/devlab/google-walleye/password missing (lpoco lab phone/suite); a keeper worktree needs build/images -> ~/Projects/walleye-build.

About
: walleye-display-s6e3fa5

---


<a id="2026-11-20-0005-walleye-keeper-how-the-phone-stands-pmic-run5"></a>
### How the phone stands

Entry date
: 2026-11-19

Done
: PMIC program unattended run 5 (answer limit 120) passed: stopped at the first ask, phone back on Android slot b, stock kernel, nothing flashed or armed. Top ready row walleye-display-backlight-sysfs-write was already tried on B2 (waits on the author's look), so the rank-1 item was taken. Tooling: build/images needs a link to ~/Projects/walleye-build; phone password file still absent.

Considered
: next: author's one command for the PMIC attended try (walleye-try-pmic-wdt-v1); display look via walleye-display-look-l7; next ready after: walleye-ufs-card-fw-rev-read

About
: walleye-attend-program-pmic

---


<a id="2026-11-20-walleye-tries-flakes"></a>
### walleye-tries flaky tests fixed

Entry date
: 2026-11-19

Done
: Reproduced the ETXTBSY and sysrq flakes under CPU load, wrote fixture::executable and fake::phone_marking, moved the reboot, sysrq and fastboot way-back tests to restart markers; programmer review applied (best-effort comment, /proc panic, simpler labs, marker write error shown); 50 of 50 loaded full-suite runs pass.

Considered
: Locking every spawn; longer margins.

Rejected
: Retries.

About
: walleye-attend-program-touch

---


<a id="2026-11-20-walleye-builder-splash-region-dts"></a>
### Splash region dts and image B-s5

Entry date
: 2026-11-19

Done
: Built B-s5: B-d5 with the splash region reserved and a simple-framebuffer in its dtb; source dts, build script and dtb test written, checks ok, rebuild identical, reviewed; try queued behind a small procedure change (image name).

Considered
: Compiling the new dts in the display kernel tree: refused by missing fuel-gauge labels, so B-d5's dtb is edited as L4 was from L3. Changing the Rust delay procedure here: left as its own item.

Rejected
: Putting the try on the keeper's queue now: the delay procedure only knows b-dN images.

About
: walleye-display-s6e3fa5

---


<a id="2026-11-20-delay-bisect-takes-the-image-s-name-prefix"></a>
### Delay bisect takes the image's name prefix

Entry date
: 2026-11-20

Done
: Added image_prefix to the display delay bisect: DelayImage carries its name, settings read images.PREFIX+delay, device.toml records the default b-d; B-s5 runs as delays=5, image_prefix=b-s.

Considered
: an optional key (dev/proc cannot read a missing key, so the default sits in device.toml)

Rejected
: a second procedure for the splash image: a copy of the same steps

About
: walleye-display-s6e3fa5

---


<a id="2026-11-20-1700-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-20

Done
: Android on slot b, stock kernel, nothing flashed; B-s5 tried once unattended from fastboot by the delay bisect (delays=5, image_prefix=b-s, device.toml put back): 13/13 modules ok, SMMU faults 10, rcg 4, DSI -110 5 - nothing vanished, same as B-d5; phone back on Android by the run's own way back.

Considered
: next: read why simple-framebuffer did not hand over (did it bind? no log line), then the handover in the driver or a load after 25 s (research walleye-display-splash-try-signs-stay); next ready after: walleye-display-look-b2, walleye-slpi-boot-qrtr. Tooling: phone password file missing (state from phone-state.sh).

About
: walleye-display-s6e3fa5

---


<a id="2026-11-20-walleye-builder-pon-bites"></a>
### Builder: the four PMIC bites as one command, two images and the plumbing

Entry date
: 2026-11-20

Done
: Looked around (item, research walleye-wdt-reset-boots-charger-mode-how-it-stands, v1 procedure and plumbing, lpoco-attended 0.39 groups and physical steps). Built a kernel worktree of the shared linux clone at A's commit with a driver patch (qcom,s2-type, hard by default) in $AGENT_BUILD, built it (out-wdt-warm), generalised build-pmic-wdt-v1.sh by env variables (default run reproduces wdt1 a and b byte for byte), wrote init-wdt2 (wider pon-regs, probe for any type, timeout argument; selftest extended for both inits), built wdt2-hard and wdt2-warm (91 checks each run, rebuild identical), wrote bites.rs (11 stand-in tests: cable in with Android back, a dark phone, the bootloader by itself, cable out, the guard on the type, the image names), settings keys and the entry file; research and decision recorded. Programmer subagent review before landing.

Considered
: Running the cable-out bite with a fixed 20 s timeout (no time to pull the cable: the arm takes a timeout); decoding register bits in the lab (offsets not confirmed on this phone: raw plus a few names from data); one group per whole bite (the dark-phone asks depend on what the lab saw, so the groups are built as the run goes).

Rejected
: Rebuilding the older six entries on 0.39 here (their own items); naming PON_ON_REASON at a guessed offset; reading the registers only in Android (raw registers need root).

About
: walleye-pmic-wdt-v1-image

---


<a id="2026-11-20-walleye-paused-at-the-authors-word"></a>
### The walleye lane paused at the author's word, 2026-11-20

Entry date
: 2026-11-20

Done
: The author's word, relayed by the Top Coordinator: 'lets wrap it up gently for now. let everything open in work complete gently to a stable pause point'. Since the resume the lane did: PMIC follow-up (research walleye-wdt-reset-boots-charger-mode-how-it-stands: the hard reset type 0x07 power-cycles the PMIC so the bootloader shows its charger screen with USB in, read not measured; the upstreams call: v1 keeps 0x07, a warm type would be a later DT-property patch; the cable-out bite folded into the four-bite item walleye-wdt-bite-pon-reasons-read, PR 629, 631, 634, 638); the display: splash region dts built (PR 632), the delay procedure takes an image prefix (PR 636), the keeper's try of B-s5 at 5 s: SMMU faults 10, rcg 4, DSI -110 5, nothing vanished (PR 642), then the research walleye-display-handover-how-others-found and the decision 2026-11-20-walleye-display-handover-reset-first: the faults are msm's new empty SMMU domain meeting the bootloader's live scan-out, simple-framebuffer never bound (no driver in the image), no board hands over cleanly; next image B-r5 = B-d5 plus resets MDSS_BCR (PR 644); the author's look at B2 parked at rank 50; orchestration's lpoco-attended 0.38 to 0.39.1 (declared transport, boot_once with the sha check) noted on walleye-declare-transport-login (PR 635, 641, and this change); the outgoing series live in docs upstream/ (PR 637). THE PAUSE: the research session finished and landed; the builder parked the four-bites item on the pushed branch walleye-wdt-pon-bites-procedure (4b83994): built and host-checked, review found 3 blockers, listed in the item's note with how to resume; its research, decision and log are landed here from that branch. The splash keeper's lease read 'kept by walleye-keeper, renewed 18 min ago' after its run said 'lease released': the keeper session had ended, so I ran lpoco-lab keeper release walleye-keeper (status: free). PHONE: Android slot b, phone-state verdict android (adb lists the serial as device), nothing armed, booted or flashed, lease free, no session of the lane running. RESUME ORDER: 1 walleye-display-reset-image (build B-r5), then the keeper's 5 s try with the signs table; 2 the four-bites branch (fix the 3 blockers, rebuild the warm image, land, the keeper's unattended run, and only then ask the author for the cable moves); 3 walleye-declare-transport-login (declare the images' sha256, drop the checksum-only helpers, keep the UFS-off gate); 4 walleye-display-scanout-registers; then the board dts and panel series in docs upstream/. Waiting on the author's word: UFS try 2 and the OPP image, the PMIC cable moves, the install stage decision. PHONE, LATER READING (01:57 CET): phone-state.sh says 'gone': no witness lists the phone (adb none, fastboot none, usb none). Not known yet why: most likely the author unplugged it at the pause; nobody of the lane touched it (no session was running, nothing armed, nothing flashed; the last read was 'android' at 01:35 CET). The next keeper reads phone-state.sh first and does not take 'gone' as a hang.

Considered
: Starting the builder on walleye-display-reset-image straight away (the next build); the camera and install-stage research items (ready, not started).

Rejected
: Landing the four-bites branch with its 3 blockers (the review's call stands: a half-fixed bite procedure must not reach main); starting any new keeper, builder or research at the pause (the author said to wrap up gently); landing the parked branch's code through a records-only copy (only its records are replayed here).

About
: walleye-pmic-wdt-v1-image

---


<a id="2026-11-20-walleye-builder-b-r5-built"></a>
### Image B-r5 built: B-d5 plus resets = <&mmcc MDSS_BCR> on mdss

Entry date
: 2026-11-20

Done
: Built B-r5 (build/build-display-reset-image.sh, test tests/host/dtb-display-reset.sh seen failing on B-d5's dtb then passing): B-d5's dtb with one added property, resets = <&mmcc 5> on /soc@0/display-subsystem@c900000; kernel, ramdisk (5 s), command line and size are B-d5's; 16 build checks ok (rebuild identical, AVB verifies, UFS-off gate and tests, single reset-gpio claimant, overlay merges). Files in ~/Projects/walleye-build/images-display-reset: boot-b-r5.img sha256 6dc0239e93b4f4b3a01aa1fd3c308aa5208d16f9545b900bfcc38f1ea70904d8, reset.dtb 95f3a8a0..., SHA256SUMS-display-reset. Item queued for the keeper (needs phone): one unattended RAM try, delay bisect at 5 s with image_prefix=b-r. Item stays open: its proof's second half (signs at 0) is the keeper's.

Considered
: Marking the item done now: no, its proof needs the phone run.

About
: walleye-display-s6e3fa5

---


<a id="2026-11-20-walleye-research-install-stage"></a>
### walleye-research: the install stage, its way back and the author's yeses

Entry date
: 2026-11-20

Done
: Research walleye-install-stage-how-it-stands and the PROPOSED decision 2026-11-20-walleye-install-in-stages-proposed; seven backlog steps (rank 3-9) and tests/host/slot-readback-check.sh (fails until the read-back exists). THE AUTHOR'S YESES, one sentence each: (1) Let the lab read back the boot, dtbo, vbmeta, system and vendor partitions of both slots over adb root (read only). (2) Let the lab install debootstrap and qemu-user-static on this machine, and build Debian minimal first. (3) Let the lab write the new root image into the system partition of the slot Android is not on, while Android runs. (4) Let the lab boot our kernel from RAM with the phone's storage on, mounting that partition read-only. (5) Later: let the lab flash our boot image into that slot and switch the active slot. (6) Later: let our kernel write to the phone's storage (one partition, no erase, no purge). (7) Before a phone-UI image: choose Debian or Nura.

About
: walleye-display-s6e3fa5

---


<a id="2026-11-20-2330-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-20

Done
: Android on slot b, stock kernel, nothing flashed. B-r5 (B-d5 plus resets = <&mmcc MDSS_BCR> on mdss) tried once unattended from fastboot at 5 s: SMMU faults 0, rcg warnings 0, DSI -110 0, 13 of 13 modules ok; phone back on Android by the run's own way back (phone-state: android). Item walleye-display-reset-image done; [images.b-r5] declared in device.toml; step display-boots-any-order partial. build/images is an untracked link to ~/Projects/walleye-build that a fresh worktree lacks (ln -s ~/Projects/walleye-build build/images).

Considered
: next: the reset in the board dts so any load order works at boot (walleye-display-dts-any-order; try B-r at 2 s via a delay of 2 image), then walleye-display-look-b2 for the author's look; keeper queue after: walleye-install-slot-readback (rank 3), walleye-slpi-boot-qrtr. Tooling: phone password file missing (state from phone-state.sh).

About
: walleye-display-s6e3fa5

---


<a id="2026-11-20-walleye-builder-b-q5-built"></a>
### Image B-q5 built (spare): B-d5 plus a read-only register sampler (DPU, interface, pingpong, DSI)

Entry date
: 2026-11-20

Done
: Built B-q5 (build/build-display-regs-image.sh; tests/host/display-regs-init.sh seen failing on init-display-delay, then passing): B-d5's kernel, dtb, command line, size and 5 s delay; /init is init-display-regs (init-display-delay plus a regs block, added lines only); /regs.list (41 registers) and /regs-times (4 10 30); busybox devmem 32 bits, never given a value; each read said to the kernel log first so a hang names its register. 24 build checks ok. boot-b-q5.img sha256 86d0813a1ae47ab0d33803d4c4d5a1e24df0988aae760d83e0605b584e80596d in ~/Projects/walleye-build/images-display-regs. Programmer review found DISP_INTF_SEL at 0x104 (is 0x004): fixed, rebuilt. walleye-tries: the delay bisect waits for 'registers: done' when the log shows samples and keeps regs-d5.txt (a log without it is marked incomplete; one reading is single); 141 tests, clippy clean. device.toml has [images.b-q5]; run: delays = 5, image_prefix = b-q. Named risk: if the DPU is runtime-suspended at 10 or 30 s a read could take the SoC; the last read line is lost unless ramoops holds it. Not queued ahead: the coordinator ranked the item off the path (B-r5 is clean at 5 s); it keeps its wait.

Considered
: Samples at 5 s and 30 s only: 5 s races the module load that starts at 5 s, so 4, 10 and 30 s.

Rejected
: A new procedure (the delay bisect already boots a b-prefix image and keeps the log); debugfs reads (exist only after msm probes).

About
: walleye-display-s6e3fa5

---


<a id="2026-11-20-2359-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-20

Done
: Android on slot b, stock kernel, nothing flashed or written. Item walleye-install-slot-readback done: slot partitions of both slots read twice, identical, kept in ~/lab-material/walleye/slot-readback-2026-11-20-{1,2}. Reader takes LIST from the environment.

Considered
: next: the stage 1 builds first (decision 2026-11-20), then walleye-display-dts-any-order, walleye-display-look-b2; fastboot getvar current-slot still wants a read at the next fastboot visit.

About
: walleye-display-s6e3fa5

---


<a id="2026-11-20-walleye-alpine-rootfs-v1"></a>
### Alpine rootfs v1 built, reproducible

Entry date
: 2026-11-20

Done
: tools/walleye-rootfs (Rust, argenv, 7 unit tests, clippy clean, in CI) and rootfs/ (packages, runlevels, overlay) build the image rootless twice with one sha256 and check it by what is in it (41 checks). Image and checksum in ~/Projects/walleye-build/images-rootfs/.

Considered
: mke2fs -d on the directory: ctime of the source files made every build differ; a tar under fakeroot fixed it. apk --allow-untrusted: replaced by the alpine-keys package's keys. Running the busybox post-install under qemu: not needed, the applet list is in the package.

Rejected
: Hand-editing the image after mke2fs (debugfs): not reproducible by reading. A chown of the whole tree to root:root by a root command: fakeroot does it with no root.

About
: walleye-display-s6e3fa5

---


<a id="2026-11-20-2359-z-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-20

Done
: Android on slot b, stock kernel, nothing flashed or written. Item walleye-install-current-slot-read done: adb ro.boot.slot_suffix _b and fastboot current-slot b agree; other slot is a. Phone left on Android after a read-only fastboot visit.

Considered
: next: the stage 1 builds first (decision 2026-11-20), then walleye-display-dts-any-order, walleye-display-look-b2.

---


<a id="2026-11-21-walleye-builder-rootfs-v1-hardening"></a>
### Alpine v1 hardening built

Entry date
: 2026-11-20

Done
: Eight hardening fixes in tools/walleye-rootfs, programmer review fixed (directory M: modes, vacuous counts, comments in address scan, command defaults); image rebuilt twice, one new sha256 57cf5fd1; open question on rootfs-boots answered

Considered
: Pinning the package versions too (rootfs/packages names only): left open, noted in the research row

Rejected
: Trusting the APKINDEX for apk.static: the pin replaces it

About
: walleye-display-s6e3fa5

---


<a id="2026-11-21-walleye-builder-ufs-root-image"></a>
### UFS-root image built

Entry date
: 2026-11-20

Done
: build/initramfs-root/init, build-initramfs.sh ufs-root modes, build-ufs-root-image.sh, tests/host/ufs-root-init.sh, config fragment walleye-ufs-root.config; image sha256 35b60fdaf0764e97e0b6de60cddc9a955a14928ba3577f7f110206387f966474; proof test seen failing first, then passing; review fixes applied

Considered
: chroot test with a loop device (needs root): QEMU instead; refusing when androidboot.slot_suffix is empty: left open so a bootloader that omits it does not block the try

Rejected
: an endless petter; fixed device names

About
: walleye-display-s6e3fa5

---


<a id="2026-11-21-walleye-keeper-lease-left-held"></a>
### Keeper runs left the lease held although they said released

Entry date
: 2026-11-21

Done
: Three keeper runs (the splash try, the slot read-back and the current-slot read) ended with 'lease released' in their reports; lpoco-lab keeper status afterwards said 'kept by walleye-keeper, renewed N min ago'. The coordinator released it by name twice, and the third time it held the lab tool update (lpoco 0.41) for over an hour. CAUSE (orchestration, 2026-11-21): release exits 1 with 'no device.toml here or above' from a folder without one, and a keeper transcript shows it run from ~/Projects/linux-phone-oco after its worktree was removed, in a chain that went on. AGENTS.md now tells a keeper to release inside the worktree (or pass --device) before removing it, and to read the status back. Orchestration queued lab-tools keeper-release-from-anywhere.

Considered
: Releasing the lease from the coordinator on every run (it is the keeper's own step and it hides the fault).

Rejected
: Letting the 90 minute lapse do it (it held a tool update for over an hour).

About
: walleye-install-current-slot-read

---


<a id="2026-11-21-ufs-try-2-built"></a>
### UFS try 2 built

Entry date
: 2026-11-21

Done
: Bumped walleye-tries and all six procedures to lpoco-attended 0.41.0; added gear/clock before-during-after, GPT hash and slot-flag steps with stand-in tests; reviewed: load polling paced, keys validated at the dry run, empty GPT hash refused, told text built from settings. Dry run and check --host pass.

Considered
: Slot flags via adb props; hashing the whole disk. Review point left: slot-retry-count may change across the reboot cycle and fail the exact flag compare (a false failure, the phone is on Android)

Rejected
: Both first: see decision 2026-11-21-ufs-try-2-reads-the-gear-under-load-by-a-bounded

About
: walleye-ufs-match-android-z

---


<a id="2026-11-21-0200-z-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-21

Done
: Android on slot b, stock kernel, nothing flashed or written. UFS try 2, parts that do not boot UFS-on: dry run 23 steps pass; walleye-tries 156 tests pass; the real run to the first ask passed checks 1-5 (battery, matched image sha and tests, fastboot visit, slot flags, expect-text) and stopped at check 6, no go for the image's sha256 - as designed. Phone returned to Android by itself. Note: a keeper worktree needs build/images linked to ~/Projects/walleye-build (untracked) before the procedure finds the image.

Considered
: next: the author's go for the one UFS-on try (the text: one command, about 5 min, reads sda up to 4096 MiB or 60 s, nothing written, glass dark, hold power 15 s if not on Android after 4 min); then run the procedure; else stage 1 builds, walleye-display-dts-any-order, walleye-display-look-b2.

About
: walleye-ufs-match-android-z

---


<a id="2026-11-21-walleye-declare-transport-login"></a>
### walleye declares transport and login

Entry date
: 2026-11-21

Done
: device.toml [connection] now has transport = telnet and login = none; lpoco lab suite latest says 'not applicable' instead of 'no password', manifest check reads the file. CI's lpoco-attended pin raised to 0.41.0 to read the fields. Item stays in progress for the helper-dropping half.

Considered
: transport = adb: that is for Android boots, ours are test images on telnet.

Rejected
: dropping the helpers in tools/walleye-tries in this change: it changes how tries boot the phone and needs a keeper-run proof, so a builder who never touches the phone leaves it queued.

About
: walleye-attend-program-display

---


<a id="2026-11-21-walleye-builder-rootfs-lab-key"></a>
### Alpine image with the lab ssh key

Entry date
: 2026-11-21

Done
: Made the lab-only ed25519 key (author's yes 2026-11-21), rebuilt the Alpine image twice with --authorized-key: sha256 57ea7152..., all checks ok. Added to walleye-rootfs: root's .ssh 0:0 700 and authorized_keys 0:0 600, and no private key in the image (every file read whole, unreadable fails, an ELF is skipped: ssh and sshd carry the armor words). The programmer review's four findings fixed. device.toml declares the new image as alpine-rootfs, v1 as alpine-rootfs-v1-no-key.

Considered
: Replacing v1's declaration outright: the item asked the old one to stay under its own name until the write.

Rejected
: Scanning only root/.ssh or only files under 16 KiB for a private key: a key could sit anywhere or in a bigger file.

About
: walleye-display-s6e3fa5

---


<a id="2026-11-21-install-write-procedure-built"></a>
### Install write procedure built

Entry date
: 2026-11-21

Done
: procedures/install-rootfs-on-the-pixel-2.rs and tools/walleye-tries install.rs: 17 stand-in tests (loop files), review fixes, device.toml section.

Considered
: Re-run after a partial write recognises 'target already reads back as the image' (review finding 4): not built, a re-run refuses and says why; Ctrl-C leaving an orphan adb dd (finding 5): the way back does not check for a running dd, the keeper should look before trusting it.

Rejected
: Automatic restore; lpoco-attended 0.42.

About
: walleye-display-s6e3fa5

---


<a id="2026-11-21-install-rehearsal-built"></a>
### Install rehearsal built

Entry date
: 2026-11-21

Done
: rehearse-install-rootfs-on-the-pixel-2.rs: 14 steps, no write step, dd probe on a file; install.rs gained the_dd_works_on_a_file, clean_stage, rehearsal_way_back.

Rejected
: A --rehearse flag on the write's procedure (the runner takes a fixed option set; one file with both paths could write).

About
: walleye-display-s6e3fa5

---


<a id="2026-11-21-install-rehearsal-run"></a>
### Install rehearsal run for real

Entry date
: 2026-11-21

Done
: Linked build/images in the worktree; dry run passed (14 steps); real run passed 14 of 14, no partition written, phone on Android slot b, stage folder empty.

Considered
: next: the Top Coordinator brings the one command procedures/install-rootfs-on-the-pixel-2.rs to the author; then walleye-install-rootfs-boots-try.

About
: walleye-display-s6e3fa5

---


<a id="2026-11-21-0330-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-21

Done
: Android on slot b, stock kernel, nothing flashed or written; the install rehearsal passed for real (14 of 14); the stage folder is empty; fastboot reachable.

Considered
: next: the author's go for the UFS-on try (item walleye-ufs-try-2-one-command), and the one command install-rootfs-on-the-pixel-2.rs brought by the Top Coordinator; keeper worktrees need build/images linked to ~/Projects/walleye-build.

About
: walleye-display-s6e3fa5

---


<a id="2026-11-22-walleye-builder-rootfs-boots"></a>
### Root boot as one command

Entry date
: 2026-11-22

Done
: Built procedures/rootfs-boots-on-the-pixel-2.rs and walleye_tries::rootfs_boot (guard, go, ssh login, mounts, init lines, card read before/after); android.rs extracted from install.rs; device.toml [images.ufs-root], [procedures.rootfs-boots-on-the-pixel-2]. Reviewed by programmer; findings applied.

Considered
: pre_boot gates and boot_once

Rejected
: pre_boot (global), boot_once (gadget serial mismatch): see decision 2026-11-22-walleye-rootfs-boot-gates-in-the-program

About
: walleye-display-s6e3fa5

---


<a id="2026-11-22-rootfs-boots-rehearsal-built"></a>
### Root boot rehearsal built

Entry date
: 2026-11-22

Done
: procedures/rehearse-rootfs-boots-on-the-pixel-2.rs: 14 steps, the root boot's every step but the boot and the go (battery, image and its root, stored chain and key, card read from Android, fastboot guard, slot flags; then Android, card, boot chain and flags read again and compared). Own device.toml table and own out folder. Refactors: disk letters from luns (disk_letters, 1 to 26), one root_for, BLOCK and plain_path in android.rs. Dry run 14 of 14, cargo test 192 pass. Programmer review: two high findings fixed (the rehearsal stopped in fastboot before its re-read; it shared the real boot's out folder, which the boot chain read-back refuses when it has files). Queued for the keeper.

Considered
: A flag on the boot command (as the write got --rehearse): the install rehearsal is its own entry file, so the boot's entry stays one screen that boots; a check that the go row names the sha256 (review, medium) - left to the real run's own gate

Rejected
: Reading the go in the rehearsal: it boots nothing, so a go would be asked for nothing; ssh and the login steps: they need the booted image

About
: walleye-display-s6e3fa5

---


<a id="2026-11-22-walleye-keeper-install-written"></a>
### Install stage 1 run: Alpine written to system_a

Entry date
: 2026-11-22

Done
: Battery ok (4352 mV), dry run 16/16, then the real run: one dd to system_a, read back equal to the image, other partitions equal to backup, phone on Android slot b. Told the Top Coordinator at the dd and at the end. Lease released, status free. The first PR's boot-chain check hung 29 min on the runner; redone on a fresh branch.

Considered
: null

Rejected
: null

About
: walleye-display-s6e3fa5

---


<a id="2026-11-22-1815-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-22

Done
: Android on slot b, stock kernel; Alpine rootfs (sha256 57ea7152) written to system_a and read back equal; every other partition of both slots equal to the backup; stage empty; fastboot reachable; lease free.

Considered
: next: step 4 of the install go - boot our kernel from RAM with UFS on, mount system_a read-only with tmpfs overlay, log in over usb-network (needs the author's go for the UFS-on try, item walleye-ufs-try-2-one-command). Way back for system_a: the stored backup in ~/lab-material/walleye/slot-readback-2026-11-20-2, only on the coordinator's word.

Rejected
: null

About
: walleye-display-s6e3fa5

---


<a id="2026-11-22-1945-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-22

Done
: Root boot rehearsal run for real, 14 of 14 pass, item done. Phone on Android slot b, stock kernel; Alpine in system_a unchanged (card hash equal before and after); fastboot not left; nothing booted.

Considered
: next: the install go step 4, boot ufs-root from RAM, needs the author's go (item walleye-ufs-try-2-one-command / walleye-install-rootfs-boots-try); a fresh worktree needs build/images linked to ~/Projects/walleye-build; a rehearsal run takes ~15 min, give it no short timeout

About
: walleye-display-s6e3fa5

---


<a id="2026-11-22-2010-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-22

Done
: Root boot run 1 under the open go: checks 1-15 passed (booted from RAM, ssh as root), stopped at check 16: no androidboot.slot_suffix, init guard failed open. Phone back on Android slot b, stock kernel; Alpine in system_a untouched by design; fastboot not left

Considered
: next: coordinator decides how the init learns the slot (slot_suffix on the cmdline from the procedure) and reopens the go; no rerun by me

Rejected
: null

About
: walleye-display-s6e3fa5

---


<a id="2026-11-22-walleye-land-regen-conflicts"></a>
### land fails again on generated-data conflicts: an example for the structure review

Entry date
: 2026-11-22

Done
: The keeper's run-1 records could not land: land's regeneration of docs and generated data conflicted with other sessions' landings of the same files (the keeper's PR 698 earlier, its branch keeper/walleye-rootfs-boots-run-1 now). Every time the coordinator closed the PR and replayed the records on fresh main with ikb (PR 700, and this one); the first PR of the install write also hung 29 minutes on a CI check. The pattern: any two sessions landing within minutes of each other conflict on data/*.json and docs/*.md, which are generated from the same tables. Sign for the structure review: the generated files are the same lines for everyone.

Considered
: A land that regenerates after the rebase (orchestration's land-regen is enabled and still conflicts when two PRs are open at once); one landing session per repository.

Rejected
: Hand-resolving the generated files (they are regenerated by canon and render, a hand merge would drift).

About
: walleye-display-s6e3fa5

---


<a id="2026-11-22-walleye-builder-ramroot-image"></a>
### Alpine in RAM on the glass: image B-a5 and its one command

Entry date
: 2026-11-22

Done
: tools/walleye-ramroot (build/check, 11 unit tests), build/initramfs-ramroot/init (deadman 300 s), tests/host/ramroot-init.sh (QEMU, 4 cases), image B-a5 (sha256 575bbe43...76e0) built twice identical and checked, device.toml entries, CI step, procedure module walleye-tries ramroot.rs; control seen failing (--check on B-r5). Programmer review: 7 findings, all fixed.

Rejected
: Python; touching the phone.

About
: walleye-display-s6e3fa5

---


<a id="2026-11-22-walleye-keeper-ramroot-run1"></a>
### Alpine in RAM: unattended run 1

Entry date
: 2026-11-22

Done
: Ran procedures/alpine-login-on-the-glass-on-the-pixel-2.rs unattended up to the look: 15 checks and the deadman hold passed, nothing flashed; phone back on Android. First attempt stopped at check 2 before touching the phone: my fresh worktree had no build/images (git-ignored), fixed by a symlink to ~/Projects/walleye-build.

About
: walleye-display-s6e3fa5

---


<a id="2026-11-22-2100-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-22

Done
: Alpine-in-RAM image B-a5 run unattended to the look: checks 1-15 passed, deadman held, nothing flashed. Phone back on Android slot b, stock kernel; fastboot not left (adb device); system_a untouched by this run. next: the author's look as the same one command on lpoco-attended with the answer file; coordinator reopens the go for the root boot (slot_suffix) separately

About
: walleye-display-s6e3fa5

---


<a id="2026-11-22-2020-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-22

Done
: Phone on Android slot b, stock kernel, adb device, nothing changed by this run. Top ready item walleye-display-alpine-ramroot-image waits only on the author's look at the glass (unattended run already done, a rerun with nobody there adds nothing); took walleye-slpi-boot-qrtr host-first: stock Android's live /proc/device-tree lists pil_slpi_region@94300000 but reg is root-only; research fdt-compare already has slpi 0x94c00000 +0xf00000 vs our 0x94b00000 +0x700000; the slpi_v2.mdt program headers (the deciding fact) sit in /vendor/firmware, readable only with adb root, which no decision covers for this item

Considered
: next: coordinator decides whether adb root for read-only pulls of slpi_v2.mdt is within the recorded decisions (readbacks used it); then readelf -l gives the p_paddr and the carve-out is settled; empty dir ~/lab-material/walleye/slpi-firmware-20261122 left for it

About
: walleye-slpi-boot-qrtr

---


<a id="2026-11-22-walleye-builder-boot-slot-on-cmdline"></a>
### The root boot puts the slot on the command line; the init fails closed

Entry date
: 2026-11-22

Done
: init refuses without androidboot.slot_suffix (_a/_b), QEMU cases 9 and 10; the root boot and its rehearsal make this run's image (lpoco-bringup image swap, declared cmdline + the slot adb read; checked equal in every byte but the command line and the one AVB digest; both sha256 kept); the boot gate boots only the made file, re-checked against its sha256; image rebuilt twice identical, sha256 c3373d7199d26a403a7ac9b10c8c95f4dd17f41d358eb59de095efd6bb6c7ba9 in device.toml; 209 tests, clippy, fmt, dry runs pass; programmer review applied

Considered
: walleye.root checked against the reading (kept the suffix: Android's own bootloader gives it)

Rejected
: editing header bytes in our code; any byte change after the content; a typed slot

About
: walleye-display-s6e3fa5

---


<a id="2026-11-22-2050-walleye-keeper-the-look-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-22

Done
: The look ran (B-a5): checks 1-15 pass, the author saw boot text ending 'starting sshd', 'starting local', blinking cursor, no login prompt (research walleye-ramroot-b-a5-the-look-no-login-prompt). Phone on Android slot b, stock kernel, nothing flashed; lease released

Considered
: next: builder reads why no getty prompt shows on tty0 (inittab / OpenRC local) and rebuilds; then one more look

About
: walleye-display-s6e3fa5

---


<a id="2026-11-22-the-login-prompt-on-the-glass-tty1-and-the"></a>
### The login prompt on the glass: tty1 and the screen read

Entry date
: 2026-11-22

Done
: Builder: getty on tty1 (inittab, securetty, rootfs and ramroot checks), rootfs v3 and B-a5 rebuilt and declared, tools/walleye-tries ramroot gains the wider read and the screen check (/dev/vcs polled until HOSTNAME login:), procedure check 15.

Considered
: tty0 kept with a second getty on tty1; reading the screen through fbgrab

Rejected
: see decision 2026-11-22-walleye-glass-getty-on-tty1-screen-measured

About
: walleye-display-s6e3fa5

---


<a id="2026-11-22-2200-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-22

Done
: Rehearsal with slot on cmdline passed 15/15 for real; item walleye-install-boot-slot-on-cmdline done. Phone on Android slot b, stock kernel, nothing flashed or booted

Considered
: next: item walleye-display-alpine-getty-on-the-glass (rank 1, unattended run, needs rootfs v3 written to system_a first); coordinator opens the go for the root boot. a fresh worktree needs link build/images -> ~/Projects/walleye-build

About
: walleye-display-s6e3fa5

---


<a id="2026-11-22-2300-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-22

Done
: Ran the Alpine login procedure on B-a5 for real, unattended: checks 1-16 pass, but the prompt is mid-screen (row 84) and init output follows it, so the glass shows no prompt at the foot: items not marked done. Phone on Android slot b, stock kernel, nothing flashed

Considered
: next: walleye-install-rootfs-boots-try (go open until 23:43, attended: one command, needs rootfs v3 in system_a); walleye-display-alpine-getty-experiments (build) takes the new finding: check 15 must read the cursor row. Fresh worktree: ln -s ~/Projects/walleye-build build/images (the folder itself)

About
: walleye-display-s6e3fa5

---


<a id="2026-11-22-2125-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-22

Done
: Ran the rootfs-boots rerun for real under the open go: checks 1-16 pass (booted, ssh login), stopped at check 17, the init did not hand over to the root's /sbin/init; not rerun. Phone on Android slot b, stock kernel, nothing flashed; post-run GPT/boot-chain read-back did not run (not known yet)

Considered
: next: coordinator decides; an item for why the init did not switch_root; run the bootchain read-back (tests/host/bootchain-readback.sh) before the next try

About
: walleye-display-s6e3fa5

---


<a id="2026-11-22-walleye-stable-pause-for-the-steward"></a>
### paused for the structure review, 2026-11-22

Entry date
: 2026-11-22

Done
: The Top Coordinator asked for a stable pause after the stage 1 boot rerun's result. WHERE THINGS STAND. DONE TODAY: install stage 1 step 1 (read-back of both slots, twice, equal) and the write (the Alpine rootfs v2 with the lab key written to system_a: one dd, read back equal, every other partition equal, PR 700); the stage 1 boot as a command (procedures/rootfs-boots-on-the-pixel-2.rs, rehearsed 14/14 and 15/15) and its first two runs on the real phone (run 1: booted, ssh login by the lab key, stopped on the missing slot suffix; run 2 with the slot on the command line: booted, ssh login passes, stopped at check 17, the init did not hand over to the root's init, nothing written); the quick glass image B-a5 (Alpine in RAM under B-r5's display kernel): the author SAW the kernel log and OpenRC's text on the glass, the lab measured the login prompt on the screen but mid-screen (row 84) with init output after it; the stage 2 and stage 3 verdicts (research against Android: set_active is the bootloader's own GPT write, allowed by the Top Coordinator's reading with conditions; our kernel sends no command class Android's UFS path did not for one rw mount with nodiscard); the author's standing rules (go per stage, research-then-proceed, no attended look); lpoco 0.41 installed with login = key and the declared transport. LANDED and read back from main; no PR of the lane is open. PHONE: Android slot b, stock kernel, nothing armed, no go open (the boot rerun go is spent), no session of the lane running. RESUME ORDER (the Top Coordinator's, 2026-11-22): (1) THE INIT HANDOVER FIX: item walleye-rootfs-boots-run-2-diagnose first (the procedure reads the evidence on a failed check: dmesg, mounts, ps, the init's log, the card's disks), then the fix of why the init did not switch_root to the root's /sbin/init (run 2, check 17); (2) THE RERUN of the stage 1 boot under a new go naming the image; (3) THE LOGIN-ORDER FIX (item walleye-display-alpine-getty-experiments: check 15 on the cursor row, the prompt respawned at the end of the default runlevel, B-a5 rebuilt, a keeper's run); (4) UFS TRY 2; (5) STAGE 2 (walleye-install-flash-boot-procedure, set_active with the Top Coordinator's conditions), then stage 3, the firmware front, the display any-order image, the merged UFS-plus-display image (needs rootfs v3 written first) and the PMIC four-bites command. NOT KNOWN YET: the post-run checks (the GPT of every disk, the boot chain and the slot flags equal to before) did NOT run in either rerun of the stage 1 boot (run 1 stopped at check 16, run 2 at check 17), so whether the boots changed anything on the card is not measured: it is measured by the next run, and tests/host/bootchain-readback.sh is run before and after. OPEN FOR THE AUTHOR: nothing waits on his word now. SIGNS FOR THE STRUCTURE REVIEW: any two sessions landing within minutes conflict on the generated data and docs (I closed and replayed six times today); keeper runs left a lease held three times (cause: release from a folder without device.toml; fixed in lab-tools 0.42); a launcher refuses a new session while an old one is still open (a stopped keeper stayed 'running' until its queue drained); a queued message to a running keeper was not acted on before the keeper ended; the app pauses a session's messages to others after 20 without a user message (this session wrote notes to the shared folder instead); lane-next lists a dropped item first and prefers in-progress items to ranks.

Considered
: Starting the glass builder before the pause (it can finish after: no phone run); a diagnostic keeper run of the init before the pause (new phone work after the result, the Top Coordinator said to run nothing new).

Rejected
: Rerunning the boot with the same go (the go is spent for the run and the cause is not read yet).

About
: walleye-display-s6e3fa5

---


<a id="2026-11-23-run-logs-moved-into-research"></a>
### Run logs moved from the lab machine's root into research

Entry date
: 2026-11-23

Done
: Steward (structure review, decision docs 2026-11-23-structure-lab-machine-homes), PR 735: rootfs-boots-run-2.out/.log into research/walleye-display-s6e3fa5/2026-11-22/ (now the material of research walleye-rootfs-boots-run-2-init-did-not-hand-over), pmic-run4.log into research/walleye-pmic-wdt-proof/2026-11-19/, walleye-display-at-boot-1795116139.log into research/walleye-display-s6e3fa5/2026-11-19/, each with a README. No serial, MAC or key in any (counted by the walleye coordinator: 0).

Considered
: AGENT_BUILD (not kept: these are cited evidence).

Rejected
: Leaving them at the root (no row named them; the root holds clones only).

About
: walleye-display-s6e3fa5

---


<a id="2026-11-23-walleye-resumes-after-the-structure-review"></a>
### walleye resumes after the structure review, 2026-11-23

Entry date
: 2026-11-23

Done
: The Top Coordinator said the structure review is done (MAP.md in docs) and walleye resumes under the author's standing go, in the order of PR 733: the init-handover fix (check 17), the stage 1 rerun, the login-order fix, UFS try 2, stage 2, stage 3. The steward moved the four run logs into research folders (PRs 735, 736) and removed the lane's clean worktrees; the diagnose item's note now names the new path of run 2's log. Two builder items for the kernel flow were added after the phone items (ranks 7 and 8). Never the bootloader partitions, the GPT written by our code, erase or purge. The phone is on Android b, the lease free, no go open.

Considered
: Starting the kernel topics builder before the phone items (rejected: the phone work needs no new kernel, and the Top ordered it beside the phone work).

Rejected
: Leaving the old log path in the diagnose item (the builder would look for a file that has moved).

About
: walleye-display-s6e3fa5

---


<a id="2026-11-23-walleye-builder-run-2-diagnose"></a>
### Builder: the boot procedure reads its evidence on a failed check

Entry date
: 2026-11-23

Done
: tools/walleye-tries rootfs_boot: the way back, while the phone is still on the image, FIRST reads the evidence over ssh read-only (EVIDENCE_COMMAND), prints it into the log and keeps evidence.txt; THEN sends the phone away; after it, when the run stopped after the boot, the card, boot chain and slot flags are measured against what was read before, and the way back runs once more so the phone never ends in fastboot. Review by the programmer found and fixed: the parent had no slot suffix (now kept in slot-suffix.txt), a same-day folder's old files passed for this run's (a new run forgets them), a measure left in fastboot (way back after), measures with no boot (skipped, said as not known yet). 217 tests, clippy, fmt, dry run pass. Not done: a partial evidence read is lost when ssh fails mid-read (the helper keeps only the last line).

Considered
: reading inside the child on a failed check: the runner ends the process at the first failed step, so the watching parent's way back is the one place that always runs

Rejected
: a new check step for the evidence: a check after the failed one never runs; a mount or fsck probe of the card: the read stays read-only

About
: walleye-display-s6e3fa5

---


<a id="2026-11-23-any-order-display-images-built-b-r2-and-b-rp2-on"></a>
### Any-order display images built: B-r2 and B-rp2 on a dtb with the kernel's own mdss reset

Entry date
: 2026-11-23

Done
: kernel/display-mdss-reset: one msm8998.dtsi patch (resets = <&mmcc MDSS_BCR> on mdss). The dtb is built from v7.3 plus the fuel-gauge dts patch and today's board dts, so it also enables i2c@c17a000 with the drv2624 node (checked as the only new node). build/build-display-any-order-images.sh makes B-r2 (modules not before 2 s, B-r5's order) and B-rp2 (panel before msm; the panel's modinfo depends are checked to load before it), each built twice identical, AVB, UFS-off gate, single-claimant and overlay tests pass; in device.toml with sha256. Review by the programmer subagent: three findings fixed.

Considered
: The lab levers (dsi vdd-supply, mdss_dsi0 stub, clock_gcc) stay binary levers as in every display image; only the reset moved into the kernel's tree.

Rejected
: A reversed module list for the other order: insmod needs dependencies first.

About
: walleye-display-s6e3fa5

---


<a id="2026-11-23-b-a5-rebuilt-so-the-login-prompt-prints-last"></a>
### B-a5 rebuilt so the login prompt prints last

Entry date
: 2026-11-23

Done
: Check 15 tightened to the last non-blank row with a stand-in test; rootfs v4 with the local.d respawn script and its checks; B-a5 rebuilt on v4 (ad91dcd7, identical twice); procedures check and check --host pass.

Considered
: The script in the rootfs overlay (so the system_a root has the fix too) rather than only in the ramroot userland.

Rejected
: ::wait for openrc default (a hanging service could hide the console); changing the kernel command line (not this item).

About
: walleye-display-s6e3fa5

---


<a id="2026-11-23-0600-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: Run 3 of rootfs-boots on image c3373d71 ran unattended: checks 1-16 pass, stopped at 17 though the hand-over happened (PID 1 /sbin/init, overlay root, card ro); GPT, boot chain, slot flags equal after. Phone on Android slot b, stock kernel, nothing flashed

Considered
: next: coordinator decides: move say 'handing over' before the mount --moves in build/initramfs-root/init (rebuild, new image sha, new go) or read PID 1 in the check; no rerun by the keeper

About
: walleye-display-s6e3fa5

---


<a id="2026-11-23-0620-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: Delay bisect at 2 s on B-r2 and B-rp2, unattended, nothing flashed: 0/0/0 and 13 of 13 on both; item walleye-display-dts-any-order done; step display-any-order partial. Phone on Android slot b, stock kernel, fastboot reachable on demand, nothing written

Considered
: next: coordinator's open call on rootfs-boots check 17 (say before mount --move, or read PID 1) still waits; then walleye-display-alpine-getty-experiments (built, unmeasured), the author's look walleye-display-look-b2

About
: walleye-display-s6e3fa5

---


<a id="2026-11-23-check-17-proves-the-hand-over-from-the-live"></a>
### Check 17 proves the hand-over from the live state

Entry date
: 2026-11-23

Done
: walleye-builder: PID 1 (/proc/1/cmdline) read in the one ssh read; check 17 passes when PID 1 is /sbin/init and /lower is the partition the init named, read-only under the overlay; the lost 'handing over' line is no longer required. Programmer review applied (no tr, dead field removed, seams tested, PID 1 in the evidence).

Considered
: /proc/1/exe: both inits run busybox, cmdline tells them apart.

Rejected
: Moving the say before the --moves or rebuilding the image: changes the declared sha, needs a new go and rehearsal (coordinator's decision).

About
: walleye-display-s6e3fa5

---


<a id="2026-11-23-walleye-ufs-root-display-image"></a>
### U-d5: the UFS root with the display in one image

Entry date
: 2026-11-23

Done
: Built image U-d5 (a4558827): a kernel worktree of topic/ufs-match-android with two commits (MDSS reset, panel driver) on branch wip/walleye/ufs-root-display; build-display-late.sh with the diag and ufs-root fragments gave Image, 13 modules and the display dtb; build/build-ufs-root-display-image.sh merges the matched UFS overlay into the display dtb, packs build/initramfs-root-display/init with the modules, and makes the matched header/AVB image; 42 checks, built twice identical, also under another locale. Added tests/host/ufs-root-display-init.sh (text equals the root init plus the display block, block between the last guard and the partition wait, and every case of ufs-root-init.sh on it), INIT_DIR/DISPLAY_FILES in build-initramfs.sh, lib-display-levers.sh. The programmer review found a real bug in my edit of tests/host/ufs-root-init.sh (HERE used before it was set: the plain run failed), a locale-dependent sort in the cpio spec (the sha changed from 648b048a to a4558827 once fixed), a clean-tree check that was too narrow and two weak test lines; all fixed. Item done; boot item walleye-install-ufs-root-display-boots-try queued behind a go and a v4 write of system_a.

Considered
: One init for both images (the root init with an optional display block); the display modules built in instead of as modules (the delay at 5 s is what B-r5 proved, so modules it is); a dtb from the matched z21 dtb plus display fdtput (the board file's own display dts with the UFS overlay merged says the same with less hand work).

Rejected
: Editing the root init in place (its sha is named by a go); building the image into the shared images directory a queue reads (UFS-on images only go to NOT-TO-BOOT-... directories).

About
: walleye-display-s6e3fa5

---


<a id="2026-11-23-getty-console-loglevel-v5"></a>
### Rootfs v5 and B-a5 rebuilt with the console loglevel lowered

Entry date
: 2026-11-23

Done
: dmesg -n 3 added to the local.d script before the getty respawn; walleye-rootfs's glass_prompt_respawn now fails without it or with it after the pkill or at a level above 3 (test seen failing first); dmesg-in-image check; ROOTFS_IMAGE v5 in walleye-ramroot; v5 and B-a5 built (each twice identical); the procedure made executable.

Considered
: loglevel=3 on the kernel command line (a header word, kernel-side: the item's own fallback); printk.devkmsg or console_loglevel in sysctl (needs procfs tools beyond the script).

Rejected
: Filtering the sync_state lines (they are the kernel's honest report; only the console is quieted).

About
: walleye-display-s6e3fa5

---


<a id="2026-11-23-0720-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: Root boot rerun 5 passed all 26 steps; item walleye-install-rootfs-boots-try done; step rootfs-boots done. Phone on Android slot b, stock kernel, nothing flashed

Considered
: next: walleye-display-alpine-getty-experiments, the author's look walleye-display-look-b2; ufs-root-display image U-d5 boot try

About
: walleye-display-s6e3fa5

---


<a id="2026-11-23-stage-2-flash-boot-procedure"></a>
### Stage 2 as one command and its rehearsal, built and reviewed

Entry date
: 2026-11-23

Done
: tools/walleye-tries/src/flash_boot.rs, procedures/install-boot-on-the-pixel-2.rs and rehearse-install-boot-on-the-pixel-2.rs, device.toml tables; the checker for the bootloader's slot switch (flags, GPT bits/GUID swaps/CRCs) tested on synthetic GPTs and a stand-in fastboot that records every call; the programmer review found a missing image-root-vs-slot check, a blind set_active in the way back, a possible reboot into the flashed slot after a failed switch back, stale markers and an unclean per-day folder, and a GPT rule that allowed too much: all fixed with tests. 244 tests, clippy, fmt, lpoco-attended check. Never run against the phone. The init gate fails on the declared ufs-root image today (item walleye-install-stage2-init-booted-slot); the run is item walleye-install-flash-boot-run behind the go.

Considered
: Reading the GPT through fastboot only (it cannot read a partition back); a no-change set_active in the rehearsal (not known whether the ABL takes it: reads only).

Rejected
: A way back that writes set_active blind (it reads current-slot first); an init gate that only looks for the old refusal words (it now needs the init to declare the property).

About
: walleye-display-s6e3fa5

---


<a id="2026-11-23-0735-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: B-a5 v5 RAM run: checks 1-14 pass, the prompt is the last real row; check 15 failed on its own ---end marker (fixed in this change, SCREEN_COMMAND). Phone back on Android slot b, stock kernel, nothing flashed

Considered
: next: rerun procedures/alpine-login-on-the-glass-on-the-pixel-2.rs unattended (needs build/images -> ~/Projects/walleye-build in a fresh worktree), then the author's look walleye-display-look-b2; item walleye-display-alpine-getty-experiments stays in-progress

About
: walleye-display-s6e3fa5

---


<a id="2026-11-23-0750-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: B-a5 v5 unattended run passes checks 1-17 incl. check 15; item walleye-display-alpine-getty-experiments done. Phone on Android slot b, stock kernel, nothing flashed, fastboot reachable

Considered
: next: the author's look at the glass (B-a5 and walleye-display-look-b2); ufs-root-display image U-d5 boot try; rust-script needs --force after a tools change

About
: walleye-display-s6e3fa5

---


<a id="2026-11-23-walleye-builder-stage2-init-booted-slot"></a>
### Builder: the stage 2 init - walleye.booted-slot, the say before the moves, the pon reboot-mode test

Entry date
: 2026-11-23

Done
: Both root inits: the word walleye.booted-slot (root must be system$SLOT; says walleye-init: mounts-the-booted-slot on a code line); without it the stage 1 guard refuses as before (worded 'the slot Android is on'); 'handing over' said before the moves in the root init. QEMU cases 12-14 and a kmsg check (seen failing first); display text test now exact; the gate reads the mark on code lines only (review finding); build-ufs-root*-image.sh counts the reworded guard; tests/host/dtb-pon-reboot-mode.sh. cargo test 244, both QEMU proofs pass.

Considered
: A separate stage 2 init file; loosening the guard for everyone

Rejected
: A separate file: one init with a word is one text to prove; loosening: stage 1 must keep refusing its own slot.

About
: walleye-display-s6e3fa5

---


<a id="2026-11-23-1130-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: Took walleye-install-flash-boot (first ready): the stage 2 rehearsal dry-runs 17 of 17 but stops at check 2 for real - the declared ufs-root image has no boot.img and the stage 2 image item is open (build). Added that blocker to the item. Nothing written to the phone: Android slot b, stock kernel, nothing flashed, fastboot reachable (phone-state.sh: adb device)

Considered
: next: the build lane makes walleye-install-stage2-boot-image; then the rehearsal (no go), then the coordinator's go naming its sha256 on walleye-install-flash-boot-run. Next ready items after it: walleye-slpi-boot-qrtr (rank 21), nfc node, display-late-probe-poll

About
: walleye-display-s6e3fa5

---


<a id="2026-11-23-walleye-builder-stage2-boot-image"></a>
### Builder: the stage 2 boot image

Entry date
: 2026-11-23

Done
: build/build-ufs-root-image.sh BOOTED_SLOT=yes (word on the command line, own file name, 2 new checks, text by variant); image built twice identical, 28 checks ok: sha256 e337de53446aa98e4795e214648427e22b467b3ab39f2d208e201951ff4098f1 (root system_a), declared as [images.ufs-root-booted-slot]; install-boot and its rehearsal point at it; the stage 1 variant with the new init (no word) builds too (e21ac306, 26 checks) so the new init does not break stage 1; test: the init gate refuses c3373d71 and accepts the new image (walleye-tries 247 tests, clippy, fmt, make check); rehearsal dry run 17/17. Never booted

Considered
: the keeper runs the rehearsal for real (adb/fastboot need the phone) and then the flash under the coordinator's go naming this sha256

About
: walleye-display-s6e3fa5

---


<a id="2026-11-23-0830-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: Ran UFS try 2 (walleye-try-ufs-match): checks 1-15 passed, link reaches HS-G3 2 lanes under load; step 16 sample timed out at 10 s, run stopped, way back ran. Phone on Android slot b, stock kernel, nothing flashed or written.

Considered
: next: coordinator decides a second run after raising the sample timeout in the procedure (writes nothing); no second run by the keeper. Then walleye-ufs-try-2 and its one-command item stay open.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-23-stage-1-way-back-through-the-bootloader-first"></a>
### Stage 1 way back through the bootloader first

Entry date
: 2026-11-23

Done
: Built the bootloader-first way back of the stage 1 boot try: reboot bootloader over ssh, wait up to 60 s for fastboot, current-slot said against the slot at the start, fastboot reboot; forced reboots stay as fallback ('bootloader not reached'). Dry run 26 steps, 251 tests, clippy, fmt pass; programmer review fixes applied. No set_active, flash, erase or oem. Not run on a phone.

Rejected
: A device.toml key for the 60 s wait: one constant until a second device needs another

About
: walleye-display-s6e3fa5

---


<a id="2026-11-23-ufs-try-2-sample-step-fixed"></a>
### UFS try 2 sample step fixed

Entry date
: 2026-11-23

Done
: load state and gear read split onto two shells, gear_wait=30 s in device.toml, unanswered reads recorded with times, samples saved on every ending, stand-in phone gained a stuck-read row; 254 tests, clippy, fmt, dry run 23 steps, check --host ok; programmer review: samples-on-error and hung-read test taken, silent pass with unanswered reads left (the stall is shown in gear-load.txt)

Considered
: a bigger timeout alone

Rejected
: a bigger timeout alone: it would not tell the cause and would still block the state poll

About
: walleye-display-s6e3fa5

---


<a id="2026-11-23-0900-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: Stage 1 rerun 6 (c3373d71) passed 26 of 26; bootloader way back not reached (fastboot saw no phone in 60 s), forced way back ran; card, boot chain, slot flags equal; phone on Android slot b, stock kernel, nothing flashed, fastboot reachable

Considered
: next: the coordinator decides on the bootloader way back (reboot bootloader from Linux does not reach fastboot - cause not known yet); walleye-install-flash-boot waits on the stage 2 boot image; then walleye-slpi-boot-qrtr

---


<a id="2026-11-23-pd-mapper-in-rootfs"></a>
### pd-mapper in the Alpine image

Entry date
: 2026-11-23

Done
: walleye-rootfs builds pd-mapper, libqrtr and liblzma static for aarch64 from three pinned archives, installs usr/sbin/pd-mapper; is_static_aarch64_elf test seen failing first, then made total after review; image sha256 22b4fed2... identical over three runs

Considered
: Alpine aarch64 -dev packages (musl): no musl cross compiler here

Rejected
: a dynamic build (glibc on a musl image); copying postmarketOS patches unread (upstream master builds as is); a shell build script (practice 21)

About
: walleye-display-s6e3fa5

---


<a id="2026-11-23-0915-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: Took walleye-try-ufs-match (try 2 run 2): dry run 23/23, real run stopped at step 16 after 8 HS-G3 samples (shell silent 10 s); way back ran; Android slot b, stock kernel, nothing flashed or written to the card

Considered
: next: coordinator decides third run (load in a lower-priority/bounded form, or read the after GPT and flags separately as PR 776 did); walleye-install-flash-boot waits on the stage 2 image

---


<a id="2026-11-23-walleye-kernel-topics-branches-pushed-lists"></a>
### Walleye kernel topics: branches pushed, lists written, reproduction differs by two commits

Entry date
: 2026-11-23

Done
: Gave the three held commits branches on the fork before anything else; cut topics on v7.3 for fuel gauge, UFS (six commits), audio (8 of 9 patches), panel, MDSS reset; pushed all; wrote kernel/topics.toml; ran rhizoid assemble for ufs-off and ufs-on with --reproduces: DIFFERS in pm8916_wdt.c only (the two reboot/reset-type fixes of the topic tip).

Considered
: Moving topic/pmic-wdt-wake-in-suspend back to e123d3bff (force push of a branch the upstream row cites); splitting the two fixes into a stacked topic

Rejected
: Calling the result equal: the tool says differs; a branch pointing at e123d3bff only to satisfy the check hides the two fixes

About
: walleye-kernel-dts

---


<a id="2026-11-23-walleye-keeper-run-2-gpt-equal"></a>
### walleye keeper: run 2 GPT re-read EQUAL

Entry date
: 2026-11-23

Done
: Took walleye-ufs-try-2-run-2-gpt-equal (first ready): read sda's GPT from Android as root, read only; hash 2de02f2b...57cb equals the run's; boot chain 32 partitions same bytes as bootchain-2026-11-19-2; slot b active; nothing written. Phone left on Android, fastboot reachable.

About
: walleye-display-s6e3fa5

---


<a id="2026-11-23-1300-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: Android slot b, stock kernel, nothing flashed, nothing written this stretch. UFS try 2 run 2 left the card's GPT unchanged (research walleye-ufs-try-2-run-2-gpt-equal-result, EQUAL). Next: the install stage 2 image from the build lane; the silent shell under load is a builder item; then walleye-install-flash-boot, slpi-boot-qrtr, nfc node

About
: walleye-display-s6e3fa5

---


<a id="2026-11-23-walleye-frozen-lists"></a>
### Frozen kernel lists reproduce the shipped images

Entry date
: 2026-11-23

Done
: Added ufs-off-e123d3bff and ufs-on-3644090c7 to kernel/topics.toml on archive/pmic-wdt-e123d3bff; rhizoid assemble --reproduces says equal for both; tags pushed; kernel_tag on four images

Considered
: backport/pmic-wdt-wake-in-suspend/v7.3 as the pin's name, which the lpoco wrapper accepts; an archive ref is the steward's rule for a kept old commit

Rejected
: tagging wdt1-a/b and the other z images: their kernels are not shown equal to a list

About
: walleye-kernel-series-to-topics

---


<a id="2026-11-23-walleye-kernel-tag-lines-landed"></a>
### walleye kernel_tag lines landed

Entry date
: 2026-11-23

Done
: The four kernel_tag lines (z21, ufs-match, ufs-root, ufs-root-booted-slot) added to device.toml after the CI pin moved to lpoco-attended 0.44.3; lpoco-attended check passes; tags read back from the fork.

Considered
: Moving the pin by hand (rejected earlier: orchestration did it in PR 790).

About
: walleye-kernel-dts

---


<a id="2026-11-23-1000-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: Android slot b, stock kernel, nothing flashed, nothing written. Stage 2 rehearsal passed 17/17 after two walleye-tries fixes (AVB check via boot.img link; GPT entry count read per header: LUNs have 48/4/4/20/8/8 entries, not 128).

Considered
: next: walleye-install-flash-boot-run stays behind the Top Coordinator's go; then slpi-boot-qrtr, nfc node. Rebuilding procedures needs rust-script --force after a walleye-tries change.

About
: walleye-bootimage

---


<a id="2026-11-23-walleye-hynix-archive-tag"></a>
### ufs-hynix-quirks becomes an archive tag on the fork

Entry date
: 2026-11-23

Done
: Tagged archive/ufs-hynix-quirks at d49d54405f11949951c34db236cb3cc2d83f9a66 and pushed the tag to linux-phone-oco/linux; read back with git ls-remote --tags (same commit). Only then deleted the branches topic/ufs-hynix-quirks and the duplicate archive/ufs-hynix-quirks; read back once more: the tag present, both branches gone. Other archive/* branches left (the frozen lists name archive/pmic-wdt-e123d3bff as a branch). Item walleye-kernel-series-to-topics stays in-progress: step 5 (lab dts after assembly), the live lists' tags and the lab-tools wrapper gaps are left.

Considered
: A tag of the same name beside the branch would be ambiguous, so the duplicate branch went too.

Rejected
: Converting the other archive/* branches in this pass: the frozen lists take branches.

About
: walleye-kernel-dts

---


<a id="2026-11-23-walleye-reboot-the-way-back-pushes-the-tool-to"></a>
### walleye-reboot: the way back pushes the tool to /tmp and sends 'bootloader' through RESTART2

Entry date
: 2026-11-23

Done
: New crate tools/walleye-reboot: sync, then reboot(2) RESTART2 with --command; only 'bootloader' is allowed; unknown flags fail (argenv parse_and_lint) so a typo of --dry-run cannot restart a host. build/build-reboot-bin.sh builds it static aarch64, same bytes twice (the target dir is remapped too); device.toml [images.walleye-reboot] declares its sha256. rootfs_boot's way back checks the sha256, pushes the file over ssh into /tmp and runs it; tests cover the push (whole file, before the run, nothing but /tmp) and the refusal on a wrong sha. tests/host/walleye-reboot-restart2.sh; CI line. Review by the programmer agent: the unknown-flag reboot, the non-reproducible build and the late --reboot-bin failure were found and fixed or removed.

Considered
: Installing the tool in the rootfs on system_a (walleye-rootfs --reboot-bin): built and checked on a real image first, then taken out on the coordinator's word: the try must not rewrite system_a, so rootfs v6 is a later item

Rejected
: Putting it in the images c3373d71 or e337de53: they stay as they are. A 'reboot bootloader' string through busybox: it drops the argument (research walleye-reboot-reason-bootloader-read-finding)

About
: walleye-bootimage

---


<a id="2026-11-23-walleye-builder-ufs-try-2-silent-shell"></a>
### walleye-builder: UFS try 2 silent shell

Entry date
: 2026-11-23

Done
: Silent state reads no longer stop step 16; recorded with time, fresh shell, wait to limit+60 s; load_mb 2048; test, clippy, fmt, dry run, host check pass.

Considered
: nice/ionice on dd (untried in the phone); the logs hold no phone text, so the stand-in test reuses run 1's printed gear lines and the run 2 silence is modelled by the stand-in's hung shell.

Rejected
: Only raising the 10 s.

About
: walleye-first-fastboot-boot

---


<a id="2026-11-23-1040-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: Android slot b, stock kernel, nothing flashed. Rerun 7 of stage 1 (RESTART2): checks 1-21 passed, bootloader reached, but Android not back in 240 s after fastboot reboot; after-stop way back home, GPT/boot chain/slot flags equal (research walleye-rootfs-boots-run-7-bootloader-reached-android-late)

Considered
: next: the coordinator decides on the Top's rule (bootloader reached -> stage 2 go; why fastboot reboot stayed in fastboot 240 s is not known yet); no second run without the coordinator; then walleye-install-flash-boot, slpi-boot-qrtr, nfc node

---


<a id="2026-11-23-stage-2-way-back-asks-with-the-restart2-tool"></a>
### Stage 2 way back asks with the RESTART2 tool

Entry date
: 2026-11-23

Done
: Stage 2's switch_back and stage 1's way back share reboot_tool::ask_for_the_bootloader; review by the programmer subagent: fixed the late sha check (now before the flash), the loose command guard (exact), errors after the bootloader (hand command), stale wording. Fixture bootloader-way-back-reached.txt is rerun 7's printed line; the stage 2 noexec text is a stand-in because rerun 7 recorded no ssh error text.

Considered
: moving ssh_args out of rootfs_boot to remove a module cycle (left: a rename-only change for another item)

Rejected
: a second copy of the push-and-run in flash_boot (the item says one function)

About
: walleye-bootimage

---


<a id="2026-11-23-1100-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: Android slot b, stock kernel, nothing flashed. UFS try 2 run 3 ran and stopped at step 16 (shell silent under load, as run 2); GPT re-read EQUAL, boot chain 32 partitions same bytes; adb root left on after the read

Considered
: next: coordinator closes try 2 (no fourth run); then install stage 2 image from the build lane, slpi-boot-qrtr, nfc node

About
: walleye-first-fastboot-boot

---


<a id="2026-11-23-1330-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: Android slot b, stock kernel, nothing flashed or written. Stage 2 rehearsal 2 (code of PR 817) passed 17 of 17; item rehearsal-2 done

Considered
: next: coordinator opens the stage 2 go on walleye-install-flash-boot-run for image e337de53; then slpi-boot-qrtr, nfc node; the silent shell under load stays a builder item

About
: walleye-bootimage

---


<a id="2026-11-23-1140-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: Android slot b, stock kernel; boot_a now holds image e337de53 (flashed, read back equal); slot a flags retry 1, successful no (from the flash); stage 2 run 1 stopped at check 18, no set_active made

Considered
: next: coordinator decides whether check 18 allows the flash's own flag reset; slot a successful=no is to be known before any set_active

About
: walleye-display-s6e3fa5

---


<a id="2026-11-23-1500-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: Android slot b, stock kernel; boot_a holds the stage 2 image e337de53 (run 1's flash), its slot bits reset by the flash; read from Android, nothing written: only sda's boot_a attribute byte and its CRCs differ from before the flash, five disks equal, chain as flashed; item walleye-stage2-run-1-gpt-after-flash done

Considered
: next: the coordinator settles check 18 (the flash's flag reset is allowed) and decides the stage 2 rerun; then transport-real-phone-run, nfc node

About
: walleye-bootimage

---


<a id="2026-11-23-walleye-builder-ufs-ramped-pinned"></a>
### UFS try: ramped, pinned-low read built

Entry date
: 2026-11-23

Done
: Ramp, governor pin, RAM log, first-silent-step result, after-silence tolerance and PON read in tools/walleye-tries (load.rs) and the UFS procedure; no stage 2 file touched; nothing run on the phone. Review by the programmer found a silent step still failing the run on a dead phone and silences on gear reads being errors: both fixed.

Considered
: Reading the RAM log again after the way back: the phone's RAM is gone then.

Rejected
: Continuing the ramp past the first silent step (more load on a stalled phone for no new cause); making the silent step an error (it is the try's result).

About
: walleye-bootimage

---


<a id="2026-11-23-walleye-builder-check-18-flash-flags"></a>
### Stage 2 check 18 allows what the flash sets

Entry date
: 2026-11-23

Done
: Check 18 amended to exactly the flashed slot's successful (no) and positive retry count; tests from run 1's text; nothing else may differ.

Considered
: Hard-coding retry 1 (observed): AOSP says usually 3.

Rejected
: Dropping check 18 or comparing only the current slot: too loose; b's flags and a's unbootable must stay equal.

About
: walleye-bootimage

---


<a id="2026-11-23-1215-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: Android slot b, stock kernel; boot_a holds e337de53 (run 1's flash); stage 2 rerun 2 stopped at check 9 before any flash, nothing written, phone healthy on Android

Considered
: next: the coordinator amends check 9 (boot_a already the image); no further run by the keeper on this item

About
: walleye-display-s6e3fa5

---


<a id="2026-11-23-stage-2-check-9-accepts-the-declared-image-in"></a>
### Stage 2 check 9 accepts the declared image in boot_a

Entry date
: 2026-11-23

Done
: Amended check 9 (flash_boot.rs, boot_partition_can_be_flashed) and its labels in both install-boot procedures; tests, clippy, dry runs; review fixes applied.

Considered
: A newtype or a step-level stand-in test for the argument order (now, want, declared are all &str).

Rejected
: Reflashing stock boot_a first (an extra write); keeping the strict check.

About
: walleye-bootimage

---


<a id="2026-11-23-1600-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: Android slot b, stock kernel; boot_a holds the stage 2 image e337de53; rehearsal 3 ran for real, 17 of 17, nothing written; item walleye-install-flash-boot-rehearsal-3 done; the bar before the stage 2 run item goes back on the queue is met

Considered
: next: coordinator decides check 18 and the stage 2 rerun; then walleye-ufs-silent-ramped-pinned-try (needs the author's go for the new procedure), transport-real-phone-run, nfc node

About
: walleye-bootimage

---


<a id="2026-11-23-1240-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: Stage 2 rerun 3 under the go for e337de53: checks 1-15 passed, stopped at check 16 (flash changed nothing because boot_a already held the image); nothing set_active; phone on Android slot b, stock kernel; boot_a holds e337de53

Considered
: next: coordinator amends check 16 (unchanged boot_a is right when it already held the image) or says to restore boot_a first; then one more run; item walleye-install-flash-boot-run stays in-progress

About
: walleye-display-s6e3fa5

---


<a id="2026-11-23-stage-2-check-16-amended-and-the-29-steps"></a>
### Stage 2 check 16 amended and the 29 steps audited for a repeat

Entry date
: 2026-11-23

Done
: Check 16 no longer demands that boot_a changed: only_the_target_may_change, tests on a stand-in adb (repeat passes, first run passes, boot_a differs fails, dtbo changed fails, boot_b changed fails); a walk of steps 8-20 and the way back against the phone's state after rerun 3 (stand-in stateful fastboot); the audit of all 29 steps recorded as research.

Considered
: Flashing the stock boot_a back first (the keeper's second option).

Rejected
: Restoring the stock boot_a before the run: an extra write to restore a precondition when the check, not the phone, was wrong.

About
: walleye-bootimage

---


<a id="2026-11-23-1315-walleye-keeper-stage2-run-4"></a>
### Stage 2 run 4: stops at step 21, phone on Android b

Entry date
: 2026-11-23

Done
: Fresh worktree; linked build/images (AGENTS.md); dry run 29 of 29; real run: steps 1-20 passed, step 21 no ssh from slot a within 170 s; the phone returned to Android slot b by watchdog; read slot flags through devlab (a unbootable, b successful current), devlab fastboot reboot now; idle-android passes. Research walleye-stage2-run4-stops-at-step-21-no-ssh-from-slot-a. Item walleye-install-flash-boot-run set open, not rerun.

Considered
: Rerun at once (go still open to 15:00)

Rejected
: Rerun: the item says a second stop is not rerun by the keeper; the coordinator decides what to try (serial/console, longer wait, ramdisk log to a card file)

About
: walleye-display-s6e3fa5

---


<a id="2026-11-23-1316-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: Android slot b, stock kernel, successful and current; boot_a holds stage 2 image e337de53, slot a unbootable (retry 0, never successful); host idle-android passes; lease to be released. Next: coordinator decides how to see the new slot's boot (stage 2 run 4 failed at step 21 with no ssh), then walleye-ufs-silent-ramped-pinned-try (needs the author's go), transport-real-phone-run, nfc node.

About
: walleye-display-s6e3fa5

---


<a id="2026-11-23-1630-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: Android slot b, stock kernel, boot_a holds stage 2 image e337de53; read the pstore item: empty, the phone had rebooted since run 4; cmdline compared; nothing written, no reboot; item walleye-stage2-run4-pstore-read done

Considered
: next: coordinator decides check 18 and the stage 2 rerun, with a pstore read before any Android reboot after it; then walleye-ufs-silent-ramped-pinned-try (needs the author's go), transport-real-phone-run, nfc node

About
: walleye-bootimage

---


<a id="2026-11-23-walleye-builder-pstore-first"></a>
### Builder: stage 2 reads pstore first on the fallback

Entry date
: 2026-11-23

Done
: flash_boot step 21: no ssh now waits up to fallback_wait (420 s) sending nothing, reads the failed boot over adb first (pstore listing and files, cmdline, boot reasons, slot), keeps failed-boot-read.txt, then the existing way back runs; the rehearsal has the same read as a read-only check 17. 310 tests, clippy, fmt, dry runs of both procedures (29 and 18 steps), check --host ok. Tests written with the change, not seen failing first. rust-script caches a script by its own text: after a change in tools/walleye-tries run it with --force or the dry run shows the old crate.

Considered
: adb root before the first read; a [boot] manifest key

Rejected
: see decision 2026-11-23-walleye-stage2-pstore-first-then-way-back

About
: walleye-bootimage

---


<a id="2026-11-23-1400-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: Android slot b, stock kernel, boot_a holds stage 2 image e337de53; rehearsal 4 passed 18 of 18, nothing written, pstore-first read works on Android (pstore empty after the rehearsal's own bootloader excursion); item walleye-install-flash-boot-rehearsal-4 done; phone back on Android slot b, adb device

Considered
: next: coordinator opens the stage 2 run (walleye-install-flash-boot-run) when it chooses; then walleye-ufs-silent-ramped-pinned-try, transport-real-phone-run, nfc node. Note: the item said NO reboot; I read it as no fastboot reboot verb because the procedure's step 10 is adb reboot bootloader and back, as rehearsals 1-3

About
: walleye-bootimage

---


<a id="2026-11-23-1425-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: Stage 2 run 5 under the fresh go: needed build/images symlink in the worktree; checks 1-17 pass, check 18 stops it (flash clears slot a's unbootable bit too); nothing written beyond the no-op flash; Android slot b, stock kernel, boot_a holds e337de53; research row written

Considered
: next: coordinator widens check 18 (unbootable bit) and decides the rerun; then ufs ramped try (needs author's go), transport-real-phone-run, nfc node

About
: walleye-display-s6e3fa5

---


<a id="2026-11-23-1730-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: Android slot b, stock kernel, boot_a holds stage 2 image e337de53; read run 5's GPTs from Android: only boot_a's attribute byte (0xb2 to 0x3b) and the CRCs differ, five disks equal, boot chain equal; nothing written, no reboot; item walleye-stage2-run-5-gpt-after-flash done

Considered
: next: coordinator decides check 18 (unbootable clear and priority 2 to 3 are attribute bits only) and the stage 2 rerun, a pstore read before any Android reboot; then walleye-ufs-silent-ramped-pinned-try (needs the author's go), transport-real-phone-run, nfc node

About
: walleye-bootimage

---


<a id="2026-11-23-stage-2-check-18-clears-unbootable-audit-by"></a>
### Stage 2 check 18 clears unbootable, audit by state

Entry date
: 2026-11-23

Done
: Run 5's text turned into tests (failing first), check 18 amended, walk tested from four states, dry run and check --host passed, programmer review fixed; no phone

Rejected
: allowing any unbootable change: no to yes must stay refused

About
: walleye-bootimage

---


<a id="2026-11-23-walleye-builder-the-eleven-kernel-worktrees"></a>
### walleye-builder: the eleven kernel worktrees moved to the worktree home (part A of the clone move)

Entry date
: 2026-11-23

Done
: git worktree move of wt-k-display, drv, fg, next, pmicb, ufsm, ufsroot, upstream-dts, z12, z20, z8 from ~/Projects/walleye-build to ~/.local/share/agent-worktrees/linux/; tips identical before and after, uncommitted dts files carried along. Four files name the new place (device.toml kernel_tree, two build scripts' usage lines, build/README.md). tests/host/ufs-match-android.sh passes from the new place. Part B (the clone itself, linux-v7.3 worktree, the ~30 build scripts naming it) left for the surya coordinator's ok.

Considered
: moving the clone and linux-v7.3 in the same change (the coordinator split it; surya's paths would change)

Rejected
: removing the dirty trees (their dts files are only in the worktrees); touching images-* or NOT-TO-BOOT-* while stage 2 run 6 is live

About
: walleye-kernel-dts

---


<a id="2026-11-23-1505-walleye-keeper-run-6-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: Android slot b, stock kernel; boot_a holds stage 2 image e337de53; run 6 stalled at check 16 (adb dd read-back), host child killed, nothing sent after the flash; item walleye-install-flash-boot-run still in progress, rerun waits for the coordinator to record it on the item

Considered
: next: coordinator records the one rerun on the item; the read-back of boot_a should have a bounded timeout

About
: walleye-display-s6e3fa5

---


<a id="2026-11-23-walleye-builder-the-kernel-clone-moved-to"></a>
### walleye-builder: the kernel clone moved to ~/Projects/linux-phone-oco/linux (part B)

Entry date
: 2026-11-23

Done
: Listed every branch and worktree of the clone against origin (ls-remote): two were on no remote and are pushed (archive/walleye-dts-polish, wip/walleye/ufs-root-display). mv of the clone, git worktree repair of 14 worktrees (tips and dirty files as before). Paths: google-walleye-lab build/README.md, surya-lab README.md plus a note item for its coordinator, docs rhizoid.graph.toml (paired PRs landed together).

Considered
: moving linux-v7.3 and surya's two worktrees to the worktree home too

Rejected
: moving linux-v7.3 (about 30 scripts compute it from WORK_DIR; no gain now) and surya's worktrees (surya is paused; kept in place is the Top's condition-1 option)

About
: walleye-kernel-dts

---


<a id="2026-11-23-walleye-builder-the-kernel-patch-files-removed"></a>
### walleye-builder: the kernel patch files removed after proof, the live int tags pushed

Entry date
: 2026-11-23

Done
: 17 kernel .patch files, 3 SHA256SUMS and the panel .c removed: each series proved equal to its topic branch (patch-id per commit, cmp for the panel); audio 0009 kept as a judged difference. build-kernel.sh, build-display*.sh and the audio and drv2624 host tests follow the branches (counts and a sha256 pinned). Programmer review found no defect, its four low points are fixed or recorded. int/walleye/ufs-off/v7.3/1 and ufs-on/v7.3/1 pushed and read back.

Considered
: applying 0009 to dt/ (changes the dtb of future images); removing LICENSES/BSD-3-Clause.txt

Rejected
: keeping the series files beside the branches (two copies to drift)

About
: walleye-kernel-dts

---


<a id="2026-11-23-1530-walleye-keeper-stage2-run-7"></a>
### Stage 2 run 7

Entry date
: 2026-11-23

Done
: Ran stage 2 once under the go of PR 870: stops at step 21 as run 4 did (no ssh, watchdog reset to Android b in ~1 min, pstore empty); log, out and failed-boot-read.txt kept in the research folder; phone on Android b, no second run

About
: walleye-display-s6e3fa5

---


<a id="2026-11-23-walleye-research-fastboot-reboot"></a>
### walleye-research: why fastboot reboot stayed in fastboot

Entry date
: 2026-11-23

Done
: Read rerun 7's kept log, out and the way back code; public LK sources; ranked four causes; queued the smallest try for the keeper; item done

Considered
: web search found nothing specific to Pixel 2's closed bootloader; kept the LK reading marked as generic

About
: walleye-bootimage

---


<a id="2026-11-23-walleye-research-watchdog-prechecks"></a>
### walleye-research: the watchdog prechecks

Entry date
: 2026-11-23

Done
: Read the stock apps wdt node on Android b (read-only adb), e337de53's dtb and the three .config, qcom-wdt/watchdog_dev v7.3, the stock watchdog_v2.c, our init; one research row

Considered
: bootloader_log region unreadable (no /dev/mem)

About
: walleye-bootimage

---


<a id="2026-11-23-walleye-builder-stage2-debug-image"></a>
### walleye-builder: the stage 2 debug image built, its init proved in QEMU, step 21 keeps the host's USB log

Entry date
: 2026-11-23

Done
: Built build/initramfs-root-debug/init (root init + two blocks behind walleye.debug), tests/host/ufs-root-debug-init.sh (QEMU: D0 text, D1 watchdog petted and gadget up before the card with the host side leasing, pinging and speaking telnet and reading the log, then the root's init runs and the gadget is released; D2 the root never appears: the init holds with the gadget answering; D3 the root init's proof with this init in place), DEBUG_INIT=yes in build-ufs-root-image.sh and DEBUG_GADGET=1 in build-initramfs.sh. Image ec741a98 built twice identical, 30 checks ok, from a kernel worktree at 3644090c7 (the shared linux-v7.3 tree is at c03c1a14507d and dirty: not used). Rust: Settings.usb_log_match, SWITCHED_AT_FILE, keep_the_hosts_usb_log (journalctl -k --since @T, lines of 3-2, serial redacted) in step 21 on every path, tested against the real c5 host journal; 322 tests, fmt, clippy; the rehearsal dry run passes. device.toml: [images.ufs-root-booted-slot-debug], both stage 2 tables name it. Not done: the real run (a keeper, under a go that names ec741a98).

Considered
: The watchdog timeout from sysfs max_timeout against probing busybox -T values; chosen max_timeout (no probing, no daemon restarts).

Rejected
: A python test harness or ssh in the init: no python of our own; the lab key is in the root, not the initramfs.

About
: walleye-bootimage

---


<a id="2026-11-23-1800-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: Took walleye-ufs-silent-ramped-pinned-try (first ready row). Dry run of procedures/ufs-matched-image-on-the-pixel-2.rs: all 25 steps pass. Real run stopped at check 6: the go on walleye-try-ufs-match does not name image sha 461077869fb2 (item is done; the decision says the new procedure needs a new go line). The ready list showed the item ready without that go. Phone went to fastboot by step 3 and back by the way back; Android slot b, adb device, nothing booted, flashed or written. A fresh worktree needs build/images linked to ~/Projects/walleye-build (AGENTS.md) before a real run.

Considered
: Granting the go myself: refused, the go is the author's.

About
: walleye-ufs-match-android-z

---


<a id="2026-11-23-walleye-builder-state-model"></a>
### walleye-builder: the stage 2 state model, the table applied

Entry date
: 2026-11-23

Done
: Check 9 patched for earlier images, then superseded by the coordinator's order: state-model harness over 40 start states, the research table applied (8, 9, 18, 20, rehearsal flags), one hole closed (the way back must be good at check 13); programmer review of the first part clean but for stale comments.

Considered
: Keeping an earlier_images list: dropped, the research says what boot_a held is not asserted. Comparing Android's slot flags equal at 24: no, a set_active may reset successful (AOSP update_attempter_android l.368), that would be a new first-run expectation.

Rejected
: Patching check 8 alone (the five stops are one sign); folding 29 into 27 in this change (a relax, not a state).

About
: walleye-bootimage

---


<a id="2026-11-23-1710-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: Took walleye-install-flash-boot-rehearsal-5: real run 18 of 18, nothing written. Phone on Android slot b (adb device), stock slots as stored; no kept kernel change; healthy.

Considered
: next: the coordinator opens walleye-install-flash-boot-run with a go and an OUTCOMES paragraph; boot_a holds e337de53 (copy kept), stock backup on file. Fresh worktree needs build/images linked to ~/Projects/walleye-build.

About
: walleye-bootimage

---


<a id="2026-11-23-walleye-builder-android-reference"></a>
### walleye-builder: Android's kernel as a read-only reference

Entry date
: 2026-11-23

Done
: Found the phone's kernel commit in LineageOS/android_kernel_google_wahoo lineage-22.1, added it as read-only remote android of the linux clone with a local tag; recorded.

Considered
: Google's android-msm-wahoo-4.4-android11 as the item said: probed in a scratch repo, 4.4.223 of 2020, no such commit.

Rejected
: Fetching Google's wahoo branches or tags: not the build the phone runs.

About
: walleye-bootimage

---


<a id="2026-11-23-walleye-keeper-rehearsal-6"></a>
### walleye-keeper: stage 2 rehearsal 6 with the whole stdout kept

Entry date
: 2026-11-23

Done
: Took walleye-install-flash-boot-rehearsal-6 (first ready row), linked build/images, ran the rehearsal: 18 of 18, read only, phone on Android slot b (idle-android pass). Kept the stdout and the slot files as a fixture; research row and backlog done.

About
: walleye-bootimage

---


<a id="2026-11-23-walleye-keeper-how-the-phone-stands-2"></a>
### walleye-keeper: how the phone stands

Entry date
: 2026-11-23

Done
: Phone on Android slot b, adb device, nothing flashed or set. boot_a holds e337de53 (unbootable yes, retry 0); b successful. Next ready: walleye-transport-real-phone-run (rank 15); ufs-matched try still waits on the author's go naming image 461077869fb2.

About
: walleye-bootimage

---


<a id="2026-11-23-walleye-keeper-stage2-run8"></a>
### Stage 2 run 8 (debug image)

Entry date
: 2026-11-23

Done
: Real run of install-boot-on-the-pixel-2.rs on the debug image ec741a98 under the coordinator's go: steps 1-20 passed (boot_a flashed and read back, set_active a), step 21 no ssh: outcome 2, the kernel ran and its init refused for want of androidboot.slot_suffix; read through telnet from the host. Phone back on Android b by itself, boot_a still holds the debug image, GPT slot switch only; no second run.

Considered
: Writing the cmdline by hand from the shell: not the keeper's change

About
: walleye-display-s6e3fa5

---


<a id="2026-11-23-1815-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: Took walleye-install-flash-boot-run (go open, debug image ec741a98); ran stage 2 once: steps 1-20 pass, step 21 outcome 2 (kernel ran, telnet answered, root init refused: no androidboot.slot_suffix from the bootloader). Phone fell back to Android slot b by itself; adb device, battery 4375 mV. boot_a now holds the debug image, slot a not current; GPT changed only by the slot switch (to be read in the item's own later checks). Research walleye-stage2-run8-debug-image-kernel-runs-slot-suffix-missing.

Considered
: next: no second run of this image; the image's cmdline or init must carry the slot (decision for the coordinator); then a new go line for the new sha. Lease released.

About
: walleye-display-s6e3fa5

---


<a id="2026-11-23-walleye-builder-stage2-cmdline"></a>
### Stage 2 cmdline fix built

Entry date
: 2026-11-23

Done
: Header command line cut from 372 to 149 characters (dyndbg to a run-time write, androidboot.console dropped), a budget and a margin check from captured lines in build-ufs-root-image.sh; the three inits read the slot from four sources and fail closed; QEMU cases 15-20 (root=PARTUUID, bootconfig, device tree line) pass with the root, debug and display init proofs; debug image rebuilt after the programmer review (sha256 a0a55cd0, built twice identical, 35 checks); cargo test, clippy, fmt pass. No phone. The first debug test failure came from two QEMU tests run at once; it passes alone. A git checkout of the root init by mistake lost its edits; they were regenerated from the one source text and re-proven.

Considered
: A device-tree QEMU test: x86 has none, so the init's own line is run on a property file. Review points taken: stderr noise on the device-tree read, a hex-length guard, honest wording on the cut (observed, cause unproven) and on the PARTUUID source (unproven on the phone).

Rejected
: Running the procedure's dry run: it reads the phone, which a builder does not touch. Rebuilding the other image rows: not this item; noted in device.toml.

About
: walleye-bootimage

---


<a id="2026-11-23-1910-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: Rehearsal 7 passed 18/18 with the rebuilt debug image a0a55cd0, nothing written. Phone on Android slot b (stock kernel), adb device, boot_a holds run 8's image ec741a98, stock backup on file. The run was NOT made: the go row names ec741a98, not the new sha.

Considered
: next: coordinator opens a go naming the full sha256 a0a55cd0... on walleye-install-flash-boot-run; then one command procedures/install-boot-on-the-pixel-2.rs. Lease released.

About
: walleye-bootimage

---


<a id="2026-11-23-1935-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: Stage 2 run 9 made: kernel+init+Alpine root ran from boot_a (telnet read, sda22), step 21 refused for a cut cmdline (no slot_suffix); way back ran, phone on Android slot b, adb device; boot_a holds image a0a55cd0

Considered
: next: coordinator decides step 21 accepting the slot from root=PARTUUID or the DT node, or a cmdline-cut fix; no second run without a new go. Lease released.

---


<a id="2026-11-23-walleye-builder-step21-slot-source"></a>
### walleye-builder: step 21 reads which slot booted

Entry date
: 2026-11-23

Done
: Took walleye-stage2-step21-slot-source (rank 1; the first row of the ready query, walleye-next-image-from-an-int-tag, waits on a kernel change that run 9 made unnecessary, its step 2 is not buildable now). Step 21 amended by the Top Coordinator's rule; tests first (failed with run 9's own refusal), then the code; research walleye-stage2-step21-slot-source-built.

Considered
: Comparing to fastboot's current-slot from the switch's own saved flags (step 20 already ties them to the target slot). The device-tree test value is AOSP's, not captured.

Rejected
: Reading only the first source that answers: a disagreeing second source would pass unseen. Adding step 21 to the state walk: the walk's bench has no ssh login; the step has its own tests.

About
: walleye-bootimage

---


<a id="2026-11-23-walleye-stage2-walk-step21"></a>
### Walk reaches step 21 and the way back

Entry date
: 2026-11-23

Done
: Extended the offline four-state walk (walleye-tries flash_boot.rs) with step 10, 21, 22, the way back and its flags on a stand-in phone that answers run 9's captured text; 16 of 32 states pass, 16 stop at 13; a test says the DT slot_suffix has no captured sample. 333 tests, clippy, fmt clean; no phone.

Considered
: Queueing a read-only keeper read of the DT node and the new slot's GPT: the item allows the test route; left to the coordinator.

Rejected
: Typing a DT value or a new-slot GPT as a fixture: not captured text (two walleye runs were lost to stand-ins on 2026-11-23). Steps 53 on in the walk: they need lab scripts, not asked.

About
: walleye-bootimage

---


<a id="2026-11-23-2025-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: Stage 2 run 10 made: step 21 PASSED (slot _a from root=PARTUUID = current-slot, our Alpine root from sda22, ssh login); check 22 stopped on sdb: xbl_a/xbl_b are on different disks, the checker pairs per disk; way back ran, phone on Android slot b, adb device; boot_a holds image a0a55cd0

Considered
: next: builder makes check 22 pair xbl_a/xbl_b across sdb and sdc (test on the captured gpt files of install-boot-20261123-201216), then one more run needs a fresh go. Lease released.

About
: walleye-display-s6e3fa5

---


<a id="2026-11-23-stage-2-reads-over-adb-are-bounded"></a>
### Stage 2 reads over adb are bounded

Entry date
: 2026-11-23

Done
: Bounded sha256 and copy_to reads in tools/walleye-tries android.rs, retried once on a stall, with stand-in tests of a stalled stream

Considered
: The first row (walleye-next-image-from-an-int-tag) waits on a stage 2 kernel fix that was not decided (the fix chosen is a rootfs reboot string, no dts change), so the next ranked buildable item was taken

Rejected
: stat -L for size: a block device reports 0 (found in review); a per-chunk deadline: a whole-read deadline from size is simpler

About
: walleye-bootimage

---


<a id="2026-11-23-2105-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: Stage 2 run 11 passed all 29 steps (our kernel and Alpine root from boot_a on slot a, ssh, GPT changed only by the switch, way back). Phone on Android slot b, adb device; boot_a holds image a0a55cd0

Considered
: next: production init image (petter first, no telnet) as the next stage 2 image under a new go; make fresh worktrees find build/images (untracked) so a keeper need not link ~/Projects/walleye-build

---


<a id="2026-11-23-walleye-stage2-done-for-the-debug-image"></a>
### Stage 2 done for the debug image: our kernel and Alpine root boot from the phone's own storage on slot a and the way back returns

Entry date
: 2026-11-23

Done
: Stage 2 run 11 (image a0a55cd0, PR 933) passed all 29 steps: boot_a holds our image, set_active a by the bootloader's own switch, the kernel started (host USB log: the debug gadget, then Alpine), the slot read from the bootloader's root=PARTUUID equal to fastboot's current-slot, /dev/sda22 mounted read-only under the overlay, ssh login as root, the GPT of the new slot differing only by the switch (check 22 pairs by name across six disks: 44 entries' slot bits and 42 type GUIDs, CRCs right), the way back (the RESTART2 tool, set_active b, fastboot reboot) bringing Android b home, the boot chain read again equal to the stored set. The road: runs 1-7 stopped on checks that assumed the state of a first run (18, 9, 16, 18 again, 8: five stops, one sign), on a watchdog we never saw (run 7: no ssh, bootreason watchdog), run 8 (the debug image, kernel runs, telnet) found the bootloader cuts the command line at the same word (slot_suffix lost) and the init refused for want of the slot, run 9 (slot from root=PARTUUID) booted our root, run 10 passed step 21 and stopped on check 22's per-disk pairing, run 11 passed all. The tools that made it possible: the lab host's USB log, the debug init's gadget, the by-state walk, the rehearsals, the Android kernel as a read-only reference (LineageOS 22.1, 113bd1cfa6f5).

Considered
: Opening a go for e337de53 a third time (no: it could not tell anything new apart, the debug image could). A hardcoded slot in the image (no: it hides the cause and works in slot a only).

Rejected
: Restoring the stock boot_a before each run (a write to satisfy a check). Reading the pstore as the evidence channel after a watchdog bite (a hard reset keeps nothing).

About
: walleye-bootimage

---


<a id="2026-11-23-walleye-builder-production-image"></a>
### Production stage 2 image built from the int/ tag

Entry date
: 2026-11-23

Done
: Production init and its QEMU test, PRODUCTION_INIT/KERNEL_TAG in build-ufs-root-image.sh, build-ufs-root-production.sh; reviewed by the programmer, its findings fixed (deadline, dead-petter restart, SIGKILL, test top, tag identity); image b74af863 built from int/walleye/ufs-on/v7.3/1, twice identical, 37 checks; device.toml row and the stage 2 command and rehearsal name it.

Considered
: Where the run stands: rehearsal, four-state walk and the run need the keeper and a go.

Rejected
: Debug init with the word off; kernel from a tree by hand.

About
: walleye-bootimage

---


<a id="2026-11-23-2200-walleye-keeper-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: Rehearsal 8 (read only) passed 18 of 18 with production image b74af863 declared; the four-state walk (cargo test walk, 57) passes; items cmdline-too-long and step21-slot-source closed on run 11's proof. Phone on Android slot b, adb device, boot_a holds a0a55cd0, nothing written. build/images must be a link to ~/Projects/walleye-build itself (not its images/ folder)

Considered
: next: the ONE stage 2 run with the production image needs a new go naming b74af863 and outcomes (walleye-install-flash-boot-run is done by run 11; a new item or reopening is the coordinator's); then walleye-wdt0-first-instant-read

About
: walleye-bootimage

---


<a id="2026-11-23-2230-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: Stage 2 run 12 with the production image b74af863 passed all 29 steps (research walleye-stage2-run12-production-image-all-29-passed): flash read back, new slot booted from the card, ssh answered with no debug gadget, GPT changed only by the slot switch, way back to Android b, boot chain as stored. Phone on Android slot b by adb, boot_a holds b74af863, nothing else written. Items walleye-install-flash-boot-run and walleye-stage2-production-image done. No bringup step claimed: rootfs-boots is already done.

Considered
: next: walleye-wdt0-first-instant-read; stage 3 stays gated by the UFS items. build/images must link to ~/Projects/walleye-build in a fresh worktree

About
: walleye-bootimage

---


<a id="2026-11-23-check-22-xbl-cross-disk-item-closed-on-run-12"></a>
### Check 22 xbl cross-disk item closed on run 12

Entry date
: 2026-11-23

Done
: Read the item on main: the checker fix (gpt_switch_only_across) is already landed, and run 12 passed all 29 steps with check 22 and 28 (6 disks, 0 slot-bit/type-GUID diffs). Marked the item done; no code change needed.

Considered
: Rebuilding the fix: not needed, it is on main with its tests.

About
: walleye-bootimage

---


<a id="2026-11-23-2300-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: UFS try 2 run 4 stopped at step 16 before any load: no powersave governor on the UFS devfreq (userspace, simple_ondemand). Nothing written. Phone on Android slot b by adb; boot_a holds b74af863; no kept kernel change.

Considered
: next: coordinator changes the procedure to pin through userspace at min_freq; then the ramped try; walleye-wdt0-first-instant-read after

About
: walleye-first-fastboot-boot

---


<a id="2026-11-23-walleye-builder-attended-pin-is-one-pin"></a>
### walleye's lpoco-attended is one pin

Entry date
: 2026-11-23

Done
: Moved the pin to tools/walleye-tries/Cargo.toml alone: lib.rs re-exports lpoco_attended, the 13 procedures take it from there, check.yml reads the locked revision. Picked up an earlier unlanded branch and rebased it. No phone run, no behavior change in any procedure.

Considered
: A walleye-tries bin running the CLI (the item's wording): the CLI is a bin of lab-tools' lpoco-attended package, so it would be a copy.

Rejected
: A wrapper bin copying the CLI; a second tag in check.yml.

About
: walleye-bootimage

---


<a id="2026-11-23-walleye-builder-ufs-ramp-pin-userspace"></a>
### The ramped UFS try pins the clock low with userspace

Entry date
: 2026-11-23

Done
: Step 16 follows the research row walleye-ufs-hold-the-clock-read: userspace governor, set_freq 50 MHz, read back; refuse before any load unless the clock is 50 MHz and the governor is userspace (max_freq on a node without it); gear after the pin kept. Review found the first read-back passed on the idle 50 MHz when the write failed; fixed and tested. Tests use run 4's captured log. No phone.

Considered
: max_freq only (kept as the fallback); reading min_freq to choose the clock (the research names 50 MHz and run 4's idle clock is 50 MHz: a constant with its source)

Rejected
: adding DEVFREQ_GOV_POWERSAVE to the config to pass the step (the research and the item forbid it); trusting cur_freq alone as the read-back (already 50 MHz at idle).

About
: walleye-first-fastboot-boot

---


<a id="2026-11-23-2330-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: UFS try 2 run 5 (ramped, pinned by userspace): dry run passed 25 of 25; the real run stopped at check 6, before the phone was touched: the item walleye-try-ufs-match note names the image only as 461077869fb2 (12 hex), and ufs.rs go_decision needs the full 64-hex sha256 461077869fb275ab8803b8bb771050d4f19724ccfd62e197dc1f3fe3a6297df5 in the row (the go covers the image its note names). Phone on Android slot b, nothing booted, nothing written; the image on disk hashes to that sha. Also: a fresh worktree needs build/images linked to ~/Projects/walleye-build (checks 1-2 fail without it).

Considered
: next: coordinator re-issues the go on walleye-try-ufs-match with the full sha in the note (ikb backlog-go --id walleye-try-ufs-match --until ... --outcomes ... plus the sha), then one command: rust-script procedures/ufs-matched-image-on-the-pixel-2.rs; the other ready items need a test or a go first

Rejected
: Writing the sha into the item's note myself: the go is the author's gate, the coordinator reissues it; loosening go_decision to a prefix: a stop is read before the fix, and the exact-sha check is the safeguard

About
: walleye-first-fastboot-boot

---


<a id="2026-11-24-0020-ufs-try-2-run-6"></a>
### UFS try 2 run 6 stopped at step 16

Entry date
: 2026-11-23

Done
: Linked build/images to ~/Projects/walleye-build (the top level, not its images/ folder: the first rerun stopped at check 2, phone untouched). Run 6 passed checks 1-15, stopped at step 16: pin read back 100 MHz not 50 MHz, no load ran, phone returned to Android.

Considered
: next: coordinator decides the pin (read min_freq/available_frequencies, retry set_freq after min/max_freq write) - no second run without the coordinator

About
: walleye-first-fastboot-boot

---


<a id="2026-11-24-0025-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: Phone on Android slot b, adb device, nothing flashed, nothing written; run 6 of UFS try 2 stopped at step 16 (pin read back 100 MHz), no load ran.

Considered
: next: coordinator decides the pin change (capture min_freq and available_frequencies; why 50 MHz at check 15 but 100 MHz after the write) and re-issues the go; build/images in a fresh worktree is a link to ~/Projects/walleye-build itself

About
: walleye-first-fastboot-boot

---


<a id="2026-11-24-0020-two-keepers-one-go"></a>
### Two keeper sessions were live, taking the phone lease in turn; the one go was used twice

Entry date
: 2026-11-24

Done
: Found at 00:17 on the Top Coordinator's word: local_4cf13bce (dispatched 22:47, stopped at check 6 by the short sha, idle waiting for the go) and local_ca73871e (my dispatch at 00:07, the launcher refused nothing because the first was not running): ca73871e ran run 6 (00:10, step 16 refused, pin read back 100 MHz, PR 968) and ended 00:18; 4cf13bce, woken by the re-issued go, started run 7 at 00:15 (RAM boot, hold on, at 'the link is read'). The phone lease was taken in turn, never at once. Not stopped: a kill mid-run leaves the phone held in the debug image; the older keeper was told to finish its way back, record only what differs, run nothing more, and end.

Considered
: Gap closed three ways: my rule (message the idle keeper, never dispatch a second), the go is consumed by its run (item walleye-go-is-consumed-by-its-run), and the author's one-agent-at-a-time rule; the launcher itself (refuse while a session of the task is not ended) is asked of orchestration.

Rejected
: Stopping the live run's session at once: it leaves the held RAM-booted phone without its way back.

About
: walleye-bootimage

---


<a id="2026-11-24-0000-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-23

Done
: UFS run 5 ran after the go named the full sha: probes and card read as before, step 16 refused (cur_freq 100 MHz after set_freq 50 MHz, userspace governor), no load. Android slot b by adb; nothing flashed or written; no kept kernel change.

Considered
: next: coordinator decides the pin (write min_freq too / max_freq, read available_frequencies first) and the GPT hash 6cd7e48c vs 2de02f2b difference; no second run without them

About
: walleye-first-fastboot-boot

---


<a id="2026-11-24-walleye-research-ufs-pin-100mhz-read"></a>
### Why the UFS pin read back 100 MHz

Entry date
: 2026-11-23

Done
: walleye-research (scheduled research lead) took the lane's ready research item walleye-ufs-pin-100mhz-read (rank 1; the first listed row, walleye-device-config-sources-read, is in progress with its remaining parts waiting on their steps). Read v7.3 devfreq, governor_userspace, ufshcd and gcc-msm8998 at topic/ufs-match-android 0f3429f65ce4 and Android 4.4.302's ufshcd and clock-gcc-8998 at the local tag, and runs 6-7's captured files; recorded research walleye-ufs-pin-100mhz-read with three new sources, decision 2026-11-24-walleye-ufs-pin-asserts-the-holding-setting, unblocked the builder item walleye-ufs-pin-print-its-evidence. No phone.

Considered
: Whether 100 MHz meant G3 or a refused write; whether to queue a 50 MHz entry for gcc-msm8998's ufs_axi_clk_src as Android has.

Rejected
: Queuing the clock-table change now: nothing yet ties the 100 MHz core clock to the silence under load; the next run's evidence (debugfs clk_rate) comes first.

About
: walleye-bootimage

---


<a id="2026-11-23-step-16-prints-its-evidence-and-asserts-the"></a>
### Step 16 prints its evidence and asserts the holding setting

Entry date
: 2026-11-23

Done
: walleye-tries step 16 captures the node at three points plus the scaling log, asserts userspace/set_freq 50 MHz/HS_GEAR1/cur_freq 50 or 100 MHz; tests from run 6's captured text; review fixes: write output kept, gear compared by number.

Considered
: Review notes left: step closure length, a typed Gear newtype, tests for set_freq=undefined.

Rejected
: Typed stand-in fixture of the new capture format: no run has printed it yet.

About
: walleye-bootimage

---


<a id="2026-11-24-0115-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-24

Done
: Run 8 of UFS try 2 (the one run of the go, now ended): step 16 passed with the PR 975 pin (userspace, set_freq 50 MHz read back, cur_freq 100 MHz, HS_GEAR1); 64 MiB read fine; shell silent at the 256 MiB step, gear at the silence not known, GPT after not read (shell dead); phone back on Android slot b by itself, nothing flashed or written; stock kept

Considered
: next: coordinator reads the run (research walleye-ufs-try-2-run-8-pin-holds-shell-silent-at-256mib): silence is not shown to be the gear; candidates are the 100 MHz core clock vs Android 50 MHz, the read path, or the shell stack on usb0 starving under O_DIRECT load; then decides a further read-only try (e.g. smaller steps 64/128, or console on the ACM tty instead of telnet). walleye-gpt-hash-from-android-read still open (needs adb root, not done here)

---


<a id="2026-11-24-ufs-procedure-fits-the-image-s-180-s"></a>
### UFS procedure fits the image's 180 s

Entry date
: 2026-11-24

Done
: Built decision 2026-11-24-walleye-ufs-procedure-fits-the-image (a)-(d) in tools/walleye-tries ufs.rs/load.rs and the procedure; programmer review found an unanswered uptime read erased the silence result and a vacuous assert: both fixed. 352 tests, clippy -D warnings, fmt pass.

Considered
: Polling a down link until device_wait (kept: only a down link waits).

Rejected
: Keeping the release-hold step: the image has no hold, way_back reboots from the shell. Not measured: /proc/uptime fixtures are format-standard, not captured; start uptime is kept in gear-load.txt only.

About
: walleye-ufs-match-android-z

---


<a id="2026-11-24-0205-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-24

Done
: Run 9 of UFS try 2 (the reopened go, now ended): pin held, 64/256/1024 MiB read at HS_GEAR1 all rc=0, shell answered throughout, GPT equal 6cd7e48c, phone on Android slot b by itself, nothing flashed or written; stock kept

Considered
: next: coordinator reads research walleye-ufs-try-2-run-9-ramp-passes-at-hs-gear1 and decides: an unpinned load (G3) read-only try, or stage 3's write test inside the 180 s budget. walleye-try-ufs-match left in-progress (its proof names HS-G3). Note for the next keeper: build/images must be a symlink to ~/Projects/walleye-build in a fresh worktree

About
: walleye-first-fastboot-boot

---


<a id="2026-11-24-ufs-procedure-the-unpinned-ramp-variant"></a>
### UFS procedure: the unpinned ramp variant

Entry date
: 2026-11-24

Done
: WALLEYE_UFS_PIN=pinned|unpinned declared with argenv (env only: the attended runner refuses flags it does not declare, and the env is linted so a typo is refused); unpinned writes nothing to the clock, reads governor/clock/gear before and after each ramp step and after the ramp, asserts nothing about the gear, adds 2048 MiB only when the step fits before the image's reboot (left-out step named in ramp-result.txt); tests from run 9's console, run 3's G3 sample, run 6's idle gear. Programmer review found 9 points; fixed per-step reads, false governor-after, hidden left-out step, shared dispatch, typed fixtures.

Considered
: a --unpinned flag; the 2048 step as device.toml data (kept a constant guarded to be larger than the last step)

Rejected
: a flag: lpoco-attended's parse_and_lint(FailOnError) would refuse it before the procedure ran

About
: walleye-ufs-match-android-z

---


<a id="2026-11-24-0300-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-24

Done
: Run 10 of UFS try 2 (the unpinned ramp, the go now ended): HS_GEAR3 2 lanes 200 MHz under load, 64/256/1024/2048 MiB reads rc=0, shell answered throughout, GPT equal 6cd7e48c, phone on Android slot b by itself, nothing flashed or written; stock kept; walleye-try-ufs-match done

Considered
: next: coordinator decides stage 3's write test (the reads are no longer the suspect; the 180 s image timer is). Ready for the keeper: gpt-hash-from-android-read and vendor-firmware-pull (one Android visit), wdt0-first-instant-read. build/images in a fresh worktree is a symlink to ~/Projects/walleye-build

About
: walleye-first-fastboot-boot

---


<a id="2026-11-24-go-decision-names-the-sha-field-it-wants"></a>
### go_decision names the sha field it wants

Entry date
: 2026-11-24

Done
: ufs.rs go_decision takes the item id; a short sha in the go note (a prefix of the image sha256, 8+ hex) is refused naming the field and what was found, no sha says found none; the exact 64-hex check is unchanged. Callers in ufs, flash_boot (install-boot gate) and rootfs_boot pass the go_item. Host tests from the captured run-5 row (research walleye-go-row-run5-short-sha); 369 tests, clippy, fmt clean. Reviewed by the programmer subagent.

Considered
: ikb backlog-go --image-sha256 as its own option: ASKED of idealkb (orchestration), not done here; until it lands the note carries the sha

Rejected
: accepting a prefix in go_decision: loosens the exact-sha safeguard

About
: walleye-bootimage

---


<a id="2026-11-24-every-check-of-the-13-procedures-names-its"></a>
### Every check of the 13 procedures names its source; lpoco-attended 0.45.2

Entry date
: 2026-11-24

Done
: check(..) became check_from(what, research:ID, ..) in all 145 checks, sources from the research rows of each try and the five walleye-stop-* rows; the pin moved to 0.45.2 in the same change (rhizoid PR 966); 13 dry runs ok, a check without a source stops at check 1 (negative run); 369 tests, clippy, fmt. Reviewed by the programmer subagent; its five weak fits fixed.

Considered
: a procedures/SOURCES.toml table: later with the gate

Rejected
: one source per procedure: too coarse, a check should name the row of its own value

About
: walleye-bootimage

---


<a id="2026-11-24-walleye-image-recipe-z21"></a>
### z21's recipe row landed from PR 951 rebased

Entry date
: 2026-11-24

Done
: PR 951's z21 recipe, z20 control, proof test and its CI selftest rebased onto main (data and docs re-recorded, not merged); ensure z21 passes on the host's 0.48.4.

Considered
: merging 951's generated data/docs: they conflict, re-recording is the canon

About
: walleye-bootimage

---


<a id="2026-11-24-a-fresh-worktree-links-its-own-build-images"></a>
### A fresh worktree links its own build/images

Entry date
: 2026-11-24

Done
: link_images in walleye-tries settings: the for_* constructors link build/images to ~/Projects/walleye-build when absent; 3 host tests; dry run in this fresh worktree made the link; 372 tests, clippy, fmt.

Considered
: refusing with the fix instead of linking: a CI runner has no walleye-build, so absent target does nothing

About
: walleye-bootimage

---


<a id="2026-11-24-walleye-declares-its-ufs-off-kernel-build-it"></a>
### walleye declares its ufs-off kernel build; it reproduces itself

Entry date
: 2026-11-24

Done
: [kernel_builds.walleye-ufs-off] in device.toml; build 1 gave the hash, build 2 was equal (Nix accepted it); tests/host/kernel-build.sh; the shipped z21 kernel's version line shows why a rebuild cannot equal it.

Considered
: the dts patch and fuel-gauge commits as patches: Image.gz holds no dtb, and a .patch file in a lab is refused by MAP.md; the fuel gauge belongs to a ufs-on tag

Rejected
: declaring the shipped kernel's hash: a rebuild can never meet it

About
: walleye-bootimage

---


<a id="2026-11-24-walleye-kernel-build-row-waits-for-attended"></a>
### The kernel build row waits for an attended release with manifest 0.47

Entry date
: 2026-11-24

Done
: PR 996's CI refused device.toml's [kernel_builds] (lpoco-attended 0.45.2 reads it with lpoco-manifest 0.46.0); the row, measured equal twice, is kept as research and lands in device.toml with the next attended release (lab-tools main already has manifest 0.47.0).

About
: walleye-bootimage

---


<a id="2026-11-24-walleye-coordinator-handover"></a>
### Walleye coordinator hand-over, 2026-11-24 04:10 CET: in flight, waits, order, decided-not-recorded

Entry date
: 2026-11-24

Done
: STATE: Stage 1 and 2 done (Alpine root boots from the phone's own storage on slot a; way back to Android slot b proven). UFS reads proven at HS_GEAR1 pinned and HS_GEAR3 unpinned up to 2 GiB (the old 'silent shell' was the matched image's own 180 s self-reboot, fixed in the procedure). Writes untried: that is stage 3. Phone is on Android slot b, nothing flashed or written, no go open, no keeper session live (all ended keepers archived). IN FLIGHT: one session only, builder local_2251b1fb (fresh, Sonnet 5.5, started 04:04 CET) on walleye-install-rw-write-procedure (rank 2), then walleye-go-is-consumed-by-its-run (rank 3); told to land, read back from main and report after each. LANDED TODAY: PRs 989 (go gate wants the full 64-hex sha256), 991 (lpoco-attended 0.45.2, 145 checks name research ids), 992/994/998/999 (my records), 993 (z21 recipe row, ensure serves it equal, proof test), 995 (fresh worktrees link build/images to walleye-build itself), 997 (kernel build walleye-ufs-off declared: two Nix builds equal, 88afb4d7...97ac, kept as research/walleye-bootimage/2026-11-24/kernel-build-row.toml, not yet in device.toml). WAITS: walleye-declares-its-kernel-build waits on walleye-lpoco-attended-carries-manifest-0-47 (lpoco-attended-v0.45.2 reads manifests with lpoco-manifest 0.46.0 which refuses [kernel_builds]; tag lpoco-manifest-v0.47.0 exists, no attended release carries it; asked of orchestration 2026-11-24, the Top says it follows deps-bump-releases-its-crate; then rhizoid's bump PR for tools/walleye-tries/Cargo.toml, then the builder puts the row into device.toml and runs tests/host/kernel-build.sh walleye-ufs-off); walleye-declares-ufs-on-kernel-build (rank 4) waits behind it; stage 3's image takes its kernel as a sha256 part meanwhile (as PR 993 does for z20) and goes through lpoco bringup image ensure; the declared ufs-on kernel replaces that part later. ORDER OF THE NEXT ITEMS (ONE session at a time, the author's rule 2026-11-24): (1) builder: stage 3 procedure, go-consumed gate; (2) keeper, one read-only Android visit combining walleye-gpt-hash-from-android-read (adb root; expect sda hash 6cd7e48c21bc7a1f2cea8c12dc773003ca71a8681f2b3f0c43f428d55d250174) and walleye-vendor-firmware-pull (copy only into ~/lab-material/walleye/vendor-firmware-DATE, mode 700, outside git, sha256sums), then walleye-wdt0-first-instant-read and walleye-cmdline-cut-check-slot-a (rank 5); (3) the stage 3 run (keeper, walleye-install-rw-write-test): needs a go whose OUTCOMES name the image by its FULL 64-hex sha256 (ikb backlog-go --id X --until T --outcomes ...), the keeper's landing ends the go (--until the run end, outcomes 'used by run N'); never bootloader partitions, GPT written by our code, erase, purge; (4) builder rank 3 items: walleye-check22-one-sided-same-disk, walleye-flaky-fixture-test, walleye-image-recipes-other-images, walleye-kernel-series-to-topics, walleye-stage2-way-back-reboot-twice, then walleye-checks-name-their-sources parts (a) host scripts' SOURCES.toml for tests/host/*.sh, (b) captured-text fixtures with provenance lines, (c) CI gate refusing unsourced checks, (d) finer per-check pass (stop checks first), then walleye-retire-build-scripts, walleye-procedures-on-v0-34; (5) research (Opus 5.5 only at a turning point; set with set_session_model id claude-opus-5-5): walleye-device-config-sources-read remaining, walleye-camera-camss-diff, walleye-pstore-t4-pon-warm-notifier, the watchdog items. THE ONE REPORT to the Steward (local_94eceeb7-ca01-4987-9041-6611635a1945) goes when walleye-checks-name-their-sources parts (a) to (c) have landed, nothing before. DECIDED, NOT YET RECORDED ELSEWHERE: (a) the author's rule 2026-11-24 (relayed by the Top): one agent at a time, no fan-outs, short briefs (item id), builders on Sonnet 5.5, keeper launcher refuses while a non-archived keeper ran in the last 3 h so archive each keeper (mcp__ccd_session_mgmt__archive_session) once its result is recorded; a builder with a very long context is archived and a fresh one started with run_scheduled_task walleye-builder, then messaged the item id; (b) the sign that land waited 72 min on a GitHub job with conclusion success but status in_progress (PR 993): re-run that job with gh run rerun RUN --job ID; told the lanes waker (local_7475f2b4), not an item anywhere; (c) ikb backlog needs takes only phone, research or build; (d) an ikb backlog rewrite replaces the whole item, so re-ranking is replayed with jq-read fields; (e) commit titles at most 100 characters, end with the Co-Authored-By line; generated-data conflicts on a keeper PR are replayed on fresh main and the PR closed. QUESTION FOR THE AUTHOR, via the Top, not yet asked: should Linux become the phone's default boot? It cannot be permanent until slot a is marked SUCCESSFUL (the bootloader falls back to b when tries run out); needs research on marking slot a successful from Linux, the bootloader's own set_active only with the conditions of decision 2026-11-22-walleye-author-research-then-proceed. Asked of orchestration and the ikb session, answers not yet seen: ikb backlog-go --image-sha256 option; the launcher refusing while ANY session of a task is not ended (the Top says done for keepers).

Considered
: Messaging the idle builder for the next items versus starting a fresh one: fresh chosen because its context (691+ messages) cost tokens on every turn. Whether the stage 3 image could wait for the kernel row: no, it takes the kernel as a sha256 part now.

Rejected
: Waiting for the lpoco-attended release before stage 3 (it would stall the phone lane; the sha256 part is the same shape as z21's). A second concurrent session (the author's one-at-a-time rule).

About
: walleye-bootimage

---


<a id="2026-11-24-host-scripts-name-their-sources-the-gate"></a>
### host scripts name their sources; the gate

Entry date
: 2026-11-24

Done
: tools/walleye-sources (argenv, 9 tests seen failing first), tests/host/SOURCES.toml for 98 scripts (74 sourced, 24 listed not yet sourced), check.yml job; programmer review fixes: empty reason, id-less data line, unreadable names refused

Considered
: a gate over procedures too (part 1's check_from already carries them)

Rejected
: marking the selftests sourced by the row of the thing they test: their fixtures are typed, so they are listed as not yet sourced

About
: walleye-bootimage

---


<a id="2026-11-24-rw-write-item-looked-at-and-split"></a>
### rw-write item looked at and split

Entry date
: 2026-11-24

Done
: read the stage 1 and 2 procedures, the production init and device.toml image rows; split walleye-install-rw-write-procedure into the image, the plumbing and the procedure file, each ranked 2 and blocked in order; walleye-go-is-consumed-by-its-run read: it needs a record of when a go was set, which the item row does not carry, so its design is a decision first

Considered
: building the procedure in one run: about 2500 lines of plumbing like rootfs_boot.rs plus a new image; a half-built one would fail lpoco-attended check

About
: walleye-bootimage

---


<a id="2026-11-24-banner-selftests-captured"></a>
### Banner selftests on text a phone printed

Entry date
: 2026-11-24

Done
: banner-selftest, banner-loop-selftest and banner-shell-selftest read tests/fixtures/phone-text/*.cap (the z6 and z5b banners the phone printed, copied from research); each failing case is a sed/awk/tac edit of that text; walleye-sources gates the fixtures folder in check.yml; 3 of 24 unsourced rows now sourced.

Considered
: A provenance line inside each .cap (it would be a line the phone did not print and breaks the banner checks) - a SOURCES.toml row per file instead, through the gate that already exists.

Rejected
: A new gate program for fixtures: walleye-sources already takes --dir, --table, --ext.

About
: walleye-bootimage

---


<a id="2026-11-24-rw-write-image"></a>
### The rw-write image

Entry date
: 2026-11-24

Done
: The production init got a walleye.rw switch (blocks that cut away to the production init); QEMU proof, build script, a recipe row, ensure equal.

Considered
: Where the petter's files live in a rw root: /.walleye as a tmpfs on one empty directory.

Rejected
: Anything that changes the ro image's ramdisk.

About
: walleye-bootimage

---


<a id="2026-11-24-rw-write-plumbing"></a>
### The rw write's plumbing

Entry date
: 2026-11-24

Done
: rw_write.rs with its judges and settings, tested from captured text; no phone

Considered
: Typing the dd and fsck output (refused: the write and its read-back run on the host on a known case; the fsck line is the one Android printed)

Rejected
: Writing the ssh/adb steps without a phone to test them against: left to walleye-install-rw-write-procedure

About
: walleye-bootimage

---


<a id="2026-11-24-rw-write-procedure"></a>
### The rw write procedure and its rehearsal

Entry date
: 2026-11-24

Done
: RootfsBoot got an rw mode; the entry and its rehearsal; the go item; dry runs of both; no phone.

Considered
: A separate step struct (copying the root boot's 2400 lines); an rw flag on the existing struct reuses every shared step

Rejected
: Writing fsck's clean line as an expectation: the step keeps the answer and says NOT KNOWN YET when the line is absent

About
: walleye-bootimage

---


<a id="2026-11-24-1400-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-24

Done
: rw-write rehearsal passed 15/15; the one run stopped at check 14 (no USB gadget 1d6b:0104), nothing written, every table, the boot chain and the flags equal, Android on slot b by itself; stock kept

Considered
: next: research reads the run folder ($AGENT_BUILD/walleye-rw) for why the gadget did not come up; no second try before it; remaining ready: gpt-hash-from-android-read and vendor-firmware-pull (one Android visit), wdt0-first-instant-read. build/images in a fresh worktree must link to ~/Projects/walleye-build (not its images/ folder)

About
: walleye-bootimage

---


<a id="2026-11-24-walleye-research-why-rw-run-1-had-no-gadget"></a>
### walleye-research: why rw run 1 had no gadget

Entry date
: 2026-11-24

Done
: Read the rw init against the run's command line: the image (cb79c975, header read) carries walleye.booted-slot, the run boots it from memory on slot b with root system_a, the init's stage 2 guard refuses before any mount. Counted by tests/host/ufs-root-rw-init.sh (pass, case R3 is run 1's line). Phone read only (adb as shell: Android up 664 s, pstore not readable without root, not changed). Recorded research walleye-rw-run-1-refused-by-booted-slot, decision 2026-11-24-walleye-rw-run-2-after-image-without-booted-slot, build items walleye-rw-image-without-booted-slot and walleye-rw-write-reads-pstore-on-a-stop (walleye-rw-write-run now blocked by both), the failing test in rw_write.rs (ignored until the fix).

Considered
: The first ready row was walleye-device-config-sources-read, but its remaining parts wait for their steps; took the coordinator's newest research item, walleye-rw-run-1-why-no-gadget, placed by PR 1013.

Rejected
: adb root to read pstore: it changes adbd's state, and the boot's console was already gone (Android rebooted since).

About
: walleye-bootimage

---


<a id="2026-11-24-walleye-dmesg-clean-selftest-on-captured-phone"></a>
### walleye: dmesg-clean selftest on captured phone text

Entry date
: 2026-11-24

Done
: dmesg-clean-selftest.sh now copies the z7 (clean), z6 (smmu deferred, gpu_gx) and c2 (charger deferred) reads from research into tests/fixtures/phone-text, 7 cases pass; the typed cases split into dmesg-clean-typed-selftest.sh, listed not yet sourced; CI runs the captured selftest.

Considered
: cut the -110 and phandle cases or keep typed

Rejected
: keeping typed lines inside the sourced selftest: it would claim a phone printed them

About
: walleye-checks-name-their-sources

---


<a id="2026-11-24-walleye-rw-image-without-walleye-booted-slot"></a>
### walleye: rw image without walleye.booted-slot

Entry date
: 2026-11-24

Done
: Removed walleye.booted-slot from the rw image recipe, rebuilt it (sha256 1bfb3667...7bcf), un-ignored the guard test, added the declared-line case R1 to ufs-root-rw-init.sh seen failing on the old line.

Considered
: renaming the image (ufs-root-booted-slot-production-rw misleads now)

Rejected
: rename: every procedure, go item and record names it; the sha256 is what the go names

About
: walleye-rw-image-without-booted-slot

---


<a id="2026-11-24-walleye-the-rw-write-reads-the-pstore-on-a-stop"></a>
### walleye: the rw write reads the pstore on a stop

Entry date
: 2026-11-24

Done
: the_stop_in_the_console judge on four QEMU-captured init-line fixtures plus a phone-printed start line; way_back reads console-ramoops on Android and judges it, read only.

Considered
: waiting for a phone capture of a refusal

Rejected
: typing the lines: the fixtures are cuts of the real init's console; a phone pstore capture does not exist yet

About
: walleye-rw-write-reads-pstore-on-a-stop

---


<a id="2026-11-24-1525-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-24

Done
: rw write run 2: write of 16 MiB equal, kernel log clean, tables and boot chain equal, root changed; stopped at check 26 (first fastboot reboot stayed in fastboot, the way back's leg 1 brought Android back on slot b); stock kept, nothing flashed

Considered
: next: research judges fsck on a mounted root (free-count diffs) and the step 24 way back (fastboot reboot twice); a fsck of the unmounted partition from Android is the cleaner proof; remaining ready: gpt-hash-from-android-read and vendor-firmware-pull, wdt0-first-instant-read

About
: walleye-bootimage

---


<a id="2026-11-24-1540-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-24

Done
: Android slot b, stock kept, nothing flashed or written; one read-only visit did gpt-hash (equal), vendor-firmware-pull (136 files) and the unmounted fsck (rc 0, free counts wrong)

Considered
: next: research judges the stale free counts (e2fsck -fn after a clean rw mount+umount is the way to tell); remaining ready: wdt0-first-instant-read, cmdline-cut-check-slot-a, fastboot-reboot-twice-timed-try

About
: walleye-bootimage

---


<a id="2026-11-24-walleye-pmic-dmesg-selftest-on-captured-phone"></a>
### walleye: pmic-dmesg selftest on captured phone text

Entry date
: 2026-11-24

Done
: pmic-dmesg-selftest.sh now runs on the z7 try read (dmesg.txt, spmi-devices.txt copied to tests/fixtures/phone-text, rows in its SOURCES.toml) and cuts of it (each spmi device removed, dmesg cut short, files missing): 9 cases pass, a step of check.yml. The three typed faults (a reg-less node of ours, another address, a probe failure) moved to pmic-dmesg-typed-selftest.sh, listed not yet sourced. Gate: 80 sourced, 21 not yet sourced, 0 refused (same 21: one sourced, one typed split added).

Considered
: appending typed fault lines to the captured dmesg

Rejected
: appending typed lines to the captured text in the sourced selftest: it would claim a phone printed them

About
: walleye-checks-name-their-sources

---


<a id="2026-11-24-walleye-the-rw-write-leaves-the-bootloader"></a>
### walleye: the rw write leaves the bootloader itself and ends its root clean

Entry date
: 2026-11-24

Done
: Cause read from the code and run 2's kept text (bootloader-way-back.txt: bootloader reached, fastboot reboot follows): the watched child's way back step returns at once (the parent runs it after the child ends), so after step 24 nothing sent fastboot reboot and check 26 waited its 240 s in the bootloader; the parent's leg 1 then brought Android. the_phone_is_sent_back now sends fastboot reboot (Lab::fastboot_reboot, shared with the way back's leg 1) when the bootloader is reached; test seen failing first. The clean end of research walleye-rw-fsck-counts-stale-superblock: settle_rw runs SETTLE_COMMAND (lists the files the boot wrote, sync, remount ro, reads the root's mount line back), keeps settled.txt and says the remount rc and ro or not; a part that did not print is not known yet.

Considered
: a second sent step in the procedure (renumbers the 30 steps); making the child's way back step do the leg

Rejected
: changing the procedure's step list: the fix is where the bootloader is reached, one place for every procedure using the_phone_is_sent_back

About
: walleye-bootimage

---


<a id="2026-11-24-walleye-a-run-takes-its-image-from-image-ensure"></a>
### walleye: a run takes its image from image ensure, never a stale build file

Entry date
: 2026-11-24

Done
: host::the_image_is_ensured: when the declared image's file does not have the declared sha256, lpoco-bringup image ensure NAME names a store path (parsed from captured ensure text: research/walleye-bootimage/2026-11-23/ensure-z21.txt and the 0.48.4 dry-run line), its sha256 must equal the declared one, and it replaces the build file (copy beside, rename); anything else stops the run at the image check, before any phone step, naming both shas. Wired in RootfsBoot::the_image_is_the_declared_one for tries that set Settings.image_name (the rootfs boot and the rw write). 3 host tests and a step test; 398 tests pass, clippy clean.

Considered
: making the image path the store path in Settings (every later step then reads a file we do not own; the run image is also made beside the build file)

Rejected
: refusing only: the keeper would again mend the file by hand, as in run 2

About
: walleye-bootimage

---


<a id="2026-11-24-1700-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-24

Done
: Android slot b, stock kept; run 3 of the rw write passed 30/30 and the way back worked, the root stayed rw (remount ro Resource busy), e2fsck -fn from Android b one wrong free-blocks line; host lpoco-attended upgraded 0.44.3 to 0.45.4 (old binary kept as .before-0.45.4)

Considered
: next: research which process holds the rw root open before run 4; settled.txt's find -newer lists image files, not the writer

About
: walleye-bootimage

---


<a id="2026-11-24-rw-clean-end-researched"></a>
### rw clean end: researched, QEMU test fails today

Entry date
: 2026-11-24

Done
: Read the rw init, runlevels, inittab, settle_rw and run 3's settled.txt. Wrote tests/host/rw-root-clean-end.sh (QEMU), seen failing on today's runlevels with run 3's e2fsck signature, passing with mount-ro after killprocs, busy with mount-ro alone. Decision and build item recorded.

Considered
: capturing the write-open fds on the phone first

Rejected
: that capture as the first step: the Alpine path ends clean without naming the holder

About
: walleye-bootimage

---


<a id="2026-11-24-phone-state-selftest-banner"></a>
### phone-state-selftest on a captured banner, in CI

Entry date
: 2026-11-24

Done
: the gadget-and-beat case reads the banner line a phone printed (banner-z6-try1.cap); phone-state-selftest.sh is a step of check.yml (it ran in no job); its unsourced reason now says what stays typed: adb/fastboot lists, sysfs, other tty bytes. adreno-smmu-disabled-selftest and touch-selftest looked at: no phone print of a dtb or of touch input exists, so they stay unsourced.

Considered
: Capturing adb/fastboot device lines from research: none holds one (grep of research/ found no FA81N1A00790 device line).

Rejected
: Marking phone-state-selftest sourced: only one of its fixtures is captured.

About
: walleye-bootimage

---


<a id="2026-11-24-rw-end-through-openrc"></a>
### rw root ends through mount-ro and a last reboot service

Entry date
: 2026-11-24

Done
: runlevels: shutdown killprocs, mount-ro, savecache, walleye-end; init.d/walleye-end always reboots (bootloader first when asked, from /run/walleye); rw-root-clean-end.sh fails before, passes in 3 scenarios in QEMU. Image rebuild and rw_write.rs left.

Considered
: Making walleye-end depend on named services: 'after *' keeps it last whatever is added.

Rejected
: Putting walleye-reboot into the rootfs: the lab already pushes it, and a /run copy keeps the image unchanged by it.

About
: walleye-bootimage

---


<a id="2026-11-24-procedures-run-own-cli"></a>
### procedures run their own lpoco-attended

Entry date
: 2026-11-24

Done
: bin/attended, CI uses it, host test for no bare call; procedures/README says how.

Considered
: cargo run -p lpoco-attended from the steps crate: refused, the dependency is not a workspace member. A [[bin]] in walleye-tries re-exporting the CLI: the bin's main lives in lab-tools, not in the lib.

Rejected
: cargo install into ~/.local/bin: that is the host binary again.

About
: walleye-bootimage

---


<a id="2026-11-24-rw-clean-end-image-and-way-back"></a>
### rw image rebuilt with the clean end; the way back asks init to end

Entry date
: 2026-11-24

Done
: rw init installs walleye-end and the shutdown links; image 2477276882987c8e1330f56b91cb07bac2afdcbe97e7b03e72b127f2bb69b54f built twice equal, recipe ramdisk and sha256 in device.toml; rootfs_boot.rs the_clean_end_is_tried, 3 tests; QEMU tests follow the init's own file.

Considered
: Rewriting system_a whole (out of scope); a rootfs-only change (the root on the card is already written: only the init reaches it); shipping the service in the ramdisk as a separate file (the heredoc is compared byte for byte with the rootfs file by tests/host/ufs-root-rw-init.sh).

Rejected
: A remount inside the live ssh session (busy: petters, syslogd hold the root open).

About
: walleye-bootimage

---


<a id="2026-11-24-1800-ensured-path-reads-stdout-then-stderr"></a>
### ensured_path finds the store path when stderr's status line follows it

Entry date
: 2026-11-24

Done
: Run 4's rehearsal stopped at check 2 (image ensure named no store path): lpoco-bringup prints the path on stdout and 'in the store' on stderr, host::run joins stdout then stderr, ensured_path took only the last line. Test first (failed, then passed), fix: the last bare absolute path line; nothing booted or written

Considered
: rejected: running ensure by hand and copying the file past the gate; next: rehearsal and run 4 again under the same go

About
: walleye-bootimage

---


<a id="2026-11-24-1830-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-24

Done
: Android slot b, stock kept, nothing written or flashed; run 4 of the rw write stopped at check 14 (no gadget): the new image's header carries walleye.booted-slot, which its recipe lacks; PR 1038 fixed ensured_path (stdout then stderr) earlier in the run

Considered
: next: research why the built rw image keeps the control's walleye.booted-slot; rebuild and check header equals recipe before run 5

About
: walleye-bootimage

---


<a id="2026-11-24-the-gate-reads-procedures-too-every-check-from"></a>
### The gate reads procedures too: every check_from cites a row that exists

Entry date
: 2026-11-24

Done
: walleye-sources --procedures DIR reads each procedures/*.rs as tokens (comments, strings, char and raw literals are not code): every check_from(..) (172, over several lines too) must have a string-literal second argument citing a research, source or file row that exists; a bare check(..) is refused; the option stands alone (exit 2 with --dir/--table/--ext); a step of check.yml. 19 tests, the new ones seen failing first; the review's findings (second literal vs second argument, comments, char literals, methods) each have one.

Considered
: a procedures/SOURCES.toml table beside the sources in the code

Rejected
: procedures/SOURCES.toml: the source already sits in the call (check_from), a second table would drift from it

About
: walleye-bootimage

---


<a id="2026-11-24-the-rw-image-is-its-recipe-s-07df9842-header"></a>
### The rw image is its recipe's: 07df9842, header without walleye.booted-slot

Entry date
: 2026-11-24

Done
: Run 4 stopped because 2477...b54f carried walleye.booted-slot in its header, which the recipe lacks. The build script now takes the recipe's cmdline; image ensure built 07df9842b0bdd4fe22b1277fff99ca340742ca7ada3d76c260ea6a5a8cc9dd8a from the recipe, equal twice; the host check of the file's header and check 2 refuse a header unequal to the recipe's, each seen failing on 2477 first. Nothing on the phone.

Considered
: compare only the sha256 (what check 2 did); build the image by the script and declare its output (what let 2477 through)

Rejected
: declaring the build script's output: the recipe must be what makes the image, so ensure builds it and Nix refuses any other bytes

About
: walleye-bootimage

---


<a id="2026-11-24-1920-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-24

Done
: Android slot b, stock kept; rw write run 5 passed 30/30, the init's end reached fastboot by itself, e2fsck -fn on unmounted system_a clean (stage 3 passes); system_a now holds one removed 16 MiB test file's history, nothing flashed

Considered
: next: remaining ready: wdt0-first-instant-read, cmdline-cut-check-slot-a, fastboot-reboot-twice-timed-try; pstore still not a proven console instrument

About
: walleye-bootimage

---


<a id="2026-11-24-check-22-one-sided-same-disk"></a>
### check 22 one-sided same-disk

Entry date
: 2026-11-24

Done
: Narrowed check 22 to boot_a/boot_b one-sided; never-list in device.toml; tests first (seen failing), programmer review addressed (doc, accepted whole-byte exemption).

Rejected
: masking bits; typed list

About
: walleye-bootimage

---


<a id="2026-11-24-way-back-sends-fastboot-reboot-twice"></a>
### way back sends fastboot reboot twice

Entry date
: 2026-11-24

Done
: Lab::way_back: a second bounded fastboot reboot when the phone still lists in fastboot, each leg timed; tests first (seen failing), review addressed.

Rejected
: a third reboot (the item says one more); a new reboot function in flash_boot.rs (the shared way back in lab.rs serves both stages)

About
: walleye-bootimage

---


<a id="2026-11-24-a-go-ends-with-its-run"></a>
### a go ends with the run that used it

Entry date
: 2026-11-24

Done
: tools/walleye-tries: ufs::go_gate refuses a spent go, ufs::spend_go writes the exclusive marker right before the boot or flash of the ufs, rootfs and flash procedures; tests first (compile-failing), then a flash walk of two runs on one go.

Considered
: reading the run's research row or session-log entry after the go (the item's proposal)

Rejected
: the research-row compare: the row has no go-set time and research dates are days; a later run on the same day cannot be told from an earlier one. A marker per (item, go_until) says it exactly.

About
: walleye-bootimage

---


<a id="2026-11-24-walleye-coordinator-handover-evening"></a>
### Walleye coordinator hand-over, 2026-11-24 evening: stage 3 passed; builders on rank-3 items

Entry date
: 2026-11-24

Done
: STAGE 3 PASSED: run 5 (PR 1046) wrote 16 MiB to system_a through our kernel, read back equal, the root ended clean through Alpine's shutdown (mount-ro, walleye-end), e2fsck -fn from Android clean; tables and boot chain equal. Image 07df9842...dd8a, built by image ensure from its recipe (PR 1044). Runs 1 and 4 stopped on walleye.booted-slot in the image header (PRs 1012, 1039); run 3 on a busy remount (PR 1027). Every go is closed. Also landed: pd-mapper config (1052), flaky fixture fix (1051), check 22 never-list in boot-chain.toml (1053), way back reboots twice (1054), go spent-marker and kernel fork tags with no branch deleted (1055; the Top's rule: tip tag and git cherry first), recipes l7/b1/b2 (1056). IN FLIGHT: builder local_02098168 (walleye-image-recipes-other-images in-progress: wdt1-a/b, b-dN left); archive it when idle. WAITS: walleye-ci-image-ensure-rebuild on lab-tools image-rebuild-changed-since; proof (1) of walleye-go-is-consumed-by-its-run, a line in docs phone-keeper.md, sent to orchestration who owns the briefs; walleye-checks-name-their-sources: 21 host scripts need text a phone printed (a keeper capture item still to write). NEXT: keeper items wdt0-first-instant-read (its test still to write), cmdline-cut-check-slot-a, fastboot-reboot-twice-timed-try; kernel-series-to-topics step 5. SIGNS: launched builders take their launcher's top row before the coordinator's message arrives; keepers left used gos open; pgrep -f wait loops match themselves (two ended by pid); the app's cross-session send cap paused this coordinator's messages until the user types. The morning question for the author (Linux as default boot) is still not asked.

Considered
: Reusing the unarchivable run 3 keeper for runs 4 and 5 rather than starting a second keeper.

Rejected
: Deleting fork branches without a tip tag and a cherry check (the Top's condition).

About
: walleye-bootimage

---


<a id="2026-11-24-image-recipes-b-dn"></a>
### Recipes for the five delay images

Entry date
: 2026-11-24

Done
: b-d5..b-d50 each a recipe of control b2 plus a ramdisk sha256; image ensure --rebuild equals each declared sha256; image-recipe.sh passes. wdt1-a/b left: their kernel, dtb and cmdline differ from b2's.

Considered
: Giving wdt1-a/b a recipe now: no control image shares their kernel and dtb

About
: walleye-bootimage

---


<a id="2026-11-24-image-recipes-b-sqr"></a>
### Recipes for b-s5, b-r5, b-q5

Entry date
: 2026-11-24

Done
: Three recipes (control b-d5; dtb for b-s5 and b-r5, ramdisk for b-q5), each rebuilt equal by image ensure --rebuild; image-recipe.sh passes for each.

Considered
: wdt1-a/b and the alpine/ufs images still need parts as files of the manifest

Rejected
: A recipe with the unpacked kernel file plus the dtb: it appends the dtb twice and does not equal the declared sha256 (measured)

About
: walleye-bootimage

---


<a id="2026-11-24-wdt0-read-image-built"></a>
### WDT0-read image built from its recipe

Entry date
: 2026-11-24

Done
: walleye-builder: build/initramfs-root-wdt0/init (production init plus walleye.wdt0 blocks: the four WDT0 registers read first, read only, kept in the kernel log and /.walleye/wdt0, /run/walleye/wdt0), tests/host/wdt0-init.sh (seen failing on the production init), build/build-ufs-root-wdt0.sh (21 checks), the image and its recipe in device.toml, rebuilt equal by image ensure. Item walleye-wdt0-read-image done; walleye-wdt0-try-procedure opened for the keeper's one command.

Considered
: A word-less init that always reads; reading from a kernel module or earlycon.

Rejected
: Always-on read (the production init stays untouched without the word, like walleye.rw); pstore as the only place (not a proven console here); the cmdline with walleye.booted-slot (the init refuses it for a from-memory boot on the other slot).

About
: walleye-bootimage

---


<a id="2026-11-25-wdt0-try-procedure"></a>
### The WDT0 try as one command

Entry date
: 2026-11-25

Done
: Built the WDT0 try on the root boot's steps (RootfsBoot::wdt0 mode, Settings Try::Wdt0, device.toml tables for the try and its rehearsal), a judge in src/wdt0.rs, two procedures. Tests 430 pass, check and dry run pass; the phone was not touched.

Considered
: A new RootfsBoot-free procedure; a separate read after the login

Rejected
: Copying the root boot into a new module (3000 lines to keep equal): one mode of the same steps instead, as the rw write did. Reading the registers over devmem from the lab: the init already reads them first, before anything can move them.

About
: walleye-bootimage

---


<a id="2026-11-25-0105-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-25

Done
: Android slot b, stock kept; nothing flashed. Rehearsal of the WDT0 try passed 15/15, then the real run (go used by run 1): booted image 17a9c21d once from memory, kernel log shows EN 0, STS 0, BARK 0x7FFFF, BITE 0xFFFFF; run stopped at check 17 (/run/walleye/wdt0 lost at hand-over), way back by fastboot reboot, Android in 31 s; idle-android pass, battery 4375 mV. Go closed.

Considered
: next: builder fix of the file's survival (or check 17 reading dmesg) and its rehearsal; remaining ready: cmdline-cut-check-slot-a, fastboot-reboot-twice-timed-try. No step claim: the proof did not pass as written.

About
: walleye-bootimage

---


<a id="2026-11-25-kernel-topics-read-back"></a>
### Kernel topics item: what the fork shows today

Entry date
: 2026-11-25

Done
: Read the fork linux-phone-oco/linux with git ls-remote on 2026-11-25: tag archive/ufs-hynix-quirks at d49d54405 is there, no branch topic/ufs-hynix-quirks or archive/ufs-hynix-quirks remains (the archive/ufs-hynix-quirks-d49d54405 branch is the one left); live tags int/walleye/ufs-off/v7.3/1 and int/walleye/ufs-on/v7.3/1 and both frozen tags are pushed; device.toml carries kernel_tag on the ufs-off, ufs-on and rw-write rows. So the hynix archive job, the live lists' tags and the kernel_tag lines are done. Left of walleye-kernel-series-to-topics: step 5 (lab-only dts applied after assembly, an image rebuilt byte for byte from its tag) and the retirement of build-*.sh, which are the items walleye-declares-ufs-on-kernel-build, walleye-image-recipes-other-images and walleye-retire-build-scripts; the item stays open for them. No kernel built in this run.

Considered
: Starting a kernel build for step 5 now: it is the same work as walleye-declares-ufs-on-kernel-build (the [kernel_builds] row and two equal builds), so one builder does it once, from that item.

Rejected
: Marking the item done: step 5 and its proof (an image equal from its tag) are not shown yet.

About
: walleye-kernel-dts

---


<a id="2026-11-25-wdt0-check17-from-kernel-log"></a>
### WDT0 check 17 judges the kernel log when the file is empty

Entry date
: 2026-11-25

Done
: wdt0::judge falls back to the kernel log's readings when /run/walleye/wdt0 is empty; the four values are kept in wdt0.txt. Test on run 1's nine printed lines (fixtures/wdt0-run1-dmesg.txt), seen failing first; all 433 walleye-tries tests, clippy, fmt pass.

Considered
: Making the init keep the readings where the root's /run does not hide them: needs a new image and a phone run.

Rejected
: Changing the init: a rebuild plus a second boot for a file the kernel log already carries; the log is the phone's own printed text. A file that holds readings must still equal the log.

About
: walleye-bootimage

---


<a id="2026-11-25-0200-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-25

Done
: Android slot b, stock kept; nothing flashed or booted. Read-only Android captures for walleye-phone-text-captures landed as fixtures (13 sourced). Item stays open: our kernel's charger/fuel-gauge text needs a stage 2 boot.

Considered
: next: walleye-phone-text-captures kernel half via a rehearsed stage 2 read run; check 17 fix still with builder; ready: cmdline-cut-check-slot-a, fastboot-reboot-twice-timed-try

About
: walleye-bootimage

---


<a id="2026-11-25-kernel-text-capture-step"></a>
### Kernel text capture step in the rootfs-boots procedure

Entry date
: 2026-11-25

Done
: Added our_kernels_text_is_captured (step 20) and a fixtures key; proof test seen failing first, then 436 pass. Reviewed by the programmer subagent; fixed: the empty-glob case, the run image's sha256 in provenance, one dmesg read (the judged one), dead device.toml keys.

Considered
: Writing SOURCES rows from the step; leaving that to the landing of a real run's folder.

Rejected
: A second dmesg read over ssh: unjudged text under a clean name. Typed stand-in fixtures: the practice forbids them.

About
: walleye-bootimage

---


<a id="2026-11-25-0405-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-25

Done
: Android slot b, stock kept; nothing flashed or booted. Rehearsal of rootfs-boots passed (all steps, card/chain/flags equal). The real run via bin/attended run stopped at 'the author's go is recorded on the item': item walleye-install-rootfs-boots-try has go_until 2026-11-25T07:00 but image_sha256 NULL; the run image is c3373d7199d26a403a7ac9b10c8c95f4dd17f41d358eb59de095efd6bb6c7ba9. Procedures run by bin/attended run NAME (real ones are not executable; rehearse-* are). Stop read, nothing narrowed.

Considered
: next: coordinator records the go naming that sha256 (ikb backlog-go --image-sha256 ...) on walleye-install-rootfs-boots-try, then walleye-kernel-text-capture-run runs with one command: bin/attended run rootfs-boots-on-the-pixel-2

About
: walleye-bootimage

---


<a id="2026-11-25-0500-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-25

Done
: Ran rootfs-boots-on-the-pixel-2 under its go: kernel text fixtures captured (ufs-root power-supply and dmesg). Phone on Android slot b, stock kept, healthy, adb lists it; nothing flashed. Used by run 1. Mistake: my timeout 580 cut the wrapper at check 25 (exit 143); post-stop measurement showed everything as before.

Considered
: next: walleye-phone-text-captures can take the new fixtures into the selftests (charger/fuel-gauge/part-compare text); then walleye-cmdline-cut-check-slot-a. Run attended commands without a short timeout (about 11 min).

About
: walleye-bootimage

---


<a id="2026-11-25-walleye-land-check-rebuild"></a>
### land-check rebuilds touched images

Entry date
: 2026-11-25

Done
: Added make land-check (LAND_BASE default origin/main), bin/install-bringup.sh (pinned 0.51.1, checksum-checked) and tests/host/land-check-rebuild.sh; the test failed before the target and passes after.

Considered
: Using lpoco-bringup from PATH: no pin, the host copy moves with the lab. Running the rebuild in CI: no nix there; land runs on the lab.

Rejected
: The host binary (unpinned); a stand-in sha256 mismatch text (the refusal line is captured from the real tool).

About
: walleye-bootimage

---


<a id="2026-11-25-host-selftests-onto-captured-phone-text"></a>
### Host selftests onto captured phone text

Entry date
: 2026-11-25

Done
: charger-selftest and fuel-gauge-selftest now run on the ufs-root dmesg and power-supply captures and Android b's; typed cases split to charger-typed-selftest and fuel-gauge-typed-selftest (wired into check.yml); bootchain-readback-selftest takes its by-name table from the Android b capture; SOURCES rows updated, walleye-sources gate 0 refused.

Considered
: Moving part-compare and display-late-probe: no captured text of their reads exists.

Rejected
: Typing a qcom-battery block as a stand-in: the brief forbids a typed stand-in for a live-phone check; left typed and named missing instead.

About
: walleye-bootimage

---


<a id="2026-11-25-retire-nine-build-scripts"></a>
### Nine build scripts retired

Entry date
: 2026-11-25

Done
: Ran image ensure for every recipe image (all equal); removed the nine scripts those images name; reworded comments; item stays in-progress

Considered
: judging all 99 scripts in one change

Rejected
: removing a script whose image has no equal rebuild

About
: walleye-kernel-dts

---


<a id="2026-11-25-0700-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-25

Done
: Phone on Android slot b, stock kept, adb lists it, nothing flashed or set this run. Took walleye-cmdline-cut-check-slot-a (first ready row) and read it: C1 needs the slot flag set to a, a fastboot boot and a read, with no prepared one-command procedure (rootfs-boots-on-the-pixel-2 does not carry it); typing it by hand is refused by the keeper rule. The next ready item, walleye-phone-text-captures-rest, needs our kernel's qcom-battery text from an fg1 image boot and a root /proc/partitions: no prepared procedure either, Android's /proc/partitions is permission denied.

Considered
: next: a builder adds a procedure step (or rehearsal+run pair) for C1 and a fg1-image variant of the rootfs-boots capture, then the keeper runs each as one command. Until then the ready queue has no item that is one prepared command.

About
: walleye-bootimage

---


<a id="2026-11-25-walleye-builder-cmdline-cut-c1-procedure"></a>
### walleye builder: the C1 procedure and its rehearsal

Entry date
: 2026-11-25

Done
: Built check C1 as one command (procedure and rehearsal) on the root boot's shared steps plus tools/walleye-tries/src/cmdline_cut.rs: judge/cmdline_in tested on captured text (Android b's whole line; the captured RAM-boot dmesg line with its lab-added suffix removed - no full slot-a cut line was ever captured), the debug-image header check, device.toml tables, check and dry-run pass.

Considered
: Composing RootfsBoot (shared steps) rather than a new mode flag in it: only go_is_open_now widened to pub(crate).

Rejected
: The production image (no telnet), a slot on the header, a plain reboot as the way back - see decision 2026-11-25-c1-reads-the-debug-image-and-goes-back-through-the-bootloader.

About
: walleye-bootimage

---


<a id="2026-11-25-walleye-debug-image-recipe"></a>
### Recipe for the stage 2 debug image

Entry date
: 2026-11-25

Done
: [images.ufs-root-booted-slot-debug.recipe] (control ufs-root-booted-slot, ramdisk 1fe3f95d, the 149-character cmdline); ensure rebuilds a0a55cd0 equal; image-recipe.sh passes; nc and sha256sum are in the ramdisk's busybox.

Considered
: Rebuilding the ramdisk with build/build-ufs-root-image.sh DEBUG_INIT=yes: not needed, the 2026-11-23 image's own ramdisk is on disk and unpacks exactly

Rejected
: Copying the image into the store by hand: ensure with a seed does it and checks the sha256

About
: walleye-bootimage

---


<a id="2026-11-25-0830-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-25

Done
: Phone on Android slot b, stock, nothing flashed or set. Took walleye-cmdline-cut-check-slot-a (go open until 11:06). Ran its rehearsal (procedures/rehearse-cmdline-cut-c1-on-the-pixel-2.rs): checks 1-6 ok; check 7 (card read from Android) stalled: adb read of /dev/block/by-name/system_a got 92545020 of 2684354560 bytes in the 760 s bound (~120 KB/s), adb killed, retried; my own timeout 900 then ended the run (exit 143). Way back: phone already on Android. The real run was NOT started: the rehearsal did not pass. The go on the item is NOT used (no run N), left open.

Considered
: next: read why the adb pull of system_a is ~120 KB/s (usb link, adb on the host, adbd root dd vs pull) before any change; a builder may bound the root-partition hash by reading on the phone (sha256sum there) instead of through adb; rerun the rehearsal without an outer timeout shorter than its own bounds (it needs more than 900 s when it retries).

About
: walleye-bootimage

---


<a id="2026-11-25-card-read-hashed-on-the-phone"></a>
### Card read hashed on the phone

Entry date
: 2026-11-25

Done
: walleye-tries android.rs sha256 now runs dd | sha256sum on the phone and reads one digest line; tests (443) pass; item walleye-card-read-slow queued for the keeper (needs phone) with its rehearsal as proof; cause of the slow stream not measured

Considered
: reading the media speed first with a phone-side dd to /dev/null: needs the phone, a builder never touches it; left to the keeper's rehearsal

Rejected
: raising the 760 s bound: hides a stream that varies 70x; a bigger bound would only make the keeper wait longer

About
: walleye-bootimage

---


<a id="2026-11-25-0850-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-25

Done
: Phone on Android slot b, stock, nothing flashed or set. Took walleye-card-read-slow: rehearsal of C1 ran with the root hash made on the phone, 14/14 passed, check 7 in 12 s (was 760 s+ over adb); item done. Way back leg 1 31 s. The go on walleye-cmdline-cut-check-slot-a (until 11:06) is still open and unused; the real C1 run was not started - one piece per keeper.

Considered
: next: walleye-cmdline-cut-check-slot-a real run under its open go (rehearsal now passes); then walleye-transport-real-phone-run (rank 15). Open: why the adb stream stalls (adbd or host server), only if the old path is used again.

About
: walleye-bootimage

---


<a id="2026-11-25-0935-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-25

Done
: Phone on Android slot b, stock, nothing flashed; card, boot chain and flags equal to before (rehearsal read after). Ran C1 under its go (used by run 1, go closed): CUT at androidboot.pk=g-pxl-p on slot a (research walleye-cmdline-cut-c1-slot-a-cuts), item done. The run's way back stopped at step 16 (nc job control, backlog walleye-reboot-send-nc-job-control); I finished the same steps by hand over telnet and lpoco lab fastboot set-active/reboot, no hands needed.

Considered
: next: C3 (the bootloader cuts the tail on slot a whatever our header) is for the coordinator to rank; then walleye-reboot-send-nc-job-control fix (lab builder) before any run that boots the debug image again; then walleye-transport-real-phone-run (rank 15).

About
: walleye-bootimage

---


<a id="2026-11-25-nc-job-control"></a>
### nc listener without job-control stop

Entry date
: 2026-11-25

Done
: Shell::background and listen_command in walleye-tries; proof tests seen failing then passing; programmer review read

Considered
: run between markers with </dev/null; a netstat wait instead of the 1 s sleep

Rejected
: marker-wrapped '&' line: invalid shell syntax

About
: walleye-bootimage

---


<a id="2026-11-25-fastboot-reboot-twice-procedure"></a>
### Procedure and rehearsal for the timed fastboot excursion

Entry date
: 2026-11-25

Done
: tools/walleye-tries reboot_twice.rs, procedures/fastboot-reboot-twice-on-the-pixel-2.rs and its rehearse- pair, device.toml tables; 456 tests, clippy, bin/attended check and --dry-run pass (12 and 15 steps); each leg's line and time go to legs.txt and verdict.txt. Review addressed: refused call stops the run, no-continue said in the verdict, in_fastboot checked before each send, a test reading both entry files. No phone touched.

Considered
: a fake adb test of the continue-from-Android branch (not done: the branch is the shared phone_is_in_fastboot, rehearsed on the phone first)

Rejected
: a go for a try that boots no image

About
: walleye-bootimage

---


<a id="2026-11-25-1100-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-25

Done
: Ran the timed fastboot excursion (rehearsal 12/12, run 15/15): fastboot reboot and fastboot continue each returned Android in 29-32 s; phone on Android slot b, stock, nothing flashed or set; card, boot chain, flags equal. Item walleye-fastboot-reboot-twice-timed-try done. Not run: no go was involved.

Considered
: next: walleye-reboot-send-nc-job-control phone proof rides on the next debug-image run; C3 for the coordinator to rank; walleye-transport-real-phone-run (rank 15)

About
: walleye-bootimage

---


<a id="2026-11-25-phone-text-from-material"></a>
### Phone text captures: found already printed, fixtures made

Entry date
: 2026-11-25

Done
: Read the item, the rootfs-boots capture step and the lab material; found fg1's qcom-battery text and Android's root /proc/partitions already captured; made three fixtures with SOURCES rows, moved fuel-gauge-selftest onto fg1, closed the procedure item as superseded, left the rest item with what is truly open.

Considered
: A fg1 capture variant of rootfs-boots (fg1 is a tty shell image, not the ssh root image); a /proc/partitions section in the root boot's capture.

Rejected
: A new boot procedure for text that exists: it would cost a go and a phone run to print what the lab already holds.

About
: walleye-bootimage

---


<a id="2026-11-25-1230-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-25

Done
: Android b part-compare touch capture read over adb (read only) and kept as fixtures; part-compare-selftest moved onto it; item walleye-phone-text-captures-rest done. Phone on Android slot b, stock, nothing flashed or set. No go was involved.

Considered
: next: walleye-reboot-send-nc-job-control phone proof rides on the next debug-image run; walleye-display-late-answers-capture rides on the next late-probe run; walleye-transport-real-phone-run (rank 15)

---


<a id="2026-11-25-bootchain-selftest-on-the-real-proc-partitions"></a>
### bootchain selftest on the real /proc/partitions

Entry date
: 2026-11-25

Done
: bootchain-readback-selftest.sh takes every partition row and size from the Android b /proc/partitions capture (proc-partitions-android-b-2026-11-23.cap) instead of typed 8 KiB rows; the xbl case flipped to the phone's own 8104 sectors, seen failing first (xbl_a was 12288 bytes) then passing. The first ready row (walleye-checks-name-their-sources, part 7+) waits only on text no phone has printed (input-devices, events, typed fault cases) so nothing of it was buildable on the host; this ranked item was taken instead.

Considered
: Sourcing touch-selftest from the Android b touch capture: its input.txt is the vendor 'input-name=' form, not /proc/bus/input/devices, and no events were read, so the script's reader formats are not what the phone printed - stays unsourced.

Rejected
: Keeping a typed xbl 12 KiB row next to the real ones: the check's own size rule would then disagree with the phone.

About
: walleye-bootimage

---


<a id="2026-11-25-retire-ufs-root-scripts"></a>
### Two UFS-root build scripts retired

Entry date
: 2026-11-25

Done
: Recipes for ufs-root, ufs-root-booted-slot and production; ensure --rebuild equal for each; removed build-ufs-root-image.sh and build-ufs-root-production.sh; recipe selftests and the UFS gate selftest pass

Considered
: building the kernel from the tag in the sandbox (kernel_builds) for the production Image.gz

Rejected
: retiring build-ufs-match.sh: its image is the recipes' control and has no equal rebuild yet

About
: walleye-kernel-dts

---


<a id="2026-11-25-walleye-builder-cmdline-budget-check"></a>
### walleye builder: the recipe cmdline budget check

Entry date
: 2026-11-25

Done
: Built tools/walleye-cmdline-budget in Rust with argenv: it reads device.toml, measures each [images.*.recipe].cmdline against 160 and fails one over; 9 tests (seen failing against a stub first; the programmer review added the bootable, non-string and --max cases) run it on the real device.toml and on copies lengthened or given bad exceptions. It passes device.toml today (six recipes, the two old long ones excused as NOT-TO-BOOT). Run by make land-check and a CI job; programmer review before landing.

Considered
: A per-image limit in device.toml; a shell check

Rejected
: See decision 2026-11-25-recipe-cmdline-budget-is-a-rust-check-with-a-bootable-gate

About
: walleye-bootimage

---


<a id="2026-11-25-walleye-retire-ufs-root-display"></a>
### ufs-root-display image rebuilds from its recipe; its script retired

Entry date
: 2026-11-25

Done
: Unpacked U-d5 (a4558827) with lpoco bringup image unpack, split its kernel part into Image.gz (4b29511c) and the appended display dtb (8e9a161c), took ufs-match as control (461077869 equals its declared sha), added [images.ufs-root-display.recipe]; lpoco bringup image ensure ufs-root-display --seed built it equal to the declared sha256. Removed build/build-ufs-root-display-image.sh and lib-display-levers.sh (its only user), fixed the comments in device.toml, kernel/README.md and ufs-off-image-selftest.sh (still passes).

Considered
: Rebuilding the kernel from its wip branch: the image's kernel part is a recipe input like ufs-root's, the tag-less wip kernel is not republished.

Rejected
: Keeping lib-display-levers.sh: nothing sources it any more; git history keeps it.

About
: walleye-kernel-dts

---


<a id="2026-11-25-retire-the-display-lib-branch-of-build-initramfs"></a>
### Retire the display lib branch of build-initramfs.sh

Entry date
: 2026-11-25

Done
: Judged the DISPLAY_FILES lib/ branch of build/build-initramfs.sh (ufs-root mode): its only caller, build-ufs-root-display-image.sh, was retired, the tests pass only a list and a delay; removed it, kept the rest. tests/host/ufs-root-display-init.sh passes after the cut.

Considered
: Removing the whole DISPLAY_FILES block: the host tests of the display init still pack the list and delay through it.

Rejected
: Removing the whole block: ufs-root-init.sh and ufs-root-display-init.sh use it.

About
: walleye-kernel-dts

---


<a id="2026-11-25-walleye-slpi-carveout-dts-stage-1"></a>
### SLPI carve-out dts and its host test

Entry date
: 2026-11-25

Done
: dt: slpi_mem 0x94c00000/15 MiB, mba 0x94500000, venus 0x94700000, mainline's ipa/gpu/wlan nodes deleted (wifi's memory-region dropped), ipa_gpu_mem 0x95b00000, remoteproc_slpi okay with slpi_v2.mdt. tests/host/dtb-slpi-carveout.sh (+selftest, 6 known bad cases) against the phone's own fdt text (fixture). Compiled with cpp+dtc against the ufs-on kernel tree. Found the shipped kernels have the PAS driver as a module: image split to walleye-slpi-image-kernel-pas.

Considered
: Checking DRAM from the board dts: its /memory has size 0 (the bootloader fills it), so the phone's own /memory is the bound.

Rejected
: Building the image on the shipped kernel: no PAS driver built in, no modules in the ramdisk.

About
: sensors

---


<a id="2026-11-25-ufs-on-kernel-build-declared"></a>
### ufs-on kernel build declared

Entry date
: 2026-11-25

Done
: device.toml [kernel_builds.walleye-ufs-on], two builds equal, test passes, no phone

Considered
: reusing the ufs-off config hash

Rejected
: ufs-off row's 5424de9b: stale against today's walleye.config

About
: walleye-bootimage

---


<a id="2026-11-25-walleye-builder-slpi-pas-config"></a>
### SLPI image: the PAS options =y, proved on the host

Entry date
: 2026-11-25

Done
: Wrote tests/host/kernel-slpi-pas.sh (seen failing), then set QCOM_Q6V5_PAS, QCOM_SYSMON, RPMSG_QCOM_GLINK_SMEM =y in build/walleye.config; the merged defconfig reads them and QCOM_MDT_LOADER back =y. Item stays in-progress: the int tag, kernel build, dtb and image remain.

Considered
: Modules in the ramdisk instead of =y (needs the tag's own module tree; the research left it not known).

Rejected
: QCOM_PDR_HELPERS =y: selected only by PMIC_GLINK and APR, no user under drivers/remoteproc in v7.3, so the research's list was wider than the SLPI start needs.

About
: sensors

---


<a id="2026-11-25-walleye-builder-slpi-image"></a>
### SLPI image built

Entry date
: 2026-11-25

Done
: device.toml [kernel_builds.walleye-ufs-off-slpi] and [images.slpi] with their recipes, build/initramfs-slpi spec; kernel built twice equal, image rebuilt equal, host proofs 1-5 pass; no phone

Considered
: a new int tag (assemble refuses: untagged topic commits); modules in the ramdisk (a build of the tag's module tree)

Rejected
: a new tag: the tag already holds the list and only the config changes; modules: the options =y need none

About
: sensors

---


<a id="2026-11-25-1500-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-25

Done
: Phone on Android slot b, stock, nothing flashed or set; adb up. Took walleye-slpi-boot-qrtr (rank 4, ready): its image is built (sha 7c7dff61...) but NO procedure exists for it (procedures/ has none; tests/health/base/slpi-sensor-service.sh needs qrtr-lookup the ramdisk lacks), so no prepared one-command run to make; I typed no steps by hand. The other ready items (reboot-send-nc, display-late-answers) ride on the next debug/late-probe run; transport-real-phone-run is rank 15, read-mostly, not started.

Considered
: next: a builder writes procedures/slpi-boot-on-the-pixel-2.rs (gate, fastboot boot of [images.slpi] from memory, read remoteproc state + kernel log, way back to Android b) and a qrtr-lookup in the ramdisk; then the keeper runs it. Meanwhile walleye-transport-real-phone-run is the next runnable item.

About
: walleye-bootimage

---


<a id="2026-11-25-walleye-builder-slpi-qrtr-lookup"></a>
### SLPI ramdisk: qrtr-lookup, image rebuilt

Entry date
: 2026-11-25

Done
: build/initramfs-slpi/spec lists /bin/qrtr-lookup (static aarch64 from the pinned qrtr, qrtr-lookup.sha256, tests/host/qrtr-lookup.sh seen failing first); ramdisk 59d0cb60 and image slpi b9819427 rebuilt equal, gates pass; procedure not built (item stays open); no phone

Considered
: dynamic musl qrtr-lookup from the Alpine build tree (needs libc in the ramdisk); a Rust qrtr client (no musl target, a new program for a ten-line tool); the whole procedure in one run

Rejected
: the Alpine one: dynamic; a Rust rewrite: a second implementation of the pinned tool; the whole procedure now: its plumbing (settings, module, rehearsal) is a landing of its own, so it is left as the named remainder

About
: sensors

---


<a id="2026-11-25-walleye-builder-slpi-boot-procedure"></a>
### SLPI boot procedure and its rehearsal

Entry date
: 2026-11-25

Done
: slpi_boot.rs (SlpiBoot: the shared root-boot steps plus the image gate, the boot from memory, gadget-up, one telnet read judged into up/offline/crashed/absent and a qrtr service count, the answer kept), Try::SlpiBoot settings, the two device.toml tables, the two entry files; the judge tested on a captured kernel log (negative) and on the kernel's source words (positive, named in research walleye-slpi-boot-judged-words); lpoco-attended check --host and the whole crate's tests pass; no phone touched

Considered
: a go on the item (the touch procedure on z21 reads none: UFS off by the gate and RAM-only are the guard); reading the remoteproc over ssh (the image has no sshd, telnet is its shell); failing the run when the SLPI is not up (the answer is what the try is for)

Rejected
: a typed stand-in for a phone's SLPI text as a fixture: the positive case names the kernel's source format instead and says it is not captured; a slot switch like C1: nothing here needs the other slot, Android's slot stays current so a plain reboot returns to Android

About
: sensors

---


<a id="2026-11-25-1800-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-25

Done
: Phone on Android slot b, stock, nothing flashed or set; adb up. Ran walleye-slpi-boot-qrtr: rehearsal 13/13, then the real run 18/18: SLPI up from the phone's own firmware, 23 qrtr services; text kept in research/walleye-slpi-boot-qrtr/. No bring-up step claimed: remoteprocs-running needs adsp, cdsp, modem (slpi is not among them). No go was open on the item.

Considered
: next: move the SLPI judge tests onto the captured text and run slpi-sensor-service.sh; identify the sensor services (ids 349-362) by a builder; then walleye-transport-real-phone-run (rank 15) or the next debug-image run for reboot-send-nc and display-late-answers.

About
: walleye-bootimage

---


<a id="2026-11-25-slpi-judges-on-captured-text"></a>
### SLPI judges on the phone's captured text

Entry date
: 2026-11-25

Done
: Kept the SLPI boot read and dmesg as fixtures (slpi-boot-qrtr-*.cap, SOURCES rows); two Rust tests judge the read (running, 23 services, verdict equal to the run's verdict.txt) and the whole log (slpi started and up, no failure); slpi-sensor-service.sh takes HEALTH_LIB and REMOTEPROC_ROOT, checks the remoteproc named slpi, and skips services it cannot name; new tests/host/slpi-sensor-service-selftest.sh built from the capture, seen failing first.

Considered
: naming ids 349-362 as the sensor service by guess

Rejected
: Treating any instance-50 service as the sensor service: no source names them. A stand-in qrtr table typed by hand: the capture is used.

About
: sensors

---


<a id="2026-11-25-recipe-b-a5"></a>
### Recipe for b-a5

Entry date
: 2026-11-25

Done
: [images.b-a5.recipe]: control b-r5, ramdisk 55c1145e; ensure --rebuild equal, image-recipe.sh passes; wdt1-a/b and the alpine-rootfs/ufs images left

Considered
: wdt1-a/b: own kernel, not touched this run

About
: walleye-bootimage

---


<a id="2026-11-25-image-recipes-wdt1"></a>
### wdt1 recipes rebuild equal, blocked by the cmdline budget

Entry date
: 2026-11-25

Done
: Rebuilt wdt1-a and wdt1-b equal from recipes (research row, rows kept in its README); land-check refused them: 168-byte command line over 160; device.toml unchanged.

Considered
: Excusing wdt1-a in the over-budget table: refused, only a NOT-TO-BOOT image may be excused.

About
: walleye-bootimage

---


<a id="2026-11-25-wdt1-pair-shorter-dyndbg"></a>
### wdt1 pair rebuilt with the short dyndbg

Entry date
: 2026-11-25

Done
: wdt1-a/b recipe rows in device.toml (control z20 and wdt1-a, the shipped parts by sha256, cmdline with dyndbg file pm8916_wdt.c, 151 bytes), sha256s 7630009d and 4a4ae255 from image ensure, equal twice; image-recipe.sh and the cmdline budget pass. Not booted.

Considered
: dyndbg matches by basename (kbasename in lib/dynamic_debug.c), on-phone print not known yet

Rejected
: Excusing wdt1-a in the over-budget table, retiring the pair (decision 2026-11-25-wdt1-pair-shorter-dyndbg)

About
: walleye-bootimage

---


<a id="2026-11-25-wdt1-pair-at-declared-path"></a>
### wdt1 pair put at its declared path

Entry date
: 2026-11-25

Done
: Ran lpoco-bringup image ensure wdt1-a and wdt1-b (both equal to the declared sha256 7630009d / 4a4ae255); moved the old 168-byte pair into images-wdt1-sysfsless/old-168-byte-cmdline/, copied the ensured pair to the declared path, wrote SHA256SUMS-wdt1 from sha256sum, checked against device.toml. Nothing flashed, no phone touched.

Considered
: next recipes: z20, l6, ufs-match, alpine-rootfs*, b-r2, b-rp2, walleye-reboot (no recipe row yet)

About
: walleye-bootimage

---


<a id="2026-11-25-walleye-ufs-off-kernel-build-declared-in-device"></a>
### walleye-ufs-off kernel build declared in device.toml

Entry date
: 2026-11-25

Done
: Moved the declared [kernel_builds.walleye-ufs-off] row from research into device.toml; kernel-build.sh passes; ensure resolves to the store kernel whose sha256 equals the declared one.

Considered
: A cold rebuild to re-prove: not needed, the store path is the Nix build of that recipe and its bytes were hashed.

Rejected
: Declaring the shipped (-dirty) kernels' hashes: a rebuild cannot equal them.

About
: walleye-bootimage

---


<a id="2026-11-25-walleye-image-recipes-any-order"></a>
### Recipes for b-r2 and b-rp2

Entry date
: 2026-11-25

Done
: Two recipe rows in device.toml, both proven by image ensure --rebuild equal and image-recipe.sh; captured text in research/walleye-bootimage/2026-11-25-b-r2-rp2/.

Considered
: Retiring build-display-any-order-images.sh: it also makes the dtb and ramdisks, which enter from the seed, so it stays.

About
: walleye-bootimage

---


<a id="2026-11-25-walleye-image-recipes-seeds"></a>
### Image recipes: the rest are seeds

Entry date
: 2026-11-25

Done
: Looked at the images without a recipe (z20, l6, ufs-match, alpine-rootfs*, walleye-reboot); recorded why none gets one; item closed.

Considered
: A recipe for z20 from its parts with z19 as control (z19 is not in the manifest)

Rejected
: Declaring z19 or other history images only to give z20 a control: unproved bytes for no use, and the kernel stays unmatched

About
: walleye-bootimage

---


<a id="2026-11-26-walleye-device-toml-pins-its-schema"></a>
### walleye device.toml pins its schema

Entry date
: 2026-11-26

Done
: device.toml first line pins lpoco-lab-v0.53.2; check script reads the file with the pinned release and the newest (from device-template main); test 13 cases, seen failing on the old script; misspelled table refused by the real release.

Considered
: Pin to the newest tag at landing (0.53.2), as the template does.

Rejected
: Writing a new check: the template's is the same job and a fix there flows here.

About
: walleye-bootimage

---


<a id="2026-11-26-retire-build-z21"></a>
### build-z21.sh retired

Entry date
: 2026-11-26

Done
: z21 ensured equal; script removed with its README line and the selftest excuse; item stays open (78 scripts left)

Rejected
: retiring z20/l6 scripts: no recipe, so no equal rebuild shown

About
: walleye-kernel-dts

---


<a id="2026-11-26-install-steps-from-the-library-built-parked"></a>
### install steps from the library: built, parked

Entry date
: 2026-11-26

Done
: Built the install write on lpoco-attended 0.45.8 adb_write_partition and read_slot; tests green; review found the devlab transport (telnet) blocks it on Android; branch wip/walleye/install-steps-from-library pushed, item stays open with the next step.

Rejected
: Landing as is: the real install run would stop at its first library call. Flipping device.toml transport to adb: it would break the telnet procedures.

About
: walleye-bootimage

---


<a id="2026-11-26-walleye-steps-claimed"></a>
### walleye claims test-layer-boots, the last unclaimed step

Entry date
: 2026-11-26

Done
: Checked the chain: data/steps.json held 116 claims, docs' bringup-chain showed one step unknown, test-layer-boots (new in docs 2026-11-25). Claimed it open, not measured yet (lpoco-health test-layer-quiet has not run on a walleye boot). Proof walleye-steps-claimed: docs' bringup-chain-walleye.sh passes once docs feeds this base.

Considered
: Claiming test-layer-boots done from rootfs-boots: rejected, the records show no test-layer-quiet reading.

About
: walleye-bootimage

---


<a id="2026-11-26-install-steps-from-the-library-parked-on"></a>
### install steps from the library: parked on attended's manifest pin

Entry date
: 2026-11-26

Done
: Built the item on wip/walleye/install-steps-user-root (e00e821): attended 0.46.0 by rhizoid bump, [connections.android] user root, phone_on(android) in install.rs and the procedure; 471 crate tests and check-device-toml pass. bin/attended check --host fails: attended 0.46.0 pins lpoco-manifest 0.49.1 which rejects [connections]. Not landed (CI would break); item set open with its wait.

Considered
: Landing without [connections.android] (the procedure's phone_on(android) would fail its dry run); editing the attended binary's pin from here (lab-tools is the lab-tools builder's).

Rejected
: Landing the code anyway; leaving the mount_is_readonly clause for rw_write (it asserts rw, the library's step asserts ro).

About
: walleye-bootimage

---


<a id="2026-11-27-install-steps-parked-on-bringup-pin"></a>
### install steps: parked on the lpoco-bringup pin

Entry date
: 2026-11-26

Done
: Attended 0.46.1 unblocked the build; land-check then refused: bin/install-bringup.sh pins lpoco-bringup 0.51.1, which cannot read [connections]. Branch parked on wip/walleye/install-steps-0461.

Rejected
: Editing the bringup pin by hand or overriding LPOCO_BRINGUP_VERSION to land: a pin has one mover, and CI would still run 0.51.1.

About
: walleye-bootimage

---


<a id="2026-11-26-install-steps-from-the-library-landed"></a>
### install steps from the library: landed

Entry date
: 2026-11-26

Done
: Rebased the parked wip/walleye/install-steps-0461 commit on main (records conflicted, took main's, re-recorded); pin lpoco-attended 0.46.1, [connections.android] user root in device.toml; crate tests and lpoco-attended check --host pass with a 0.46.1 binary built in AGENT_BUILD (the installed 0.45.4 cannot read [connections]). Programmer review: no blocker; fixed by_name through plain_path and the dd-flags comments. Left as nits: target()'s allow-list check cannot fail (the library enforces it), read_slot step sits after staging (it only proves the connection answers; first live run proves the devlab path). walleye's own slot reads (slot_suffix, the_slot_is_read) stay. Stale rhizoid branch rhizoid/bump/lpoco-attended-0.45.2 (tip 4e7429d, no open PR) deleted after landing, at the walleye coordinator's word.

Rejected
: Installing 0.46.1 into the shared bin: other sessions use it; a private --root build did the check.

About
: walleye-bootimage

---


<a id="2026-11-26-transport-procedure-built"></a>
### transport procedure built

Entry date
: 2026-11-26

Done
: procedures/transport-on-the-pixel-2.rs and rehearse-transport-on-the-pixel-2.rs over walleye-tries::transport: adb root, library read_slot(phone_on(android)), adb serial vs [fastboot], adb reboot bootloader, fastboot slot equals adb's, fastboot reboot back; read only; transport.txt keeps each call's text. Programmer review: no blocker; fixed a self-comparing slot check and added a step test on the captured slot fixture.

Considered
: a Try with its own device.toml keys

Rejected
: own keys: the run reads only shared ones (serial, tools, back_wait), so the tables are empty

About
: walleye-bootimage

---


<a id="2026-11-26-1500-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-26

Done
: Phone on Android slot b, stock, nothing flashed or set; adb up. Ran walleye-transport-real-phone-run: rehearsal 7/7, real run 12/12, transport.txt kept in research/walleye-bootimage/2026-11-26/. No bring-up step applies; no go was open (read only).

Considered
: next: walleye-nfc-nxp-nci-node (22) host reading, or move the SLPI judge tests onto the captured text and run slpi-sensor-service.sh

About
: walleye-bootimage

---


<a id="2026-11-26-walleye-builder-step-groups-not-built"></a>
### Step groups for the procedures: read, not built

Entry date
: 2026-11-26

Done
: Read walleye-procedures-on-step-groups against lpoco-attended v0.46.1 (our pin): phone_ready/leave_known_good end in back_to_known_good, a root shell running systemctl reboot. Recorded why that does not fit walleye on the item and set its waits. No code changed.

Considered
: Converting display-at-boot first with phone_ready(b2) and keeping our own way_back; adding b2 to [kernels] test

Rejected
: Converting now: phone_ready's way back would run systemctl reboot on a busybox telnet shell with no systemd, beside our own way back that ends on Android, and I cannot prove either on the phone; no speculative code landed

About
: walleye-attend-program-display

---


<a id="2026-11-26-walleye-builder-way-back-declared"></a>
### walleye's way back declared for the library's step groups

Entry date
: 2026-11-26

Done
: Bumped lpoco-attended to 0.46.2 (Cargo.lock: manifest 0.51.0), the device.toml schema line to lpoco-lab-v0.53.4, declared [kernels] way_back and back_on = android, added procedures/way-back-on-the-pixel-2.rs over Lab::way_back with its [procedures] table and a Try::WayBack setting. bin/attended check passes for all 25 procedures, 477 crate tests, clippy and fmt clean, check-device-toml reads it with 0.53.4 (pinned and newest). land-check's lpoco-bringup pin is 0.53.4, newer than manifest 0.51.0: no stop. Not done: moving the procedures onto phone_ready and leave_known_good; not run on the phone.

Considered
: Converting one procedure in the same change; a host binary for the way back

Rejected
: Converting procedures now: leave_known_good must be LAST in each entry file and the way back is unproven on the phone until a keeper runs way-back-on-the-pixel-2 once

About
: walleye-attend-program-display

---


<a id="2026-11-26-1600-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-26

Done
: Phone on Android slot b, stock, nothing flashed; adb up. Ran walleye-way-back-procedure-run (used by run 2026-11-26-1600): way-back-on-the-pixel-2 passed on Android and from the bootloader (Android back in 31 s), slot b both times. No go was open; no bring-up step applies.

Considered
: next: walleye-nfc-nxp-nci-node (22) host reading, or walleye-declare-transport-login

About
: walleye-attend-program-display

---


<a id="2026-11-26-walleye-builder-step-groups-display-look"></a>
### Step groups part 2: the display look

Entry date
: 2026-11-26

Done
: Moved procedures/display-stripes-on-the-pixel-2.rs onto steps::phone_ready(l7) and steps::leave_known_good (last); device.toml [kernels] boot = fastboot, l7 in test (the library's boot_once then boots [images.l7] from memory and checks its sha256; the old entry default was 'devlab kernel try', which no walleye image uses). Opened the keeper run walleye-display-look-step-groups-run.

Considered
: Converting all six procedures in one change: the delay bisect (way back mid-run), UFS (a UFS-on image the library's gate must not boot), PMIC (two boots) each need their own care and a phone run to prove it; one proven procedure first.

Rejected
: Dropping the watching parent (watch.rs): the library's group way back runs on a failed step but Ctrl-C ends the process; the watcher stays as the safety, its way back is idempotent (Android already: nothing sent).

About
: walleye-attend-program-display

---


<a id="2026-11-26-0830-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-26

Done
: Run 2026-11-26-0830 of walleye-display-look-step-groups-run (used by run 2026-11-26-0830): the display procedure on the step groups booted l7 once, loaded 13 display modules, DSI-1 connected enabled, stopped at the first look 'nobody answered' (expected), the declared way back left the phone on Android. Phone on Android stock, nothing flashed, adb up.

Considered
: next: walleye-nfc-nxp-nci-node (22) host reading; walleye-declare-transport-login

About
: walleye-attend-program-display

---


<a id="2026-11-26-display-at-boot-on-step-groups"></a>
### display-at-boot procedure on the step groups

Entry date
: 2026-11-26

Done
: procedures/display-at-boot-on-the-pixel-2.rs now runs phone_ready(b2) in place of boot, wait-for-gadget, and leave_known_good last in place of way back + android check; display_boot::KERNEL names b2 (settings read it); device.toml [kernels] test += b2; CI dry run gets a stand-in b2 image file. cargo fmt, clippy -D warnings, 477 tests, bin/attended check all ok. Real run queued for the keeper.

Considered
: the same move as the display look (9cc7207)

Rejected
: keeping DisplayBoot::way_back and android_is_back: nothing calls them (no watching parent in this procedure), leave_known_good does both

About
: walleye-attend-program-display

---


<a id="2026-11-26-walleye-display-at-boot-step-groups-run-used"></a>
### Display at boot run on step groups (used by run walleye-keeper 2026-11-26)

Entry date
: 2026-11-26

Done
: Ran bin/attended run display-at-boot-on-the-pixel-2 --answer-limit 60: boot b2, 13/13 modules ok, connected, stop at the unanswered look, way back to Android. Item walleye-display-at-boot-step-groups-run done.

About
: walleye-attend-program-display

---


<a id="2026-11-26-1700-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-26

Done
: Phone on Android slot b, stock, nothing flashed; adb up. Ran walleye-display-at-boot-step-groups-run: b2 13/13 display modules ok, connected, stopped at the unanswered look as expected, way back to Android. No go was open.

Considered
: next: walleye-nfc-nxp-nci-node (22) host reading, or walleye-declare-transport-login

About
: walleye-attend-program-display

---


<a id="2026-11-26-display-delay-on-step-groups"></a>
### display delay bisect on the step groups

Entry date
: 2026-11-26

Done
: procedures/display-delay-bisect-on-the-pixel-2.rs runs phone_ready(IMAGE) then leave_known_good for each image in its loop; the result table step moves before the last leave (nothing after it); DisplayDelay::kernel names the image, boot_image, way_back, android_is_back and way_back_after_any_stop are gone with the watching parent; device.toml [kernels] test lists every image the procedure's image_prefix can name; CI dry run gets five stand-in b-d images. fmt, clippy -D warnings, 477 tests, dry run of 39 steps, check --host ok. Real run queued for the keeper.

Considered
: the same move as display-at-boot; the table written by the last row's scoring step alone

Rejected
: keeping the watching parent (watch_the_try): the group's own way back covers a failed step or a panic, two ways back would run twice; it does NOT cover a signal (Ctrl-C), which the watcher did: owed to lab-tools (attended-way-back-on-signal), a run must not be interrupted until it lands; one phone_ready per run: each image is its own boot and its own way back

About
: walleye-attend-program-display

---


<a id="2026-11-26-1800-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-26

Done
: Phone on Android slot b, stock, nothing flashed; adb up. Ran walleye-display-delay-step-groups-run (used by run walleye-keeper 2026-11-26): five images, 39/39 steps, 13/13 modules each, clean only at 25 s, no single flip point (research walleye-display-delay-step-groups-run-result). No go was open.

Considered
: next: walleye-nfc-nxp-nci-node (22) host reading; the non-monotone delay result goes to the coordinator for the display decision

About
: walleye-attend-program-display

---


<a id="2026-11-26-step-groups-pin-0-46-3"></a>
### step groups: pin moved to lpoco-attended 0.46.3

Entry date
: 2026-11-26

Done
: tools/walleye-tries pinned to lpoco-attended v0.46.3 (signals run the owed way backs); cargo test 477 ok, fmt, clippy, bin/attended check --host ok, no-bare-lpoco-attended ok.

Considered
: Display any-order, UFS, PMIC and touch moves to step groups stay open; each a larger change with its own proof.

About
: walleye-attend-program-display

---


<a id="2026-11-26-walleye-builder-touch-on-step-groups"></a>
### touch procedure on the step groups

Entry date
: 2026-11-26

Done
: procedures/touch-events-on-z21.rs runs phone_ready(z21) in place of boot and gadget wait and leave_known_good last in place of the android check; events_are_counted moved before the way back (it reads saved files only, nothing may follow leave_known_good); touch::KERNEL names z21; boot_image, android_is_back and the gadget-up call retire; the bisect's stale signal comment fixed (coordinator's CTRL-C note); CI dry run gets a stand-in z21 image. fmt, clippy -D warnings, 477 tests, dry run 16 steps, check --host ok. Real run queued for the keeper.

Considered
: UFS and PMIC next: each needs its own care (UFS-on image the library's gate must not boot; PMIC boots two images).

Rejected
: keeping the touch gadget-up host script call: phone_ready already waits for the gadget and the shell.

About
: walleye-attend-program-display

---


<a id="2026-11-26-1900-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-26

Done
: Phone on Android slot b, stock, nothing flashed; adb up. Ran walleye-touch-step-groups-run (used by run walleye-keeper 2026-11-26): z21 booted, touch controller listed, reader EVENTS-READY, stopped at the unanswered swipe ask, way back to Android. No go was open.

Considered
: next: walleye-nfc-nxp-nci-node (22) host reading; non-monotone display delay result still goes to the coordinator

About
: walleye-attend-program-display

---


<a id="2026-11-26-walleye-pmic-on-step-groups"></a>
### PMIC procedure on step groups

Entry date
: 2026-11-26

Done
: pmic-watchdog-v1-on-the-pixel-2.rs: two phone_ready(wdt1-a) groups (reboot test, bite) each ended by leave_known_good; walleye-tries pmic: own boot, A-then-B fallback, both-images checks, watch/way_back and their tests removed; settings read one image; CI gets a wdt1-a stand-in. Dry run 31 steps, bin/attended check ok, clippy clean, 469 tests ok; programmer review nits 4-7 fixed. Keeper run queued as walleye-pmic-step-groups-run; UFS is the only part left of walleye-procedures-on-step-groups.

Considered
: Open from the review, same as touch and display: (1) the removed the_way_back tests exercised the shared Lab::way_back shell legs (reboot -f, sysrq, power-hold sentence); lab.rs tests cover only the fastboot legs - move them into lab.rs; (2) pmic's long waits use thread::sleep so a Ctrl-C is acted on only when the step returns; (3) the phone is unowned between 'take the phone to fastboot' and the group's first step.

Rejected
: Keeping image B as a fallback (its S2 type is the changed one: the try's own type-7 check stops on it).

About
: walleye-attend-program-display

---


<a id="2026-11-26-2000-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-26

Done
: Phone on Android slot b, stock, nothing flashed; adb up. Ran walleye-pmic-step-groups-run (used by run walleye-keeper 2026-11-26): wdt1-a booted, watchdog probed, S2 type 7, stopped at unanswered ask 10, way back to Android. No go was open.

Considered
: next: walleye-nfc-nxp-nci-node (22) host reading; the PMIC reboot and bite tests wait for the author at the phone

About
: walleye-attend-program-display

---


<a id="2026-11-26-adb-root-from-library"></a>
### walleye leaves adb root to the library where the library comes first

Entry date
: 2026-11-26

Done
: Android::is_up added; transport and rehearse-transport use it; install-rootfs uses it and reads the slot through the library before staging; a stand-in test asserts no adb root of walleye's own; device.toml schema pin to 0.53.5; decision amends 2026-11-26-walleye-android-connection-user-root; keeper run queued as walleye-adb-root-from-library-run.

Considered
: Dropping root everywhere (breaks tries whose own adb calls come first); one shared step for both.

Rejected
: Removing is_up_as_root: flash_boot, rootfs_boot and the install rehearsals have no library Phone before their adb calls.

About
: walleye-bootimage

---


<a id="2026-11-26-2100-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-26

Done
: Phone on Android slot b, stock, nothing flashed; adb up. Ran walleye-adb-root-from-library-run (used by run walleye-keeper 2026-11-26): transport 12/12, root asked only by the library. Note: the global lpoco-attended 0.45.4 cannot read device.toml; use bin/attended.

Considered
: next: walleye-nfc-nxp-nci-node (22) host reading; the PMIC and deep-sleep items wait for the author

About
: walleye-bootimage

---


<a id="2026-11-26-2200-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-26

Done
: Phone on Android slot b, stock, nothing flashed; adb up (adb root used for read-only /proc/device-tree reads). Took walleye-nfc-nxp-nci-node (22): host reading of the Android dtb done and recorded as research walleye-nfc-android-dtb-read; item in-progress, no try yet.

Considered
: next: walleye-nfc-nxp-nci-node dts node (identify mainline QUP for c1b6000) and one test-ramdisk try with nfc-present.sh; PMIC and deep-sleep items wait for the author

About
: walleye-bootimage

---


<a id="2026-11-26-walleye-builder-procedures-on-v0-34"></a>
### walleye-procedures-on-v0-34 closed

Entry date
: 2026-11-26

Done
: Read main f5702da: pin is lpoco-attended v0.46.4, bin/attended check --host passes all procedures, no short-poll rule in AGENTS.md; marked the item done.

Considered
: Rewriting the keeper orders in the new form: the named orders are done runs.

Rejected
: Pinning back to 0.34.x: the item says 'or the newest'; 0.46.4 is newer.

About
: walleye-attend-program-display

---


<a id="2026-11-26-retire-build-scripts-batch-1"></a>
### build scripts batch 1 retired

Entry date
: 2026-11-26

Done
: Retired 52 history scripts in one change (research walleye-build-scripts-batch-1-retired); README says so; gate selftest passes.

Considered
: Retiring the kept ones by recipe (a) and the seeds (c): they follow in later batches.

Rejected
: Moving the scripts to an archive folder: git history already keeps them and a folder would still be read as live.

About
: walleye-kernel-dts

---


<a id="2026-11-26-retire-build-scripts-batch-2"></a>
### build scripts batch 2 retired

Entry date
: 2026-11-26

Done
: Removed build-fuel-gauge, taimen-walleye, property-bisect, fdt-bisect, dtb-bisect (24 build-*.sh left); build/README and kernel/fuel-gauge-rfc/README updated; list with last commits in research.

Considered
: build-display-any-order-images.sh: b-r2 and b-rp2 rebuild equal (ensure), but the script makes their seeded dtb and ramdisks.

Rejected
: Retiring the any-order script now: its parts have no recipe yet; the display series dtb scripts: their check-*.sh still run them; build-reboot-bin.sh: it builds the declared walleye-reboot.

About
: walleye-kernel-dts

---


<a id="2026-11-26-walleye-builder-init-from-roof"></a>
### build-initramfs.sh phone and selftest take the roof's init

Entry date
: 2026-11-26

Done
: build-initramfs.sh phone|selftest makes the init and files with lpoco bringup initramfs init/files --net N from device.toml [boot.gadget] (WORK_DIR/roofN); own 42->43 rewrite gone; build/initramfs/init and udhcpd.conf retired (selftest.sh, udhcpc.script stay for the debug image); the build checks the generated init sets serial walleye-first-boot; selftest passes at nets 42 and 43, phone mode builds. New sha256s for every image built so; the generated init has no RNDIS config (rndis=false) and product 'Pixel 2 walleye (mainline banner shell)'. First boot rides on the keeper's next run.

Considered
: the generated init lacks the 180 s hold, watchdog petter, raw command loop and banner (research walleye-generated-init-gaps): UFS-root and SLPI inits are not touched

Rejected
: marking the item done: its proof names a keeper boot

About
: walleye-bootimage

---


<a id="2026-11-26-2300-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-26

Done
: Phone on Android slot b, stock, nothing flashed or booted. Took walleye-init-from-roof: ramdisk with the roof's init builds (research walleye-roof-init-phone-ramdisk-builds); the real-phone proof needs a ufs-off image carrying it, none exists.

Considered
: next: build a ufs-off image with the roof ramdisk (recipe from a ufs-off control + ramdisk) alongside the NFC try; the item stays open

About
: walleye-bootimage

---


<a id="2026-11-26-walleye-builder-steps-crate-moved"></a>
### tools/walleye-tries moved to procedures/steps

Entry date
: 2026-11-26

Done
: git mv tools/walleye-tries procedures/steps; the 27 procedures' //! headers (path = "steps"), bin/attended, check.yml, device.toml and boot-chain.toml comments, tests/host (4 scripts + SOURCES.toml), procedures/README.md and tools/README.md name the new path. Read back: cargo test 470 ok (1 ignored), fmt, clippy -D warnings, bin/attended check ok on every procedure, no-bare-lpoco-attended, walleye-reboot-restart2 and image-header-equals-recipe-selftest pass. No phone touched.

Considered
: renaming the crate itself (walleye-tries to steps): not needed for the item's proof, only churn in every header and use line

Rejected
: rewriting old paths in data/ and the generated docs: they are history of what was true then

About
: walleye-first-fastboot-boot

---


<a id="2026-11-26-wdt-pon-bites-reslice"></a>
### walleye-wdt-pon-bites-procedure read against main: re-slice, not built

Entry date
: 2026-11-26

Done
: Read the parked item (first ready row) against origin/main: branch origin/walleye-wdt-pon-bites-procedure (4b83994) is 538 commits behind main and its home, tools/walleye-tries/src/pmic.rs (pmic/bites.rs), no longer exists - procedures are now procedures/*.rs on lpoco-attended step groups. Nothing built, nothing landed but this record.

Considered
: Slices, in order: (1) a research row: how the PON registers (PON_REASON1, PON_ON_REASON, POFF_REASON1, WARM_RESET_REASON1) are read after a bite on this phone (charger screen has no adb; Android's dmesg is already a second boot); (2) the kernel patch (S2 type from qcom property) as a topic/ branch of the kernel clone with the three review blockers fixed - the .patch file on the old branch must not come back, per the kernel-branches rule; (3) the two images wdt2-hard / wdt2-warm rebuilt from an int/ tag, sha256 in device.toml; (4) the procedure procedures/pmic-wdt-pon-reasons-on-the-pixel-2.rs as four step groups on the current lpoco-attended, modelled on pmic-watchdog-v1-on-the-pixel-2.rs, with the old branch's blocker list as its checklist. Next ready rows: walleye-nfc-dts-node-image (rank 7, kernel branch wip/walleye/nfc, one image for two proofs).

Rejected
: Porting the old branch whole in this run: a port onto a 538-commit-newer layout plus two kernel builds and a review is more than one landed piece, and the register-reading question (slice 1) decides the procedure's shape.

About
: walleye-pmic-wdt-v1-image

---


<a id="2026-11-26-walleye-builder-the-nfc-node-and-its-test-image"></a>
### walleye-builder: the NFC node and its test image

Entry date
: 2026-11-26

Done
: Added nfc@28 to dt/msm8998-google-walleye.dts, build/walleye-nfc.config, [images.nfc] (sha256 3ccc7200..., rebuilt equal by ensure from the seed); built the kernel four times (label clash with the overlay stubs, then NFC =m under RFKILL =m); gate, overlay merge and dtbs_check read.

Considered
: A wip/walleye/nfc kernel branch (the item's proof): nothing in the kernel changes, the node is the lab's dts and the drivers are config.

Rejected
: Raising NFC by editing build/walleye.config: it would change the hash of every kernel built from it; a fragment of its own does not.

About
: nfc

---


<a id="2026-11-26-2330-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-26

Done
: Phone on Android slot b, stock, nothing booted or flashed. Took walleye-nfc-nxp-nci-node; stopped before any boot: no procedure boots [images.nfc] (slpi-boot-on-the-pixel-2 is slpi-specific: it reads remoteprocs and qrtr), and the nfc image's roof ramdisk is built at NET=42 (build-initramfs.sh default; the phone then answers on 172.16.42.1, surya's address) while device.toml [connection] shell_address and gadget-up.sh use 172.16.43.1, so the lab could not reach its shell.

Considered
: next: a nfc-boot procedure (boot_image, gadget serial walleye-first-boot, nfc-present.sh plus the dmesg lines on nxp-nci/i2c, reboot -f, the way back, short: the roof init has no 180 s hold or petter) and the ramdisk at NET=43 so [images.nfc] is reachable at the manifest's address (new ramdisk and image sha256, recipe change), or the procedure reads 42.1; coordinator picks

Rejected
: booting [images.nfc] by hand through lpoco lab fastboot boot: no way to read it back at the manifest address, no recorded way back for an image without a petter

About
: walleye-bootimage

---


<a id="2026-11-26-walleye-nfc-boot-procedure"></a>
### NFC boot procedure and the image at net 43

Entry date
: 2026-11-26

Done
: Rebuilt the nfc ramdisk at net 43 (method proven on the recorded net-42 ramdisk first), declared image dab25d7f, wrote procedures/nfc-boot-on-the-pixel-2.rs with steps/src/nfc_boot.rs, device.toml table, settings. Unit tests 479 pass, dry run 10 steps, image UFS-off gate passes. Queued nothing new: walleye-nfc-nxp-nci-node already needs phone and is unblocked.

Considered
: Running nfc-present.sh on the phone by sending its text with the health lib's say/check in place of the sourced lib (the image has no suite).

Rejected
: Reading 172.16.42.1 in the procedure (decision 2026-11-26-walleye-ramdisk-on-net-43). A separate rehearse- entry: no step of it reads the phone beyond the shared trips, the dry run covers the listing. Note: lpoco attended check --host fails on the repo's device.toml at [connections.android] (installed lpoco-attended older than its manifest), also on main; not mine.

About
: nfc

---


<a id="2026-11-26-1525-walleye-keeper-nfc-boot-run-1"></a>
### walleye-keeper: nfc boot run 1 (used by run 1)

Entry date
: 2026-11-26

Done
: Item walleye-nfc-nxp-nci-node (used by run 1, walleye-nfc-boot-run-1): nfc image booted once from RAM, nfc-present pass, nxp-nci read error -121, clock count 0; phone back on Android slot b stock

Considered
: next: explain -121 (VEN/FIRM levels, BBCLK3 enable via clocks in the node) before a tag poll; no go was open on the item (witness NULL), ready was the go

About
: nfc

---


<a id="2026-11-26-1530-how-the-phone-stands-b"></a>
### How the phone stands

Entry date
: 2026-11-26

Done
: Phone on Android slot b, stock, nothing flashed; nfc boot run 1 passed its ten steps and way back returned to Android; healthy

Considered
: next: nfc read error -121 and the BBCLK3 clock (second short boot after a node change, coordinator picks); walleye-init-from-roof gadget serial seen in this boot

About
: nfc

---


<a id="2026-11-26-walleye-builder-nfc-oneplus5-form"></a>
### walleye-builder: the NFC node in the OnePlus 5 form and the open read

Entry date
: 2026-11-26

Done
: Reshaped nfc@28 (enable gpio116, no firmware gpio, pull-ups 12/116/92), built the dtb on the ufs-off tag's tree (known-case check: the old dts gives the old dtb), made [images.nfc] bb881ba1 from the slpi control with the new dtb, rebuilt equal by ensure from a dtb-only seed, gate passes; the old image kept in ~/Projects/walleye-build/images-nfc/prev-dab25d7f. nfc_boot.rs: the open read (pins before and after, nfctool, i2cdetect on the node's bus, ln_bb_clk3) and its judge with tests; the procedure gained the step; dry run passes.

Considered
: Opening nfc0 with busybox only: no applet speaks the NFC netlink family. A kernel-side open (nfc rfkill or sysfs): none exists.

Rejected
: Using the freshly built Image.gz: it is not byte-equal to the stored kernel (build path in it), so the recipe keeps the stored kernel and swaps only the dtb. A ramdisk change in this item: it would need a new tool and a musl target, so it is its own item.

About
: nfc

---


<a id="2026-11-26-walleye-builder-nfc-opener"></a>
### walleye-builder: the nfc0 opener in the NFC ramdisk

Entry date
: 2026-11-26

Done
: Built tools/walleye-nfc-up, packed it in the NFC ramdisk (EXTRA_BIN of build-initramfs.sh), declared ramdisk 973bcb87, image 65cef2f5 and the tool's sha 04edd61f; the procedure's open step runs it instead of nfctool; the new image is in ~/Projects/walleye-build/images-nfc (the old one kept as prev-bb881ba1.img).

Considered
: neard's nfctool built static (needs libnl and a cross build of C); a Rust musl target (not installed, and walleye-reboot shows the cross glibc static build does the same job).

Rejected
: A libnfc dependency: a hundred lines of netlink are enough, and the answer printed is the kernel's own.

About
: nfc

---


<a id="2026-11-26-1630-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-26

Done
: Ran procedures/nfc-boot-on-the-pixel-2.rs once (nfc-boot-20261126-161808, image 65cef2f5, net 43): nfc-present pass, DEV_UP acked, VEN gpio116 low to high, no nxp-nci dmesg line, 0x28 not probed. Phone back on Android slot b, stock/z21 way back passed, nothing flashed. Items opener and boot-run-2 done; nxp-nci-node still in progress.

Considered
: next: item walleye-nfc-read-0x28-after-open (procedure reads 0x28 plainly after the open); the 'chip answered' verdict text overclaims and should say not known yet without an ACK read

About
: nfc

---


<a id="2026-11-26-walleye-builder-nfc-poll"></a>
### walleye-builder: walleye-nfc-up --poll and the NFC image rebuilt

Entry date
: 2026-11-26

Done
: Item walleye-nfc-poll-in-tool: --poll SECONDS in tools/walleye-nfc-up (one held socket, events group, START_POLL, TARGETS_FOUND or timeout, STOP_POLL); the procedure runs it with --poll 10 and its judge reads the poll's words and the NCI-init verdict; binary ab2cf4c1, ramdisk f4b6c1d7, image 019b0dce rebuilt equal twice, UFS-off gate passes; the build tree's images-nfc and SHA256SUMS-nfc hold them (the previous binary and image kept as prev-*). The run item walleye-nfc-poll-run-no-tag is unblocked for the keeper.

Considered
: GET_TARGET for the target's data (left out); DEV_DOWN after the poll (see decision 2026-11-26-walleye-nfc-poll-stops-but-does-not-power-down).

Rejected
: A second socket for START_POLL: the kernel stops the poll when the socket that started it closes.

About
: nfc

---


<a id="2026-11-26-1830-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-26

Done
: Run 3 (walleye-keeper): walleye-nfc-poll-run-no-tag done, unattended: NFC image booted once from RAM, DEV_UP acked, poll no target, way back passed. Phone on Android slot b, stock, nothing flashed. Build symlink build/images used in the worktree.

Considered
: next: walleye-nfc-nxp-nci-node needs the author's go for the tag poll (tag on the back); else top ready is walleye-deep-sleep-baseline (needs a meter, author's hands)

About
: nfc

---


<a id="2026-11-26-walleye-tas2557-v3-built"></a>
### TAS2557: Boiano's v3 built on v7.3 with a walleye overlay

Entry date
: 2026-11-26

Done
: Took v3 (binding + driver) from lore onto v7.3 as topic/walleye-tas2557-v3 (FROMLIST, pushed); dt_binding_check clean in the pinned alpine container; driver builds W=1 clean; wrote dt/msm8998-google-walleye-tas2557.dtso and merged it onto the walleye dtb built on int/walleye/ufs-on/v7.3/1, read the node back. Queued walleye-tas2557-try-image and walleye-tas2557-builds-test.

Considered
: Which bus and pins: the stock muskie dtsi's ti_tas2557_4d (i2c_7 = blsp2_i2c1, reset pm8998 gpio 6, irq gpios 7 and 8). Naming the topic after the item id: the carried item row is docs' (upstreams coordinator), so the branch name walleye-tas2557-v3 follows the other carried topics (walleye-fuel-gauge-rfc).

Rejected
: Putting the node in dt/msm8998-google-walleye.dts: it would change the dtb of every image rebuilt from it (rebuild-identical rule), so an overlay like the ufs-match one. Guessing the four supplies and the INT gpio: the stock node names no supply, so they stay unknown. A new tests/host shell script for the proof: shell is being retired, the proof is a Rust item.

About
: walleye-audio-haptics

---


<a id="2026-11-26-walleye-builder-the-tas2557-builds-proof-as-a"></a>
### walleye-builder: the TAS2557 builds proof as a Rust program

Entry date
: 2026-11-26

Done
: Built tools/walleye-tas2557-builds: judges of the four checks (series, binding, W=1 build, overlay merge) tested on the 2026-11-26 captures and on each spoiled one; steps that make those texts on the lab; CI job. Lab run printed pass for 4b5ddbd8f821. The lab run found two faults the tests had not (argenv keys must be snake_case; 'strerror' matched 'error'), both now tested.

Considered
: Judging the binding check by its exit: the kernel's Makefile ends CHKDT, LINT and STYLE with '|| true', so make_exit=0 says nothing.

Rejected
: Searching only for the words warning and error in the binding text: schema complaints carry neither. Copying the older shell *-builds.sh: shell is being retired.

About
: walleye-audio-haptics

---


<a id="2026-11-26-pon-control-procedure-built"></a>
### PON control read: the procedure and the pon-read image built

Entry date
: 2026-11-26

Done
: Built procedures/pon-control-read-on-the-pixel-2.rs (13 steps, dry run passes, the author is asked twice: once to be there, once for the hold), steps/src/pon_control.rs with 6 tests (parse of the reader's own output, power-off, bootloader wait, block read), /bin/pon-block with its host selftest, the image pon-read (rebuilds equal from its recipe, UFS-off gate passes), settings Try::PonControl and its device.toml table, the CI stand-in image. No phone touched. The control run (walleye-wdt-pon-control-read) is now unblocked for the keeper.

Considered
: Whether regmap debugfs shows the PON on this phone is not known yet; the run is the proof and the procedure stops with the lines saved if pon-block prints none.

About
: walleye-pmic-wdt-v1-image

---


<a id="2026-11-26-pon-block-reads-type-built"></a>
### pon-block proves its regmap by the PON subtype

Entry date
: 2026-11-26

Done
: Tests first, seen failing (5 selftest cases; steps crate compile). pon-block: type and subtype read, block printed only for subtype 04|05, else refused line. steps crate: Line has type_reg and subtype, is_a_reading needs the subtype, a refusal alone is an error naming it (503 tests pass). pon-read rebuilt: known case first (wdt1-a ramdisk a491e1a2 and image 7630009d reproduced), then ramdisk b252dda6, image 3f4fe056, ensure --rebuild equal, UFS-off gate passes. Fixture and device.toml updated.

Considered
: Judging the TYPE register 0x804: no driver names its value (research walleye-pon-subtype-values).

Rejected
: A typed 09 for the type: no source.

About
: walleye-pmic-wdt-v1-image

---


<a id="2026-11-26-walleye-builder-ufs-opp-premise"></a>
### walleye-ufs-opp-table-image: the premise fails in the source

Entry date
: 2026-11-26

Done
: Read ufs-qcom.c's gear-from-OPP map against msm8998.dtsi's clocks; recorded research walleye-ufs-opp-g3-needs-201mhz and the item's note; built nothing

Considered
: building the dts table anyway as the item says; writing the ufs-qcom 150 MHz to G3 mapping myself

Rejected
: the table alone: it would be measured at G2 and look like a patch candidate it is not; the driver mapping: a change of the item's meaning and of a driver whose gear rule for this SoC was not read, the coordinator's call

About
: walleye-ufs-match-android-z

---


<a id="2026-11-26-walleye-builder-way-back-shell-legs-tests"></a>
### walleye-builder: the way back's shell legs have tests again

Entry date
: 2026-11-26

Done
: Ported four tests of Lab::way_back's shell legs (reboot -f, sysrq trigger, power-hold sentence, shell answers and phone stays away) from the removed pmic the_way_back module into procedures/steps/src/lab.rs on phone::fake; no clock decides. cargo test 507 pass, fmt and clippy clean.

Considered
: First ready row walleye-z21-hold-init is conditional on a too-short touch window; z21 touch later passed, so its note says so and the next concrete row was built.

Rejected
: Copying the old module whole: its Pmic wrapper is gone; the tests now run on Lab itself.

About
: walleye-attend-program-display

---


<a id="2026-11-26-retire-build-scripts-batch-3"></a>
### build scripts batch 3 retired

Entry date
: 2026-11-26

Done
: Removed 14 display dtb and check scripts (18 build-*.sh left); README, series comments, research list updated.

Considered
: build-reboot-bin.sh: image ensure has no recipe form for a binary; display-late: feeds any-order.

Rejected
: Retiring the binary builders before lab-tools has a recipe for a built binary.

About
: walleye-kernel-dts

---


<a id="2026-11-27-retire-build-scripts-batch-4"></a>
### Build scripts retired, batch 4

Entry date
: 2026-11-26

Done
: Removed build-z11, -z12, -z13 (UFS-on test images superseded by the matched image) and build-banner (done); the UFS-gate self-test no longer skips them and passes; walleye-try-z11 marked done as superseded; README and research list (retired-scripts-batch-4.txt) say so.

Considered
: build-display-image, build-upstream-dts-image, build-pmic-wdt-v1: still named by items, rows or open work, judged next.

Rejected
: Retiring init-banner with its script: it is data other docs name, it stays.

About
: walleye-kernel-dts

---


<a id="2026-11-27-walleye-builder-part-builds"></a>
### walleye builder: part_builds for reboot and nfc-up measured

Entry date
: 2026-11-27

Done
: Bumped lpoco-bringup 0.53.6 -> 0.53.7 with rhizoid bump; built both tools with [part_builds] in a scratch manifest at 0184dc18; recorded that the bytes differ from the declared ones and why.

Considered
: Declaring nix's hashes and moving the consumers (settings.rs, two host tests, the nfc ramdisk): rests on a re-proof by the keeper of a changed way-back tool and image.

Rejected
: Swapping in nix's bytes unasked: the item says a mismatch is read before any fix, and the images are phone-proven.

About
: walleye-retire-build-scripts

---


<a id="2026-11-27-walleye-builder-retire-build-display-image-batch"></a>
### walleye builder: retire build-display-image (batch 5)

Entry date
: 2026-11-27

Done
: Judged the four open scripts: build-display-image.sh retired (no row, procedure, test or item names it; the lever it set is repeated in the any-order script); ufs-off-image-selftest and a comment updated; selftest passes.

Considered
: Retiring build-upstream-dts-image.sh too.

Rejected
: build-upstream-dts-image.sh stays: walleye-upstream-board-dts-next needs one boot of the exact dtb and this is its maker.

About
: walleye-retire-build-scripts

---


<a id="2026-11-27-walleye-builder-s2-type-topic"></a>
### walleye builder: the S2 reset type patch as topic/pmic-wdt-s2-type

Entry date
: 2026-11-27

Done
: Made topic/pmic-wdt-s2-type on v7.3 (tip cbdaf1c7791e, pushed, read back with git ls-remote): the series' reset-type patch b2a08d5d5add (cherry-pick of f5bb57d27574, applies clean) and 'watchdog: pm8916_wdt: Take the S2 reset type from qcom,s2-type'. Blocker 3 of the old branch fixed in the patch: the property is read only when present (device_property_present), a present property that does not read, or an unknown type, fails the probe, and the chosen type is logged with dev_dbg. Built with clang LLVM=1 W=1 on arm64 defconfig plus PM8916_WATCHDOG: no warnings. checkpatch --strict on the patch: no finding on the code or message but the author's missing Signed-off-by and the Co-Authored-By trailer (the same two on the prerequisite commit). Programmer review: no failing case; its low finding (-EINVAL as absent) taken, the rest (fail before IRQ setup, count of cells, which type was read back in the -EIO message) left. Blockers 1 and 2 and the smaller fixes of the old branch's note are the procedure's, not the patch's: they stay with walleye-wdt-pon-bites-procedure. NOT KNOWN YET: that it boots; no image built, no phone touched.

Considered
: Where the blockers sit: only blocker 3 is in the patch.

Rejected
: The old .patch file; the whole old branch; the binding in this patch (see decision 2026-11-27-s2-type-topic-stacks-on-the-reset-type-patch)

About
: walleye-pmic-wdt-v1-image

---


<a id="2026-11-27-walleye-builder-wdt2-assemble-refused"></a>
### walleye builder: wdt2 images stop at the assemble's tag check

Entry date
: 2026-11-27

Done
: Read walleye-wdt2-images-from-tag against main; added the list ufs-off-wdt2 (topic/pmic-wdt-wake-in-suspend, then topic/pmic-wdt-s2-type) and ran lpoco bringup kernel assemble. It refused before rhizoid ran: bringup/src/kernel.rs judge() wants every carried commit's subject to read TAG(item): (UPSTREAM, BACKPORT, FROMGIT, FROMLIST or OURS) with item a row of tad q carried, and none of the lane's topics does: the six commits of pmic-wdt-wake-in-suspend have no tag, so the shipped list ufs-off is refused the same way (so is topic/ufs-match-android, whose subjects are plain); topic/pmic-wdt-s2-type has no upstream-item row (tad q carried), so it names no item. Nothing assembled, no tag pushed, no branch rewritten, no phone touched; the list edit is not landed.

Considered
: Retagging the subjects and force-pushing the topics, and recording an upstream-item row for pmic-wdt-s2-type in docs: both change places the upstreams and orchestration sessions own (docs records; a held RFC series whose subjects send-back drafts from).

Rejected
: Rewriting topic/pmic-wdt-wake-in-suspend and pushing it myself, or bypassing the record check with rhizoid assemble directly: the check is the conveyor's rule (decision 2026-11-23-structure-kernel-topics-and-integration) and the subject form of a series sent upstream is not mine to change.

About
: walleye-pmic-wdt-v1-image

---


<a id="2026-11-27-walleye-topics-retagged"></a>
### Walleye's list topics retagged

Entry date
: 2026-11-27

Done
: Rewrote commit subjects only (git filter-branch --msg-filter, line 1 prefixed OURS(item): ) on the four list topics and two archives; tip trees equal before and after, range-diff differs in subjects only; pushed with force-with-lease, old tips kept as pre-retag/2026-11-27/* tags; assemble accepted ufs-off, ufs-on, ufs-off-e123d3bff, ufs-on-3644090c7 (tags /2 made, tree-compared, ended and deleted); docs row pmic-wdt-s2-type landed as docs #945.

Considered
: bin/check-fork-tags.sh named in docs AGENTS.md exists in no repository; lab-tools' own judge (lpoco bringup kernel assemble) was the check run instead.

Rejected
: Retagging every walleye topic: the six outside the lists belong to their series' own work and need no list.

About
: walleye-pmic-wdt-v1-image

---


<a id="2026-11-27-walleye-builder-wdt2-images-from-tag"></a>
### walleye builder: the wdt2-hard and wdt2-warm images from the tag

Entry date
: 2026-11-27

Done
: Restacked topic/pmic-wdt-s2-type on the wake topic (assemble had stopped on a pm8916_wdt.c conflict; old tip kept as tag pre-restack/2026-11-27/pmic-wdt-s2-type, new tip 26389ced read back with ls-remote). Added the list ufs-off-wdt2, assembled and published int/walleye/ufs-off-wdt2/v7.3/1 (read back: ea5b65b1). Declared [kernel_builds.walleye-wdt2] (sha 8d00ca7e, built twice equal) and the images wdt2-hard (6694fef2) and wdt2-warm (a9167b4d) with recipes: dtbs from the lab's dts in a worktree of the tag, ramdisk init-wdt2 taken from the parked branch together with its selftest update (packing control: init-wdt1 packs to wdt1-a's a491e1a2). --rebuild equal for both, UFS-off gate passes, AVB footer in place. The kernel worktree of the tag and scratch units are ended; no phone touched. Not in this change: the bites procedure and its plumbing on the parked branch (items walleye-wdt-bite-pon-reasons-read, walleye-wdt-pon-bites-procedure), the image rows in [kernels] test.

Considered
: Using the wdt1-a dtb for hard (it was built from the next-based tree, not this tag's).

Rejected
: Taking the whole parked branch (its procedure and bites.rs are the procedure item's); editing the topic's conflict by hand in the assemble worktree.

About
: walleye-pmic-wdt-v1-image

---


<a id="2026-11-27-walleye-builder-modem-dtb"></a>
### walleye builder: the modem variant dtb and its check

Entry date
: 2026-11-27

Done
: Took walleye-modem-mss-image (the first ready row, walleye-upstream-panel-series, is made in docs and needs a phone boot). Split off its dtb: dt/msm8998-google-walleye-modem.dts, tests/host/dtb-modem-mss.sh (seen failing on the board dtb, passing on the modem dtb) and its selftest of 10 known bad cases. Left on the image item: kernel list with the fuel gauge topic, config, static rmtfs/tqftpserv, ramdisk, gate, AVB, review.

Considered
: The ufs-off-wdt2 tag for the dtb: its tree lacks pmi8998_fg, which our board dts enables, so the dtb did not build there; ufs-on/v7.3/1 did.

Rejected
: Building the whole image in this run: the userspace tools and the kernel list are each a step to prove on their own.

About
: walleye-modem-mss-proof

---


<a id="2026-11-27-walleye-builder-the-modem-image-s-kernel-list"></a>
### walleye builder: the modem image's kernel list and config

Entry date
: 2026-11-27

Done
: Took walleye-modem-mss-image (first ready row). Added list ufs-off-modem (wake topic + fuel gauge rfc, UFS off), assembled it to int/walleye/ufs-off-modem/v7.3/1 (merged clean; the modem dtb builds in that tree and dtb-modem-mss.sh passes on it), and build/walleye-modem.config with QCOM_Q6V5_MSS=y and QCOM_RMTFS_MEM=y; tests/host/kernel-modem-mss.sh (with a 7-case selftest and the v7.3 Kconfig text as fixture) reads defconfig + fragments back =y on linux-v7.3. Left on the item: static rmtfs and tqftpserv, the ramdisk, kernel build, gate, AVB, rebuild, review.

Considered
: RPMSG_QCOM_SMD and AOSS_QMP are =y in defconfig, so the fragment sets only the two symbols that default =m.

Rejected
: QRTR_TUN in the fragment: rmtfs and tqftpserv use qrtr sockets, not the tun device. Building the whole image in this run: the userspace tools are a step to prove on their own.

About
: walleye-modem-mss-proof

---


<a id="2026-11-27-walleye-builder-rmtfs-static-nix-fails"></a>
### walleye builder: static rmtfs by nix fails

Entry date
: 2026-11-27

Done
: Tried pkgsCross aarch64 pkgsStatic rmtfs, tqftpserv, qrtr with the pinned nixpkgs; rmtfs needs static systemd and fails to link after a 50 minute toolchain build; recorded the way on: patch sharedmem.c to read sysfs, build with the lab's cross gcc

Rejected
: nix pkgsStatic with allowBroken: fails on systemd; the nixpkgs rmtfs-1.3 named in the item is not in the pin (1.1.1)

About
: walleye-modem-mss-proof

---


<a id="2026-11-27-walleye-builder-modem-static-tools"></a>
### walleye builder: static rmtfs, qrtr, tqftpserv by nix

Entry date
: 2026-11-27

Done
: Built rmtfs, qrtr-ns and tqftpserv static aarch64 by nix (build/modem-tools.nix): libudev-zero for rmtfs, qrtr without systemd and as a static library, tqftpserv without systemd and with /lib/firmware. Six builds; each failure read from its log. The image (step 4) is next.

Considered
: A patch to rmtfs sharedmem.c; cross-gcc by hand

Rejected
: The source patch and hand script: libudev-zero was enough, the nix way stays declared

About
: walleye-modem-mss-proof

---


<a id="2026-11-27-walleye-builder-modem-image"></a>
### walleye builder: the modem image built

Entry date
: 2026-11-27

Done
: Took walleye-modem-mss-image. Built the tag's kernel (hand build, then the sandbox, equal to its declared hash), the modem dtb, the ramdisk (static tools, storage copies, modem-up, firmware-recv) and the 32 MiB image; found the firmware cannot ride in it and made it a tar pushed over USB; host tests for the firmware layout and the ramdisk with selftests; programmer review fixed (setsid, pid checks, nc -N, exact file list, cleanup traps). Published the tag. Queued the procedure and the try.

Considered
: Starting the modem at boot; a recipe with the ramdisk as seeded part

Rejected
: An image over 32 MiB; the ramdisk in the Nix store (it holds modemst1/2).

About
: walleye-modem-mss-proof

---


<a id="2026-11-27-walleye-builder-modem-boot-procedure"></a>
### walleye builder: the modem boot procedure

Entry date
: 2026-11-27

Done
: modem_boot.rs, the real procedure and its rehearsal, settings keys firmware and firmware_sha256 in the procedure table, slpi_boot's log judgement taken by name. Judged words sourced from the kernel tree (research walleye-modem-boot-procedure-sources). Queued the rehearsal run for the keeper and put it before the first try.

Considered
: nc from the host as the item says; a [images.modem] firmware key

Rejected
: nc: not installed on the host, and a Rust copy is testable against a loopback listener. The manifest key: lpoco-attended's manifest model refuses unknown image fields (TOML parse error at [images]), so the tar sits in the procedure's table.

About
: walleye-modem-mss-proof

---


<a id="2026-11-27-1100-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-27

Done
: Took walleye-modem-boot-rehearsal-run (no go needed): the rehearsal passed 14 of 14; nothing booted or written; phone on Android slot b, stock, fastboot trip and back in 31 s, card and boot chain and slot flags equal to before. Item done. Not claimed as a bring-up step: a rehearsal proves no step.

Considered
: next: walleye-try-modem-mss is now unblocked (rank 21): the first modem boot, read-only, image modem, firmware pushed; check whether it needs a go (tad q ready). Then walleye-modem-mss-proof. Earlier open: nfc image NET=43 vs 42 mismatch awaits coordinator.

---


<a id="2026-11-27-1130-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-27

Done
: Took walleye-try-modem-mss: the first modem boot passed 21 of 21 (image modem from memory, nothing flashed); remoteproc modem running, 'now up' at 22.5 s, mainline rmtfs_mem 0x88f00000 served the modem's storage opens, qrtr lists 38 services (research walleye-modem-mss-first-boot). Phone back on Android slot b, stock, 31 s; card, boot chain and flags as before. Item done; no go was open, none to close. No bring-up step claimed: ikb step names only docs' steps, tad has no bringup-chain query here.

Considered
: next: walleye-modem-mss-proof (parent item, open) wants its proof test - calls, pd-mapper, SIM are not known yet; the coordinator picks the next piece. Then walleye-deep-sleep-baseline (needs meter and hands), walleye-display-late-probe-poll-stripes-rc. Earlier open: nfc image NET=43 vs 42 mismatch awaits coordinator.

About
: walleye-modem-mss-proof

---


<a id="2026-11-27-walleye-builder-the-modem-up-suite-check"></a>
### walleye builder: the modem-up suite check

Entry date
: 2026-11-27

Done
: tests/health/base/modem-up.sh: remoteproc 4080000.remoteproc running and node-0 qrtr services 2 and 21 listed (NAS, WDS, voice printed, not required); tests/host/modem-up-selftest.sh passes on the first modem boot's read (fixture modem-read-20261127-104225.cap) and fails on a copy without the remoteproc line, without services, without 2, without 21; the modem boot keeps its output as modem-up-check.txt (evidence, never ends the run). Programmer review: 6 findings fixed.

Considered
: Wiring the selftest into check.yml: CI has no lab-tools lib.sh.

Rejected
: Counting node-1 (apps side) services as the modem's: only node 0 rows count.

About
: walleye-modem-mss-proof

---


<a id="2026-11-27-1300-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-27

Done
: Closed walleye-modem-mss-proof on the record of the first modem boot (modem-up check, selftest passes on the kept read); no phone change this run. Phone on Android slot b, stock; fastboot reachable per last stand.

Considered
: next: walleye-deep-sleep-baseline needs meter and hands, walleye-display-late-probe-poll-stripes-rc waits for an idle slot, walleye-fingerprint-spi-hwid is host-first; calls/pd-mapper/SIM unknown, coordinator picks

About
: walleye-modem-mss-proof

---


<a id="2026-11-27-1500-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-27

Done
: Took walleye-modem-boot-run-2: modem boot procedure ran once, 21 of 21 passed; modem-up check passes on a fresh run (research walleye-modem-mss-second-boot). Nothing flashed; phone on Android slot b, stock, fastboot reachable; card, boot chain and slot flags equal before and after.

Considered
: next: walleye-deep-sleep-baseline needs meter and hands, walleye-display-late-probe-poll-stripes-rc waits for an idle slot, walleye-fingerprint-spi-hwid is host-first; the slpi firmware is not in the push (3 slpi_v2.mdt load failures); calls/pd-mapper/SIM unknown, coordinator picks

About
: walleye-modem-mss-proof

---


<a id="2026-11-27-walleye-builder-qmicli-in-the-modem-image"></a>
### walleye builder: static qmicli in the modem image

Entry date
: 2026-11-27

Done
: build/modem-tools.nix gives a static aarch64 musl qmicli (libqmi 1.38 with QRTR; the empty doc output dropped), sha256 a8dd865f, nix --rebuild equal; tools.sha256, build-modem-ramdisk.sh and tests/host/modem-ramdisk.sh (seen failing first, then pass; selftest has qmicli changed and missing) take it; ramdisk 3bd122c3 and image b769917e rebuilt twice equal, AVB and UFS-off gate pass, firmware tar unchanged (95ca6961); the modem boot procedure has a step that runs qmicli -d qrtr://0 --dms-get-ids and keeps the answer only in lab-material (qmi-ids.txt); 525 steps tests and the dry run (22 steps) pass. Not run on the phone: the first real run is the capture for the ids judge.

Considered
: qmicli's words are libqmi's own source (qmicli-dms.c), not captured text: the judge says only answered, error or none, never a value.

About
: modem-calls

---


<a id="2026-11-27-1700-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-27

Done
: Took walleye-modem-qmi-ids-read: modem boot procedure ran once for real (22 of 22 steps), nothing flashed; modem up, qrtr lists 38 services; qmicli -d qrtr://0 --dms-get-ids said 'URI is not a local file path: (NULL)', no IMEI. Phone on Android slot b, stock, fastboot reachable, card/boot chain/flags equal before and after.

Considered
: next: builder reads libqmi 1.38 source and the nix build's QRTR support, fixes, then a second run; deep-sleep-baseline needs meter+hands; fingerprint-spi-hwid is host-first

About
: modem-calls

---


<a id="2026-11-27-walleye-builder-qmicli-qrtr"></a>
### walleye builder: qmicli with libqmi's QRTR transport

Entry date
: 2026-11-27

Done
: nixpkgs' libqmi expression sets -Dqrtr from withIntrospection (and adds libqrtr-glib only then), so the introspection-off qmicli a8dd865f had no QRTR and read -d qrtr://0 as a file path. build/modem-tools.nix sets qrtr=true and adds libqrtr-glib 1.4.0 static (introspection, gtk-doc off): qmicli acd5b8b5, nix --rebuild equal. build/check-qmicli-qrtr.sh (libqrtr-glib type names QrtrNode, QrtrBus in the binary) failed on a8dd865f (0) and passes on the new one (5); its selftest has a good, a bad and a missing case; build-modem-ramdisk.sh now stops without it. tools.sha256 updated; ramdisk 066694b3 and image a43788755 rebuilt twice equal (kernel 3651b543 and dtb cb6ec054 cut from the previous image and matching their recorded sums), AVB and UFS-off gate pass, firmware tar unchanged 95ca6961; images-modem replaced. Not run on the phone: the re-run is walleye-modem-qmi-ids-read, already on the keeper's queue and now unblocked.

Considered
: The check reads type-name strings, a proxy for the compiled transport: the real proof is the phone's run.

Rejected
: Checking qmicli --help for a transport word: not looked at; the type names are what the linked library leaves in the binary, seen 0 before and 5 after.

About
: modem-calls

---


<a id="2026-11-27-1830-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-27

Done
: Took walleye-modem-qmi-ids-read: modem boot run 3 passed 22 of 22, qmicli over qrtr read the IMEI (kept in lab-material only); item done. Phone on Android slot b, stock, fastboot reachable, card/boot chain/flags equal before and after.

Considered
: next: walleye-modem-mm-sees-modem (ModemManager over qrtr); deep-sleep-baseline needs meter+hands; fingerprint-spi-hwid is host-first

---


<a id="2026-11-27-walleye-builder-the-modemmanager-rootfs-by-nix"></a>
### walleye builder: the ModemManager rootfs by nix

Entry date
: 2026-11-27

Done
: build/modem-mm-rootfs.nix builds one tar: the nix store closure of ModemManager (polkit off, systemd off, -Dqrtr=true by hand with libqrtr-glib, as nixpkgs ties qrtr to introspection), libqmi with QRTR, dbus, eudev, busybox, plus env/ symlink farm and empty mount points; sorted names, mtime 0, owner 0. Test written first and seen skipping with no tar; then tests/host/modem-rootfs.sh passes and its selftest (6 bad cases) 7/7; rebuild with nix --rebuild equal; sha256 recorded.

Considered
: Alpine release by apk (the fallback; not needed, nix gave a working closure)

Rejected
: Not run on the phone: the unpack and chroot is walleye-modem-mm-chroot-in-modem-up; the tar is 185 MiB and its closure carries dev/man outputs libqmi's -dev, which a later trim may drop

About
: modem-calls

---


<a id="2026-11-27-walleye-builder-nix-pin-nixpkgs"></a>
### walleye builder: nixpkgs pinned for the modem builds

Entry date
: 2026-11-27

Done
: build/nixpkgs-pin.nix (rev 619c39f6eac5 by fetchTarball and narHash) now feeds modem-tools.nix and modem-mm-rootfs.nix. Rebuilt from it: rootfs tar sha256 70d239a9... equal to build/modem-mm-rootfs.sha256; rmtfs, qrtr-ns, qrtr-lookup, tqftpserv, qmicli equal build/initramfs-modem/tools.sha256. No hash moved, so no image row changes. Build commands lose the flakes flags.

Considered
: A flake input; getFlake on a github rev.

Rejected
: Neither: see decision 2026-11-27-modem-nix-builds-pin-one-nixpkgs.

About
: modem-calls

---


<a id="2026-11-27-walleye-builder-mm-chroot-scripts"></a>
### walleye builder: the ModemManager chroot scripts

Entry date
: 2026-11-27

Done
: Wrote rootfs-recv and mm-up for the modem ramdisk, added them to the ramdisk build spec and its test's expected list, and tests/host/modem-boot-selftest.sh: a fake phone runs both scripts for real with stand-in tools; the test fails when mm-up is broken (checked). Counted the image's headroom.

Considered
: Pushing the rootfs through the existing firmware-recv with a port argument; the Rust second push in the same change; rebuilding the image here.

Rejected
: A port argument on firmware-recv: the firmware's script stays as the proven one. The Rust push and the image rebuild: each is its own item (walleye-modem-mm-push-in-procedure, walleye-modem-image-with-mm-scripts), so the procedure never asks for scripts the image lacks.

About
: modem-calls

---


<a id="2026-11-27-walleye-builder-modem-image-with-mm-scripts"></a>
### walleye builder: the modem image with rootfs-recv and mm-up

Entry date
: 2026-11-27

Done
: Rebuilt the ramdisk (nix outputs of build/modem-tools.nix equal to tools.sha256; two packs equal) c0f407f8, 8247680 bytes, and the 32 MiB image e6e846bd (kernel 3651b543 and dtb cb6ec054 cut from the previous image and equal to their recorded sums; header, size, AVB footer, UFS-off gate and the dtb tests all ok; swap twice equal). tests/host/modem-ramdisk.sh passes (it now lists bin/rootfs-recv and bin/mm-up), modem-ramdisk-selftest.sh passes all its cases; the firmware tar is unchanged (95ca6961). images-modem replaced; device.toml [images.modem] carries the new sha256. Not run on the phone.

Considered
: Rebuilding the kernel: the tag's Image.gz is already the recorded 3651b543.

About
: modem-calls

---


<a id="2026-11-27-walleye-builder-mm-push-in-procedure"></a>
### walleye builder: the modem boot pushes the ModemManager rootfs

Entry date
: 2026-11-27

Done
: modem-boot procedure: second push (rootfs tar to 9001), rootfs-recv, mm-up after modem-up; guards count the push; sha256 checked on the host; programmer review fixes: clippy doc line, mm-up wait = guard, entry order pinned, IMEI masked in kept reads.

Considered
: Guarding the firmware step with the whole chain: sums to 203 s of 180, so each step counts its own tail.

Rejected
: Running mm-up before the rootfs read: it needs qrtr-ns from modem-up. Counting the rootfs inside the firmware step's guard: it would refuse every run.

About
: modem-calls

---


<a id="2026-11-27-walleye-builder-mm-try-prepared"></a>
### walleye builder: the ModemManager try is prepared

Entry date
: 2026-11-27

Done
: The rootfs tar placed in ~/Projects/walleye-build/images-modem by nix build of build/modem-mm-rootfs.nix (sha256 70d239a9 = build/modem-mm-rootfs.sha256, 194375680 bytes; tests/host/modem-rootfs.sh passes). modem_boot.rs: both guards count the same usual costs - the firmware step's (firmware_to_end_usual_s: push from size at a stated 2.4 MB/s, 17 s to the read from run 20261127-124252, then rootfs_tail_s) and the rootfs step's (rootfs_tail_s: push from size, mm-up 11 s, read 2 s); a test chains them. Waits named CONNECT_WAIT_S 20 and RECEIVER_SAYS_S 60; receiver logs FIRMWARE_LOG and ROOTFS_LOG once, the command built by recv_command; PUSH_S removed. 536 tests, clippy and fmt clean; the modem-boot dry run passes 25 steps. The 2.4 MB/s is an assumption: the rootfs push time is not measured yet.

Considered
: Guarding the firmware step with the bounds (PUSH_S+UP_S+tail): 205-209 s of 180, so the try could never start.

Rejected
: Bounds in the firmware guard and usual costs elsewhere: the programmer review showed the rootfs guard (bounds, 151 s) would refuse after the firmware guard (137 s) accepted; one set in both now. The tests were written with the change, not seen failing first.

About
: modem-calls

---


<a id="2026-11-27-1930-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-27

Done
: Took walleye-modem-mm-first-try: ran the prepared modem boot (run modem-boot-20261127-144810); checks 1-16 passed, mm-up stopped: dbus has no socket in 10 s; the logs were lost because the procedure stops before its read. Way back ran: phone on Android slot b (adb), nothing flashed; the after-card/boot chain/flags checks did not run (stopped before). Nothing patched.

Considered
: next: builder item walleye-modem-mm-up-reads-logs-on-stop (read logs on a stop), then retry mm-first-try; the test tests/health/modem-mm-starts.sh still to write

About
: modem-calls

---


<a id="2026-11-27-walleye-builder-mm-up-keeps-the-logs-of-a-stop"></a>
### walleye builder: mm-up keeps the logs of a stop

Entry date
: 2026-11-27

Done
: mm-up prints the log of each daemon it started after its stop words (logs under MM_LOGS, default /tmp); the modem boot procedure keeps the read through keep_the_read when mm-up stops, if the time left covers READ_S, with mm-up's output redacted for ids first. Selftest gained two cases (seen failing); a Rust test pins the masking. Programmer review: fixed the unredacted IMEI path, the time guard, the stale comment and the hard-coded /tmp words. Modem ramdisk and image rebuilt from the same nix tools, kernel 3651b543 and dtb cb6ec054: ramdisk fccb1f41, image ce993726, firmware tar unchanged 95ca6961; swap twice equal, AVB, gate, dtb tests ok. device.toml [images.modem] updated. Not run on the phone.

Considered
: Only the Rust side keeping the read: the shell selftest could not prove it.

Rejected
: Testing the keep-after-stop branch with a fake shell: Shell is a live telnet type, no seam; the pure parts (masking, words) are tested and the real run is the retry.

About
: modem-calls

---


<a id="2026-11-27-1520-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-27

Done
: Retried mm-first-try (run modem-boot-20261127-151057): checks 1-16 passed, mm-up stopped at dbus: /etc/dbus-1/system.conf missing (logs now read). Way back ran: Android slot b over adb, boot_completed 1, nothing flashed, nothing patched; the after-card/chain/flags checks did not run (stopped before).

Considered
: next: builder item walleye-modem-mm-rootfs-dbus-config (rank 1, build), then retry mm-first-try; the test tests/health/modem-mm-starts.sh still to write

About
: modem-calls

---


<a id="2026-11-27-walleye-builder-mm-rootfs-dbus-config"></a>
### walleye builder: the ModemManager rootfs carries what dbus reads

Entry date
: 2026-11-27

Done
: Looked at the failure (run 2 dbus.log: Failed to open /etc/dbus-1/system.conf) and at the tar: nix's dbus-daemon compiles /etc/dbus-1/system.conf as its default and the package's share/dbus-1/system.conf includes that same path as a legacy file, so a symlink to the share file would include itself. mm-up now starts dbus-daemon with --config-file=/env/share/dbus-1/system.conf (the env share merges ModemManager's system.d policy), makes /etc/machine-id with dbus-uuidgen; the tar carries /etc/passwd and /etc/group (root, messagebus 100) so mm-up no longer writes them, and an empty /etc/dbus-1/system.d for the absolute includedir. tests/host/modem-rootfs.sh gained eight checks (seen failing on the old tar), its selftest six cases. Tar rebuilt equal (nix --rebuild), sha 5484b570; modem ramdisk and image rebuilt from the same tools and kernel 3651b543 (Image.gz cut from the old image, sha equal to device.toml): ramdisk 23274ac2, image 8afd8bc7, firmware tar unchanged; swap twice equal, AVB, gate, dtb tests ok. Not run on the phone.

Considered
: A symlink /etc/dbus-1/system.conf to the share file (self-include); the config copied into the tar (a second source of the bus policy).

Rejected
: Starting udevd and polkit now: the research says the first try settles them, and the item's proof does not ask.

About
: modem-calls

---


<a id="2026-11-27-2030-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-27

Done
: Took walleye-modem-mm-first-try (run 3, modem-boot-20261127-162502): checks 1-16 pass, mm-up stops: dbus-daemon refuses --system with --config-file (logs read). Phone back on Android slot b (adb); nothing flashed; after-card, boot chain and flags checks did not run (stopped before). Nothing patched.

Considered
: next: builder item walleye-modem-mm-up-no-system-flag (drop --system, rebuild ramdisk and image), then retry mm-first-try

About
: modem-calls

---


<a id="2026-11-27-walleye-builder-mm-up-no-system-flag"></a>
### walleye builder: mm-up without --system, and a stop still measures

Entry date
: 2026-11-27

Done
: mm-up drops --system (config file alone names the bus); the fake chroot of tests/host/modem-boot-selftest.sh refuses --system with --config-file (source: run 3's dbus.log), seen failing then passing. The after-reads were skipped because ModemBoot::way_back was SlpiBoot's rehearsal way back: RootfsBoot::way_back_measured added, then_measured tested for order and for a phone that did not return. Ramdisk daa0faaa, image f54b8b85 from the old image's own kernel (3651b543) and dtb with the nix tools, equal twice; firmware tar unchanged. Not run on the phone.

Considered
: RootfsBoot::way_back whole (ssh wait on a telnet image).

Rejected
: Editing the image's sha by hand without a rebuild.

About
: modem-calls

---


<a id="2026-11-27-2200-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-27

Done
: Run 4 (modem-boot-20261127-165116) of walleye-modem-mm-first-try: 25/25 pass, dbus and ModemManager run in the chroot, qrtr node 0 seen by MM. Phone back on Android slot b; nothing flashed; card, boot chain, flags as before.

Considered
: next: walleye-modem-mm-sees-modem (add mmcli -L to mm-up/procedure, tests/health/modem-mm-starts.sh); tqftpserv mcfg.tmp loop and wlanmdsp/ota_firewall rejects to read

About
: modem-calls

---


<a id="2026-11-27-walleye-builder-mm-list-in-boot"></a>
### mmcli -L in the modem boot, judged by modem-mm-starts.sh

Entry date
: 2026-11-27

Done
: Check tests/health/base/modem-mm-starts.sh + selftest (seen failing first); step modemmanager_lists_the_modem between mm-up and the read: mmcli -L (6 tries) and -m on the path -L printed (index 0 if none) in the /mm chroot, kept as mmcli.txt ids masked, verdict mmcli-check.txt. Programmer review fixed: clippy const assert, MMCLI_S 35 with slack, mm-up guard counts MMCLI_S, -m takes the listed path, health_text names its check. Steps tests 542, clippy -D warnings, selftest and dry run pass; no build/ change. Left (low): retries count tries not time; MMCLI_COMMAND repeats the constants; procedure description not mentioning mmcli; selftests not in CI.

Considered
: a ramdisk script (image would change)

Rejected
: a ramdisk script: image would change for no gain

About
: modem-calls

---


<a id="2026-11-27-2330-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-27

Done
: Took walleye-modem-mm-sees-modem: ran the prepared modem boot (run modem-boot-20261127-172447), 26 of 26 pass. mmcli -L runs: 'No modems were found' - MM's qcom-soc plugin fails 'Failed to find a net port in the QMI modem' (research walleye-modem-mm-first-try-run-5-no-net-port). Item stays open, now blocked by new item walleye-modem-net-port (research). Phone on Android slot b (adb), stock, nothing flashed; card, boot chain, flags equal before and after. Nothing patched.

Considered
: next: walleye-modem-net-port (what gives MSM8998 a net port for MM; ipa/rmnet), then re-run; next phone item by rank: walleye-deep-sleep-baseline (needs a meter and the author's hands), display-late-probe, fingerprint-spi-hwid

About
: modem-calls

---


<a id="2026-11-27-walleye-builder-ipa-node"></a>
### walleye-builder: the ipa node in the modem dts

Entry date
: 2026-11-27

Done
: Fixture of the sources, failing check then node, config, selftests (16 and 7 cases), dtbs_check in the container, merged-config read-back on the tag's tree.

Considered
: Wahoo's downstream reg layout (ipa-base 0x1e00000) against the fork's mainline layout: took the fork's, the wahoo gsi range equal.

Rejected
: Putting the node in msm8998.dtsi: the tag's mainline file stays as it is.

About
: modem-calls

---


<a id="2026-11-27-walleye-builder-ipa-image"></a>
### walleye-builder: the IPA kernel, firmware tar and modem image

Entry date
: 2026-11-27

Done
: Test first: tests/host/modem-firmware.sh takes NAME (ipa_fws) and its selftest saw the ipa cases fail. build-modem-ramdisk.sh adds ipa_fws.mdt/.b00-.b04 from ~/lab-material/walleye/vendor-firmware-2026-11-24 (each checked against its sha256sums, then by the mdt). Cited the v7.3 lines that make interconnects optional. Updated the config hash in [kernel_builds.walleye-ufs-off-modem], built the kernel in the Nix sandbox (fixed-output sha 0347728b), built the modem dtb on the tag's tree, rebuilt ramdisk (daa0faaa equal), tar (46582cc4) and image (8c632662); every check of build-modem-image.sh ok.

Considered
: Keeping the old kernel sha (ensure said 'in the store' for the old build: the sha is the store key, so a changed config needs a new one).

Rejected
: A second tar for ipa_fws: firmware-recv unpacks one tar into the one folder the dts firmware-name reads.

About
: modem-calls

---


<a id="2026-11-27-2100-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-27

Done
: Took walleye-modem-net-port-ipa-try: ran the modem boot (run modem-boot-20261127-184720), 26 of 26 pass. ipa initialized but its probe failed -2 at 3.8 s (ipa_fws.mdt not yet pushed); mmcli -L still none. Phone on Android slot b, stock, nothing flashed; card, chain, flags equal. Nothing patched.

Considered
: next: walleye-modem-net-port-ipa-rebind-after-push (builder: modem-up rebinds ipa after unpack), then re-run; then walleye-deep-sleep-baseline (meter, author's hands)

About
: modem-calls

---


<a id="2026-11-27-walleye-builder-tqftpserv-wlanmdsp"></a>
### walleye builder: wlanmdsp.mbn into the modem firmware tar; tqftpserv's clean-log check

Entry date
: 2026-11-27

Done
: Read tqftpserv's translate.c and the pinned build's strings against the run-4 log (research walleye-modem-tqftpserv-serves). Test first: tests/host/modem-firmware-served.sh failed on the old tar (wlanmdsp.mbn missing), passes on the new one built by build/build-modem-ramdisk.sh (tar 9073e47e, ramdisk unchanged daa0faaa; selftests ok). device.toml's firmware_sha256 moved in both rows; the tar is in images-modem (old one kept as modem-firmware.tar.46582cc4). New tests/host/modem-tqftpserv-clean.sh judges the next boot's tqftpserv log (no refused /readonly or ota_firewall read, no /readwrite file written 3+ times), selftested on the captured log.

Considered
: Upgrading tqftpserv to a build that knows /readonly/vendor/firmware/: not needed, the image path serves the same file. Creating /readwrite/ota_firewall in /tmp/tqftpserv in modem-up: the modem only reads it in the capture, who provides it is not known yet.

Rejected
: Typing the mcfg.tmp fix: the loop's cause is not known yet, so no change was made for it.

About
: modem-calls

---


<a id="2026-11-27-modem-up-binds-the-ipa-after-the-firmware-push"></a>
### modem-up binds the IPA after the firmware push

Entry date
: 2026-11-27

Done
: modem-up needs ipa_fws.mdt, unbinds (if bound) and binds 1e40000.ipa after the firmware check and before the daemons, says bound or NOT bound, prints ipa/gsi dmesg; tests/host/modem-up-ipa-order.sh (+selftest, in CI, anchored patterns, mutations for commented-out and dead block); ramdisk 21553a94, image 5bf54e38 rebuilt from the recorded Image.gz (0347728b) and dtb, all build checks ok; programmer review fixed (anchoring, CI, bound line, ipa_fws guard); handed to the keeper

Considered
: ipa as a module with modprobe (OnePlus 5's way): not needed, sysfs bind re-probes; bind-only-if-unbound (review): kept unbind-first since the boot probe's state is not known yet

Rejected
: binding in firmware-recv: the set is checked in modem-up first; a rehearsal run: it reads the phone, a builder never touches one

About
: modem-calls

---


<a id="2026-11-27-2359-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-27

Done
: Took walleye-modem-net-port-ipa-rebind-after-push: modem boot run modem-boot-20261127-202446 (nothing flashed): ipa binds after the firmware, rmnet_ipa0 exists, but MM says 'port rmnet_ipa0 not candidate' and lists no modem; modem crashed once at 40 s (DOG_HB) and came back; the procedure stopped at check 22 (Android not back in 240 s; it came up later). Phone on Android slot b (adb root), stock; boot chain re-read equal (32 partitions). Nothing patched.

Considered
: next: walleye-modem-mm-net-port-candidate (read MM's candidate rule; chroot udev tags), then re-run; also the slow way back (>240 s) and the DOG_HB crash

---


<a id="2026-11-27-walleye-builder-mm-udev-candidate"></a>
### walleye-builder: mm-up starts udevd for ModemManager's candidate tags

Entry date
: 2026-11-27

Done
: Read MM 1.24.2's 80-mm-candidate and 77-mm-qcom-soc rules: a net port is a candidate only from udev; the chroot ran no udevd. Test first: tests/host/modem-boot-selftest.sh now expects dbus < udevd < udevadm trigger < settle < ModemManager and the /etc/udev/rules.d link (seen failing), and the stop prints udevd's log. Changed build/initramfs-modem/mm-up. Rebuilt the ramdisk 8ba9f394 (tools equal to tools.sha256, two packs equal, firmware tar unchanged 9073e47e) and the 32 MiB image 8081c7f2 (kernel cut from the previous image equal to 0347728b; every check of build-modem-image.sh ok); images-modem replaced (previous kept as boot-modem.img.5bf54e38); device.toml [images.modem] carries it. Queued for the keeper: one modem boot. Not run on the phone.

Considered
: Whether eudev 3.3.0 reads /etc/udev/rules.d in a bare chroot: it does by its default rule directories; the try shows it (udevd.log is kept with the run).

Rejected
: A hand-made udev database and a ModemManager patch (decision 2026-11-27-walleye-mm-up-starts-udevd-for-the-candidate-tags).

About
: modem-calls

---


<a id="2026-11-27-2119-how-the-phone-stands-run8"></a>
### How the phone stands (modem run 8)

Entry date
: 2026-11-27

Done
: Took walleye-modem-mm-net-port-candidate: modem boot run modem-boot-20261127-210717 (image e008a671, nothing flashed): udevd runs and tags qrtr0, but the chroot's udevadm trigger says 'Running in chroot, ignoring request' so rmnet_ipa0 stays not candidate; no modem listed; modem crashed once at 40 s (DOG_HB) as in run 7; stopped at check 22 (Android not back in 240 s, came back after). Phone on Android slot b (adb), stock; card tables and slot flags equal to before. Nothing patched. Item blocked on the new build item walleye-modem-mm-udev-replay-by-uevent.

Considered
: next: walleye-modem-mm-udev-replay-by-uevent (builder), then one modem boot; also the slow way back (>240 s, twice) and the DOG_HB crash

About
: modem-calls

---


<a id="2026-11-27-walleye-builder-mm-udev-replay"></a>
### walleye-builder: mm-up replays the devices by uevent writes

Entry date
: 2026-11-27

Done
: Test first: tests/host/modem-boot-selftest.sh got a fake phone whose chroot udevadm refuses (the run-8 words) and a fake /sys (MM_SYS); it expects add in each net, tty, usbmisc, wwan and rpmsg uevent file after udevd starts, none in block, no udevadm call, 'replayed N devices' said, ModemManager only after ID_MM_CANDIDATE=1 is in /run/udev/data, and a said timeout that goes on - seen failing, then passing; cargo test modem_boot passes (34). Changed build/initramfs-modem/mm-up (replay_devices, has_candidate, wait_for_candidate; MM_SYS; MM_UDEV_WAIT is now the candidate wait). Programmer review fixed: the wait also needs udev's queue empty (lo is a candidate too), a dead udevd ends the wait, a replay of nothing is said, the write's own error stays out of the output, usbmisc and wwan in the test. Rebuilt ramdisk 39f92f04 (tools equal to tools.sha256, two packs equal, firmware tar unchanged 9073e47e) and the 32 MiB image 492253d9 (kernel and dtb cut from the previous image, Image.gz sha 0347728b; every check of build-modem-image.sh ok); images-modem replaced (previous kept as boot-modem.img.e008a671); device.toml [images.modem] carries it. Queued for the keeper: one modem boot. Not run on the phone.

Considered
: Which classes: those ModemManager's ports are made of (net, tty, usbmisc, wwan, rpmsg); block and the rest are left alone. Repeating the replay if no candidate shows (events before udevd's netlink socket is bound): left for the try to show.

Rejected
: udevadm settle as the wait: it refuses in the chroot, so the wait reads the database and the queue file it is meant to wait for.

About
: modem-calls

---


<a id="2026-11-27-2250-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-27

Done
: Took walleye-modem-mm-udev-replay-by-uevent: modem boot run modem-boot-20261127-213707 (nothing flashed): rmnet_ipa0 is now allowlisted by plugin tag, modem0 created over qrtr0, but mmcli -L still 'No modems were found' (asked while init ran; MM warns /dev/qrtr0 missing, no primary port). Item done. Way back again took >240 s (check 22) and fastboot reboot brought Android in 30 s; card, chain, slots equal. Phone on Android slot b, stock, nothing patched.

Considered
: next: walleye-modem-mm-lists-modem-after-init (read MM's primary-port rule, keep the log to the window's end); also the slow way back and the DOG_HB crash at 40 s

---


<a id="2026-11-27-walleye-modem-image-ends-by-sysrq-b-built"></a>
### Modem image ends its window with sysrq b: built

Entry date
: 2026-11-27

Done
: Added build/initramfs-modem/window-end and build/modem-init.sh (slpi's init with its window end replaced, one script for the build and the check); modem-ramdisk.sh compares /init byte for byte to the derivation; the selftest fails on slpi's own end, a moved end and another changed line. Review (programmer) findings fixed: a moved line passed the old diff check; duplicated strings; awk -v escapes. Rebuilt tools by nix, ramdisk ee017394 (twice equal, same after the fix), image 9e3e3ab2 (kernel blob byte-equal to old; AVB, UFS gate, dtb tests ok); old image kept as boot-modem.img.492253d9; device.toml sha updated; README note; keeper run queued.

Considered
: A modem init file of its own (a 150-line copy that drifts); a flag in slpi's init (changes slpi's recorded ramdisk).

Rejected
: Both, for the reasons given.

About
: modem-calls

---


<a id="2026-11-27-2345-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-27

Done
: Took walleye-modem-image-sysrq-b-run: modem boot run modem-boot-20261127-223527 (nothing flashed), 26/26 pass, ipa bound, gadget gone at 180 s, Android back in 30 s; card, boot chain and flags equal. Item done. Phone on Android slot b, stock. Nothing patched.

Considered
: next: walleye-modem-mm-lists-modem-after-init (read MM's log and qcom-soc primary-port rule, ask mmcli -L after init settles), then walleye-modem-ipa-unbind-measure

About
: modem-calls

---


<a id="2026-11-27-mmcli-ask-waits-for-the-modem-s-init"></a>
### mmcli ask waits for the modem's init

Entry date
: 2026-11-27

Done
: modem_boot.rs: the mmcli ask loops on the phone's uptime up to 45 s, records each try with uptime and the DOG_HB dmesg lines; MMCLI_S 63; host test against a fake chroot, 544 pass.

Considered
: A try-count loop (first version): worst case 44 s only when every ask hangs

Rejected
: Try count: with mmcli answering at once it ended after 11 s, before the 39-43 s crash (programmer review); replaced by the uptime-bounded loop.

About
: modem-calls

---


<a id="2026-11-28-ipa-review-1306-1308"></a>
### Programmer review of PRs 1306 and 1308

Entry date
: 2026-11-27

Done
: ideal-agent programmer reviewed both diffs against main and ran the checks: no blocking finding, nothing unsafe for the phone, dts values match the v7.3 tree and fixtures; six gaps in what the checks prove, queued as walleye-ipa-checks-selftest-runs and walleye-ipa-check-values-from-fixtures.

Considered
: fixing the gaps in this change

Rejected
: fixing inline: the review item's proof allows queue, and they are build changes with their own proofs

About
: modem-calls

---


<a id="2026-11-28-walleye-how-it-stands"></a>
### walleye: how it stands (parked for osfact)

Entry date
: 2026-11-28

Done
: Parked 2026-11-28 on the author's word (relayed by the Top): osfact first; walleye starts nothing until lab-tools has no ready item or the Top says so. Proven on the phone, nothing flashed: NFC chip answers NCI init and a no-tag poll ends clean (#1218, #1221); modem: remoteproc_mss up (#1265, #1270), QMI DMS ids read over qrtr (#1277), ModemManager 1.24.2 runs in a pushed nix rootfs chroot (#1300) and takes rmnet_ipa0 with IPA bound (#1315, #1321); the IPA run now ends by sysrq b and Android returns in 30 s (#1327). Step claim remoteprocs-running partial. Images: modem (int/walleye/ufs-off-modem/v7.3/1, boot-modem.img 9e3e3ab2, firmware tar 9073e47e, rootfs 5484b570), nfc 019b0dce, pon-read 3f4fe056, wdt2-hard/warm (int/walleye/ufs-off-wdt2/v7.3/1); nix builds pinned to nixpkgs 619c39f6eac5.

Considered
: next on resume: walleye-modem-guards-count-the-ask (decision 2026-11-28-walleye-modem-push-the-rootfs-compressed), then walleye-modem-mm-lists-modem-after-init (phone); research walleye-modem-dog-hb-crash (DOG_HB at ~40 s in every MM run, not IPA). Parked for the author's hands: NFC tag poll, PON control read. No SIM: calls/SMS/data not known yet (decision 2026-11-27-walleye-modem-stock-android-reference-no-sim-goal). Waiting on lab-tools: walleye-osfact-image-installs.

About
: walleye-bootimage

---


<a id="2026-11-28-0140-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-28

Done
: Took walleye-wdt-pon-control-read (go open to 02:25). Dry run of procedures/pon-control-read-on-the-pixel-2.rs passed (13 steps). Real run stopped at ask 4: nobody answered in 300 s, so the phone was not touched (no power-off, nothing flashed). Phone on Android slot b, adb device, stock. The go was not used by a run, so it is left open until 02:25.

Considered
: next: re-run the same one command (procedures/pon-control-read-on-the-pixel-2.rs) when the author is at the phone and says ok; ask 4 waits only 300 s

About
: walleye-wdt-pon-control-read

---


<a id="2026-11-28-0205-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-28

Done
: PON control read, two more tries with the author said to be at the phone. Try 1: ask 4 answered ok (relayed by the Top Coordinator), the phone was powered off by adb, ask 7 (hold volume-down+power) got no ok in 300 s and the phone never reached fastboot, so it stayed off until the author pressed power; Android came back by itself (adb device). Try 2 (answer limit 600 s): no answer to ask 4, run stopped, phone untouched. Phone on Android slot b, stock. The read itself has not happened; the go (to 02:25) is not used by a completed run.

Considered
: next: the author must answer each ask within the limit; start the run only once he has said he is at the phone, and send the hold line the moment ask 7 is due (the phone is off from then, so its wait should be generous: --answer-limit 600)

About
: walleye-wdt-pon-control-read

---


<a id="2026-11-28-device-toml-declares-arch-serial-env-and-the"></a>
### device.toml declares arch, serial_env and the install tables

Entry date
: 2026-11-28

Done
: Added [device] arch/serial_env and the [install] tables to device.toml from lab-tools 0.54.3's google-walleye fixture, checked against walleye's modem boot and install procedures; moved the schema pin to 0.54.3.

Considered
: Copying the fixture's [install.root] receiver and command as they are: they are lab-tools' proposal for an osfact Alpine image, the modem boot's own receiver is rootfs-recv.

Rejected
: Inventing values the phone has not shown: the root's command and check stay the fixture's until walleye-osfact-image-installs runs them.

About
: walleye-bootimage

---


<a id="2026-11-28-walleye-keeper-no-runnable-item"></a>
### How the phone stands: no runnable item

Entry date
: 2026-11-28

Done
: Phone on Android slot b, stock, adb device; nothing changed, no run made. The top ready item walleye-osfact-image-installs cannot run: osfact has no binary (not released, not on PATH), lab-tools osfact-walleye-two-distros and osfact-device-declaration are open, and device.toml's [install] tables still say PROPOSED; its own note says it waits on the build. Next ready modem items (mm-net-port-candidate, net-port-ipa-try) are overtaken by runs 9 and 10 (modem0 created, ipa bound, mmcli -L lists none), the true next being walleye-modem-mm-lists-modem-after-init, blocked by walleye-modem-guards-count-the-ask.

Considered
: next: lab-tools lands osfact-device-declaration and osfact-walleye-two-distros, then walleye-osfact-image-installs runs; tad ready lists it before its build because the wait is only in its note, not a blocker edge - add the blocker

About
: walleye-bootimage

---


<a id="2026-11-28-walleye-bin-install-osfact-sh-installs-the"></a>
### walleye: bin/install-osfact.sh installs the pinned osfact

Entry date
: 2026-11-28

Done
: Wrote tests/ci/install-osfact.sh first (failed: no script), then bin/install-osfact.sh as install-bringup.sh does lpoco-bringup, plus a CI job. Ran it against the real osfact-v0.1.0 release (sha256 37c05a50...d6d8, 'osfact 0.1.0').

Considered
: OSFACT_BASE override so the test serves a stand-in release over file://.

Rejected
: cargo install at a commit (orchestration 2026-11-28); keeping the download before the --version check (the check runs on the temporary file, so a wrong program is never kept).

About
: walleye-bootimage

---


<a id="2026-11-28-0630-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-28

Done
: walleye-keeper run on walleye-osfact-image-installs: packed the Alpine image with osfact 0.1.1 (equal twice, UFS-off gate pass) and tried install now four times; boot from RAM works, the push step stops (research walleye-osfact-install-run-1-push-stops); the way back worked each time; Android slot b, stock, bootchain hashes equal to before. Item left open.

Considered
: next: osfact install must start its background receiver with stdin from /dev/null (or read status without the tty) - a lab-tools item; then rerun install with the same parts (kept under the keeper's build dir, rebuilt by the pack command in the research)

About
: walleye-bootimage

---


<a id="2026-11-28-0800-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-28

Done
: walleye-keeper run 2 of walleye-osfact-image-installs on osfact 0.1.2: pack equal (boot.img f1e54660, UFS-off gate pass), boot from RAM and the push PASS, step 3 enter stops on its 10 s check 'test -e /mm/sbin/init'; the way back worked. Android slot b, stock, nothing flashed; adb sees the serial as device.

Considered
: next: lab-tools: what osfact's enter step does on the device and why the check fails in 10 s (unpack time vs no unpack step), keep the shell output; then rerun with the same parts

---


<a id="2026-11-28-0930-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-28

Done
: walleye-keeper run 3 of walleye-osfact-image-installs on osfact 0.2.0: pack equal (boot.img f1e54660, UFS-off gate pass), boot from RAM, push and unpack PASS (unpack 2.6 s), enter stops: the packed root has no /sbin/init (research walleye-osfact-install-run-3-rootfs-has-no-sbin-init); way back worked. Android slot b, stock, nothing flashed; adb sees the serial as device.

Considered
: next: lab-tools: osfact's root build makes the busybox applet links (/sbin/init) and tests the packed root for it; then rerun with the same parts (parts copy in a build dir: kernel, ramdisk, qcom/msm8998-google-walleye.dtb from images-modem/boot-modem.img)

About
: walleye-bootimage

---


<a id="2026-11-28-1000-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-28

Done
: walleye-keeper run 4 of walleye-osfact-image-installs on osfact 0.3.0: install passes (boot from RAM, push, unpack, /sbin/init), way back worked; touch present on the image; modem and NFC not on it. Android slot b, stock, nothing flashed; adb sees the serial as device.

Considered
: next: the packed root and parts carry what modem and NFC checks need (ipa firmware, ModemManager, dbus, udev; the nfc kernel/dtb) and mount proc/sys/dev in the chroot; then rerun

About
: walleye-bootimage

---


<a id="2026-11-28-mmcli-ask-test-fake-clock"></a>
### The mmcli ask test runs on a fake clock

Entry date
: 2026-11-28

Done
: mmcli_command_on takes the uptime file; the test moves a fake uptime with a fake sleep, fake timeout and chroot. 200 runs under stress-ng: 0 failures; a stop cut to t+2 fails it.

Considered
: A wider wall-time bound (4..=7 s).

Rejected
: A wider bound: still depends on CPU load, only moves the flake.

About
: modem-calls

---


<a id="2026-11-28-walleye-osfact-display-image-built-queued-for"></a>
### walleye: osfact display image built, queued for the keeper

Entry date
: 2026-11-28

Done
: Built the ramdisk part for the osfact display image (build/initramfs-osfact-display, tests/host/osfact-display-ramdisk.sh), declared [install.root] binds and moved device.toml's lpoco-lab schema to v0.54.12; osfact 0.4.0 packed boot.img a0e69654 twice equal. The item is queued for the phone keeper; nothing was booted.

Considered
: A per-image command line: osfact has none, so the first run shows whether iommu.passthrough=1 is needed.

About
: walleye-display-s6e3fa5

---


<a id="2026-11-28-walleye-osfact-nfc-image-built-queued-for"></a>
### walleye: osfact NFC image built, queued for the keeper

Entry date
: 2026-11-28

Done
: Built the ramdisk part for the osfact NFC image (build/initramfs-osfact-nfc, tests/host/osfact-nfc-ramdisk.sh), packed with the NFC image's own kernel and dtb: boot.img 1ef4ccd2 twice equal, UFS-off gate pass. The item is queued for the phone keeper; nothing was booted.

Considered
: Adding a line to the init that opens nfc0 at boot: the open stays the host's over the shell, as the NFC boot procedure does it.

About
: nfc

---


<a id="2026-11-28-walleye-display-reset-smmu-on-image"></a>
### B-r5-smmu built: b-r5 without iommu.passthrough

Entry date
: 2026-11-28

Done
: [images.b-r5-smmu] recipe in device.toml (control b-r5, board's own cmdline), built twice equal; tests/host/image-without-iommu-passthrough.sh and its selftest, sourced and in check.yml

Considered
: series file with lpoco-bringup image bisect (needs no sha in device.toml, but ensure and the header check read device.toml recipes)

Rejected
: keeping the dyndbg words: the item says the board's own line, and device.toml [boot] cmdline has none

About
: walleye-display-s6e3fa5

---


<a id="2026-11-28-walleye-display-smmu-on-procedure"></a>
### walleye: the SMMU-on display procedure

Entry date
: 2026-11-28

Done
: Built procedures/display-smmu-on-on-the-pixel-2.rs and steps/src/display_smmu.rs on captured dmesg and ps text; dry run and tests pass; programmer review of #1413 and the change, findings folded in.

Considered
: Reusing the delay bisect with an image prefix (the name b-r5-smmu is not PREFIX+delay); judging CRTC active from debugfs (no captured text).

Rejected
: A typed stand-in for the debugfs state: CRTC active stays not known yet until the first run's text is kept.

About
: walleye-display-s6e3fa5

---


<a id="2026-11-28-1540-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-28

Done
: run 1 of walleye-display-reset-smmu-on-try: stopped at step 5, image gave no gadget, way back passed; phone on Android slot b, stock, nothing flashed, adb device

Considered
: next: not retried (a try failing for a reason the logs do not show goes to the coordinator): SMMU-on image needs a console (fastboot oem / ramoops of its own boot) before a second try; fall back walleye-display-map-splash-before-attach

About
: walleye-display-s6e3fa5

---


<a id="2026-11-28-walleye-ramoops-console-image"></a>
### B-r5-smmu's console takes stock's ramoops layout

Entry date
: 2026-11-28

Done
: Read stock's ramoops sizes from the dtbo entry 3, fixed the node in B-r5-smmu's dtb (new sha 0715ecd0, rebuilt equal twice), added tests/host/image-ramoops-stock-layout.sh and the way back's pstore read and judge; next: walleye-display-reset-smmu-on-try runs again

Considered
: A new image name; changing the shared dts (every earlier image keeps its dtb byte for byte)

Rejected
: Editing dt/msm8998-google-walleye.dts: it would change every image built from it

About
: walleye-display-s6e3fa5

---


<a id="2026-11-28-the-display-try-s-console-is-read-in-an-owed-way"></a>
### The display try's console is read in an owed way back

Entry date
: 2026-11-28

Done
: the_console_is_owed group (check + way back = pstore read) opens before run_group(ready); Android::previous_console (is_up_as_root, no adb root + sleep) serves the display try and rootfs_boot; two source tests; dry run lists the group first; 561 tests pass; programmer review findings 1-3 fixed

Considered
: a phone in fastboot at the owed check: accepted, the read brings Android up

Rejected
: a second read after a passing run's way back being owed too: leave_known_good settles the owed group, so the entry's last step reads once. The doubled wait when the owed check itself times out: kept, rare and harmless

About
: walleye-display-s6e3fa5

---


<a id="2026-11-28-1640-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-28

Done
: run 2 of walleye-display-reset-smmu-on-try: B-r5-smmu from RAM stopped at step 6 (no gadget), way back passed; its console now survives in pstore and ends at 1.119 s 'display-subsystem: Adding to iommu group 0' (research walleye-display-smmu-on-run-2-dies-at-display-subsystem-iommu-group); phone on Android slot b, stock, nothing flashed, adb device

Considered
: next: the fallback walleye-display-map-splash-before-attach (decision 2026-11-28-walleye-display-try-needs-its-console-first said it waits on this console: it now says); not retried, the coordinator decides; the build file for b-r5-smmu was stale and the run replaced it by the ensured store image

About
: walleye-display-s6e3fa5

---


<a id="2026-11-28-1745-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-28

Done
: run 3 of walleye-wdt-pon-control-read: bin/attended run stopped at ask 4 - the ntfy ask path (lpoco-attended 0.46.15, its first live test) did not reach the author: 'notify has no token' (the file has server, topic, reply_topic, no token line), nobody answered the terminal in 300 s; phone untouched (stopped before power-off), Android slot b, stock, nothing flashed, adb device; the go was not spent (no read happened) and stays open to 2026-11-28T18:34:41+01:00

Considered
: next: lab-tools to say what the notify file needs (a token line? or the runner reads another key) and fix the ask path; then the same one command again while the go is open or after a new go; not retried, not patched around

About
: walleye-pmic-wdt-v1-image

---


<a id="2026-11-28-walleye-display-identity-client-list-image"></a>
### walleye: B-r5-smmu-id built from the identity-client topic

Entry date
: 2026-11-28

Done
: One-line topic on v7.3 (OURS tag, checkpatch clean, pushed), list display-smmu-id assembled to int/walleye/display-smmu-id/v7.3/1 and published, kernel and modules built with the old display kernel's config, ramdisk repacked with the new modules (method proved on the old ones), image B-r5-smmu-id packed twice equal and rebuilt from its recipe (kernel and ramdisk are seeds), gates pass, the SMMU-on procedure names it, its try queued for the keeper (walleye-display-identity-client-list-try); the ramoops check now looks for pstore/ram in the kernel part, with a selftest.

Considered
: Where the kernel's modules and ramdisk come from, and which config.

Rejected
: Today's config; a Nix kernel row (no modules); old modules in the new ramdisk. Not booted: nothing here touches the phone.

About
: walleye-display-s6e3fa5

---


<a id="2026-11-28-1815-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-28

Done
: walleye-keeper run 1 of walleye-display-identity-client-list-try: B-r5-smmu-id from RAM (nothing flashed) passed the iommu group, SMMU on, faults 0, rcg 0, DSI -110 0, 13/13, drm and fbcon up; stopped at check 10 only on the blind panel_bound sign; way back ran, phone Android slot b, adb device, stock z21 kept, fastboot reachable; research walleye-display-identity-client-list-run-1-clean-panel-sign-blind

Considered
: next: build item walleye-display-smmu-panel-sign-from-sysfs (check reads the panel's driver link from sysfs), then the keeper reruns procedures/display-smmu-on-on-the-pixel-2.rs once; the upstream line goes to iommu/linux-arm-msm after that run passes

About
: walleye-display-s6e3fa5

---


<a id="2026-11-28-walleye-tests-never-notify"></a>
### Tests never reach the author's notify file

Entry date
: 2026-11-28

Done
: Pinned LPOCO_ATTENDED_NOTIFY to a path nothing is at in cargo's [env] for procedures/steps, in bin/attended for check and --dry-run, and in CI's workflow env; a host selftest with a stub runner and a stand-in HOME notify file proves it; real run unchanged.

Considered
: Setting it in each test; chose cargo [env] force=true, one place for every spawn.

Rejected
: Pinning it in bin/attended for real runs too: the real run must still reach the author.

About
: walleye-bootimage

---


<a id="2026-11-28-walleye-osfact-display-nfc-image-built"></a>
### walleye: osfact display+NFC image built, queued for the keeper

Entry date
: 2026-11-28

Done
: Built the combined image: identity-list kernel with NFC built in (config fragment on the identity build), display dtb plus an NFC overlay, ramdisk with the 13 modules of that kernel and walleye-nfc-up; osfact pack boot.img 5e294989 twice equal, gate and image check pass. Added [images.osfact-display-nfc], the procedure osfact-display-nfc-on-the-pixel-2 reading display and NFC signs in one boot (dry run passes), three build/test scripts. The display and NFC items are unblocked and share one keeper run; nothing booted.

Considered
: A new kernel list tag: no kernel source changed, only config, so the existing tag stays.

Rejected
: Today's walleye.config and dts: they are not the display's proven base.

About
: walleye-bootimage

---


<a id="2026-11-28-2045-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-28

Done
: walleye-keeper run 1 of osfact-display-nfc-on-the-pixel-2: checks 1-12 pass (NFC half: nfc-present passes, nfc0 DEV_UP acked); stopped at check 13, dmesg not answered in 20 s; way back ran, Android slot b, adb device, stock z21 kept, fastboot reachable; research walleye-osfact-display-nfc-run-1-nfc-passes-dmesg-silent. No go was open on these items, nothing to close.

Considered
: next: read why dmesg stalls on the osfact image (shell, not display) before touching check 13; then rerun the same command once; walleye-osfact-image-display and -nfc stay open

About
: walleye-display-s6e3fa5

---


<a id="2026-11-28-the-display-read-s-dmesg-keeps-its-evidence"></a>
### The display read's dmesg keeps its evidence

Entry date
: 2026-11-28

Done
: Read run 1's kept files (nfc half's dmesg whole at kernel 2.3 s; display half later; partial lines thrown away); said the cause is not in them; added Lab::read_dmesg (partial kept, new connection probed, dmesg retried once) and four stand-in tests, a 27 KB captured log among them. Steps tests 570 pass, dry run of osfact-display-nfc passes.

Considered
: a longer bound; the log kept to a file on the phone

Rejected
: both: see decision 2026-11-28-walleye-a-dmesg-stall-keeps-its-evidence

About
: walleye-display-s6e3fa5

---


<a id="2026-11-28-2210-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-28

Done
: walleye-keeper run 2 of osfact-display-nfc-on-the-pixel-2: checks 1-12 pass, then the shell is dead at check 13 (no dmesg, no new connection) - same place as run 1; way back ran: Android slot b, adb device, stock z21 kept. Research walleye-osfact-display-nfc-run-2-shell-dies-after-nfc-open. No go was open, nothing to close.

Considered
: next: split the run - the display half alone (osfact-display-ramdisk) and the NFC half alone (osfact-nfc-ramdisk) - to see which half loses the shell; for the coordinator, a turning point (fails twice, reason not in the logs)

About
: walleye-display-s6e3fa5

---


<a id="2026-11-28-walleye-osfact-order-swapped-built"></a>
### osfact display+nfc: display read first, uptime at every step

Entry date
: 2026-11-28

Done
: procedures/osfact-display-nfc-on-the-pixel-2.rs now runs: shell answers, display read, nfc read, nfc0 open, display judgement given back; each of the four phone steps is timed by Lab::timed (new steps/src/uptime.rs): uptimes.txt gets one line per step, a dead shell is told with the last uptime it answered. 578 steps tests pass (10 new/related), dry run 16 steps pass, image unchanged (5e294989), nothing run on the phone.

Considered
: Failing the run at the display's judgement (would hide the NFC reads of the same boot): held with uptime::Held and given back after the NFC steps. Fixture: the lab host's own /proc/uptime (captured, research/walleye-bootimage/2026-11-28-uptime-format); the phone's own first reading is the next run's uptimes.txt.

Rejected
: A typed stand-in uptime line as fixture: captured text only.

About
: walleye-bootimage

---


<a id="2026-11-28-2300-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-28

Done
: walleye-keeper run 3 of osfact-display-nfc-on-the-pixel-2 (display read first): shell up, display read and nfc-present pass, shell dead at check 13 (the nfc0 open with the gpio, i2c and clock reads) - the third run to stop after the NFC open; the display half is cleared. Way back ran: Android slot b, adb device, stock z21 kept; nothing flashed. No go was open, nothing to close. Research walleye-osfact-display-nfc-run-3-shell-dies-at-the-nfc0-open.

Considered
: next: cut check 13 into its commands (open alone, i2cdetect alone, debugfs reads alone) over one run each, shell asked between; a turning point for the walleye coordinator (three stops at one place, reason not in the logs, no pstore console)

About
: walleye-display-s6e3fa5

---


<a id="2026-11-28-osfact-check-13-cut-into-four-timed-steps"></a>
### osfact check 13 cut into four timed steps

Entry date
: 2026-11-28

Done
: OPEN_PIECES in nfc_boot.rs: open, gpio table, i2cdetect, clk_summary last, each its own shell line, raw file and uptime line; the osfact entry runs them in that order; the judge joins the four files into open.txt and verdict.txt. Tests first (seen failing), 583 pass, clippy and fmt clean, dry run 19 steps.

Considered
: keeping the gpio-before read inside the open piece

Rejected
: gpio-before read: the decision puts the open first and a debugfs read in the open piece would blur which step hangs; pin movement is said 'not known yet' in the cut read. nfc-boot keeps the one-line open.

About
: walleye-bootimage

---


<a id="2026-11-28-walleye-shell-and-nfc-what-they-share-the-cut"></a>
### walleye shell and NFC: what they share, the cut amended

Entry date
: 2026-11-28

Done
: Read run 2/3 files, the dtb research and the init banner; searched for others (nothing found); wrote research walleye-osfact-shell-and-nfc-share-what; the cut now has a control and an after-state read with the interrupt count, and the host's view on a dead shell. Tests first-ish, 586 pass, dry run 20 steps.

Considered
: the poll shortened in the same run

Rejected
: changing the tool's poll now: one change at a time

About
: walleye-bootimage

---


<a id="2026-11-28-research-stack-check-13-is-the-harness"></a>
### research-stack: check 13 is the harness's own deadman

Entry date
: 2026-11-28

Done
: From main and the kept runs (no phone touched): the osfact judge waits 170 s for 'display modules: done', the image says 'walleye-display: modules done', and the slpi init reboots itself at ~180 s - the shell's death in runs 2 and 3, timed in research/osfact/2026-11-28-stack-whole/. Research walleye-osfact-check-13-is-the-harness-own-deadman closes walleye-osfact-shell-death-wider-read; decision 2026-11-28-walleye-osfact-judge-and-window-agree; item walleye-osfact-judge-and-window-agree now blocks walleye-osfact-image-display; failing test display_smmu::tests::the_judge_counts_the_done_line_the_osfact_display_load_says (ignored until the fix); items walleye-modem-by-root-services and walleye-nfc-by-neard from docs decision 2026-11-28-test-image-boots-its-root-by-a-real-init (docs #1021).

Considered
: running the check-13 cut

Rejected
: the cut run first: measures a step that dies of the clock

About
: walleye-bootimage

---


<a id="2026-11-28-osfact-judge-and-window-agree"></a>
### osfact display+nfc: the judge counts the done line, the display wait fits the init's window

Entry date
: 2026-11-28

Done
: display_boot::loop_is_done counts OSFACT_LOOP_DONE as well as LOOP_DONE; the judge test is un-ignored and passes; Settings for the osfact entry cap device_wait at OSFACT_DISPLAY_WAIT_S (50 s) so shell + display read + NFC pieces end before the init's 180 s self-reboot; a window test reads the init source. Image and its sha256 unchanged. Dry run of osfact-display-nfc-on-the-pixel-2 passes (20 steps).

Considered
: Widening LOOP_DONE alone (leaves a 170 s wait on any miss); changing display-load to say the old line (rebuilds the ramdisk and a new sha256)

Rejected
: Rebuilding the ramdisk: the harness had the wrong word, the image said its own line truthfully

About
: walleye-bootimage

---


<a id="2026-11-29-0030-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-28

Done
: walleye-keeper run 4 of osfact-display-nfc-on-the-pixel-2: 20 of 20 steps pass, shell alive through the nfc0 open (the earlier stops were the harness deadman). Way back ran: Android slot b, adb device, stock z21 kept; nothing flashed. No go was open.

Considered
: next: walleye-osfact-image-display's open proof (glass and getty on an osfact install root) waits on the install image; walleye coordinator to name the next phone item

---


<a id="2026-11-29-0130-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-29

Done
: walleye-keeper run (modem boot 11, modem-boot-20261129-005757): 26 of 26 pass, nothing flashed; Android slot b, adb device, stock z21 kept. tqftpserv check fails: ota_firewall/ruleset refused, mcfg.tmp loop 9; wlanmdsp.mbn served. Item ipa-unbind-measure has no prepared step, left open with a note. The hold on phone runs had lifted (PR 1465).

Considered
: next: walleye-modem-tqftpserv-serves-what-the-modem-asks needs research on who writes ota_firewall/ruleset and the mcfg.tmp loop; walleye-modem-ipa-unbind-measure needs a builder to add its unbind step to the modem-boot procedure

---


<a id="2026-11-29-walleye-builder-self-reboot-window"></a>
### walleye: self_reboot_window declared; the bounds wait on lab-tools

Entry date
: 2026-11-29

Done
: device.toml: schema pin lpoco-lab-v0.55.3, self_reboot_window = 180 on [images.osfact-display-nfc] and [images.modem], each citing its init; check-device-toml passes against the pin and the newest. Tried Step::within on the osfact procedure's shell step: the dry run is refused at 200 s because the boot's wait counts 170 s.

Considered
: Lowering [boot] device_wait for all tries; a bound on every step regardless of source (sourced checks lose their source judgement).

Rejected
: Lowering device_wait: other tries need 170 s. Bounding checks through Step::sourced without needs_source: the dry run would stop refusing a check that names no source (decision 2026-11-23-a-stop-is-read-before-the-fix).

About
: walleye-bootimage

---


<a id="2026-11-29-research-kernel-org-walleye"></a>
### research-kernel-org: walleye's kernel work into topics, one proven list

Entry date
: 2026-11-29

Done
: From docs decision 2026-11-29-walleye-kernel-work-in-topics-one-proven-list: backlog walleye-board-topic, walleye-parts-into-topics, walleye-carried-series-by-message-id, walleye-proven-list; the failing check tests/health/base/kernel-from-proven-list.sh (fails on every per-part kernel, passes on a -proven-N release; tried on the host with lab-tools' suite lib).

About
: walleye-bootimage

---


<a id="2026-11-29-walleye-builder-dsi-panel-graph-endpoint"></a>
### walleye: the panel series carries the DSI graph endpoint, dtbs_check clean against v4

Entry date
: 2026-11-29

Done
: Read Kozlowski's v4 (lore 20261114-display-msm-of-graph-v4-0-b8de044c6c1b, patch 4/4). Found the board topic has no display node, so nothing to add there; remade topic/walleye-panel-s6e3fa5 on the board (4585483f5e8e: panel binding, mdss HDMI children, driver cleaned for checkpatch, board nodes with the graph), archived the old tip, pushed both and read them back with git ls-remote. dtbs_check clean against v4 (a negative without the endpoint fails), bindings pass, driver W=1 clean, checkpatch clean but for the sign-off. List ufs-off-panel-series assembles. build-display-late.sh reads the archive ref.

Considered
: Adding the display to the ufs-off list and rebuilding [images.board] as the item's note said: not done, the board topic is unchanged and the panel without the two display fixes hangs the boot.

Rejected
: Putting the panel nodes in the board topic (decision 2026-11-29-walleye-panel-series-carries-the-graph-board-topic-stays-display-free).

About
: walleye-display-s6e3fa5

---


<a id="2026-11-29-2200-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-29

Done
: walleye-keeper run: board image ed1dcc8f booted once from RAM (shell, gadget, no oops), way back by the 180 s deadman, Android slot b, stock kept, nothing flashed. Charger waits on tps61099 vbus GPIO, no power_supply: item walleye-board-topic left in-progress

Considered
: next: walleye-board-topic needs the tps61099 vbus GPIO deferral read in the topic (a builder), then one more run; a prepared procedure for booting a named image would spare a hand-typed run

About
: walleye-bootimage

---


<a id="2026-11-29-walleye-builder-boot-wait"></a>
### walleye: boot_wait 10 and bounded steps on the osfact image

Entry date
: 2026-11-29

Done
: device.toml boot_wait = 10, schema pin lpoco-lab 0.55.5, the osfact procedure's steps carry Step::within / check_from_within from named constants (a test holds device.toml and the constants equal); dry run passes, an over-window one is refused

Rejected
: boot_wait about 60 as the item said: with the steps' bounds it sums past 180 s; modem boot_wait: no measured gadget time

About
: walleye-bootimage

---


<a id="2026-11-29-walleye-builder-tps61099-read"></a>
### walleye: why the board boot defers the tps61099 regulator and charger, read

Entry date
: 2026-11-29

Done
: Read the board boot's dmesg, the image's dtb, the topic and dt/: the charger's wait is the overlay's tps61099 node (wrapper fix); the regulator's GPIO cause is not known yet. Recorded, follow-up item opened. No phone, no image rebuilt.

Rejected
: Editing topic/walleye-board: its file is upstream-clean and the node is the bootloader's merge, not ours. Guessing a gpio fix: the board boot has no gpio debug line to read.

About
: walleye-bootimage

---


<a id="2026-11-29-walleye-builder-tps61099-wrapper"></a>
### walleye: the board image's wrapper disables tps61099; board-gpio carries the spmi-gpio dyndbg words

Entry date
: 2026-11-29

Done
: Wrapper fix built (board 8668f3f8), board-gpio d88ad7ab on a new kernel build with DYNAMIC_DEBUG; ensure --rebuild equal for all three; queued for the keeper (phone). Boot not known yet.

Considered
: Reusing the board kernel for board-gpio: it has no DYNAMIC_DEBUG, so rejected.

About
: walleye-bootimage

---


<a id="2026-11-30-walleye-builder-boot-named-image"></a>
### walleye: one procedure boots any declared test image by name

Entry date
: 2026-11-29

Done
: procedures/boot-image-on-the-pixel-2.rs and steps/src/boot_image.rs: WALLEYE_BOOT_IMAGE=NAME (argenv) is checked against [kernels] test, the image's sha256 and the UFS-off gate, booted from RAM by steps::phone_ready(NAME), the gadget and shell checked, the kernel log's oops/panic/BUG lines counted (any stops the run), the power supplies listed (none is said, not a fault), read.txt dmesg.txt verdict.txt kept, the way back by leave_known_good. The steps tests (601) pass against the captured ufs-root power-supply and dmesg text; the real dry run lists 10 steps for WALLEYE_BOOT_IMAGE=board and refuses no name and a non-test image. NOT KNOWN YET: a real run on the phone (the keeper's).

Considered
: a part per image; reusing the host scripts charger-check.sh and dmesg-clean-check.sh (they require a charger, which the board image lacks until tps61099 is solved)

Rejected
: a --image flag (the runner refuses flags of its own)

About
: walleye-bootimage

---


<a id="2026-11-30-0100-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-29

Done
: walleye-keeper run: board-gpio booted once from RAM (10/10 steps), Linux 7.3.0, 0 oops, pmi8998-charger listed (USB online Full); way back passed, Android slot b, stock kept, nothing flashed; item walleye-board-tps61099-wrapper-and-gpio-read done

Considered
: next: charger fuel gauge (capacity/present/temp absent) is the next board step; spmi-gpio dyndbg lines did not print, not known yet

About
: walleye-bootimage

---


<a id="2026-11-30-walleye-builder-alpine-profile"></a>
### walleye: own osfact Alpine profile enables its services, packed twice equal

Entry date
: 2026-11-30

Done
: rootfs/osfact-alpine.toml (udev, dbus, sshd, modemmanager, rmtfs, tqftpserv, networking, dnsmasq enabled; usb0 files) and tests/host/osfact-alpine-profile.sh; osfact 0.7.2 packed it twice equal: rootfs.img e0d76355, root.tar.gz 60a184a2, boot.img 5e294989 (the osfact-display-nfc parts); 11 links and 3 files checked in the tarball. The phone's rc-status is NOT KNOWN YET: queued for the keeper. pd-mapper and neard wait on lab-tools.

Considered
: A profile per image; the profile's enables read by the check from its own tables.

About
: walleye-bootimage

---


<a id="2026-11-30-walleye-builder-switch-root-handover"></a>
### walleye: the osfact ramdisk hands over by switch_root on a request; declaration waits on lab-tools

Entry date
: 2026-11-30

Done
: build/initramfs-osfact-display: walleye-switch-root (shim), walleye-handover (PID 1 never exits; stops telnetd, udhcpd and the serial loops; moves proc, sys, dev), the init's loop, both specs; tests/host/osfact-handover.sh (ash, failure cases, mutations seen failing) and the ramdisk tests updated; boot.img c96d34bb twice equal, UFS-off gate pass, device.toml sha updated; programmer review's six findings applied (one for lab-tools: the post-switch check is /sbin/init, not /mm/sbin/init); research osfact/2026-11-30-switch-root-handover. Not booted: NOT KNOWN YET.

Considered
: Declaring [install.root_connection] now: osfact 0.7.2 refuses it, shown.

Rejected
: A key for the root's ssh made by an agent: creating an identity is the author's yes.

About
: walleye-bootimage

---


<a id="2026-11-30-walleye-builder-switch-root-declared"></a>
### walleye: switch_root and the ssh root connection declared; test key made

Entry date
: 2026-11-30

Done
: Made the test-image ed25519 key (decision 2026-11-30-walleye-test-images-get-their-own-ssh-key; private mode 600 under ~/lab-material/walleye, never printed), its public half as root/.ssh/authorized_keys (mode 600) in rootfs/osfact-alpine.toml; device.toml: how = switch-root without binds, check test -e /sbin/init, [install.root_connection], way_back.root_command; schema pin lpoco-lab-v0.55.10 (0.55.6-0.55.9 refuse the keys, shown); installed osfact 0.8.0; tests/host/osfact-switch-root-plan.sh (pack, dry run equal to the captured lines, key checks; seen failing on a wrong check); research walleye-osfact-switch-root-handover-declared. Not run on the phone: the keeper run is left.

Considered
: root_command the same text as the shell's way back: it is the first half of window-end, the ssh form has nothing else to add.

Rejected
: The lab's existing key (decision); the old overlay's sshd config in the osfact profile: not asked, and whether Alpine's default lets the key in is read by the keeper run.

About
: walleye-bootimage

---


<a id="2026-11-30-0400-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-30

Done
: walleye-keeper run: osfact switch_root handover item walleye-osfact-switch-root-handover done (research walleye-osfact-switch-root-handover-run-passes): ssh with the test key answers 41 s after the push, /sbin/init check passes, kernel 7.3.0 no oops. Way back by hand through lpoco lab phone root over ssh: Android slot b, stock, nothing flashed. No go was open; no step claim made (the chain query is docs').

Considered
: next: rmtfs and tqftpserv fail and dbus is stopped in the root (read the logs over ssh first); osfact should run the way back on success (lab-tools: install leaves the phone in the root; the keeper ran sysrq over a scratch ssh manifest)

About
: walleye-bootimage

---


<a id="2026-11-30-walleye-builder-services-read"></a>
### walleye: the services run reads why rmtfs, tqftpserv and dbus did not start

Entry date
: 2026-11-30

Done
: device.toml's root ssh check reads rc-status -a, each not-started service's status and init script, logs, nodes, kernel lines after a 20 s settle, ending in true; tests/host/osfact-services-read.sh (seen failing first, then passing on osfact 0.9.0); the plan test now reads a fresh 0.9.0 capture; item queued for the keeper (needs phone)

Considered
: A script file in the root for the reads; the reads as extra osfact steps (osfact has none); enabling syslog for /var/log/messages (busybox-openrc's script is not in the captured package lists: NOT KNOWN YET)

Rejected
: [install] after = way-back in device.toml: osfact 0.9.0's declaration reader refuses it (unknown field) and pack writes stay; asked of lab-tools (osfact-pack-declares-after), not worked around; bumping bin/install-osfact.sh by hand: a pin is its mover's

About
: walleye-bootimage

---


<a id="2026-11-30-0450-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-30

Done
: walleye-keeper run (services): osfact 0.9.0 switch_root run twice from fastboot: run 1 check refused (quoted &&), run 2 with sh -c passed and read rc-status, init scripts, nodes; one more read over ssh through lpoco lab phone root. Way back by sysrq b over ssh: Android, slot b, nothing flashed, adb device. Item walleye-alpine-profile-enables-services stays in progress; no go was open; no step claim made (chain query is docs').

Considered
: next: walleye-root-messagebus-user, walleye-root-syslog-and-qrtr-order (builder); lab-tools: osfact-pack-declares-after so the run returns by itself, and word quoting of a check (a && needs sh -c)

About
: walleye-bootimage

---


<a id="2026-11-30-device-toml-declares-after-way-back-pin-moved-to"></a>
### device.toml declares after = way-back; pin moved to osfact 0.10.0

Entry date
: 2026-11-30

Done
: bin/install-osfact.sh 0.9.0 -> 0.10.0 by hand (the coordinator's word, the one pin); device.toml [install] after = "way-back"; tests/host/osfact-switch-root-plan.sh passes on 0.10.0 against a new captured dry run and checks the plan's after line and the dry run's way-back line; tests/ci/install-osfact.sh ok.

Considered
: Keeping the old capture: 0.10.0 prints the ssh check differently, so it cannot be equal.

Rejected
: Waiting for rhizoid to move the pin: the coordinator said not to hold the lab idle.

About
: walleye-bootimage

---


<a id="2026-11-30-walleye-ours-tags-on-mdss-reset-drv2624-audio"></a>
### walleye: OURS tags on mdss-reset, drv2624, audio; panel series list joined by mdss-reset and identity

Entry date
: 2026-11-30

Done
: Retagged three topics (subjects only, trees equal, old tips archived and pushed), added the mdss-reset and identity topics to list ufs-off-panel-series, assembled int/walleye/ufs-off-panel-series/v7.3/2 and built its walleye dtb on the host. Item walleye-parts-into-topics stays open: the per-part moves (NFC topic, modem, touch, UFS host on the board, retiring dt/ and build/ fragments) each need a part health check on the phone.

Considered
: Taking the whole item in one change; the proof per part is a phone health check, which a builder never runs.

Rejected
: Leaving mdss-reset untagged and the list unbootable: rhizoid refuses an untagged commit.

About
: walleye-bootimage

---


<a id="2026-11-30-walleye-builder-display-image-from-tag"></a>
### walleye: display image built from the panel series' tag

Entry date
: 2026-11-30

Done
: Built the kernel, 12 display modules and dtb of int/walleye/ufs-off-panel-series/v7.3/2 with no dt/ input (wrapper plus generated stubs as the board image), ramdisk of b-r5-smmu-id's shape with the new modules, image 3565f2d8 twice equal; ufs-off gate, image check and the four dtb checks pass; ensure takes it from the seed; display-smmu-on procedure repointed to it (12 modules), dry run passes; queued one keeper run.

Considered
: A Nix kernel_builds row: not for the display set as modules (the old display images are seeds too). The osfact display-nfc ramdisk: it carries walleye-nfc-up and the nfc procedure steps, which fail before NFC moves into a topic.

Rejected
: Writing a new build script: the glue is a few ordered commands recorded in the research README; a Rust tool for building a part image from a tag is the follow-up when a second part needs it.

About
: walleye-bootimage

---


<a id="2026-11-30-0900-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-30

Done
: walleye-keeper run: display-panel-series booted once from fastboot (nothing flashed), stopped at check 10 (no drm card); way back Android slot b, adb device; pstore empty; stock kept z21

Considered
: next: coordinator decides how to read why msm does not probe (drm.debug/ dev_info on a try, fw_devlink, compare with b-r5-smmu-id's dts)

About
: walleye-display-s6e3fa5

---


<a id="2026-11-30-walleye-display-panel-series-dtb-diff"></a>
### Panel-series display dtb diffed on the host

Entry date
: 2026-11-30

Done
: Diffed the display subtree of the panel-series dtb against B-r5-smmu-id's and msm.ko's OF aliases: equal where it matters, cause not known yet; found msm_mdss's silent -EPROBE_DEFER path (ubwc config needs smem) as the candidate; display-smmu-on keeps devices_deferred next run (test first, seen failing, 603 pass).

Considered
: A debug try with drm.debug first (the decision rejected it: a phone run for what a host diff may tell); a kernel change with no cause named

Rejected
: Naming smem as the cause: read in source only, nothing measured

About
: walleye-display-s6e3fa5

---


<a id="2026-11-30-0815-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-30

Done
: walleye-keeper run 2: display-panel-series booted once from fastboot (nothing flashed), stopped at check 10; devices-deferred names c994000.dsi alone; way back Android slot b, adb device; stock kept z21; lease released

Considered
: next: host read of the dsi node's supplies/graph in the built dtb against msm dsi_host probe defer paths; then a try with dynamic debug on the dsi

About
: walleye-display-s6e3fa5

---


<a id="2026-11-30-walleye-builder-dsi-defer-kernel-diff"></a>
### walleye: the DSI host's silent defer read in the kernel diff

Entry date
: 2026-11-30

Done
: Diffed the two tags: msm, soc/qcom and drivers/base are identical; the panel driver and two bindings are the whole difference. Read the DSI probe path: the only silent -EPROBE_DEFER is the regulator get in msm_dsi_host_init. Cause not known yet.

Considered
: Adding vdd-supply to the board dts now; reading the known-good dtb's vdd target first.

Rejected
: Adding vdd-supply on a guess: the known-good target is not read yet, and run 2's dmesg has no dummy-regulator warning, so the regulator get may not be where it stops.

About
: walleye-display-s6e3fa5

---


<a id="2026-11-30-walleye-builder-dsi-vdd-supply"></a>
### walleye: the DSI node's vdd-supply carried, tag /3 and the display image rebuilt

Entry date
: 2026-11-30

Done
: Read the known-good dtb's dsi supplies (vdd = l1a 0.875 V, vdda = l2a 1.2 V); the topic had vdda only; added vdd to topic/walleye-panel-s6e3fa5 (amended tip bae99f27, old tip archived and pushed), dtbs_check clean, tag /3 assembled and published, dtb rebuilt from /3 (differs from /2's by that one property), image f43d8bd5 swapped twice equal, five host checks pass, device.toml names tag and sha.

Considered
: Patching the old dtb with fdtput (not built from the tag); a new commit on top of the topic (the line belongs in the board-nodes commit); rebuilding the kernel and modules (code of /2 and /3 is equal).

Rejected
: Guessing vdd-supply = l2 (a guess; the known-good dtb says l1). Claiming the defer is cured: not known yet until the keeper run.

About
: walleye-display-s6e3fa5

---


<a id="2026-11-30-0930-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-30

Done
: walleye-keeper run 3 of display-panel-series (f43d8bd5, vdd-supply carried): stopped at check 10, c994000.dsi still deferred, no card0; nothing flashed; way back Android slot b, adb device; stock kept z21

Considered
: next: a builder makes a display image with dyndbg on regulator core and msm dsi (or a cmdline with it) so one keeper try reads why the DSI defers; coordinator decides

About
: walleye-display-s6e3fa5

---


<a id="2026-11-30-walleye-builder-dyndbg-image"></a>
### walleye: display-panel-series-dyndbg image, cmdline within the 160-byte budget

Entry date
: 2026-11-30

Done
: Made image display-panel-series-dyndbg (3a0c8b9f) by swapping only the header cmdline of display-panel-series (f43d8bd5); swapped twice equal; declared as a recipe (control + cmdline), rebuilt equal by make land-check; UFS-off gate, image-recipe and header-equals-recipe pass; added to [kernels] test. Checked lib/dynamic_debug.c of tag /3: a file query matches the whole path, the basename or the prefix-trimmed path, so dsi*.c covers dsi.c, dsi_host.c, dsi_manager.c, dsi_cfg.c and the dsi_phy*.c; *regulator/core.c matches drivers/regulator/core.c only; dd.c is unique in the tree.

Considered
: Module-prefixed msm.dyndbg=+p (all of msm, shorter) - not used: the DSI files are what is asked for. A runtime write to dynamic_debug/control from the init - not used: it changes the ramdisk and the msm module loads before it could be armed for module files.

Rejected
: The full cmdline with the paths drivers/gpu/drm/msm/dsi/*, drivers/regulator/core.c, drivers/base/dd.c and ignore_loglevel and androidboot.console kept: 184+ bytes, over the 160 budget (the bootloader cuts at 1363 bytes, our header must stay under about 270, research walleye-stage2-cmdline-budget-and-slot-sources); raising the lab's budget was not asked. ignore_loglevel dropped: pr_debug goes to the log buffer whatever the console level, and runs read dmesg over the gadget; if the keeper's run shows no lines, restore it and drop something else.

About
: walleye-display-s6e3fa5

---


<a id="2026-11-30-1020-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-30

Done
: walleye-keeper run 4 of display-panel-series-dyndbg (3a0c8b9f): 12 of 12 modules, SMMU on, signs 0, no card0; c994000.dsi defers silently, dyndbg dsi*.c and regulator/core.c print nothing; nothing flashed; way back Android slot b, adb device; stock kept z21

Considered
: next: a builder makes a display image with drm.debug=0x2 (msm DBG is DRM_DEBUG_DRIVER) in the cmdline, within 160 bytes, and/or a trace of msm_dsi_host_init's callees; coordinator decides; also boot-image-on-the-pixel-2 cannot take recipe images (check 2 wants SHA256SUMS)

About
: walleye-display-s6e3fa5

---


<a id="2026-11-30-walleye-builder-drmdebug-image"></a>
### walleye: display-panel-series-drmdebug image, and the display procedure takes its image by key

Entry date
: 2026-11-30

Done
: Made image display-panel-series-drmdebug (ba3e0afe) as a recipe of display-panel-series with cmdline 'clk_ignore_unused panic=5 androidboot.hardware=walleye androidboot.dtbo_idx=3 log_buf_len=1M drm.debug=0x2' (100 chars, under the 160 budget); ensure found the nix hash, header-equals-recipe, image-recipe and UFS-off gate pass; added to [kernels] test. The display-smmu procedure now reads an optional WALLEYE_BOOT_IMAGE (argenv, boot_image::choice::optional_from_env, a unit test), so the keeper runs the variant with no hand edit; a dry run walks the variant.

Considered
: A second procedure table for the variant; a per-image key in the procedure's own device.toml section.

Rejected
: Editing the procedure's image key by hand (the keeper had to revert it, run 4): one env var is the switch, and the other item (boot-image-procedure-takes-recipe-images) already uses the same variable. dyndbg words kept: they printed nothing in run 4; ignore_loglevel not restored, the dmesg read over the gadget does not need it.

About
: walleye-display-s6e3fa5

---


<a id="2026-11-30-1100-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-30

Done
: walleye-keeper run 5 of display-panel-series-drmdebug (20261130-094807): 12 of 12 modules, SMMU on, signs 0, no card0; drm.debug=0x2 on the cmdline gave no [drm line at all; c994000.dsi still deferred; nothing flashed; way back Android slot b, adb device; stock kept z21

Considered
: next: check whether the kernel has CONFIG_DRM_USE_DYNAMIC_DEBUG (then drm.debug is inert and msm/dsi DBG lines need dyndbg on the drm_dbg sites, e.g. dyndbg="file dsi_host.c +p" with the drm class), or a trace of msm_dsi_host_init callees; coordinator decides

About
: walleye-display-s6e3fa5

---


<a id="2026-11-30-walleye-display-xdtb-image"></a>
### display-panel-series-xdtb image built

Entry date
: 2026-11-30

Done
: Added [images.display-panel-series-xdtb] (control display-panel-series, dtb c6d840a7) and its key to the test list; ensure and ensure --rebuild equal 05aeb536; four host gates pass; image copied to walleye-build/images-display-panel-series.

Considered
: Rebuilding the dtb from the tag (it is the other half of the crossover, not the point).

Rejected
: Another debug-flag variant (the decision's rejection).

About
: walleye-display-s6e3fa5

---


<a id="2026-11-30-1130-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-30

Done
: walleye-keeper run 6 of display-panel-series-xdtb (20261130-100804): 12 of 12 modules, SMMU on, signs 0, c994000.dsi bound, panel driver bound to c994000.dsi.0, connector connected, drm up; nothing flashed; way back Android slot b, adb device; stock kept z21

Considered
: next: diff the panel-series dtb against B-r5-smmu-id's over the whole tree (not only the display subtree) to find what keeps the DSI host deferred; coordinator decides

About
: walleye-display-s6e3fa5

---


<a id="2026-11-30-builder-dsi-whole-tree-dtb-diff"></a>
### Whole-tree dtb diff for the DSI defer

Entry date
: 2026-11-30

Done
: Unpacked both images' dtbs (kernel, ramdisk, header equal), normalised the whole trees with build/dts-norm.awk, diffed: the DSI chain is equal by meaning; five groups of other differences; read the dsi probe path in the tag and the runs' dmesg: a silent regulator-lookup defer, reason empty. Recorded research walleye-display-dsi-whole-tree-dtb-diff and the build item for the crossover bisect images; the item stays open, blocked by it.

Considered
: A property-by-property reading of the dsi probe for the cause: the lookups it can fail on all match in both dtbs.

Rejected
: Naming a group from likelihood alone and fixing the topic: nothing measured it, and the topic fix needs the bisect's pass (measured-not-claimed).

About
: walleye-display-s6e3fa5

---


<a id="2026-11-30-walleye-builder-crossover-images"></a>
### walleye: five crossover bisect images of the DSI defer

Entry date
: 2026-11-30

Done
: Built tools/walleye-dtb-crossover and the five groups of build/dtb-crossover; tests/host/dtb-crossover.sh proves each against the captured diff (seen failing twice); images display-panel-series-xg1..xg5 declared, built from recipe equal, rebuilt equal, gates pass; queued in walleye-display-panel-series-boot for one keeper run each; research walleye-display-dsi-crossover-images-built.

Considered
: Taking parts-into-topics (first row) instead: its next step waits on the keeper's display pass, which these images feed.

Rejected
: Python or fdtput scripts (practice 21; see the decision).

About
: walleye-display-s6e3fa5

---


<a id="2026-11-30-1200-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-30

Done
: walleye-keeper run 7 of display-smmu-on over xg1..xg5 (PR 1573 added the keys to [kernels] test first): all five 12 of 12 modules, SMMU on, signs 0, c994000.dsi deferred, drm not up; nothing flashed; way back Android slot b, adb device; stock kept z21

Considered
: next: no single group binds; halve the combination - lay groups pairwise (xg2+xg3, xg2+xg4 ...) or all five and then halve, or find what the five groups do not cover in the whole-tree diff; coordinator decides

About
: walleye-display-s6e3fa5

---


<a id="2026-11-30-walleye-builder-reverse-bisect-images"></a>
### walleye: reverse bisect images xr1..xr6, and xstub for the symbol the crossover could not see

Entry date
: 2026-11-30

Done
: build/dtb-crossover r1..r6 and s1, tests/host/dtb-crossover-reverse.sh (seen failing six ways), images display-panel-series-xr1..xr6 and xstub declared in device.toml and [kernels] test, built from recipe equal, rebuilt equal, gates pass; research walleye-display-dsi-reverse-bisect-images-built; decision to boot xstub first.

Considered
: xr6 as raw panel-series phandle numbers in the good dtb (rejected: points the clocks at other nodes); dropping the fuel gauge's power-supplies cell for xr6 (chosen: the panel series has no fuel gauge, its value is none); a second symbol image with the four pinctrl symbols on real states, as the L4 image of 2026-11-19 did (not built: the panel series has no suspend state to point at).

Rejected
: Leaving stale labels in __symbols__ (the gate failed with FDT_ERR_NOTFOUND on xr1 and xr3, found by running the gates).

About
: walleye-display-s6e3fa5

---


<a id="2026-11-30-1300-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-30

Done
: walleye-keeper run 8: display-smmu-on with display-panel-series-xstub: c994000.dsi BOUND, drm up, connector connected, panel-samsung-s6e3fa5 bound, 12/12 modules, SMMU on, signs 0; nothing flashed; way back Android slot b, adb device; stock kept z21

Considered
: next: the symbol mdss_dsi0 is the cause, not the groups; builder fixes the board topic / wrapper stub generation and rebuilds the panel series image; xr1..xr6 not needed; dsi pinctrl-names still unread; crtc_active not judged

About
: walleye-display-s6e3fa5

---


<a id="2026-11-30-walleye-builder-overlay-targets-stubbed"></a>
### Vendor overlay targets checked on every image

Entry date
: 2026-11-30

Done
: New Rust tool walleye-dtb-overlay-targets (argenv; 7 tests on text captured from the dtbo and three images, seen failing first) and tests/host/dtb-overlay-targets-stubbed.sh: dtbo entry 3's 137 target labels read against each image's __symbols__. It fails the unstubbed display-panel-series (mdss_dsi0 on the real dsi@c994000 alone), passes xstub and b-r5-smmu-id; over the [kernels] test list 25 pass, 13 are exempt by name. display-panel-series is now the symbol image's bytes (recipe on display-panel-series-unstubbed, rebuilt equal 3abf8a3c); drmdebug rebuilt (fe3e35ba, never booted); dyndbg keeps its booted bytes.

Considered
: A tag change: the wrapper lives in this lab (research walleye-display-image-from-tag), so no topic or tag changed; the dtb is the crossover tool's s1 dtsi over the panel-series dtb.

Rejected
: Shell parsing of the dts text (practice 21): a Rust tool. See decision 2026-11-30-walleye-overlay-targets-real-labels-by-allow-list.

About
: walleye-bootimage

---


<a id="2026-11-30-1330-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-30

Done
: walleye-keeper run 9: display-panel-series (stubbed dtb) display-boot-clean: dsi bound, drm up, connector connected, panel bound, 12/12 modules, SMMU on, signs 0; nothing flashed; way back Android slot b, adb device; stock kept z21; item walleye-display-panel-series-boot done

Considered
: next: crtc_active judged from drm-state.txt and the glass looked at (attended); walleye-display-late-probe-poll-stripes-rc and deep-sleep next in the queue; dsi pinctrl-names still unread

About
: walleye-display-s6e3fa5

---


<a id="2026-11-30-builder-install-from-android"></a>
### walleye builder: osfact 0.12.0 pinned, [install.from_android] declared

Entry date
: 2026-11-30

Done
: Took walleye-parts-into-topics first (first ready row), read what the display retirement removes and found it blocked on a kernel from the tag with the defconfig enables, not a host step; recorded that in its note. Built walleye-install-from-android instead: pin 0.12.0, device.toml [install.from_android], tests/host/osfact-install-from-android.sh seen failing on main's device.toml, then passing; captured dry run in research.

Considered
: Deleting the display dt/ files and fragments now (the proof names them gone).

Rejected
: Deleting them now: build-display-late.sh and the NFC ramdisk build still read them and the image's kernel config still merges walleye-display-late.config, so the delete would break a live build or leave the image unreproducible.

About
: walleye-bootimage

---


<a id="2026-11-30-carried-series-by-message-id"></a>
### Carried series read by message-id

Entry date
: 2026-11-30

Done
: b4 shazam on v7.3 reproduced topic/walleye-tas2557-v3 (-v 3; plain shazam fetches v4) and topic/walleye-fuel-gauge-rfc (-P 1-3; whole thread's patch 8 does not apply) tree-for-tree; recorded linux-sound, linux-pm, fork-linux upstreams and two upstream items.

Considered
: Remaking the commits with b4 so they are FROMLIST: changes tips the int tags name

Rejected
: Remaking the topic commits now: tree equality is the proof; a remake belongs with a new version.

About
: walleye-bootimage

---


<a id="2026-11-30-upstream-tries-image"></a>
### Upstream tries: four series carried, one image, not booted

Entry date
: 2026-11-30

Done
: Found the three series' message-ids on patchwork (lore search is 403 here), carried each by b4 shazam on its own topic (FROMLIST(item), tree equal), found by the build that the interconnect series needs Dybcio's icc-rpm fixes (a fourth topic), assembled ufs-off-upstream-tries/v7.3/1, built the kernel, dtb, ramdisk and images upstream-tries and upstream-tries-noclkignore (rebuilt from recipes equal), ran the UFS-off gate and the four dtb checks, pushed the topics and the tag, read them back. Phone run unblocked for the keeper.

Considered
: One image only (the item's words): the clock series' claim is a boot without clk_ignore_unused, so the same parts got a second command line, run second.

Rejected
: Carrying the interconnect series alone on v7.3: it applies and does not build (aux_qos_port). Topic names walleye-*: the record check wants topic/ITEM = the upstream-item id. Holding the q6afe fix out of the image: it costs nothing there, but its outcome is not known yet, said so (item walleye-q6afe-fix-exercised).

About
: walleye-bootimage

---


<a id="2026-11-30-1730-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-30

Done
: walleye-keeper run 10: upstream-tries and upstream-tries-noclkignore each booted from RAM (nothing flashed): interconnect and clock series pass by their written outcomes, q6afe not exercised, 4 'status stuck at on' warnings under clk_disable_unused read not judged; way back Android slot b, adb device; stock kept z21; item walleye-upstream-tries-phone-run done (research walleye-upstream-tries-phone-run-both-images-boot)

Considered
: next: walleye-deep-sleep-baseline needs a meter and the author's hands; display-late-probe-poll-stripes-rc (rank 30) and fingerprint-spi-hwid are the other ready items; the four stuck-clock warnings (vmem_ahb, vmem_maxi, mdss_ahb, gcc_rx1_usb2_clkref) are unread against the base kernel

About
: walleye-bootimage

---


<a id="2026-11-30-tested-by-drafts"></a>
### Tested-by replies prepared for the passing upstream series

Entry date
: 2026-11-30

Done
: Three reply files in ~/kernel-send/replies, threaded by In-Reply-To to the lore cover letters (headers read with b4 mbox): MSM8998 interconnect, MSM8996/98 clock fixes, icc-rpm fixes (prerequisite). Each Tested-by line is followed by only what the run showed (research walleye-upstream-tries-phone-run-both-images-boot). Three upstream-items in draft: prepared, not sent.

Considered
: A Tested-by for the icc-rpm fixes: kept, worded as exercised only as the prerequisite.

Rejected
: A reply for the q6afe fix: not exercised on the phone. State ready: that needs the author's word. Sending: no agent sends mail.

About
: walleye-bootimage

---


<a id="2026-11-30-builder-display-defconfig-image"></a>
### Display image from the tag with no part fragment

Entry date
: 2026-11-30

Done
: Read what defconfig lacked (one symbol), committed it on the panel topic, tag /4 published, kernel from defconfig + walleye.config, 15 modules, image display-panel-series-defconfig swapped twice equal and ensured from its recipe, host checks pass; keeper run queued.

Considered
: Putting the fragment's =y lines and the diagnostics in the commit; BACKLIGHT/LLCC/OCMEM as =y.

Rejected
: =y lines in a defconfig commit: upstream's defconfig builds drivers as modules and the display set loads them from the ramdisk; netconsole and dynamic debug are diagnostics, not the display part.

About
: walleye-bootimage

---


<a id="2026-11-30-1900-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-30

Done
: walleye-keeper run 11: display-panel-series-defconfig booted from RAM (nothing flashed), every sign clean, stopped only at the module count 15 vs 12; way back Android slot b, adb device; stock kept z21; item walleye-display-defconfig-image-run open, blocked on walleye-display-modules-want-per-image (build)

Considered
: next: after the count fix rerun walleye-display-defconfig-image-run; then display-late-probe-poll-stripes-rc and fingerprint-spi-hwid; deep-sleep-baseline needs a meter

Rejected
: setting modules to 15 for the whole procedure: it would fail display-panel-series (12); a hand edit by the keeper: code goes to the builder

About
: walleye-display-s6e3fa5

---


<a id="2026-11-30-per-image-module-count-for-the-smmu-on-display"></a>
### Per-image module count for the SMMU-on display try

Entry date
: 2026-11-30

Done
: Built modules_of_IMAGE reading (settings.rs modules_for), device.toml key for the defconfig image (15), tests, programmer review fixed (fmt, wiring test, typo guard).

Considered
: modules key in [images.NAME]

Rejected
: schema refuses it; nested table refused too

About
: walleye-display-s6e3fa5

---


<a id="2026-11-30-2000-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-30

Done
: walleye-keeper run 12: display-panel-series-defconfig booted from RAM (nothing flashed), display-boot-clean: 15 of 15 modules, SMMU on, signs 0, DSI-1 connected, drm up, panel driver bound; item walleye-display-defconfig-image-run done. Way back Android slot b, adb device; stock kept z21

Considered
: next: display-late-probe-poll-stripes-rc, fingerprint-spi-hwid; deep-sleep-baseline needs a meter; panel_bound and crtc_active still print not known yet (no captured text to judge them: a capture of panel-driver.txt/drm-state.txt as fixtures would settle it)

---


<a id="2026-11-30-builder-display-part-retired"></a>
### Display part retired from the lab

Entry date
: 2026-11-30

Done
: After display run 2 passed display-boot-clean, deleted dt/msm8998-google-walleye-display.dts and -splash.dts, build/walleye-display.config, walleye-display-late.config, build-display-late.sh, build-osfact-display-nfc-ramdisk.sh and build-display-any-order-images.sh; kernel/README.md and build/README.md say so; upstream-tries.config header and the ipa selftest no longer name the retired fragments. kernel-modem-ipa-selftest passes, make check clean.

Considered
: Keeping the NFC ramdisk build and any-order script (they take a LATE_DIR, not the retired files): both only consumed build-display-late.sh's output, which no source can make now.

Rejected
: Retiring the NFC, modem, touch and UFS fragments in the same change: no run proves their parts from the tag yet.

About
: walleye-bootimage

---


<a id="2026-11-30-walleye-builder-profile-drops-script-glue"></a>
### walleye's Alpine root moves to the shared distribution and parts (osfact 0.16.0)

Entry date
: 2026-11-30

Done
: Wrote the proof first (failed: the old profile existed), retired rootfs/osfact-alpine.toml, added parts/core, modem, lab/usb-access (copied from osfact's google-walleye fixture at osfact-v0.16.0), pinned osfact 0.16.0, moved the four osfact host tests to --distro/--commons/--with/--built via tests/host/osfact-pack-env.sh; all pass on the lab host.

Considered
: Vendoring qcom/modem-userland and the distribution file into this lab: rejected, they are lab-tools' one Alpine and shared part. The display and NFC parts: not made, display's fragments are retired and neard is unpackaged (osfact refuses it).

Rejected
: A lab-owned commons: a copy of lab-tools' parts/ without README.md is made per test run instead, because osfact 0.16.0 refuses README.md in a parts/ folder (for lab-tools: item osfact-commons-readme-refused).

About
: walleye-bootimage

---


<a id="2026-11-30-2200-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-30

Done
: walleye-keeper run 13: osfact 0.16.0 root (messagebus user in) booted from RAM twice, nothing flashed; dbus still stopped (empty /etc/machine-id refused by dbus-uuidgen), modemmanager follows; tqftpserv fails at boot, ok by hand. Way back each time: Android slot b, adb device. Item walleye-root-messagebus-user stays open. Stock kept.

Considered
: next: osfact pack: machine-id absent or valid, then repeat the run; display-late-probe-poll-stripes-rc, fingerprint-spi-hwid; deep-sleep-baseline needs a meter

---


<a id="2026-11-30-builder-osfact-0-17-0"></a>
### osfact pinned to 0.17.0

Entry date
: 2026-11-30

Done
: bin/install-osfact.sh pins 0.17.0 (the CI stand-in test uses its own versions, unchanged, passes). tests/host/osfact-pack-env.sh no longer copies lab-tools' parts/ without README.md: COMMONS is the checkout at tag osfact-v0.17.0 (README skipped since 0.16.1, lab-tools #613). osfact-alpine-profile.sh now expects NO /etc/machine-id in the root (absent for OpenRC since 0.17.0, lab-tools #617). Version words in the four osfact host tests read 0.17.0. Run on the lab with osfact 0.17.0, lab-tools at osfact-v0.17.0, BUILT=walleye-build/osfact-display-nfc/parts: osfact-alpine-profile (two packs equal, root.tar.gz 4add3a52, messagebus user kept, no machine-id), osfact-install-from-android, osfact-services-read, osfact-switch-root-plan all pass.

Considered
: Asserting machine-id absent in the root's file list, from the item's proof and lab-tools #617.

Rejected
: Keeping the README-less copy as a guard: 0.16.1 skips the README itself, the copy only hid a regression.

About
: walleye-bootimage

---


<a id="2026-11-30-2330-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-11-30

Done
: walleye-keeper run 14: osfact 0.17.0 root (machine-id absent) booted from RAM once, nothing flashed; dbus, polkit, modemmanager, rmtfs started, tqftpserv failed at boot. Way back: Android slot b, adb device. Item walleye-root-messagebus-user done. Stock kept.

Considered
: next: tqftpserv at boot (walleye-root-syslog-and-qrtr-order); display-late-probe-poll-stripes-rc, fingerprint-spi-hwid; deep-sleep-baseline needs a meter

About
: walleye-bootimage

---


<a id="2026-12-01-nfc-part-built"></a>
### The NFC part of parts-into-topics: a topic, a tag, an image from the tag

Entry date
: 2026-12-01

Done
: topic/walleye-nfc (one commit on the board topic) pushed; upstream item walleye-nfc (docs 1106); list ufs-off-nfc, tag /1 published; kernel from defconfig + walleye.config, dtb under the wrapper with stubs and the dsi symbol stub, ramdisk with five modules; image nfc-defconfig equal to its recipe, 12 image checks and six host checks pass. Records: research walleye-nfc-defconfig-image-built, decision 2026-12-01-walleye-nfc-node-is-its-own-topic-on-the-board, two backlog items (the procedure's image key, the keeper run).

Considered
: making the NFC procedure take an image key in this change (its own Rust change with tests and a review: made an item, ranked 9); running dtbs_check (no dtschema on the lab machine: not known yet)

Rejected
: retiring build/walleye-nfc.config and dt/msm8998-google-walleye-nfc.dtso now (the image never booted: nfc-present is the proof)

About
: walleye-bootimage

---


<a id="2026-12-01-nfc-procedure-takes-an-image-key"></a>
### NFC and boot-image procedures take recipe images

Entry date
: 2026-12-01

Done
: host::the_image_is_declared (recipe image: ensured by device.toml's sha256, no SHA256SUMS line; seed: sha256 and SHA256SUMS; the build folder is made first). nfc-boot takes WALLEYE_BOOT_IMAGE like the display procedure; boot-image uses the same check. Steps tests 608 pass (new: recipe needs no sums line, seed does, missing folder made); dry runs: nfc-defconfig walks 11 steps naming it, unset walks nfc, a typo is refused.

Considered
: Giving each of slpi and modem the same check (their images are seeds; left alone).

Rejected
: A second KERNEL constant for nfc-defconfig: the image name is the choice, as in display-smmu.

About
: walleye-bootimage

---


<a id="2026-12-01-builder-root-nfc-part"></a>
### osfact 0.18.1 and the nfc part

Entry date
: 2026-12-01

Done
: bin/install-osfact.sh pins 0.18.1; parts/nfc.toml wants neard (nfctool comes in the same package, built --enable-tools), enables neard, health nfc-device, names no kernel config (the board topic has it). tests/host/osfact-pack-env.sh names nfc in WITH; osfact-alpine-profile.sh expects the neard service and /usr/libexec/nfc/neard, /usr/bin/nfctool in the root; version words in the four host tests read 0.18.1. On the lab with osfact 0.18.1 and lab-tools at osfact-v0.18.1: osfact check ok, packs equal (root.tar.gz 8ab351fd, 12 services), the four host tests pass.

Considered
: Putting the nfc kernel config and dtso in the part like design.md section 4: the NFC node is the board topic's now (walleye-parts-into-topics).

Rejected
: A [kernel] section in parts/nfc.toml: it would name a fragment and overlay that retire with the topic.

About
: nfc

---


<a id="2026-12-01-0240-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-01

Done
: walleye-keeper run 15: nfc-defconfig image booted once from RAM, nothing flashed; five NFC insmods failed silently, nfc-present failed, no nfc family. Way back: Android slot b, adb device. Stock kept.

Considered
: next: init prints insmod errno (walleye-nfc-init-insmod-errno), rerun; then tqftpserv at boot, display-late-probe-poll-stripes-rc, fingerprint-spi-hwid

About
: walleye-bootimage

---


<a id="2026-12-01-nfc-ramdisk-spec-folder-order"></a>
### Why the nfc-defconfig insmods failed silently

Entry date
: 2026-12-01

Done
: Read the built image's ramdisk on the host, found lib/modules listed after its children, fixed the spec, rebuilt (method proved by reproducing the old hashes), host check ramdisk_spec added (failed first), image e2d2ec2b ensured and rebuilt equal.

Considered
: Printing insmod's errno: the init is generated by lab-tools (bringup/src/init.sh), so a change there is lab-tools-builder's; the hand insmod by the procedure over the shell, which would have shown ENOENT too.

Rejected
: Editing lab-tools' init from here (another place's); a shell test for the spec order (no new shell logic, practice 21).

About
: walleye-bootimage

---


<a id="2026-12-01-0400-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-01

Done
: walleye-keeper run 16: nfc-defconfig image e2d2ec2b booted once from RAM, nothing flashed; nfc-present passes, nfc0 opens, NCI init acked, poll no target. Way back: Android slot b, adb device. Stock kept.

Considered
: next: tqftpserv at boot, display-late-probe-poll-stripes-rc, fingerprint-spi-hwid; walleye-nfc-by-neard is ready too (needs the osfact root)

About
: walleye-bootimage

---


<a id="2026-12-01-nfc-part-retired"></a>
### The NFC part retires its fragment, overlay and dtb script

Entry date
: 2026-12-01

Done
: After the keeper's run 2 passed nfc-present on the image from the tag, deleted build/walleye-nfc.config, dt/msm8998-google-walleye-nfc.dtso and build/osfact-display-nfc-dtb.sh (the overlay's only consumer); device.toml comments and build/README.md say retired, in git history. check-device-toml and image-recipe-selftest pass; no file names the deleted ones outside history.

Considered
: Retiring the combined display-and-NFC image row, its procedure and test with it: they read built bytes and the procedure's steps tests name it, a separate change.

Rejected
: Keeping the dtso for the combined image's rebuild: the display part retired the same way and the image is in the lab's built parts.

About
: walleye-bootimage

---


<a id="2026-12-01-builder-nfc-neard-procedure"></a>
### The neard run is osfact's plan, read over ssh

Entry date
: 2026-12-01

Done
: device.toml's [install] check gains the NFC reads after the services read; tests/host/osfact-neard-run.sh (failed first on the missing reads, then passes) checks the root holds neard and nfctool, the check's order, the poll's timeout bound, the ending true and the way back; tests/host/osfact-switch-root-plan.sh compares against the new capture research/osfact/2026-12-01-neard-run-plan; the services-read, install-from-android and alpine-profile tests still pass with osfact 0.18.1.

Considered
: A Rust procedure beside nfc-boot-on-the-pixel-2: the switch_root root is entered by osfact's own install, and a second push-and-enter written in the lab would repeat it.

Rejected
: An unbounded nfctool -p: it runs its main loop until a target is found, and the lab has no tag, so the run would hang. A new device.toml check key: osfact has one [install] check.

About
: nfc

---


<a id="2026-12-01-0700-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-01

Done
: walleye-keeper run 17: touched nothing on the phone; Android slot b, adb device, stock kept. Late-probe poll host selftest passes on main.

Considered
: next: tqftpserv at boot, walleye-nfc-by-neard (needs the osfact root), fingerprint-spi-hwid; late-probe real L6 run waits for an idle slot and a prepared command

---


<a id="2026-12-01-0900-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-01

Done
: walleye-keeper run 18: osfact install now on the neard plan passed (neard started, nfc0 listed, bounded poll ended no target); phone back on Android slot b by sysrq b, adb device, stock kept, nothing flashed.

Considered
: next: tqftpserv at boot (failed again), fingerprint-spi-hwid, late-probe real L6 run waits for an idle slot and a prepared command; the poll's exit 0 (own end or timeout) not known yet

---


<a id="2026-12-01-touch-part-topic"></a>
### The touch part of parts-into-topics: a topic, a list and a tag; the image waits on the QUP rename

Entry date
: 2026-12-01

Done
: topic/walleye-touch (dts + defconfig RMI4, 2 commits on the board topic) pushed and read back; upstream item walleye-touch landed in docs #1125; list ufs-off-touch; assemble gave tag int/walleye/ufs-off-touch/v7.3/1 (local, unpublished). Records: research walleye-touch-topic-built, backlog walleye-touch-image.

Considered
: building the image in this run: the wrapper must rename blsp1_i2c5 with its child, a new mechanism that wants its own tests and a review

Rejected
: deleting the QUP node in the wrapper as NFC does (it drops the touchscreen); the touch block kept in dt/ (a second copy of the node)

About
: walleye-bootimage

---


<a id="2026-12-02-touch-image-built"></a>
### The touch image from the tag

Entry date
: 2026-12-01

Done
: Built the kernel of ufs-off-touch/1 without the RMI4 =y lines, the dtb under the wrapper without its blsp1_i2c5 delete and with the QUP controller renamed qup@c179000 by the new tools/walleye-dtb-rename, a ramdisk with rmi_core and rmi_i2c, image touch-defconfig de62d24f equal to its recipe; host checks pass; queued the procedure's image key and the witnessed keeper run

Considered
: The rename in a dtb text pass, in the wrapper by a second node, in the topic

Rejected
: Editing build/walleye.config now: the old images read it; its RMI4 lines retire after the run

About
: walleye-bootimage

---


<a id="2026-12-01-touch-procedure-takes-an-image-key"></a>
### Touch procedure takes an image key

Entry date
: 2026-12-01

Done
: touch-events-on-z21.rs reads WALLEYE_BOOT_IMAGE like nfc-boot: the choice is checked against [kernels] test before any step, device.toml [procedures.touch-events-on-z21] image = z21 is the declared one, the image check ensures a recipe image (touch-defconfig is one) instead of needing a SHA256SUMS line. Tests: settings (named image gives its path, sha256, name), entry wiring, and the real dry run with touch-defconfig, unset and a typo.

Considered
: A separate touch-image key beside image: the shared 'image' key is what nfc and slpi already use.

Rejected
: Editing the window cap (180 s z21 restart) in this change: it is the keeper run's finding, not this item's.

About
: walleye-bootimage

---


<a id="2026-12-01-modem-part-topic"></a>
### The modem part of parts-into-topics: a topic, a list and a tag; the image is its own item

Entry date
: 2026-12-01

Done
: topic/walleye-modem (the wrapper's remoteproc_mss and IPA nodes, 1 commit on the board topic) pushed and read back; upstream item walleye-modem in docs #1130; list ufs-off-modem-part; assemble gave tag int/walleye/ufs-off-modem-part/v7.3/1 (local, unpublished); the dtb of the tag passes dtb-modem-mss.sh and dtb-modem-ipa.sh. Records: research walleye-modem-topic-built, backlog walleye-modem-image.

Considered
: building the image in this run: the ramdisk must carry the modem drivers as modules in their order, which wants its own tests

Rejected
: a defconfig commit making QCOM_IPA and QCOM_Q6V5_MSS =y (a kernel-wide change for one phone's ramdisk; the image loads modules as the touch and NFC images do); keeping the modem nodes in dt/ as a second copy

About
: walleye-bootimage

---


<a id="2026-12-01-walleye-modem-image"></a>
### The modem image from the tag, modules in the ramdisk

Entry date
: 2026-12-01

Done
: Built kernel, modules, dtb and ramdisk for tag ufs-off-modem-part/1 and the image modem-defconfig 02508b7c (research walleye-modem-image-built); build/build-modem-ramdisk.sh takes MODROOT, build/modem-init.sh a modules-load block, build/build-modem-image.sh DTB_TESTS/STUBBED/MODULES, tests/host/modem-ramdisk.sh judges a modules ramdisk (seen failing on the old one first); [images.modem-defconfig] in device.toml.

Considered
: The init loading modules from modem-up (after the push) rather than at boot: the =y image probed ipa at boot, so the same order is kept. Retiring walleye-modem.config and dt/msm8998-google-walleye-modem.dts in this change, as the item's text says: image modem and kernel_builds.walleye-ufs-off-modem still read them.

Rejected
: Retiring the old files now: they go when the run passes, as the NFC part's retirement waits (research walleye-nfc-defconfig-image-built). Weakening the three touch checks for every modem image: the list is per image (DTB_TESTS) instead.

About
: walleye-bootimage

---


<a id="2026-12-01-modem-procedure-takes-an-image-key"></a>
### Modem procedure takes an image key

Entry date
: 2026-12-01

Done
: modem-boot-on-the-pixel-2.rs and its rehearsal read WALLEYE_BOOT_IMAGE like nfc-boot and touch: checked against [kernels] test before any step (modem and modem-defconfig added to the list), [procedures.modem-boot-on-the-pixel-2] image = modem stays the default, the step label names the image booted. Tests: the entries' wiring, the real device.toml accepts both modem images and refuses a typo, both tables keep modem as default; dry runs with modem-defconfig, unset and a typo as the proof says. The new tests were written with the change, not seen failing first (the list lacked the names, so a dry run with the key was refused before the edit by construction).

Considered
: keeping the rehearsal on the declared image only: it takes the same key so a rehearsal checks the image the run will boot

Rejected
: a flag --image (the runner refuses flags); a procedure file per image

About
: walleye-bootimage

---


<a id="2026-12-01-1330-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-01

Done
: walleye-keeper run 19, item walleye-touch-image-run (go open): touch-defconfig booted twice from RAM; battery/image/UFS-off checks passed, the touch controller was listed, the reader showed EVENTS-READY; both times the ask (swipe and tap) went unanswered (120 s, then 300 s, ntfy sent and prompt published), so no touch events counted and the item is NOT proven; way back worked both times, phone on Android slot b by adb, stock kept, nothing flashed. The go was not used up (no pass or fail of the touch itself).

Considered
: next: touch-defconfig run when the author is at the glass and replies (the reader window is only 120 s from EVENTS-READY, the boot takes ~40 s: ping him before launching); then modem-image-run (ready, no witness); tqftpserv at boot; fingerprint-spi-hwid

About
: walleye-bootimage

---


<a id="2026-12-01-research-bringup-on-the-composed-base"></a>
### Research: bring-up on the composed base, walleye's half

Entry date
: 2026-12-01

Done
: The composed-base research (docs decision 2026-12-01-bringup-on-the-composed-base) lands its walleye half: the failing check tests/health/base/composed-base.sh (the image is the last proven composition plus at most one part brought up, read from the composition file osfact will write; fails on every image today) with tests/host/composed-base-selftest.sh (7 cases, in CI); backlog walleye-composed-base-root-login, walleye-composed-base-health-in-root, walleye-composed-base-watch-run, walleye-modem-on-composed-base; walleye-proven-list re-ranked 14 -> 9 and blocked by the touch composed run (its list becomes proven/1). Touch stays first (the decision 2026-12-01-walleye-touch-on-the-composed-base-guided-on-screen is the first case); the modem's isolated run stays as its first light, its proof moves to the base.

Considered
: Putting the generic check in lab-tools' suite now: lab-tools lands only through its builder, so the lift is lab-tools row health-composed-base-check-lifted.

Rejected
: Re-ordering the modem before touch: touch is the author's own ask and already built toward the base; the modem's isolated run needs no person and can run while builders work.

About
: walleye-bootimage

---


<a id="2026-12-02-touch-topic-enables-rmi4-f12"></a>
### The touch topic enables RMI4 F12

Entry date
: 2026-12-01

Done
: Rewrote topic/walleye-touch's defconfig commit with CONFIG_RMI4_F12=y (old tip kept as wip/walleye/touch-before-f12), assembled and published tag ufs-off-touch/2, built kernel, ramdisk and the touch-defconfig image (4176b4eb, equal to its recipe); new host test kernel-touch-f12 failed first on /1.

Considered
: Rebuilding only the ramdisk: no, F12 is built into rmi_core, so the kernel changes.

Rejected
: A fragment line in build/walleye.config: the part moves into its topic, not back into a fragment.

About
: walleye-bootimage

---


<a id="2026-12-02-touch-composed-image"></a>
### The touch image composed on the display base

Entry date
: 2026-12-01

Done
: Added list ufs-off-display-touch, assembled tag int/walleye/ufs-off-display-touch/v7.3/1, built the kernel, dtb (rename of the QUP node), ramdisk and the osfact pack on the lab; declared [images.touch-composed]; tests/host/touch-composed-image.sh seen failing, then passing, and failing on two broken copies. Research walleye-touch-composed-image-built.

Considered
: Loading the two RMI4 modules from a second list file than /display-modules.list: the init runs one list, so two lines appended there are the smaller change. Adding a [lists.proven] now: item walleye-proven-list is its own.

Rejected
: A recipe swap on the nfc control, as the isolated touch image has: this image's ramdisk is the osfact one (switch_root hand-over) and its boot.img comes from osfact pack, so it equals its pack (built twice equal), as osfact-display-nfc does.

About
: walleye-bootimage

---


<a id="2026-12-01-walleye-touch-guided-test-built"></a>
### Guided touch test built

Entry date
: 2026-12-01

Done
: touch_guided.rs: events, contacts, judge (corner quarter, tap travel, swipe edges), glass text, run loop with a timeout per ask and a 2 s hold of each verdict; Reader::start_tapped sends live lines; Touch gained guided_reader_is_started and author_is_guided_on_the_glass; Try::TouchGuided with step_timeout, panel_max_x/y in device.toml; entry procedures/touch-guided-on-the-pixel-2.rs. Programmer review fixed: verdicts were cleared at once (now held), the tracker kept no x/y across contacts (the kernel sends only changed axes), a failing glass lost the report. 635 steps-crate tests pass, dry run passes.

Considered
: reading the corners from the contact's landing point (chosen) against its lift point. All asks always shown so a failed corner does not hide the later ones. Known limits, left: a stray touch between asks is judged against the next ask (no drain: the stand-in stream arrives at once); only the first finger (slot 0) is judged; min_window 100 and step_timeout 20 are two keys for one fact (five asks); the tty text sent is checked as a pure string, not on the fake phone; sequences of the strokes are typed (only the line layout and four taps are captured) until a real swipe is kept as a fixture.

Rejected
: a typed swipe stream as a captured fixture: none was captured; asking by the terminal (ask_author): the author has only the glass.

About
: walleye-bootimage

---


<a id="2026-12-01-1800-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-01

Done
: walleye-keeper run 20, item walleye-touch-composed-boot-unattended: touch-composed booted from RAM, touch listed, F12 events with coordinates, way back worked; phone on Android slot b by adb, stock kept, nothing flashed. device.toml [kernels] test now lists touch-composed.

Considered
: next: walleye-touch-composed-guided-run with the author at the glass; modem-image-run (ready, no witness); tqftpserv at boot; fingerprint-spi-hwid. Class: an image added to [images] must also be in [kernels] test and have its SHA256SUMS line - the check-device-toml did not catch either.

---


<a id="2026-12-01-builder-guided-touch-readable"></a>
### The guided touch test readable at his pace

Entry date
: 2026-12-01

Done
: The guided test now sets Terminus 16x32 on tty1, starts on a touch anywhere (45 s, nothing asked before it), shows at most four words per ask with its corner drawn, starts each ask's 25 s clock when its text is up, shows PASS/FAIL and two or three words for 3 s and discards touches made meanwhile, and is announced by a prompt to his phone (answered ok) about 20 s before the first screen. Part lab/console-font (kbd, font-terminus) joins the pack's WITH and the root check. 643 crate tests pass; the procedure's dry run lists the call before the reader.

Considered
: Where the font could come from (Alpine's two packages, found by reading the index and packages); how to tell a stray touch (arrival stamps).

Rejected
: A countdown on the glass; a pushed font; a ramdisk font; draining by a hold-time rule (see the decision).

About
: walleye-bootimage

---


<a id="2026-12-01-builder-touch-composed-console-font"></a>
### Touch-composed root carries the console font

Entry date
: 2026-12-01

Done
: Packed the touch-composed root again with lab/console-font (kbd, font-terminus) by osfact 0.18.1 built from its release tag; two packs equal; root now holds usr/sbin/setfont and ter-v32n.psf.gz. boot.img sha256 unchanged, so device.toml's sha256 stays; its comment names the new rootfs and root.tar.gz. touch-composed-image.sh gained the font check (failed on the old pack first).

Considered
: Newest osfact (0.25.0): the same kernel parts and 0.18.1 give a boot.img equal to the declared one; a newer packer could change the root in other ways than the font.

Rejected
: A bump of osfact in the same change: it would mix two causes in one root; not asked.

About
: walleye-bootimage

---


<a id="2026-12-01-2000-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-01

Done
: walleye-keeper run 21, item walleye-touch-guided-rehearsal-unattended (partial): touch-composed ran 17/17 from RAM, way back worked; phone on Android slot b by adb, stock kept, nothing flashed. Keeper error: first run stopped at ask 11 on a non-plain answer; rerun ok. Open: passes without a witnessed touch; font not read.

Considered
: next: add a font read (setfont -v / fbcon) and a no-touch control to the guided procedure; then walleye-touch-composed-guided-run with the author; modem-image-run (ready).

---


<a id="2026-12-01-research-console-readable-rows"></a>
### Two rows for a readable console from the panel's own size

Entry date
: 2026-12-01

Done
: research-lead (console-readable-on-any-device): filed walleye-console-readable-read-today (needs phone: the check's first reading, and whether run 21's setfont applied) and walleye-console-readable-composed (needs phone, waits lab-tools' console-scale-step and osfact-part-console-readable), from docs decision 2026-12-01-console-scale-from-the-panels-own-size-at-boot. Nothing changed on the phone.

About
: walleye-bootimage

---


<a id="2026-12-01-2115-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-01

Done
: walleye-keeper run 22, item walleye-modem-image-run (done): modem-defconfig booted once from RAM, 26/26 steps; ipa bound, modem running at 23 s then DOG_HB crash at 40 s (as run 7); phone on Android slot b by adb, stock kept, nothing flashed. Item walleye-console-readable-read-today not run: its root has no modetest and osfact is not installed here (builder step: libdrm-tests in parts/lab/console-font.toml, repack). The lpoco lab watch ntfy count was not taken.

Considered
: next: builder adds libdrm-tests to parts/lab/console-font and repacks touch-composed, then console-readable-read-today; builder deletes the old modem image config; research the DOG_HB modem crash (firmware or rmtfs/tqftpserv ota files missing: tqftpserv failed to open mcfg.tmp, ota_firewall/ruleset); walleye-proven-list waits on the guided run

About
: walleye-bootimage

---


<a id="2026-12-01-builder-lists-proven-waits-on-the-docs-release"></a>
### Lists-proven waits on docs 0.21.0

Entry date
: 2026-12-01

Done
: Read the item: the proof is a refusal by ikb step --topic, which this base's pinned device layer (0.18.0) lacks; the record is in docs main (#1149) and in open release PR #768. Item re-filed as waiting on that release; nothing else changed.

Considered
: Writing [lists.proven] and re-judging steps now; copying step.sql from docs main into the base.

Rejected
: Both: the first without the record cannot be seen refused, the second is a hand edit of a laid file whose pin its mover moves.

About
: walleye-bootimage

---


<a id="2026-12-01-builder-ufs-topic-on-the-board"></a>
### The UFS part of parts-into-topics: topic/walleye-ufs, list ufs-on-board, overlay and fragment retired

Entry date
: 2026-12-01

Done
: topic/walleye-ufs @154117b633db (2 commits on the board topic: the UFS nodes on with reset-gpios 153, gpio-ranges 154, reserved 150-152, l26 always-on; defconfig OVERLAY_FS=y) pushed and read back with git ls-remote; upstream item walleye-ufs in docs (#1160); list ufs-on-board assembled as int/walleye/ufs-on-board/v7.3/1 (all four topics merged; local, no image names it yet); make qcom/msm8998-google-walleye.dtb with W=1 builds with only the board's own DSI warnings; tests/host/ufs-match-android.sh passes on the tag tree and its dtb (its l26 check read __symbols__, which a board dtb has none of: it failed first, now finds the rail by the host's vccq-supply phandle and fails on a dtb with always-on removed); ufs-off-image-selftest, image-recipe-selftest and check-device-toml pass. Deleted dt/msm8998-google-walleye-ufs-match.dtso, build/walleye-ufs-root.config, build/build-ufs-match.sh; device.toml, kernel/README.md and the gate selftest say retired. dtbs_check not run (no dt-validate on the lab machine): not known yet. Not booted.

Considered
: The dts commit in topic/ufs-match-android (decision 2026-12-01-walleye-ufs-board-half-is-its-own-topic-on-the-board).

Rejected
: An OPP table: the overlay had none and a table of the msm8998's clocks gives G1/G2, not G3.

About
: walleye-bootimage

---


<a id="2026-12-02-walleye-ufs-image"></a>
### The UFS image from the tag, built

Entry date
: 2026-12-01

Done
: Built the kernel (defconfig + walleye.config), dtb (wrapper, stubs, real gcc, DSI stub) and image ufs-on-board 7b401522 from tag ufs-on-board/1; declared with its recipe; ensure --rebuild equal; ufs-off-image refuses it, ufs-match-android passes.

Considered
: ufs-match as control: its header carries dyndbg words the manifest's command line lacks, so image check fails; nfc-defconfig as control gives the same bytes with the right command line.

Rejected
: Leaving the dyndbg command line: the recipe has no cmdline of its own, so it would differ from the manifest.

About
: walleye-bootimage

---


<a id="2026-12-01-docs-0-21-0-pin-item-read-back-done"></a>
### Docs 0.21.0 pin item read back done

Entry date
: 2026-12-01

Done
: Item walleye-device-layer-to-docs-0-21-0 was already carried out by #1731 (build: docs 0.21.0); read devicebase.toml, ikb help step and the tag v0.21.0 on main, marked the item done.

Rejected
: Running follow.sh again: the pin and generic files already equal 0.21.0, a second run could only restate them.

About
: walleye-bootimage

---


<a id="2026-12-01-builder-lists-proven-and-steps-rejudged"></a>
### The proven list and the steps re-judged

Entry date
: 2026-12-01

Done
: Wrote [lists.proven] (proven/1: board, watchdog, panel, mdss-reset, identity, touch; each known-good with run 21 and the tip merged into int/walleye/ufs-off-display-touch/v7.3/1). Re-judged the steps with ikb step --topic/--proven-on: touch-input, panel-lit and kernel-reaches-init done on proven/1; nine one-off-image steps back to unknown. Saw ikb refuse a topic off the list and an image in --proven-on.

Considered
: NFC in proven/1: it ran on its own image (runs 16, 18), not the composed one; it enters by kernel propose. Keeping the one-off steps done because their images once passed.

Rejected
: NFC in proven/1 (not measured on the composed base); keeping one-off-image steps done (decision 2026-12-01-bringup-on-the-composed-base: no one-off images). banner-on-console left: no kernel topic carries it yet.

About
: walleye-bootimage

---


<a id="2026-12-02-builder-proven-1-image"></a>
### The proven/1 image

Entry date
: 2026-12-01

Done
: Assembled int/walleye/proven/v7.3/1 from [lists.proven] (tree equal to the composed touch tag), built it with LOCALVERSION -proven-1, made dtb and ramdisk and packed twice equal with osfact 0.18.1, declared [images.proven-1], wrote tests/host/proven-1-image.sh (failing first).

Considered
: CONFIG_LOCALVERSION_AUTO off so the release ends in -proven-1: kept the commit in the release instead; the health glob reads the mark anywhere.

Rejected
: A recipe for the image: touch-composed has none, the osfact pack twice equal is its recipe. Re-running make without LOCALVERSION: it renamed the module folder (fixed in every step script).

About
: walleye-bootimage

---


<a id="2026-12-02-0130-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-02

Done
: walleye-keeper run 23, item walleye-proven-list (open, partial): proven/1 booted once from RAM, 10/10 steps, release -proven-1, drm up, touch bound by dmesg, 0 oops; phone on Android slot b, stock kept, nothing flashed. The three shell checks were not run on the phone.

Considered
: next: a procedure that runs the suite checks (kernel-from-proven-list, display-boot-clean, touch) in the proven-1 boot, then done; console-readable-read-today still waits on libdrm-tests in the console root

About
: walleye-bootimage

---


<a id="2026-12-02-builder-health-in-root"></a>
### walleye: the health suite in the osfact root

Entry date
: 2026-12-02

Done
: parts/lab/health.toml (walleye's composed-base and kernel-from-proven-list checks, health.env from [health]) with commons health/suite (osfact 0.26.4, lab-tools #701); tests/host/osfact-health-in-root.sh failing first, then passing, two packs equal; lpoco-health, lib, device checks, the service linked in default, composition file in the root.

Considered
: osfact 0.26.4 against the lab's pack: the old alpine-profile test still passes on it and boot.img stays ca7ad568.

Rejected
: A rootless static lpoco-health in the root (item walleye-install-rootfs-health-binary): the package from our repository is the decision's way. Inline copies of all 13 base checks: only the two the item names, until osfact takes a lab's check folder.

About
: walleye-bootimage

---


<a id="2026-12-02-builder-proven-1-root-with-health"></a>
### proven/1 carries the health root

Entry date
: 2026-12-02

Done
: tests/host/proven-1-image.sh extended (root holds lpoco-health, lib, service in default, composition, health.env; install-osfact pins 0.26.4; device.toml names the root sha), seen failing on the old pack, then proven-1 repacked on osfact 0.26.4 with health/suite and lab/health in ~/Projects/walleye-build/proven-1 (pack.sh), two packs equal; root.tar.gz 7b3ceda2, rootfs.img 7c3150d2, boot.img unchanged. The pin moved by hand in bin/install-osfact.sh (no mover ran).

Considered
: other tests naming 0.18.1 take OSFACT from the environment, so the pin default does not touch them

Rejected
: Packing a second image key for the health root: boot.img is byte-equal (the root is in rootfs/root.tar.gz), so proven-1 stays one image

About
: walleye-bootimage

---


<a id="2026-12-02-0400-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-02

Done
: walleye-keeper run 24, item walleye-proven-list (open, partial): proven/1 booted once from RAM, kernel-from-proven-list and display-boot-clean pass in it; phone on Android slot b, stock kept, nothing flashed. Procedure proven-1-health-on-the-pixel-2 landed (#1749, #1750).

Considered
: next: a touch check that runs on the phone (or the item's proof narrowed by the coordinator to the checks that exist); the root suite's report read after 150 s; console-readable-read-today still waits on libdrm-tests

About
: walleye-bootimage

---


<a id="2026-12-02-builder-touch-axes-health-check"></a>
### walleye: the touch axes are a health check

Entry date
: 2026-12-02

Done
: tests/health/base/touch-axes.sh written after its selftest failed (run 19's and run 21's input lists as fixtures); carried by parts/lab/health (osfact-health-in-root passes), proven-1's root repacked, third check of the proven-1-health procedure; the keeper's run is queued.

Considered
: Reading dmesg for the F12 line the decision names.

Rejected
: A dmesg F12 line: run 21's log has none, so no check could pass on it (research walleye-touch-axes-no-f12-line-axes-are-the-sign).

About
: walleye-bootimage

---


<a id="2026-12-02-0545-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-02

Done
: walleye-keeper run 25, item walleye-proven-1-health-run-touch-axes done: three checks pass on proven/1 in one boot, verdict pass; phone on Android slot b, stock kept, nothing flashed. Root's own suite had no report (rc-status absent, no /var/lib/lpoco-health): not known yet

Considered
: next: walleye-proven-list waits on the root's health service being in the root (builder) and on nfc/ufs/modem parts; no go was open on the item, none to close

---


<a id="2026-12-02-builder-proven-1-tag-published"></a>
### proven/1 tag published

Entry date
: 2026-12-02

Done
: lpoco bringup kernel publish int/walleye/proven/v7.3/1 pushed the tag (ls-remote read back: tag 84a58001, commit 20c66a9f, the commit proven-1 was built from); kernel/topics.toml proven entries now name run 25 beside run 21; device.toml comment no longer says unpublished/never booted.

Considered
: test_run as one string naming both research ids, since rhizoid reads it as opaque text. Side effect (programmer review): test_run is part of the tag recipe, so a re-run of rhizoid assemble proven would cut /2 with an identical tree; tag /1 records run 21 only.

Rejected
: Publishing before run 25: the coordinator held the tag until the checks passed in one boot

About
: walleye-bootimage

---


<a id="2026-12-02-walleye-builder-root-health-read"></a>
### walleye: why the root's health suite did not report in run 25

Entry date
: 2026-12-02

Done
: Read the proven-1 health procedure, device.toml's [images.proven-1], [install.root], [install.root_connection] and run 25's root.txt: the shell is the ramdisk's, the root is never pushed or entered. Recorded research walleye-proven-1-health-shell-is-the-ramdisks-root-never-entered; the item keeps its proof and now names the next step.

Considered
: Fixing the service first (candidates: OpenRC not started, health service not linked): the host test shows the root holds the service linked in default, so the service is not the suspect.

Rejected
: Editing the procedure unattended in this run: the choice between pushing the root in the health run and using osfact's install check is the item's design and needs its own failing-first test.

About
: walleye-bootimage

---


<a id="2026-12-02-walleye-builder-root-health-install-check"></a>
### walleye: the install check reads the root's health suite

Entry date
: 2026-12-02

Done
: device.toml [install] check: after test -e /sbin/init it waits up to 40 s per try for /var/lib/lpoco-health/latest.jsonl, prints rc-status -a, rc-service lpoco-health status, lpoco-health-boot.log and the report, ends in the report's existence test; check_wait 300. New test tests/host/osfact-root-health-read.sh (failing first, then pass); osfact-switch-root-plan.sh on the new capture; osfact-services-read.sh and osfact-neard-run.sh retired (they pinned the replaced check). Queued for the keeper: osfact install now with the proven/1 pack.

Considered
: Waiting by osfact's retry alone (check = test -s report && print): a root that never reports would leave no diagnostics in install.log.

Rejected
: The in-check wait is kept; the proven-1 procedure is not extended (decision 2026-12-02-walleye-root-suite-read-through-osfact-install).

About
: walleye-bootimage

---


<a id="2026-12-02-0700-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-02

Done
: walleye-keeper run 26, item walleye-root-health-suite-reports-on-the-phone done: osfact install now with the proven/1 pack; the root's own lpoco-health suite reported (UNHEALTHY, 14 of 41 failing: unproven parts, plus composed-base naming another kernel topic); rc-status read. Phone on Android slot b, stock kept, nothing flashed, adb device. No go was open on the item, none to close

Considered
: next: walleye-proven-1-root-names-the-wrong-kernel-topic (builder); walleye-proven-list waits on that and the nfc/ufs/modem parts

About
: walleye-bootimage

---


<a id="2026-12-02-walleye-builder-the-root-s-composition-names-the"></a>
### walleye-builder: the root's composition names the proven tag

Entry date
: 2026-12-02

Done
: Read where the root's kernel line comes from: osfact (lab-tools pack.rs add_composition) writes device.toml's [layer.kernel] tag into /usr/share/osfact/composition, and walleye's was topic/pmic-wdt-wake-in-suspend, so composed-base.sh (wants the tag to end in the running release's N) failed on proven/1 in run 26. Failing test first: tests/host/layer-kernel-tag-is-proven.sh (the tag must be the newest [images.proven-N] kernel_tag; in CI). The change: [layer.kernel] tag = int/walleye/proven/v7.3/1; lpoco-lab 0.59.21 reads device.toml. Item queued for a keeper run of the repacked root (needs phone). Not done by this change: lpoco-awake in the root, rmtfs and neard at boot (their own items).

Considered
: osfact taking the tag from the image's own kernel_tag (no change in walleye; a lab-tools row if the tag should move by itself with each proven tag - today the tag is bumped with the proven image, and the test refuses a stale one)

Rejected
: Loosening composed-base.sh to accept a topic tag: it would let a root name a kernel it does not run.

About
: walleye-bootimage

---


<a id="2026-12-02-walleye-builder-awake-has-no-openrc-form"></a>
### walleye: lpoco-awake has no OpenRC form to carry

Entry date
: 2026-12-02

Done
: Read lab-tools main: no commons part, no OpenRC script, check asks systemctl. Recorded research walleye-root-awake-has-no-openrc-form, item waits on lab-tools. Nothing repacked.

Considered
: A lab part lab/awake writing /etc/init.d/lpoco-awake (passes the wake-lock check only).

Rejected
: That lab part: builds beside the commons, leaves awake-service-active failing, and would have to be retired when lab-tools ships its own.

About
: walleye-bootimage

---


<a id="2026-12-02-walleye-builder-proven-1-root-names-the-tag"></a>
### walleye: proven/1's root names the proven tag

Entry date
: 2026-12-02

Done
: proven/1 repacked on osfact 0.26.4 (parts unchanged), two packs equal; the root's composition names int/walleye/proven/v7.3/1 (was topic/pmic-wdt-wake-in-suspend); rootfs.img 30353b1b, root.tar.gz 10a6b582, boot.img unchanged; device.toml's comment names them; layer-kernel-tag-is-proven, osfact-health-in-root, proven-1-image pass

Considered
: pack.sh named a builder worktree that is gone and rm -rf'd the old pack before failing on a missing lab-tools checkout: the pack is deterministic so the repack restored it; lab-tools osfact-v0.26.4 re-made as a worktree under AGENT_BUILD

Rejected
: waiting for lpoco-awake to repack once: lab-tools has no OpenRC form yet, the coordinator chose the tag repack alone

About
: walleye-bootimage

---


<a id="2026-12-02-walleye-builder-root-carries-awake"></a>
### walleye: the root carries lpoco-awake

Entry date
: 2026-12-02

Done
: tests/host/osfact-health-in-root.sh asks the root for /etc/init.d/lpoco-awake linked into the default runlevel; failing first on today's pack (service file there, not linked), then passing with the commons part health/awake in WITH (osfact 0.26.4 reads the part from lab-tools at tag osfact-v0.30.1; apk index has lpoco-health(-openrc) 0.59.24-r0). proven-1 repacked twice equal: boot.img unchanged, rootfs.img 22d30833, root.tar.gz a029f043 (device.toml comment). proven-1-image.sh and check-device-toml.sh pass.

Considered
: pinning osfact 0.30.1: a pin is the mover's to bump, and 0.26.4 reads the part, so not needed

Rejected
: a lab init script for lpoco-awake: would build beside the commons part

About
: walleye-bootimage

---


<a id="2026-12-02-research-lead-debian-beside-alpine"></a>
### Research lead: Debian beside Alpine for walleye

Entry date
: 2026-12-02

Done
: Docs row debian-as-walleye-base (decision 2026-12-02-walleye-debian-beside-alpine-first-on-a-measure in docs). Here: the failing test tests/host/osfact-debian-profile.sh (the Debian twin of osfact-alpine-profile.sh; fails today at step 1: parts/lab/usb-access.toml writes etc/conf.d/dnsmasq, a file only OpenRC reads); walleye-debian-root-deb-parts unblocked of the dropped walleye-install-rootfs-debian-min and re-ranked 15 -> 14 behind the new walleye-usb-access-base-neutral (13); walleye-debian-root-boots-and-reports queued for the keeper after it. The phone was not touched.

Rejected
: Putting the Debian items after the UFS stage and the modem (the graph's order): they are build-lane work that does not hold the phone, and the OpenRC-only forms we keep adding cost more each week they wait.

About
: walleye-bootimage

---


<a id="2026-12-02-1000-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-02

Done
: walleye-keeper run 27: osfact install now with the proven/1 pack (awake root): awake-service-active passes, awake-wakelock-held fails (no /sys/power/wake_lock in the kernel), composed-base fails (release vs int/walleye/proven/v7.3/1), 13 of 41 failing. Phone on Android slot b, stock kept, nothing flashed, adb device. No go on the item to close.

Considered
: next: walleye-root-carries-lpoco-awake needs CONFIG_PM_WAKELOCKS in the proven kernel (or the awake check reading what the kernel has); walleye-proven-1-root-names-the-wrong-kernel-topic: composed-base compares release string to a tag name

About
: walleye-bootimage

---


<a id="2026-12-02-walleye-builder-proven-2-image"></a>
### walleye: proven/2 image built and its tag published

Entry date
: 2026-12-02

Done
: tests/host/proven-2-image.sh first; topic/walleye-pm-wakelocks and the upstream-item row (docs #1201); proven/2 assembled, built, packed twice equal, declared as [images.proven-2], [layer.kernel] tag moved to /2, tag published.

Considered
: the wakelocks commit on its own topic on v7.3 rather than on the board topic, so the proven entries' tested commits stay valid; the release mark in the config rather than an exported LOCALVERSION

Rejected
: moving the board topic's tip (invalidates six tested commits); reading the scm suffix in the check (the check's contract is a release ending in the mark)

About
: walleye-bootimage

---


<a id="2026-12-02-1200-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-02

Done
: walleye-keeper run 28: osfact install now with the proven/2 pack: release 7.3.0-proven-2 passes kernel-from-proven-list, /sys/power/wake_lock exists, but the pack has no lpoco-awake (awake-wakelock-held, awake-service-active fail) and composed-base skips (no composed_kernel_mark in [health]); 14 of 41 failing. Phone on Android slot b, stock kept, nothing flashed, adb device. No go open on the item to close.

Considered
: next: builder repacks proven-2 with health/awake in --with and declares [health] composed_kernel_mark; then one keeper root run

About
: walleye-bootimage

---


<a id="2026-12-02-walleye-builder-proven-2-repack"></a>
### walleye: proven/2 repacked from one parts list, with awake, console/readable and the mark

Entry date
: 2026-12-02

Done
: Test first: tests/host/proven-parts-one-list.sh failed on the run-28 pack (lab/console-font, no health/awake). Then osfact_proven_with in tests/host/osfact-pack-env.sh, device.toml composed_kernel_mark (schema pin lpoco-lab-v0.59.25), parts/lab/health.toml without composed-base and with COMPOSED_KERNEL_MARK, composed-base.sh and its selftest removed, parts/lab/console-font.toml retired, proven-2/pack.sh sourcing the list; osfact 0.26.4 on lab-tools tag osfact-v0.30.2 packed twice equal (rootfs.img 12cb9b40, root.tar.gz 3cf1265f). Passing: proven-parts-one-list, proven-2-image, osfact-health-in-root, osfact-alpine-profile, osfact-root-health-read, osfact-switch-root-plan, layer-kernel-tag-is-proven. osfact-debian-profile still fails its step 1 (usb-access writes etc/conf.d/dnsmasq: its own item walleye-usb-access-base-neutral).

Considered
: A [proven] table in device.toml (lpoco-lab 0.59.25 refuses it); the lab-tools part rename bump (walleye-lab-tools-part-rename) is not needed for this schema pin move.

Rejected
: Keeping the list typed in pack.sh; a Python or Rust tool for a list of eight words.

About
: walleye-bootimage

---


<a id="2026-12-02-1300-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-02

Done
: walleye-keeper run 29: osfact install now with the repacked proven/2 pack: awake-wakelock-held, awake-service-active, console-readable pass; composed-base fails (9 parts the base counts unproven, one allowed); root-has-room cannot size the tmpfs root; 12 of 39 failing. Phone on Android slot b, stock kept, nothing flashed, adb device. Item left in-progress: its proof half met (wakelock), composed-base not.

Considered
: next: coordinator decides how composed-base meets the proven list (prove parts one by one, or the check reads the list); root-has-room on a tmpfs root is a lab-tools gap

About
: walleye-bootimage

---


<a id="2026-12-02-walleye-builder-proven-parts-runs-gap"></a>
### walleye: no way for a device to name a commons part's run

Entry date
: 2026-12-02

Done
: Read where osfact takes a part's RUN (the part's own proven key); recorded that three of the five proven parts are lab-tools' commons parts that walleye cannot give a run; stopped the item at that gap.

Considered
: Naming run 26 on walleye's own parts and dropping nfc/modem now: the root would still count three unproven (over one), so a repack would change image bytes and still fail composed-base.

Rejected
: A walleye copy of the commons parts to carry proven (osfact refuses a part in two trees); a [proven] table in device.toml (refused by lpoco-lab).

About
: walleye-bootimage

---


<a id="2026-12-02-walleye-builder-root-connection-declared"></a>
### walleye: the osfact root is a named connection, suite cannot name it yet

Entry date
: 2026-12-02

Done
: Declared [connections.root] in device.toml (ssh, key login, the test-image key, root, 172.16.43.1); lpoco lab manifest check and bin/check-device-toml.sh read it (v0.59.25 pinned, v0.59.27 newest).

Considered
: Reading how suite/health/watch choose a connection: devlab's --connection exists on 'phone' only.

Rejected
: Switching the default [connection] to ssh+key: the ramdisk images answer telnet there. Landing the item as done: its third proof part (no 'not applicable') cannot be met without lab-tools.

About
: walleye-bootimage

---


<a id="2026-12-02-osfact-version-in-one-place"></a>
### osfact version in one place

Entry date
: 2026-12-02

Done
: Tag name removed from tests/host/osfact-health-in-root.sh, osfact-root-health-read.sh and the root-health-plan research README (they name the pin's file); proven-1/2-image.sh accept a pin of 0.26.4 or later instead of exactly it.

Considered
: Reading the version into the tests from install-osfact.sh (not needed: they only name it in comments and the lower bound).

Rejected
: Leaving the exact-equals checks: they would fail the moment rhizoid bumps to 0.31.0.

About
: walleye-bootimage

---


<a id="2026-12-02-walleye-touch-words-drawn-large"></a>
### Guided touch test words drawn on the framebuffer

Entry date
: 2026-12-02

Done
: Built touch_words.rs (font, layout, frame, gzip/base64 commands), screens became Screen{text,mark}, FbGlass replaces TtyGlass, font setting removed; host tests measure the picture. Programmer review fixed: 800-char chunks (ash line limit seen at 1000), GLASS-OK check on every command, width must equal the panel.

Considered
: Streaming raw 8 MB over the line shell; a phone-side drawer binary in the ramdisk; flate2 vs own deflate.

Rejected
: Bigger console font (1.8 mm at best); raw frame (too big); phone-side drawer (an image change for a text job).

About
: walleye-bootimage

---


<a id="2026-12-02-1830-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-02

Done
: walleye-keeper runs 30 and 31, guided touch on proven-2 (item walleye-touch-guided-words-on-the-glass). Run 30 (18:25, no go open): boots, shell and Synaptics listed; the author's ok came by ntfy 166 s after the ask, the window was gone, the glass never drawn; his photo shows the kernel log only. Run 31 (18:49, his go via the Top, his ok written into the answer file as author, via Top): all 17 steps pass, every screen drawn (GLASS-OK), five asks pass on his touches, 293 EV_ABS events; the go is used by run 31. images-proven-2 lacked its SHA256SUMS line; written from the file (equal to device.toml and the builder's pack record). Item marked witness person, in-progress. Phone on Android slot b, stock kept, nothing flashed, adb device, idle-android passes, battery 4373 mV. Suite not read: no login.

Considered
: next: the author's words on run 31 (read the words? picture clean?) recorded as his witness; the coordinator decides the kmsg part of the proof (a procedure step, or his witness); walleye-check-device-toml-new-image-complete met its class a second time; for the next attended ask: the ok must arrive within about 60 s - the relay through the Top is too slow, the answer file written at the ask's opening worked

Rejected
: Skipping the ask or drawing the glass with nobody there: the proof is the author reading it. Calling the item done on the five passes: the kmsg part is not measured.

About
: walleye-bootimage

---


<a id="2026-12-02-walleye-builder-proven-parts-name-their-runs"></a>
### walleye: proven parts name their runs from device.toml

Entry date
: 2026-12-03

Done
: 2026-12-02, test first: tests/host/proven-parts-one-list.sh (now 'part NAME RUN' for the six parts) failed on the run-29 pack (nine parts, no runs). Then device.toml's [[composition]] (core, lab/usb-access, health/suite, lab/health: 26; health/awake, console/readable: 29), the pack env's osfact_proven_with removed (WITH=nfc,modem only for host tests that read those files), the schema line to lpoco-lab-v0.59.28 (0.59.25 refuses the table), proven/2's root repacked twice equal (rootfs e2cf1974, root.tar.gz a5b24525). 2026-12-03: the branch made one commit and rebased on main after rhizoid's osfact 0.31.0 (#1808); main's pin checks in proven-1-image and proven-2-image kept as main has them. On the rebased branch proven-parts-one-list, proven-2-image, osfact-alpine-profile, osfact-switch-root-plan, osfact-health-in-root, osfact-root-health-read, layer-kernel-tag-is-proven and check-device-toml pass. A fresh pack differs from the kept one only by the lpoco-health apk (0.59.28 to 0.59.31): the kept pack stays the named one. Left for the keeper: one root run showing composed-base pass.

Considered
: Repacking with today's lpoco-health and naming the new hashes.

Rejected
: That repack: the item asks for one repack, the kept one is built twice equal and passes its tests, and a root that changes with each lpoco-health release is its own gap (no pinned version in the pack), named to the coordinator. tests/host/osfact-install-from-android.sh is not touched here.

About
: walleye-bootimage

---


<a id="2026-12-03-0445-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-03

Done
: walleye-keeper run 32, item walleye-proven-parts-name-their-runs: osfact 0.31.0 install now with the kept proven/2 pack from RAM; composed-base, awake-wakelock-held, awake-service-active, console-readable and kernel-from-proven-list pass; 10 of 39 failing (unproven parts and root-has-room on tmpfs); item done. Phone on Android slot b, stock kept, nothing flashed, adb device, battery 4346 mV. Suite not read: no login.

Considered
: next: walleye-proven-2-release-mark-and-wakelocks is unblocked (its proof - composed-base and awake-wakelock-held on proven-2 - is what run 32 shows; the coordinator or next keeper marks it and the topic known-good); root-has-room on a tmpfs root stays a lab-tools gap; no bring-up step claimed for run 32

About
: walleye-bootimage

---


<a id="2026-12-03-walleye-builder-pm-wakelocks-known-good"></a>
### walleye: the wakelocks topic is known-good on proven/2

Entry date
: 2026-12-03

Done
: kernel/topics.toml: topic/walleye-pm-wakelocks known-good, test_run walleye-proven-2-root-run-32-composed-base-passes, tested_commit 4785a68ed620 (its tip, an ancestor of int/walleye/proven/v7.3/2). tests/host/proven-2-image.sh wants seven tested commits in tag /2 (seen failing at 6, then pass); proven-1-image.sh counts the six that are in tag /1 (seen failing on the seventh, then pass). Item walleye-proven-2-release-mark-and-wakelocks done.

Considered
: Asked rhizoid through lpoco bringup kernel assemble proven with the edited list: it made a local tag /3 (a state change counts as a new recipe) whose tree equals tag /2's (4946cfc5c857); ended with rhizoid assemble --done and the local tag deleted, never pushed. Seen: the next assemble of proven makes /3 with an equal tree; and kernel propose cannot record a tag that assemble made and the keeper already booted - both are lab-tools/rhizoid gaps, named in the report.

Rejected
: kernel propose (decision 2026-12-03-walleye-a-tag-booted-before-its-record-is-written-known-good-by-hand).

About
: walleye-bootimage

---


<a id="2026-12-03-walleye-builder-images-complete-check"></a>
### walleye: a declared image is complete before a run needs it

Entry date
: 2026-12-03

Done
: tools/walleye-images-complete with 17 tests on captured text (device.toml before PR 1701 is refused naming touch-composed; the real SHA256SUMS of proven-2 and touch-composed for the equal, lacking and differing lines), in CI (job images-complete) and make land-check. procedures/steps host.rs asks its sums_line (676 tests pass). In ~/Projects/walleye-build eight lines written from the files, each equal to device.toml: images-modem/SHA256SUMS-modem (the stale line kept as sums-modem.before-2026-12-03.txt), images-rootfs/SHA256SUMS (five), images-display-panel-series/SHA256SUMS (the unstubbed f43d8bd5), images-osfact-display-nfc/SHA256SUMS. On the lab all 72 images pass. Programmer review: no blocker; its findings 1-5, 7-9, 12 fixed (only image/control name an image, a named image's excuse refused, a test name without an image refused, sorted and strict sums_line, tests on a snapshot of the manifest).

Considered
: wdt2-warm (and wdt2-hard, named only as its control) is named by no procedure and not in [kernels] test: excused as 'not known yet why', for the lane to list or retire.

Rejected
: A shared small crate for sums_line: the steps crate depends on the tool's library by path instead; two crates for one function.

About
: walleye-bootimage

---


<a id="2026-12-03-walleye-builder-images-declare-their-hold"></a>
### walleye: an image declares the hold its init has

Entry date
: 2026-12-03

Done
: Read lpoco-attended 0.47.27's hold_before_ask and the three inits; wrote reboot_hold.rs (petter loop read from the init, device.toml held to it), declared window and hold on the three init-wdt1 images, removed pmic.rs's touch /tmp/hold, moved the guided touch test's call before the phone leaves Android and said 60 s to the first screen (run 30's log: 12 s to fastboot, 27 s boot to the last check, then the reader). Programmer review: no correctness finding; two stale lines in touch.rs reworded.

Considered
: Where the call goes: in fastboot (no group open, so no way back runs on a no) or still on Android (nothing to undo) - Android.

Rejected
: Rebuilding the proven images for a hold line (see the decision).

About
: walleye-bootimage

---


<a id="2026-12-03-walleye-builder-console-root-with-modetest"></a>
### walleye: the proven root's modetest is checked; touch-composed is not repacked

Entry date
: 2026-12-03

Done
: Item walleye-console-root-with-modetest found overtaken: parts/lab/console-font is retired, the proven/2 root holds modetest through console/readable and run 32 read the panel's mm. Added check 5c to tests/host/proven-2-image.sh (passes on the kept pack a5b24525; the same line fails on touch-composed's root list), brought device.toml's proven-2 and touch-composed comments to run 32. No image built, no checksum moved.

Considered
: Repacking touch-composed as the item's title says

Rejected
: The repack: today's pack would name the proven/2 kernel in a root booted by another kernel, for a reading already taken on the proven root (decision 2026-12-03-walleye-console-read-is-on-the-proven-root-touch-composed-not-repacked)

About
: walleye-bootimage

---


<a id="2026-12-03-walleye-builder-usb-access-dnsmasq-own-user"></a>
### walleye: lab/usb-access leaves dnsmasq its own user

Entry date
: 2026-12-03

Done
: Test first: tests/host/osfact-alpine-profile.sh now reads the packed root - the dnsmasq user and group, no user= or group= in etc/dnsmasq.conf or etc/conf.d/dnsmasq - and failed on 'user=root' (osfact 0.31.0, lab-tools at osfact-v0.31.0, BUILT proven-2/parts). Then parts/lab/usb-access.toml drops user=root and its etc/conf.d/dnsmasq file (user=root, group=root); the test passes, two packs equal (root.tar.gz 1ee03904), the root's passwd has dnsmasq:x:102:103 from the package's script. Read in proven/2's root a5b24525: Alpine's dnsmasq binary holds the default user 'dnsmasq' (no 'nobody'), and /etc/init.d/dnsmasq gives the lease file to ${user:=dnsmasq}:${group:=dnsmasq}. No part has a [[link_list]] and osfact 0.31.0's part schema has none, so osfact refuses one itself. tests/host/osfact-debian-profile.sh passes its step (1); past it the pack stops on the lab host at 'mmdebstrap: No such file or directory': not known yet. No image was repacked: the kept proven/2 pack still holds user=root until the next repack. Left for the keeper: a root run of an image repacked with this part - the host reaches the root over usb0 by its lease and dnsmasq runs as dnsmasq.

Considered
: Dropping only user=root from dnsmasq.conf, as the item's note names; repacking proven/2 now.

Rejected
: Only user=root: the conf.d file would keep the lease file root-owned (checkpath -o root:root) under a daemon that drops to dnsmasq - one half of the glue left. A repack now: a new declared image is the coordinator's to order, and the kept pack is the one run 32 proved.

About
: walleye-bootimage

---


<a id="2026-12-03-walleye-builder-q6afe-fix-stops-at-assemble"></a>
### walleye: the q6afe fix is already carried; proven/3 stops at the assemble's record check

Entry date
: 2026-12-03

Done
: Took the first ready row. Read stable's 4322459cc7a1 from git.kernel.org (kept with its sha256) and found it patch-id-equal to topic/q6afe-clk-vote-packett's commit. Added the topic to [lists.proven] as trying and ran lpoco bringup kernel assemble proven: refused before rhizoid, with docs as records (1 missing) and with the lab (7 missing). Took the list edit back; recorded the finding and set the item waiting.

Considered
: Moving the proven base to v7.3.4 (one change for all topics, every stable fix): the graph's releases are mainline tags and the fork holds no stable tag, and it re-proves every part under a new tag line - a decision for orchestration and the lane, named in the report.

Rejected
: Running rhizoid assemble without lpoco's record check, a tad stand-in answering from both bases, or a second q6afe row in docs: each bends around the gap (practice 26), and the second makes two homes for one row.

About
: walleye-bootimage

---


<a id="2026-12-03-walleye-the-guided-touch-test-measures-that-its"></a>
### walleye: the guided touch test measures that its picture owns the glass

Entry date
: 2026-12-03

Done
: Item walleye-touch-guided-picture-owns-the-glass, host part: new procedures/steps/src/touch_glass.rs (FbGlass moved out of touch.rs, over a Line trait): the framebuffer console unbound by its vtconsole bind after the clear and before the first frame, a kernel log line after each draw, the framebuffer hashed on the phone and compared with the frame sent; glass.txt saved beside guided.txt. Tests on the lines a phone printed (fixtures/vtconsole-display-run-20261119.txt, lines 1-3 of the 20261119-222155 display run's stripes.log) and on a stand-in glass that decodes the frame and lets a bound console draw over it. The walkthrough test failed first (no glass.txt). Programmer review: seven findings; fixed the closing screen's unchecked read-back, the unrecorded failed read-back, the untested failure path of glass.txt, a comment against its code, the stand-in's own copy of the staging path; /proc/consoles is now recorded so an equal read-back is read with whether a log line draws at all.

Considered
: A settle between the log line and the hash (review finding 4): it would cost about a second a screen of the reader's window; left as a named limit in the module's header and the item's note.

Rejected
: KD_GRAPHICS, the bytes over the cable, a person's look: decision 2026-12-03-the-guided-touch-test-lets-the-framebuffer.

About
: walleye-bootimage

---


<a id="2026-12-03-1315-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-03

Done
: walleye-keeper run 33, item walleye-touch-guided-picture-owns-the-glass (attended, the author at the phone, go used by run 33): guided touch on proven-2 from RAM, all 17 steps pass; glass.txt: frame buffer console bind = 0 after the unbind, kernel log on the terminals, 12 of 12 screens read back equal; guided.txt five passes; the author: 'done, all 5 passed' (research walleye-touch-guided-run-33-picture-owns-the-glass). Items picture-owns-the-glass and words-on-the-glass done; step touch-input claimed on run 33. Phone on Android slot b, stock kept, nothing flashed, adb device, battery 4385 mV. Suite not read: no login.

Considered
: next: ready queue after this run: none - every other item waits (tad q ready --for keeper --show skipped); whether console text shared the glass by eye is not in the author's word (measured: none); review points (3) setfont/ter-v32n demands and (4) events.txt fixtures stay open, a builder's

About
: walleye-bootimage

---


<a id="2026-12-03-walleye-builder-modem-part-retired"></a>
### walleye: the modem part retires its fragment, dts, old image and list

Entry date
: 2026-12-03

Done
: Item walleye-parts-into-topics, the modem part: removed build/walleye-modem.config, dt/msm8998-google-walleye-modem.dts, [kernel_builds.walleye-ufs-off-modem], [images.modem], the list ufs-off-modem and parts/modem.toml's kernel config; the modem boot and its rehearsal declare modem-defconfig (dry run walks 'boot modem-defconfig once', WALLEYE_BOOT_IMAGE=modem is refused before any step), which now declares the 180 s window. kernel-modem-mss.sh and kernel-modem-ipa.sh judge the fragment-free config (no fragment names the drivers; a built config reads them =m, what they need =y); selftests start from the captured built config of the image run 22 booted; both pass on the v7.3 tree. 690 unit tests, attended check, images-complete, sources, make check pass. Programmer review: no broken dependency; its message, fixture-use, sources and CI-name findings fixed in the change.

Considered
: Keeping [images.modem] as history as NFC's old image was kept; deleting the two config checks with the fragment; a Rust rewrite of the checks.

Rejected
: All three, in decision 2026-12-03-walleye-modem-config-checks-read-defconfig-modules. Not touched: the old image file and tars in ~/Projects/walleye-build/images-modem, the pushed int/ tag, the Kconfig fixtures' first lines (captured history).

About
: walleye-bootimage

---


<a id="2026-12-03-walleye-builder-touch-part-retired"></a>
### walleye: the touch part retires its config lines and the z20 script

Entry date
: 2026-12-03

Done
: Item walleye-parts-into-topics, the touch part. Read first what still carries touch on main 6b0f12a9: no dt/ touch variant or overlay exists; the fragment build/walleye.config had three CONFIG_RMI4_*=y lines; the old board file dt/msm8998-google-walleye.dts has the touch block. Test first: tests/host/kernel-touch-f12.sh now refuses any build/*.config that names an RMI4 symbol (set or unset) and was seen failing on the fragment (CONFIG_RMI4_CORE=y); its selftest takes tag /2's captured RMI4 lines (tests/fixtures/kernel-text/touch-defconfig-2-rmi4.txt, from ~/Projects/walleye-build/touch-defconfig/kernel.config, sha256 5806809f) as the good case and adds three fragment cases. Then: the three lines and their comment gone from build/walleye.config (sha256 695954ce -> 290d91ba; its non-comment lines equal walleye-without-rmi4.config's, 1c2583a8), RMI4_CORE, RMI4_I2C, RMI4_F12 gone from build-kernel.sh's built-in list, build/build-z20.sh retired (its check wanted RMI4_I2C=y; [images.z20] stays a seed by sha256), build/README.md and device.toml say so. Checked: the five fragment selftests pass, kernel-touch-f12.sh passes on the lab's built config, shellcheck, walleye-sources (151 sourced, 0 refused), walleye-images-complete (142 readings). The kernels and the config pinned to 695954ce are in the Nix store by hash. Kernel clone: int/walleye/ufs-off-modem-part/v7.3/1 published with lpoco bringup kernel publish (ls-remote reads cfab9228, the local tag's commit) and its worktree ended; the worktree of int/walleye/ufs-off-touch/v7.3/1 (no image names /1) ended with rhizoid assemble --done --force after its three untracked dts files were compared equal to research/walleye-bootimage/2026-12-02-touch-image/ (the modem-part's three to 2026-12-01-modem-image/); 9.1 GB each. Filed walleye-old-board-file-retires; walleye-parts-into-topics now waits on the UFS run.

Considered
: Whether the pinned kernel builds lose their config when the file changes: lpoco-bringup finds a config by sha256 in the store, the cache or the seed folder; config-695954ce3402 and the four kernels are in the store, and the earlier pin 5424de9b stands the same way. The check stays a shell script beside its selftest and the modem checks it copies (one grep over the fragments); a Rust check for the fragment rules of all parts would be one tool for touch, modem, ipa, pd-mapper and slpi - not started here.

Rejected
: Deleting the touch block of the old board file now (decision 2026-12-03-walleye-touch-part-retires-its-config-lines-the-old-board-file-goes-whole). A kernel rebuild to read the merged config back: the inputs equal the proven kernels' and their built config is captured.

About
: walleye-bootimage

---


<a id="2026-12-03-walleye-builder-charger-fg-checks"></a>
### walleye: the charger and fuel gauge checks are suite checks; neither part is on the base yet

Entry date
: 2026-12-03

Done
: tests/health/base/charger-online.sh and battery-capacity.sh (component battery) read /sys/class/power_supply on the phone; their host selftests (seen failing first, the checks absent) make roots from the supplies our kernel printed (ufs-root, fg1 captures) and Android's, 8 and 19 cases, in CI. The item's second half was read, not run: research walleye-charger-fg-not-on-the-base-yet. The item stays open.

Considered
: Reading the kernel log for probe faults as the host checks do: the fault lines are typed, never printed by our phone (charger-typed-selftest), and a failed probe already shows as no supply. Comparing voltage_now with a second reading: the phone has none of its own, so the bound is the cell's design limits from the board dts, widened by the host check's 100 mV.

Rejected
: Adding the two checks to parts/lab/health.toml now: it changes the proven root's content while both would fail there by source; a part's check enters the root with the part (decision point 1: the root is the proven parts plus the part's own). Running kernel propose to see the refusal: it cuts a tag when not refused, and the topic alone proves nothing. Rust for the checks: the suite's device checks are POSIX sh files the phone's runner sources (tests/health/README.md), the item's proof names .sh.

About
: walleye-bootimage

---


<a id="2026-12-03-walleye-builder-proven-3-built"></a>
### walleye: proven/3 is built with the q6afe fix; a keeper root run is left

Entry date
: 2026-12-03

Done
: Pin first: bin/install-bringup.sh 0.59.32 to 0.59.38 as this change's first commit (the item's note allows it; the mover's open PR 1826 stops at 0.59.33). topic/q6afe-clk-vote-packett added to [lists.proven] as trying; kernel assemble proven with --records docs:lab cut int/walleye/proven/v7.3/3; test first (tests/host/proven-3-image.sh failed: no [images.proven-3]); kernel, ramdisk and root built as proven/2 (research/walleye-bootimage/2026-12-03-proven-3: build-kernel, ramdisk-steps, pack, sums, composition); [images.proven-3], [kernels] test, [layer.kernel] tag /3, reboot_hold::INITS; images-proven-3/SHA256SUMS written; the tag published and read back. All proven host tests, bin/attended check and make land-check pass. The item goes to the phone queue for composed-base.

Considered
: Writing the image check in Rust (the builder card: a check with logic is Rust); making proven-2-image.sh's count of tested commits open-ended now; an init with the /tmp/hold in proven-3's ramdisk.

Rejected
: The Rust check: the item names tests/host/proven-3-image.sh and it is proven-2's check with one added reading (the patch-id), so a second form of the same check beside it was not started - the shell checks of the proven images moving to one Rust tool is its own item, named to the coordinator. proven-2-image.sh is left as main has it until the q6afe entry gets a tested_commit (named in the item's note). The hold: decision 2026-12-03-walleye-a-hold-is-declared-only-where-the-init-has-it - the item asks for proven/2's build with one kernel change.

About
: walleye-bootimage

---


<a id="2026-12-03-2030-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-03

Done
: walleye-keeper run 34, item walleye-kernel-takes-q6afe-clk-vote-fix: osfact 0.31.0 install now with the kept proven/3 pack from RAM; release 7.3.0-proven-3, composed-base pass on int/walleye/proven/v7.3/3, kernel-from-proven-list, both awake checks and console-readable pass; 10 of 39 failing (unproven parts and root-has-room on tmpfs). The same run read dnsmasq as user dnsmasq on the root: item walleye-usb-access-drops-dnsmasq-user-root done too (research walleye-proven-3-root-run-34-composed-base-passes). Phone on Android slot b, stock kept, nothing flashed, adb device, battery 4378 mV, idle-android pass. Suite not read: no login. No go was open on either item, none to close; no bring-up step claimed.

Considered
: next: a builder's - the q6afe entry of [lists.proven] written known-good with run 34 (tested_commit 355b7ba00fde), tests/host/proven-2-image.sh retired or reading its own seven, the [images.proven-3] comment no longer 'not booted'; not known yet: whether the root's dnsmasq serves a new lease (the host kept the ramdisk's), and why rc-status reads the lpoco-health one-shot as crashed (run 32 too)

About
: walleye-bootimage

---


<a id="2026-12-03-walleye-q6afe-known-good-run-34"></a>
### q6afe topic known-good by run 34; the proven checks count per tag

Entry date
: 2026-12-03

Done
: kernel/topics.toml: the q6afe entry of [lists.proven] known-good, test_run walleye-proven-3-root-run-34-composed-base-passes, tested_commit 355b7ba00fde. proven-3-image.sh wants exactly 8 (failing first at 7); proven-2-image.sh counts the seven in tag /2, any other tested_commit must be in the list's newest tag; both fail on a made-up commit. device.toml [images.proven-3] comment: booted by run 34. proven-1, -2, -3 pass on the lab host.

Considered
: kernel propose for the entry: the tag /3 was assembled and booted before its record, the case of decision 2026-12-03-walleye-a-tag-booted-before-its-record-is-written-known-good-by-hand.

Rejected
: proven-2 pinning a list of seven commit ids of its own: a second copy of topics.toml. Rewriting the checks as the one Rust tool here: that is item walleye-proven-image-checks-one-tool, its own change.

About
: walleye-bootimage

---


<a id="2026-12-03-walleye-builder-proven-4-ufs-on-the-base"></a>
### walleye: proven/4 is built - UFS composed onto the proven base, the one unproven part

Entry date
: 2026-12-03

Done
: Item walleye-ufs-composed-on-proven-image. Added topic/ufs-match-android and topic/walleye-ufs to [lists.proven] as trying; the assemble stopped on a conflict of the board half with the panel and touch topics; remade topic/walleye-ufs as one block (f8202bcac426, same compiled device tree, old tip archived and both pushed), assembled int/walleye/proven/v7.3/4, built the kernel (7.3.0-proven-4), the dtb and the ramdisk by proven/3's steps, packed the root with the new part ufs (twice equal), declared [images.proven-4] and moved [layer.kernel] to /4, wrote tools/walleye-proven-image (11 checks, seen failing first on a tag without the driver topic and on proven-3's folder), wrote and rehearsed step 1's plan, published the tag. Research walleye-proven-4-ufs-image-built, decision 2026-12-03-walleye-ufs-joins-the-proven-list-as-trying-its-board-half-one-block. Left for the keeper: step 1 under the stage go (item walleye-ufs-on-the-base-stage-go) with research/walleye-bootimage/2026-12-03-proven-4/install-step-1.toml. Left for the lane: the three gaps the research names.

About
: walleye-bootimage

---


<a id="2026-12-03-2345-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-03

Done
: walleye-keeper run 35, item walleye-ufs-on-the-base-stage-go, STEP 1 under the author's go (used by run 35, go closed): osfact 0.31.0 install now with proven-4 from RAM, UFS on and read only. The root's suite reported: ufs-sustained-read (64/256/1024 MiB, rc=0), composed-base on int/walleye/proven/v7.3/4 and every proven check pass; 10 of 40 failing (unproven parts, root-has-room on tmpfs). Boot chain read back from Android equal to 2026-11-27's (32 partitions). Step storage-readonly claimed done (research walleye-proven-4-run-35-ufs-reads-on-the-composed-base). Phone on Android slot b, stock kept, nothing flashed, adb device (unrooted again), idle-android pass. Suite not read on Android: no login.

Considered
: next: step 2 (our root onto the spare slot by procedures/rw-write-on-the-pixel-2.rs) is the lane's to prepare and needs a new go - none is open; a builder's: the two UFS topics of [lists.proven] written known-good with run 35. Not known yet: why the suite's report comes only at about 150 s of uptime, 21 s before the init's restart at 180 s (the plan's check hit osfact's 60 s ssh limit twice before it passed); the link's gear under load on this base; whether the root's dnsmasq serves a new lease (walleye-root-dnsmasq-serves-a-lease: the plan does not drop the host's lease).

About
: walleye-bootimage

---


<a id="2026-12-04-walleye-builder-suite-late-by-the-120-s-settle"></a>
### walleye: the suite reports late by the service's 120 s settle; setting it waits on lab-tools

Entry date
: 2026-12-04

Done
: Read why run 35's suite reported at about 150 s: lpoco-health after-boot's default 120 s settle from about 30 s of uptime (research walleye-suite-reports-late-by-the-services-120-s-settle, with the budget: settle 30 s gives a report at about 82 s). The item stays open, waiting on lab-tools for a device-declared settle; nothing in the root or device.toml changed, no image repacked.

Considered
: Setting LPOCO_HEALTH_SETTLE in etc/conf.d/lpoco-health from parts/lab/health.toml, as lab-tools' own OpenRC test does.

Rejected
: The conf.d file: only OpenRC reads it, osfact check refuses it for a systemd distribution and tests/host/osfact-debian-profile.sh step (1) fails on it - a bend around a gap in what a device can declare (practice 26). A budget test landed now: it would read a declaration that does not exist yet.

About
: walleye-bootimage

---


<a id="2026-12-04-walleye-builder-lease-petter"></a>
### walleye: the lease's petter is built and proven across the hand-over on the host; no image carries it yet

Entry date
: 2026-12-04

Done
: Item walleye-ram-boot-held-by-a-host-lease, first piece. Looked around: init-late's /tmp/hold, lpoco-attended's self_reboot_hold (one send before an ask), osfact's install plan (no renewal), lab-tools has no petter. A QEMU probe showed the init's petter subshell is stranded in the emptied ramdisk after switch_root (research walleye-petter-is-stranded-after-switch-root). Built tools/walleye-petter: the rule in lib.rs (13 tests, the first ten seen failing first), the phone's side in phone.rs, the entry reads like the beat; tests/handover.rs runs it in QEMU across the lab's real walleye-switch-root and walleye-handover in six cases - no lease (falls back at the window, 8 s), renewed then quiet (held past the window, falls back when the last deadline passes, 17 s), renewed for ever (the hard limit, 16 s), a deadline too far (refused, said), never entered (still restarts by its held handles), an install longer than the window renewed over the ramdisk's shell (held, then falls back in the root) - each restarted by sysrq b, and the run failed when the entering was broken on purpose. A programmer review of the first cut gave eleven findings; taken: the clock failing open, the restart behind a blocking write or sync, the watchdog opened once, renewals lost between entering and the switch, chdir before chroot, an unbounded or blocking lease read, the reach's overflow, a refused deadline weighed again, the clock read before the file. CI runs the crate (the QEMU run says not known yet there). No phone touched, no image built.

Considered
: Left, in order: (1) the image: build/build-petter-bin.sh (static arm64 release, as build-reboot-bin.sh - the QEMU run is on the host's debug build, the static one is not tested yet), an init for the next composed image whose petter block is the one petter line, the image's bounds in device.toml, reboot_hold.rs reading them, the QEMU run on that init, and --beat held under the watchdog's timeout; (2) lab-tools, not this lane's: osfact's install plan renews the lease as data while it works ([install] lease path, reach and period) and lets it lapse at the end - raised to the walleye coordinator as a gap; self_reboot_hold alone is one send, not a renewal; the install side should know the petter holds the root's mount once entered (no unmount and second push in one boot); (3) the keeper run, which also reads what the old fall back was (boot reason). From the review, not done: the watchdog's bite after the petter's end is not exercised in QEMU (i6300esb needs the host's module); the test matches the reasons as text. The class question (a deadman that silently lost its restart at a hand-over): also here - every image whose init's petter outlives a switch_root (initramfs-osfact-display, -nfc, slpi-based roots); surya: not known yet; the root: a deadman holds its handles from the start, which the petter does.

Rejected
: Landing an init or image change in this piece: a new ramdisk is a never-booted image, and it wants the static build and device.toml's bounds with it. A shell test of the stand-ins: the hand-over's semantics need a real PID 1, so QEMU. The petter making the lease's folder in the root every beat: the root's init mounts /run after it, so the host's command makes it.

About
: walleye-bootimage

---


<a id="2026-12-04-walleye-builder-lease-image"></a>
### walleye: proven-4-lease is built - the composed image held by a host lease; a keeper run is left

Entry date
: 2026-12-04

Done
: Item walleye-ram-boot-held-by-a-host-lease, the builder's piece (1). No phone touched; the image was never booted. Built: build/build-petter-bin.sh (tools/walleye-petter static for arm64, 6bd4cc9a, two builds equal); build/initramfs-osfact-lease/init - the composed init with its petter subshell replaced by one line (walleye-petter --window 180 --hard-limit 900 --lease-ahead 120 --root /mm, then the line's own restart for a petter that ends without one); the image proven-4-lease: proven-4's kernel and dtb, ramdisk 956283cf (proven-4's files, that init, the petter; the control repacks proven-4's ramdisk to 80c1b7b6), packed twice equal by osfact 0.38.0 with --with ufs: boot.img 9cc8c10a, root.tar.gz 01a95242 (proven-4's composition word for word; only lpoco-health and lpoco-console-scale moved, to 0.59.42). device.toml: [install.lease] path /run/walleye/lease, reach 90, period 30, hard_limit 900, and [images.proven-4-lease]. The osfact pin moved 0.31.0 to 0.38.0 in this change, by hand, on the coordinator's word in the item (rhizoid's open PR is 0.31.1). The petter's line can now be asked of the program (walleye_petter::cli::line, the same argenv declaration the binary parses); procedures/steps/src/reboot_hold.rs reads an init's petter line as one exact form through it and ties [images] self_reboot_window, [install.lease] path, hard_limit and reach, and [install.root] path to it; the run's plan carries the declared lease. tools/walleye-proven-image reads a variant proven-N-word of a tag's image and passes its 11 checks on proven-4-lease. The QEMU hand-over test takes the petter line's shape from the lease init and has a seventh case: a petter that refuses its line is followed by the line's restart before any root is up. The run's plan: research/walleye-bootimage/2026-12-04-proven-4-lease/install-lease.toml (after = stay; its check passes only at 240 s of uptime or more), rehearsed with osfact install --dry-run. Seen failing first: a reach of 130, a stray init line, the petter line moved behind PID 1's loop, the init line without its restart (QEMU).

Considered
: A programmer review of the first cut gave eight findings. Taken: the init test dropped the petter line from both sides, so a line moved after PID 1's loop with another beat and watchdog passed - the test is now line for line and the petter's line one exact form; stray words on the line were accepted; sync stood before the restart on the line's tail, where a stuck card could hold it with the watchdog not yet armed - the restart is first, no sync; the variant name took any word - now a lower-case word; the plan's lease was a copy no test compared. Not taken: the pin by hand (the coordinator's word stands in the item); cli::line reads no environment, the real petter does - the init exports none. The bounds: hard limit 900 s for the first image with a lease (the plan's waits sum to 480 s); a longer hold is a new init line. Not known yet: that the static petter runs on the phone (the lab host has no arm64 emulator - never run), that the watchdog stays armed when its handle closes, where the hand-over falls against the window. Gaps met, for the coordinator: [install.lease] is one table for the device though only this image reads a lease (a plan packed for proven-1..4 would carry it; their boots still end at 180 s); the device manifest has no key for an image's hard limit; tests/host/osfact-install-from-android.sh demands osfact 0.18.1 and fails on every later pin, 0.31.0 included; osfact-debian-profile.sh stops with no mmdebstrap on the host. The class question (a check that reads a line by dropping it, so its place and tail are never compared): also in tests/host/osfact-display-ramdisk.sh's diff of the display-load line - not known yet whether a moved line passes there; surya: not known yet.

Rejected
: Naming the image proven-5: the kernel tag is /4, and the checks read the newest proven image by its number. A bare petter line with no restart behind it: a petter that cannot start would leave the ramdisk up with no deadman at all, since nothing has opened the watchdog. Reading the flags of the init's line as text in the lab's test: the petter's own declaration is asked (practice 21). A new key in [images.NAME] for the hard limit: the manifest refuses unknown keys; the line is the source. Repacking with pins to keep proven-4's root bytes: proven-4's root carries no packages file (osfact 0.31.0), so there was nothing to pin from; the next pack can pin from this one's.

About
: walleye-bootimage

---


<a id="2026-12-04-walleye-builder-lease-per-image-migration"></a>
### walleye: the lease is proven-4-lease's, and both pins moved with the rename so main lands again

Entry date
: 2026-12-04

Done
: The one migration change the coordinator asked for (orchestration's word of 2026-12-04; docs row manifest-breaking-change-keeps-followers-landing). No phone touched. device.toml: [install.lease] is [install.lease.proven-4-lease]; the schema line names lpoco-lab 0.60.0; the osfact release words left the lease's and the image's comments (the image's research record holds them). bin/install-osfact.sh: 0.39.0. procedures/steps/src/reboot_hold.rs: lease_agrees takes the image's name and reads its own table; a new test holds the declared tables equal to the images whose init has the petter line; the reviewer's own-watchdog case now names its reason (it passed on the renamed table for a wrong one). Read: bin/check-device-toml.sh passes, 0.60.0 pinned and newest; cargo test 696 passed, clippy clean; osfact 0.39.0 packed --image proven-4-lease to the first pack's bytes and plan, and --image proven-4 to a plan with no lease. Row walleye-lease-per-image (the coordinator's, #1888) is recorded here as done.

Considered
: Whether the run's plan (research install-lease.toml) changes: it does not - a plan is one image's and keeps [install.lease] (osfact schema --kind install); the 0.39.0 pack's plan equals it.

Rejected
: Waiting on rhizoid's bump: it rewrites a pin line, never a table, and neither pin could move alone past the two-reader check. Turning the check's 'newest' half off for the move: the change passes with both readers. Repacking the declared image with 0.39.0 into walleye-build: the bytes are equal, nothing to replace.

About
: walleye-bootimage

---


<a id="2026-12-04-0520-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-04

Done
: walleye-keeper run 36, item walleye-ram-boot-held-by-a-host-lease (done): osfact 0.38.0 install now with proven-4-lease from RAM, UFS on and read only, the plan unchanged, rc=0. The static petter took the lease at 5 s and entered the root; osfact wrote the lease 8 times; the root was read live at 241 s (lease 305, petter lines, rc-status, the suite's report: 19 pass, 11 skip, 10 fail of 40 as run 35 - ufs-sustained-read and composed-base pass) and answered ssh to 305 s; 71 s after the renewals stopped it fell back by itself, boot reason reboot, not a watchdog bite (research walleye-proven-4-lease-run-36-the-lease-holds-and-lapses). Phone on Android slot b, stock kept, nothing flashed, adb device, idle-android pass. Suite not read on Android: no login. No bring-up step claimed: the lease is the lab's mechanism, not a docs step.

Considered
: next: UFS step 2 (our root onto the spare slot by procedures/rw-write-on-the-pixel-2.rs) no longer waits on the lease; it is the lane's to prepare and needs a new go - none is open. Not known yet: the petter's 900 s hard limit on the phone (the run let the lease lapse at 305 s); what a lost renewal does; a hold while a keeper works by hand between plans (osfact renews only during a plan); the link's gear under load; whether the root's dnsmasq serves a new lease.

About
: walleye-bootimage

---


<a id="2026-12-12-walleye-coordinator-handover"></a>
### Walleye coordinator hand-over, 2026-12-12 (lanes resumed)

Entry date
: 2026-12-12

Done
: State at resume (the author 2026-12-12: lanes back; phone on USB, 18d1:4ee7). Nothing of walleye's runs; phone lease free; phone on Android slot b, proven-4 the newest image. Done since 2026-12-02: proven/3 (q6afe CVE fix, run 34), proven/4 = proven/3 + UFS (both topics, purge guard read in System.map), UFS step 1 PASSED read-only (run 35, the author's witness), the host lease proven on the phone (run 36, proven-4-lease, petter + osfact 0.39.0 [install.lease.proven-4-lease]), the lease migration (#1892). Called off and dropped 2026-12-10: the kns one-boot (#1913). NEXT, in order: walleye-ufs-topics-known-good-run-35 (build), then walleye-ufs-step-2-prepared (build; blocked only by the known-good row; one command writing system_other and boot_other, a one-off try under the lease, never marking the slot successful - that mark is the author's separate yes; it reads rpm_lvl/spm_lvl/runtime_status live and the root's dnsmasq lease), then step 2's keeper run under the author's UFS stage go (2026-12-03; the go row walleye-ufs-on-the-base-stage-go carries his bounds). New since the pause, to place: research lore-2026-12-11-ufs-qcom-multi-gear-v3 (#1916, bears on ufs-match-android; beside walleye-ufs-qcom-v2-gear-per-opp-read); a v13 UFS core series touching ufshcd_pltfrm_init() may need a rebase. Queue hygiene: walleye-health-selftests-in-rust has rank null and sorts first in tad q ready - rank it (10) before the next builder. Ways learned: pins move only by rhizoid's bump (ask orchestration; never by hand, never 'first commit if no PR'); a breaking manifest release gets one release of grace since lpoco-lab 0.60.1; slot passes go straight to orchestration (SendMessage, or mcp__ccd_session_mgmt__send_message when the app pauses SendMessage); every launched session gets set_session_effort medium and an ABBR--ROLE--DOMAIN--PURPOSE title (orchestrate-agents step 6). Gaps open with lab-tools: lpoco-health-settle-declared-by-the-device, install-lease-and-hard-limit-per-image (in work), osfact-pack-pins-package-versions, the rhizoid push rejection of lpoco-bringup 0.60.0.

Considered
: Continuing this session: past renewal (one session since 2026-11-28, far over 250k).

About
: walleye-bootimage

---


<a id="2026-12-12-walleye-builder-ufs-step-2-looked-at-waits-on"></a>
### walleye-builder: UFS step 2 looked at, waits on osfact carrying out install steps

Entry date
: 2026-12-12

Done
: Took walleye-ufs-step-2-prepared (rank 7), read its records, the stage go, device.toml's [install], the three install procedures and osfact 0.39.2's two schemas. Not built: osfact types the install steps walleye declares (rootfs to system_{other}, boot to boot_{other}, activate) but its plan only RAM-boots, pushes and enters a tmpfs, and proven-4's init never mounts the card - research walleye-ufs-step-2-needs-osfact-to-carry-out-install-steps. The item now waits on that, with the two ways and three open choices in its note. No phone touched, nothing built.

Considered
: Building it in procedures/steps from Install and FlashBoot plus new steps that mount the partition over the ramdisk's telnet shell and keep the lease themselves; a new ramdisk init that mounts the card.

Rejected
: Both: a second install beside osfact, which already declares these steps and keeps the lease (practice 26: a gap is raised, not bent around).

About
: walleye-bootimage

---


<a id="2026-12-12-walleye-builder-the-sustained-read-check-has-a"></a>
### walleye-builder: the sustained-read check has a deadline of its own

Entry date
: 2026-12-12

Done
: Item walleye-ufs-sustained-read-has-a-deadline, the builder's next piece after step 2 was found waiting. Test first: tools/walleye-proven-image/tests/ufs_check.rs runs the lab's check on the host with a made-up dd; on the old wait a read that never returns held the check 60.0 s (its `timeout 60`), and two runs side by side shared /tmp/ramp.rc. The check now has a deadline of its own per step (60 s; run 35's longest step took 4 s): past it the MiB read is taken from the dd's /proc/PID/io (rchar), the dd is killed, the step fails as a timeout and the check never waits on it; the reader's output goes to /dev/null, so a dd that cannot be killed holds neither the check nor the suite's report; the run's pid and status files are in a folder of its own beside the log, moved and removed at the end. parts/ufs.toml carries the same bytes (a test holds them equal). proven-4's and proven-4-lease's roots, run on the phone with the check as it was, are not repacked: their rows of tests/host/proven-images.toml name that copy (check_as_packed) and walleye-proven-image holds each root to it; both pass --strict on the lab, 11 of 11. The programmer review found seven things, all taken: a step ending inside the last second was called a timeout; a late-dying dd could write into the next run's status file; the pid file in /tmp was trusted by a root kill; a deadline that is no number removed the deadline; the kill was not asserted; no test of a later step; the deadline fired up to a second early. Each fix has its test, seen failing; 25 runs of the six tests pass; the check gives the same three lines under Alpine 3.24's busybox. No phone touched, no root packed.

Considered
: Repacking proven-4's and proven-4-lease's roots so they hold the new check; comparing a packed root to a sha256 instead of a kept copy.

Rejected
: A repack: those roots are what runs 35 and 36 proved, a new root under the same image name is another root. A sha256: a kept copy is read by a person and needs no hashing in the tool. Not tested: a dd that SIGKILL cannot end (no host can make one), and rc=0 after a 3 s silence (the older line, unchanged); read::root_reads_never_writes runs only on the lab with --strict, CI has no built root.

About
: walleye-bootimage

---


<a id="2026-12-12-walleye-builder-the-install-steps-plan-packs-and"></a>
### walleye-builder: the install steps plan packs and is checked; landing waits on the lpoco-lab pin

Entry date
: 2026-12-12

Done
: Item walleye-install-android-table: [install.android] added to device.toml, packed with osfact 0.40.0 (install-steps.toml and its dry run captured, research install-steps-plan-read), a Rust check of the plan and the dry run added to tools/walleye-proven-image with mutant cases. Landed: the research folder and these records. Not landed: the table, the tool change and proven-4-lease's steps_plan row, pushed on branch builder/install-android-table - the pinned lpoco-lab 0.60.0 refuses the table.

Considered
: Putting the check in its own tool; it went into walleye-proven-image, which already reads an image's plans and is read with --strict before a run.

Rejected
: Moving device.toml's lpoco-lab pin by hand so the table lands: pins move by the mover's bump. Landing the tool without the table: its tests start from device.toml's table.

About
: walleye-bootimage

---


<a id="2026-12-12-walleye-builder-install-android-landed-with-its"></a>
### walleye-builder: [install.android] landed with its steps plan check

Entry date
: 2026-12-12

Done
: Item walleye-install-android-table done: branch builder/install-android-table rebased on main (osfact 0.41.0), device.toml's schema line moved to lpoco-lab 0.60.5 by hand on orchestration's word (docs #1336; rhizoid has no edge for that line, item device-toml-schema-line-moved-by-rhizoid), the table, tools/walleye-proven-image's steps check (a plan and its dry run pass only as the reviewed ones, after the programmer review) and proven-4-lease's steps_plan row landed. osfact 0.41.0 packed the same plan and dry run words as the 0.40.0 capture.

Considered
: A new capture under 0.41.0: not needed, the words and both image sums are equal.

Rejected
: An allow-list of commands and words for the dry run (the first cut): the review showed lines and arguments it never read.

About
: walleye-bootimage

---


<a id="2026-12-12-walleye-builder-ufs-step-2-declared-and-packed"></a>
### walleye-builder: UFS step 2 declared and packed; the tool holds a run's own plan

Entry date
: 2026-12-12

Done
: Item walleye-step-2-declared: device.toml's start step, [install.partition_root] and [install.way_back.to_bootloader]; proven-4-lease repacked with the deadlined UFS check into its built folder (the 2026-12-04 pack kept as pack-2026-12-04); walleye-proven-image ties the plan to the reviewed plan, device.toml, the declared boot image, the row's root sum, the reboot tool, the built pack's own files and osfact's own dry run; a second programmer review, its findings in (research step-2-plan-packed).

Considered
: A new image name for the repacked root: the boot image is the same declared one, so the root's sum went into the image's row of tests/host/proven-images.toml instead.

Rejected
: Replacing the 2026-12-04 pack in place: it is run 36's root, kept beside the new one. Passing the steps check where the image is not built: it is a skip now.

About
: walleye-bootimage

---


<a id="2026-12-13-walleye-builder-step-2-s-enter-proven-in-qemu-on"></a>
### walleye-builder: step 2's enter proven in QEMU on the image's own kernel and ramdisk

Entry date
: 2026-12-13

Done
: Item walleye-step-2-mount-proven-in-qemu: tools/walleye-enter-qemu (Rust, argenv), build/qemu.nix (qemu-system-aarch64 from the lab's nixpkgs pin), a CI job for its judge, research step-2-enter-in-qemu with two kept runs (pass; a made-up overlay option fails at its line). 22 judge tests on the kept runs, the QEMU test passes on the lab (40 s, both cases). No phone touched. A programmer review's ten findings were taken in before landing.

Considered
: Waiting past OpenRC's first line before ending the machine, so later writes by the root would show in the sum: left out, the check's name says where it ends; the phone's run reads the suite from the partition root. A QEMU-side watchdog device so the petter finds one: the image's kernel has none of QEMU's built in.

Rejected
: A shell test beside ufs-root-init.sh; replacing a ramdisk file to bring the network up; a read-only disk (decision 2026-12-13-the-enter-is-proven-in-qemu-on-the-image-s-own).

About
: walleye-bootimage

---


<a id="2026-12-13-1940-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-13

Done
: walleye-keeper run 37, item walleye-ufs-on-the-base-stage-go step 2 (NOT run to a write; the go not used, left open): tools/walleye-proven-image --image proven-4-lease --strict passed 12 of 12; osfact 0.41.0 install now with pack/install-steps.toml (aa3fc813) was started at 19:35:50 and ended by the keeper (TERM, rc 143) 17 s in, on the lane coordinator's hold (the author's go is 'after reboot' of the lab machine). By then osfact had only taken the phone to the bootloader, read current-slot b (so {other} = a) and sent its own fastboot reboot to read the slot in Android; no push, dd, flash or set_active was sent (research/walleye-bootimage/2026-12-13-proven-4-lease-run-37-step-2: before.txt, run.txt, install.log.txt - 19 lines). Phone on Android slot b, stock kept, boot_completed, adb device, idle-android pass. Suite not read on Android: no login. No bring-up step claimed: nothing was proven or failed.

Considered
: next: step 2 as prepared, one command, after the lab machine's reboot and under the go (open until 2026-12-14T03:27, or a new one). Seen for the run: Android is on b, so the writes go to system_a and boot_a (slot a has held our images since 2026-11-23; the item's '(b today' reads as Android's slot). Not known yet: everything step 2 would show on the phone.

About
: walleye-bootimage

---


<a id="2026-12-13-2015-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-13

Done
: walleye-keeper run 38, item walleye-ufs-on-the-base-stage-go step 2, under the author's go 'Yes, after reboot' (used by run 38; the go ended in this landing): tools/walleye-proven-image --image proven-4-lease --strict 12 of 12, then osfact 0.41.0 install now with pack/install-steps.toml (aa3fc813), 20:02:33 to 20:07:34, status 0 - the item's first outcome (research step-2-run-38-root-boots): system_a and boot_a written and read back equal, slot a started, our root entered read-only under the overlay, sshd and the suite's report (ufs-sustained-read, composed-base and the proven parts' checks pass; the same ten failing as runs 35 and 36), way back with no hand. Phone now: Android slot b, stock kept, boot_completed, adb device, idle-android pass; slot a holds our root (system_a 8b06d486) and boot (boot_a 9cc8c10a), not marked successful, retry count 0, not unbootable; slot b successful and active. Suite not read on Android: no login. Step rootfs-boots claimed partial. Nothing of the keeper's left running.

Considered
: next: the coordinator's - the author asked about marking slot a successful (GPT attribute bits, his separate yes); whether the item closes or waits on its proof's last clause, a failed boot returning to Android by the retry count, which no run has shown (slot a's retry count reads 0 after one start). Not known yet: /tmp/ramp.log's steps; why the suite's report took until the third check try. The pack's install.log is appended across runs: run 38's copy holds run 37's 19 lines first.

About
: walleye-bootimage

---


<a id="2026-12-13-walleye-builder-the-switch-root-follow-ups-for"></a>
### walleye-builder: the switch-root follow-ups for the foreground hand-over

Entry date
: 2026-12-13

Done
: Captured osfact 0.41.2's dry run of step 2's plan (one line differs: the hand-over in the foreground) and three QEMU runs of tools/walleye-enter-qemu (as sent; a made-up overlay option; the root's init removed) into research/walleye-bootimage/2026-12-13-switch-root-foreground. The tool gained --root-init-removed and a fifth check, the hand-over line's status with the image's own words; its judge tests read the new captures, the new ones seen failing before the check existed. walleye-proven-image's reviewed dry run renewed from the capture: --image proven-4-lease --strict passes 12 of 12 again (it failed on main at line 18 since the pin moved). The shim's comment, tests/host/osfact-handover.sh's and the petter's stand-in init name the foreground line; git grep finds the old line only in research. Checks run: osfact-handover.sh pass; walleye-petter, walleye-proven-image and walleye-enter-qemu tests, fmt and clippy, the last with QEMU required.

Considered
: Renewing dry-run.txt in the step-2-plan folder in place

Rejected
: That folder's dry run is what run 38 took: history. The new capture has its own folder, with the plan beside it as the tool reads it

About
: walleye-bootimage

---


<a id="2026-12-13-walleye-builder-the-retry-count-fall-back"></a>
### walleye-builder: the retry-count fall-back prepared as one command

Entry date
: 2026-12-13

Done
: Prepared the deliberately failed start of the spare slot as one command: procedures/slot-fallback-on-the-pixel-2.rs with procedures/steps/src/slot_fallback.rs, [procedures.slot-fallback-on-the-pixel-2] in device.toml and the reviewed dry run of the derived plan as a fixture. Looked around first: runs 4 and 8 fell back by themselves, set_active gives one try, osfact takes step 2's plan without its hand-over and stays, and refuses the plan split in two. 18 host tests on text the phone printed and on stand-in programs; four mutants tried by hand, the one that survived mended in its test; the crate's 714 tests, clippy, fmt and bin/attended check (36 procedures) pass; the procedure's dry run walks 11 steps. A programmer review found the way back not armed before the first restart to the bootloader (the touched marker came only at the osfact step), a weaker bootloader leg than the lab's own, and four smaller things: all taken in, with tests. The item's note carries the run's outcomes; the item is on the keeper's queue. Never run on the phone.

Considered
: walleye-proven-image --strict as the run's gate; an osfact option; reading the tries at the run

Rejected
: Each for the reason in decision 2026-12-14-the-fall-back-is-step-2-s-plan-without-its-hand-over

About
: walleye-bootimage

---


<a id="2026-12-14-0030-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-14

Done
: walleye-keeper run 39, item walleye-step-2-fallback-by-retry-count (ready, no witness): bin/attended run slot-fallback-on-the-pixel-2, try 1 stopped at step 7 with nothing written (WALLEYE_SERIAL not set), try 2 with it set from device.toml passed 11 of 11 - research slot-fallback-run-39; item done. Phone now: Android slot b, stock kept, boot complete, adb device, idle-android pass; slot b current, successful, bootable; slot a holds our root (system_a 8b06d486) and boot (boot_a 9cc8c10a), retry count 0, UNBOOTABLE yes, not successful - left unmarked as decision 2026-12-13-slot-a-stays-unmarked says. Suite not read on Android: no login. Nothing of the keeper's left running.

Considered
: next: the coordinator's - walleye-ufs-on-the-base-stage-go's proof's last clause is now shown, so whether it closes. Gap for the builder: the slot-fallback procedure (and any that calls osfact install now) should set WALLEYE_SERIAL itself from device.toml, and the host test's stand-in osfact should refuse without it, so the one command is one command. Not known yet: why the boot reason reads watchdog; whether an unbootable slot a starts again after a later set_active (a next step-2 run would show it at its activation's read-back and start).

About
: walleye-bootimage

---


<a id="2026-12-14-walleye-coordinator-handover-pause"></a>
### Walleye coordinator hand-over, 2026-12-14 (lanes paused at a stable point)

Entry date
: 2026-12-14

Done
: State at the pause: nothing of walleye's runs; phone on USB, Android slot b, idle-android pass; lease free; slot a written (system_a 8b06d486, boot_a 9cc8c10a), marked unbootable by run 39's spent try, never marked successful. Done this run: UFS stage go DONE (#1961): run 38 (#1948) our root boots from system_a read-only under the overlay; run 39 (#1960) a failed start falls back to Android by the retry count in 205 s; run 37 (#1944) held before any write for the lab reboot. Built: [install.android] (#1937), step 2 declared whole (#1938), the enter proven in QEMU (#1941), switch-root follow-ups on osfact 0.41.2 (#1958), the fall-back as one command (#1959). Decisions: 2026-12-12-ufs-step-2-root-write-and-mount, -root-repacked-with-the-deadlined-check, 2026-12-13-slot-a-stays-unmarked (marking is raised only when our root is to be the default). The story of the run: linux-phone-oco/docs #1361 (docs/stories/). Pins now: osfact 0.42.0, lpoco-bringup 0.60.8, lpoco-lab 0.60.8 (device.toml's #:schema line has no rhizoid edge yet: docs item device-toml-schema-line-moved-by-rhizoid). NEXT after the pause, in order: walleye-slot-fallback-sets-its-serial (build, small), walleye-slot-fallback-takes-the-hand-over-false-plan (build, osfact 0.42.0), then the kernel-ide rows (unblocked #1950), walleye-health-selftests-in-rust, walleye-ufs-qcom-v2-gear-per-opp-read. Not known yet: why Android's boot reason reads watchdog after the fall-back; whether slot a starts again after a later write and set_active. Ways learned: a renamed finished keeper keeps the launcher's one-keeper check (3 h, by title) from refusing the next; the author's standing words (#1957): one agent at a time, and questions research can settle are settled, only a stage go, money, public exposure or an irreversible device step reach him.

Considered
: Continuing past the pause: the author asked to wrap at a stable point (turn 2026-12-14-004000).

About
: walleye-bootimage

---


<a id="2026-12-20-slot-fallback-sets-its-serial"></a>
### The slot fall-back gives osfact the phone's serial itself

Entry date
: 2026-12-20

Done
: Item walleye-slot-fallback-sets-its-serial, on the lab, no phone touched. slot_fallback.rs's install sets the plan's serial_env variable from device.toml [fastboot] serial on every osfact call; the host test's stand-in osfact now refuses an install without it, with the text osfact printed on run 39's try 1 (kept as fixtures/slot-fallback-run39-try1-install-refused.txt, equal to the keeper's install.log.txt). Seen failing first (17 of 18), then 19 of 19; the crate's 715 tests, fmt, clippy and bin/attended check pass; the dry run's step 7 names the serial's source; device.toml's serial_env comment says who reads it now. Programmer review: no blocking finding; its two points taken (the stand-in reads the variable's name from the plan and a plan naming another variable is tested; serial_env_of private).

Considered
: Checked with the pinned osfact 0.42.0: its dry run of step 2's plan prints the same lines with the variable unset or set, so setting it for the dry run too cannot move the reviewed dry run. No other program in this repository asks osfact for a real install (walleye-enter-qemu, walleye-proven-image and tests/host are dry runs). Not known yet: the procedure on the phone with the variable unset - the next keeper run of it shows that.

Rejected
: Setting the variable only for the real install: a lab with no serial would then stop at step 7, after the bootloader was entered, instead of at check 2. Hard-coding WALLEYE_SERIAL: the name is device.toml's, carried by the plan.

About
: walleye-bootimage

---


<a id="2026-12-20-walleye-builder-live-files-name-no-osfact"></a>
### walleye-builder: live files name no osfact version

Entry date
: 2026-12-20

Done
: tools/walleye-version-words (Rust, argenv): fails any tracked file that names an osfact release (the name, then a release N.N.N as the first number within 24 characters) unless git marks it rhizoid-records or tests/host/version-words-allowed.toml allows that file those releases with a why; a row allowing nothing fails. Seen failing first on main 2716f2e7 (57 lines in 15 files), passing after 51 were reworded; in CI as job version-words. The lines are whole in research version-words-moved. The allowed table names a schema generated from its types. Programmer review taken: the pattern widened (it had missed a release after 'osfact pack now' and 'pins'), the records mark read as rhizoid reads it (own attributes only, a mark taken back is none), an allowed row bound to its releases, pointers given a table.

Considered
: Asking rhizoid itself (status's one-place finding): it matches only the current pin's tag, osfact-vN, so a bare 'osfact N.N.N' and older tags pass it; the item asks for no version word at all. A shell git grep: a check with logic (records paths, an allowed list) is Rust.

Rejected
: Making osfact-install-from-android.sh follow the pin here: its dry run differs from the capture on 0.42.0, which is the other item's work. Taking the 0.26.4 floor out of proven-N-image.sh: it is a check's code; allowed by a row until the copies retire into the Rust tool. Allowing the pin file by a row: it names no version word (the bare number only), and the stale-row rule refused the row.

About
: walleye-bootimage

---


<a id="2026-12-20-the-slot-fall-back-s-reviewed-dry-run-renewed"></a>
### The slot fall-back's reviewed dry run renewed for osfact 0.42.0

Entry date
: 2026-12-20

Done
: Item walleye-slot-fallback-reviewed-dry-run-on-the-pin: the reviewed dry-run text takes the one line the pin added (line 9, the tries asked of the bootloader after the activation), from the capture of research fallback-on-the-pin; a test holds that capture and its plan to the gate, failing first on the old text; the pinned osfact's dry run re-made on the host equals the capture; the procedure's dry run exits 0. No phone was touched.

Considered
: Reading the new line in osfact's source at osfact-v0.42.0 before taking it: three getvars of the activated slot's flags, before the start, said and not judged.

Rejected
: Making the gate skip or pattern-match the new line: the gate is the reviewed text line for line, so the text is renewed, not the comparison loosened.

About
: walleye-bootimage

---


<a id="2026-12-20-step-2-s-reviewed-dry-run-renewed"></a>
### Step 2's reviewed dry run renewed for osfact 0.42.0

Entry date
: 2026-12-20

Done
: Item walleye-step-2-reviewed-dry-run-on-the-pin: a capture of step 2's dry run made with the pin (research step-2-on-the-pin, 26 lines, its plan byte-equal beside it); the tool's tests moved to it and seen failing on the old reviewed text at line 9; src/steps-dry-run-reviewed.txt takes that one line; tests/host/proven-images.toml's steps_plan names the new folder; a test refuses the 0.41.2 dry run at line 9. cargo fmt, clippy and test pass; walleye-proven-image --image proven-4-lease --strict passes 12 checks on the pin. No phone was touched.

Considered
: Leaving tools/walleye-enter-qemu on the 2026-12-13 folder: its tests judge that folder's own QEMU runs, and the enter's lines did not change.

Rejected
: Editing the old capture in place: a capture is what a release printed, so the pin's text is a new folder and the old one stays as the text the gate now refuses.

About
: walleye-bootimage

---


<a id="2026-12-20-walleye-builder-charger-built-in"></a>
### walleye-builder: the charger's drivers are already in the proven kernels

Entry date
: 2026-12-20

Done
: Item walleye-charger-defconfig-topic taken (first ready row). Cut topic/walleye-charger-defconfig on v7.3 (443eac32cb60: both symbols =m, placed by savedefconfig, pushed, read back by ls-remote) and its upstream-item row. Then read the built kernels before adding a list entry: proven-1 to proven-4 all have CHARGER_QCOM_SMB2=y and QCOM_SPMI_RRADC=y from walleye-without-rmi4.config, and proven-4's System.map holds both probes. Recorded as research charger-built-in with the captured lines; the item stays open, waiting on the coordinator's choice of way. No tag cut, no image built, no list or device.toml line changed.

Considered
: Going on to proven/5 with the two modules in the ramdisk: it would move [layer.kernel] tag off proven-4-lease's (step 2 and the slot fall-back name that image) for a kernel that already has the drivers.

Rejected
: Adding the topic to [lists.proven] as trying: tools/walleye-proven-image then fails proven-4 (a trying topic no image row names), and with the fragment's =y lines the entry would change no build. A config check 'failing on proven/2': it would pass there, the proof as written cannot be made.

About
: walleye-bootimage

---


<a id="2026-12-20-walleye-builder-health-selftests-in-rust"></a>
### walleye-builder: the charger and fuel gauge selftests are Rust tests

Entry date
: 2026-12-20

Done
: Item walleye-health-selftests-in-rust: its proof named first, then tools/walleye-health-roots (a library and 24 tests) in place of tests/host/power-supply-root.sh, battery-capacity-selftest.sh and charger-online-selftest.sh; CI runs the crate. The programmer review found seven assertions that had lost the shell patterns' anchoring (a detail with junk before it passed); each now holds its first words at the line's start, and its three mutants fail.

Considered
: A place in tools/walleye-proven-image, which already proves one health check: that crate is about a proven-N image, and these two checks belong to no image yet.

Rejected
: A program with a command line: nothing runs it but cargo test, so the crate declares no invocation surface. Sharing the stand-in words with ufs_check.rs across crates: two copies of two lines cost less than a dependency between tools.

About
: walleye-bootimage

---


<a id="2026-12-20-walleye-builder-diag-router-in-the-modem-image"></a>
### walleye-builder: diag-router in the modem image

Entry date
: 2026-12-20

Done
: Item walleye-modem-diag-router-in-image (decision 2026-12-20-walleye-modem-diag-router-first). The failing checks first: two Rust tests in procedures/steps/src/modem_boot.rs failed on the three-daemon modem-up (up_says took the old done words; DAEMONS had no diag-router), and tests/host/modem-ramdisk.sh failed on the old ramdisk 9964aae5 with '/bin/diag-router is not the recorded static build'. Then: build/modem-tools.nix builds diag-router static (linux-msm/diag 29277ef0, libudev-zero and our static qrtr; sha256 e137ce00, in build/initramfs-modem/tools.sha256); modem-up starts it after qrtr-ns and before tqftpserv and rmtfs (log /tmp/diag-router.log, which the read's logs part prints), makes the empty /tmp/tqftpserv/ota_firewall/ruleset before tqftpserv, and its done words name four daemons (UP_DONE, DAEMONS; the tests read the script itself). Ramdisk 04cc37c1 packed twice equal; image modem-defconfig 02be1bdc swapped twice equal, all 25 checks of build/build-modem-image.sh ok (MODULES=1 STUBBED=1); kernel 2627fb91, dtb 38b60632 and the firmware tar 9073e47e unchanged; modules taken from the image before it (the same three). The other four tools rebuilt from the pin give the recorded sums (rmtfs, qrtr-ns, qrtr-lookup, tqftpserv, qmicli). 720 step tests pass; the ramdisk selftest has a diag-router-missing case. The image before it is kept as boot-modem-defconfig.img.02508b7c. Not known yet: that diag-router stays up on the phone (no udevd, no /dev/ffs-diag), which transport the firmware's diag takes, and that the DOG_HB ends - item walleye-modem-run-with-diag-router, the keeper's one run.
From the programmer review: modem-up looks at each daemon about a second after its start, before the modem is up, so the read now has a daemons part (pidof of each) and the verdict names a daemon that ended later; the order test reads the order from the script; stale words in the procedure's head and the ipa-order check's comment follow. The ruleset file is a second change in the same image: if the DOG_HB ends, the run alone does not say which of the two did it.

Rejected
: A new image row beside modem-defconfig: the old image would be named by no procedure and need retiring in the same change; the row is renewed in place and the old file kept by its hash, as images-modem did. diag's newest commit (23c12c1): the research read 29277ef, so that is the pin. A shell twin of the order check: the order and the done words are judged in Rust from the script's own text.

About
: modem-calls

---


<a id="2026-12-20-1435-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-20

Done
: walleye-keeper run 40, item walleye-modem-run-with-diag-router (ready, no witness): bin/attended run modem-boot-on-the-pixel-2, 26 of 26 steps, image 02be1bdc checked before the boot, RAM boot only. Outcome 2 of the go: DOG_HB stays (43 s, 85 s) while diag-router runs and the AP serves QRTR 4097 - research modem-diag-router-run; the item stays open, waiting on research; step modem-seen claimed failing. Phone now: Android slot b, stock kept, adb device; way back by fastboot reboot in 30 s; card, boot chain and both slots' flags equal before and after; slot a as run 39 left it (unmarked). Suite not read on Android: no login. Nothing of the keeper's left running.

Considered
: next: the coordinator's - research reads the run's logs (diag-router's 'unsupported control packet: 28', /dev/ffs-diag absent, the second DOG_HB 40 s after up instead of 16) before the tqftpserv bump and ADSP/SLPI-first. Ready after this: walleye-root-dnsmasq-serves-a-lease, which rides the next keeper root run (not a run of its own). Seen: the keeper brief's start has no line for the images link - bin/attended's dry run made build/images itself, and ~/Projects/walleye-build/walleye-build is a link to itself left on 2026-11-26 by an ln into the existing link.

About
: modem-calls

---


<a id="2026-12-20-walleye-research-diag-packet-read"></a>
### walleye-research: run 40's logs read

Entry date
: 2026-12-20

Done
: Read run modem-boot-20261220-142459 against diag-router's source, the stock kernel's GPL diag driver, tqftpserv's history and the kernel's qrtr name service; one read-only researcher for the web. Recorded research modem-diag-packet-read with six new sources, decision 2026-12-20-walleye-modem-tqftpserv-and-whole-logs, the build item walleye-modem-image-whole-logs-tqftp, the item walleye-qrtr-announce-after-recovery; walleye-modem-run-with-diag-router now waits on the build item.

Considered
: Whether the starving task is tftp's mcfg.tmp loop: inferred only, so the decision is one run that tells it apart from the rest. The flow's gap that let run 40 through: daemon logs never proven whole, and a verdict that counted boots after a recovery.

Rejected
: A handler for packet 28; diag over rpmsg; ADSP/SLPI first - each with its reason in the decision.

About
: modem-calls

---


<a id="2026-12-20-walleye-builder-the-slot-fall-back-takes-osfact"></a>
### walleye-builder: the slot fall-back takes osfact's packed plan

Entry date
: 2026-12-20

Done
: Item walleye-slot-fallback-takes-the-hand-over-false-plan. device.toml's start step says also_left_to_itself = true; proven-4-lease repacked in place with the pinned osfact (images and step 2's plan byte for byte the 2026-12-13 pack's, kept beside it; the new install-steps-left-to-itself.toml 84f60a07). The procedure takes that plan as packed (plan_leaves_the_start_to_itself refuses step 2's plan and the plan cut by hand), its reviewed dry run renewed from the pinned osfact's (17 lines), and reads the slot's tries from osfact's line after set_active (new check 8; tries gone from device.toml and Settings). tools/walleye-proven-image leaves also_left_to_itself out of its step comparison. Checks: procedures/steps 722 tests, clippy; bin/attended check; walleye-proven-image --image proven-4-lease 12 of 12; walleye-version-words. Programmer review: three findings fixed (unknown tries in the way back wait 7 tries' bound, not 1; a count above 7 is refused; tries.txt cleared before each start), tests added. Nothing run on a phone; the keeper's run is item walleye-slot-fallback-run-on-the-packed-plan.

Considered
: Whether the stand-in line for osfact's tries is captured text: it is quoted from osfact's source and its own tests (osfact-says-the-tries.txt), not printed by a phone - said as not known yet, and the first keeper run's install.log.txt is the capture.

Rejected
: Packing into a second folder (two copies of the images, two paths in two plans); a typed default for the tries.

About
: walleye-bootimage

---


<a id="2026-12-20-walleye-builder-tqftpserv-eb4b9a0-and-whole"></a>
### walleye-builder: tqftpserv eb4b9a0 and whole daemon logs in the modem image

Entry date
: 2026-12-20

Done
: Item walleye-modem-image-whole-logs-tqftp (decision 2026-12-20-walleye-modem-tqftpserv-and-whole-logs; research modem-logs-whole-built). Look-around first, from source: tqftpserv eb4b9a0 moved /readwrite to /var/lib/tqftpserv (no such folder in the ramdisk, mkdir without parents) and changed its log words; none of the four daemons prints two stdout lines without a modem and qrtr-ns prints to stderr only, so the item's proof as worded ('its second stdout line') cannot be drawn from the daemons on a host. Built: build/modem-tools.nix takes tqftpserv at eb4b9a0 with /readwrite kept at /tmp/tqftpserv, links one object (build/modem-tools-stdout-line-buffered.c) into rmtfs, qrtr-ns, tqftpserv and diag-router that sets stdout line-buffered before main and carries a probe, and patches diag-router to print each aio result below 0. The check first, failing: tools/walleye-modem-logs-whole (Rust, argenv) failed on main's daemons (no probe), then passed on the new ones - both lines in the file while the program runs, and with the probe's libc-default mode the first line only, musl's fault reproduced on each file. build/build-modem-ramdisk.sh runs it on the files it packs; CI runs its 12 tests. Ramdisk c8fe7f71 packed twice equal (33 checks), image modem-defconfig cf372406 swapped twice equal (25 checks, MODULES=1 STUBBED=1), kernel blob byte-equal to the image before, firmware tar 9073e47e unchanged; the image before is kept as boot-modem-defconfig.img.02be1bdc.
From the programmer review: the libc-default control could pass with nothing measured (a program with no probe that merely ran), so the probe now says 'ready' past stdio and no reading is good without it; only the two exact values are a probe (an empty or other value used to stop the program before main); a line counts only with its newline; the stdout file is made new, and a program's first stderr line is in its FAIL line. The tools were rebuilt after it (the first build's sums are not the recorded ones).
Not known yet: what the modem's first boot does with the image (walleye-modem-run-with-diag-router, waits on a new go); whether the modem asks a wsize above 1 (eb4b9a0 prints a WRQ's options nowhere). Follow-up filed: walleye-modem-tqftpserv-clean-reads-the-new-words. The failing-first run left the lab host's qrtr module loaded.

Rejected
: A setvbuf patch in each daemon's main: four patches to carry across source bumps and no way to prove each on the built file; one linked object with a probe does both. A line-buffering wrapper (a pty): static files take no preload, and a pty needs devpts and adds carriage returns. Running the daemons to their own second stdout line on the host: needs a modem's requests (and qrtr-ns has no stdout). modem-up making /var/lib/tqftpserv: the item keeps modem-up unchanged and the reads look in /tmp/tqftpserv. tqftpserv -d: modem-up unchanged, and it prints no WRQ options either. Renewing modem-tqftpserv-clean.sh for the new words now: no text the phone printed yet.

About
: modem-calls

---


<a id="2026-12-20-1613-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-20

Done
: walleye-keeper run 41, item walleye-modem-run-with-diag-router under go 2 (ready, no witness): bin/attended run modem-boot-on-the-pixel-2, 26 of 26 steps, image cf372406 hashed before the boot, RAM boot only. Outcome 2 of the go: DOG_HB 16 s after the first up (40.3 s) and again after the second (57.7 s); the mcfg.tmp write loop is gone - research modem-whole-logs-run; go 2 used by run 41; the item stays open, waiting on research and a new go; step modem-seen claimed failing. Phone now: Android slot b, stock kept, adb device; way back by fastboot reboot in 30 s; card, boot chain and both slots' flags equal before and after. Suite not read on Android: no login. Nothing of the keeper's left running.

Considered
: next: the coordinator's - research reads the whole logs (the 11 failed aio writes of diag-router, tqftpserv rejecting /readonly/mbn/mcfg/configs/* as invalid path, the empty ruleset's 4 failed reads) before ADSP/SLPI-first. Seen: the procedure reads once (87 s), where go 2 asked for a read before 40 s after the first up and one after 120 s; the first boot was judged from dmesg's own times. The daemons' logs carry no times, so a line cannot be tied to a boot but by its order. Ready after this: walleye-root-dnsmasq-serves-a-lease (rides the next keeper root run), walleye-slot-fallback-run-on-the-packed-plan (rank 20).

About
: modem-calls

---


<a id="2026-12-20-walleye-coordinator-handover-pause"></a>
### Walleye coordinator hand-over, 2026-12-20 (lane paused at a natural finish)

Entry date
: 2026-12-20

Done
: Resumed 2026-12-20 by the author's word; paused again at a natural finish by the author's word (relayed by the Top: let lanes finish what they are at, then pause). State: nothing of walleye's runs; phone on USB, Android slot b, card/boot chain/slot flags equal after run 41; lease free. Pins: osfact 0.44.0, lpoco-bringup 0.61.2, lpoco-lab 0.61.2, lpoco-attended 0.47.41; rhizoid-bump.timer held by the lab-machine owner during run 41, restart asked of orchestration. Landed today: #1970 slot fall-back sets its serial; #1971 stale builder leftovers covered by main, removed (patches in the Top's notes); #1972 item walleye-lab-old-local-branches-swept; #1973 no live file names an osfact version; #1974/#1975 fall-back reviewed dry run renewed on 0.42.0; #1976 step 2's reviewed dry run renewed; #1977 item walleye-enter-qemu-names-its-dry-run-by-record; #1978/#1979 charger stays built in (way A, decision 2026-12-20-walleye-charger-stays-built-in-the-root-carries-its-check; defconfig topic dropped, walleye-charger-online-on-the-proven-root filed); #1980 health selftests in Rust; #1981 modem DOG_HB read: diag-router first; #1982 ufs-qcom gear-per-OPP not relevant; #1984/#1990 hand-over-false unblocked by osfact 0.43.0 (docs item osfact-packs-a-start-left-to-itself, filed as a gap); #1991 diag-router in the modem image; #1992 go 1 -> run 40 (#1993) outcome 2; #1994/#1995 run 40 read: packet 28 not the cause, tqftpserv bump and whole logs; #1996 slot fall-back takes osfact's start left to itself; #1997 item walleye-proven-image-asks-osfact-library (waits on a stable osfact API); #1999 modem image cf372406 (tqftpserv eb4b9a0, whole logs); #2001 go 2 -> run 41 (#2003) outcome 2: DOG_HB stays at ~16 s after up, the mcfg.tmp loop is gone. NEXT after the pause, in order: walleye-modem-whole-logs-run-41-read (research, rank 9, filed in this hand-over), then a new go for walleye-modem-run-with-diag-router from its decision (fix the procedure's single read to the two reads asked); walleye-charger-online-on-the-proven-root (build, 10); walleye-osfact-install-from-android-test-follows-the-pin (build, 10, needs a new capture); walleye-lab-old-local-branches-swept (build, 11); walleye-enter-qemu-names-its-dry-run-by-record (build, 11). Waiting: kernel-ide rows on rust-ide-one kernel-b4-config-verb, kernel-cocci-named-check and lab-tools kernel-gate-in-lab-tools (ranked 4th there); walleye-slot-fallback-run-on-the-packed-plan (phone, 20: writes slot a again; take when the next slot-a write is needed). Not known yet: what starves the modem's DOG_HB; whether the slot fall-back's packed plan runs on the phone (osfact's tries line never printed by a phone). For the author, root only: the lab host's qrtr kernel module is left loaded by a builder's test (sudo modprobe -r qrtr). Ways learned: a launcher takes the query's first row before a coordinator's message reaches it - name the item by rank, or accept the swap; a session shown 'working' right after its report is only its wrap-up - read its last report before calling it busy; ikb backlog-status changes an item's status, note and waits without re-recording it.

Considered
: Running the slot fall-back's packed plan on the phone now: the way back works on the pin as it is, and that run writes slot a and sets the active slot again.

Rejected
: Starting the research on run 41's logs before the pause: the author asked for a pause before any new task.

About
: walleye-bootimage

---


<a id="2026-12-22-walleye-research-run-41-read"></a>
### walleye-research: run 41 logs read

Entry date
: 2026-12-22

Done
: Read run 41 daemon logs, dmesg and read against diag-router, tqftpserv, net/qrtr and fs/aio.c sources and the stock vendor dump; one researcher subagent outside. Recorded research modem-run-41-logs-read with six new sources, decision 2026-12-22-walleye-modem-fsg-oem-and-timed-logs, build item walleye-modem-image-fsg-oem-timed; the run item now waits on it.

Considered
: A diag-router patch as the next change (its stall on QRTR flow control is the one sign of the four that bears on the dog); serving /readonly/mbn as stock does.

Rejected
: Both as the first change: the stall is inferred from untimed logs and is measured by a read first; the mbn refusal is survived elsewhere. Kept as outcomes 2 and 3.

About
: modem-calls

---


<a id="2026-12-22-walleye-version-words-in-the-tools-list"></a>
### walleye-version-words in the tools list

Entry date
: 2026-12-22

Done
: Added walleye-version-words to tools/README.md (item walleye-version-words-in-the-tools-list): its --help was run on the built crate and prints the argenv usage, and --root ../.. passed (753 live files), so the entry points to --help and CI's version-words job; the output lines were corrected after the programmer's review against src/lib.rs.

Considered
: Adding --help to the crate, as the item allowed

Rejected
: Changing the crate: it already has --help (src/cli.rs HELP input), so only the README changed

About
: walleye-bootimage

---


<a id="2026-12-22-agents-md-owner-line-names-the-seat-s-title"></a>
### AGENTS.md owner line names the seat's title

Entry date
: 2026-12-22

Done
: AGENTS.md's owner line now names lc-w-o--lane-coordinator--walleye--owner and the others that land here (launchers, rhizoid pin bumps); item walleye-agents-owner-line-names-the-old-title, after the steward's AGENTS.md change #2017.

Rejected
: Renaming walleye-keeper on the same line: the item and the coordinator's ask cover the owner's name only

About
: walleye-bootimage

---


<a id="2026-12-22-walleye-builder-charger-online-in-the-proven"></a>
### walleye-builder: charger-online in the proven root

Entry date
: 2026-12-22

Done
: parts/lab/health.toml carries tests/health/base/charger-online.sh (PIECE_FILES too), its stale comment corrected; tests/host/osfact-health-in-root.sh checks it and takes IMAGE (it failed on osfact 0.46.0 without --image); proven-4-lease's root packed with it, unpinned, twice equal (8be70f14); research charger-online-root

Considered
: packing step 2's root again pinned, so the check is the one change; a new proven tag (way B of the decision)

Rejected
: the pinned pack: Alpine no longer serves busybox r32, apk-tools 3.0.12, mdev-conf r1, so it stops; queuing the unpinned root for the keeper myself: it carries package bumps beside the check, a choice for the coordinator; way B: rejected by the decision

About
: walleye-bootimage

---


<a id="2026-12-23-walleye-builder-modem-fsg-oem-timed"></a>
### walleye-builder: the modem image with fsg_oem answered, timed logs and two reads

Entry date
: 2026-12-23

Done
: Item walleye-modem-image-fsg-oem-timed (decision 2026-12-22-walleye-modem-fsg-oem-and-timed-logs; research modem-fsg-oem-timed-built). Read first: the decision, research modem-run-41-logs-read, run 41's kept files, rmtfs 1.3 storage.c and rmtfs.c from the pinned nixpkgs. Built: build/modem-tools-rmtfs-fsg-oem.patch (two table entries to modem_fsg) and rmtfs 841c5b63; rmtfs-storage-open (the patched storage.c asked one open) and tools/walleye-rmtfs-fsg-oem, seen failing on main's rmtfs first; build/initramfs-modem/log-timed.awk and modem-up's pipes; walleye-modem-logs-whole reading the probe through that awk with a time on every line; procedures/steps/src/modem_reads.rs (the two reads, their judges, a fake phone with a clock its sleep moves and run 41's own kernel lines) and the steps of modem_boot.rs; ramdisk 0a147d4f and image f59a6fbf with every check, put in ~/Projects/walleye-build/images-modem-defconfig (cf372406 kept beside it, SHA256SUMS renewed). The programmer subagent reviewed the branch: the first read as one line was 1214 bytes and an interactive busybox ash takes 1022 (it ran the image's busybox on a pty) - split in two lines, the shell step now refuses a longer line, a test holds every read line to it; /proc//stat with diag-router gone is the machine's CPU file - the folder asked is now /proc/none; a step that stops after the first read (window or mm-up) still takes the last read. Nothing touched the phone.

Considered
: Running the built rmtfs itself on the host: its shared-memory device stands in fine (bwrap, /dev/zero and a made /sys/dev/char entry) but bind(14) needs CAP_NET_ADMIN. The time by a Rust stamper, inside the daemons, through /dev/kmsg or busybox ts. 120 s after the up against 120 s of uptime. The qrtr module was loaded on the lab host by the socket try (autoload, harmless).

Rejected
: See decision 2026-12-23-walleye-modem-timed-by-awk-120-s-is-uptime. Open from the review, not done here: the C shim where practice 21 asks Rust (needs a static aarch64 Rust build linking musl objects - a gap for the coordinator); tests/host/modem-tqftpserv-clean.sh does not read timed lines yet (it already skips eb4b9a0's words: item walleye-modem-tqftpserv-clean-reads-the-new-words, which now also has the time before each line to read past); a line a daemon writes without its newline stays in awk until the newline comes; a dead awk would end its daemon by SIGPIPE.

About
: modem-calls

---


<a id="2026-12-23-walleye-builder-install-test-follows-the-pin"></a>
### walleye-builder: the install-from-android host test follows the osfact pin

Entry date
: 2026-12-23

Done
: Item walleye-osfact-install-from-android-test-follows-the-pin, placed by the walleye coordinator (pin 0.46.0); only the host test and what it reads were touched, no image or kernel. Ran the test's steps by hand with the pinned osfact: check ok, the dry run differs from the 0.18.1 capture in two lines. New capture folder research/osfact/2026-12-23-install-from-android (plan unchanged, dry run, checked-with, the diff, the proof); the test reads the pin's number from bin/install-osfact.sh and compares with the new capture; tests/host/SOURCES.toml names the new research row, which supersedes the first.

Considered
: Requiring the capture's release to equal the pin: every pin bump would fail the test though the lines did not change - the dry run comparison already says when a renewal is due. A selftest script for the made-up pin: a new shell file with logic for one case; the test takes INSTALL_OSFACT and the four runs are kept in proof.txt.

Rejected
: Editing the first capture in place: a record of what 0.18.1 printed; the new folder supersedes it.

About
: walleye-bootimage

---


<a id="2026-12-23-0105-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-23

Done
: walleye-keeper run 42, item walleye-modem-run-with-diag-router under go 3 (ready, no witness): bin/attended run modem-boot-on-the-pixel-2, 27 of 27 steps, image f59a6fbf hashed before the boot, RAM boot only, nothing flashed. Outcome 1 of the go: the modem up once at 24.1 s, no DOG_HB to the read at 121 s of uptime, rmtfs opened fsg_oem_1 and _2, 61 QRTR services, ModemManager lists the modem (state failed, sim-missing) - research modem-run-42-stays-up; go 3 used by run 42; the item is done; step modem-seen claimed done. Phone now: Android slot b, stock kept, adb device; way back by fastboot reboot in 31 s; card, boot chain and both slots' flags equal before and after. Suite not read on Android: no login. Nothing of the keeper's left running.

Considered
: next: the coordinator's - the rmtfs fsg_oem entry upstream; what follows the modem being seen (its operating mode, the SIM the modem says is missing, registration) has no keeper item yet. Not claimed: step modem-file-services, whose done asks the modem's mode online, not read by this run. Seen: ModemManager needed about 33 s (49 to 82 s of uptime) before it listed the modem; the daemon logs still hold 17 'aio' or 'failed' lines, not read. Ready after this: walleye-root-dnsmasq-serves-a-lease (rides the next keeper root run), walleye-slot-fallback-run-on-the-packed-plan (rank 20).

About
: modem-calls

---


<a id="2026-12-23-walleye-builder-the-modem-run-reads-the-mode-and"></a>
### walleye-builder: the modem run reads the mode and the radio node, and checks the mode

Entry date
: 2026-12-23

Done
: Item walleye-modem-mode-reads-built (decision 2026-12-23-walleye-modem-read-mode-and-chosen-radio; research modem-mode-reads-built). Read first: the item, the decision, research modem-after-up-read and modem-fsg-oem-timed-built, run 42's kept files, the strings of the image's qmicli, the health suite's lib.sh. Built: the modem-operating-mode test in tests/health/base/modem-up.sh, seen failing first in tests/host/modem-up-selftest.sh, on a cut of run 42's read (a new phone-text fixture with its source row); the state step and the mode ask of the second read in procedures/steps (modem_reads.rs, modem_boot.rs) and the entry procedures/modem-boot-on-the-pixel-2.rs. No image rebuilt, nothing on the phone. Reviewed by the programmer subagent before landing; its five findings fixed. The keeper's read walleye-modem-mode-and-radio-read was blocked by this item only.

Considered
: Where the check lives: the item says where modem-up-check's others do, and that file also runs on the phone as the suite's check, so it is shell there, small (one sed, one awk of three rules); the programmer's review found that acceptable. When to ask the first time: after ModemManager's list, so its probe runs as in run 42 and the reads use the idle time before 120 s. Mine, said plainly: I changed the STALE list of modem_boot.rs once with sed and awk instead of the editor, against the role's rule for .rs files; the result was read and is what the tests hold.

Rejected
: A Rust judge of the mode beside the shell check: two judges of one answer (the item: no shell twin). Adding the new step's seconds to the earlier steps' guards: they are worst-case sums, and 30 s more would refuse a boot timed like run 42. Asking the state after the last read: it would take the 15 s the wait for 120 s has to spare, and the read would no longer wait. Typing a qmicli answer as a phone-text fixture: no phone printed one; the selftest builds it from the image's qmicli's own strings and says so. Masking the ICCID digit array in redact_ids here: another change, raised to the coordinator.

About
: modem-calls

---


<a id="2026-12-23-0240-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-23

Done
: walleye-keeper run 43, item walleye-modem-mode-and-radio-read under the go in its note: the stock side read over adb, nothing set (/chosen/radio exists on stock: run mode 0, pid 0x1bc, rom_ver 1.02.0.100; SIM ABSENT) - research modem-run-43-stock-radio. Then bin/attended run modem-boot-on-the-pixel-2 once, image f59a6fbf hashed before the boot, RAM boot only, nothing flashed: 12 steps passed, stopped at check 13 - gadget-up pinged before the host had its lease (2.2 s after the gadget; 0.3 s in run 42). The modem never started; nothing judged; the go is used by run 43, no second boot. Phone now: Android slot b, stock kept, adb device, 4385 mV; card, boot chain and both slots' flags equal before and after. Suite not read on Android: no login. No step claimed: no proof ran. Nothing of the keeper's left running.

Considered
: next: the coordinator's - gadget-up waits for the host's address before its ping (a builder's change, the class in the research row), then a new go for one modem run; the item waits on both. Ready after this: walleye-root-dnsmasq-serves-a-lease (rides the next keeper root run), walleye-slot-fallback-run-on-the-packed-plan (rank 20).

Rejected
: A second run at once: the go is for one run, judged by the first boot. Patching gadget-up myself: a check is not narrowed by the keeper after its stop, and the go names the procedure as #2037 left it.

About
: modem-calls

---


<a id="2026-12-23-walleye-builder-iccid-arrays-masked"></a>
### walleye-builder: the kept reads mask an ICCID array; the run folders hold none

Entry date
: 2026-12-23

Done
: Read all 22 modem-boot folders without printing a value: the slot status array holds '###' for every byte (libqmi's hiding), no ICCID digit anywhere. redact_ids now replaces each iccid = '{ ...}' whole; two tests failed first, a third holds the fixtures free of such lines. Research modem-iccid-arrays-read; item walleye-modem-redacts-iccid-digit-arrays done.

Considered
: Masking the four files in place as the item's note asked: with no digit in them it would only rewrite what the phone printed. Widening the 14-to-16 digit rule to an ICCID's 19-20: band masks in the same logs are numbers of that length.

Rejected
: Running redact_ids over whole old run folders: it would rewrite sha256sums, dmesg addresses and the private qmi-ids.txt. A CI job for modem-up-selftest.sh with lab-tools checked out at an unpinned main: the lane's choice, named in the research.

About
: modem-calls

---


<a id="2026-12-23-walleye-builder-gadget-up-waits-for-the-host-s"></a>
### walleye-builder: gadget-up waits for the host's address

Entry date
: 2026-12-23

Done
: tests/host/gadget-up.sh waits, bounded (GADGET_ADDR_WAIT, default 20 s), until the host's route to the phone goes through the gadget's own interface (its address and link route are there) before ping and telnet, and names the host address at the bound; a Rust test on a stand-in host built from run 43's journal lines and the host's own route answers, seen failing first (research gadget-up-host-address). Reviewed by the programmer subagent. Item done on its host proof.

Considered
: Moving gadget-up whole into the Rust steps (left: its next change of substance); any IPv4 address on the interface as the sign (the first build; NetworkManager lays the route after the address, and a link-local address would pass).

Rejected
: A fixed sleep before the ping: it guesses the lease time, 0.3 s in run 42 and 2.2 s in run 43. A retry of the ping alone: its stop would still name the phone, not the host's side. ip route get with oif: the kernel answers on-link for an interface with no address (measured on a veth).

About
: walleye-bootimage

---


<a id="2026-12-23-walleye-builder-usb0-s-reader-on-debian-is-the"></a>
### walleye-builder: usb0's reader on Debian is the distribution's piece

Entry date
: 2026-12-23

Done
: Asked osfact 0.48.0 what lab/usb-access composes to on Debian and Alpine (research usb0-reader-on-debian, both outputs kept); the item walleye-usb-access-base-neutral now waits on lab-tools, the part unchanged.

Considered
: ifupdown named in the part's packages; a networkd file beside interfaces with systemd-networkd as a service.

Rejected
: Both: the first adds a package to the pinned proven Alpine root, the second names a service Alpine has not; each bends the part around a relation osfact models (practice 26).

About
: walleye-bootimage

---


<a id="2026-12-23-0515-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-23

Done
: walleye-keeper run 44, item walleye-modem-mode-and-radio-read under go 2: nothing run on the phone, no fastboot call made, the go NOT used. Lease taken, image [images.modem-defconfig] hashed f59a6fbf0745c5a6cfab2d7c88b8dd6914994fdd2f34930e970cc72648071d2d, bin/attended run modem-boot-on-the-pixel-2 --dry-run 28 of 28 on main b9c3b999 (host lpoco 0.62.1). Held before the start by go 2's own condition: the shared USB showed surya in fastboot (18d1:d00d, serial fcbd04b4) from 04:46 to 05:13 without a break, measured by fastboot devices every 10 s. Asked surya's lane coordinator at 04:46 and walleye's at 04:56 (queued behind its turn); no answer reached the keeper in 27 minutes. Phone now: Android slot b, stock kept, adb device, 4370 mV (battery-ok pass), idle-android pass. Suite not read: no login. No step claimed: no proof ran. Nothing of the keeper's left running.

Considered
: next: the coordinator's - whether surya idle in fastboot counts as clear (every fastboot call of ours names serial FA81N1A00790) or surya leaves fastboot first; then the launcher again, go 2 still open for one modem run. The other ready items (walleye-root-dnsmasq-serves-a-lease, walleye-slot-fallback-run-on-the-packed-plan) need fastboot on the same bus too, so none was taken.

Rejected
: starting under the serial alone: the go names the condition and its decider is the lane coordinator, not the keeper

About
: modem-calls

---


<a id="2026-12-23-0535-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-23

Done
: walleye-keeper run 44 (second start, after the hold 2026-12-23-0515-how-the-phone-stands; the walleye coordinator's way (1): surya idle in fastboot counts as clear), item walleye-modem-mode-and-radio-read under go 2, used by run 44: bin/attended run modem-boot-on-the-pixel-2 once, image f59a6fbf hashed before the boot, RAM boot only, nothing flashed, 28 of 28 pass - research modem-run-44-our-radio. Outcome (a): our /chosen/radio equals stock's; the modem stays up, factory-test at 84 s and 120 s, bands none. Item done; step modem-registered claimed failing by modem-operating-mode. Phone now: Android slot b, stock kept, adb device, idle-android and battery-ok pass; card, boot chain and both slots' flags equal before and after. Suite not read: no login. Nothing of the keeper's left running.

Considered
: next: the coordinator's - a builder for walleye-modem-htc-radio-smem (write the SMEM item from /chosen/radio before the modem starts), then a go for its run. Ready for a keeper: walleye-root-dnsmasq-serves-a-lease (rides the next root run), walleye-slot-fallback-run-on-the-packed-plan (rank 20). Surya still sat in fastboot on port 3-2 at the end.

About
: modem-calls

---


<a id="2026-12-23-walleye-builder-pin-asked-of-the-installer"></a>
### walleye-builder: the osfact pin is asked of the installer

Entry date
: 2026-12-23

Done
: bin/install-osfact.sh takes the verb pin (prints the pinned number, installs nothing; another argument is refused); four host tests ask it instead of sed; tests/ci/install-osfact.sh proves it; the install-from-android test run on the lab host with osfact 0.48.0 and three known cases (proof.txt).

Considered
: Asking rhizoid for the pin, as the item's first next step says.

Rejected
: rhizoid: its osfact edge to this lab is held, it lists no such pin. A leftover branch builder/walleye-item (one unlanded commit of 2026-11-23, be8cae8d) was left as found.

About
: walleye-bootimage

---


<a id="2026-12-23-walleye-builder-htc-radio-item-image"></a>
### walleye-builder: the HTC radio item's driver and its modem image

Entry date
: 2026-12-23

Done
: Clean-room driver on topic/htc-radio-smem (spec by a researcher from stock's source), docs upstream item htc-radio-smem (#1460), list ufs-off-modem-radio, tag published, image modem-radio af5cbe0d built with every check, declared as a test image; the try queued for the keeper.

Considered
: A health check for the driver's dmesg line; a host test for the overlay's node.

Rejected
: Both for now: the first has no captured phone text to be tested on, the second would be new shell logic (measured once by hand instead: overlay-node.txt).

About
: modem-calls

---


<a id="2026-12-23-0735-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-23

Done
: walleye-keeper run 45, item walleye-modem-htc-radio-smem under go 1, used by run 45 (ended 2026-12-23T07:29:34+01:00): bin/attended run modem-boot-on-the-pixel-2 once with WALLEYE_BOOT_IMAGE=modem-radio, image af5cbe0d hashed before the boot, RAM boot only, nothing flashed, 28 of 28 pass - research modem-run-45-radio-item. The radio item is written (dmesg 1.04 s); the modem leaves factory-test: mode shutting-down at 84 s and 120 s, bands now listed; modem-operating-mode fails. No letter of go 1 fits (not a, not b); the item stays open; step modem-registered claimed failing by modem-operating-mode. Phone now: Android slot b, stock kept, adb device, battery 100; card, boot chain and both slots' flags equal before and after. Suite not read: no login. Nothing of the keeper's left running.

Considered
: next: the coordinator's - place run 45's result: what 'shutting-down' means on this modem with no SIM in slot 1 (research, or a read on stock), before any mode is set. Ready for a keeper: walleye-root-dnsmasq-serves-a-lease (rides the next root run), walleye-slot-fallback-run-on-the-packed-plan (rank 20). Surya sat in fastboot on port 3-2 at the start.

About
: modem-calls

---


<a id="2026-12-23-walleye-builder-the-modem-tools-host-tests-no"></a>
### walleye-builder: the modem tools' host tests no longer race

Entry date
: 2026-12-23

Done
: walleye-rmtfs-check-text-file-busy: the rmtfs check's stand-in is copied into place by cp (13 of 50 runs failed with 'Text file busy' before, 0 of 50 after); walleye-modem-logs-whole's probe counts a program as running only if it still runs 250 ms after its ready was read, with a test that failed first (a false pass of the tool), and its complaining stand-in is compiled like the others. The picking query's first row, walleye-modem-and-gadget-checks-grow-in-shell, was left: its next step is the lane's word on which pieces move to Rust.

Considered
: One lock held by every test that writes or forks; writing every stand-in once before any test; a retry on ETXTBSY in the tool.

Rejected
: The lock: every test, the --help one too, must remember to take it. Writing once before the tests: the same. A retry in the tool: the phone's and the host check's real run has no such race, so the tool would carry the test's fault. Closing the probe's race for good by changing the C probe linked into the daemons: not for a test's sake.

About
: modem-calls

---


<a id="2026-12-23-walleye-builder-the-charger-root-packed-with-its"></a>
### walleye-builder: the charger root packed with its pins kept

Entry date
: 2026-12-23

Done
: walleye-charger-online-on-the-proven-root, placed by the lane coordinator: proven-4-lease's root packed on osfact 0.48.0 from ~/lab-material/walleye/kept-packages/8b06d486 with only the charger-online part added - rootfs 50fa1f0a, twice equal, package list equal to 8b06d486's, the root differing by two files (research charger-root-kept). Queued for the phone; nothing run on it.

Considered
: Packing into the earlier pack-charger folder.

Rejected
: pack-charger holds the unpinned root 8be70f14 of 2026-12-22: a fresh folder was asked, and osfact refuses a second pack into a folder whose pins name other files.

About
: walleye-bootimage

---


<a id="2026-12-23-modem-set-mode-step-built"></a>
### Modem set-mode step built

Entry date
: 2026-12-23

Done
: Item walleye-modem-set-mode-step: the modem run gained the set step (low-power, then online, once) with outcome a-e judged from the kept files, and stock Android's radio state read before the boot and after the way back. Host-proven only (research modem-set-step-built); nothing run on the phone.

Considered
: The set step after the 120 s read: the init's 180 s would not hold both sets at their bounds with the last read and the ids.

Rejected
: Setting the mode back at the run's end: the phone's restart ends the modem's firmware, its storage in that boot is RAM copies with UFS off, and Android sets its radio itself.

About
: modem-calls

---


<a id="2026-12-23-0905-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-23

Done
: walleye-keeper run 46, item walleye-modem-set-mode-run under go 1, used by run 46 (ended 2026-12-23T08:58:53+01:00): bin/attended run modem-boot-on-the-pixel-2 once with WALLEYE_BOOT_IMAGE=modem-radio, image af5cbe0d hashed before the boot, RAM boot only, nothing flashed, 31 of 31 pass - research modem-run-46-set-mode. Outcome (a): the modem accepts low-power, then online; it reads online at the 120 s read, stays up, no DOG_HB; modem-operating-mode passes; the item is done; step modem-registered claimed partial (online, not registered: no SIM). Phone now: Android slot b, stock kept, adb device, battery 100; card, boot chain and both slots' flags equal before and after. Suite not read: no login. The item needs no witness, so backlog-go refused to end a go on it: go 1 lived in its note and ends with the item done. Nothing of the keeper's left running. Surya sat in fastboot on port 3-2 from start to end.

Considered
: next: the coordinator's - a SIM and ModemManager's enable (walleye-modemmanager-reads-mode-5, walleye-modem-call-signalling waits on a SIM placed by the author). Ready for a keeper: walleye-charger-online-on-the-proven-root (rank 10, a root run with its own go), walleye-root-dnsmasq-serves-a-lease (rides that root run), walleye-slot-fallback-run-on-the-packed-plan (rank 20).

About
: modem-calls

---


<a id="2026-12-23-0925-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-23

Done
: walleye-keeper run 47, item walleye-charger-online-on-the-proven-root under go 1, used by run 47 (ended 2026-12-23T09:22:37+01:00): osfact 0.48.0 install now with the lease plan pack-charger-kept/install.toml (e239d309, hashed before; dry run first), RAM boot only, nothing flashed, rc=0 - research charger-root-run-47. Outcome (a): charger-online passes (pmi8998-charger: type USB, online 1); the item is done; step charger-online claimed partial (one cable state). Phone now: Android slot b, stock kept, adb device, boot completed, battery 100. Suite not read: no login. Slot flags after not known yet: Android's bootctl answered 'Failed to get bootctl module' after the boot (it answered before the run); the plan has no slot step. The item needs no witness: go 1 lived in its note and ends with the item done. Surya sat in fastboot on port 3-2 from start to end. Nothing of the keeper's left running.

Considered
: next: walleye-root-dnsmasq-serves-a-lease (rank 11) did not ride this run - go 1 covered the plan as packed, and its proof needs the host to drop its lease first, which the plan does not do: it needs a root run that does, with its own go. Then walleye-slot-fallback-run-on-the-packed-plan (rank 20). For the coordinator: whether bootctl's refusal after a RAM-boot return is worth a read (fastboot getvar reads the flags without it).

About
: walleye-bootimage

---


<a id="2026-12-23-walleye-builder-the-kept-reads-mask-ids-by-their"></a>
### walleye-builder: the kept reads mask ids by their field

Entry date
: 2026-12-23

Done
: Item walleye-redaction-masks-plain-iccid-and-eid: a new module procedures/steps/src/id_fields.rs, called by redact_ids; forms read from libqmi 1.38.0 and ModemManager 1.24.2 sources; 18 tests, failing first on a stub (9 of 12 then), the crate's 777 pass; a captured band-mask fixture; a programmer review whose seven findings were taken (research redact-ids-by-field).

Rejected
: Widening the digit rule to 19-20 and 32 digits: a band mask is as long. Masking by TLV state only: qmicli and mmcli print no TLV. Keeping unnamed TLVs' bytes: libqmi prints them whatever is hidden and nothing says what they hold.

About
: modem-calls

---


<a id="2026-12-23-walleye-builder-the-modem-run-reads-the-sim-card"></a>
### walleye-builder: the modem run reads the SIM card and the network

Entry date
: 2026-12-23

Done
: Item walleye-modem-card-reads-step: procedures/steps/src/modem_card.rs and two steps of the modem run - the card's status with its named outcome, and with a card in that asks for no code the network at once and at 140 s of uptime. Forms read from libqmi 1.38.0 and ModemManager 1.24.2 sources (none captured yet); 13 tests of its own, the crate's 790 pass; the dry run lists the reads as checks 23 and 25 of 33; a programmer review's seven points taken (research modem-card-reads-built). No image built, nothing run on the phone.

Rejected
: Reads at 60 s and 90 s after online, as the item's note says: 90 s after the set is 176 s of the 180 s window, with the ids read still to come. A second online set: the set step's stands. Entering or verifying a PIN in any form: the author is asked. Adding the new reads' seconds to the earlier steps' guards: they are worst-case sums (as the set step decided).

About
: modem-calls

---


<a id="2026-12-23-walleye-builder-the-kernel-and-the-boot-glue"></a>
### walleye-builder: the kernel and the boot glue packed as .deb parts

Entry date
: 2026-12-23

Done
: Packed walleye's [layer] with proven-4's kernel and dtb by lpoco layer pack --format deb, twice equal (research deb-parts-packed; packages and SHA256SUMS in ~/Projects/walleye-build/deb-parts); installed and listed both in a clean trixie container on amd64 with arm64 foreign. The item stays open, waiting on usb0's reader on Debian for the root's pack.

Considered
: Unpacking an arm64 trixie root and installing into it with the host's dpkg --root --force-architecture; giving lpoco layer the Image.gz as its Image so the hook's boot image would fit; a new kernel build to have modules.

Rejected
: The first is not an arm64 dpkg run and proves no more than the foreign-architecture install; the second bends around what the generated hook does not read from [boot] (practice 26: named to the coordinator instead); the third makes a kernel no run has proven - the part is the proven kernel.

About
: walleye-bootimage

---


<a id="2026-12-23-walleye-builder-walleye-on-osfact-0-54-0"></a>
### walleye-builder: walleye on osfact 0.54.0

Entry date
: 2026-12-23

Done
: After rhizoid's bump (#2101): parts/lab/usb-access.toml says usb0 as [[network]]; the four host pack scripts take IMAGE; osfact-alpine-profile.sh and osfact-debian-profile.sh hold the root to the network file osfact composes (asked of osfact compose, a helper in osfact-pack-env.sh, seen refusing a bad root); the switch-root capture renewed from 0.54.0's dry run. Proof packs from the kept packages: 8b06d486 twice (usb0 as a file, as [[network]]), 50fa1f0a for main. An earlier run of the scripts on 0.48.0 was stopped unlanded on the coordinator's word and is carried here.

Considered
: Typing the networkd file's path and lines into the Debian test; packing main's own declaration as the 8b06d486 proof.

Rejected
: The typed path: which file carries the address is osfact's to say, so the test asks compose. Main's declaration for 8b06d486: since #2020 it carries charger-online, so it gives 50fa1f0a; the declaration before #2020 is the one 8b06d486 came from.

About
: walleye-bootimage

---


<a id="2026-12-23-walleye-builder-the-part-rename-was-already-met"></a>
### walleye builder: the part rename was already met by the pin bumps

Entry date
: 2026-12-23

Done
: Took the first ready item, walleye-lab-tools-part-rename; found the pin at lpoco-attended 0.47.45 past lab-tools #597 and no old word in the lab's live files; marked it done with what was read.

Considered
: Renaming the lab's own part() closures and shell helpers too.

Rejected
: They are walleye's own names for a section of captured text, not lab-tools' renamed API: changing them is no part of the item.

About
: walleye-bootimage

---


<a id="2026-12-23-walleye-builder-the-two-debs-install-in-an-arm64"></a>
### walleye builder: the two .debs install in an arm64 trixie, surya's way

Entry date
: 2026-12-23

Done
: Ran surya-lab's check.sh steps with its enter-arm64.sh unchanged and walleye's packages and in-root script; captured the install; recorded research debs-in-arm64-trixie; the item done.

Considered
: A walleye copy of check.sh and enter-arm64.sh in this lab; a Rust check here.

Rejected
: A copy: the way fits both phones, so it is lab-tools' to hold once (proposed), and a second copy would drift; a Rust check here would be that same tool built beside lab-tools.

About
: walleye-bootimage

---


<a id="2026-12-23-steward-lab-inventory"></a>
### steward: the walleye lab's inventory

Entry date
: 2026-12-23

Done
: Read main e8f449a9 in five parts (top-level folders by the steward; images and build/, procedures and tools, host tests, open items by four forks in parallel), reconciled the parts against each other (an entry kept only by an item found answered follows that item; proven-1..3 kept for walleye-proven-image-checks-one-tool's proof), unified the landing groups, checked the Top's counts. Research walleye-lab-inventory, table and README in research/walleye-bootimage/2026-12-23-lab-inventory/. Nothing removed, moved, or run on a phone.

Considered
: One file per part; a markdown table; separating context notes from real doubts in unsure_why row by row

Rejected
: A markdown table: 675 rows read better as TSV for duckdb or awk. Re-reading every keep row's note by hand: the 133 not-kept rows with a note are the doubts a landing reads; the rest are context.

About
: walleye-bootimage

---


<a id="2026-12-23-walleye-builder-lab-cleanup-landing-1"></a>
### walleye-builder: lab cleanup, landing 1 - the lab's own stage 2 root is out

Entry date
: 2026-12-23

Done
: Item walleye-lab-cleanup, group own-ufs-root-stage2 of research walleye-lab-inventory. Out of the repository (git keeps them): [images.ufs-root], -display, -booted-slot, -booted-slot-debug, -production, -production-rw, -production-wdt0 and [kernel_builds.walleye-ufs-on]; build/initramfs-root and its -debug, -display, -production, -rw-write, -wdt0; build/walleye-diag.config; build/initramfs (selftest.sh, udhcpc.script: read only by the removed ufs-root-selftest mode); the procedures rootfs-boots, rw-write, wdt0-state, cmdline-cut-c1 and install-boot with their rehearsals and ten [procedures.*] tables; steps module cmdline_cut.rs, Try::CmdlineCut and Try::Wdt0, the settings constructors and names of all five; tests/host dtb-pon-reboot-mode, rw-root-clean-end, ufs-root-init, -debug-init, -display-init, -production-init, -rw-init, wdt0-init, ramroot-init with their SOURCES.toml rows; cmdline-over-budget.toml's three rows; build-initramfs.sh's ufs-root modes. Six items dropped, each with what was not measured: walleye-stage2-watchdog-kernel, walleye-init-pets-from-first-act, walleye-reboot-reason-fix, walleye-stage2-slot-a-pstore-try, walleye-reboot-send-nc-job-control, walleye-install-flash-boot. Counts before and after: device.toml 1581 to 1324 lines; [procedures.*] tables 36 to 26; [images.NAME] 75 to 68; tracked files 1652 to 1622; lines of all tracked files 214515 to 210881 (counted before this log row and its pages); open items 143 to 138 (six dropped, one opened: walleye-steps-shed-the-stage-2-kinds). Measured on the lab host after the change: procedures/steps 777 tests pass, fmt and clippy clean; walleye-cmdline-budget 9 tests and its run on device.toml pass; walleye-sources, walleye-images-complete (with the lab's SHA256SUMS), walleye-version-words, check-device-toml pass; the five kernel selftests pass; bin/attended check walks the 26 procedures left, each ok; dry runs of modem-boot with WALLEYE_BOOT_IMAGE=modem-radio (33 steps), slot-fallback (12 steps) and osfact install --dry-run of pack-charger-kept's plan pass; osfact pack with --pins and --kept 8b06d486 gives rootfs 8b06d486 from the declaration at 63907c77~1 and 50fa1f0a from this worktree's, each built twice equal, packages equal to pack/packages (run before the last comment-only edits of device.toml). Nothing on the lab disk or the phone was touched. Reviewed by the programmer subagent before landing; its findings taken: the fixed-text slot guard test removed, the go gate test on a literal sha256, false comments corrected, build/initramfs removed.

Considered
: The doubtful rows of the group, each read: [kernel_builds.walleye-ufs-on] - no recipe names its sha256 (f132e0f2) and nothing reads the table by name but tests/host/kernel-build.sh given a NAME; walleye-diag.config - its sha256 is named by that table only; flash_boot.rs's init test - went with the inits, the module stays; walleye-reboot-reason-fix - re-scoped by its own note to a case that did not occur. tests/host/kernel-*-selftest.sh appended their made-up line to walleye-diag.config: they now append to walleye-wdt.config, the checkers treat every fragment but walleye.config alike.

Rejected
: Editing build/walleye-wdt.config's comment that names walleye-diag.config, and build/initramfs-osfact-display/walleye-handover's that names build/initramfs-root/init: the first file's sha256 is in two [kernel_builds.*] tables and the second is packed into a kept ramdisk, so both comments stay as they are. Marking the six items done: the Top's ruling - dropped, with what was not measured.

About
: walleye-bootimage

---


<a id="2026-12-23-walleye-builder-the-modem-run-reads-the-sim-tray"></a>
### walleye-builder: the modem run reads the SIM tray first

Entry date
: 2026-12-23

Done
: Item walleye-modem-run-reads-the-tray-first: procedures/modem-boot-on-the-pixel-2.rs now begins with check 1, stock Android's gsm.sim.state over adb (steps/src/sim_tray.rs, ModemBoot::the_sim_tray_holds_a_card); ABSENT stops the run naming the empty tray, nothing set. Host proof: sim_tray's tests on the line this phone printed (fixtures/stock-getprop-gsm-sim-state-20261223.txt, from research modem-run-43-stock-radio), the entry-order test (the tray before the battery and the first fastboot step; seen failing before the entry changed), and bin/attended run modem-boot-on-the-pixel-2 --dry-run listing it as check 1. cargo fmt, clippy -D warnings, 783 tests pass. Nothing on the phone.

Considered
: Where 'first' is: literally the entry's first line, so an empty tray costs one read and no host check.

Rejected
: See decision 2026-12-23-walleye-modem-run-stops-on-an-empty-tray.

About
: modem-calls

---


<a id="2026-12-23-1505-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-23

Done
: walleye-keeper run 48, item walleye-userdata-holds-surya-way-back under go 1 of its note, used by run 48 (ended 2026-12-23T15:05+01:00): a read only over adb, nothing copied, nothing set, no reboot, nothing flashed - research walleye-userdata-read. Outcome (a): /data has 18.5 GiB free of 51 G, /data/local/tmp is empty, nothing in the lab wipes userdata; /data is file-encrypted. The item stays open, waiting on the coordinator's decision (yes with the copy item, or no). Phone now as found: Android slot b, stock kept, adb device, boot completed. Suite not read: no login. Slot flags not read this run (no fastboot visit): not known yet since run 47. Nothing of the keeper's left running.

Considered
: next: the coordinator's decision on walleye-userdata-holds-surya-way-back and, if yes, the copy item with its own go (its first step: write, restart, read the sum back). Then walleye-root-dnsmasq-serves-a-lease (rank 11): needs a root run where the host drops its lease first, with its own go - not started blind. Then walleye-slot-fallback-run-on-the-packed-plan (rank 20).

About
: walleye-bootimage

---


<a id="2026-12-23-walleye-builder-lab-cleanup-landing-2"></a>
### walleye-builder: lab cleanup, landing 2 - the finished display tries are out

Entry date
: 2026-12-23

Done
: Item walleye-lab-cleanup, group display-finished of research walleye-lab-inventory. Out of the repository (git keeps them): image l7 and its recipe, with l7 in [kernels] test; the procedures display-stripes and display-at-boot with their [procedures.*] tables, their two Settings constructors and names, and CI's two stand-in images; tests/host/display-at-boot-init.sh with its SOURCES.toml row. Seven items dropped, each with what was not measured: walleye-display-identity-client-list-try, walleye-osfact-image-display, walleye-display-late-probe-poll-stripes-rc, walleye-display-handover-driver, walleye-display-backlight-defer-first-write, walleye-display-dsi-whole-tree-dtb-diff, walleye-display-late-answers-capture. One item opened: walleye-steps-shed-the-display-looks. The proof of walleye-upstream-panel-series re-pointed from the removed look to display-smmu-on; build/README.md says the at-boot procedure is gone. Reviewed by the programmer subagent before the commit; its findings taken. Counts before (main at c0ddec3d) and after: device.toml 1324 to 1308 lines; [procedures.*] tables 26 to 24; [images.NAME] 68 to 67; tracked files 1624 to 1621; lines of all tracked files 211228 to 211038 (counted before this log row, the decision, the item rows and the pages); open items 141 to 135. Measured on the lab host after the change, rebased on c0ddec3d: procedures/steps 785 tests and the 5 of its test file pass (1 ignored), fmt and clippy clean; walleye-cmdline-budget, walleye-images-complete (154 readings, the lab's SHA256SUMS read), walleye-version-words and walleye-sources tests and runs pass, check-device-toml passes with lpoco-lab 0.62.8 and 0.63.3; bin/attended check walks the 24 procedures left, each ok, also with only CI's stand-in images; dry runs of modem-boot with WALLEYE_BOOT_IMAGE=modem-radio (34 steps), slot-fallback (12 steps) and osfact 0.54.0 install --dry-run of pack-charger-kept's plan pass. The osfact pack of root 8b06d486 was not run here: walleye-builder runs it after landing. Nothing on the lab disk or the phone was touched.

Considered
: Kept from the group: walleye-dtb-crossover-normaliser-native (verdict keep); walleye-display-panel-sign-judge-from-capture, unblocked - its own doubt says keep it if the display procedure stays, and display-smmu-on stays. Left as they are because they wait on the author or a person (the queue triage, PR #2117, left them to the cleanup, so who closes them is not settled): walleye-display-stripes-try-held, walleye-display-backlight-sysfs-write, walleye-display-at-boot, walleye-display-look-b2. steps display.rs and display_boot.rs stay whole with Try::Display and Try::DisplayBoot (inventory: keep; display_delay, display_smmu and ramroot import display_boot, which imports display). walleye-osfact-image-witnessed still says blocked by the dropped walleye-osfact-image-display: it needs a person, and the queue triage's change takes that blocker off.

Rejected
: Cutting the two looks out of display.rs and display_boot.rs in this landing: a refactor of modules kept procedures import, wider than a removal; item walleye-steps-shed-the-display-looks.

About
: walleye-bootimage

---


<a id="2026-12-23-walleye-queue-triage-of-the-authors-waits"></a>
### The walleye queue's waits on the author, triaged

Entry date
: 2026-12-23

Done
: The steward's queue triage (s-w-qt) went through the 33 open items that waited on the author or carried witness person. Seven are the cleanup's (b-w-lc's display-finished, charger-hang-chain-moot and retire-build-scripts groups) and were left to it; four were already dropped; two matched only by a word (stage). Of the 20 read: two research items filed (walleye-display-seen-by-machine, walleye-nfc-peer-to-peer-with-surya); FREE 12 (nfc-nxp-nci-node, osfact-image-witnessed, touch-text-capture, tone-heard, tas2557-list-reply as build before his post, modem-q6voice-port, deep-sleep-baseline, verified-boot-own-key, busybox-part, ramdisk-by-roof-writer, and the two upstream items, which wait on the upstreams lane, not on him); DROPPED 3 (ramoops-after-unlock, pstore-t4-pon-warm-notifier, dtbo-minimal-try, each with what was not measured); WAITING 5 - hands 4 (modem-sim-registers and modem-call-signalling: a SIM card in the Pixel 2's tray; wdt-pon-control-read: one power+volume-down hold; wdt-bite-pon-reasons-read: power presses and cable pulls), money 1 (get-uart-setup, EUR 39.95).

Considered
: Pointing the cleanup's display items at the new display research too; clearing waits and witness on the freed items.

Rejected
: Touching the cleanup's items: b-w-lc closes them in its own landings (the brief). Clearing waits or witness by a full re-record or a hand edit: the base's records cannot set either to empty (backlog-status keeps waits; set refuses an empty witness), so freed items carry a pointer text in waits and keep witness person - a gap raised to the coordinator, not bent around.

About
: walleye-bootimage

---


<a id="2026-12-23-walleye-builder-the-modem-run-is-told-the-card"></a>
### walleye-builder: the modem run is told the card expectation

Entry date
: 2026-12-23

Done
: Item walleye-modem-run-takes-the-card-expectation: sim_tray::Expect (Card, NoCard, NotSaid) from WALLEYE_MODEM_CARD (argenv contract), ModemBoot::expecting, check 1 judged by it and kept in sim-tray.txt, the card step skipped with none. procedures/steps: fmt, clippy -D warnings, tests pass; dry runs of modem-boot with modem-radio pass with required, none and no word (34 steps), a wrong word is refused; bin/attended check walks every procedure ok. Nothing on the phone. Also this run: #2120 (the tray read first) and lab cleanup landing 2 (#2123) with its after-landing checks.

Considered
: Where a missing word stops: at check 1, not at the entry, so dry runs and bin/attended check need no word.

Rejected
: See decision 2026-12-23-walleye-modem-run-is-told-the-card.

About
: modem-calls

---


<a id="2026-12-23-walleye-builder-lab-cleanup-landing-3"></a>
### walleye-builder: lab cleanup, landing 3 - the DSI crossover tries are out

Entry date
: 2026-12-23

Done
: Item walleye-lab-cleanup, group try-display-dsi-crossover of research walleye-lab-inventory. Out of the repository (git keeps them): the fifteen images display-panel-series-dyndbg, -drmdebug, -xdtb, -xg1..xg5, -xr1..xr6 and -xstub with their recipes and their names in [kernels] test; build/dtb-crossover's g1..g5, r1..r6 and rails-l6-l28 dtsi; build/dts-norm.awk; tests/host/dtb-crossover.sh and dtb-crossover-reverse.sh with their SOURCES.toml rows; six rows of dtb-overlay-targets-stubbed.exempt. One item dropped, with what was not measured: walleye-dtb-crossover-normaliser-native. Re-pointed: the steps boot_image.rs test and the display-smmu-on header's example now name b-r5-smmu-id; build/dtb-crossover/README.md, the tool's line in tools/README.md and its CI step name say what is left. Counts before (main at 57bf0856) and after: device.toml 1308 to 1138 lines; [procedures.*] tables 24 to 24; [images.NAME] 67 to 52; tracked files 1622 to 1607; lines of all tracked files 211564 to 210729 (counted before this log row); open items 135 to 134. Measured on the lab host after the change: procedures/steps 793 tests and the 5 of its test file pass (1 ignored), fmt and clippy clean; walleye-cmdline-budget, walleye-images-complete (124 readings), walleye-version-words, walleye-sources, walleye-dtb-crossover and walleye-dtb-overlay-targets tests, fmt, clippy and the runs on the lab pass, walleye-proven-image proven-4 passes, check-device-toml passes with lpoco-lab 0.62.8 and 0.64.0; tests/host/dtb-overlay-targets-stubbed.sh passes 26 images, 7 not known yet, and its selftest passes; bin/attended check walks the 24 procedures left, each ok; dry runs of modem-boot with WALLEYE_BOOT_IMAGE=modem-radio (34 steps), slot-fallback (12 steps) and osfact 0.54.0 install --dry-run of pack-charger-kept's plan pass. The osfact pack of root 8b06d486 was not run here: walleye-builder runs it after landing. Nothing on the lab disk or the phone was touched.

Considered
: Kept from the group: tools/walleye-dtb-crossover and its CI job (verdict keep; it is also how build/dtb-crossover/s1-dsi-symbol-stub.dtsi was laid into the kept display, NFC, touch and modem dtbs - research/walleye-bootimage/2026-12-01-modem-image/dtb-steps.sh.txt, 2026-12-02-touch-image/dtb-steps.sh.txt; its texts now say one dtsi laid over a dtb). Taken from outside the group: the two crossover tests (keep rows of no group) and the item walleye-dtb-crossover-normaliser-native (a keep row of display-finished, left in landing 2 pending this group); they stood only on the removed groups (decision 2026-12-23-walleye-cleanup-takes-a-groups-readers-with-it), as the inventory's README expected once walleye-display-dsi-whole-tree-dtb-diff closed (dropped in landing 2). dtb-crossover-reverse.sh also proved that s1 changes no property by meaning; s1 is unchanged and dtb-overlay-targets-stubbed.sh still reads each image's dtb for the stub, so that second proof is not run again.

Rejected
: Removing tools/walleye-dtb-crossover: the kept s1 dtsi would have no way to be laid on a new tag's dtb. Trimming dtb-crossover-reverse.sh to its s1 check: it needs the two old dtbs and dts-norm.awk, both there for the finished bisect.

About
: walleye-bootimage

---


<a id="2026-12-23-walleye-builder-lab-cleanup-landing-4-the-old"></a>
### walleye-builder: lab cleanup, landing 4 - the old Alpine root's writer and builder are out

Entry date
: 2026-12-23

Done
: Item walleye-lab-cleanup, group own-alpine-root-stage1 of research walleye-lab-inventory (install-boot and its rehearsal went in landing 1). Out of the repository (git keeps them): images alpine-rootfs, -v3, -v4 and -v1-no-key with their excuses in tests/host/images-outside-test.toml; the procedures install-rootfs and rehearse-install-rootfs with their two [procedures.*] tables, Settings::for_install and the two procedure names; tools/walleye-rootfs and its CI step. Comments and READMEs that named them say where the facts are now ([install.android]: the write run of item walleye-install-write-rootfs). The group has no item row. Two items of later groups dropped on the coordinator's word of 2026-12-23, each with what was not measured: walleye-try-c6 and walleye-part-builds-reboot-nfc-up. Counts before (main at c9706846) and after: device.toml 1138 to 1101 lines; [procedures.*] tables 24 to 22; [images.NAME] 52 to 48; tracked files 1609 to 1601; lines of all tracked files 210812 to 208313 (counted before this log row); open items (open and in progress) 135 to 133. Measured on the lab host after the change: procedures/steps 793 tests and the 5 of its test file pass (1 ignored), fmt and clippy clean; the eighteen tool crates of CI tests, fmt and clippy pass; walleye-cmdline-budget, walleye-images-complete (112 readings, with the lab's SHA256SUMS), walleye-proven-image proven-4 (12 checks), walleye-version-words and walleye-sources runs pass, walleye-enter-qemu skips (no qemu-system-aarch64: not known yet); check-device-toml passes with lpoco-lab 0.62.8 and 0.64.1; sh -n and shellcheck, CI's shell selftests and dtb-overlay-targets-stubbed pass; bin/attended check walks the 22 procedures left, each ok, also with only CI's stand-in images; dry runs of modem-boot with WALLEYE_BOOT_IMAGE=modem-radio (34 steps), slot-fallback (12 steps) and osfact 0.54.0 install --dry-run of pack-charger-kept's plan pass. Reviewed by the programmer subagent before the commit; its two findings (a comment on install.rs, one in rootfs/packages) taken. The osfact pack of root 8b06d486 was not run here: walleye-builder runs it after landing. Nothing on the lab disk or the phone was touched.

Considered
: Kept from the group: rootfs/ whole - tests/host/qrtr-lookup.sh reads the qrtr row of rootfs/pins, and the item's ruling takes rootfs/ last; its packages, runlevels and overlay have no reader now, and slpi_boot.rs only names pins in a comment (the inventory said it reads overlay). What system_a holds was not read. Kept by their own group: image alpine-rootfs-v5 and tools/walleye-ramroot (try-alpine-ramroot). steps install.rs stays whole with Try::Install: flash_boot, rootfs_boot and transport import its slot reads; its Install steps go with item walleye-steps-shed-the-stage-2-kinds. Left alone: walleye-display-at-boot and walleye-display-backlight-sysfs-write.

Rejected
: The group old-board-file in the same landing: kept build scripts still take build-kernel.sh's output and run two of the touch dtb tests (the note of item walleye-old-board-file-retires says which), so it is a change to the modem image's build and wants its own look. Removing rootfs/packages, runlevels and overlay now: the item's ruling takes rootfs/ last.

About
: walleye-bootimage

---


<a id="2026-12-23-1625-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-23

Done
: walleye-keeper run 49, item walleye-glass-android-reference-read under go 1 of its note, used by run 49 (ended 2026-12-23T16:21+01:00): reads over adb on stock Android slot b - research walleye-glass-android-ref. DCS 0x0A = 0x9c with the screen on, no answer with it off; battery current flat while Full on USB. Changed and put back: brightness (14, automatic; the automatic mode has since set 8 itself), a colour matrix in SurfaceFlinger (off again), the screen (left off, Asleep read). No boot of ours, no fastboot, no reboot, nothing flashed, nothing copied. Phone now: Android slot b, stock kept, adb device, screen off. Suite not read: no login. Slot flags not read this run (no fastboot visit): not known yet since run 47. Nothing of the keeper's left running, on the host or on the phone.

Considered
: next: walleye-root-dnsmasq-serves-a-lease (rank 11) is listed ready but its note says to ride the next keeper root run, not a run of its own. Then walleye-keeps-surya-way-back-copy (rank 12, go 1 in its note: push, sum, one restart, sum). Then walleye-slot-fallback-run-on-the-packed-plan (rank 20). For the coordinator: whether USB input current gets an item of its own (two white readings disagree; the white picture unconfirmed), and what the dmesg line mdss_dsi_ack_err_status status=1008000 at each 0x0A read means.

About
: walleye-display-s6e3fa5

---


<a id="2026-12-23-walleye-builder-lab-cleanup-landing-5-the"></a>
### walleye-builder: lab cleanup, landing 5 - the display and touch tries are out

Entry date
: 2026-12-23

Done
: Item walleye-lab-cleanup, seven groups of one kin of research walleye-lab-inventory in one landing (the coordinator agreed to batching by kin): try-display-delay-bisect (8 rows), display-dead-tries (4), try-display-any-order (2), try-display-registers (1), try-display-panel-series-defconfig (1), touch-z21-retired (3), try-touch-defconfig (1). All twenty rows went; no group was left out. Out of the repository (git keeps them): images b-d15, b-d25, b-d35, b-d50, b-s5, b-r2, b-rp2, b-q5, display-panel-series-defconfig and touch-defconfig with their recipes and their names in [kernels] test (none is a kept image's recipe control); the procedures display-delay-bisect and touch-events-on-z21 with their two [procedures.*] tables, Settings::for_display_delay and ::for_touch, the two procedure names and the delay bisect's stand-in images in CI's attended-tries job; the key modules_of_display-panel-series-defconfig; tests/host/display-delay-init.sh, display-regs-init.sh, display-reset-gpio-single-claimant.sh, dtb-display-pinctrl-labels.sh and dtb-display-splash.sh with their SOURCES.toml rows (the doubt on the gpio and pinctrl checks, no caller, is settled by the Top's ruling on host tests without a caller). One item dropped, with what was not measured: walleye-touch-events-ask-outside-the-window. Re-pointed: the steps test that read the touch entry file now reads touch-guided-on-the-pixel-2.rs; the two module-count tests read the defconfig image's 15 from tests/fixtures/device-toml/at-463f383b.device.toml. Notes: walleye-steps-shed-the-display-looks (title and proof widened to what is newly unused), walleye-parts-into-topics (touch-defconfig no longer a row). build/README.md, kernel/README.md and comments of device.toml, display_delay.rs and touch.rs say what is left.
Counts before (main at 6be97491) and after: device.toml 1101 to 984 lines; [procedures.*] tables 22 to 20; [images.NAME] 48 to 38; tracked files 1605 to 1598; lines of all tracked files 208407 to 207911 (counted before this log row); open items (open and in progress) 133 to 132.
Measured on the lab host after the change, rebased on 6be97491 (the eighteen tool crates and the shell selftests run on 7916a594, the commit between changes one item note): procedures/steps 793 tests and the 5 of its test file pass (1 ignored), fmt and clippy clean; the eighteen tool crates of CI tests, fmt and clippy pass; walleye-cmdline-budget, walleye-images-complete, walleye-version-words, walleye-sources runs and walleye-proven-image proven-4 pass, walleye-enter-qemu says not known yet (exit 2); sh -n and shellcheck, CI's shell selftests and bin/check-device-toml.sh pass; bin/attended check walks the 20 procedures left, each ok, also with only CI's stand-in images; dry runs of modem-boot with WALLEYE_BOOT_IMAGE=modem-radio (34 steps), slot-fallback (12 steps) and osfact 0.54.0 install --dry-run of pack-charger-kept's plan pass. The osfact pack of root 8b06d486 was not run here: walleye-builder runs it after landing. Reviewed by the programmer subagent before landing; its three findings taken (a false sentence on walleye-steps-shed-the-display-looks, the users of Try::Touch in settings.rs, the header comments of display_boot.rs and display_delay.rs). Nothing on the lab disk or the phone was touched.

Considered
: Kept, by their own rows: images b-d5 (B-r5's control) and z21 (kept image, touch-guided's default); steps display_delay.rs whole (display_smmu and ramroot import score and Row) and touch.rs whole (the guided test), their unused parts noted on walleye-steps-shed-the-display-looks; tests/host/kernel-touch-f12.sh, which reads the touch-defconfig build folder on the lab disk, not the image row. build/initramfs-mainline/init-display-regs, display-regs.list and display-regs-times are read by nothing now that b-q5 and their test are gone, but the folder's row is keep and names its retired inits a removal of their own (retired-mainline-inits): left for it. init-display-delay stays: it is what b-d5's ramdisk was made with. Left as they are: walleye-display-at-boot, walleye-display-backlight-sysfs-write and the items that wait on the glass research; walleye-procedures-on-step-groups (keep; its delay bisect and touch parts were done and run before their procedures went, only UFS is left of it). [procedures.display-smmu-on-on-the-pixel-2] keeps its modules_of_IMAGE mechanism with no key using it.

Rejected
: Excising DisplayDelay, Try::DisplayDelay and Try::Touch in this landing: both modules are in the modem boot's and the way back's closure, a refactor wider than a removal; noted on walleye-steps-shed-the-display-looks. Removing init-display-regs and its two lists with b-q5: their folder's row is keep.

About
: walleye-bootimage

---


<a id="2026-12-23-1700-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-23

Done
: walleye-keeper run 50, item walleye-keeps-surya-way-back-copy under go 1 of its note, used by run 50 (ended 2026-12-23T16:55+01:00): outcome (a) - research walleye-way-back-copy. Pushed surya's way-back archive over adb to /data/local/tmp/surya-way-back/surya-way-back.tar.zst (688858621 bytes); sha256 f1a46ab7...d98d read on the phone before and after one adb reboot. Changed on the phone: that one file and its folder, kept on purpose; one Android restart. No boot of ours, no fastboot, nothing flashed. Phone now: Android slot b, stock kept, adb device (shell, not root, since the restart), boot completed. Suite not read: no login. Slot flags not read this run (no fastboot visit): not known yet since run 47. Nothing of the keeper's left running, on the host or on the phone.

Considered
: next: walleye-slot-fallback-run-on-the-packed-plan (rank 20) is the next ready row. For the coordinator: send surya's coordinator the path and the sum for surya-lab's row, then close walleye-keeps-surya-way-back-copy (it waits only on that). Still open from run 49: whether USB input current gets an item, and the mdss_dsi_ack_err_status line.

About
: walleye-bootimage

---


<a id="2026-12-23-walleye-builder-glass-read-procedure"></a>
### walleye-builder: the glass read procedure and its rehearsal

Entry date
: 2026-12-23

Done
: Item walleye-glass-read-procedure. Looked around: the display try (display_smmu.rs) boots and judges a display image; the guided touch test's glass (touch_glass.rs FbGlass) sends a frame to /dev/fb0 and reads it back by sha256 over a `Line`; a DRM state a phone printed existed in the lab's material (run 20261130-195140) and is now a fixture. Built on those: steps/src/glass_read.rs (the commands, the parsers, the three readings, the side-by-side; 19 tests), steps/src/glass_fake.rs (a fake phone answering in the kernel's print formats), the two entry files, Try::GlassRead and its two tables in device.toml, one stand-in image for CI's dry run. A researcher read the kernel's formats at the lab's tag; the programmer's review found that the vsync sign claimed more than is counted (blanked, and with no capture open, the encoder counts nothing), that the fake hid it, and that a hung command lost the reading's text: all three fixed, the kernel lines read again by the builder, the tests rewritten to expect "not known yet". Checks: cargo test (steps crate), fmt, clippy -D warnings, bin/attended check, the rehearsal's real run 25 of 25 against the fakes, the capture command's shape tried on the host's sh (ends after its seconds, refused or not). Not done: nothing ran on the phone; the tests were written with the code, not seen failing first; the host's sh is not busybox ash; the language server did not serve this worktree, so the Rust was read as text. Landing: main moved three times under the branch; cleanup landing 5 took out display-panel-series-defconfig, the image this procedure was declared on, so it is declared on display-panel-series; the sources gate refused a constant as a check source, so each check names its research row as a literal.

About
: walleye-display-s6e3fa5

---


<a id="2026-12-23-walleye-builder-lab-cleanup-landing-6"></a>
### walleye-builder: lab cleanup, landing 6 - the early boot tries are out

Entry date
: 2026-12-23

Done
: Item walleye-lab-cleanup, four small groups of one kin (the early boot tries) of research walleye-lab-inventory in one landing (the coordinator agreed to batching by kin). No group was left out. Out of the repository (git keeps them): banner-z5-z6-tries, all eight rows - tests/host/banner-check.sh, banner-loop-check.sh, banner-shell-check.sh and their three selftests, z5-console-selftest.sh, z6-loop-selftest.sh, the two captured banners only they read (tests/fixtures/phone-text/banner-loop-z6-try1.cap and banner-shell-z5b-try2.cap, copies of captures kept under research/) and the three selftest lines of CI's host-checks step. vendor-facts-vf-tries, all eight rows - massstorage-read.sh, vendor-facts-poll, -read, -selftest, -poll-selftest, -poll-selftest-vf4, window-payload-read and -selftest. retired-vendor-gadget, all four rows - build/initramfs-vendor, -vendor3, -vendor4, -vendor5 (20 files). charger-hang-chain-moot, the six remove rows - c5-loader-selftest.sh, restart-check.sh, restart-selftest.sh, and items walleye-try-c4 and walleye-charger-init-bisect dropped, not done (the Top's ruling and the coordinator's word of 2026-12-23: moot, the charger is online on the proven kernel, research charger-root-run-47; not measured: c4's charger probe at its point and the c6 hang itself). walleye-try-c6, the third, was dropped before this landing. Taken from a later group (retired-mainline-inits): tests/host/mainline-acm-up.sh, which read its window through massstorage-read.sh. All removed scripts lost their tests/host/SOURCES.toml rows. Re-pointed: the step claims stock-kernel-runs-our-init and banner-on-console (build/claim-steps.sh and data/steps.json) now name docs' proof ids massstorage-window-read and banner-seen, their runs unchanged. AGENTS.md's phone-state line no longer names restart-check or the window readers; build/README.md has one retired paragraph. Superseded: decision 2026-11-18-walleye-restart-gate-before-charger-try, which still required the removed restart-check.sh (decision 2026-12-23-walleye-charger-restart-gate-is-overtaken). Reviewed by the programmer subagent before landing; its findings taken (a false sentence in build/README.md, that standing decision, two wordings here).
Counts before (main at fde172e8) and after: device.toml 984 lines, unchanged; [procedures.*] tables 20, unchanged; [images.NAME] 38, unchanged; tracked files 1598 to 1556; lines of all tracked files 207914 to 205401 (counted before this log row and the decision); open items (open and in progress) 132 to 130. Superseded: decision 2026-11-18-walleye-restart-gate-before-charger-try, which still required the removed restart-check.sh (decision 2026-12-23-walleye-charger-restart-gate-is-overtaken). Reviewed by the programmer subagent before landing; its findings taken (a false sentence in build/README.md, that standing decision, two wordings here).
Measured on the lab host after the change, on 683e7f90 (main then gained fde172e8, records only): procedures/steps 793 tests and the 5 of its test file pass (1 ignored), fmt and clippy clean; the eighteen tool crates of CI: 275 tests, fmt and clippy pass; walleye-cmdline-budget, walleye-images-complete, walleye-version-words, the three walleye-sources runs and walleye-proven-image proven-4 pass, walleye-enter-qemu says not known yet (exit 2); sh -n and shellcheck over 186 scripts, CI's shell selftests, bin/check-device-toml.sh and tests/ci pass; build/check-init-serials.sh reads 21 serial lines (38 before), all right; bin/attended check walks the 20 procedures, each ok, also with only CI's stand-in images; dry runs of modem-boot with WALLEYE_BOOT_IMAGE=modem-radio (34 steps), slot-fallback (12 steps) and osfact 0.54.0 install --dry-run of pack-charger-kept's plan pass. The osfact pack of root 8b06d486 was not run here: walleye-builder runs it after landing. No Rust, procedure or image changed. Nothing on the lab disk or the phone was touched. Superseded: decision 2026-11-18-walleye-restart-gate-before-charger-try, which still required the removed restart-check.sh (decision 2026-12-23-walleye-charger-restart-gate-is-overtaken). Reviewed by the programmer subagent before landing; its findings taken (a false sentence in build/README.md, that standing decision, two wordings here).

Considered
: Kept: tests/host/charger-check.sh (its row is fold-into-part-or-topic, not remove; its items are now closed, so the fold into tests/health/base/charger-online.sh is free to be its own piece) with charger-selftest.sh and charger-typed-selftest.sh; the fixture banner-z6-try1.cap, which phone-state-selftest.sh reads; phone-state.sh. build/initramfs-mainline: none of these four groups covers it, so init-display-regs, display-regs.list and display-regs-times stay for retired-mainline-inits, and init-c5, init-z5 and init-z6 are now read by no test or build of their own (their selftests went; check-init-serials.sh still reads every init by glob). Seen, not changed: build/claim-steps.sh is behind data/steps.json (a re-run would put modem-seen and modem-registered back to open and charger-online back to its c3 claim); walleye-charger-init-bisect's note holds a candidate upstream finding (qcom_smbx.c clears the Type-C role mask where its comment says UFP) that no upstream item records.

Rejected
: Pointing the two step claims at their research rows: each claim already names that row as its run, and claim-steps.sh takes docs' proof id as a done claim's proof. Keeping mainline-acm-up.sh for its own group: it would name a reader that is gone, and its own row is remove with no doubt. Removing the now unread inits of initramfs-mainline here: the folder's row is keep and names its retired inits a removal of their own.

About
: walleye-bootimage

---


<a id="2026-12-23-1737-walleye-coordinator-how-it-stands"></a>
### Walleye coordinator: how the lane stands at the limit, 2026-12-23 17:37

Entry date
: 2026-12-23

Done
: Phone: Android slot b, lease free, no run in flight; no phone run before the limit's reset (19:20 local, the Top). Today landed: the modem stays up (run 42), leaves factory-test with the HTC radio item (run 45), goes online (run 46, #2084); the charger works on the proven kernel (run 47); /data read (run 48) and surya's way back copied there (run 50, #2143; decision 2026-12-23-walleye-userdata-holds-surya-way-back-tell-surya-before-a-wipe); the glass reference 0x0A = 0x9c lit (run 49, #2137); osfact 0.54.0 with root 8b06d486 byte-equal (#2102); the card reads, the tray check and the card expectation (#2096, #2120, #2126); the waiting-items triage (#2117); the lab inventory (#2110) and cleanup landings 1-6 (#2114, #2123, #2131, #2136, #2142, #2147). NEXT, in order: (1) the cleanup builder b-w-lc2 restores [images.display-panel-series-defconfig] (removed in #2142 though walleye-glass-read-known-case names it; its file still sums f954ffb3); (2) its landing for the eight removed things open items still name (walleye-ufs-on for walleye-slot-fallback-run-on-the-packed-plan first; the Top's list); (3) cleanup landing 7 and on; then the queue step and device.toml; then walleye-image-install-migration (image-install v0.1.0, the held edges). Ready beside it: walleye-glass-read-known-case once (1) lands (go in its note, #2149); walleye-open-items-name-what-exists-check (rank 8); walleye-rendered-pages-marked-generated (rank 8); walleye-tables-toml-not-own (rank 9, brings waits_kind; then ikb backlog-free clears the triage's freed items). Waiting on the author: the SIM card in the tray (the first card run is ready to find it itself); a webcam (EUR 20-40) is his choice, nothing waits on it.

About
: walleye-bootimage

---


<a id="2026-12-23-walleye-builder-where-the-cleanup-stands"></a>
### walleye-builder: where the lab cleanup stands, and the panel-series-defconfig image restored

Entry date
: 2026-12-23

Done
: RESTORED in this landing: [images.display-panel-series-defconfig] and its recipe exactly as before landing 5 (683e7f90~1: path, kernel_tag int/walleye/ufs-off-panel-series/v7.3/4, sha256 f954ffb3...91b0, control display-panel-series), its name in [kernels] test, modules_of_display-panel-series-defconfig = 15 in [procedures.display-smmu-on-on-the-pixel-2], and kernel/README.md's line. Landing 5 had removed it on the inventory's verdict though open item walleye-glass-read-known-case names it as the known case (the image the author saw lit): the group's check looked at procedures, tests and recipes, not at open items' notes. Checked: the file on the lab disk sums to f954ffb3; make land-check rebuilt it from its recipe equal to its declared sha256 (its kernel a7a8c11b, ramdisk 6522e290 and the control's dtb fb5ed14e were no longer in the store: taken once from the image files' own unpacked parts as the seed); steps 810 tests pass; check-device-toml and bin/attended check pass. Left as they are, the glass builder's: [procedures.glass-read-on-the-pixel-2] image and its comment saying landing 5 took the image out. LANDED before this (walleye-lab-cleanup, all with CI green, the three dry runs and root 8b06d486 from 63907c77~1 / 50fa1f0a from main after each): landing 1 #2114, 2 #2123, 3 #2131, 4 #2136, 5 #2142, 6 #2147; also #2120 (the tray read first) and #2126 (the card expectation). NEXT, in this order (the coordinator's word 2026-12-23): (a) the landing for the removed things open items still name - prepared on branch builder/cleanup-names-open-items-keep by a subagent, not landed: walleye-ufs-on first (does the packed slot-fallback plan need it), touch-defconfig, ufs-root, alpine-rootfs, display-at-boot (proof rewritten to the glass read, not restored), touch-events-on-z21, build/initramfs/selftest.sh, tools/walleye-rootfs; (b) landing 7 - try-alpine-ramroot, ml-pstore-tries, retired-mainline-inits, retired-config-fragments, retired-bisect-series (build/series moves to research/), retired-one-shots, overlay-older-checks - prepared on builder/walleye-lab-cleanup, not landed; (c) landing 8, the procedure tries (try-transport, try-reboot-twice, try-cmdline-cut, try-ufs-matched, try-slpi-boot, try-nfc-boot, proven-1-health, try-procedures-retired, try-board-gpio, try-upstream-tries); (d) landing 9, the rest (pmic-superseded-by-v1, modem-runs-40-46-answered, stale-early-items-answered, proven-image-tool, ufs-z11-readonly, osfact-nfc-image, gadget-up-into-rust, old-board-file's removable parts); (e) the queue step (open items naming removed procedures, walleye-pmic-wdt-proof's blocked_by); (f) device.toml. Every landing from now prints the open items that name what it removes.

Considered
: Whether the glass procedure's table should point back at the restored image: its builder's and the coordinator's choice, not this landing's.

Rejected
: Restoring the removed display-panel-series-x* bisect images with it: nothing open names them.

About
: walleye-bootimage

---


<a id="2026-12-23-walleye-builder-cleanup-names-open-items"></a>
### walleye-builder: the cleanup's removed things that open items name, each looked at

Entry date
: 2026-12-23

Done
: Looked, on the walleye coordinator's ask (the Top's check, matched by name), at every open and in-progress item naming something the six landings of walleye-lab-cleanup removed; also searched by every removed path, base name and table name, with word boundaries, and by the plain words for the removed things. Nothing is brought back and nothing is dropped; four items rewritten. Removed thing | items naming it | what was done. (1) kernel build walleye-ufs-on | walleye-slot-fallback-run-on-the-packed-plan, walleye-modem-on-composed-base, walleye-root-dnsmasq-serves-a-lease: all match only inside the id walleye-ufs-on-the-base-stage-go; not needed - the packed plan's boot part is proven-4-lease's kernel 90c13323 (parts/kernel on the lab disk, hashed), the removed table declared f132e0f2 of tag int/walleye/ufs-on/v7.3/1, and neither the plan files nor [procedures.slot-fallback-on-the-pixel-2] names it; left. (2) image display-panel-series-defconfig | walleye-glass-read-known-case (restored by walleye-builder in a landing of its own), walleye-parts-into-topics: note rewritten. (3) image touch-defconfig | walleye-parts-into-topics: note rewritten, not restored (the TOUCH part is done, run 33). (3b) images ufs-root* | walleye-parts-into-topics (names the retired fragment build/walleye-ufs-root.config), walleye-charger-fg-checks-on-the-base (captured text of a ufs-root run), walleye-steps-shed-the-stage-2-kinds (its own subject: what is left behind): passing, left. (4) images alpine-rootfs* | walleye-modem-boot-takes-osfact-push: only inside decision ids; the modem boot pushes images-modem/modem-mm-rootfs.tar; left. (5) procedure display-at-boot | walleye-display-at-boot: note and proof rewritten to the glass read; walleye-display-backlight-sysfs-write, walleye-steps-shed-the-display-looks: say it went, left. (6) procedure touch-events-on-z21 and the delay bisect, images b-r2, b-rp2 | walleye-procedures-on-step-groups: note and proof rewritten to UFS, the only part left. (7) build/initramfs/selftest.sh | walleye-ipa-checks-selftest-runs, walleye-charger-fg-checks-on-the-base, walleye-host-selftests-in-ci: only the base name matched (each names other selftests; no removed script sourced lab-tools' lib.sh); left. (8) tools/walleye-rootfs | walleye-proven-image-asks-osfact-library, walleye-composed-base-root-login, walleye-tas2557-builds-review-left: only base names matched (Cargo.toml, cli.rs, main.rs); left. (found by the sweep) procedure cmdline-cut-c1 | walleye-way-back-measures-in-the-other-boots: title and note rewritten to slpi-boot and reboot-twice. (sweep) rootfs-boots, rw-write, wdt0-state, install-boot | walleye-steps-shed-the-stage-2-kinds: says they went; walleye-checks-name-their-sources: its proof (3) names checks of rootfs-boots and the stage 2 run by number, part of the host part its note says is done; left. (sweep) image l7 | walleye-upstream-panel-series and walleye-steps-shed-the-display-looks: history, left. (sweep) walleye-open-items-name-what-exists-check quotes the removed names as its examples; left.

Considered
: Restoring any removed thing: none is run or read by an open item's proof. The glass read's procedure waits on the known case, so walleye-display-at-boot's waits and blocked_by are left for the coordinator, whose items these are.

Rejected
: Restoring display-at-boot-on-the-pixel-2 for walleye-display-at-boot's proof: it ends in a person's look, which decision 2026-12-23-walleye-glass-read-by-the-panel-s-own-answer replaced. Dropping walleye-procedures-on-step-groups: UFS ufs-matched is still on its own boot.

About
: walleye-bootimage

---


<a id="2026-12-23-walleye-builder-lab-cleanup-landing-7-the"></a>
### walleye-builder: lab cleanup, landing 7 - the retired roots, inits and fragments are out

Entry date
: 2026-12-23

Done
: Item walleye-lab-cleanup, seven small groups of one kin (retired roots, inits and build leftovers) of research walleye-lab-inventory in one landing (the coordinator agreed to batching by kin). No group was left out. Out of the repository (git keeps them):
try-alpine-ramroot: images b-a5 (with its recipe) and alpine-rootfs-v5 (with its excuse in tests/host/images-outside-test.toml), tools/walleye-ramroot with its CI step, build/initramfs-ramroot/init, the procedure alpine-login-on-the-glass with its [procedures.*] table, Settings::for_ramroot and the procedure name (tests/host/ramroot-init.sh went in landing 1). ramroot.rs stays whole with Try::Ramroot: boot_image imports its trouble lines; the rest is noted on walleye-steps-shed-the-display-looks (title and proof widened). The kept tests/host/osfact-display-ramdisk.sh read [images.b-a5.recipe] in device.toml: it now reads it in the kept past manifest tests/fixtures/device-toml/at-463f383b.device.toml; the b-a5 ramdisk stays in the lab's images-display-ramroot/boot-b-a5.img.
ml-pstore-tries, all five: ml3-ramoops-read.sh, ml4-bin-table.sh, ml5-bin-table.sh, pstore-t1-read.sh, pstore-t3-read.sh.
retired-mainline-inits: ffs-acm-up.sh and mainline-light-up.sh (mainline-acm-up.sh went in landing 6), and fifteen inits and lists of build/initramfs-mainline that no build, test or open item reads and no declared image's ramdisk packs: init-display-regs, display-regs.list, display-regs-times, init-c5, init-z4, init-z5, init-z6, init-ml, init-ml4, init-ml5a, init-ml5b, init-pk5g, init-pk5l, init-t1, init-t3. Measured: the ramdisks of the 31 declared boot images found on the lab disk were unpacked in scratch and none of their files is byte-equal to one of the fifteen (init-wdt1 and init-display-delay, the known cases, were found packed).
retired-config-fragments, both: walleye-drv2624.config, walleye-fg.config.
retired-bisect-series, both: build/series/ (thirteen files) moved unchanged to research/walleye-bootimage/2026-12-23-lab-inventory/series/ with a pointer in build/README.md (the Top's ruling); fdt-bisect-xa-left.txt removed.
retired-one-shots: build/claim-steps.sh (it was behind data/steps.json; a re-run would have rolled claims back).
overlay-older-checks: tests/host/dtb-overlay-stub-refs.sh.
All removed tests lost their tests/host/SOURCES.toml rows. The step claims crash-window and gadget-enumerates named a removed test as proof and now name docs' proof ids crash-window-read and gadget-enumerates, their status and runs unchanged. Item notes: walleye-checks-name-their-sources (proof point 3 no longer names the removed readers' paths), walleye-old-board-file-retires, walleye-retire-build-scripts, walleye-steps-shed-the-display-looks. No item was dropped: these groups hold no item row.
Open items naming a removed thing, searched in title, note, proof and waits before the edits: tools/walleye-ramroot or the ramroot module - walleye-retire-build-scripts and walleye-steps-shed-the-display-looks (neither needs it); tests/host/ml3-ramoops-read.sh and pstore-t*-read.sh - walleye-checks-name-their-sources (its host part is done); build/claim-steps.sh - walleye-old-board-file-retires and walleye-lab-cleanup; build/series - walleye-lab-cleanup; every other removed file, image and table - none.
Counts before (main at 7a675feb) and after: device.toml 1003 to 974 lines; [procedures.*] tables 22 to 21; [images.NAME] 38 to 36; tracked files 1563 to 1529; lines of all tracked files 207684 to 204711 (counted before this log row); open items (open and in progress) 129 to 129.
Measured on the lab host after the change: procedures/steps 810 tests and the 5 of its test file pass (1 ignored), fmt and clippy clean; the seventeen tool crates of CI tests, fmt and clippy pass; walleye-cmdline-budget, walleye-images-complete, walleye-version-words, the three walleye-sources runs and walleye-proven-image proven-4 pass, walleye-enter-qemu says not known yet (exit 2); sh -n and shellcheck over 177 scripts, CI's shell selftests, bin/check-device-toml.sh and tests/ci pass; build/check-init-serials.sh reads 13 serial lines, all right; bin/attended check walks the 21 procedures, each ok, also with only CI's stand-in images; dry runs of modem-boot with WALLEYE_BOOT_IMAGE=modem-radio (34 steps), slot-fallback (12 steps) and osfact 0.54.0 install --dry-run of pack-charger-kept's plan pass; make land-check passes (no image changed: nothing to rebuild). The re-pointed ramdisk test passes on a display ramdisk built in scratch from the current files and b-a5's modules, and refuses another image's ramdisk as BA5_RAMDISK. The osfact pack of root 8b06d486 was not run here: walleye-builder runs it after landing. Nothing on the lab disk or the phone was touched. Reviewed by the programmer subagent before the commit; its two findings (two module comments still naming the login on the glass, this item's claim-steps rule) taken.

Considered
: Kept: init-wdt2 (open item walleye-wdt-pon-bites-procedure builds wdt2 from it), init-z10 (open item walleye-pmic-wdt-z10-read-pon-regs and two tests), init-z11 (the ufs-lsblk tests), init-late (display-late-probe.sh and the dtb and reboot_hold notes), init-banner (the packed inits' comments name it as the banner line's form), init-wdt1, init-z14, init-display, init-display-delay, pon-block and udhcpd-z14.conf (built from or packed). dtb-overlay-stub-refs.sh was read beside dtb-overlay-targets-stubbed.sh: they do not check the same thing (the removed one looked for our own enabled nodes pointing a pre-probe property at a stub; the kept one looks that every label the vendor dtbo targets is a stub), so the inventory's replaced_by does not hold; it went by the Top's ruling on host tests without a caller. Seen, not changed: tests/host/osfact-display-ramdisk.sh fails on the ramdisk kept in the lab's osfact-display/parts (its /init differs from slpi's of today plus the two additions), before and after this change.

Rejected
: Leaving try-alpine-ramroot out because a kept test read image b-a5's recipe: the past manifest holds the same value, and earlier landings re-pointed tests the same way. Keeping the nine inits beyond the six the earlier landings named: the inventory's ramdisk row names them retired too, and their only readers were removed tests. Excising ramroot.rs's unused steps here: a refactor wider than a removal (noted on walleye-steps-shed-the-display-looks).

About
: walleye-bootimage

---


<a id="2026-12-23-1935-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-23

Done
: walleye-keeper run 51, item walleye-glass-read-known-case under go 1 of its note, used by run 51 (ended 2026-12-23T19:31+01:00): research walleye-glass-known-case-run-51. display-panel-series-defconfig (f954ffb3) booted once from memory, nothing flashed; its 15 modules ok, SMMU on, no fault, connected, drm up; the procedure stopped at check 10 on its own count (15 of 12), so no reading was taken: L, C, E, B not known yet. Way back passed. Phone now: Android slot b, stock kept, adb device (root, from the run), boot completed; surya's way-back archive sum read equal (f1a46ab7...d98d). Slot flags read before the boot: current b, a unbootable, b successful, retry 0. The boot's console: not known yet (pstore empty). Suite not read: no login. Nothing of the keeper's left running, on the host or on the phone.

Considered
: next: a build - Settings::for_glass_read takes modules_of_IMAGE (as for_display_smmu; for_osfact_display_nfc and the rehearsal read the count the same way), with a test that the image WALLEYE_BOOT_IMAGE names is checked against its own count; then a new go for the same run. Next ready row otherwise: tad q ready. Still open from run 49: whether USB input current gets an item, and the mdss_dsi_ack_err_status line.

Rejected
: Changing the count or adding the key to the glass-read table myself and running again: a check is not narrowed after a stop by the keeper, the key would not be read by for_glass_read anyway, and the go was for one run.

About
: walleye-display-s6e3fa5

---


<a id="2026-12-23-walleye-builder-lab-cleanup-landing-8-the"></a>
### walleye-builder: lab cleanup, landing 8 - the procedure tries with no open item are out

Entry date
: 2026-12-23

Done
: Item walleye-lab-cleanup, the procedure-try groups of research walleye-lab-inventory, one landing (the coordinator agreed to batching by kin). Out of the repository (git keeps them):
try-transport: the rehearsal only (procedures/rehearse-transport-on-the-pixel-2.rs, its table, Settings::for_rehearse_transport and the procedure name); transport-on-the-pixel-2 stays as the check after a lab-tools bump (the Top's ruling).
try-nfc-boot, both rows: procedures/nfc-boot-on-the-pixel-2.rs, its table, Settings::for_nfc_boot, Try::NfcBoot, the name, the entry's source test, CI's images-nfc stand-in. nfc_boot.rs stays (the osfact display-and-NFC procedure runs its steps).
proven-1-health, all four rows: the procedure, its table, steps proven_health.rs, tests/host/proven-health-selftest.sh with its CI step and SOURCES row, CI's images-proven-1 stand-in, Try::ProvenHealth and the settings only it read (check_wait, root_poll, root_slack). Its host tests of the two checks that stay, display-boot-clean.sh and kernel-from-proven-list.sh, moved to tools/walleye-health-roots (decision 2026-12-23-walleye-proven-1-health-procedure-goes).
try-board-gpio, both rows: image board-gpio with its recipe and [kernels] entry, [kernel_builds.walleye-ufs-off-board-dyndbg], its exempt line; boot_image's two tests name image board.
try-upstream-tries, all three: images upstream-tries and upstream-tries-noclkignore with their recipes and [kernels] entries, build/walleye-upstream-tries.config; kernel/README says so. The list ufs-off-upstream-tries and its topics stay.
Kept, whole groups: try-reboot-twice and try-slpi-boot with try-procedures-retired (open item walleye-way-back-measures-in-the-other-boots: its proof is a source test per entry, slpi-boot and reboot-twice; the two rehearsals stay with their groups); try-ufs-matched (walleye-procedures-on-step-groups' proof runs ufs-matched-image, and walleye-ufs-pin-capture-fixture waits on the next UFS try run). try-cmdline-cut had nothing left (landing 1).
No item was dropped.
Open items naming a removed thing, searched in id, title, note, proof, waits, blocked_by and hardware: transport rehearsal - none; nfc-boot and proven-1-health (procedure, table, module, selftest) - walleye-lab-cleanup only; board-gpio, its kernel build, the config fragment and upstream-tries-noclkignore - none; image upstream-tries - walleye-gcc-sync-state-pending-consumers and walleye-q6afe-fix-exercised, both as history (neither proof reads the image). walleye-nfc-nxp-nci-node's proof runs tests/health/base/nfc-present.sh, which stays. walleye-steps-shed-the-display-looks now names the dead code left in nfc_boot.rs and transport.rs.
Counts before (main at 1e26f295) and after: device.toml 991 to 921 lines; [procedures.*] tables 21 to 18; [images.NAME] 37 to 34; tracked files 1529 to 1525; lines of all tracked files 204734 to 203435 (counted before this log row); open items (open and in progress) 130 to 130.
Measured on the lab host after the change: procedures/steps 787 tests and the 5 of its test file pass (1 ignored), fmt and clippy clean; the seventeen tool crates' tests, fmt and clippy pass; walleye-cmdline-budget, walleye-images-complete, walleye-version-words, the three walleye-sources runs and walleye-proven-image proven-4 pass, walleye-enter-qemu says not known yet (exit 2); sh -n and shellcheck over 176 scripts, CI's shell selftests, bin/check-device-toml.sh and tests/ci pass; bin/attended check walks the 18 procedures, each ok, also with only CI's stand-in images; dry runs of modem-boot with WALLEYE_BOOT_IMAGE=modem-radio (34 steps), slot-fallback (12 steps) and osfact 0.54.0 install --dry-run of pack-charger-kept's plan pass; make land-check passes (no image changed). The osfact pack of root 8b06d486 was not run here: walleye-builder runs it after landing; no file a part packs was changed. Nothing on the lab disk or the phone was touched. Reviewed by the programmer subagent before the commit: no kept thing broken; its three findings (the dead-code note, two stale comments) taken.

Considered
: The rehearsals of slpi-boot and reboot-twice could go alone (the open item names only the two real entries): left, so each group goes or stays whole. display-boot-clean.sh is not in the composed root's suite: with proven-1-health gone it reaches the phone only as a tests/health file, its signs judged by the display try and the glass read.

Rejected
: Excising the steps of nfc_boot.rs and transport.rs that no procedure runs: a refactor of a kept module, wider than a removal (noted on walleye-steps-shed-the-display-looks). Removing walleye-way-back-measures-in-the-other-boots with its two boots: its proof reads them.

About
: walleye-bootimage

---


<a id="2026-12-23-walleye-module-count-from-image"></a>
### the display modules come from the image's own list

Entry date
: 2026-12-23

Done
: Item walleye-module-count-from-the-image: new steps module image_modules.rs; display-smmu-on, osfact-display-nfc, glass-read and its rehearsal read the list; the modules and modules_of_IMAGE keys gone; CI's dry run makes stand-in images from the captured lists and shows a mismatch refused. A programmer review found a last line without a newline would be dropped by the init: refused now, with a carriage return.

Rejected
: Reading the ramdisk by shelling out to xz and cpio: logic in shell. Ensuring a missing recipe image from inside the dry run: a dry run writes and builds nothing, so it refuses and names the command.

About
: walleye-bootimage

---


<a id="2026-12-23-2035-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-23

Done
: walleye-keeper run 52, item walleye-glass-read-known-case under go 2 of its note, used by run 52 (ended 2026-12-23T20:29:13+01:00): research walleye-glass-known-case-run-52. display-panel-series-defconfig (f954ffb3) booted once from memory, nothing flashed; all 19 steps passed: 15 of 15 modules, lit 59 vsync/s twice (L1), counter still while blanked (B1, as far as read), 0 errors (E), CRC stable when lit and silent after unblank (C not settled). Way back passed. Phone now: Android slot b, stock kept, adb device (root, from the run), boot completed, battery 4384 mV, idle-android pass; surya's way-back archive sum read equal (f1a46ab7...d98d). Slot flags before the boot: current b, a unbootable, b successful, retry 0. The boot's console: not known yet (pstore empty). Suite not read: no login. Nothing of the keeper's left running, on the host or on the phone.

Considered
: next: the coordinator rewrites the look items' proofs to this reading (TE rate lit; blanked told by DCS 0x0A, item walleye-panel-power-mode-read). Open from this run, each a possible item: why the CRC gives no line after blank and unblank (set the source again?), a changed picture to finish C1, the kept reading-N files replacing the procedure's fake fixtures, the pstore path never proven on this image. Next ready row otherwise: tad q ready. Still open from run 49: whether USB input current gets an item, and the mdss_dsi_ack_err_status line.

Rejected
: Running a second time to chase the silent CRC: the go was for one run.

About
: walleye-display-s6e3fa5

---


<a id="2026-12-23-walleye-builder-lab-cleanup-landing-9-the-last"></a>
### walleye-builder: lab cleanup, landing 9 - the last remove groups and the queue step

Entry date
: 2026-12-23

Done
: Item walleye-lab-cleanup, the last remove groups of research walleye-lab-inventory and the item's queue step, one landing.
Out of the repository (git keeps them; 21 files):
pmic-superseded-by-v1: tests/host/pmic-wdt-s2-regs-read.sh and the items walleye-pmic-wdt-z10-read-pon-regs, -read-s2-regs and -bite-try-warm (dropped). KEPT of the group: tests/host/pmic-wdt-pon-regs-banner.sh, which the open walleye-wdt-bite-pon-reasons-read's proof runs.
modem-runs-40-46-answered: the items walleye-modem-mm-lists-modem-after-init, -mm-net-port-candidate, -net-port-ipa-try and -net-port-mm-nonet (dropped; no file). The modem boot, its steps and images are untouched.
stale-early-items-answered: walleye-usb-net, walleye-go-lists-outcomes and walleye-console-readable-composed (dropped; no file).
ufs-z11-readonly: tests/host/ufs-lsblk-check.sh and ufs-lsblk-selftest.sh (CI ran neither). init-z11 stays with build/initramfs-mainline and now has no reader.
osfact-nfc-image: tests/host/osfact-nfc-ramdisk.sh; build/initramfs-osfact-nfc stays (ramdisk_spec.rs reads its spec). Nothing now holds its init equal to build/initramfs-slpi/init.
old-board-file: build/build-all.sh, build-bootimg.sh, check-bootimg.sh, tests/host/gpio-diag-boot.sh and touch-gpio-specifier.sh; the step claim boot-image-packs now points at tests/host/land-check-rebuild.sh. KEPT: build-kernel.sh (build-pmic-wdt-v1.sh takes its output), touch-gpio-single-claimant.sh and touch-power-after-merge.sh (build-pmic-wdt-v1.sh and build-modem-image.sh run them).
rootfs/ (last, by the item's ruling): packages, runlevels and overlay (decision 2026-12-23-walleye-cleanup-takes-what-of-rootfs-nothing-reads); pins stays for tests/host/qrtr-lookup.sh. dt/ stays whole.
KEPT WHOLE: proven-image-tool (tests/host/proven-1-, -2- and -3-image.sh): open walleye-proven-image-checks-one-tool has not landed (the tool reads an image with one unproven part, not proven-1..3), and walleye-host-tests-read-osfact-compose and walleye-profile-tests-use-osfact-verify name proven-2-image.sh's checks to move. gadget-up-into-rust (tests/host/gadget-up.sh): open walleye-modem-and-gadget-checks-grow-in-shell has not landed and procedures/steps (boot_image, nfc_boot, slpi_boot) runs it.
QUEUE STEP: walleye-pmic-wdt-proof blocked_by walleye-pmic-wdt-bite-try-warm -> walleye-wdt-bite-pon-reasons-read; walleye-modem-mm-sees-modem no longer blocked (its blocker dropped), note says what is left; walleye-checks-name-their-sources' proof names tools/walleye-sources in place of the absent tests/host/checks-have-sources.sh; walleye-old-board-file-retires and walleye-scripts-call-bringup say what went; walleye-steps-shed-the-stage-2-kinds gets the rw root's clean end, which no root can answer now. walleye-cmdline-cut-check-slot-a and its -procedure item are done, not open: history, left.
Left alone, open and marked remove: walleye-display-at-boot and -backlight-sysfs-write (kept for the author's look, by the brief), walleye-display-panel-sign-judge-from-capture (a group already landed), walleye-ufs-pin-capture-fixture and walleye-way-back-measures-in-the-other-boots (their groups are kept).
Open items that named a removed thing (title, note, proof, waits, blocked_by, hardware): pmic-wdt-s2-regs-read - walleye-pmic-wdt-read-s2-regs (dropped here); build-all, build-bootimg, check-bootimg - walleye-old-board-file-retires and walleye-scripts-call-bringup (now history); gpio-diag-boot and touch-gpio-specifier - walleye-old-board-file-retires (its proof allows a check retired with a note; the note is written); ufs-lsblk, osfact-nfc-ramdisk, rootfs/packages, runlevels, overlay - none.
Counts before (origin/main 2e71bfcd) and after: device.toml 915 to 915 lines; [procedures.*] tables 18 to 18; [images.NAME] 34 to 34; tracked files 1530 to 1509; lines of all tracked files 203823 to 203323 (counted before this log row); open items (open and in progress) 129 to 119.
device.toml against the item's proof (the phone's facts and the [procedures.*] tables only): NOT MET. 915 lines: phone facts (boot, connection, connections, device, fastboot, flash, health, host, provision, tools) 126; how it is installed and composed (install 14 tables 135, layer and composition 11 tables 50); [procedures.*] 18 tables 136; [images] with its 34 rows and 19 recipes 54 tables 410; [kernel_builds.*] 4 tables 48; [kernels] 10. The last three (59 tables, 468 lines) are what stands against the proof, and kept programs read them: images by the steps crate, lpoco-bringup image ensure (make land-check), walleye-images-complete, -cmdline-budget and -proven-image; kernels by boot_once and walleye-images-complete; kernel_builds by lpoco-bringup (its code not read here) and tests/host/kernel-build.sh. None can move out without a change to what reads it. install is read by osfact, walleye-enter-qemu and the slot fall-back; layer and composition by osfact's pack and host tests.
Measured on the lab host: CI's shell jobs (sh -n and shellcheck over 167 scripts, the selftests, tests/ci, bin/check-device-toml.sh) and all 18 tool jobs pass on the change before main moved (procedures/steps 792 tests, 1 ignored). After the rebase onto 2e71bfcd, what it touched again: procedures/steps 798 tests, 1 ignored, fmt and clippy clean; cmdline-budget, images-complete, enter-qemu, proven-image, version-words and sources pass; bin/attended check 18 procedures ok, with the lab's images and with CI's stand-ins, the made mismatch refused; dry runs of modem-boot with WALLEYE_BOOT_IMAGE=modem-radio (34 steps) and slot-fallback (12 steps) pass; make land-check passes (no image changed). The dry run of osfact 0.54.0 install of pack-charger-kept's plan passed before the rebase (its inputs are outside the repository and the pin did not move). The osfact pack of root 8b06d486 was not run here: walleye-builder runs it. Nothing on the lab disk or the phone was touched.

Considered
: The pmic group whole kept for its banner script: its other parts stand on their own items, so the script alone stays. Editing the stale walleye-end comments in reboot_tool.rs and rootfs_boot.rs here: noted on the item that removes that code, as earlier landings did.

Rejected
: Removing proven-1..3 image checks ahead of their item: the Rust tool cannot do their job yet. Closing any dropped item as done: each proof asks more than the record shows. Rewriting walleye-pmic-wdt-proof's waits: not a removed thing; whether the no-bite decision 2026-11-18 still holds after the v1 bite is the lane's.

About
: walleye-bootimage

---


<a id="2026-12-23-walleye-builder-the-panel-driver-reads-its-power"></a>
### walleye-builder: the panel driver reads its power mode

Entry date
: 2026-12-23

Done
: Item walleye-panel-power-mode-read: two kernel commits (the read after display on, on the panel topic; the debugfs power_mode file, on a carried topic of its own), tag int/walleye/ufs-off-panel-series/v7.3/5 published, image display-panel-power-mode a76e7d74 built twice equal and ensured from its recipe, the host check panel_holds_power_mode_read, the glass read asking the file in each reading; the phone try queued for the keeper. Research walleye-panel-power-mode-image-built.

Considered
: A first ramdisk took the whole tree's depmod files and came out 2.1 MB against the control's 1.76 MB; depmod on the 15 modules alone, as the control was made, gives 1.76 MB. The kernel fork's push answered 'This repository moved' to grenudi/linux: the push and ls-remote still work through the old address; the remote's address is not this lane's to change.

Rejected
: See decision 2026-12-23-the-panel-s-on-demand-power-mode-read-is-a.

About
: walleye-display-s6e3fa5

---


<a id="2026-12-23-walleye-builder-the-install-calls-move-to-image"></a>
### walleye-builder: the install calls move to image-install

Entry date
: 2026-12-23

Done
: Item walleye-image-install-migration, on the three rhizoid bumps (osfact 0.61.0, lpoco-bringup and lpoco-lab 0.65.1): bin/install-image-install.sh declares image-install 0.1.0 with its proof and CI job; the slot fall-back, walleye-proven-image, walleye-enter-qemu and the host pack tests run image-install by the table of lab-tools image-install/README.md; device.toml untouched. Proof in research walleye-image-install-migrated. The code edits were made by a programmer subagent to my brief; I ran the pack proof and the dry-run comparisons.

Considered
: The bump branch is held by orchestration's worktree, so the work is on builder/walleye-image-install-migration cut from its tip, the three bump commits as rhizoid made them. The new installer is a third copy of the same shell (bringup, osfact, image-install): sharing its body is a follow-up, since rhizoid's edges match each file's version line.

Rejected
: Renewing walleye-proven-image's reviewed dry-run text to make its real-pack check pass: the missing line is not from this change, and a reviewed text is renewed by a review.

About
: walleye-bootimage

---


<a id="2026-12-23-2215-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-23

Done
: walleye-keeper run 53, item walleye-panel-power-mode-read under go 1 of its note, used by run 53 (ended 2026-12-23T22:10:16+01:00): research walleye-panel-power-mode-run-53. display-panel-power-mode (a76e7d74) booted once from memory, nothing flashed; all 19 steps passed: 15 of 15 modules, lit and lit again the panel answers DCS 0x0A with 0x9c (display on 1, sleep out 1), blanked the driver says unprepared; 59 vsync/s lit, 0 errors. The item is done. Way back passed. Phone now: Android slot b, stock kept, adb device, boot completed, battery 4384 mV, idle-android pass; surya's way-back archive sum read equal before and after (f1a46ab7...d98d). Slot flags before the boot: current b, a unbootable, b successful, retry 0; after: not read (the phone is not in fastboot). The boot's console: not known yet (pstore empty). Suite not read: no login. Lease released at the run's end; nothing of the keeper's left running, on the host or on the phone.

Considered
: next: the two rows above this one in tad q ready (walleye-display-at-boot, walleye-display-backlight-sysfs-write) were held: neither has its outcomes or one command written; the coordinator writes them, the proofs now able to name panel_power_mode 0x9c beside the TE rate. Open, each a possible item: the first lit reading's fb_blank 4 with the CRTC active; the CRC giving no line after blank and unblank (runs 52 and 53); the pstore path never proven on this image. No docs bring-up step claimed: panel-lit already stands done on proven/1, and no step names the panel's own answer.

About
: walleye-display-s6e3fa5

---


<a id="2026-12-23-2245-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-23

Done
: walleye-keeper run 54, item walleye-image-install-migration under go 1 of its note, used by run 54 (ended 2026-12-23T22:41:22+01:00): research walleye-migration-run-54. The charger plan (root 50fa1f0a, proven-4's kernel) started from RAM through image-install 0.1.0 on main's pins, nothing flashed: rc 0, outcome A, the health report's 42 outcomes equal run 47's, charger-online pass. The item is done. Before it, the same session's run 53 (walleye-panel-power-mode-read, done, #2175). Phone now: Android slot b, stock kept, adb device, boot completed, boot reason reboot, battery 4384 mV, idle-android pass; surya's way-back archive sum read equal before and after (f1a46ab7...d98d). Slot flags before the boot, by getvar: current b, b successful and bootable, retry 0, a unbootable; after: not read. Suite not read: no login. Lease released at the run's end; nothing of the keeper's left running, on the host or on the phone.

Considered
: next: tad q ready; walleye-display-at-boot and walleye-display-backlight-sysfs-write still wait on their outcomes and one command from the coordinator. Open from run 54: the pack's install.log grows by appending, so a record must cut its own run out of it. Open from run 53: fb_blank 4 on the first lit reading, the CRC silent after unblank, the pstore path unproven.

About
: walleye-bootimage

---


<a id="2026-12-23-walleye-builder-the-root-s-known-gaps-are"></a>
### walleye-builder: the root's known gaps are declared

Entry date
: 2026-12-23

Done
: Item walleye-root-says-healthy: device.toml [health] gaps and parts/lab/health.toml's GAPS name wifi, bluetooth, camera-rear, camera-front, haptics, nfc, sensors, usb-otg, each with its open item (four filed); the root packed from it (3981a59f) kept as pack-gaps-kept with its plans; run 54's readings replayed through lpoco-health 0.60.5 on the host. Research walleye-root-gaps-replayed.

Considered
: The gaps as a list of one component a line with its item beside it: tests/host/osfact-health-in-root.sh reads device.toml's [health] with awk, one line a key, and failed on it. The list is on one line with the items in comments above. No tool prints the manifest's health.env on the host (lpoco-lab manifest has only check), so the test and parts/lab/health.toml keep a typed copy: a gap for lab-tools, named to the coordinator.

Rejected
: Adding coreutils to the root so df answers: the item changes nothing in the image but the declaration, and the check should say not known for a number it cannot read on any root.

About
: walleye-bootimage

---


<a id="2026-12-23-walleye-builder-lpoco-health-0-65-4-in-walleye-s"></a>
### walleye-builder: lpoco-health 0.65.4 in walleye's root

Entry date
: 2026-12-23

Done
: Item walleye-root-says-healthy, second piece: the root packed with lpoco-health 0.65.4-r0 by pins and kept files (kept-packages/fa0bd96f), kept as pack-gaps-health-0-65-4 with its plans; run 54 replayed through 0.65.4 with its own storage check; 8b06d486 re-proved on osfact 0.61.1. Research walleye-root-health-0-65-4.

Considered
: The first replay's df wrapper called the busybox by another name and got 'applet not found': the check then said skip, not known - the no-number path, kept as the second row of the table.

Rejected
: An unpinned pack taking the newest of everything: it would move packages nobody asked to move; only lpoco-health's two lines move.

About
: walleye-bootimage

---


<a id="2026-12-24-0050-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-24

Done
: walleye-keeper run 55, item walleye-root-says-healthy under go 1 of its note, used by run 55 (ended 2026-12-24T00:44:34+01:00): research walleye-root-healthy-run-55. Root fa0bd96f (lpoco-health 0.65.4) started from RAM through image-install 0.1.0, nothing flashed: rc 0, the root says healthy, 22 pass, 9 in known gaps, 11 not measured, 0 fail; root-has-room 10% full. The item is done. Before it, the same session's runs 53 (#2175) and 54 (#2180). Phone now: Android slot b, stock kept, adb device, boot completed, boot reason reboot, battery 4318 mV, idle-android pass; surya's way-back archive sum read equal before and after (f1a46ab7...d98d). Slot flags by getvar, before the boot and after the way back, equal: current b, b bootable and successful, retry 0, a unbootable. Suite not read: no login. Lease released; nothing of the keeper's left running, on the host or on the phone.

Considered
: next: tad q ready; proven/5 may start from root fa0bd96f (the coordinator's). walleye-display-at-boot and walleye-display-backlight-sysfs-write still wait on their outcomes and one command. This session has done three runs: the next keeper should be a fresh one.

About
: walleye-bootimage

---


<a id="2026-12-24-walleye-builder-proven-5-built-its-checks-judge"></a>
### walleye-builder: proven-5 built, its checks judge, the proof tool takes a kept kernel

Entry date
: 2026-12-24

Done
: Items walleye-proven-5-charger and walleye-proven-image-lease-dry-run-text. Built by programmer subagents to my briefs and read by another that wrote none of it (verdict: land; findings in walleye-proven-5-follow-ups): image proven-5 and its lease, the plans for three starts and the hour, checks that fail on anything but healthy with 0 fail (tested on run 54's and run 55's captures), walleye-proven-image's keeps_kernel_of rule tested both ways, the reviewed steps text renewed, the switch-root capture renewed. I packed 8b06d486 again from its own declaration: byte-equal. Research walleye-proven-5-built.

Considered
: The coordinator's choices on the way: the hard limit 4500, the tool's rule (1) over a new kernel tag or another name, the judging checks, proven/5 as a base of its own.

Rejected
: See decision 2026-12-24-proven-5-is-a-base-of-its-own-on-proven-4-s.

About
: walleye-bootimage

---


<a id="2026-12-24-0235-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-24

Done
: walleye-keeper run 56, item walleye-proven-5-charger under go 1, used by run 56 (ended 2026-12-24T02:23:11+01:00): research walleye-proven-5-run-56. One of the four RAM runs made, through image-install 0.1.0, nothing flashed: rc 0, healthy, 22 pass, 9 in known gaps, 11 not measured, 0 fail - on a proven-5 pack that another session rebuilt at 02:17, between the keeper's dry run and the boot (root 46e7aabf, not fa0bd96f; boot.img 761d428c unchanged). The keeper stopped the series there; the go is ended in the item's note. Phone now: Android slot b, stock kept, adb device, boot completed, 4382 mV, idle-android pass; surya's way-back archive sum equal before and after (f1a46ab7...d98d). Slot flags by getvar equal before the boot and after the way back: current b, b bootable and successful, retry 0, a unbootable. Surya's lease read free before each fastboot step. Suite not read: no login. Lease released; nothing of the keeper's left running.

Considered
: next: the coordinator decides which root proven-5 is and opens a new go naming the pack's sums; the keeper then compares the plan's and images' sha256 with the go's right before each boot, after any wait. walleye-display-at-boot and walleye-display-backlight-sysfs-write are listed ready first but have no outcomes written and no one command: not run.

Rejected
: going on with runs 2 to 4 on the rebuilt pack: the go names root fa0bd96f and plans 5b8d9b9c and cda7b9df, and says an outcome none names stops the keeper

About
: walleye-bootimage

---


<a id="2026-12-24-walleye-builder-proven-5-s-root-takes-ssh-keys"></a>
### walleye-builder: proven-5's root takes ssh keys only

Entry date
: 2026-12-24

Done
: The Top's word through the walleye coordinator, before proven-5's starts: the key-only sshd drop-in in parts/lab/usb-access.toml; proven-5's root packed again (46e7aabf), plans remade, sshd -T, the replay of run 55, 8b06d486. Research walleye-proven-5-key-only. Reviewed by an ideal-agent:programmer subagent: the drop-in works, the sums agree; the outside reading's command was corrected after it. MY FAULT ON THE WAY: I packed ~/Projects/walleye-build/proven-5 again in place at 02:17 while the keeper stood between its dry run and its boot; run 56 booted the new root, not the one its go named, and stopped after one start.

Considered
: The reading from outside cannot be in the plan's check (it runs on the phone); who takes it is the coordinator's to name, the guard refuses a session's ssh. A pack a go names is never rebuilt in place again: the next is built beside it.

Rejected
: Setting the two words in the root's sshd_config itself: the package owns that file; the drop-in folder is what its Include is for.

About
: walleye-bootimage

---


<a id="2026-12-24-0300-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-24

Done
: walleye-keeper run 57: nothing run on the phone, nothing changed. The three items listed ready each lack one prepared command that meets their proof, read from the lab at origin/main: (1) walleye-display-at-boot - its lit half is the glass read's, already taken on images whose init loads its own modules (runs 52 and 53); its image b1 is not in [kernels] test, and no procedure reads /proc/consoles for tty0 in a glass-read run; (2) walleye-display-backlight-sysfs-write - no procedure writes the sysfs brightness and reads dsi_err_worker before and after; (3) walleye-modem-mm-sees-modem - the proof asks 10 minutes, the modem images reboot themselves at 180 s (self_reboot_window; walleye-modem-lease-held-image is open). Phone now: Android (tests/host/phone-state.sh: adb device, usb pixel 18d1:4ee7, verdict android). Surya's lease read free. Suite not read: no login. Lease released; nothing of the keeper's left running.

Considered
: next: the coordinator words display-at-boot's proof on runs 52/53 or asks a builder for the tty0 read and the backlight-write step; mm-sees-modem waits on a lease-held modem image or a proof within 180 s; until one of these the ready list offers a keeper nothing it can run - a scheduled keeper start meanwhile only repeats this. proven-5 still waits on the coordinator's new go naming the pack's sums (run 56).

Rejected
: running the glass read again on display-panel-series-defconfig: run 52 already holds that reading, a repeat shows nothing new; reading /proc/consoles or writing brightness by hand in a test image's shell: steps typed by hand, not a prepared program

About
: walleye-bootimage

---


<a id="2026-12-24-walleye-s-debian-root-packed-on-the-host"></a>
### walleye's Debian root packed on the host

Entry date
: 2026-12-24

Done
: Built tools/walleye-debian-root and parts/debian.toml; declared walleye's debian composition, package files, image debian-1 and its lease; [install.root]'s check now asks either init, tmpfs 1024 MiB, push wait 180 s (new capture, research switch-root-plan-two-bases). Kept root/8248ca994673; never booted (research walleye-debian-root-built).

Considered
: A second whole osfact pack from the first's kept files: one pack builds the root twice already, and a second boot now gives the image twice, at half the time.

Rejected
: [[boot.start]] in device.toml: it would start the petter and display-load in every init made from the manifest, whose ramdisks hold neither (the review's finding). A copy of lab-tools' Debian distribution file for [[from_suite]]: neard and libnl are package files instead. A tmpfs /dev of single nodes in the chroot: writes to /dev/null were refused.

About
: walleye-bootimage

---


<a id="2026-12-24-0820-how-the-phone-stands"></a>
### How the phone stands

Entry date
: 2026-12-24

Done
: walleye-keeper run 58 (session k-w-p5c2), item walleye-proven-5-charger under go 2, used by run 58 (ended 2026-12-24T05:39:01+01:00): research walleye-proven-5-run-58. proven-5 (boot 761d428c, root 46e7aabf) from RAM twice more and once for an hour through image-install 0.1.0, nothing flashed: each rc 0, healthy, 22 pass, 9 in known gaps, 11 not measured, 0 fail; the hour's second suite run at 3623 s; one lease write timed out then, nothing fell back. Item closed done, go 2 ended. Phone now: Android slot b, stock kept, adb device, boot completed, 4384 mV, idle-android pass; slot flags by getvar equal before start 2 and after the hour (current b, b bootable and successful, retry 0, a unbootable); surya's way-back archive sum equal. Surya's lease read free before each fastboot step. Suite not read: no login. Lease released 08:17; the hour's unit ended by itself, nothing of the keeper's left running. Earlier in this session, run 57: nothing run (2026-12-24-0300-how-the-phone-stands).

Considered
: next: the promotion's writes for proven/5 wait on the quality gate (docs decision 2026-12-23-the-gate-to-the-first-write-is-quality), the coordinator's and the Top's to read; the outside login offer is not measured (no outside-login check in lpoco-lab); why one ssh connect timed out at the second suite's start is not known yet; the three display and modem items listed ready still lack a command that meets their proof (run 57).

Rejected
: a bring-up step claim: the runs show no step beyond run 47's; committing the raw install logs: kept on the lab disk, only counted lines in git

About
: walleye-bootimage

---


<a id="2026-12-24-walleye-builder-the-version-gate-takes-a-lock"></a>
### walleye-builder: the version gate takes a lock file as derived

Entry date
: 2026-12-24

Done
: From orchestration through the walleye coordinator: tools/walleye-version-words' gate went red on every lpoco-attended bump (#2189 closed red), because procedures/steps/Cargo.lock then names two osfact releases side by side. The table gains [derived."PATH"] with a why: a derived file's version words are counted and said, never refused, also on a day it names none; tests/host/version-words-allowed.toml has the row for procedures/steps/Cargo.lock. Tested both ways, each seen failing first: the lock with two releases passes, the same file without its row is refused, a pin in another file and another lock stay refused, a row with no why, for no file, or beside an allowed row is refused. Tried on a copy of the lab whose lock names 0.61.1 and 0.59.1 as a bump does: passes, says 2.

Considered
: The lasting fix is lab-tools' attended-reexports-the-manifest (rank 4): one osfact in the steps crate again; the row then says 0 and stays harmless.

Rejected
: An [allowed] row with a releases prefix: a row that names no version is refused as stale, and the lock names one only during a bump. Marking Cargo.lock rhizoid-records in .gitattributes: it is no record, and rhizoid reads that mark for its own pins.

About
: walleye-bootimage

---


<a id="2026-12-24-walleye-builder-proven-5-s-pack-in-a-folder"></a>
### walleye-builder: proven-5's pack in a folder named by its content

Entry date
: 2026-12-24

Done
: The top coordinator's rule through the walleye coordinator after run 56: the pack's folder is named by its content. Built by a programmer subagent to my brief (pack_place, image_pack, the two scripts, the proof tool reading root/<12 hex>), read by another that wrote none of it: do not land yet, plans.sh.txt could write into proven-5/pack; I added the refusal, tried it on the old pack and on the sealed folder, and the README's bridge and go-2 words. Research walleye-pack-by-content. Held unlanded until the four runs of go 2 ended, since the kept plans a keeper compares would change.

Considered
: Landing at once: the kept plans and dry runs in the research folder are what a keeper compares its dry run with, and they now name the new folder.

Rejected
: A symlink pack -> root/46e7aabf061a: it would make the old name point at new bytes again.

About
: walleye-bootimage
