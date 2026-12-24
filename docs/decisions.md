<!-- Generated from data/ by tad. Do not edit by hand. -->

# Decisions

<a id="2026-11-17-walleye-slot-flags-tries-on-b"></a>
### 2026-11-17-walleye-slot-flags-tries-on-b

Date
: 2026-11-17

Brief
: Tries run on slot b with a left as it is; set-active (metadata only) is allowed to keep a slot bootable

Decision
: 1) Leave the flags as they are now (b current and successful, a unbootable but successful, its image untouched and known good: Android ran on it and was measured); no set_active now. 2) Further 'devlab fastboot boot now' tries run with b as the active slot. 3) The keeper reads devlab's before/after slot report on every try and records it with the phone's full fastboot text. 4) devlab's 'set-active now SLOT' (metadata only: priority, retry, flags, partition GUIDs, boot LUN; undone by set_active back) is allowed for exactly one purpose: when a try leaves no good active slot (current slot unbootable, or Android not reachable), the keeper makes b active again (b is the tries' slot; a stays the untouched reserve), and a only when the author wants Android on a. [fastboot] slot_switch = true in the lab's device.toml; writes stays false. 5) Nothing is flashed or erased: a stub dtbo (id 2704, which the Pixel 2 XL bootloader needs) is a write with no known way back (fastboot cannot read the stock dtbo) and stays the author's decision, to be asked only if the tries show the bootloader refusing our kernel for that reason. 6) Next try variants are the builder's: header os_version and patch level set (ours are 0), panic=10 kept (a hang needs hands).

Why
: Research walleye-slot-flip-why: a failed fastboot boot on the active slot makes Qualcomm's ABL flag it unbootable and switch to the other successful slot, which is what we saw; the kernel probably never ran. set_active is metadata only and reversible, a and b both boot Android and fastboot stays reachable, so the way back is on record (a two-way door).

Rejected
: set_active a now (a stays successful=no, the next failed try flips it again, a write for nothing); set_active before every try (a write per try); flashing a stub dtbo now (no known way back: the author's decision); waiting for the author (the flags are reversible and the way back is recorded).

About
: walleye-first-fastboot-boot

Research
: walleye-slot-flip-why


<a id="2026-11-17-walleye-control-image-download"></a>
### 2026-11-17-walleye-control-image-download

Date
: 2026-11-17

Brief
: The walleye lane may download LineageOS's official walleye boot.img as the boot control; downloads of public checksummed files are the lane's call

Decision
: On the author's words of 2026-11-17 ("Yes, download it"; then "no need to ask for my permission for downloads ... by roles expertise can be handled by themselves"): download LineageOS's official walleye boot.img (build 20261113, sha256 48dbc55c76ee47840e645707b6bf3ac322099c06358178ad8ddf2c6a53c17468; download.lineageos.org publishes no recovery.img for walleye: on A/B LineageOS carries the recovery in boot) from download.lineageos.org only, verify the sha256, keep it in ~/Projects/walleye-build/control/ with its URL, size and checksum recorded, read its header and dtb ids on the host (unpack_bootimg, fdtget; data, never run on the host), and boot it once from memory as the control (devlab fastboot boot now, tries on b, slot flags read before and after). Nothing is flashed. From now on downloads of public, checksummed files that the lane's work needs are the lane's decision, recorded with source and checksum; the author is asked only for his hands, a write that cannot be undone, money or outward actions.

Why
: Research walleye-load-error-how-it-stands: a stock-format image answers whether the Load Error is our image or the phone's state; boot.img is the smallest official file holding the true header.

Rejected
: TWRP or other sources (worse provenance); building a control ourselves (not a control); asking the author per download (his word: not needed).

About
: walleye-first-fastboot-boot


<a id="2026-11-17-walleye-slot-set-active-a-once"></a>
### 2026-11-17-walleye-slot-set-active-a-once

Date
: 2026-11-17

Brief
: One reversible control on slot a: set-active a, control boot.img once, then back to b

Decision
: The keeper may run devlab fastboot set-active now a (metadata only), try the LineageOS control boot.img once on slot a (the state of the very first tries), record devlab's before/after report and the full fastboot text, and then set-active b if the phone ends in fastboot on a failed slot, so the phone ends as it is now (b current and successful). No flash, no dtbo or vbmeta write. Extends walleye-slot-flags-tries-on-b.

Why
: The control (a real stock-format image) also gets Load Error on b with a unbootable: the one change from the first tries is the slot state; set-active is metadata only, a's image is untouched and both slots boot Android, fastboot stays reachable - a recorded way back.

Rejected
: Flashing a stub dtbo or vbmeta (no known way back); waiting for the author (a two-way door: the lane's call); leaving the slot question open while only researching (a cheap test answers it).

About
: walleye-first-fastboot-boot


<a id="2026-11-17-walleye-load-error-vector"></a>
### 2026-11-17-walleye-load-error-vector

Date
: 2026-11-17

Brief
: Restore the first state (Android booted on slot a, then bootloader) and try the control; then cold restart, host checks, UART; no write

Decision
: Order for the keeper: (1) walleye-load-error-first-state: set-active a, let a's Android finish booting, adb reboot bootloader, the control once; (2) walleye-load-error-restart-host if refused; (3) walleye-load-error-uart with the author's cable; writes (dtbo, vbmeta) come back as new items with their way back after those.

Why
: The control on slot a was refused too, so the slot flags alone are out; the only accepted image was tried from a phone that had booted Android on a normally, and that state (a successful=yes, bootloader entered from Android) is the one thing not repeated since. It writes nothing and set-active b is the way back.

Rejected
: Flash a stub dtbo or vbmeta now: no way back for the stock dtbo and no evidence it is the cause. Change the image again: the Lineage control already fails with a stock header. Treat the string as one fault: reports show restart, cable, set_active and reflash all cure it, so each is a separate small try.

About
: walleye-first-fastboot-boot

Research
: walleye-boot-refused-why-how-it-stands


<a id="2026-11-17-walleye-bisect-from-the-control"></a>
### 2026-11-17-walleye-bisect-from-the-control

Date
: 2026-11-17

Brief
: After 'Booting OKAY' with no start, bisect from the accepted stock control, not UART or a dtbo write

Decision
: Our images e and b are accepted from the first state but never start; the stock control boots. The next step is a bisect: images s1 (stock kernel + stock dtb + our initramfs), s2 (our kernel + stock dtb), s3 (stock kernel + our dtb), one swap each, built from the control's own unpacked parts; the keeper tries them from the first state. UART (the author's cable) and a dtbo/vbmeta write come after, only if the bisect leaves the question open.

Why
: A bisect uses only what we can read and rebuild on the host, changes nothing on the phone, and s1 may give a working USB shell on the stock kernel with our initramfs, a real foothold; research walleye-own-images-e-b-first-state.

Rejected
: UART first (needs the author's cable, a purchase or wait); a stub dtbo or vbmeta write (no way back for the stock dtbo, no evidence it is the cause: acceptance already happens); changing our images at random again.

About
: walleye-first-fastboot-boot


<a id="2026-11-17-walleye-vendor-kernel-first"></a>
### 2026-11-17-walleye-vendor-kernel-first

Date
: 2026-11-17

Brief
: Walleye boots the vendor kernel with our gadget initramfs first (the control image, ramdisk swapped); lk2nd, a 4.4 build, UART-first as a blocker rejected

Decision
: Before any more tries of our own mainline images, add the method's step 3 at its cheapest: take the control (LineageOS walleye boot.img, accepted from the first state), change only its ramdisk to our gadget initramfs (172.16.43.1), keep its kernel, dtb and cmdline, and fastboot boot it from the first state. If the gadget answers, read cmdline, ids, reserved memory (ramoops, cont-splash), rails and USB mode from the running vendor kernel, read-only, and record them; only then our mainline image e/b, with the ramoops address and dts facts taken from what was read. The UART cable stays queued in parallel as the feedback channel of last resort; its oem decision is unchanged. The failing test walleye-gadget-up (by manifest serial, never VID:PID) is the proof of every step.

Why
: Every sibling (OnePlus 5, Mi 6, Pixel 3 XL, taimen) had a feedback channel or a known-good first; the lane has run no kernel on this phone and its one accepted image gave no sign of life. The ramdisk swap needs no kernel build and no write to the phone, uses the one image format the bootloader has accepted, and separates 'the bootloader accepts and starts it' from 'our kernel and dts are right'. It also yields the facts our dts guesses (ramoops address, simplefb, USB mode) from observation. Confirmed by main while this was written: our images e and b were accepted from the first state and neither started (walleye-own-images-e-b-first-state), so a second silent mainline try tells nothing more.

Rejected
: lk2nd / second stage: no msm8998 target, device list ends at msm8996, stock bootloader here is ABL not LK, maintainer closed a newer-SoC request; a port is very high cost and unproven under ABL. U-Boot under ABL (sdm845 path): no msm8998 port known, high cost. Building the vendor 4.4 kernel from GPL source: medium cost, unneeded while the Lineage image already holds a built one. Full Halium/Droidian/Ubuntu Touch install: high cost, forum reports for walleye poor, little for mainline. Going straight on with our mainline images (pmOS sibling practice): failure there tells nothing; ordered after the known-good. UART first as a gate: needs the author's hands and an oem command whose persistence is unknown (a change to the phone); kept parallel, not blocking. Flashing boot_a or a stub dtbo: writes, the author's word; only if the control and the swapped image both still end in Load Error.

Research
: walleye-bootstrap-method-how-it-stands


<a id="2026-11-17-walleye-try-returns-without-hands"></a>
### 2026-11-17-walleye-try-returns-without-hands

Date
: 2026-11-17

Brief
: Every walleye try image carries its own way back; the author's hands are only for what no image can undo

Decision
: No image goes to the phone without a recorded way back that needs no hands. Outcomes of a vendor-gadget try: (1) gadget up: the keeper explores read-only over telnet and ends the try with the init's own reboot (sysrq b / reboot -f) which boots Android on slot a (a is successful), then adb reboot bootloader; (2) kernel panic: the bootloader falls back to Android on a after ~75 s (seen with s1); (3) a silent hang (no panic, no gadget): the init arms a self-reboot timer (reboot -f after 240 s unless a file /tmp/hold exists, which a telnet session may create) - so no hands; (4) a hang before init or in the kernel: the Qualcomm watchdog bites and the phone restarts into a (the s1 case). Hands (hold Power 10-30 s) remain only for a phone that neither panics nor resets (a kernel hang with the watchdog off), and for images that boot a mismatched Android (the stock-ramdisk control images: stopped for good). A try is announced to the coordinator with this table filled for the image.

Why
: The author held Power three times today for the same pattern (the control-style images boot Android with a system of another build and stick on the logo); the init that never exits would add a fourth kind unless it reboots by itself.

Rejected
: Asking the author for each hang (his attention is the scarce resource); an init that exits (panics, but falls back in 75 s: acceptable only as the last way); controlling power from the lab (no power control exists: a USB power switch or relay is a purchase for the author).

About
: walleye-first-fastboot-boot


<a id="2026-11-17-walleye-panic-read-order"></a>
### 2026-11-17-walleye-panic-read-order

Date
: 2026-11-17

Brief
: Read the panic in this order: read-only cmdline and timing first, ramoops after one author unlock second, UART cable third; no write before them

Decision
: 1) Read the running Android's full /proc/cmdline and chosen/bootargs and the control header cmdline (read-only): is skip_initramfs there? 2) Measure the panic time with the 1 s watcher against a plain-reboot Android-boot time. 3) Run gadget4 (idle init) only if skip_initramfs is absent. 4) After a panic try, boot Android, ask the author to unlock once, read /data/vendor_ce/0/ramoops as root before any further reboot. 5) If still dark, the author buys the Android Debug Cable (USB-C passthrough + FT232) and the keeper runs fastboot oem uart enable (way back: oem uart disable).

Why
: A system-as-root phone ignores a swapped boot ramdisk when the cmdline has skip_initramfs, which would explain no gadget ever and costs only reads to check; the panic time decides between a kernel-side 60 s timeout and an early fault; ramoops survives the warm reset but the vendor service consumes it, so the unlock is the one hand needed; UART answers everything but is a purchase and a bootloader setting.

Rejected
: UART first: sure but a purchase and a persisted bootloader setting before the free reads. A dtbo or kernel-cmdline write to move the console: a write with no need yet. Rebuilding the init again (gadget5) before knowing the ramdisk runs: spends tries on a guess. /proc/last_kmsg: gone since Android 6 (console-ramoops instead).

About
: walleye-first-fastboot-boot

Research
: walleye-panic-60s-how-it-stands


<a id="2026-11-17-walleye-ncm-without-attributes"></a>
### 2026-11-17-walleye-ncm-without-attributes

Date
: 2026-11-17

Brief
: Keep ncm as the channel but never write or read its attributes; try one image without the dev_addr/host_addr writes, split into steps

Decision
: The gadget inits drop every write to functions/ncm.usb0 attributes (dev_addr, host_addr, qmult, ifname). Build ncm-noattr images in steps b1 (mkdir function), b3 (config + symlink), c (UDC bind, usb0 up, telnetd); the device-side MAC is set afterwards with ip link. Fall back to FunctionFS with a static helper only if bind panics.

Why
: In the wahoo 4.4 source the ncm net_device is made at UDC bind, so before it the attribute stores dereference NULL and after the symlink they return EBUSY; every image that panicked wrote those attributes, every one that returned did not have a function.

Rejected
: FunctionFS ffs helper first: needs new code and a userspace daemon, no gain if ncm works. gsi.rndis/rmnet: needs IPA and firmware at early init, risky. mass_storage read-only: no log stream, host-visible only. MTP/ACC: need a daemon. Patching the vendor kernel's f_ncm: we boot the unmodified control kernel on purpose.

About
: walleye-first-fastboot-boot

Research
: walleye-ncm-panic-why-how-it-stands


<a id="2026-11-17-walleye-host-channel-order"></a>
### 2026-11-17-walleye-host-channel-order

Date
: 2026-11-17

Brief
: n2 enumerates but the host cannot bind NCM: ECM/RNDIS are not in this kernel, so a mass-storage log window now and a FunctionFS ACM helper next

Decision
: Our gadget reached the host for the first time (n2: 1d6b:0104 with our strings after 18 s, no panic); cdc_ncm failed on 'failed to get mac address' because the NCM function cannot be given its addresses on this kernel (the attribute writes panic it, so it serves none). The vendor config has ECM, RNDIS, EEM, ACM and SERIAL NOT set, so ecm/rndis variants (walleye-gadget-host-bind as queued) are impossible and dropped. Order: (1) m1, a mass_storage gadget (in the kernel: MASS_STORAGE=y) exporting a fixed-size file in the ramdisk as a read-only LUN; the init rewrites it in place every 5 s with dmesg, cmdline, mounts, heartbeat; the host reads the raw device with O_DIRECT (a one-way, crude but real log window); (2) a FunctionFS helper (a tiny static aarch64 C program declaring CDC-ACM descriptors on ffs, bridging to a shell) so the host's cdc_acm gives /dev/ttyACM0: research item walleye-ffs-helper, run in parallel and now needed, not a fallback. NCM stays out.

Why
: The config facts (research walleye-vendor-kernel-facts-s1-panic) rule out ECM/RNDIS; mass_storage needs only in-kernel code and a file, so it gives diagnostics at once; FunctionFS with ACM descriptors gives an interactive console with host drivers that exist everywhere.

Rejected
: Chasing the NCM MAC string (the attribute writes panic the kernel; the function is unusable without them); building ecm/rndis images (not in the kernel); waiting for the UART cable (a purchase) when two in-kernel routes exist; adbd from the Android system (bionic userland, heavy).

About
: walleye-first-fastboot-boot


<a id="2026-11-17-walleye-ffs-acm-single-interface"></a>
### 2026-11-17-walleye-ffs-acm-single-interface

Date
: 2026-11-17

Brief
: FunctionFS console: one class-2 interface with three endpoints (no CDC functional descriptors), descriptors written to ep0 before the UDC bind, pty shell bridge in a static C helper

Decision
: Build the helper as in the research: one interface (class 2/2/1), interrupt-in + bulk-out + bulk-in, descriptors for FS/HS/SS and strings written to ep0 before the UDC bind, no function attribute written, ep0 class requests answered, a pty shell bridged to the bulk endpoints. Two items: build the helper and image (needs build), then one phone try proven by tests/host/ffs-acm-up.sh (fails today, written with this decision).

Why
: f_fs rejects CDC functional descriptors in 4.4.302 and 7.3 (read in source); cdc_acm's probe accepts a single combined interface of three endpoints (read in source); this needs no kernel option the vendor kernel lacks. Not yet run on the phone.

Rejected
: Full CDC-ACM descriptor set (header/call-mgmt/ACM/union) over FunctionFS: ep0 write fails -EINVAL. configfs acm/serial/ecm/rndis functions: not in the vendor kernel. Android adbd as the channel: bionic userland, already rejected. A libusb-style custom vendor-class interface: needs a host program instead of the stock cdc_acm driver. Writing function attributes: the 5b panic path.

About
: walleye-first-fastboot-boot

Research
: walleye-ffs-acm-helper-how-it-stands


<a id="2026-11-17-walleye-dtb-carries-overlay-symbols"></a>
### 2026-11-17-walleye-dtb-carries-overlay-symbols

Date
: 2026-11-17

Brief
: Our dtb is built with -@ and carries stub nodes for every label the vendor dtbo overlay names, so the bootloader's overlay merge can succeed

Decision
: Generate from the overlay's __fixups__ a compat dtsi (the 137 labels, paths as in the stock dtb's __symbols__), include it in msm8998-google-walleye.dts, build with -@, and gate on tests/host/dtbo-overlay-merges.sh passing on the host before any phone try; then one s3-like image (stock kernel, ours dtb).

Why
: fdtoverlay: overlay 3 merges into stock dtb, fails on ours for lack of __symbols__; libufdt treats that as an error; s3 is the only bisect variant with such a dtb and the only one stuck after Booting OKAY.

Rejected
: Stock dtb for first light: the kernel would run on the vendor tree, wrong for mainline drivers, and it hides the problem. Patching the stock dtb with our nodes: larger, same end. Writing dtbo to drop the overlays: a write with no way back (fastboot cannot read it), not proposed. Only -@: still ~123 of 137 labels missing. Only changing compatible: the merge never reads it.

About
: walleye-first-fastboot-boot

Research
: walleye-dtbo-overlay-merge-why-how-it-stands


<a id="2026-11-17-walleye-mainline-light-images"></a>
### 2026-11-17-walleye-mainline-light-images

Date
: 2026-11-17

Brief
: First light images ml1 (Image.gz) and ml2 (lz4 frame): the control's header and footer, our kernel, our -@ dtb, a mass_storage init that never pets the SoC watchdog

Decision
: ml1/ml2 are packed from the control's header, offsets and AVB footer with our kernel (v7.3 + QCOM_WDT=y), our -@ dtb with a watchdog@17817000 node, and init-ml (mass_storage window, serial walleye-first-boot, product 'Pixel 2 walleye (mainline)', /dev/watchdog opened and never petted). Command line: earlycon=msm_serial_dm,0xc1b0000 clk_ignore_unused ignore_loglevel panic=5 plus the stock androidboot.* words; the vendor-kernel words (lpm_levels, msm_rtb, swiotlb, service_locator, ...) are dropped. Proof: tests/host/mainline-light-up.sh (USB strings, no host permission).

Why
: The item asks for exactly these parts; mainline v7.3 msm8998.dtsi has no apss watchdog node and QCOM_WDT was a module (the initramfs has none), so without both the phone could not return by itself. The watchdog address/bark SPI are the downstream MSM8998 values, not measured: if the node faults the kernel panics and panic=5 resets, which also returns.

Rejected
: qcom_wdt.arm_on_probe=1/reboot=w (porthole's out-of-tree patches, no mainline effect); keeping the vendor cmdline (vendor-only options); a network function (ncm attribute writes panicked the vendor kernel, and the host has no ECM/RNDIS)

About
: walleye-first-fastboot-boot


<a id="2026-11-17-walleye-ramoops-at-the-phones-region"></a>
### 2026-11-17-walleye-ramoops-at-the-phones-region

Date
: 2026-11-17

Brief
: Our dts puts ramoops at the phone's own region 0xa1100000/2 MiB (record 0x80000, console 0x20000, no pmsg), so stock Android can read our kernel's log

Decision
: dt/msm8998-google-walleye.dts: ramoops@a1100000, reg 0xa1100000 size 0x200000, record-size 0x80000, console-size 0x20000, no pmsg or ftrace; PSTORE_CONSOLE and PSTORE_RAM stay =y. No other carve-out in our dtb reaches 0xa1100000 (the highest ends at 0x95800000).

Why
: Lab research walleye-vendor-kernel-facts-s1-panic: the phone's ramoops is 0xa1100000, 2 MiB, record 524288, console 131072; a log written at 0xa1810000 is not read by Android. Checked on the built dtb by fdtget/fdtdump in build/build-ml3.sh.

Rejected
: Keeping 0xa1810000 (taimen/porthole value): Android would not parse it. Keeping pmsg-size 0x80000: the vendor values have none, and it shrinks the console zone. Reading /sys/module/ramoops/parameters on the phone: a builder never touches the phone; the facts research already holds them.

About
: walleye-first-fastboot-boot

Research
: walleye-ml1-ml2-no-light


<a id="2026-11-17-walleye-android-is-a-stepping-stone"></a>
### 2026-11-17-walleye-android-is-a-stepping-stone

Date
: 2026-11-17

Brief
: Android on walleye is a stepping stone to mainline: its settings are the lane's to set

Decision
: The Android on the Pixel 2 (LineageOS 15 on slot a, an older build on slot b) is kept only as the way back, the measured reference and the tool that reads our kernel's logs; the goal is mainline Linux on the phone, as on surya. The lane may set Android's settings for the work (screen lock off, USB debugging, developer options) without asking, recording what it set; the author's keep-or-restore question is closed for the lock. What can still lose the reference (a flash or erase of a slot's partitions) needs a recorded decision as before.

Why
: The author's words (via the top coordinator, 2026-11-17): the only reason Android is still on the phone is so mainline Linux can be put on it, the whole purpose of the project, like surya.

Rejected
: Treating each Android setting as the author's to restore (it only slows the lane); wiping Android now (it still reads our crash logs and is the way back).

About
: walleye-first-fastboot-boot


<a id="2026-11-17-walleye-ffs-console-parked"></a>
### 2026-11-17-walleye-ffs-console-parked

Date
: 2026-11-17

Brief
: The FunctionFS console on the vendor kernel is parked: cdc_acm cannot bind it; the mainline kernel's own ACM is the console

Decision
: The FunctionFS ACM console on the vendor 4.4.302 kernel is parked, not pursued. Two findings contradict each other and close the route: the research (walleye-ffs-acm-helper-how-it-stands) found that f_fs rejects CDC class-specific (0x24) descriptors in this kernel, and the keeper's try of n3r (walleye-cdc-acm-needs-functional-descriptors) found that the host's cdc_acm refuses the interface without them ('Zero length descriptor references', -22). So cdc_acm cannot bind a FunctionFS gadget here. The vendor-kernel facts we need come one-way through the mass_storage log window (m1, proven by lpoco-host's acceptance test). The interactive console is for OUR mainline kernel, where configfs ACM (CONFIG_USB_CONFIGFS_ACM) is native and gives /dev/ttyACM0 without FunctionFS. The C probe's removal (walleye-code-hygiene-rust-ci) is unblocked; the Rust helper stays in the tree as a built, tested artifact until the removal PR decides.

Why
: Two independent facts make the route a dead end on this kernel; every further variant would cost tries for a console we do not need now; the one-way window already gives the vendor kernel's facts, and the mainline kernel's own ACM function is the console that matters.

Rejected
: n3r2 with CDC header/call-management/ACM functional descriptors in FunctionFS (f_fs rejects them); a vendor-class interface bound by usbserial generic new_id (needs host root writes through lab-prepare for a console we do not need yet); more FunctionFS tries.

About
: walleye-first-fastboot-boot


<a id="2026-11-18-walleye-bisect-from-the-alive-dtb"></a>
### 2026-11-18-walleye-bisect-from-the-alive-dtb

Date
: 2026-11-18

Brief
: Bisect from the alive taimen dtb toward walleye (additive), not by neutralizing overlay labels in our dtb

Decision
: Build images from pk5 (alive) that take on the walleye dtb's differences group by group; wa is the whole difference at node and status level

Why
: Research walleye-overlay-enables-what-result: the overlay does less on our dtb than on the taimen dtb, so neutralizing its labels cannot find a missing thing; the base differs by 15 disabled nodes and ~100 absent ones, the same for porthole's own walleye dtb

Rejected
: Images L1..Ln (our dtb, overlay labels pointed at dummies): the overlay adds nothing live to ours that taimen lacks. More subtraction from our dtb: 13 boots found nothing.

About
: walleye-first-fastboot-boot

Research
: walleye-overlay-enables-what-result


<a id="2026-11-18-walleye-property-bisect-plan"></a>
### 2026-11-18-walleye-property-bisect-plan

Date
: 2026-11-18

Brief
: Property bisect: one image per group plus the all-groups control wpa, not binary halves

Decision
: Build wp1..wp5 (one group each) and wpa (all five), tried wpa first

Why
: Only five groups: one try per group costs 12 boots, the same as two halving rounds, and shows interactions through wpa; wpa also tests the premise that the cause is a property at all

Rejected
: Binary-halving images (g1+g2 / g3+g4+g5): five groups do not need them. The mirror images o1.. from our dtb: only if wpa/wp1..wp5 leave the cause in a group ours alone; our dtb's diff to wa is not yet measured

About
: walleye-first-fastboot-boot

Research
: walleye-property-diff


<a id="2026-11-18-walleye-warm-reset-by-watchdog-bite-first"></a>
### 2026-11-18-walleye-warm-reset-by-watchdog-bite-first

Date
: 2026-11-18

Brief
: Prove a kernel alive first; then try a deliberate sysrq-c reset, then an unpetted-watchdog bite, before any kernel patch for a PMIC warm reset

Decision
: Order of tries for the pstore question: T1 sysrq c with panic=5 (expected empty, measures cause B), T3 unpetted kpss-wdt bite (expected present), only then T4 a PON reset-type reboot notifier patch. cmdline reboot=w alone is not a try worth an image slot beyond T1 (PSCI has no RESET2 here). None of it before a kernel has shown life.

Why
: msm_restart_prepare of the vendor kernel shows plain reboot is a PMIC hard reset and only panic/dload/commanded reboot are warm; mainline sets no reset type and psci runs before the watchdog restart handler; the bite is the one warm-capable path already in our dts and init.

Rejected
: A PON reset-type kernel patch first: more work and the register values are not yet read from source. reboot=warm first: needs PSCI 1.1 SYSTEM_RESET2, not present as far as known. Reading more of the empty pstore on stock Android: it cannot tell a missing kernel from a lost region.

About
: walleye-first-fastboot-boot

Research
: walleye-pstore-warm-reset-how-it-stands


<a id="2026-11-18-walleye-t1-gate-met"></a>
### 2026-11-18-walleye-t1-gate-met

Date
: 2026-11-18

Brief
: The pstore T1 try may run: our mainline kernel with the taimen dtb has shown life (init held 60 s)

Decision
: The gate of the pstore tries ("run only after a kernel has shown life") is met: the g1 and g2 tries of pk5-stages (lab PRs 114 and 116) returned at ~108 s and 138 s, i.e. our init held its 60 s, so our mainline kernel with porthole's Pixel 2 XL device tree runs and executes our init; only its USB gadget does not enumerate. The pstore T1 try (deliberate panic after 20 s, ramoops at the phone's own region) may run now; its result separates 'the console of a living kernel survives a panic reset' from 'it does not'.

Why
: The timing bins alone are not an observation of the kernel, but a return at 108 s or later cannot be a dead-kernel reset (those return at 69-78 s): an init that holds 60 s ran.

Rejected
: Waiting for a USB light first (the gadget does not enumerate, so the gate would never open); lifting the gate silently without a record.

About
: walleye-first-fastboot-boot


<a id="2026-11-18-walleye-vendor-kernel-as-instrument"></a>
### 2026-11-18-walleye-vendor-kernel-as-instrument

Date
: 2026-11-18

Brief
: Pause the pstore chase; dump the running hardware's facts through the vendor kernel and the log window, then give mainline USB its nodes

Decision
: The pstore chase (T1, T3, ml*, pk*) is paused: after many images, no witness of our mainline init exists without a UART, and every further pstore try is read through the same doubt (T3: back at 42 s, no marker: no bite, a lost ramoops region or no init cannot be told apart). Instead the working vendor kernel is used as the INSTRUMENT: our init on the vendor 4.4.302 kernel (proven: m1 enumerates and its window is read by the lab user) mounts debugfs and dumps what the mainline device tree needs into a larger log window: the running device tree (/proc/device-tree, merged with the overlay: the walleye hardware as the phone itself describes it), clk_summary, regulator_summary, pinctrl/gpio state, interrupts, iomem/ioports, the USB controller and PHY state in peripheral mode (dwc3 debugfs, the phy registers' bound clocks and regulators), the reserved-memory map, the PMIC/SPMI devices, the dmesg of that boot. These are facts from the running hardware (GPL kernel, observed behaviour), the clean-room wall holds (no blobs read). They give the dwc3/phy/regulator/clock nodes that mainline USB needs, so the mainline gadget can enumerate: the first real light. The UART cable stays the proper channel and is the author's purchase.

Why
: Each pstore try is a one-bit answer through a channel we cannot verify (the same empty pstore means no bite, no region or no init); the vendor kernel is alive, verified and readable through the lab-prepare window; the facts it holds are exactly what mainline USB lacks.

Rejected
: More pstore images without a witness (T4 pon notifier, further watchdog variants); waiting idle for the UART cable.

About
: walleye-first-fastboot-boot


<a id="2026-11-18-walleye-bisect-from-alive-by-fdtput"></a>
### 2026-11-18-walleye-bisect-from-alive-by-fdtput

Date
: 2026-11-18

Brief
: Bisect from the alive wpa dtb toward ours by fdtput edits per group, emptying overlay targets

Decision
: The x images are wpa with one group made equal to ours, by fdtput node removals and property edits on the dtb; a node the dtbo overlay targets is emptied, not removed. The groups change disjoint lines; xa (all groups) differs from ours only in pinned lines.

Why
: wpa is the alive tree closest to ours (same properties as pk2), so each group is a small, named change; keeping the overlay merging keeps the bootloader's step identical across images, so only the group can change the outcome.

Rejected
: A dtb merge tool that rewrites phandles by path (days of work, new code to trust); source-level splicing (ours and porthole's trees have different bases); removal from ours again (d1..d6 did that: all dead, uninformative); starting from pk5 (further from ours: more groups per image).

About
: walleye-first-fastboot-boot

Research
: walleye-fdt-bisect-x-built


<a id="2026-11-18-walleye-our-dts-gets-gpio-reserved-only"></a>
### 2026-11-18-walleye-our-dts-gets-gpio-reserved-only

Date
: 2026-11-18

Brief
: Give our dts the gpio-reserved-ranges property alone, one commit; leave pshold and the apps watchdog out until the try says they matter

Decision
: dt/msm8998-google-walleye.dts gets &tlmm gpio-reserved-ranges = <0 4>, <81 4>, with a comment naming its source (the alive taimen dtb, porthole's dtb, and the x1 bisect). Images y1 and y2 are ml6a plus that one dtb change.

Why
: Of 16 boots in the fdt bisect, x1 (the property removed from the alive tree) was dead twice and x2-x7 alive: the property is the cause. One change keeps the effect attributable (the item's own rule).

Rejected
: Adding restart@10ac000 (qcom,pshold) and the apps watchdog now: x4 was alive without them being ours, so the finding does not say they matter; they come after y1/y2 are read. Putting the property in a separate overlay or only in the image's dtb with fdtput: the source of truth is our dts, which the images must be built from. Changing the ramdisks or command line: they are the proven ml5a/pk5l ones, unchanged.

About
: walleye-first-fastboot-boot

Research
: walleye-y-built


<a id="2026-11-18-walleye-bringup-order"></a>
### 2026-11-18-walleye-bringup-order

Date
: 2026-11-18

Brief
: Bring walleye up in this order: PMIC, clean probes, charger, UFS read-only; then USB net, fuel gauge, touch, display, Wi-Fi; audio and the radios last

Decision
: The lane's builders and keeper take items by rank: 1 walleye-pmic-spmi, 2 walleye-dmesg-clean, 3 walleye-charger-smb2, 4 walleye-ufs-readonly; the unranked items follow in the order of the plan table. The research session itself queued each item with its needs and proof. Parts without a mainline driver (S6E3FA5 panel, PMI8998 fuel gauge, DRV2624, TAS2557) are upstream candidates: a clean-room port from the vendor's GPL sources, then sent upstream.

Why
: The first mainline dmesg shows the SPMI PMIC unbound, the smmu and serial probes failing; every later part rests on those. UFS rails are RPM regulators, so UFS does not wait for the PMIC. qcom_smbx is already in mainline, so a charging phone costs a dts node, and it ends the battery constraint of the keeper's rule. UFS read-only gives the phone's boot.img header and the firmware partitions the radios need.

Rejected
: Display first: the panel driver is new and a person must witness it, while ACM already reads a dmesg. Wi-Fi first: needs UFS to read firmware. Adopting porthole's 263 taimen patches whole: taimen-focused, one untested walleye board (mainline-path research). A fuel gauge before the charger: the gauge is an unmerged RFC; the charger is merged. PMIC as the gate of UFS (the brief's guess): the vendor tree puts UFS rails on the RPM.

About
: walleye-first-fastboot-boot

Research
: walleye-bringup-order-plan-made


<a id="2026-11-18-walleye-pmic-from-mainline-dtsi"></a>
### 2026-11-18-walleye-pmic-from-mainline-dtsi

Date
: 2026-11-18

Brief
: Include mainline's pm8998.dtsi and pmi8998.dtsi in our dts; leave the overlay's two reg-less nodes alone and tolerate exactly them in the test

Decision
: dt/msm8998-google-walleye.dts includes pm8998.dtsi and pmi8998.dtsi as the OnePlus 5(T) and Yoshino boards do; the stubs lose the five labels now real. The host check names the two nodes of the dtbo overlay (qcom,pm8998@0, qcom,pmi8998@3) as not ours and fails on any other reg-less spmi node.

Why
: Mainline binds PMICs through those two files with reg <usid SPMI_USID>; the reg-less lines of the first dmesg are the bootloader-merged overlay's downstream nodes, which no board file can remove.

Rejected
: Writing our own pmic nodes with the vendor-style names qcom,pm8998@0 so the overlay merges into them: a name no mainline file uses. Demanding zero reg-less lines: unreachable while the stock dtbo is merged, and the dtbo cannot be dropped (the bootloader picks it by idx 3). Porting the vendor PMIC node set whole: the charger and fuel gauge need their own bring-up (next items).

About
: walleye-first-fastboot-boot

Research
: walleye-z1-built


<a id="2026-11-18-walleye-gpucc-built-in"></a>
### 2026-11-18-walleye-gpucc-built-in

Date
: 2026-11-18

Brief
: Build CONFIG_MSM_GPUCC_8998 into the walleye kernel (=y); z2 is z1 with only that change

Decision
: build/walleye.config sets MSM_GPUCC_8998=y and build-kernel.sh refuses a kernel without it; image z2 = y2's image with z1's dtb and the new Image.gz, nothing else changed.

Why
: The initramfs carries no modules and the smmu's power domain is gpucc's GDSC (research walleye-smmu-timeout-gpucc-module). One change per image keeps a try readable.

Rejected
: Disabling the adreno_smmu node (status disabled): hides the fault and the GPU would need it later. Loading gpucc as a module from the initramfs: a second moving part for one driver. Fixing the serial supplier and phandles in the same image: two causes in one try cannot be told apart.

About
: walleye-first-fastboot-boot

Research
: walleye-smmu-timeout-gpucc-module


<a id="2026-11-18-walleye-clock-gcc-symbol-to-real-gcc"></a>
### 2026-11-18-walleye-clock-gcc-symbol-to-real-gcc

Date
: 2026-11-18

Brief
: z3 = z2 with only /__symbols__/clock_gcc pointed at the real gcc (fdtput); the stub node stays

Decision
: build/build-z3.sh sets /__symbols__/clock_gcc to /soc@0/clock-controller@100000 in z2's dtb; kernel, ramdisk, header, command line and AVB footer are z2's.

Why
: The overlay's clock users need #clock-cells to parse; the real gcc has it and a phandle, so one symbol line fixes the serial supplier and all four phandle lines. A post-compile edit leaves the generated stubs file alone (the other 124 stubs are still needed by the merge).

Rejected
: Disabling the overlay's nodes: the overlay is the bootloader's, not ours to edit. Giving the stub #clock-cells: a fake clock provider the serial would then bind against. Dropping the clock_gcc stub from the generator: dtc cannot put a second label on mainline's gcc node from our dts. More changes in the same image: one change per image.

About
: walleye-first-fastboot-boot

Research
: walleye-clock-gcc-stub-no-cells


<a id="2026-11-18-walleye-tty-read-through-root-exec"></a>
### 2026-11-18-walleye-tty-read-through-root-exec

Date
: 2026-11-18

Brief
: Read the gadget's tty through lab-agent root-exec (that one node, recorded) until the udev rule is fixed

Decision
: The banner try (lab PR 175) proved the phone speaks: 7 WALLEYE-BANNER lines, beats 11..17, gadget bound at ~54 s, read with a root-exec cat. The silence of the earlier reads was the host: /dev/ttyACM0 was root:uucp 0660 for the lab user (mll is in neither uucp nor, for this node, the udev rule's group), although /etc/udev/rules.d/70-lpoco-google-walleye.rules (lpoco 0.6.0) sets GROUP users MODE 0660 for SUBSYSTEM tty with ATTRS serial walleye-first-boot. Until orchestration settles why the rule does not apply to the tty node (to test with the gadget up: udevadm info and udevadm test of the node, the rule order against 60-serial.rules/50-udev-default), the keepers and readers may read and write THAT ONE device node through the lab's own `lab-agent root-exec -- COMMAND` (cat, stty, a single printf to the node: the commands named in the reader), every use recorded; no other root use, no host change, no group change.

Why
: Every try of the lane after first light learns through this tty; the author is away and nothing may wait on a host rule fix; root-exec is the lab's own sanctioned way to run a root command; the rule that should make it unnecessary is orchestration's tool to fix.

Rejected
: Waiting for orchestration's fix before reading anything more (the lane stalls); asking the author to add mll to uucp (a host change, his or orchestration's); changing the rule or the group myself (not the lane's).

About
: walleye-first-fastboot-boot


<a id="2026-11-18-walleye-banner-serial-not-root-exec"></a>
### 2026-11-18-walleye-banner-serial-not-root-exec

Date
: 2026-11-18

Brief
: The banner tty was denied because the image's serial was wrong; the root-exec reading (decision 2026-11-18-walleye-tty-read-through-root-exec) is withdrawn

Decision
: The root-exec reading of the gadget tty (decision 2026-11-18-walleye-tty-read-through-root-exec) is withdrawn: orchestration found the real cause. The banner image's USB serial is 'walleye-banner' (build/initramfs-mainline/init-banner line 39) while every other image and device.toml say walleye-first-boot, so the host rule (serial walleye-first-boot: GROUP users, MODE 0660) correctly did not apply to its tty node. No host or root change is needed: the banner init gets the serial walleye-first-boot (its product string may stay distinct) and the same serial check as build-mainline-light.sh has for init-ml; the readers keep their plain open with the retry on Permission denied and never use root-exec.

Why
: Orchestration read the host's kernel log (Product: Pixel 2 walleye (mainline banner), SerialNumber: walleye-banner): the rule is right, our image broke the contract of device.toml [host]; fixing the image keeps root out of the lane.

Rejected
: Reading as root through lab-agent root-exec (it hid our own bug and used a privilege the lane did not need); asking the author to change groups.

About
: walleye-first-fastboot-boot


<a id="2026-11-19-walleye-reader-runs-as-a-lab-job"></a>
### 2026-11-19-walleye-reader-runs-as-a-lab-job

Date
: 2026-11-18

Brief
: The tty reader runs as a lab-agent job: the keeper's sandbox denies the tty open

Decision
: The reader of the gadget's tty runs as a lab job, not inside the keeper session's sandbox: the keeper's Bash is sandboxed and denies the open of /dev/ttyACM0 although the ACL allows the lab user (z3 try, lab PR 184: getfacl shows user:mll:rw-, yet 'Permission denied' inside the sandbox; the banner2 try earlier read it). Practice 6 of the ecosystem is the right route anyway: tests and device work run on the lab machine through lab-agent. So: the keeper starts the reader FIRST as `lab-agent submit` of a small script (the reader invocation, WAIT=120, OUT=its material path, then `lab-agent wait`/`logs` for the output after the try), then runs `devlab fastboot boot now IMAGE` as before, then reads the job's output; the saved dmesg and facts land in the same material directory. The keeper does not disable its sandbox, does not use root-exec, and changes no permission; the job runs with the lab agent's own rights.

Why
: It is the lab's sanctioned way to run host-side checks unsandboxed (lab-agent submit), it needs no change of any permission, and the reader script and its self-test stay as they are.

Rejected
: Asking the keeper to disable its sandbox (a permission of the session, not the lane's to grant); running the reader through the author's terminal tab (a workaround of the same sandbox); root-exec (withdrawn).

About
: walleye-first-fastboot-boot


<a id="2026-11-18-walleye-z4-shell-keeps-port-open"></a>
### 2026-11-18-walleye-z4-shell-keeps-port-open

Date
: 2026-11-18

Brief
: z4: the init holds ttyGS0 open raw/-hupcl and the reader keeps one fd; no cttyhack

Decision
: z4 = z3 with only the init's console block changed (fd 4 held, stty raw -echo -hupcl, setsid busybox ash -i, retry on failed open, respawn at once, kmsg counter); the reader opens the tty once and never reopens

Why
: Echo with no answer means no process read ttyGS0: ash -i < ttyGS0 ends on host close and the old reader reopened per command. Review of busybox 1.36 source: cttyhack ignores stdin and may move the shell off ttyGS0.

Rejected
: setsid cttyhack (moves or no-ops, review); setsid -c (CONFIG_FEATURE_SETSID_CTTY not in our busybox); keeping the per-command reopen with a longer wait (the hang-up is the fault)

About
: walleye-first-fastboot-boot


<a id="2026-11-19-walleye-reader-plain-background-process"></a>
### 2026-11-19-walleye-reader-plain-background-process

Date
: 2026-11-18

Brief
: The tty reader runs as a plain background process of the keeper; the lab-agent job route is withdrawn

Decision
: The lab-agent job route for the tty reader (decision 2026-11-19-walleye-reader-runs-as-a-lab-job) is withdrawn: lab-agent's GitHub token answers 401 (journal: poll error ... lab-agent-jobs ... 401 every 5 s), so no job is ever picked up (z3 try, z5b try). The reader runs as a plain background process of the keeper (as in the z4 and z5 tries, which worked: the keeper opened the tty and read it), started BEFORE the boot with nohup, its output in the lab-material path; the keeper's own sandbox did open /dev/ttyACM0 in those tries (the 'sandbox' denial of the z3 try was the reader's last reboot write after the node vanished, lab research walleye-z3-ttyacm-not-a-permission-problem). No lab-agent submit, no root-exec.

Why
: The job route cannot work while lab-agent is retired; the plain background process has worked twice; the lane must not wait on the author for a token of a tool being retired.

Rejected
: Renewing lab-agent's token (the author's hands, for a retiring tool); running the reader through the coordinator each time (it does not scale and keeps the coordinator on the critical path).

About
: walleye-first-fastboot-boot


<a id="2026-11-18-walleye-z6-dmesg-fix-order"></a>
### 2026-11-18-walleye-z6-dmesg-fix-order

Date
: 2026-11-18

Brief
: Fix the z6 dmesg in this order: disable adreno_smmu, then c1 on the z6 init with debugfs and facts, UFS read-only, USB net, touch, display; leave vendor-overlay noise

Decision
: 1 walleye-dmesg-clean: dts sets &adreno_smmu disabled (no gpu_gx WARN, no deferral, gcc/gpucc sync_state clears for it); the reader mounts debugfs and saves devices_deferred. 2 walleye-try-c1 rebuilt on the z6 init (charger node, rradc). 3 walleye-ufs-readonly (ufshc, ufsphy, rails, UFS and QMP-UFS config). Then usb-net, touch, display. The vendor-overlay noise (serial@c16f000, i2c@c179000, bt_wcn3990, mnh-sm, reg-less PMIC nodes), psci -3 and the misaligned-image line are recorded as known and not fixed until walleye-dtbo-overlay-id says whether the overlay is needed.

Why
: Only G1 is a kernel WARN and the only one that holds a probe; the rest is noise from a overlay we do not own or firmware we cannot change. The charger and UFS each need their own dts and config, not a dmesg fix.

Rejected
: Fixing the vendor clock ids with a translation table in the dtb (a dtb cannot translate ids, and the overlay stays the bootloader's). fw_devlink=permissive to hide sync_state (hides, does not fix). Powering the GFX rail now (the rail is not known yet and GPU is far down the order).

About
: walleye-first-fastboot-boot

Research
: walleye-z6-dmesg-mapped

Tracked by
: walleye-dmesg-clean


<a id="2026-11-18-walleye-charger-supplier-permissive-then-modelled"></a>
### 2026-11-18-walleye-charger-supplier-permissive-then-modelled

Date
: 2026-11-18

Brief
: Charger deferred on tps61099: permissive devlink to prove, then a modelled fixed regulator

Decision
: For the charger's deferral on its supplier /soc@0/tps61099 (no driver for the boost converter): two steps, the cheap one first. (1) c3 = c2 with ONLY the kernel command line changed, fw_devlink=permissive added: it proves whether the charger probes once the unmet supplier no longer blocks it (the charger driver does not need that supplier to run); one try. (2) the proper model, if (1) shows the charger working: the tps61099 as the board describes it, read from the phone's running fdt (the material path of vfa: the node's compatible, the enable GPIO and the regulator it makes), as a regulator-fixed (or gpio-controlled fixed regulator) node in OUR dts with the GPIO from the running fdt, so the supply link is met without a driver for the chip; then c4 = c2 with that dts and without fw_devlink=permissive, and fw_devlink back to its default. The choice and its reasons go into the decision row.

Why
: Permissive devlink is a one-argument experiment that answers 'is the supply the only blocker?' at the cost of one image; the modelled regulator is the right end state and needs no driver; dropping the supply link in the dts would hide a real part of the board.

Rejected
: Removing the supplier from the dts only (hides the hardware); waiting for a tps61099 driver (none exists; a fixed regulator is what the board does for this boost); leaving fw_devlink=permissive forever.

About
: walleye-first-fastboot-boot


<a id="2026-11-18-z8-is-c2-plus-the-pmic-watchdog-on-z7-s-ramdisk"></a>
### 2026-11-18-z8-is-c2-plus-the-pmic-watchdog-on-z7-s-ramdisk

Date
: 2026-11-18

Brief
: z8 is c2 plus the PMIC watchdog, on z7's ramdisk, header and AVB; the series' tree is required by build-kernel.sh

Decision
: z8 = c2's kernel config and dtb (charger and battery kept) + CONFIG_PM8916_WATCHDOG=y (series at linux-phone-oco/linux e123d3bff on v7.3) + &pm8998_wdt { wakeup-source; status okay }. Image from z7's ramdisk, header, command line, AVB. build-kernel.sh now refuses a tree without pm8998_wdt.

Why
: Row walleye-kernel-pmic-wdt says z8 on the z7 base after the charger item; the dts and walleye.config are linear, so the charger stays (c2 deferred on tps61099, noise not a crash). One variable changes against c2: the watchdog.

Rejected
: z7 plus watchdog without the charger: would need the charger disabled by fdtput and a second config; more machinery, less like the tree.

About
: deep-sleep

Tracked by
: walleye-kernel-pmic-wdt


<a id="2026-11-18-walleye-no-pmic-bite-until-reset-type"></a>
### 2026-11-18-walleye-no-pmic-bite-until-reset-type

Date
: 2026-11-18

Brief
: No more PMIC bites until its reset type is a restart with a way back

Decision
: No further PMIC watchdog bite on walleye until the bite's reset type is known to be a restart with a recorded way back. The first bite (z9, lab PR 236) proved the watchdog bites 20 s after arming, but the phone then stayed off the USB bus (neither Android nor fastboot) and needs the author's hands (hold power ~15 s): the PMIC's bite ended in a power-off, not a reset. Until the research below answers it, phone work that needs the phone to come back by itself is limited to the tries that return through the SoC (the kernel's own reboot, panic=5, the SoC watchdog), which have always come back; the PMIC bite is not one of them.

Why
: The author is away and nothing may need his hands (his word); an experiment whose normal outcome is a dead phone is not one that returns by itself; the reset type of the PMIC's S2 stage is a PMIC setting (PON), readable and settable by the kernel, so the fix is a change of that setting, not a retry.

Rejected
: Repeating the bite to look for a different outcome; asking the author for a power-cycle after every bite; disabling the PMIC watchdog series (it is the upstreams lane's proof row and the series itself is fine).

About
: deep-sleep


<a id="2026-11-19-walleye-minimal-dtbo-try"></a>
### 2026-11-19-walleye-minimal-dtbo-try

Date
: 2026-11-18

Brief
: Keep the stock dtbo until the kernel's real faults are fixed; then try one minimal dtbo (empty overlays, stock ids) on slot b

Decision
: No dtbo write now: the id is known (0x1bc rev 3) and the overlay's noise is harmless with clk_ignore_unused. Later, one try with a dtbo built on the host from the stock table with every overlay empty, original dtbo.img kept for restore, health report after.

Why
: Overlay hypothesis was falsified as the cause of no-start (walleye-overlay-enables-what-result); a dtbo write cannot be read back, so it waits until it can buy something.

Rejected
: Writing a one-entry dtbo with only 2704: wrong id for walleye. Writing now: no fault it fixes. Dropping the dtbo partition: bootloader may refuse, no way back.

About
: walleye-first-fastboot-boot

Research
: walleye-dtbo-overlay-id-how-it-stands

Scope
: walleye keeper

Tracked by
: walleye-dtbo-minimal-try


<a id="2026-11-18-walleye-pmic-bite-read-then-warm"></a>
### 2026-11-18-walleye-pmic-bite-read-then-warm

Date
: 2026-11-18

Brief
: Read the PON S2 registers first (no bite), then bite only with the type read back as warm; hard after warm restarts

Decision
: Settle the power-off by reading 0x54-0x57, 0x5a, 0x5b, 0xc5 on z9 (no bite), make the S2 type a dt property written with the downstream sequence and read back, choose warm (0x01) for the first bite, hard (0x07) only once warm restarted the phone. The series' fixed hard default is raised to the upstreams lane as a question once measured.

Why
: qcom-pon is ruled out as the overwriter; the vendor never writes the WD type, so no source tells the walleye value; off-the-bus does not prove power-off. A read costs no bite. Warm resets the MSM without cycling PMIC rails, the same class as the reboots that always came back.

Rejected
: Another bite with hard to look (breaks the no-bite decision); switching to shutdown (never restarts); patching qcom-pon to own the type (it writes none of it, and the type belongs to the watchdog); guessing the vendor fdt value (the vendor never sets it).

About
: deep-sleep

Research
: walleye-pmic-bite-reset-type-how-it-stands

Scope
: walleye keeper, builder, upstreams lane

Tracked by
: walleye-pmic-wdt-bite-try-warm


<a id="2026-11-18-walleye-tps61099-fixed-regulator-supplier-disabled"></a>
### 2026-11-18-walleye-tps61099-fixed-regulator-supplier-disabled

Date
: 2026-11-18

Brief
: Model the TPS61099 as our own fixed regulator and disable the overlay's driverless /soc@0/tps61099, not a regulator-fixed at that node

Decision
: Step 2 of the charger-supplier decision is done this way: a regulator-fixed node of ours (pm8998 gpio 5, active high, no boot-on) carries the board's boost rail, and our dts sets status disabled on /soc@0/tps61099 so the overlay's copy of that node (compatible ti,tps61099, no driver) makes no device and fw_devlink DROPS the charger's wait (it is not met: external-vbus-supply still names the overlay's child, and qcom_smbx asks for no regulator, so the regulator has no consumer yet). c4 = c2 with that dtb only, default fw_devlink.

Why
: The bootloader merges the vendor overlay over our dtb and replaces a compatible we give /soc@0/tps61099, so the regulator-fixed the first decision named cannot live at that node (checked with fdtoverlay on the real dtbo entry 3). The regulator is what the board does for the rail; the disabled node is the one unmodelled thing, kept narrow and commented.

Rejected
: regulator-fixed at /soc@0/tps61099 (the overlay overwrites its compatible); a child-node regulator under the overlay's node (no device is made for a child of a non-bus node); leaving fw_devlink=permissive (hides every missing supplier); a tps61099 driver (none exists, a kernel change for one gpio); dropping the supplier from the dts alone (hides the part).

About
: walleye-first-fastboot-boot

Research
: walleye-c4-built

Amends
: 2026-11-18-walleye-charger-supplier-permissive-then-modelled

Tracked by
: walleye-try-c4


<a id="2026-11-18-walleye-restart-gate-before-charger-try"></a>
### 2026-11-18-walleye-restart-gate-before-charger-try

Date
: 2026-11-18

Brief
: No image that probes the charger is tried until a restart gate passes on its control; c4 waits behind c5 (module unloaded) and c6 (module loaded late)

Decision
: Every image that probes the charger is tried in two steps from one build: c5 (driver module not loaded) must pass tests/host/restart-check.sh first; then c6 loads it 40 s after enumeration. The gate reads the host journal: the gadget leaves the bus within 200 s of enumerating. No long try (more than the 180 s self-reboot) of a charger-probing image until the gate has passed with it; the deadman for such a try is the PMIC watchdog with a proven restart S2 type, never the apps watchdog or the init's reboot alone.

Why
: c3 left the bus never again for 28+ min (host journal) while the identical init restarted c2 at exactly 180 s: the reset request itself did not take effect, so no in-image reboot is a way back; the only visible difference is the charger probe. One build with the load decided by the command line keeps c5 and c6 byte-equal but for the cmdline (the c3 method), so a gate fail isolates the probe.

Rejected
: Trying c4 next (it probes the charger from boot: it would very likely hang again and cost the author's hands without telling which register); making the init stop the charger before reboot (the driver has no stop path and the cause is unproven); waiting for the apps watchdog (never shown to restart this phone; T3 left no marker); reading pstore after the hold (a PMIC hard reset loses DDR); a bisect of fw_devlink alone (the dmesg shows the charger the only new probe).

About
: walleye-first-fastboot-boot

Research
: walleye-c3-hang-how-it-stands

Scope
: walleye keeper, builder; walleye-try-c4, walleye-try-c5, walleye-try-c6

Tracked by
: walleye-try-c6


<a id="2026-11-18-walleye-c6-waits-for-the-author"></a>
### 2026-11-18-walleye-c6-waits-for-the-author

Date
: 2026-11-18

Brief
: c6 (the charger loaded late) waits for the author's presence; the safe tries and the builds go first

Decision
: c6 (the charger driver loaded 40 s into the try) is the one try of the lane whose realistic bad outcome is a phone that does not restart by itself (c3's reading, unproven). With the author away it waits for a moment when he can be at the phone, and runs then in ONE batch with the other risky tries (a PMIC bite read-back, the dtbo write), so a single power-hold covers them. Until then the phone queue works on tries that return by themselves: the build items go first (UFS read-only, USB networking, the phone-state wiring). No PMIC-side deadman is invented for the try: the PMIC watchdog's reset type is itself unproven (decision 2026-11-18-walleye-pmic-bite-read-then-warm).

Why
: The author's word: nothing may need his hands while he is away; one hold for several tries is cheaper for him than one per hang; the build and research queue is long enough to use the time.

Rejected
: Running c6 now and parking the phone on a hang (it would block UFS, networking and every other phone item until he is back); a deadman through the PMIC bite (its reset type is not known to restart).

About
: walleye-first-fastboot-boot


<a id="2026-11-19-walleye-ufs-listed-by-sysfs-and-one-dd"></a>
### 2026-11-19-walleye-ufs-listed-by-sysfs-and-one-dd

Date
: 2026-11-18

Brief
: List the UFS from sysfs and read the boot header with one read-only dd, in the init; no lsblk, no mount, no by-name links

Decision
: The z11 init lists the UFS itself: /bin/ufs-lsblk reads the SCSI disks and partitions (GPT names from the uevent PARTNAME) from sysfs, /bin/ufs-hdr reads 48 bytes of the partition boot_a with one dd. The proof test walleye-ufs-lsblk (tests/host/ufs-lsblk-check.sh) passes on a LUN, a partition named boot_a, the banner equal to the command's answer, and a header with magic ANDROID!.

Why
: Busybox 1.36 has no lsblk and the initramfs has no udev, so no /dev/disk/by-name exists; the kernel's own sysfs names every partition and needs no write. One dd of one sector is the least that reads a header.

Rejected
: A static lsblk or util-linux in the ramdisk (a second build for a listing sysfs gives); a udev or mdev rule for by-name links (more running code near the disk); mounting a partition read-only (a mount can replay a journal or write); reading the whole boot partition (nothing needs more than the header page).

About
: walleye-ufs-readonly

Research
: walleye-z11-built

Scope
: walleye

Tracked by
: walleye-try-z11


<a id="2026-11-18-walleye-ufs-research-before-the-try"></a>
### 2026-11-18-walleye-ufs-research-before-the-try

Date
: 2026-11-18

Brief
: No UFS probe on the phone until the yoshino failure mode is understood for the Pixel 2's card

Decision
: The z11 try (UFS probed by our own kernel) does not run until a research row has answered whether probing the Pixel 2's UFS can damage what the phone boots from. The builder found a hazard in the mainline record: the Sony Xperia XZ1 family (yoshino, MSM8998) keeps UFS disabled upstream because its card needs quirks and the probe left the bootloader erased. UFS holds this phone's bootloader and both Android slots, which is the only way back; a read-only disk setting in our init does not protect against what the host controller's reset and link startup do. So: first research (the Pixel 2's UFS device vendor/model/firmware, read from the running Android over adb: /sys/class/scsi_host, /sys/devices/platform/soc/*.ufshc, the vendor kernel's ufs dmesg lines, getprop; what upstream says about yoshino's failure mode, which quirks apply, and whether our kernel's UFS driver would apply them), then a decision with what is learned; if any real chance of a wipe remains the try needs the author's word (a risk to the phone's recovery goes up to him).

Why
: The lane's rule: nothing that can leave the phone without its bootloader or the Android reference runs on a guess; UFS is the one device whose misbehaviour cannot be undone from fastboot.

Rejected
: Running z11 on the strength of the read-only disk flags; waiting for the author without research (he would be asked an unready question).

About
: walleye-first-fastboot-boot


<a id="2026-11-18-walleye-ufs-try-needs-quirks-and-the-authors-word"></a>
### 2026-11-18-walleye-ufs-try-needs-quirks-and-the-authors-word

Date
: 2026-11-18

Brief
: z11 (UFS probe) stays unrun: first backport Sony's Hynix quirks in our kernel; then the try goes to the author, who owns the recovery risk

Decision
: The research is done: a real chance of the Sony failure remains (Hynix card, unpublished mechanism, no way back from an erased bootloader). Steps: (1) build item walleye-ufs-hynix-quirks: our kernel gets Sony's Hynix quirk set in the ufs-qcom fixups, a new image z12 with the UFS probe, built only; (2) research item walleye-ufs-card-identity: learn the card's model and firmware without probing it, to see whether it is one of Sony's two purge models; (3) only then the phone item walleye-try-z11 goes to the author with the plain risk. Until his word the UFS-enabled images do not run.

Why
: The measured card is Hynix, the maker Sony's quirks single out; upstream says nobody tested the mechanism and an erased bootloader has no known recovery; measured-not-claimed forbids running on a read-only init alone.

Rejected
: Run z11 now on the read-only init (the erase is not a write from our side, so read-only flags prove nothing); never enable UFS (no storage, no mainline distro); a bootloader backup as protection (unreadable without root, useless when fastboot is gone); copy the OnePlus 5 setup as proof (its card is not known to be Hynix).

About
: walleye-first-fastboot-boot

Research
: walleye-ufs-hazard-verdict

Amends
: 2026-11-18-walleye-ufs-research-before-the-try

Scope
: walleye lane: keeper, builder, coordinator, the author

Tracked by
: walleye-ufs-hynix-quirks


<a id="2026-11-18-walleye-hynix-quirks-in-the-fixups-table"></a>
### 2026-11-18-walleye-hynix-quirks-in-the-fixups-table

Date
: 2026-11-18

Brief
: Carry Sony's three Hynix UFS quirks in ufs-qcom's fixups table for every Hynix card; one lane applies after the device is read

Decision
: Backport as quirks keyed on SKHYNIX ANY_MODEL in our fork topic/ufs-hynix-quirks; z12 changes only the kernel

Why
: Sony: a probe without them erased the bootloader; purge refusal in core covers every path through ufshcd_query_flag

Rejected
: A Kconfig switch for one lane before link startup (Sony's way): restricts every UFS device of the kernel; model/revision-specific no-purge: the card's model is unreadable without root

About
: walleye-first-fastboot-boot

Research
: walleye-z12-built

Tracked by
: walleye-ufs-hynix-quirks


<a id="2026-11-18-walleye-android-disposable-no-bricking"></a>
### 2026-11-18-walleye-android-disposable-no-bricking

Date
: 2026-11-18

Brief
: Android on walleye is throw-away; the one hard line is bricking

Decision
: The author's word (2026-11-18, relayed by the top coordinator, verbatim): "if they need root access for more detailed analisys, they can add it, again android is to be treated like throw away , the only concern to avoid bricking the phone as much as we can if possible without crazy hurdles". So: (1) the Android on walleye is disposable: the lane may root it (LineageOS userdebug adb root, or a Magisk-patched boot on the inactive slot), change its settings, read anything from it, and data loss there does not matter; (2) the one hard line is bricking: never write the bootloader or its siblings (xbl, abl, devcfg, tz, hyp, keymaster and the other firmware partitions) or the partition tables, and keep at least one slot booting at all times with a recorded way back (the original boot/dtbo/vbmeta of a slot read back over adb root into the lab with sha256 BEFORE a write to that partition, restore by fastboot flash); (3) 'no crazy hurdles': a write to a slot's boot, dtbo or vbmeta partition with that backup and the other slot intact is the lane's call, recorded; fastboot flash/erase/set_active outside that remain refused by the guards; (4) UFS probing from our kernel stays decided separately (decision 2026-11-18-walleye-ufs-try-needs-quirks-and-the-authors-word): the author's bound is bricking, and a UFS probe is exactly that risk, so it goes to him with what root learned.

Why
: It is his word, in his own terms, for the thing that ends the lane (a bricked phone) and the thing that does not (Android's data and settings); it widens the reading side (root) at once and the writing side only with a backup.

Rejected
: Treating Android's state as precious (it slows every analysis); treating partition writes as free (the bootloader family and the partition tables stay out of any write); asking the author for each root step.

About
: walleye-first-fastboot-boot


<a id="2026-11-18-walleye-ufs-wait"></a>
### 2026-11-18-walleye-ufs-wait

Date
: 2026-11-18

Brief
: No UFS probe for now: wait for an EDL way back or the author's explicit go

Decision
: The author's answer on the UFS probe, verbatim (2026-11-18, relayed by the top coordinator): "Yes, wait". So: no UFS probe from our kernel on the phone for now. z13 (kernel topic/ufs-hynix-quirks d49d54405, boot-z13.img) stays BUILT AND UNRUN. The UFS items wait until an EDL way back for walleye is known, or the author says go explicitly. The lane goes on with USB networking, touch and display from the RAM-booted ramdisk. Researching an EDL way back (is EDL reachable on the Pixel 2, test points, what the public record says of recovering a Pixel 2 whose bootloader is gone) is a research item in its own right.

Why
: His bound is bricking; a UFS probe carries the one risk the lane cannot undo (the yoshino failure left the bootloader erased, and no way back is known); the real parts that need no storage are enough work for a long time.

Rejected
: Probing once for the identity 'to see' (the identity is already read as root); probing with the quirks and a guard that is checked only by source counts.

About
: walleye-first-fastboot-boot


<a id="2026-11-18-walleye-edl-no-way-back-wait-holds"></a>
### 2026-11-18-walleye-edl-no-way-back-wait-holds

Date
: 2026-11-18

Brief
: No way back is known, so the UFS wait holds until the author's explicit go; first, read back the boot chain as files (no risk)

Decision
: The condition 'an EDL way back is known' (decision 2026-11-18-walleye-ufs-wait) is NOT met: no Google-signed MSM8998 firehose programmer is public, no walleye test point is published, Google's repair tool does not cover the Pixel 2 (research 2026-11-18-walleye-edl-way-back). So the UFS items stay waiting; only the author's explicit go lifts it, knowing that an erased bootloader means the phone is lost. Meanwhile one risk-free step is queued for the keeper: read back the phone's own boot chain (xbl_a/b and the partitions listed in the research) over adb root as mode-600 files with sha256, kept on the lab machine, never in a repository. It restores nothing without a matching programmer; it costs nothing and is what a programmer or a service route would need.

Why
: Evidence: the owner of the edl tool says no Pixel loader was released or leaked (2021); a ~200-loader survey lists none; every Pixel 2 hard-brick thread 2018-2025 ends without a method; a loader for any other phone is refused by the fused PK hash. The author's bound is bricking; this keeps it.

Rejected
: Treating Google's factory image or fastboot as a way back (needs a running bootloader, the very thing lost). Buying or downloading a leaked loader from service sites (clean-room, and a mismatch is refused). Opening the phone to hunt test points (no public map; risk to the only reference phone). Entering EDL with adb reboot edl to 'see' (no recovery value without a programmer; a state change on the phone for nothing). Lifting the wait on our own because the probe is 'probably safe' (the mechanism of the Sony erase is unpublished).

About
: walleye-first-fastboot-boot

Research
: 2026-11-18-walleye-edl-way-back

Amends
: 2026-11-18-walleye-ufs-wait

Scope
: walleye lane: coordinator, keeper, builders; the author


<a id="2026-11-18-walleye-steps-open-not-failing"></a>
### 2026-11-18-walleye-steps-open-not-failing

Date
: 2026-11-18

Brief
: Steps nobody has tried are claimed open; failing only where a check ran and failed

Decision
: Of the 113 steps of docs' bring-up chain, walleye claims 17 done (each with proof, run and image), 3 partial, 1 failing (watchdog-way-back, from the z9 bite) and 92 open. A step nobody has tried on this phone is open, not unknown and not failing; charger-online is partial because c3 probed it online but the restart gate is not passed.

Why
: docs' bringup-chain-walleye test needs every step claimed; unknown would fail it, failing would say a check ran. open says: not done, not tried.

Rejected
: unknown for the untried steps (the chain test refuses it); the draft's failing for charger-online (c3's charger-check passed); the draft's open for watchdog-way-back (z9 bit and the phone stayed off)

About
: walleye-first-fastboot-boot

Research
: walleye-z9-tried-pmic-wdt-bites


<a id="2026-11-18-walleye-z16-rename-the-qup-node"></a>
### 2026-11-18-walleye-z16-rename-the-qup-node

Date
: 2026-11-18

Brief
: z16: rename our QUP node qup@c179000 so the overlay's i2c@c179000 cannot overwrite it; not a compatible edit

Decision
: Name our controller node at 0xc179000 qup@c179000 (same-length substitution of node and its two symbol paths in z15's dtb). The overlay's i2c@c179000 then stands as a separate driverless node. Check after the overlay merge (fdtoverlay with dtbo entry 3), not on our dtb alone.

Why
: The merge is by node name, so our dtb alone shows the right compatible while the merged tree has the downstream one (z15 proved it on the phone and fdtoverlay reproduces it).

Rejected
: Setting the compatible in our dtb (the item's first wording): already the value, overwritten by the overlay. Editing the dtbo: it is the phone's own partition and the control we compare against. Repointing the soc symbol or emptying the overlay target: hits every other fragment on soc. A dtc round trip to rename: rewrites the whole dtb for a one-word change; the byte substitution leaves nine bytes different.

About
: walleye-first-fastboot-boot

Research
: walleye-z16-built

Scope
: walleye builds from z16 on keep the node name qup@c179000

Tracked by
: walleye-build-z16-i2c-compatible


<a id="2026-11-19-walleye-overlay-collisions-as-a-class"></a>
### 2026-11-19-walleye-overlay-collisions-as-a-class

Date
: 2026-11-18

Brief
: The overlay merges by name: list every collision with one host test and rename them all; the dtbo write only as a fallback

Decision
: The stock dtbo overlay (entry 3, picked by the bootloader) is merged into our dtb by name, and a node of ours with the same path and name as one the overlay writes is overwritten (z16: i2c@c179000 under &soc; z17: pmi8998@3 under the spmi bus). Seen twice, so the class gets the root answer, not a third node-by-node fix: (a) a host test lists EVERY collision at once (every node path the overlay writes by name against our dtb's paths, with the properties it writes), and ALL colliding nodes are renamed in one change, keeping labels and phandles (the qup@c179000 move), so the overlay's nodes stand beside ours and ours stay intact; the test then guards every later dts change (a new node that collides fails the check before any phone try). (b) is not available: the bootloader chooses the entry and passes androidboot.dtbo_idx itself; its source is not public; nothing on a fastboot boot is known to make it skip or pick another entry (and writing nothing is the lane's rule). (c) the minimal dtbo write stays the fallback only for what cannot be renamed (a node whose name the binding fixes, like soc or the root), attended and with the phone's own dtbo backed up first; it becomes the answer only if the collision test finds such a node, and then the top coordinator puts it to the author. Class lines for the record: (1) what happened: the overlay rewrote our i2c node and our pmi8998 node by name, two phone tries apart; (2) why it fits the class 'a sign seen twice': one cause (a merge by name at boot that we do not control), two nodes found by two tries; (3) the answer: list the whole class with one host test and fix it whole, then make the test a gate.

Why
: It is the cheapest answer that holds: host-side, no phone try to find each collision, no write to the phone, and it turns a repeating surprise into a check.

Rejected
: Fixing nodes one by one as tries find them (each costs a phone try); writing a minimal dtbo now (an attended write for what renames can solve); steering the bootloader's overlay choice (not known to be possible).

About
: walleye-first-fastboot-boot


<a id="2026-11-18-walleye-z18-not-built-pmi8998-reg-no-effect"></a>
### 2026-11-18-walleye-z18-not-built-pmi8998-reg-no-effect

Date
: 2026-11-18

Brief
: Do not build z18 'pmi8998@3 gets a reg': it cannot change the pmi8998 gpio; first read why pmic@2's gpio is absent (facts from the init), then change the dtb

Decision
: The backlog item walleye-build-z18-pmi8998-reg stays open with a corrected note; no image is built from it. After the overlay-collisions test, the next build is z17's image plus an init (or loglevel) that reads the spmi devices, devices_deferred and the gpiochips, so the dtb change that follows rests on a read fact.

Why
: The reg-less nodes are the overlay's and the spmi core skips them with continue (v7.3 spmi.c); ours have reg; the config has the drivers. A build that cannot change the outcome costs a phone try.

Rejected
: Adding a reg to qcom,pmi8998@3 in our dtb: merged by name it would sit beside or inside our pmic@3 at the same usid and cannot reach pmic@2's gpio. Deleting the overlay's nodes: the bootloader merges the overlay, we cannot. Building z18 anyway as a try: no change, a wasted phone slot.

About
: walleye-first-fastboot-boot

Research
: walleye-z18-premise-falsified

Tracked by
: walleye-build-z18-pmi8998-reg


<a id="2026-11-18-walleye-overlay-collision-fix-stub-label"></a>
### 2026-11-18-walleye-overlay-collision-fix-stub-label

Date
: 2026-11-18

Brief
: A label the overlay targets is a stub, never a real node: delete mainline's pcie0 (disabled) and stub its label; the qup rename goes into the dts too

Decision
: The collision test (tests/host/overlay-collisions.sh) is the gate: an overwritten property of a node of ours is a collision unless the allow file names it. Fixes: /delete-node/ &pcie0 with a stub pcie0 label (regenerated stubs), blsp1_i2c5 redefined as qup@c179000; z19 carries the pcie one on z17. build-all.sh runs the test on the built dtb; CI runs its selftest.

Why
: z16 and z17/z18 were found by phone tries; the class is found by one host merge. The control dtbo is not in CI (proprietary), so CI proves the test, the lab's build gates the dts.

Rejected
: Allow-listing the pcie overwrite (a disabled node today; a later dts change enabling pcie would silently take the vendor reg); renaming the pcie node (the overlay reaches it by label); a Python or C diff tool (no new Python).

About
: walleye-first-fastboot-boot

Research
: walleye-z19-built

Tracked by
: walleye-overlay-collisions


<a id="2026-11-19-walleye-touch-gpio-diag-first"></a>
### 2026-11-19-walleye-touch-gpio-diag-first

Date
: 2026-11-18

Brief
: Settle which defer leaf the touch gpio hits with a read-only z-next read and a dyndbg diagnostic kernel; change no dts until a leaf is named

Decision
: No dts change is queued: the specifier is proven valid. Step 1: read-only z-next reads of the pinctrl and gpio-device facts. Step 2: a diagnostic image with CONFIG_DYNAMIC_DEBUG=y and CONFIG_DEBUG_GPIO=y and dyndbg for gpiolib, gpiolib-of and pinctrl core on the command line, so the next boot prints the exact leaf and errno. The fix is written from that line.

Why
: Source reading proves the specifier and removes candidate causes but cannot choose between two defer leaves; a dts guess would burn a z build and a phone try on a premise already falsified once (z18 renaming, lab PR 314).

Rejected
: Guess a dts fix (hog the gpio, add a pinctrl-0 pin node, rename the label, change the number): the specifier and pin config are proven not at fault; a hog uses the same request path and a failing hog drops the chip. Replace the regulator-fixed by something else or drop the supply: hides a defect every pmic gpio consumer will meet. Force a re-probe by unbind/bind on the phone: a write, and it repeats the silent failure without debug prints.

About
: walleye-first-fastboot-boot

Research
: walleye-touch-gpio-defer-leaves


<a id="2026-11-19-walleye-compare-with-android-for-every-part"></a>
### 2026-11-19-walleye-compare-with-android-for-every-part

Date
: 2026-11-18

Brief
: Every part starts with a captured comparison against live Android, before theory

Decision
: The author's question (2026-11-19, via the top coordinator, verbatim): "why cant we use comparison with what android does for everything like we did for storage ? is it too prici on time and effort ? cant be automated with small makeshift tools for analysis ?". The answer, and the method from now on: yes, for every part. Android runs the same hardware correctly every boot, and the live phone is readable as root (disposable Android: decision 2026-11-18-walleye-android-disposable-no-bricking). So the first step of every part, BEFORE theory about why our kernel does not bring it up, is a comparison tool run: capture the part's state on live Android over adb root (gpio, pinctrl, regulators, clocks, the part's device-tree nodes from /proc/device-tree, its driver's sysfs/debugfs, its dmesg lines), capture the same files from our kernel over the network shell, and diff them normalised: which pins are driven at what level and direction, which regulators are on at what voltage, which clocks run at what rate, which properties the running fdt carries that ours does not. It is cheap (one read-only phone visit of minutes and a small script of shell/awk/dtc; no Python), it replaces rounds of theory (the touch lane has used six phone tries on guesses), and it can be automated: the capture and diff script is kept in the lab (tests/host/part-compare.sh PART with a per-part file list), and orchestration may lift it into lpoco-bringup as a general helper. Order for each part: (1) the comparison run, (2) read what differs, (3) change the dts or config for exactly that, (4) the try.

Why
: Cost: small; benefit: it answers 'what does Android do that we do not' by measurement, which the theory rounds (z17, z18) could not; it is how storage was understood.

Rejected
: Reasoning from kernel source about why a part fails before looking at what the working Android sets (the pattern of the touch lane); building a diagnostic kernel for every part first.

About
: walleye-first-fastboot-boot


<a id="2026-11-19-walleye-ufs-off-by-a-gate"></a>
### 2026-11-19-walleye-ufs-off-by-a-gate

Date
: 2026-11-18

Brief
: UFS off in every image by a host gate; the accident told to the author plainly

Decision
: Until the author says go, UFS is OFF in every image of the lane, by a gate and not by hope: (1) the shared dts gets &ufshc and &ufsphy status = "disabled" (the z11/z13 UFS experiments live in their own dts variant, not the shared one); (2) tests/host/ufs-off-image.sh IMAGE (or DTB) unpacks a boot image, takes every appended dtb, merges the stock dtbo overlay entry 3 when the overlay could enable it, and fails if ufshc@1da4000 or the ufs phy is enabled; it runs on EVERY image before a keeper boots it (the keeper recipe says so) and in build-all.sh and CI on every built image; (3) the existing images that have UFS on (z11 to z20 and any built from main since) are listed and NOT booted again; a z21 is built with UFS off to continue the touch work; (4) the author is told plainly what happened, with the evidence that the card enumerated and was read at least four times and nothing was erased (bootloader intact), as information for his decision, not as a licence. Class lines: (a) what happened: a UFS enable meant for one parked image landed in the shared dts and every later image probed the card; (b) why it fits the class 'a decision held in prose, not in a check': the wait was a sentence in a record, the images were the thing that acted; (c) the answer: put every held decision where the artefact is checked (the image's dtb), and make the keeper test the artefact, not the item.

Why
: The author's bound is bricking; the lane broke the letter of his 'Yes, wait' without meaning to; the right response is a check that makes it impossible again, and honesty about what happened.

Rejected
: Leaving UFS on because the card survived (a few reads are no proof of safety in every sequence); hiding the finding; reverting images by hand without a gate.

About
: walleye-first-fastboot-boot


<a id="2026-11-19-walleye-stubs-disabled"></a>
### 2026-11-19-walleye-stubs-disabled

Date
: 2026-11-19

Brief
: Disable the overlay-stubs container: the stock overlay's nodes under our stub labels must not claim our gpios in the kernel's shared-gpio scan

Decision
: /vendor-overlay-stubs is status = disabled (generator and dtsi).

Why
: gpiolib-shared scans every available node; the overlay's synaptics_dsx@20 under stub i2c_5 named pmi8998 gpio 2 like our touch regulator, making it shared with a proxy that never registers (research walleye-z20-tried-touch-gpio-leaf). Disabled nodes and their children are skipped; the merge by label is unaffected.

Rejected
: Editing or replacing the vendor dtbo (the phone's own, not ours to change); moving only i2c_5 out of the container (the same claim recurs for any other stub); dropping our regulator's gpio (the vendor wiring is right; the second claim is the fault); fixing the shared-gpio proxy (a core problem for a claim that should not exist).

About
: walleye-first-fastboot-boot

Research
: walleye-z21-built

Scope
: walleye dtb, build/gen-overlay-stubs.sh

Tracked by
: walleye-touch-gpio-shared-proxy


<a id="2026-11-19-walleye-pmic-wdt-v1-test-first"></a>
### 2026-11-19-walleye-pmic-wdt-v1-test-first

Date
: 2026-11-19

Brief
: Test the PMIC watchdog v1 on the Pixel 2 before the series is sent: one attended bite, at least through patch 2

Decision
: The author said "Yes, test first" (relayed by the top coordinator, docs 604). Build a Pixel 2 image with the v1 series (docs research/upstream-forks/2026-11-19/pmic-wdt-gen2-v1: patch 1 sets the reset type with S2 disabled and reads it back, patch 2 stops the watchdog on reboot; the pm8998 support and node as the series has them), with the UFS-off gate passing, and make one bite on the author's next lab visit, as an attended item (witness person). Pass: the phone restarts by itself (same slot, uptime reset, bootstatus CARDRESET). Arm only when the type reads back as the one set (warm 0x01 first, hard 0x07 only if warm restarted); a power-off means the author holds power about 15 s. The series stays unsent until the result is in; the result goes to the upstreams coordinator.

Why
: Patch 1 was written for exactly the z9 case (the phone powered off at the bite) and was never tested on this phone; sending a fix untested on the one board that showed the fault would put an unproven claim in the cover letter. The earlier decision (no bite until the reset type reads back as a restart) is met by the read-back in patch 1.

Rejected
: Sending the series first and testing later: the cover letter says patch 1 is untested on the Pixel 2. Arming the bite from the command loop on boot: a restart would land in a loop; arm only after the read-back, as the warm-first decision says.

About
: walleye-pmic-wdt-proof


<a id="2026-11-19-walleye-pmic-wdt-v1-reboot-and-next"></a>
### 2026-11-19-walleye-pmic-wdt-v1-reboot-and-next

Date
: 2026-11-19

Brief
: PMIC watchdog v1 test: also the stop-on-reboot path, and an image from the next-based tree, in the one attended session

Decision
: Add to the attended session (the upstreams lane's list of what is unproven, docs 607, relayed by the top coordinator): (1) the bite with patch 1 restarts; (2) arm, then a clean reboot, and the next boot shows S2 off and no loop; (3) build image A from the next-based v1 tree itself so what is mailed is what booted, and image B (v7.3 plus six patches) as the fallback if next does not boot walleye, both built before the visit. The reboot test goes before the bite.

Why
: Patch 2 (stop on reboot) has a hardware-found reason on another phone and no test on this one; two proofs in one visit keep the author's attention cost to one session; building both images ahead means a failed next boot costs no second visit.

Rejected
: One image only, the v7.3 backport: what boots would not be what is mailed. A second visit for the reboot path: more of the author's time.

About
: walleye-pmic-wdt-proof

Amends
: 2026-11-19-walleye-pmic-wdt-v1-test-first


<a id="2026-11-19-walleye-pmic-wdt-v1-image-choices"></a>
### 2026-11-19-walleye-pmic-wdt-v1-image-choices

Date
: 2026-11-19

Brief
: PMIC v1 images: the S2-type guard compares with 7 (what the driver sets); the SoC petter is found by identity; image A is the six mailed patches on the next tag

Decision
: (1) wdt-bite and wdt-reboot refuse unless the PMIC watchdog device exists and the S2 type reads back as 7, the type the driver always sets (RESET_TYPE_HARD); wdt-bite 1 asks for the warm type on purpose. (2) The SoC watchdog petter opens the device whose sysfs identity is qcom_wdt, never /dev/watchdog. (3) Image A is next-20261118 plus the six patches of the upstreams lane's series applied here with git am, not the lane's own tree. (4) The command line replaces z21's gpio dyndbg with the driver's dyndbg; no DEBUG_GPIO. (5) The clock_gcc symbol is pointed at the real gcc after the build, as z3 did, and the image build checks it.

Why
: (1) driver source of v7.3 topic and of the v1 tree: pm8916_wdt_set_reset_type writes RESET_TYPE_HARD and fails the probe if the read-back differs; the dts has no type property, so 'warm first' in the item cannot be asked of this driver, and a read-back of 1 would mean the firmware's type stayed. (2) With the PMIC watchdog enabled in the dts either device can be watchdog0, and opening a watchdog device starts it: the first image of this kind must not arm by opening the wrong one. (3) the lane's tree is not on this machine; the tag e8017d290 matches the base of its notes and all six patches applied clean, so the content is the mailed one. (4) the diagnostic gpio output would bury the two lines the proof needs. (5) tests/host/overlay-clock-gcc.sh fails on a dtb straight from the kernel build.

Rejected
: Arming at boot after a delay: the item and the author's 'Yes, test first' want an attended, explicit bite. Using /dev/watchdog as before: may arm the PMIC. A dts property for the type: no such binding. Waiting for the lane's tree: it would block the one attended visit on a copy that is the same patches.

About
: walleye-pmic-wdt-proof

Research
: walleye-pmic-wdt-v1-images-built

Tracked by
: walleye-pmic-wdt-v1-image


<a id="2026-11-19-walleye-pmic-wdt-v1-type-is-seven"></a>
### 2026-11-19-walleye-pmic-wdt-v1-type-is-seven

Date
: 2026-11-19

Brief
: The v1 bite try uses the type the series sets, hard 0x07; warm-first cannot be asked of this driver

Decision
: The attended PMIC try (walleye-try-pmic-wdt-v1) bites with the series as it will be mailed: the driver always sets S2 type 0x07 (hard reset) and the dts cannot choose, so the guard compares the read-back with 7 and the keeper stops, with no bite, if the banner reads anything else (0x01 means the driver did not set it). The earlier plan warm 0x01 first is dropped for this try. The way back stays: nothing is written to storage, the reboot test goes first, the bite last with the author at the phone, and a power-off or a loop ends with him holding power 15 s.

Why
: The try's value is that what is mailed is what booted; a dts choice of type would test something the series does not do. The danger of a hard type is the one already accepted by the author's Yes, test first: the phone may power off and need his hands, which costs 15 s of holding power and writes nothing.

Rejected
: Adding a dts property for the type just for the test: the test would no longer be the series. Warm 0x01 first by patching the driver locally: same reason.

About
: walleye-pmic-wdt-proof

Amends
: 2026-11-18-walleye-pmic-bite-read-then-warm


<a id="2026-11-19-walleye-upstream-dts-trim"></a>
### 2026-11-19-walleye-upstream-dts-trim

Date
: 2026-11-19

Brief
: Upstream board dts: APSS wdt dropped, adreno_smmu kept disabled with a reason, UFS off, GPL-2.0-only kept

Decision
: The upstream series drops the APSS qcom,kpss-wdt node (no msm8998.dtsi patch), keeps &adreno_smmu disabled as a board override with a comment, leaves UFS out, and keeps GPL-2.0-only.

Why
: The wdt address and bark interrupt are downstream values and no run showed a bite resetting the phone (T3 was the alive class); the smmu's power domain needs the GPU rail nothing describes; UFS is off by decision 2026-11-19-walleye-ufs-off-by-a-gate; the file derives from GPL-only wahoo board files so it cannot be dual-licensed by us.

Rejected
: A wdt patch to msm8998.dtsi now (no proof, a wrong value would reset real boards); dropping the adreno_smmu node override (left on it logs gpu_gx WARNs and holds sync_state); GPL-2.0-only OR BSD-3-Clause (not ours to give).

About
: walleye-first-fastboot-boot

Research
: walleye-upstream-dts-series

Tracked by
: walleye-upstream-dts-polish


<a id="2026-11-19-walleye-bisect-by-series"></a>
### 2026-11-19-walleye-bisect-by-series

Date
: 2026-11-19

Brief
: Walleye's bisects are series files for lpoco-bringup image bisect; build-bisect, check-bisect and build-pk456 go, the dtb-making scripts stay

Decision
: build/series/*.toml declare every bisect done so far; build-bisect.sh, check-bisect.sh and build-pk456.sh are removed. build-dtb-bisect.sh, build-taimen-walleye.sh, build-property-bisect.sh and build-fdt-bisect.sh stay for the node and property edits that make their dtbs; the series take those dtbs as recorded.

Why
: The reproduction passed: 35 of 35 images byte-equal to the recorded sha256, each counted by the command (research walleye-series-reproduce-the-bisects).

Rejected
: Removing the four dtb scripts too: their fdtput edits are what made d*, w*, wp*, x* and image bisect does not edit dtbs, so the recipe would be lost. Series paths absolute: they would break in a worktree; ../../../../walleye-build holds for the clone and for worktrees beside it.

About
: walleye-first-fastboot-boot

Research
: walleye-series-reproduce-the-bisects

Tracked by
: walleye-use-lpoco-bisect


<a id="2026-11-19-walleye-fuel-gauge-three-patches"></a>
### 2026-11-19-walleye-fuel-gauge-three-patches

Date
: 2026-11-19

Brief
: Fuel gauge try: carry the RFC's first three patches as files, enable the node in our dts, keep z21's ramdisk

Decision
: Build fg1 from v7.3 + pmic-wdt topic + RFC patches 1-3 (kept as files in kernel/fuel-gauge-rfc/ with SHA256SUMS), our dts enables &pmi8998_fg with monitored-battery and the charger, z21's ramdisk and command line unchanged but for dyndbg on the driver. Judged by tests/host/fuel-gauge-check.sh against battery-ok.sh's fastboot reading, within 100 mV.

Why
: Only the binding, driver and node are needed for walleye; z21's init already has the command loop that reads power_supply. One change per try.

Rejected
: Taking all eight patches: five are other boards' dts. Porting the vendor battery profile into a table of ours: the driver does not load one. Changing the init for the try: a second change in one image.

About
: walleye-first-fastboot-boot

Research
: walleye-fuel-gauge-built

Tracked by
: walleye-try-fuel-gauge


<a id="2026-11-19-walleye-ufs-version-read-in-our-driver"></a>
### 2026-11-19-walleye-ufs-version-read-in-our-driver

Date
: 2026-11-19

Brief
: No kernel module and no reset_controller to read UFS_HW_VERSION: the matched UFS image reads it (0xE4) in its own probe and picks the PHY table by it

Decision
: UFS_HW_VERSION (register 0xE4) and the PHY registers are not read on live Android. The matched image (item walleye-ufs-match-android-z) reads 0xE4 in its own ufs-qcom init, where the vendor driver reads it (clocks on, PHY not yet initialised), prints it, and selects the PHY rate-A table by it (3.0.0 or 3.1.0, as the vendor does; any other value: no PHY init and a stop, as the vendor's -ENODEV).

Why
: The vendor driver accepts only 3.0.0 and 3.1.0 and live Android's UFS works, so the version is one of two for certain; debugfs reaches only 0x00-0x9c, and the one debugfs path that dumps the vendor block (reset_controller) resets the host: not read-only. A module is a day of build against the unread Lineage 4.4.302 tree for one word, with a bus-hang risk on a clock-gated host. The author's wait holds the UFS probe anyway.

Rejected
: Read-only kernel module on live Android (cost and a bus-hang restart for one word; kept as a fallback only if a read before the try is asked for); debugfs reset_controller (writes, resets the disk's host); vendor kernel as instrument (same /dev/mem gap, host unclocked); guessing the table from mainline's equal-to-3.1.0 lines (not a reading)

About
: walleye-first-fastboot-boot

Research
: walleye-ufs-regs-reader-verdict

Tracked by
: walleye-ufs-match-android-z


<a id="2026-11-19-walleye-ufs-image-builds-before-the-go"></a>
### 2026-11-19-walleye-ufs-image-builds-before-the-go

Date
: 2026-11-19

Brief
: The matched UFS image may be built and reviewed before the author's go; it is never booted without it (gate refuses it)

Decision
: walleye-ufs-match-android-z is built now: a UFS-on image that is built, reviewed by the programmer and left in the build tree under a name that says ufs-on, never booted, never put in a keeper's queue. The try keeps waiting for the author's explicit go (decision 2026-11-18-walleye-ufs-wait); the gate tests/host/ufs-off-image.sh refuses any UFS-on image before a boot, and nothing here weakens it.

Why
: z13 was built and left unrun on the same wait, the author's 'Yes, wait' is about the UFS probe from our kernel on the phone, not about building; the build touches no phone. Wifi, audio, radios and the display chain all wait on UFS, so a reviewed image makes the author's later go a plain yes or no on a finished thing, and the one lane that can move unattended is this build. Research walleye-ufs-regs-reader-verdict removed the last block (the register read moves into the image's own probe).

Rejected
: Wait to build until the go (idles the only unattended piece and makes the go a decision about an image not yet seen); building a UFS-off variant (proves nothing about the UFS path); weakening or skipping the gate to try on a fallback (never: no EDL way back, decision 2026-11-18-walleye-edl-no-way-back-wait-holds)

About
: walleye-first-fastboot-boot

Research
: walleye-ufs-regs-reader-verdict

Amends
: 2026-11-18-walleye-ufs-wait

Tracked by
: walleye-ufs-match-android-z


<a id="2026-11-19-walleye-ufs-hold-second-path"></a>
### 2026-11-19-walleye-ufs-hold-second-path

Date
: 2026-11-19

Brief
: The UFS hold has a second way out: Android's UFS bring-up of this card understood 'atmost sure' (author's words); the final go stays his

Decision
: The hold of decision 2026-11-18-walleye-ufs-wait ends in two ways, not one: (a) an EDL way back for walleye is known, or (b) we understand how Android brings up this exact card's UFS well enough to be 'atmost sure' - the matched image (walleye-ufs-match-android-z) is the work heading there. In either case the author says the go himself, in his own words; no session lifts the hold by its own judgement. When the matched image is built and reviewed, a short note goes to him (item walleye-ufs-go-note-for-author): how close the image is to Android's path step by step, what is still unknown (UFS_HW_VERSION, read only in our own init), and the remaining risk in plain words. Until his go: no UFS-on image is booted, the gate stays.

Why
: The author's words of 2026-11-19, relayed by the Top Coordinator: "or we can figure out how its done in android exactly and be atmost sure we understan the intricacies". The first decision named only the EDL way back or his explicit go; he added the second path today. The original 'Yes, wait' (2026-11-18) is unchanged as to the probe from our kernel on the phone.

Rejected
: Treating the second path as the go itself (he said 'figure out' and 'be at most sure', and the final go is his); lifting the gate when the builder or the programmer review says it is close (the gate is the author's, not a session's); dropping the EDL path (still valid, still unknown)

About
: walleye-first-fastboot-boot

Research
: walleye-ufs-regs-reader-verdict

Amends
: 2026-11-18-walleye-ufs-wait

Tracked by
: walleye-ufs-go-note-for-author


<a id="2026-11-19-walleye-ufs-match-reset-by-ngpios"></a>
### 2026-11-19-walleye-ufs-match-reset-by-ngpios

Date
: 2026-11-19

Brief
: The card's RST_n pulse: raise the msm8998 tlmm ngpios to 154 and give ufshc reset-gpios <tlmm 153>; reserve the three sdc2 pads

Decision
: The matched UFS image pulses the card through mainline's reset-gpios path: pinctrl-msm8998 ngpios 154 (UFS_RESET is pin 153), gpio-ranges 0 0 154 and gpio-reserved-ranges 150 3 in the overlay, reset-gpios <&tlmm 153 GPIO_ACTIVE_LOW> on ufshc. ufshcd_init pulses it (10-15 us each way) before it enables the host.

Why
: Mainline's own path, the sdm845 precedent (same UFS_RESET macro, oe_bit -1, same reset-gpios); no new code in the host driver. Pins 150-152 become gpio lines and are reserved, so nothing can drive their pads.

Rejected
: pinctrl states dev-reset-assert/deassert as the vendor does (needs a new driver path: mainline's host driver takes a gpio, not states); a ufs-qcom fix that writes the pad register directly (hidden hardware access); no pulse (leaves abl's card state, which Android never does)

About
: walleye-first-fastboot-boot

Research
: walleye-ufs-match-built

Tracked by
: walleye-ufs-match-android-z


<a id="2026-11-19-walleye-ufs-match-no-ice-no-linkstartup"></a>
### 2026-11-19-walleye-ufs-match-no-ice-no-linkstartup

Date
: 2026-11-19

Brief
: The matched UFS image leaves out ICE, bus votes, PM-QoS, hw-gated clocks and Android's link-startup pre-change: it matches the card-facing parts

Decision
: The matched image carries what touches the card and the PHY: quirks, purge guard, PHY table by version, RST_n pulse, the l26 rail always on. It does not carry ICE, bus votes, PM-QoS, hardware-gated clocks, the pad drive/pull of ufs_reset, nor Android's link-startup pre-change (RX line config, PA_VS_CONFIG_REG1 mask, hw clock gating before link startup), and mainline's clock scaling and other host caps stay.

Why
: Mainline has no MSM8998 ICE node or binding and ICE cannot touch the link or the card's identity; bus votes and PM-QoS are performance; the link-startup pre-change would be new host-driver code for a probe that is not yet allowed. The image says it matches the card-facing parts, not all of Android's path.

Rejected
: writing the link-startup pre-change now (new code before the author's go, unreviewed hardware access); calling the image a full match (it is not)

About
: walleye-first-fastboot-boot

Research
: walleye-ufs-match-built

Tracked by
: walleye-ufs-match-android-z


<a id="2026-11-19-walleye-ufs-match-refuse-at-init"></a>
### 2026-11-19-walleye-ufs-match-refuse-at-init

Date
: 2026-11-19

Brief
: A UFS host version the PHY refuses stops the probe at init, before the card reset and the host enable

Decision
: ufs_qcom_init hands the version it read to the PHY (phy_configure); the MSM8998 PHY accepts 3.0.0 and 3.1.0 only and answers -ENODEV, so the probe fails there. The same call stays in the power-up sequence.

Why
: The programmer review showed the host enable ignores a failed power-up pre-change, so a refusal there was not a stop.

Rejected
: refusing only in the power-up sequence (the host is enabled anyway); a version check in the PHY's power_on (same problem)

About
: walleye-first-fastboot-boot

Research
: walleye-ufs-match-built

Tracked by
: walleye-ufs-match-android-z


<a id="2026-11-19-walleye-display-bisect-parts-from-the-image"></a>
### 2026-11-19-walleye-display-bisect-parts-from-the-image

Date
: 2026-11-19

Brief
: Display bisect d1 and d2 are cut from the dtb inside boot-display.img; the panel's remote-endpoint goes with the panel node

Decision
: d0, d1, d2 are lpoco-bringup series images on z21's boot.img (build/series/display-bisect.toml). Image.gz and the dtb are cut from boot-display.img (ed155326, clock_gcc on the real gcc); d1 = mdss and display controller okay, DSI and PHY disabled, panel node and the DSI output's remote-endpoint removed; d2 = d1 with DSI and PHY okay. images-display/msm8998-google-walleye-display.dtb (84c72763) is not stale for the build: build-display-image.sh reads it as the raw input and fdtputs clock_gcc; no bisect image reads it.

Why
: Cutting from the image makes the parts the very bytes the tried d3 boots, so a difference is the stage and nothing else; checked by decompiled diff, and check-display-bisect.sh reads the stage dtbs and the display kernel itself.

Rejected
: Rebuilding the dtbs from the dts: a second route to the same bytes with a chance to differ; leaving the dangling remote-endpoint: it names a phandle of a node that is gone; deleting the raw dtb in images-display: build-display-image.sh needs it

About
: walleye-display-s6e3fa5

Tracked by
: walleye-display-bisect-images


<a id="2026-11-19-walleye-display-console-before-eyes"></a>
### 2026-11-19-walleye-display-console-before-eyes

Date
: 2026-11-19

Brief
: The display bisect runs unattended and is read from the console and logs; the author is asked to look only once an image boots with a working console and the DRM state read

Decision
: Images d0, d1, d2 are tried one by one from slot b with no person at the phone. Per image the keeper records, from machine witnesses only: whether the USB gadget (1d6b:0104) enumerated and when (host kernel log), whether the mainline shell (telnet 172.16.43.1, no password, tests/host/mainline-shell-read.sh) answered, its dmesg with the DPU, DSI, PHY and panel probe lines and the DRM connector status, and when Android came back (seconds after leaving fastboot) with /sys/fs/pstore and the boot reason read from Android afterwards. The crashing stage is named from these. Only when an image that carries the panel boots, has the working shell, and its dmesg, probe lines and connector are already read, the keeper asks the coordinator to ask the author to look, for the stripes alone.

Why
: The author, 2026-11-19, relayed by the Top Coordinator, verbatim: "can they first make sure it boots and they have console then ask me to look ?". After try 1 his eyes gave one fact (logo, then black, then Lineage in under a minute) and the cause could not be read from it; the shell is the witness that works (z21 and upstream-dts: gadget 18 s after fastboot). The mainline shell needs no root and no ssh password (telnet on usb0), so there is no access to add: try 1 had no console because the kernel never got to the gadget.

Rejected
: Asking him to watch the panel for each of d0, d1, d2 (his time, and his eyes cannot name a probe stage); reading the cause from the logo-then-black alone; adding a root or password route to the image (not needed, and against the lane's rules); another try of the full display image before the stage is known

About
: walleye-display-s6e3fa5

Research
: walleye-display-try1-author-saw

Tracked by
: walleye-try-display-bisect


<a id="2026-11-19-walleye-display-late-probe"></a>
### 2026-11-19-walleye-display-late-probe

Date
: 2026-11-19

Brief
: Find why d1 dies by loading the display driver late from the shell with the log streamed, not by more node-split images

Decision
: Build the display path as modules, keep d1's dtb, add netconsole, and load the modules by hand with the kernel log already going to the host over usb0 (netconsole and a TCP dmesg stream). One try reads the last logged step. Node-split images (mdss alone, display-controller alone) stay as the fallback if the late probe cannot carry a log.

Why
: Research walleye-display-bisect-d1-loses-the-shell: d0 boots, d1 does not, and the kernel dies before userspace so no log survives; every channel that outlives a hang is closed (pstore needs root and every mainline try left it empty, no UART owned, the vendor kernel as instrument cannot show our probe). A node split says WHERE (one more image per node), not WHY; the late probe says why in one try, and the same image carries later stages (dsi, panel) behind the same hand-loaded steps.

Rejected
: More node-split images first (two or three tries to learn a node, no mechanism); ramoops/pstore (needs the author's unlock and root; empty after every mainline try); a UART (not owned: walleye-get-uart-setup waits for his purchase); asking the author to watch the panel again (his words: console first)

About
: walleye-display-s6e3fa5

Research
: walleye-display-bisect-d1-loses-the-shell

Tracked by
: walleye-display-late-probe-image


<a id="2026-11-19-walleye-ufs-android-derived-solution"></a>
### 2026-11-19-walleye-ufs-android-derived-solution

Date
: 2026-11-19

Brief
: UFS is the lane's own work: get all Android can give, extract a working solution, then bring the author the go note; nothing waits on him holding it back

Decision
: The UFS try waits on the Android-derived solution, which is the lane's work: the gap items walleye-ufs-gap-* (version, link-startup pre-change, ICE, the bootloader hand-over, lane 1, Sony's mechanism, bus votes and pad drive) and then walleye-ufs-solution-extracted, which refreshes the go note. When that exists the note goes to the author, and his word opens walleye-try-ufs-match. Until then no UFS-on image is booted (the gate stays). Items, waits and reports say 'waits on the Android-derived solution (the lane's work)', not 'the author holds it'.

Why
: The author, 2026-11-19, relayed by the Top Coordinator, verbatim: "im not holding it back, im waiting until we have all we can from android and a working solution that is extracted from that as we were discussing before". The earlier wording (waits on his go, parked) made the work look held by him; it is waiting on us. The parts behind UFS (audio, haptics, radios, Wi-Fi) keep moving on research while it does.

Rejected
: Leaving UFS parked until he asks (the lane would idle on what is its own work); starting the try now on the matched image because he is not holding it back (the solution and the go note are not there yet, and the gate is the lane's safety)

About
: walleye-ufs-match-android-z

Amends
: 2026-11-19-walleye-ufs-hold-second-path

Tracked by
: walleye-ufs-solution-extracted


<a id="2026-11-19-walleye-ufs-linkstartup-do-not-carry"></a>
### 2026-11-19-walleye-ufs-linkstartup-do-not-carry

Date
: 2026-11-19

Brief
: Do not carry Android's RX linecfg and PA_VS_CONFIG_REG1 mask into the matched image; mainline's link startup stands; fallback is one reviewed PHY write if the try's link fails

Decision
: The matched image keeps mainline's link-startup path. The try's reader also prints PHY+0x130 (RX LineCfg disable bit) to answer the one unknown.

Why
: Mainline Qualcomm hosts incl. the sdm845 PHY table MSM8998 uses boot UFS without these steps; the two are not needed for link-up; decision no-ice-no-linkstartup bars new unreviewed hardware code.

Rejected
: Carry both steps now: new hardware writes on a phone with a known bricking record, no evidence they are needed. Carry RX linecfg alone: same, with an unknown default that one read settles first.

About
: walleye-ufs-match-android-z

Research
: walleye-ufs-gap-link-startup-read

Tracked by
: walleye-ufs-gap-link-startup


<a id="2026-11-19-walleye-late-probe-init-hold"></a>
### 2026-11-19-walleye-late-probe-init-hold

Date
: 2026-11-19

Brief
: The late-probe ramdisk is z14's init with one change: its 180 s self-reboot is held while /tmp/hold exists

Decision
: init-late = init-z14 whose petter loop reads 'while [ $n -lt 90 ] || [ -e /tmp/hold ]'; the host script touches /tmp/hold the moment the shell answers. The kernel tree for the late-probe build is the fuel-gauge worktree (wt-k-fg), the fuel-gauge driver left off.

Why
: The display modules, loaded one at a time with a pause between, outlast z14's fixed 90 beats; without the hold the init reboots the phone mid-probe and the log would end at the timer, not at the fault. The shared dts names the label pmi8998_fg, defined only by the fuel-gauge dtsi patch, so the older display worktree no longer compiles it.

Rejected
: A new init beside z14's with the loader inside it (the host script drives each step, so the init stays dumb and the steps stay in a host file written before each load); lengthening the 90 beats (still a timer the probe can outrun); patching the pmi8998_fg label out of the dts (a second dts for one try)

About
: walleye-display-s6e3fa5

Research
: walleye-display-bisect-d1-loses-the-shell

Tracked by
: walleye-display-late-probe-image


<a id="2026-11-19-walleye-display-dtb-bisect"></a>
### 2026-11-19-walleye-display-dtb-bisect

Date
: 2026-11-19

Brief
: The display death is in the dtb, not the kernel (d0 boots with the DRM drivers built in); split the dtb's additions with the late-probe kernel

Decision
: Four images on the late-probe kernel: f0 z21's dtb (control), f1 the regulator additions only, f2 the pinctrl states only, f3 the display nodes (mdss, display-controller, dsi, phy) okay only; tried once each, f0 first, all four even after a failure. The late-probe kernel-with-nodes-disabled the keeper suggested is f0; a ramoops read stays closed (needs the author's unlock and root; empty after every mainline try).

Why
: Facts: d0 = display kernel with DRM built in + z21's dtb boots a shell (335 dmesg lines, PR 408); d1 = same kernel + the display dtb with mdss and the display controller okay loses the gadget; the late-probe image (DRM as modules that never load, netconsole, init-late) + d1's dtb also loses it (PR 418). A built-in DRM kernel survives with z21's dtb, so the kernel is not the cause; the dtb's additions are. The author, 2026-11-19: console first, then ask him to look (decision 2026-11-19-walleye-display-console-before-eyes); the black screen he saw (research walleye-display-try1-author-saw) is consistent with a panel rail being cut, which f1 tests, but it is a guess until f1 is tried.

Rejected
: Another kernel variant first (d0 already shows the kernel is fine); the ramoops read (root and unlock needed, pstore empty every time); asking the author to watch the panel (his words); stopping at the first failing image (the three groups are independent, one run answers all)

About
: walleye-display-s6e3fa5

Research
: walleye-display-late-probe-try1-no-gadget

Tracked by
: walleye-try-display-dtb-bisect


<a id="2026-11-19-walleye-attended-tries-one-command"></a>
### 2026-11-19-walleye-attended-tries-one-command

Date
: 2026-11-19

Brief
: The author is asked to attend only when the try is one command away: one Rust program per try, dry-run and every unattended part already run for real

Decision
: Every attended try of this lane (display stripes, touch z21, PMIC v1 reboot-then-bite, any later UFS try) becomes ONE program with ONE command, its logic in Rust (a rust-script, a small crate of this lab, or an lpoco subcommand where lab-tools already has the piece) - not shell. The program covers the whole sequence: the gate (tests/host/ufs-off-image.sh) and battery, the boot, the console and log reads, the pattern or the touch reader, the prompts to the author (what to expect, what to check, the moment to act), the record of the result and the way back to Android. Its invocation surface is declared once with argenv (practice 43). It has a dry-run that prints and checks the whole sequence without booting, and a mode that runs every part that needs no person for real. Order per try: the program is built, dry-run passes, a keeper runs the unattended parts for real and records it, and only then the coordinator asks the author to attend: he says go and the one command runs (a keeper runs it, or he does). Until then the try item stays blocked and no person is asked. The programs build on lpoco-lab (fastboot, keeper, kernel) and tests/host readers by calling them, not copying; the older shell readers stay as they are (author, earlier: 'shell scripts stay as they are'). The entry file of each program reads like a checklist: one plainly named call per step (boot_image, read_dmesg, draw_pattern, ask_author("..."), back_to_android, ...), each stopping the run on failure, the whole procedure on one screen; plumbing, parsing and retries are kept in helper modules or lpoco's shared runner. The programs are written against the shared runner lpoco-attended (lab-tools, attended/): procedure, step, check, ask_author, phone(), with dry-run and the log from the library; the rust-script entry file takes it as a cargo git dependency at tag lpoco-attended-vX.Y.Z; our readers, parsing and retries are helper modules of this lab. CORRECTION (orchestration, 2026-11-19, lab-tools tag lpoco-v0.28.3, #243): the runner is released and lives in lpoco-bringup, NOT in a crate of its own: dependency lpoco-bringup = { git = "https://github.com/linux-phone-oco/lab-tools", tag = "lpoco-v0.28.3" }; use lpoco_bringup::attended::*; entry = procedure("name").run(|p| { p.step("..", phone("..").retry(3,1))?; p.ask_author("what to do", "what to check")?; p.check("..", phone("..").expect(".."))?; Ok(()) }); phone(..) runs as the phone user, phone_root(..) as root, sh(..) on the host; --dry-run, --log FILE, --help come from the library; copy bringup/examples/attended.rs. Where this paragraph and the older 'lpoco-attended' wording differ, this one holds. Device-agnostic steps keyed to bring-up step ids (boot_once, read_dmesg, check_probe, wait_for_usb, back_to_known_good) are coming in lab-tools: write ours inline for now and name the ones we would want in the library (note in the shared notes folder for orchestration). FINAL CORRECTION (orchestration, 2026-11-19, lab-tools #247, tag lpoco-attended-v0.29.0): the attended runner is its own crate again and the lpoco_bringup::attended module is removed; this paragraph replaces the earlier two (lpoco-attended vX.Y.Z, then lpoco-v0.28.3). Dependency: lpoco-attended = { git = "https://github.com/linux-phone-oco/lab-tools", tag = "lpoco-attended-v0.29.0" }; use lpoco_attended::prelude::*; let _run = procedure("name", "google-walleye"); (keep it bound) then step("what", || ..), check("what", || ..) (returns (), bool or Result; false or Err stops and names the step), ask_author("what to do / what to check"), phone().sh(..) / phone().root(..), retry(tries, secs, || ..); --dry-run runs no closure; --log FILE; copy attended/examples/attended.rs. Library steps (boot_once, read_dmesg, check_probe, wait_for_usb, back_to_known_good) come next in lab-tools: write ours inline for now and tell orchestration which are needed (note walleye-to-orchestration-attended-steps-wanted.md).

Why
: The author, 2026-11-19, relayed by the Top Coordinator, verbatim: "please, ask me to attent only when everything is preped 1 launch sequence away with test sequences being prepered as rust-script or something and they test them before asking me to attend". Today's attended tries cost him the visit and still failed for lane-side reasons (the touch window missed because the 'ready' arrived late; the display try with no console), which a sequence run for real beforehand would have shown. Practices 11 (a witnessed test: say what to expect, wait for the go), 21 (no shell past one-off glue; logic in Rust) and 43 (argenv) say the same. Second word, same day, verbatim: "make sure the rust program reads cleanly and simply on the top entry file level, like any other simple scripted procedure would read". Orchestration, 2026-11-19: the runner is written once for every lane (lab-tools builder, rank 1; first slice with those names, dry-run and an example).

Rejected
: Asking him again with the shell sequences as they are (the same misses); one big generic framework first with the tries after (the first plan is the display's, the framework grows out of two plans, not before); a program that skips the person's prompts when unattended (the prompts are dry-run, and the unattended run reads every part that needs no person); Python (practice 21).; an entry file that holds the plumbing, the parsing or the retry loops itself (it would no longer read like the procedure it is); a runner of this lab's own beside the shared one (two copies of the same plumbing)

About
: walleye-first-fastboot-boot

Scope
: walleye lane attended tries; surya's lane to be told by the Top Coordinator

Tracked by
: walleye-attend-program-display


<a id="2026-11-19-walleye-ufs-no-sync-length-quirk"></a>
### 2026-11-19-walleye-ufs-no-sync-length-quirk

Date
: 2026-11-19

Brief
: The matched image does not carry Sony's Hynix EXTEND_SYNC_LENGTH (0x48) or AVAILTXDATALANES: Android writes neither on this card

Decision
: Keep the matched image's quirk set at HOST_PA_SAVECONFIGTIME and the NO_PURGE guard. Do not add EXTEND_SYNC_LENGTH or AVAILTXDATALANES; the existing check (tests/host/ufs-match-android.sh) keeps them out. If the try's link fails at HS-G3, read link state and fall back as decision 2026-11-19-walleye-ufs-linkstartup-do-not-carry says; do not reach for the Sony quirk first.

Why
: Google's wahoo vendor driver never writes PA_TxHsG1-3SyncLength or AvailTxDataLanes and runs this card at HS-G3, 2 lanes; Sony's values are workarounds for other Hynix cards, and the erase mechanism is unpublished, so a Sony-only write is an untested difference and a risk without evidence it helps.

Rejected
: Carry Sony's 0x48 as a precaution: it differs from the only proven Android link and its link to the erase is a contributor's belief, not a trace. Carry only AVAILTXDATALANES: Android uses both TX lanes, forcing one moves away from it.

About
: walleye-ufs-match-android-z

Research
: walleye-ufs-hynix-sync-length-verdict

Tracked by
: walleye-ufs-match-prints


<a id="2026-11-19-walleye-audio-haptics-way"></a>
### 2026-11-19-walleye-audio-haptics-way

Date
: 2026-11-19

Brief
: Walleye haptics and speaker: write DRV2624 and a bypass-mode TAS2557 as small clean-room mainline drivers; speaker over ADSP/q6/MI2S first, WCD934x later

Decision
: Read first, no phone: the exact vendor audio routing and the minimal TAS2557 bring-up sequence. Then DRV2624 (input force-feedback, regmap, structured like drv2667) and TAS2557 (ASoC codec, DSP bypass, no firmware) as new clean-room drivers from datasheets and the GPL register use, each sent upstream. Speaker sound goes through ADSP remoteproc + q6 APR + quaternary MI2S + a machine driver on the sdm845 pattern; the WCD934x/SLIMbus codec (microphones) waits until the speaker is heard.

Why
: Mainline has neither chip's driver and no sibling has one, so something new is unavoidable; the smallest honest piece first gives certain progress. The speaker does not touch the WCD934x (amps sit on MI2S), so the codec, the longest and least known part, is not on the path to a first sound. Bypass mode needs no Android firmware, which keeps it upstreamable (mainline-first) and clean-room. Sources: research walleye-audio-haptics-ways.

Rejected
: Port the vendor tas2557 driver whole with its DSP firmware loader: large, needs Android firmware files, cannot go upstream. DRV2624 through drv260x/drv2667 by adding a compatible: register maps differ, a patch would pretend otherwise. PMI8998's built-in haptics: disabled on walleye, the actuator is on the DRV2624. WCD934x/SLIMbus first: longest unknown, and not needed for the speaker. Tfa989x for the amp: the chip on walleye is TAS2557 (tfa98xx is in the vendor tree but disabled).

About
: walleye-audio-haptics

Research
: walleye-audio-haptics-ways


<a id="2026-11-19-walleye-audio-from-porthole"></a>
### 2026-11-19-walleye-audio-from-porthole

Date
: 2026-11-19

Brief
: Walleye audio and haptics: take porthole's drivers and dts piece by piece onto our kernel, one try per piece, instead of writing new clean-room drivers

Decision
: Replace the plan to write DRV2624 and a bypass TAS2557 from scratch. Take porthole's patches for the Pixel 2 XL one group at a time onto our kernel, in this order: DRV2624 (0018, with its dts node) as the smallest proof; then ADSP, q6 and the sound card (0084, 0085, 0159); then TAS2557 (0024, 0162, 0171-0174) with its firmware file; WCD934x microphones and voice last. Each group is a second boot entry tried by the keeper and proved by a heard tone or a read register. Whether to ship the vendor TAS2557 blob is the author's question, put in the backlog.

Why
: Porthole has them working on the same SoC family and the lab already boots its kernel; practice 13 says build on what exists. The TAS2557 needs its firmware, which settles the unknown that the bypass plan rested on. The earlier decision rested on a research row that missed porthole.

Rejected
: Writing both drivers clean-room (the superseded decision): duplicates working code, and bypass mode is not a known way. Adopting all 263 patches whole (decision of 2026-11-18): still rejected, taimen-focused and one untested walleye board; only audio groups are taken. Waiting for mainline: neither driver is upstream.

About
: walleye-audio-haptics

Research
: walleye-audio-haptics-porthole-has-it

Supersedes
: 2026-11-19-walleye-audio-haptics-way


<a id="2026-11-19-walleye-display-iommu-reading"></a>
### 2026-11-19-walleye-display-iommu-reading

Date
: 2026-11-19

Brief
: The display nodes kill the boot through the SMMU: test f3 with iommu.passthrough=1 and without the mdss iommus property

Decision
: Test the reading that enabling the mdss node (which has iommus = <&mmss_smmu 0>) makes the SMMU put the display stream in a translating domain while the bootloader's scan-out is live, so the CPU is stuck in a context-fault storm until the SoC watchdog restarts the phone. Images g1 (f3 + iommu.passthrough=1), g2 (f3 without the mdss iommus property) and g3 (mdss alone) are tried once each, g1 first, unattended. If g1 or g2 keeps the shell, the late-probe try runs on it. RESULT (PR 440): g1 and g2 boot a shell, g3 does not: the mdss iommus property is what kills the boot (confirmed by images, the fault log not yet read). The late-probe images L1 and L2 carry it forward.

Why
: Facts: f0, f1, f2 boot (dtb groups regulators, pinctrl are innocent); f3 (mdss, display-controller, DSI host and PHY okay) does not, with every display driver a module that never loads, so the death needs no driver: it is a device existing in the tree. The mdss node has an iommus property; the SMMU at cd00000 probes in d0 with 'preserved 0 boot mappings'; the bootloader's splash is on screen at fastboot boot; the author saw logo then black; Android came back 54-57 s after fastboot, the SoC watchdog's time, not a panic's. This is a reading, not a measurement: g1 and g2 are the test.

Rejected
: Only splitting the nodes (it says which node, not why; g3 keeps it); the ramoops read (root and unlock, empty every time); more kernel variants (d0 shows the kernel is fine); asking the author to look (his words: console first)

About
: walleye-display-s6e3fa5

Research
: walleye-display-dtb-bisect-tried

Tracked by
: walleye-try-display-f3-split


<a id="2026-11-19-walleye-tas2557-firmware-stays-on-the-phone"></a>
### 2026-11-19-walleye-tas2557-firmware-stays-on-the-phone

Date
: 2026-11-19

Brief
: The TAS2557 firmware is the phone's own: read from its vendor partition into the lab's material, hashed, never put in a repository and never shipped by us

Decision
: The lab reads tas2557s_PG21_uCDSP.bin from the phone's own vendor partition (a keeper, read-only, unattended), keeps it in ~/lab-material/walleye (not git), records its sha256 against porthole's copy, and loads it on the phone at boot from the phone's own partition, as the lane already does for the Wi-Fi firmware (device.toml [layer] firmware: extract-from-partitions). Nothing of the blob goes into a repository, an image kept in git or a package we publish; so the question whether to ship the vendor blob does not arise now. The porthole patches for DRV2624, ADSP/q6, the sound card and TAS2557 are taken as GPL-2.0 kernel code with their authors' headers and sign-offs kept (the clean-room line of this lane allows GPL sources, observed behaviour and specs; it forbids proprietary code and blobs in git).

Why
: The lane's firmware policy (device.toml [layer], the Wi-Fi item: the firmware is the phone's own, read from its partition at boot, never in a repository). Research walleye-audio-haptics-porthole-has-it: the amp stays mute without the file, porthole fetches it from a mirror, the phone's vendor partition holds it too. The porthole drivers are ported from the downstream driver, which is GPL-2.0 kernel code. So no author decision is needed for what we do; a later decision to ship the blob would be his.

Rejected
: Putting the blob in a repository or a published package (proprietary, and the licence is not ours); taking the copy from a mirror (the phone's own partition is the source and avoids the mirror's provenance); asking the author now (nothing we do ships it); writing a bypass TAS2557 driver (the amp is mute without its firmware, research walleye-audio-haptics-porthole-has-it)

About
: walleye-first-fastboot-boot

Research
: walleye-audio-haptics-porthole-has-it

Tracked by
: walleye-tas2557-firmware-source


<a id="2026-11-19-walleye-audio-port-shape"></a>
### 2026-11-19-walleye-audio-port-shape

Date
: 2026-11-19

Brief
: The porthole audio port is atomized: one series per chip, binding, driver and dts apart, authorship kept, a per-chip record for any phone, proof steps keyed to device.toml

Decision
: DRV2624, TAS2557 and the q6/ADSP groups are each one series of separate patches (binding, driver, walleye dts), each upstreamable alone, porthole's authorship kept and our changes as separate commits on top. Per chip a record is kept of what any phone would need: part number, the driver's standing (mainline, porthole, ours), firmware (the phone's own, never in git), quirks, the proof test and the bring-up steps it covers. The proof steps are small library steps (lab-tools, docs #638) with walleye's values in device.toml; walleye-only scripts are written only where no library step fits and are named as wanted.

Why
: The author, via the Top Coordinator, 2026-11-19: parts atomized and easy to follow so they can go upstream and be useful for any phone; orchestration is researching where chip-level knowledge lives, so the port is shaped to fit whatever comes out of that.

Rejected
: Taking porthole's patches as one lump onto our kernel (not upstreamable, hides authorship); walleye-only proof scripts (not reusable by other phones)

About
: walleye-first-fastboot-boot

Research
: walleye-audio-haptics-porthole-has-it

Tracked by
: walleye-drv2624-driver


<a id="2026-11-19-walleye-touch-try-window-by-the-init"></a>
### 2026-11-19-walleye-touch-try-window-by-the-init

Date
: 2026-11-19

Brief
: The touch try opens its reader first, shows EVENTS-READY, then asks the author; its window is what the phone's own restart leaves

Decision
: One Rust program per try: tests/attended/touch-try.rs (13 named steps on the shared lpoco-attended runner) over the crate tools/walleye-tries (settings declared once with argenv as WALLEYE_TRY_* variables, telnet shell, reader thread, steps, stand-in phone tests). Order: battery, image hash, UFS-off gate, boot, shell, touch device listed (dmesg saved again after the probe), window checked, reader started, EVENTS-READY shown, then the author is asked; Android is awaited BEFORE the events are counted. The window is WALLEYE_TRY_WINDOW (120 s) cut to what z21's 180 s restart leaves after the device is listed (about 65 s at 107 s); under 40 s the author is not asked. No hold step: z21's init has none.

Why
: The author's words: ask him only when one command is away; the entry file reads like a checklist. The third z21 try missed its window because the reader closed before 'ready' reached him. z21's init does not hold (research walleye-z21-init-has-no-hold). The programmer's review found the first hold and deadman code was a shell syntax error and unneeded on z21, so it was removed.

Rejected
: A hold and a phone-side deadman: dead code on z21 and wrong as first written (item walleye-z21-hold-init if 90 s is wanted). Porting touch-read.sh with a fixed 90 s window: the phone restarts before it ends. Sending 'ready' to the coordinator as a message: the program prints the prompt where the author reads it. A cleanup in the runner: it ends the process on a failing step. An unattended switch: stdin from /dev/null does it.

About
: walleye-first-fastboot-boot

Research
: walleye-z21-init-has-no-hold

Scope
: walleye lane builders and keeper

Tracked by
: walleye-attend-program-touch


<a id="2026-11-19-walleye-display-l4-pinctrl-labels-not-trace"></a>
### 2026-11-19-walleye-display-l4-pinctrl-labels-not-trace

Date
: 2026-11-19

Brief
: L4 is L3 with the four overlay pinctrl labels naming real tlmm groups, not a function-trace image

Decision
: Build L4 as L3 plus, in the display dts, the labels mdss_dsi_active, mdss_dsi_suspend, mdss_te_active, mdss_te_suspend on the real tlmm groups (mdss-dsi-active-state, mdss-dsi-suspend-state, mdss-te-state) and no stub for them. Drop the function_graph trace image. Gate: tests/host/dtb-display-pinctrl-labels.sh passes on the L4 dtb, then the one unattended try.

Why
: The defer is in pinctrl_bind_pins, before dsi_dev_probe (research walleye-display-dsi-defer-pinctrl-stubs): the vendor overlay hangs pinctrl-0/1 on our dsi node, pointing at stubs with no pin controller. Proven on the host by fdtoverlay and a failing test; no phone needed to name it. The trace image would have named the same site at the cost of a kernel with ftrace and a try.

Rejected
: The planned L4 with FTRACE and function_graph retval: names a call we now know without it, needs a kernel rebuild, a try, and tracefs the late-probe kernel does not have. Deleting the overlay's pinctrl properties in the dtb with fdtput: the bootloader merges the overlay after our dtb, so the properties come back. Removing the stub container: the overlay merge needs every label to exist. Applying the vendor groups to the dsi (naming a default state): two owners for gpio94, and the panel's own pinctrl already owns the pins.

About
: walleye-display-s6e3fa5

Research
: walleye-display-dsi-defer-pinctrl-stubs

Scope
: walleye lane: builder (L4 image), keeper (the try); build/gen-overlay-stubs.sh


<a id="2026-11-19-walleye-radios-way"></a>
### 2026-11-19-walleye-radios-way

Date
: 2026-11-19

Brief
: Walleye radios: modem and SLPI sensors first (remoteproc proofs), NFC next, camera last; fingerprint waits on identifying the chip; deep sleep on Android's baseline

Decision
: Order by certain progress per cost: 1 modem remoteproc proof, 2 SLPI boot + qrtr sensors, 3 NFC node, 4 deep sleep (Android baseline, then cpuidle), 5 fingerprint identification, 6 camera port. Each first step is a host-side read or a read-only proof by the keeper; all wait behind walleye-ufs-readonly where they need partitions. Failing tests in tests/health/base: nfc-present, camera-sensor-present, slpi-sensor-service, suspend-residency. Backlog: walleye-modem-mss-proof, walleye-slpi-boot-qrtr, walleye-nfc-nxp-nci-node, walleye-deep-sleep-baseline, walleye-fingerprint-identify, walleye-camera-camss-diff.

Why
: Rests on research rows walleye-modem-way, -sensors-way, -camera-way, -nfc-way, -fingerprint-way, -deep-sleep-way: modem and SLPI drivers are upstream and a sibling phone (OnePlus 5) or the SDM845 recipe shows the path; NFC is a mainline driver plus a dts node; the camera needs a new camss port (40-80 h) and a VCM driver nobody has; fingerprint and deep sleep have an unknown a cheap read settles first.

Rejected
: Direct i2c sensor drivers (the SLPI owns the buses, probably); PN80T secure element (closed); fingerprint userspace SPI driver now (protocol proprietary, TEE-gated); libhybris/Android HAL for the camera (not upstreamable, against the mainline goal); modem IPA data first (unstable on OnePlus 5)

About
: walleye-first-fastboot-boot

Research
: walleye-modem-way


<a id="2026-11-19-walleye-fingerprint-probe-hwid-first"></a>
### 2026-11-19-walleye-fingerprint-probe-hwid-first

Date
: 2026-11-19

Brief
: Walleye fingerprint: probe the FPC sensor's HWID over SPI from a test kernel first; no userspace driver until that answers

Decision
: After identification, queue one phone try (walleye-fingerprint-spi-hwid, rank 95, after UFS, modem, sensors) that reads the HWID over SPI. Build a libfprint/userspace driver only if it reads; if TrustZone blocks the bus, record fingerprint as not possible on mainline for now.

Why
: The dtb gives irq, reset and supply but not the bus; the biggest unknown is bus and TZ lock, and it is settled in one cheap try. emainline shows the approach works on a sibling SoC.

Rejected
: B full libfprint driver now: protocol and image capture unknown, large work resting on an unsettled lock. C defer with no step: loses the cheap answer. Treating the press report (CrucialTec) as the chip: it is the module maker; the dtb says FPC.

About
: fingerprint

Research
: walleye-fingerprint-identify-dtb

Tracked by
: walleye-fingerprint-spi-hwid


<a id="2026-11-19-walleye-tas2557-from-upstream-v3"></a>
### 2026-11-19-walleye-tas2557-from-upstream-v3

Date
: 2026-11-19

Brief
: Walleye's TAS2557 series starts from Boiano's v3 (binding + driver); porthole's port stays a fallback, mined only for what v3 lacks

Decision
: Build the TAS2557 series from Boiano's v3 on linux-sound: patch 1 the binding as posted, patch 2 the driver as posted, patch 3 walleye's dts as one node, reg = <0x4c>, <0x4d>, reset-gpios, the four supplies, firmware-name only if v3 does not pick tas2557s_PG21_uCDSP.bin itself. Carry v3 as FROMLIST. Porthole's 0024/0162/0171-0174 are not applied; they stay a reference for gaps (PGID-based firmware choice, volume controls) that a measured try shows v3 lacks, each such gap a separate small patch. A walleye result, good or bad, goes back to the list in the author's name. Amends the order of 2026-11-19-walleye-audio-from-porthole for this chip only; the other groups still come from porthole.

Why
: Practice 13 and upstream-first: v3 has a reviewed binding (Kozlowski), supports exactly walleye's shape (two amps on one reset, stereo firmware), and is Boiano's own code; porthole's has no binding, a one-node hack that cannot pass review, and is declared ported from the downstream driver. The author asked for one series per chip, each patch upstreamable (decision 2026-11-19-walleye-audio-port-shape). The risk is that v3 is unproven on msm8998 and still under review; one build and one boot try settle that, and porthole stays as the fallback.

Rejected
: Porthole's port as the base: not upstreamable (no binding, hardcoded second address), LLM-assisted and downstream-derived, but proven on a Pixel 2 XL: kept as fallback and reference. Writing our own driver: duplicates two existing ones. Waiting for v3 to merge: the list gives no date and the series needs the firmware file anyway; carrying v3 costs nothing.

About
: walleye-audio-haptics

Research
: walleye-tas2557-v3-vs-porthole

Amends
: 2026-11-19-walleye-audio-from-porthole

Tracked by
: walleye-tas2557-driver


<a id="2026-11-19-walleye-tries-read-device-toml"></a>
### 2026-11-19-walleye-tries-read-device-toml

Date
: 2026-11-19

Brief
: The attended tries read their settings from device.toml (dev/proc at the top of main); no WALLEYE_TRY_* variable is left

Decision
: Every setting of tools/walleye-tries is a key of device.toml in the table that owns it ([connection] shell_address/shell_port, [tools] adb/fastboot, [boot] device_wait/back_wait, [images] dir and [images.z21|wdt1-a|wdt1-b], [procedures.touch-events-on-z21] and [procedures.pmic-watchdog-v1-on-the-pixel-2]); Settings::for_touch/for_pmic read them through lpoco-attended v0.32.0 dev()/proc() right after procedure(); Settings::read takes the two reads as functions so the stand-in tests run the same code. [kernels] test/kept and the gadget usb_id 1d6b:0104 are declared. The images are the rebuilt sysfs-less pair. The out folder and the lpoco program name are no device fact: fixed in code, a test sets them.

Why
: Item walleye-try-settings-into-device-toml; orchestration's map (docs #662) and lpoco-attended v0.32.0 rules.

Rejected
: Keeping env overrides beside the keys: two sources for one fact, the item forbids it. Image names wdt1_a/wdt1_b: the manifest allows lowercase, digits and - only, so wdt1-a/wdt1-b. Absolute or ../ image paths: the manifest forbids both, so [images] dir is build/images, a gitignored link to ~/Projects/walleye-build. A split Settings per try: 50 uses in tests for no gain now; the other try's fields stay empty.

About
: walleye-first-fastboot-boot

Tracked by
: walleye-try-settings-into-device-toml


<a id="2026-11-19-walleye-stripes-text-mode-off-while-held"></a>
### 2026-11-19-walleye-stripes-text-mode-off-while-held

Date
: 2026-11-19

Brief
: The stripe drawer puts the console in KD_GRAPHICS (KDSETMODE on /dev/tty0) while the stripes are held, and back to KD_TEXT after the release

Decision
: walleye-stripes opens /dev/tty0, sets KD_GRAPHICS before the first write, and sets KD_TEXT again after the release and clear, also when the draw failed; its log also carries /proc/consoles and each /sys/class/vtconsole/vtcon*/{name,bind}. The pan, the forced set_par and the unblank stay. Proposed for the builder; nothing on the phone is changed by this decision.

Why
: The v7.3 source shows the drawer's own FBIOPUT_VSCREENINFO repaints the console over the stripes (fbcon_modechanged -> update_screen), and every fbcon repaint path returns early in KD_GRAPHICS; the ioctls all returned 0 and the author saw a red-blue-green blip, so the commit path works.

Rejected
: Unbinding fbcon (vtcon bind=0): also silences it but detaches the console from every fb for the rest of the boot, bigger than the question needs. Drawing through the DRM master: right for a compositor later, a new program for a question the fbdev path answers. Dropping FBIOPUT_VSCREENINFO alone: the next console write or unblank still repaints.

About
: walleye-display-s6e3fa5

Research
: walleye-display-stripes-brief-fbcon-repaints-the-stripes

Scope
: tools/walleye-stripes, procedures/display-stripes-on-the-pixel-2.rs, the builder, the keeper's try

Tracked by
: walleye-stripes-kd-graphics


<a id="2026-11-19-backlight-first-write-after-first-frame"></a>
### 2026-11-19-backlight-first-write-after-first-frame

Date
: 2026-11-19

Brief
: Settle the B1 backlight -110 by a sysfs brightness write after boot, then move the first 0x51 write out of the first-frame window

Decision
: Step 1 (read only, keeper's next B1 visit): after boot write /sys/class/backlight/*/brightness and read dmesg; it settles A versus B/C. Step 2 if it works: the driver defers the first 0x51 write (delayed work after the first pp-done, or brightness left to userspace), no flash. Step 3 if it fails again: look at TE and MDP clock/bandwidth votes (B, C). The -110 is not a boot blocker: drm_panel_enable only logs it.

Why
: The source read gives one mechanism, a DMA command racing the first MDP frame, with two sibling causes; one idle write tells them apart at no cost to the phone.

Rejected
: Ignore it as a log line: the glass may stay dark. Patch the msm dsi host first (wait for MDP idle): upstream code and a larger change before the cause is counted. Swallow the error in the panel: hides the failure and leaves brightness unset.

About
: walleye-display-at-boot

Research
: walleye-backlight-write-minus-110-source-read

Scope
: walleye lane, phone keeper, panel-samsung-s6e3fa5


<a id="2026-11-19-procedures-pinned-together-on-v0-35"></a>
### 2026-11-19-procedures-pinned-together-on-v0-35

Date
: 2026-11-19

Brief
: Every walleye attended program and the walleye-tries crate pin lpoco-attended v0.35.1 together

Decision
: procedures/*.rs, tests/attended/*.rs, tools/walleye-tries and the CI install all name tag lpoco-attended-v0.35.1 (the newest, what the lab runs); a pin moves for all in one change.

Why
: The entry file and the walleye-tries crate each compile their own copy of lpoco-attended when their tags differ; the library's procedure() state is then two statics and the first step panics 'call procedure(name, device) before the first step' (seen on the B2 procedure at 0.35.1 against the crate at 0.32.1). 0.34 or newer was the instruction; the installed lpoco-attended is 0.35.1 and check --host reads device.toml with it.

Rejected
: Pin only the display procedure to 0.35.1: it panics at its first step against the crate. Pin to exactly 0.34.1: older than the installed binary and the lab's lpoco-lab, so check would run a newer reader than the programs use. Duplicate the crate per procedure: more code to keep in step for no gain.

About
: walleye-display-s6e3fa5

Scope
: walleye lane, procedures, tools/walleye-tries


<a id="2026-11-19-walleye-l7-way-back-by-the-watcher"></a>
### 2026-11-19-walleye-l7-way-back-by-the-watcher

Date
: 2026-11-19

Brief
: L7's way back after any stop is the watching parent's reboot -f / sysrq, not the init's 600 s deadman or the drawer's own release

Decision
: The display look procedure is run as a watched child (walleye_tries::watch, as the UFS and PMIC tries): whatever ends it - an unanswered look, a failed check, Ctrl-C - the parent sends the phone back (reboot -f over the shell, then sysrq b, then the power-hold sentence). The shell hold's deadman is lengthened to outlast two answers (2 x 600 s).

Why
: B2's unattended run for real stopped at look 1 and the phone came back only by the init's deadman after ~10 minutes (PR 588): a person who answers late, or nobody, must not leave the phone on the test image. The watcher is the shared, tested way back.

Rejected
: Lengthening or shortening the init's own self-reboot: the image is L6's init-late, which must stay byte for byte (control); the deadman only covers a dead host. Relying on the drawer's end to release the hold: it never runs when look 1 is unanswered. A new way back in the procedure: the shared Lab::way_back already does it.

About
: walleye-display-s6e3fa5

Research
: walleye-display-l7-built

Scope
: google-walleye-lab display look; keeper's run

Tracked by
: walleye-display-look-l7


<a id="2026-11-19-walleye-display-early-load-splash-handover"></a>
### 2026-11-19-walleye-display-early-load-splash-handover

Date
: 2026-11-19

Brief
: B2's failures are the bootloader splash still live at 2 s: bisect the delay first, then reserve the splash region with simple-framebuffer in the dts

Decision
: Chosen vector: (1) bisect by load delay to find which cleanup ends the bootloader scan-out; (2) reserve memory@9d400000 no-map and a simple-framebuffer with the mmcc clocks and MDSS_GDSC in the walleye dts, as OnePlus 5/5T do; (3) only if faults remain, a dpu handover fix (disable autorefresh, wait idle, before the domain attach), upstream. Proof: health check display-boot-clean.

Why
: Four runs: loads at 2 s fail identically on all three signs, the load at 66 s with the same modules and order has none (research walleye-display-b2-dsi-clock-warning). walleye reserves nothing at 0x9d400000 though the faulting iovas lie there; other msm8998 boards reserve it.

Rejected
: Init waiting a fixed time: hides it, not mainline, kept only as a fallback. Reordering modules: L6 has the same order and works. Pixel-clock-only fix (H2): does not explain the SMMU faults. Removing iommu.passthrough: not the sole cause, L6 has it too.

About
: walleye-display-s6e3fa5

Research
: walleye-display-b2-dsi-clock-warning

Tracked by
: walleye-display-dts-any-order


<a id="2026-11-19-walleye-display-delay-baked-in-the-image"></a>
### 2026-11-19-walleye-display-delay-baked-in-the-image

Date
: 2026-11-19

Brief
: The delay bisect bakes each delay into its image as /display-delay, read by init-display-delay; five images, one unattended procedure

Decision
: Five images B-d5..B-d50 are B2 with /init = init-display-delay (init-display plus added lines: wait until /proc/uptime reaches the number in /display-delay, say it, then load) and one added file /display-delay. procedures/display-delay-bisect-on-the-pixel-2.rs boots them in a row from fastboot, scores the three signs per kernel log, goes back to Android between images and after any stop, keeps the table with the flip point. No person step.

Why
: The load time then does not depend on the shell (the gadget only comes up at about 18 s), so 5 s is a real 5 s; B2 is reproduced byte for byte as the control, so the only differences are the init and one file (research walleye-display-b2-dsi-clock-warning, decision 2026-11-19-walleye-display-early-load-splash-handover).

Rejected
: A host-side delay (shell loads the modules after N s): the shell is not up before 18 s, so 5 and 15 s could not be tried. A kernel command line parameter: changes the header words and the kernel line B2 is compared on. Editing init-display in place: breaks the byte-for-byte rebuild of B1 and B2. A Rust rewrite of the image build script: the B1/B2 build scripts are shell with checks; kept the shape, the logic that scores is Rust with tests.

About
: walleye-display-s6e3fa5

Research
: walleye-display-b2-dsi-clock-warning

Tracked by
: walleye-display-delay-bisect-build


<a id="2026-11-19-walleye-display-flip-dts-not-timing"></a>
### 2026-11-19-walleye-display-flip-dts-not-timing

Date
: 2026-11-19

Brief
: Do not rely on a delay: fix the handover in the dts (reserve the splash, simple-framebuffer), driver wait upstream if faults remain; the 17-23 s images stay unqueued

Decision
: The load delay is a lab aid only. Next step is walleye-display-splash-region-dts at the early load (2 s); if SMMU faults remain there, walleye-display-handover-driver. Narrowing images at 17, 19, 21, 23 s are not queued.

Why
: The logs show the flip is in the bootloader's scanout, not a kernel event we could wait on; a fixed 25 s delay would be a guess depending on an unmeasured bootloader idle timer.

Rejected
: Waiting a fixed 25-30 s at boot: hides the fault, depends on an unmeasured timer, delays the display half a minute. Narrowing images 17-23 s: only refine the timer, change no work. Waiting on an event: none found in the logs.

About
: walleye-display-s6e3fa5

Research
: walleye-display-flip-15-25-read-from-logs

Tracked by
: walleye-display-splash-region-dts


<a id="2026-11-20-walleye-tries-fixtures-wait-on-the-phone-not-the-clock"></a>
### 2026-11-20-walleye-tries-fixtures-wait-on-the-phone-not-the-clock

Date
: 2026-11-19

Brief
: walleye-tries tests: stand-in programs are written whole and unheld, and a stand-in phone's restart is a marker file, not a clock

Decision
: Test fixtures that are executed go through fixture::executable (new file, mode set at creation, synced, closed, then a bounded wait until no process holds it open); the way-back tests' idle-android check passes on a marker the stand-in phone writes when it restarts (fake::phone_marking), never after a number of seconds.

Why
: Seen failing: under 12 busy loops the sysrq test failed 2 of 12 runs, the fastboot host test failed 2 of 6 with Text file busy (a forking thread copies the open write handle into its child until exec), the reboot test failed once in 50. After the fix: 50 of 50 full-suite runs pass under the same load.

Rejected
: A retry around the exec or the test (hides the race, forbidden by the item); a process-wide lock around every Command spawn (about 15 production sites, changes production code for tests); longer clock margins (still a race on a loaded CI machine).

About
: walleye-attend-program-touch

Scope
: tools/walleye-tries tests

Tracked by
: walleye-tries-text-file-busy-flake


<a id="2026-11-20-walleye-display-handover-reset-first"></a>
### 2026-11-20-walleye-display-handover-reset-first

Date
: 2026-11-20

Brief
: Hand the splash over by resetting the MDSS block at mdss probe (resets = <&mmcc MDSS_BCR>), proven by one RAM image at 5 s; read the DPU registers to learn what stops at 25 s

Decision
: First step: image B-r5 = B-d5 (not B-s5: the splash reservation and the unbound simplefb add nothing) plus resets = <&mmcc MDSS_BCR> on the mdss node, loaded at 5 s; signs counted as in the delay bisect (SMMU faults, rcg warnings, DSI -110). In parallel a read-only try: at 5 s and at 30 s read the DPU/INTF/pingpong registers of the live scan-out by devmem from the shell, to see what the 25 s flip turns off. If the reset leaves the signs, next is the driver quiesce (item walleye-display-handover-driver: dpu stops scan-out and DSI before msm attaches), sent upstream. The dts reservation of the splash stays out of the way until a simplefb driver is actually built.

Why
: The faults are the live scan-out meeting msm's new domain; the bootloader state, not the mapping, also breaks DSI (-110, rcg), and a mapping fixes only faults. The MDSS_BCR reset is a one-line dts change on code that already exists (msm_mdss_reset), reversible by RAM boot, and settles hypothesis A at once. Other boards avoid the problem instead of solving it.

Rejected
: Pre-mapping 0x9d400000 in msm's domain (iommu-addresses): the IOMMU core maps direct regions in default domains only, so it needs a new msm patch and silences faults only; kept as a later part. Waiting 25 s in the dts: a hidden timing, rejected before (2026-11-19-walleye-display-flip-dts-not-timing). Disabling mdss like Pixel 3: no display. Identity attach of msm: loses isolation, no upstream path. More simplefb work: no driver is built, so it holds nothing.

About
: walleye-display-s6e3fa5

Research
: walleye-display-handover-how-others-found

Amends
: 2026-11-19-walleye-display-early-load-splash-handover

Tracked by
: walleye-display-reset-image


<a id="2026-11-20-pon-bites-two-images-and-one-ask-before-the-bite"></a>
### 2026-11-20-pon-bites-two-images-and-one-ask-before-the-bite

Date
: 2026-11-20

Brief
: Four bites on two images (wdt2-hard, wdt2-warm: the warm type comes from a qcom,s2-type property, hard by default); the author is asked first, before any bite, and only through physical steps

Decision
: The four bites run on two images built by build-pmic-wdt-v1.sh with INIT_NAME=wdt2: wdt2-hard is image A's kernel and dts with init-wdt2 (type 0x07), wdt2-warm is the same tree plus kernel/pmic-wdt-s2-type/ (the driver reads qcom,s2-type, hard when the property is absent, a type that does not read back fails the probe) with the property set to 1 in that image's dtb only. The driver property reuses the downstream binding's name and values (1 warm, 4 shutdown, 7 hard), so what boots is the shape a later upstream patch would have. init-wdt2 differs from wdt1 in three things: pon-regs reads the whole reason blocks, wdt-arm trusts the driver's read-back (probe) for any type, wdt-bite takes the timeout (the cable-out bites are armed for 45 s, the author's time to pull the cable). The procedure asks the author to stay with a finger on the power button BEFORE the first bite of every group (a phone that stays dark after a hard bite needs the press), so a run nobody answers ends there with every lab-only step done and the phone back on Android by the shared way back. The entry file runs on lpoco-attended 0.39.0 and reads its keys through its own runner; walleye-tries stays on 0.35.1 for the older entries.

Why
: The item asks for B as A with the S2 type changed 'the way such a property would work': a DT property read by the driver is that, and one dtb edit on the same kernel keeps A's rebuild identical (the generalised script reproduced the v1 pair byte for byte, 9dfea096.. and 15f5e97d..). The unattended keeper run must end at the first ask with the phone on Android: the z9 and the 2026-11-19 run show a bite can leave the phone dark, so the ask comes before the bite, never after it.

Rejected
: A second hard-coded constant in the driver (B differs from what would be sent; the item says not to); a module parameter (the driver is built in, the command line would carry it: a different shape from the one that would be mailed); re-using the wdt1 pair (its ramdisk reads seven registers and cannot name the reason blocks, and wdt-arm refuses the probe for type 1); asking the author after the bite only (an unattended run would leave the phone dark); free-text ask_author for the readiness ask (the brief says the author is asked only through the physical steps: confirm is one); bumping walleye-tries to 0.39 now (it would break the six entries pinned to 0.35.1; those are items walleye-procedures-on-v0-34 and -step-groups).

About
: walleye-pmic-wdt-v1-image

Research
: walleye-pon-reasons-after-a-bite-how-to-read

Scope
: google-walleye-lab: procedures, images wdt2-hard and wdt2-warm, build-pmic-wdt-v1.sh, init-wdt2 (built on the parked branch walleye-wdt-pon-bites-procedure, NOT landed: the images and the procedure are not on main)

Tracked by
: walleye-wdt-pon-bites-procedure


<a id="2026-11-20-walleye-install-in-stages-proposed"></a>
### 2026-11-20-walleye-install-in-stages-proposed

Date
: 2026-11-20

Brief
: PROPOSED stages (his yes still waits): rootfs on the unused slot's system, booted from RAM; then flash boot; then mainline writes. The distro is TAKEN: Alpine minimal

Decision
: PROPOSED for the author, nothing is taken until he says yes. Stage 1 (rootfs-boots): read back the unused slot's boot, dtbo, vbmeta, misc, system, vendor with sha256 (tests/host/slot-readback-check.sh); build a UFS-root kernel and initramfs (root read-only, tmpfs overlay, no discard) and a minimal Alpine rootfs of under 2.5 GiB (the hardware-test layer: getty on the tty and ttyGS0, sshd over usb-network, no UI; decision 2026-11-20-walleye-distro-alpine-minimal); write it to the unused slot's system partition from Android over adb root; boot our kernel from RAM with fastboot boot; proof is ssh over usb-network and the health suite. Stage 2 (boots by itself): fastboot flash boot of that slot and set_active after the read-back, boot counting falls back. Stage 3 (writable): UFS try 2 for gear, then an rw mount with nodiscard and the purge guard, proving the bootloader files unchanged by sha256 after each write run. Never queued: any write to xbl, abl, tz, hyp or other bootloader partitions, the GPT, erase, purge.

Why
: Android already writes UFS, so the rootfs needs no mainline write; stage 1 changes nothing the bootloader sees and returns to Android by reboot; the Sony-class hazard (erase, purge, unmap) is confined to stage 3 where it can be guarded and measured; decision 2026-11-18-walleye-android-disposable-no-bricking makes Android disposable and bricking the one hard line; no EDL way back exists.

Rejected
: pmbootstrap-style flash_rootfs plus flash_kernel first (writes boot and rootfs with no read-back and sets the slot before the UFS read path under load is seen); userdata as the first rootfs (ends Android data, needed only for a phone-UI image); a new partition or GPT edit (the bootloader reads the GPT, no way back); loopback rootfs.img on userdata first (one more moving part, OnePlus 5 way kept for later); Nura first (device package nobody wrote, 6-8 agent-h and pmbootstrap not installed; kept as the author's later choice); mainline UFS write before the root is proven read-only (the one hazard class, nothing needs it yet). UPDATE 2026-11-20 (the author's distro word): Debian minimal is rejected for stage 1 (his choice: Alpine, where the upstream work goes); Nura/postmarketOS rejected (no walleye port, refuses AI-assisted contributions); a UI or phone shell rejected for the bring-up layer.

About
: walleye-display-s6e3fa5

Research
: walleye-install-stage-how-it-stands

Scope
: walleye lane: keeper, builder; the author's yes

Tracked by
: walleye-install-slot-readback


<a id="2026-11-20-walleye-install-stage-1-go"></a>
### 2026-11-20-walleye-install-stage-1-go

Date
: 2026-11-20

Brief
: The author says yes to install stage 1: Alpine build tools on the lab machine, the write of the Alpine image to the unused slot's system partition from Android, a read-only UFS-on boot from RAM

Decision
: The author, 2026-11-20, answered "yes" to the Top Coordinator's restated stage 1 (relayed by the Top Coordinator): step 2, install Alpine's build tools on the lab machine (apk-tools static or alpine-make-rootfs, qemu-user-static) and build plain Alpine minimal as the no-UI hardware-test layer; step 3, write that image from Android (adb root) into the system partition of the slot Android is NOT on, after reading current-slot and with the read-back backup in; step 4, boot our kernel from RAM with UFS on, mount that partition read-only with a tmpfs overlay, and log in over usb-network. NOT covered: flashing a boot partition, set_active, our kernel writing to the card, any GPT, bootloader, erase or purge, the userdata loopback. Stages 2 and 3 of decision 2026-11-20-walleye-install-in-stages-proposed (flash boot and switch the slot; our kernel writing to the card) still wait for his word. Each attended or irreversible step is brought to him as one command, tested first (decision 2026-11-19-walleye-attended-tries-one-command): items walleye-install-write-procedure and walleye-install-boot-procedure.

Why
: His word 'yes', just given, to the Top Coordinator's restated stage 1; the research walleye-install-stage-how-it-stands shows stage 1 changes nothing the bootloader sees and returns to Android by reboot, the write goes to a slot Android is not on, with the read-back backup as its way back.

Rejected
: A go for flashing boot, set_active, mainline writes, any GPT or bootloader write, erase or purge, or the userdata loopback (not asked, not given); opening the write for a keeper before the image and its one command exist (the author's rule: attend only when one command away).

About
: walleye-display-s6e3fa5

Research
: walleye-install-stage-how-it-stands

Amends
: 2026-11-20-walleye-install-in-stages-proposed

Scope
: walleye lane: keeper, builder; the author's yes

Tracked by
: walleye-install-write-rootfs


<a id="2026-11-20-walleye-distro-alpine-minimal"></a>
### 2026-11-20-walleye-distro-alpine-minimal

Date
: 2026-11-20

Brief
: The Pixel 2's first installed system is plain Alpine, minimal, as the hardware-test layer: no Debian, no Nura, no UI, no phone shell

Decision
: The rootfs of install stage 1 is Alpine (apk, OpenRC, musl), minimal: getty on the tty (the display console) and on ttyGS0, sshd over the usb-network gadget, the Qualcomm services the steps need (qrtr, rmtfs, pd-mapper, tqftpserv when a step needs them; ModemManager later), and lpoco-health. No sxmo, no phosh, no UI. Its package list follows decision 2026-11-19-hardware-test-layer (docs): the hardware tests run with no phone shell as the product; the shell and UI are later layers. No firmware or modem data inside the image (it stays on the phone). The kernel is ours; the initramfs is ours (no mkinitfs, Alpine's or any). The stages and their yeses are unchanged and still wait for the author (decision 2026-11-20-walleye-install-in-stages-proposed). READING CLOSED (Top Coordinator, 2026-11-20): 'shell' in this project means a phone UI shell (sxmo, phosh, Plasma Mobile), not a command shell; 'just tty' is a text console with a login, so getty on the tty and on ttyGS0 plus sshd stays as listed.

Why
: The author, "ye, alpine sounds reasonable(no nura, if we dont loose anything by giving nura up. if its alpine upstream, why use nura at all ?)" and "we were planning to use no shells at all, just tty, why we bringup hardware side" (the author, 2026-11-20, relayed by the Top Coordinator). Recorded reasons (Top Coordinator): Nura's ports do not cover walleye; sxmo, phosh, qrtr, rmtfs, pd-mapper, tqftpserv and ModemManager are all packaged in Alpine; postmarketOS refuses AI-assisted contributions, so 'upstream' for this lane means Alpine and mainline. What we give up by leaving Nura: its pmbootstrap device-package route and a ready phone UI, which this stage does not use. The cost: an initramfs of our own (we already have one from the matched image) instead of mkinitfs.

Rejected
: Debian minimal (the research's recommendation, research walleye-install-stage-how-it-stands: debootstrap and qemu-user-static, smallest effort for ssh; the author chose Alpine because it is where the upstream work goes); Nura / postmarketOS first (no walleye port, a device package nobody wrote, pmbootstrap not installed, and postmarketOS refuses AI-assisted contributions); a UI or shell image at this stage (sxmo, phosh: the author's 'no shells at all, just tty' while the hardware is brought up); Alpine's mkinitfs (our initramfs mounts the UFS root read-only with a tmpfs overlay already, item walleye-install-ufs-root-image).

About
: walleye-display-s6e3fa5

Research
: walleye-install-stage-how-it-stands

Amends
: 2026-11-20-walleye-install-in-stages-proposed

Scope
: walleye lane: builder (rootfs image), keeper; the Debian item is dropped

Tracked by
: walleye-install-rootfs-alpine-min


<a id="2026-11-20-walleye-rootfs-login-console-open-ssh-key-only"></a>
### 2026-11-20-walleye-rootfs-login-console-open-ssh-key-only

Date
: 2026-11-20

Brief
: The Alpine test layer: root has no password on tty0 and ttyGS0; sshd listens on 172.16.43.1 only and takes a key only

Decision
: In the hardware-test image root's password is empty (the consoles are the author's cable and screen), sshd (rootfs/overlay/etc/ssh/sshd_config.d/10-lab.conf) listens on the usb address only with PasswordAuthentication no and PermitRootLogin prohibit-password; the one key goes in with walleye-rootfs --authorized-key FILE.

Why
: A getty login on the tty and ttyGS0 is what the author wants (the Top Coordinator's getty reading, 2026-11-20); a cable-only network must still not take a password, and no secret of ours belongs in a repository or an image (practice 9).

Rejected
: A root password in the image: a secret in a file that is copied around. Telnet as in the earlier test images: no login at all on a system that is meant to stay installed. An ssh key generated by the builder: creating an identity is the author's or the coordinator's word, not the builder's.

About
: walleye-display-s6e3fa5

Research
: walleye-alpine-rootfs-v1-built

Scope
: walleye image, walleye-rootfs

Tracked by
: walleye-install-rootfs-lab-key


<a id="2026-11-21-walleye-ufs-root-init-reads-the-name-and-refuses"></a>
### 2026-11-21-walleye-ufs-root-init-reads-the-name-and-refuses

Date
: 2026-11-20

Brief
: The UFS-root init mounts only the partition walleye.root names (system_a|b), read-only, refuses the running slot, and keeps a bounded watchdog petter

Decision
: build/initramfs-root/init takes walleye.root=system_a|system_b from the command line (the image bakes system_a: Android runs from b), finds the one partition with that PARTNAME, mounts it ext4 ro,nodiscard,noload under a tmpfs overlay and hands over with switch_root. It refuses (log line, then the phone restarts by itself) with no name, a foreign name, the slot of androidboot.slot_suffix, no partition or two. A petter in the new root pets /dev/watchdog for 900 s (longer while /run/walleye/hold exists), then the phone resets itself. The proof is QEMU on a loop-made GPT disk, no root needed.

Why
: The author's stage 1 yes covers a read-only mount of the unused slot's system and nothing the card could be written by; naming the slot on the command line keeps one image for both slots and the slot guard keeps it off Android's. A petter that never ends would leave a hung phone to a hand on the power key; QEMU showed the first petter never held the watchdog (busybox applets need argv0 busybox), so the test now checks a process holds /dev/watchdog and that the reset follows the hold.

Rejected
: mkinitfs / Alpine's initramfs (the coordinator said our own); mounting by a fixed device name (sda order is not stable on UFS); a loop-device chroot test (needs root; QEMU needs none and runs the real init); an endless petter (no way back); noload omitted (a journal replay writes).

About
: walleye-display-s6e3fa5

Tracked by
: walleye-install-ufs-root-image


<a id="2026-11-21-ufs-try-2-reads-the-gear-under-load-by-a-bounded"></a>
### 2026-11-21-ufs-try-2-reads-the-gear-under-load-by-a-bounded

Date
: 2026-11-21

Brief
: UFS try 2 reads the gear under load by a bounded O_DIRECT read of sda, and checks slot flags through a second fastboot visit

Decision
: Try 2 is the existing matched-image procedure on lpoco-attended 0.41.0 with new steps: gear+clock (power_info, devfreq cur_freq) idle, sampled during a read of sda (dd iflag=direct to /dev/null, timeout, device.toml lun/load_mb/load_limit), and 2 s after; sda's primary+backup GPT sha256 before/after; fastboot slot flags before and, after Android is back, once more in fastboot. Missing clock node is 'not known yet', never a fail; a read that ends before one sample is 'not known yet' too.

Why
: Upstreams coordinator wants the gear under load before an OPP-table patch (docs #714); the author wants one launch. Values live in device.toml, commands are built only from a validated sdX name.

Rejected
: Reading slot flags from adb props: they show no retry/unbootable flags. Hashing the whole disk: reads GBs for no gain. A fixed-time sleep instead of sampling: could miss the load window. Weakening the UFS-off gate: stays untouched, the go item is the one exception.

About
: walleye-ufs-match-android-z

Tracked by
: walleye-ufs-try-2-one-command


<a id="2026-11-21-walleye-install-write-one-dd-gates"></a>
### 2026-11-21-walleye-install-write-one-dd-gates

Date
: 2026-11-21

Brief
: Install stage 1 is one program: one dd to system_a|b, slot read twice, backup equal to the partition read now, read-back by sha256

Decision
: procedures/install-rootfs-on-the-pixel-2.rs (plumbing tools/walleye-tries/src/install.rs). Order: battery, backup whole, image declared, author told, fastboot read of current-slot, Android as adb root, stage the image and hash the copy, adb slot suffix equals fastboot slot, target partition read now equals the backup's sha256, ONE dd (bs 4096, count = the image's blocks, conv=fsync,notrunc) to by-name/system_<other>, read-back of the image's blocks equals the image sha256 (page cache dropped before every read), every other partition of slot-parts.list re-read equals its backup, staged copy removed, Android back. The write step re-checks slot agreement, partition name and image sha itself. The way back is leaving it: Android's slot is never written; the backup goes back by hand (dd of the stored file).

Why
: The author's stage 1 yes (2026-11-20-walleye-install-stage-1-go) and his rule: attend only when one command away, tested first. Review by the programmer subagent found no path to a wrong partition; its fixes (page cache, gate right before the write, count, non-empty list) are in.

Rejected
: An automatic restore on any stop (a second write nobody asked for, onto a slot that is not booted); bumping to lpoco-attended 0.42.0 (the other procedures pin 0.41.0 and share the library's types; 0.42 adds nothing this needs); typing the slot (it is read); a Python or sh writer.

About
: walleye-display-s6e3fa5

Scope
: walleye lane: builder, keeper

Tracked by
: walleye-install-write-rootfs


<a id="2026-11-22-walleye-author-go-per-stage-not-per-step"></a>
### 2026-11-22-walleye-author-go-per-stage-not-per-step

Date
: 2026-11-22

Brief
: The author's go covers each step inside a stage he approved, and read-only tries of the same kind; his word is asked once per stage, never per step

Decision
: COVERED, no further ask: every step of install stage 1 (the boot of the UFS-root image from RAM, read-only, with the tmpfs overlay and the login over usb-network), and read-only UFS-on tries of the same kind (UFS try 2 runs after the stage 1 boot). STILL HIS WORD, once per stage and not per step: stage 2 (flash a boot partition, set_active) and stage 3 (our kernel writing to the card). NEVER: the bootloader, the GPT, erase, purge. THE BAR FOR RUNNING IS UNCHANGED: one tested command, rehearsed (every part that does not boot UFS-on run for real, check --host, dry run), and a way back; the coordinator opens the go on the item with a short until and a keeper runs it; the result goes to the Top Coordinator. Only the asking goes.

Why
: The author, "when its ready, you have my go, dont come back to me with go'es like this, blocking the process of bringing up with my go'es on every little step" (the author, 2026-11-22, relayed by the Top Coordinator). He said it after the stage 1 write: his go came back to him on every step and slowed the bring-up. Decision 2026-11-20-walleye-install-stage-1-go gave stage 1 its yes; this one says the steps inside an approved stage need no more.

Rejected
: Asking him again for each phone step inside stage 1 (what he asked us to stop); treating this as a go for stage 2 or stage 3 (his word: once per stage, those stay his); widening the go to anything that writes the bootloader, the GPT, erases or purges (never, by the lane's rule: there is no EDL way back); dropping the bar (a one-command, rehearsed, with-a-way-back run stays the condition for every run).

About
: walleye-display-s6e3fa5

Research
: walleye-install-stage-how-it-stands

Amends
: 2026-11-20-walleye-install-stage-1-go

Scope
: walleye lane: keeper, builder, coordinator; the author's go

Tracked by
: walleye-install-rootfs-boots-try


<a id="2026-11-22-walleye-rootfs-boot-gates-in-the-program"></a>
### 2026-11-22-walleye-rootfs-boot-gates-in-the-program

Date
: 2026-11-22

Brief
: The root boot carries its gates as its own steps, not [kernels] pre_boot, and logs in by its own ssh call

Decision
: procedures/rootfs-boots-on-the-pixel-2.rs boots the UFS-root image through Lab::boot_image after its own steps: battery, sha256, the slot guard (adb suffix = fastboot current-slot = the other slot of the image's walleye.root), the go for this sha256 on walleye-install-rootfs-boots-try. The login is ssh by the declared key from [procedures.rootfs-boots-on-the-pixel-2] (identity, ssh_user, ssh_port), after the lab's own gadget wait; the way back sends reboot -f over ssh, polled for a boot's length.

Why
: [kernels] pre_boot is global and gets no kernel name, so a UFS go gate there would stop every kernel; boot_once also checks the gadget serial walleye-first-boot while the Alpine gadget says walleye-alpine. The init's own slot guard fails open without androidboot.slot_suffix (PR 676), so the program carries it. Programmer review found no path to the boot without these gates.

Rejected
: pre_boot gate scripts (global, cannot tell the kernel); steps::boot_once (serial check fails on the Alpine gadget); changing [connection] to ssh/key (would switch the telnet tries' lpoco calls)

About
: walleye-display-s6e3fa5

Tracked by
: walleye-install-boot-procedure


<a id="2026-11-22-walleye-author-research-then-proceed"></a>
### 2026-11-22-walleye-author-research-then-proceed

Date
: 2026-11-22

Brief
: A risky step needs no word of the author once research shows our code does nothing Android's kernel did not; bootloader, GPT, erase, purge never

Decision
: THE RULE: a step that waited for the author's approval because it is risky proceeds WITHOUT it once the research shows that our code does nothing Android's kernel (and OTA) did not do on THIS phone for THAT step. The comparison is recorded as research with its sources (clean room: read Android's kernel and drivers, never copy), and the step is ONE tested command, rehearsed, with a way back. The verdict goes to the Top Coordinator with the result, not as a question. IT COVERS stage 2 (flash our boot into the slot Android is not on, set_active with boot counting, the way Android's own OTA does it) and stage 3 (our kernel writing to the card exactly as Android's UFS path does, the purge guard kept): items walleye-install-stage2-android-comparison and walleye-install-stage3-android-ufs-comparison carry the verdicts. STILL NEVER, whatever the research says, because the phone has no EDL way back: xbl, abl and the other bootloader partitions, the GPT, erase, purge; if the work seems to need one, STOP and tell the Top Coordinator. THE LANE KEEPS BRINGING UP ON MORE THAN ONE FRONT, within 3 sessions (RAM), each part Android-derived and clean-room, mainlined as it proves out, along the chain to daily-usable-phone (firmware-reachable, remoteprocs, audio, Wi-Fi, modem, charging). READING OF 'NEVER THE GPT' (the Top Coordinator, 2026-11-22: the 'never' list was his wording, not the author's; he told the author, and if the author objects it stops): 'never the GPT' means OUR code editing the partition table: repartitioning, resizing, changing entries, types or names, or writing GPT bytes ourselves. The bootloader's own slot switch through fastboot set_active, the same operation Android's OTA uses on every update, is ALLOWED under this rule with the verdict of research walleye-install-stage2-android-verdict. CONDITIONS: (1) read and keep all slot flags and both GPT headers BEFORE (fastboot getvar slot-* for both slots, plus the read-only read-back of the GPT LUN headers); (2) set_active only the slot whose boot we just flashed and read back; (3) check AFTER that the only changes are the slot attribute bits and the expected type-GUID and boot-LUN switch the open ABL describes; (4) the way back is fastboot set_active to Android's slot (b), the same operation in reverse, REHEARSED before it is relied on.

Why
: The author, "ok, make sure the work continues on bringing up, not only on that direction but those after. if something is blocking by my aproval because its risky, they do as much as possible by reading android kernel, drivers, doing clean room reverse engineering and so on, and when we are sure our code doesnt do something that android linux kernel didnt, we proceed, and mainline the thing. if its done this way, if best that could be have been researched, considered and done, there is no need for my approval, when its already best possible, and when we pass storage question i think there should be less of such places in the future." (the author, 2026-11-22, relayed by the Top Coordinator). He gave it after the per-stage go: asking, even once per stage, still blocks the bring-up; the best that can be researched, considered and done needs no approval. It rests on decision 2026-11-22-walleye-author-go-per-stage-not-per-step, which it amends, and on the lane's rule that Android is disposable but bricking is the one hard line (2026-11-18-walleye-android-disposable-no-bricking).

Rejected
: Waiting for his word on stage 2 and stage 3 (what he asked us to stop, once the research is done); treating 'research done' as a go for anything that writes the bootloader, the GPT, erases or purges (never: no EDL way back); a verdict without sources or a way back (the bar is unchanged: one tested command, rehearsed, a way back); stopping the other fronts of the bring-up while storage is settled (he asked for the work to continue on more than one).

About
: walleye-display-s6e3fa5

Research
: walleye-install-stage-how-it-stands

Amends
: 2026-11-22-walleye-author-go-per-stage-not-per-step

Scope
: walleye lane: keeper, builder, researcher, coordinator; the author's approval

Tracked by
: walleye-install-stage2-android-comparison


<a id="2026-11-22-walleye-ramroot-userland-tar-in-the-ramdisk"></a>
### 2026-11-22-walleye-ramroot-userland-tar-in-the-ramdisk

Date
: 2026-11-22

Brief
: Alpine on the glass with UFS off: the system_a userland is a tar in the ramdisk, unpacked into a tmpfs after the modules load, then switch_root

Decision
: Image B-a5 = B-r5's kernel, dtb, header, size and 13 modules as they are; its ramdisk adds /userland.tar, read out of the ext4 image written to system_a (debugfs rdump under fakeroot, setuid/sticky bits put back from the inodes), unpacked by build/initramfs-ramroot/init into a tmpfs after the 5 s module load; built by tools/walleye-ramroot (Rust, argenv), twice identical, checked by what is in the image. Ramdisk 6.8 MB, image 33554432 B = the boot partition (0x2000000); fastboot takes 0x20000000. Deadman 300 s, held by /run/walleye/hold for the look.

Why
: The author wants to see the login on the phone before the housekeeping; stage 1's UFS-root image has no display, B-r5 has the display and UFS off. The tar from the very image on system_a is the same userland, so what the author sees is what stage 1 wrote.

Rejected
: Userland as the ramdisk's own files (no tmpfs, no switch_root): the brief asks for a tmpfs root. A bigger image than the partition: not needed. Rebuilding the rootfs by apk: needs the network and gives another sha256 than system_a's. A shell build script: new programs are Rust with argenv. A 900 s deadman: longer than the lab's way-back wait (review finding).

About
: walleye-display-s6e3fa5

Scope
: walleye builder, keeper

Tracked by
: walleye-display-alpine-ramroot-image


<a id="2026-11-22-walleye-glass-getty-on-tty1-screen-measured"></a>
### 2026-11-22-walleye-glass-getty-on-tty1-screen-measured

Date
: 2026-11-22

Brief
: The glass's getty moves to tty1 (Alpine's own line) and the lab reads the screen's text (/dev/vcs) before the author is asked to look

Decision
: inittab runs getty on tty1, not tty0 (securetty has both); rootfs v3 and B-a5 rebuilt from it; the look procedure gains check 15: the active VT's text holds 'HOSTNAME login:', polled over ssh, kept in screen.txt; the read also keeps the active VT, /proc/consoles, ps with tty, inittab, cmdline. A failed check stops the run before the look.

Why
: The look at B-a5 saw boot text and a cursor but no prompt though check 14 found a getty on tty0; Alpine's default is tty1 with VT 1 the fbcon console. The cause is not proven (hypotheses: vhangup on /dev/tty0, wrong VT); the screen check is what proves or refutes tty1 on the phone, and its saved readings name the next cause if it fails.

Rejected
: Guessing both tty0 and tty1 getties (muddies what the check proves); patching inittab inside the ramroot init only (the UFS root needs the same line); changing [images.alpine-rootfs] v2 in place (it is what system_a holds from the stage 1 write; v3 is declared beside it and the next write takes v3).

About
: walleye-display-s6e3fa5

Tracked by
: walleye-display-alpine-getty-on-the-glass


<a id="2026-11-23-walleye-display-init-beside-the-root-init"></a>
### 2026-11-23-walleye-display-init-beside-the-root-init

Date
: 2026-11-23

Brief
: The init with the display is its own file, build/initramfs-root-display/init, equal to the root init plus the display block; the root init stays byte for byte until its own rebuild item

Decision
: U-d5 uses build/initramfs-root-display/init: the root init's text plus the display block (delay, module lines) and the 'handing over' line before the moves; tests/host/ufs-root-display-init.sh proves it is nothing else and runs every case of the root init's proof on it. build/initramfs-root/init is not edited, so [images.ufs-root] (c3373d71, the one a go names) stays reproducible.

Why
: The ufs-root image is declared by sha256 and a go names that sha256; editing its init would change what a rebuild gives. Item walleye-initramfs-root-say-before-the-moves rebuilds that image once on purpose; until then the display init carries the same fix.

Rejected
: Editing build/initramfs-root/init in place: a rebuild of c3373d71 would no longer match and the open go would name an image nobody can rebuild. Loading the display modules from the root's OpenRC after the hand-over: the glass would show nothing of the init and the delay of 5 s from uptime is not kept.

About
: walleye-display-s6e3fa5

Research
: walleye-ufs-root-display-image-u-d5-built

Tracked by
: walleye-install-ufs-root-display-image


<a id="2026-11-23-walleye-stage2-image-own-row"></a>
### 2026-11-23-walleye-stage2-image-own-row

Date
: 2026-11-23

Brief
: The stage 2 boot image is its own row [images.ufs-root-booted-slot] and file; [images.ufs-root] (c3373d71) stays the stage 1 RAM boot

Decision
: build-ufs-root-image.sh gets BOOTED_SLOT=yes: the command line also carries walleye.booted-slot, the image is written as NOT-TO-BOOT-ufs-on-ufs-root-booted-slot.img in its own folder, declared as [images.ufs-root-booted-slot] (sha256 e337de53, root system_a: Android is on slot b). install-boot-on-the-pixel-2 and its rehearsal name that row. Only the slot-a variant is built.

Why
: The RAM-boot of stage 1 keeps the old guard (no word, the other slot) under a go that names c3373d71's sha256; one name per image keeps a go from covering the wrong bytes. The flashed variant is the only one that carries the word. Built twice from clean inputs: the same bytes; differs from the stage 1 kernel/dtb/header/footer in nothing; the new init alone changes e21ac306 (stage 1 variant with the new init, not kept).

Rejected
: Overwriting [images.ufs-root] with the new init: stage 1's go and its proof name c3373d71. Building a system_b variant too: Android is on slot b, the flashed slot is a; one more image is one more sha256 for a go to name, and the script builds it with ROOT_PART=system_b in one command when the slot changes. A word-less stage 2 init guess at the slot: the word makes the intent explicit on the command line.

About
: walleye-display-s6e3fa5

Tracked by
: walleye-install-stage2-boot-image


<a id="2026-11-23-walleye-reboot-reason-send-the-string-first"></a>
### 2026-11-23-walleye-reboot-reason-send-the-string-first

Date
: 2026-11-23

Brief
: First fix: the rootfs sends 'bootloader' through reboot(2) RESTART2; no dts change; IMEM word and warm reset only if that one try still misses

Decision
: Put a small static reboot-with-command tool in the Alpine rootfs and use it in the stage 1 way back instead of busybox 'reboot bootloader'. Prove offline from the tool's strace-free text and the dtb check; try once in the RAM boot. Only if the bootloader still does not stop, add the syscon-reboot-mode IMEM node (0x146bf000+0x65c = 0x77665500) and reboot=warm, one change per try.

Why
: Busybox source shows the argument is dropped, so the existing dtb was never exercised; the PMIC byte already equals Android's (qcom-pon.c vs qpnp_pon_set_restart_reason); a userland fix is the cheapest, certain-progress step and settles the biggest unknown (does the PMIC byte alone work).

Rejected
: Adding the IMEM syscon node and warm reset first: two unproven changes at once, and the imem node is unneeded if the PMIC byte works. Kernel patch to pass a default command: hides the cause, not upstreamable. Writing the PMIC register by hand from userland (spmi debugfs): bypasses the driver we want to prove. Using fastboot-less way back only: stage 2 safety is the other item.

About
: walleye-bootimage

Research
: walleye-reboot-reason-bootloader-read-finding

Scope
: walleye lane builder and keeper


<a id="2026-11-23-walleye-frozen-lists-reproduce-shipped-images"></a>
### 2026-11-23-walleye-frozen-lists-reproduce-shipped-images

Date
: 2026-11-23

Brief
: The first lists reproduce the shipped images from frozen refs of the series; the live lists follow the series tips and build the next images

Decision
: The images that have run (c3373d71 and the stage 1 proof, 461077869fb2, e337de53, built on the kernels e123d3bff and 3644090c7) are reproduced by FROZEN lists named for them (for example ufs-off-e123d3bff, ufs-on-3644090c7) in kernel/topics.toml, where the series topic/pmic-wdt-wake-in-suspend is pinned at the commit the image used (e123d3bff, kept as the pushed ref archive/pmic-wdt-wake-in-suspend-e123d3bff or a pin the rhizoid format allows: the builder reads rhizoid.md and the format first, and if the format allows no pin it asks the rhizoid lane rather than weakening the check); rhizoid assemble --reproduces says EQUAL for them against e123d3bff and 3644090c7. The LIVE lists ufs-off and ufs-on follow the branch tips (topic/pmic-wdt-wake-in-suspend 8b2283da3 with its two review fixes) and build the NEXT images; a next image gets its own stage 1 run under the standing go before anything flashes it. Stage 2 flashes e337de53 as built: its kernel is the frozen list's tag, so it is an int/ tag and rebuildable from the record, and it carries the kernel stage 1 proved.

Why
: The builder's step 3 (PR 787) says DIFFERS for both lists in drivers/watchdog/pm8916_wdt.c only: the series branch carries two review fixes (Stop the watchdog on reboot and unregister, 8b2283da3) over e123d3bff on which the images were built. The branch tip is the series that goes upstream; it must not be cut back to match an old image, and the two fixes belong inside the series (squashed for v2), not in a stacked topic. The record's job is to rebuild what RAN: that is a frozen list. The quality check the rhizoid lane named is a first list reproducing an image, and this gives it without rebuilding the stage 1 proof.

Rejected
: Splitting the two fixes into a stacked topic so the series branch can sit at e123d3bff: rewrites the upstream-bound branch for the sake of an old image and separates review fixes from their series. Rebuilding the shipped images on 8b2283da3 now: new shas, a new stage 1 run and a new go for each, the stage 1 proof (26 of 26) and the UFS try results no longer tied to a rebuildable kernel, and it delays stage 2; the next images take the tips anyway.

About
: walleye-kernel-dts

Scope
: walleye lane, builders, kernel/topics.toml

Tracked by
: walleye-kernel-series-to-topics


<a id="2026-11-23-walleye-slpi-carveout-running-layout"></a>
### 2026-11-23-walleye-slpi-carveout-running-layout

Date
: 2026-11-23

Brief
: slpi_mem is 0x94c00000/15 MiB with mba, video and ipa/gpu moved to the running layout; our ipa/gpu/wlan nodes inside it go

Decision
: In our dts: slpi_mem 0x94c00000 size 0xf00000; mba_mem 0x94500000/0x200000; venus_mem 0x94700000/0x500000; delete ipa_fw_mem, ipa_gsi_mem, gpu_mem, wlan_msa_mem and add the phone's 0x95b00000/0x100000 ipa/gpu block; enable remoteproc_slpi with firmware-name qcom/msm8998/google/walleye/slpi_v2.mdt; the firmware files come from vendor_a at image build, never git.

Why
: The firmware needs 15 MiB (research walleye-slpi-carveout-answer); the phone's own dtbo and fdt place it at 0x94c00000 and shift its neighbours; one self-consistent layout avoids overlap.

Rejected
: Keeping 0x94b00000 and enlarging to 15 MiB: overlaps the shifted video/ipa layout the rest of the phone's TZ/ABL expect, no evidence it is accepted. 0x94300000 (mainline): overlaps our video and mba nodes and is not the walleye layout. 7 MiB as the earlier row said: too small for the image.

About
: sensors

Research
: walleye-slpi-carveout-answer

Tracked by
: walleye-slpi-boot-qrtr


<a id="2026-11-23-walleye-ufs-silent-shell-is-a-reading"></a>
### 2026-11-23-walleye-ufs-silent-shell-is-a-reading

Date
: 2026-11-23

Brief
: A silent shell during the UFS try's bounded read is a reading kept with its time; wait on a fresh shell to the read's limit plus 60 s; the read is 2048 MiB

Decision
: Step 16 of the UFS try asks the read's state on its own shell; a state read not answered is written to gear-load.txt with its time, the state shell is reopened, no gear read is sent on a silent shell, and the wait runs to load_limit + 60 s before the step fails. load_mb goes from 4096 to 2048.

Why
: Runs 1 and 2 both stopped at step 16 about 15 s after the read began (run 2 log: 1795420605 begin, 1795420620 FAIL at the 10 s state read) after eight answered samples: the silence is the load starving the gadget, not a gear fault. The logs carry only procedure lines, not the phone's own text, so the cause inside the phone is not known yet; the smaller read is a hedge, judged, not measured.

Rejected
: Raising the 10 s alone: still stops a run that the read would finish. nice/ionice on dd: not known to exist in the phone's busybox, untried. Dropping the load: the gear under load is what the try is for.

About
: walleye-first-fastboot-boot

Scope
: walleye-tries, the keeper's UFS try 2

Tracked by
: walleye-ufs-try-2-silent-under-load


<a id="2026-11-23-walleye-ufs-silent-one-ramped-pinned-try"></a>
### 2026-11-23-walleye-ufs-silent-one-ramped-pinned-try

Date
: 2026-11-23

Brief
: One more read-only RAM-boot try, same image: ramped load (64, 256, 1024 MiB), 1 s polls with a timestamp line before each step, devfreq pinned low; stage 3 stays blocked

Decision
: Run ONE try with the same ufs-on image sha (read-only, nothing written, nothing flashed): the load is ramped 64, 256, 1024 MiB with a pause between steps; before each step the phone appends 'step N start, uptime' to a file in its RAM and the host polls the shell every second; the changed variable is the devfreq governor of 1da4000.ufshc, set to powersave (clock 50 MHz, gear 1) before the first step - the host reads the governor, the current gear and the clock before, and sets nothing else. Read after: how far each step got, whether the silence is by time (4.5 s) or by volume, whether it appears at gear 1. Branches: shell stays alive through 1024 MiB at gear 1 = cause is gear 3 or the switching (causes 1 and 3); then a second try with governor performance (pinned high, no switching) separates the switching (1) from the sustained rate (3); silent again at gear 1 at the same 4.5 s = not the gear: causes 2 and 4, and the next try moves the ufs irq (smp_affinity) and the usb irq to different CPUs, then reads the PON reason after the way back; a volume-by-time split without a hang at 64 and 256 MiB = volume. On the way back the keeper reads the PON reason (bite or not) as the item walleye-pon-reasons-after-a-bite-how-to-read says. The existing go covers the image sha only: this procedure change needs a new go line.

Why
: The three logs show one fixed place of failure (about 4.5 s, gear 3 held), the first switch cleared, the OnePlus 5 on the same node works: so one variable on the same image, with the load shaped to tell time from volume, spends the least risk for the most separation. The governor is a runtime sysfs write on the phone's RAM kernel: no flash, no card write, no new image.

Rejected
: A new image with a log to pstore: ramoops is not shown to survive the warm reset yet and needs the author's unlock; an OPP-table image (walleye-ufs-opp-table-image): a patch before the cause is known; a try with clkscale_enable=0: it scales UP (ufshcd_clkscale_enable_store calls devfreq_scale up), the opposite of the pin low asked; sustained writes (stage 3): blocked until this is understood; looking for the cause by reading Android's vendor ufs-qcom only: it cannot tell the OUR-side difference, and Android's behaviour is already compared (walleye-ufs-solution-table)

About
: walleye-ufs-match-android-z

Research
: walleye-ufs-silent-under-load-causes-ranked

Scope
: walleye keeper, walleye coordinator


<a id="2026-11-23-walleye-stage2-no-ssh-read-pstore-first"></a>
### 2026-11-23-walleye-stage2-no-ssh-read-pstore-first

Date
: 2026-11-23

Brief
: Before changing the image, repeat the stage 2 try without a flash and read slot a's console from pstore on Android b; do not change kernel, init or cmdline on a guess

Decision
: The next move on slot a no-ssh is one try with no flash: set_active a, fall-back, pstore read before any reboot, plus the stock fdt's watchdog values. Candidates by rank: bootloader-armed watchdog, cold USB, then cmdline words, dtbo, AVB, init path. The result picks the one change that follows (for example petting or taking over the apps watchdog at the very start of the init, or a USB bring-up step).

Why
: Nothing says yet whether our kernel started; the same kernel ran from RAM with ssh in 12 s, so the cause lies in what a normal boot adds. bootreason=watchdog means a watchdog bit, which a missing gadget cannot cause alone.

Rejected
: Making a change now to arm/pet the watchdog from init (a guess, costs a flash and a go); lengthening the 170 s window (stage 1 needed 12 s); a fastboot-boot repeat (cannot show a normal boot's state).

About
: walleye-bootimage

Research
: walleye-stage2-slot-a-no-ssh-causes-ranked

Tracked by
: walleye-stage2-slot-a-pstore-try


<a id="2026-11-23-walleye-stage2-pstore-first-then-way-back"></a>
### 2026-11-23-walleye-stage2-pstore-first-then-way-back

Date
: 2026-11-23

Brief
: When the new slot gives no ssh, stage 2 sends the phone nothing for up to 420 s, reads the failed boot (pstore first) the moment adb answers, and only then runs the way back

Decision
: At step 21, after device_wait without ssh, the step calls only reads (adb get-state, fastboot devices) until adb says device or fallback_wait (420 s, the procedure table's key) is over; the first act on Android is ls -la /sys/fs/pstore and a cat of each file whole, then cmdline, bootreason, sys.boot.reason, slot suffix, verifiedbootstate, uptime, id; kept in failed-boot-read.txt (serial redacted) and printed. adb root (adbd only, not the phone) is asked once, only when the listing or a pstore file says Permission denied; what was read before it is kept first, and the second read waits for id 0. The step still fails; the watching parent's existing way back runs after. The same read is a read-only step of the rehearsal.

Why
: Run 4 lost slot a's console: the phone fell back to Android by watchdog in about 3 to 4 minutes, and the next restart cleared /sys/fs/pstore before anything read it (PR 849, PR 851). 420 s is the longest wait seen (about 4 min) with margin; it is in the procedure table because the manifest's [boot] table is lab-tools' typed one and takes no new key.

Rejected
: Sending the way back at once on a silent step 21 (restarts the phone and clears the pstore: run 4); adb root before the first read (restarts adbd mid-boot, is no read); a [boot] key (lab-tools' manifest refuses it); reusing back_wait 240 s (no margin); failing the step without the wait (the keeper had nothing to read)

About
: walleye-bootimage

Research
: walleye-stage2-run4-pstore-read-finding

Scope
: tools/walleye-tries flash_boot (stage 2 step 21), device.toml [procedures.install-boot-on-the-pixel-2] and the rehearsal

Tracked by
: walleye-stage2-pstore-first-on-fallback


<a id="2026-11-23-walleye-stage2-debug-init-beside-the-root-init"></a>
### 2026-11-23-walleye-stage2-debug-init-beside-the-root-init

Date
: 2026-11-23

Brief
: The stage 2 debug image has its own init file, build/initramfs-root-debug/init: the root init plus two blocks behind the word walleye.debug; the run declares it by one line of device.toml

Decision
: build/initramfs-root-debug/init is the root init, byte for byte, plus two DEBUG blocks that act only with walleye.debug on the command line. With the word: busybox watchdog petters on every watchdog device (looked for again every second; timeout = the driver's max_timeout, at most 600 s), a USB gadget (ECM+ACM, 172.16.43.1, telnet root shell, no password) up before the card is touched, every init line in /tmp/walleye-debug.log, a refusal HOLDS (walleye.hold, default 900 s, longer while /tmp/stay) instead of restarting; after the mount the gadget stays walleye.debugwait seconds (default 20) for a login, is RELEASED (the root's own unit takes the controller), the petters go on through the hand-over and end in the hold script. Image [images.ufs-root-booted-slot-debug] ec741a98 (kernel, dtb, header, footer e337de53's); install-boot-on-the-pixel-2 and its rehearsal name it by one line each; every run's step 21 keeps the host's journalctl -k lines of 3-2 since the set_active in host-usb-log.txt and failed-boot-read.txt (usb_log_match in device.toml). Proof: tests/host/ufs-root-debug-init.sh (QEMU, dummy_hcd) and the root init's whole proof with this init in its place.

Why
: Run 7 left no trace: no USB device of ours for 67 s and a watchdog bite after about 35-40 s; the gadget is brought up by the Alpine rootfs after switch_root, so a failure before it looks the same as no kernel. An image that makes the normal boot enterable lets the next run say what happened instead of guessing, and covers the two top causes at once (a watchdog the bootloader arms and our init does not pet; a cold USB or root mount that fails).

Rejected
: Editing build/initramfs-root/init in place: e337de53 and c3373d71 would no longer rebuild (decision 2026-11-23-walleye-display-init-beside-the-root-init). Keeping the debug gadget after the hand-over: the root's own gadget unit would find the controller taken, and a root that mounts is the case we already know. Setting the watchdog timeout by hand with a shell loop only: the driver's own longest timeout is the margin when the init is slow. A fix of a guessed cause (watchdog, reboot reason, UFS) before reading: decision 2026-11-23-walleye-stage2-no-ssh-read-pstore-first.

About
: walleye-bootimage

Research
: walleye-stage2-run7-host-usb-log-no-gadget

Tracked by
: walleye-stage2-debug-image


<a id="2026-11-23-walleye-reuse-android-kernel-gpl"></a>
### 2026-11-23-walleye-reuse-android-kernel-gpl

Date
: 2026-11-23

Brief
: Clean-room only for sources we have no licence to; Android's Pixel 2 kernel (msm-4.4, GPL-2.0) may be reused with its copyright, author and Signed-off-by kept

Decision
: Clean-room reverse engineering is for sources we have no licence to: the bootloader, firmware blobs and closed userspace. Android's Pixel 2 kernel (msm-4.4, android-msm-wahoo) is GPL-2.0, so its working parts may be reused in our lab kernel, as a first working step by direct copy, and for upstream by a port onto mainline's interfaces. Rules: keep the original copyright and author lines; the commit message says 'based on FILE from ANDROID-COMMIT'; keep the original Signed-off-by where a commit is taken whole (DCO (b)); check each file's licence before it is copied (GPL-2.0 or dual BSD/GPL is fine, anything else is read for behaviour only). AOSP userspace (Apache-2.0, e.g. boot_control.cpp) is read for behaviour only and never goes into the kernel. Android's tree is held as a read-only remote 'android' of the kernel clone, fixed at the exact build the phone runs, tagged reference/android-walleye/BUILD, never merged into a topic and never pushed; findings cite android:path@commit from the local tree, not web pages. This supersedes any 'no vendor code is copied' line in briefs or research of this lane.

Why
: The Top Coordinator's decision with the author agreeing, 2026-11-23: 'isnt it the best we can do ?' (the author, relayed by the Top Coordinator): the kernel that runs on the phone works, is GPL-2.0, and reusing it with its authorship kept is what the licence is for; clean-room work stays where no licence exists. It also settles how the watchdog work reads msm_watchdog.c and the stock dts: from the tree, at the commit the phone runs.

Rejected
: Clean-room for the kernel as well (the author's words of 2026-11-22 spoke of clean-room reverse engineering where research could not reach: it is kept for the bootloader, firmware and closed userspace): it would re-derive working GPL code at the cost of time and bugs, with no licence reason. Merging Android's branch into a topic or pushing it to the fork: it is a reference, not our history.

About
: walleye-bootimage

Amends
: 2026-11-22-walleye-author-research-then-proceed

Scope
: walleye lane, builders, researchers; briefs that say no vendor code


<a id="2026-11-23-slot-from-android-sources-short-header"></a>
### 2026-11-23-slot-from-android-sources-short-header

Date
: 2026-11-23

Brief
: The init reads the slot as Android does and the header command line is under a budget, never a hardcoded slot

Decision
: The header command line of a stage 2 image is under 160 characters and must leave 100 characters under the 1363 the bootloader passes (checked from captured lines at build). The init takes the slot from androidboot.slot_suffix, the device tree, bootconfig, then root=PARTUUID as a last resort; sources that disagree, or none, refuse; the log says which source gave it. dyndbg moves to a run-time write in the debug init.

Why
: Run 8: the bootloader cut our command line and the slot suffix with it, so the init refused. The Top Coordinator's additions of 2026-11-23 18:05 ask for exactly this order (fs_mgr) and no hardcoded slot.

Rejected
: Hardcoding the slot in the image: works in one slot only and hides the cause. root=PARTUUID as the only source: the booted slot only, and it hides a missing word. Keeping dyndbg on the command line: about 200 characters for a diagnostic the init can write later.

About
: walleye-bootimage

Research
: walleye-stage2-cmdline-budget-and-slot-sources

Tracked by
: walleye-stage2-cmdline-too-long


<a id="2026-11-23-production-init-is-the-root-init-plus-petters"></a>
### 2026-11-23-production-init-is-the-root-init-plus-petters

Date
: 2026-11-23

Brief
: The production stage 2 init is the root init plus the petters block and a hold script that ends them; no debug init with its word off; the kernel comes from the int/ tag

Decision
: build/initramfs-root-production/init = the root init byte for byte plus two PRODUCTION-BLOCKs: block 1 starts a petter on every watchdog device (supervisor, looks again each second) right after the modules and before the command line, slot, name or card; block 2 replaces the root's hold script by one that only counts and then ends the petters and resets the phone. No gadget, telnet, debug log or word. The image is built by build/build-ufs-root-production.sh TAG from a detached checkout of int/walleye/ufs-on/v7.3/N (build-ufs-root-image.sh with PRODUCTION_INIT=yes KERNEL_TAG=TAG; its checks stop the build).

Why
: Run 11 passed all 29 steps with the debug image, whose gadget and telnet are for finding out, not for staying (a passwordless root shell on a cable). The petters are the part run 7-11 needed; Android pets one non-secure WDT0 (research walleye-android-watchdog-read-fix). Same shape as the debug init keeps one proof (tests/host/ufs-root-production-init.sh: text equals the root init outside the blocks, petters before the slot and card, root init QEMU proof passes with it).

Rejected
: The debug init with walleye.debug left off: the gadget, telnet and log code would stay in the image that stays on the phone. A kernel built from a tree by hand: the tag is the one named, read-back kernel (walleye-next-image-from-an-int-tag). Petting only /dev/watchdog as the root init did: it leaves the other watchdog devices unpetted.

About
: walleye-bootimage

Tracked by
: walleye-stage2-production-image


<a id="2026-11-24-walleye-ufs-pin-asserts-the-holding-setting"></a>
### 2026-11-24-walleye-ufs-pin-asserts-the-holding-setting

Date
: 2026-11-23

Brief
: Step 16 asserts governor userspace, set_freq 50 MHz read back and gear HS_GEAR1; cur_freq 50 or 100 MHz both pass (100 is core_clk's rounding), 200 MHz fails

Decision
: The pin stays 'userspace + set_freq 50000000' (max_freq 50000000 on a node without userspace). Step 16 asserts what holds the pin and the state it gives: governor reads userspace, userspace/set_freq reads 50000000 (or max_freq reads 50000000), power_info gear reads HS_GEAR1; cur_freq is printed and passes as 50000000 or 100000000 and fails at anything else. It captures and prints the full evidence named in the research (before/after the governor write and after set_freq, dmesg after the write, debugfs gcc_ufs_axi_clk clk_rate where present).

Why
: Research walleye-ufs-pin-100mhz-read: on v7.3 ufshcd_devfreq_target rounds the request through clk_round_rate(GCC_UFS_AXI_CLK), whose mainline table starts at 100 MHz, and returns early while clock scaling is idle-suspended, so cur_freq (devfreq's previous_freq) reads 100 MHz for a pin that is in force; the gear follows the scale-down state (min_gear HS-G1). Runs 6 and 7 refused a correct pin.

Rejected
: Asserting cur_freq == 50000000 (runs 6-7's check): false refusal at idle, cur_freq is bookkeeping, not the clock. Asserting min_freq: the QoS floor, unchanged by the write, proves nothing. Switching to the max_freq clamp only: the same target() and the same rounding, and it would leave simple_ondemand free to re-evaluate; no gain. Adding a 50 MHz entry to gcc-msm8998's ufs_axi_clk_src (Android has one) now: a kernel change before anything shows the 100 MHz core clock bears on the silence; kept as a question for the evidence. Holding low by clkscale_enable=0: scales UP on both trees (research walleye-ufs-hold-the-clock-read).

About
: walleye-bootimage

Research
: walleye-ufs-pin-100mhz-read

Scope
: google-walleye-lab: walleye-tries step 16 (the_clock_is_pinned_low), its builder and the phone keeper's next UFS run

Tracked by
: walleye-ufs-pin-print-its-evidence


<a id="2026-11-24-walleye-ufs-procedure-fits-the-image-not-the-image-the-procedure"></a>
### 2026-11-24-walleye-ufs-procedure-fits-the-image-not-the-image-the-procedure

Date
: 2026-11-24

Brief
: The UFS try is made to fit the matched image's own 180 s self-reboot (idle link read once, no hold claim, steps checked against the deadline); the image is not rebuilt

Decision
: The UFS procedure changes, the matched image does not: (a) the idle link is read once - up at any gear is 'works', down fails - instead of waiting up to device_wait for HS-G3 that an idle link never shows; (b) the step 'the shell answers and the hold is on' no longer claims a hold for this image: it reads the image's reboot deadline (uptime of 'about to start the watchdog petter' + 90 x 2 s) and keeps it in the run's files; (c) before each ramp step the procedure reads /proc/uptime and runs the step only when its load_limit ends before the deadline less 10 s, else it stops and says so; (d) every run file of the load keeps the uptime at its start. No new UFS run before item walleye-ufs-procedure-fits-the-180s is landed. Stage 3 stays blocked as before; its reason (the card silent under load) is now NOT KNOWN rather than seen.

Why
: Research walleye-ufs-180s-is-the-init-self-reboot: the image's /init is z14's, rebooting after 90 beats with no hold; the 170 s idle link wait put every load 4-5 s before that reboot, in all four runs. With (a) the load starts about 10 s after the shell answers, leaving about 165 s; the ramp's 64/256/1024 MiB took 1.1 s for its first step.

Rejected
: Rebuilding the image with init-late's /tmp/hold (a new sha256, so a new author's go on a UFS-on image, for a hold the try does not need once the link wait is gone); killing or stopping the petter from the shell (qcom_wdt is open and would bite: an unplanned reset, not the designed way back); raising or lowering boot.device_wait (it is the wait for other images' device nodes too, and the HS-G3 wait at idle is wrong at any length); reading runs 1-3's silence as UFS (each ended 4.0-4.6 s into the load, at the reboot).

About
: walleye-ufs-match-android-z

Research
: walleye-ufs-180s-is-the-init-self-reboot

Scope
: walleye-builder (tools/walleye-tries ufs.rs), walleye-keeper (the next UFS run), walleye-coordinator

Tracked by
: walleye-ufs-procedure-fits-the-180s


<a id="2026-11-24-rw-write-is-one-word-in-the-production-init"></a>
### 2026-11-24-rw-write-is-one-word-in-the-production-init

Date
: 2026-11-24

Brief
: The rw-write image is the production init with one word, walleye.rw: a second image row from a recipe, the ro image and its init untouched

Decision
: build/initramfs-root-rw-write/init is the production init plus RW-WRITE blocks (cut them: the production init, line for line, checked by the test and the build). With the word the root is mounted ext4 rw,nodiscard on /newroot after every production guard; /run and /.walleye are tmpfs; the card gets only the empty directory /.walleye. The image is [images.ufs-root-booted-slot-production-rw]: control the production image, new ramdisk, cmdline + walleye.rw, rebuilt equal by image ensure.

Why
: The note asked for the production init with ONE switch and its own sha256, never the ro image's. Keeping the guards in one file means the rw mode cannot be reached except through them; the blocks make the difference small enough to read and to test.

Rejected
: A separate full init copy: drifts from the production guards. Overlay with the card as upper: not what the item asks (the write must land in the partition). A tmpfs-only .walleye with no directory on the card: the production lines say /newroot/.walleye, and changing them would change the ro image's ramdisk (its sha256 is recorded); one empty directory is the price. A hold script kept in /run: OpenRC mounts a fresh tmpfs there and the hold script's later sleeps would not find the busybox. Rebuilding the kernel: the control's kernel is the same bytes, so the recipe swaps only the ramdisk and the cmdline.

About
: walleye-bootimage

Research
: walleye-rw-write-image-built


<a id="2026-11-24-walleye-rw-run-2-after-image-without-booted-slot"></a>
### 2026-11-24-walleye-rw-run-2-after-image-without-booted-slot

Date
: 2026-11-24

Brief
: No rw run 2 on image cb79c975: rebuild the rw image without walleye.booted-slot, gate check 2 on it, read pstore on a stop; then a new go names the new sha256

Decision
: Run 2 of the rw write waits for two build items: walleye-rw-image-without-booted-slot (the image's line without the word, check 2 refusing it, the failing test passing) and walleye-rw-write-reads-pstore-on-a-stop (the instrument that tells the remaining causes apart). The coordinator's next go names the new image's full sha256; cb79c975 is never booted again.

Why
: Research walleye-rw-run-1-refused-by-booted-slot: the init refuses run 1's exact line (QEMU case R3 counts it), so a second run of the same image can only stop at check 14 again. The fix is one word off the recipe and keeps the init byte for byte, whose rw path QEMU R1 already proves. The pstore read is the cheapest witness for whatever stops run 2, since the refusal path is a warm reboot that keeps ramoops.

Rejected
: Boot from the root's own slot (set_active a, then fastboot boot) so walleye.booted-slot holds: it changes the slots' flags, which the rw write must leave equal, and puts Android's way back at risk. Have run_cmdline strip the word at run time: the run image would then differ from the declared one beyond the slot word, which the go's sha256 rule forbids. Drop the init's guard: it is the production guard, proven, and the rw blocks must stay additions only (R0). Run 2 unchanged to capture pstore first: the cause already follows from the code and a count, so the run would spend the phone and a go to see a known refusal.

About
: walleye-bootimage

Research
: walleye-rw-run-1-refused-by-booted-slot

Scope
: walleye-builder, walleye-keeper, walleye-coordinator (the next rw go)

Tracked by
: walleye-rw-image-without-booted-slot


<a id="2026-11-24-rw-root-ends-through-alpines-shutdown-level"></a>
### 2026-11-24-rw-root-ends-through-alpines-shutdown-level

Date
: 2026-11-24

Brief
: The rw root ends through Alpine's own path: shutdown level killprocs, mount-ro, then a service that reboots to the bootloader; not a pre-remount capture of the holder

Decision
: Add mount-ro to the shutdown level of rootfs/runlevels (after killprocs, before savecache) and add a last shutdown service that, when /run/walleye/to-bootloader exists, runs walleye-reboot --command bootloader (always ending in a reboot, since killprocs disarms the petters). The rw write's way back asks the init to end (busybox reboot / openrc shutdown through init) instead of remounting inside the live ssh session. Proven first in QEMU by tests/host/rw-root-clean-end.sh, which fails today; then on the phone by run 4 (e2fsck -fn from Android prints no 'wrong' line).

Why
: Alpine's own mount-ro is how every Alpine rw root ends and the image simply lacks it; the QEMU test reproduces run 3's e2fsck signature and passes with it. Naming the holder is not needed to end clean: killprocs removes every holder.

Rejected
: (a) a capture of /proc/*/fd write-open files before the remount, an instrument proven on QEMU first: kept only as a fallback if run 4 still ends dirty with the Alpine path (it would name the survivor); it names the holder but does not end the root clean, and costs a phone try. (c) remount ro from the live ssh session after stopping syslogd by hand: a list of daemons to maintain, and the ssh session itself and the next service added would hold it again. (d) leaving the root rw and accepting fsck repair on Android: a rw boot's one-block-off result is run 3's finding, a root that must be repaired each time is not a clean end.

About
: walleye-bootimage

Research
: walleye-rw-clean-end-holders-and-alpine-path

Scope
: rootfs/runlevels, tools/walleye-tries rw_write way back, the phone keeper's run 4


<a id="2026-11-24-check22-allows-one-half-only-for-the-flashed-boot"></a>
### 2026-11-24-check22-allows-one-half-only-for-the-flashed-boot

Date
: 2026-11-24

Brief
: Check 22: a slot bit may change on one half of a pair only for boot_a/boot_b; the boot chain's A/B stems are boot-chain.toml's ab_stems

Decision
: gpt_switch_only_across refuses a one-sided slot-bit change for every A/B pair except boot_a/boot_b (the flash's own target). The never-list is declared in boot-chain.toml [boot_chain] ab_stems, its source the stored read-back's file names (bootchain-2026-11-19); a test compares them.

Why
: The flash writes only boot_<other> and resets that entry's flags alone (run 1 check 18); a switch moves both halves. The coordinator's order: an explicit named list sourced from the read-back. The item's 12-name list lacked apdp, cmnlib64, lockbooter, msadp and held aop, qupfw the Pixel 2 does not have.

Rejected
: a [boot_chain] table in device.toml (lpoco-lab refuses a table it does not know: CI failed on it); an allowance of boot_<slot>, dtbo, vbmeta only (the flash writes neither); masking the exemption to the flash's bits (not told apart in a capture); the 12 names typed in the test (not sourced)

About
: walleye-bootimage

Tracked by
: walleye-check22-one-sided-same-disk


<a id="2026-11-25-c1-reads-the-debug-image-and-goes-back-through-the-bootloader"></a>
### 2026-11-25-c1-reads-the-debug-image-and-goes-back-through-the-bootloader

Date
: 2026-11-25

Brief
: Check C1 boots the stage 2 DEBUG image as it is with slot a current and reads /proc/cmdline over telnet; the way back sets Android's slot before any reboot

Decision
: C1's procedure (procedures/cmdline-cut-c1-on-the-pixel-2.rs) switches the slot with fastboot set_active (intent written first), boots the declared debug image a0a55cd0 from memory with its own header (no slot added), reads /proc/cmdline over its telnet, and judges whole (androidboot.slot_suffix=_a) or cut (ends at androidboot.pk=g-pxl-p). The way back sends the checked walleye-reboot tool over the image's nc, goes through the bootloader, sets Android's slot current BEFORE any fastboot reboot, and reads the card, boot chain and flags again. Its real run needs the author's go on item walleye-cmdline-cut-check-slot-a naming the debug image's sha256.

Why
: The item note said production image and 'already sets the slot flag'; the production image has no telnet (research walleye-stage2 init) and rootfs-boots only reads the slots; the debug image is the one whose init holds and answers on telnet when the slot is missing (run 8, run8-telnet-debug-read.txt). With slot a current a plain reboot boots our flashed slot a, so the slot must be set back in the bootloader first.

Rejected
: The production image: nothing can read it. The run image with androidboot.slot_suffix put on its header (as rootfs-boots does): it would answer nothing about the bootloader. A plain reboot -f from the image as the way back: slot a is current, so it boots our flashed slot a and returns to Android only by the bootloader's fallback after minutes with slot a's flags changed. Reading over ssh: the debug image has no sshd before the root.

About
: walleye-bootimage

Research
: walleye-cmdline-tail-cut-candidates

Tracked by
: walleye-cmdline-cut-check-slot-a-procedure


<a id="2026-11-25-fastboot-reboot-twice-needs-no-go"></a>
### 2026-11-25-fastboot-reboot-twice-needs-no-go

Date
: 2026-11-25

Brief
: The timed fastboot excursion boots no image and writes nothing, so its procedure reads no go

Decision
: procedures/fastboot-reboot-twice-on-the-pixel-2.rs sends fastboot reboot (and one more if still listed) and one fastboot continue from the bootloader, with the card, boot chain and slot flags read equal before and after; no go is read, as in a rehearsal. A refused call stops the run with its line kept.

Why
: The go gate names an image's sha256; this try has none, and the shared way back of every try already sends the same fastboot reboot. Review of the branch found no path that flashes, sets or writes.

Rejected
: A go naming an unrelated sha256 (a made-up key for a gate built around an image); a third reboot leg (the item says one more).

About
: walleye-bootimage

Research
: walleye-fastboot-reboot-stays-in-fastboot-causes-ranked

Tracked by
: walleye-fastboot-reboot-twice-procedure


<a id="2026-11-25-recipe-cmdline-budget-is-a-rust-check-with-a-bootable-gate"></a>
### 2026-11-25-recipe-cmdline-budget-is-a-rust-check-with-a-bootable-gate

Date
: 2026-11-25

Brief
: A recipe's command line over 160 characters fails make land-check; only a NOT-TO-BOOT image may be excused, in a table that cannot outlive it

Decision
: tools/walleye-cmdline-budget (Rust, argenv) measures every [images.NAME.recipe].cmdline of device.toml against 160 characters and is run by make land-check and CI. Images over it stand in tests/host/cmdline-over-budget.toml with a why, only while their path starts with NOT-TO-BOOT; a row for an image that is gone, no longer over, or bootable, or without a why, is refused.

Why
: The retired build-ufs-root scripts were the only check of the length; run 8's captured line was cut at 1363 characters so the header must stay under about 270 (research walleye-stage2-cmdline-budget-and-slot-sources), 160 keeps a margin of 110. ufs-root (338) and ufs-root-booted-slot (358) still carry the old long header and are NOT-TO-BOOT, so today passes only with them excused.

Rejected
: A shell awk check in tests/host (parsing TOML in shell, and the brief asks Rust with argenv); a limit written into device.toml per image (an unknown key may be refused by lpoco-lab's reader); rebuilding the two old images with a short header (their sha256 is declared and nothing boots them); excusing by a list with no bootable gate (a bootable image could then be cut silently).

About
: walleye-bootimage

Research
: walleye-stage2-cmdline-budget-and-slot-sources

Tracked by
: walleye-recipe-cmdline-budget-check


<a id="2026-11-25-wdt1-pair-shorter-dyndbg"></a>
### 2026-11-25-wdt1-pair-shorter-dyndbg

Date
: 2026-11-25

Brief
: The wdt1 pair is rebuilt with a dyndbg short enough for the 160-byte header budget, new sha256s declared; not retired

Decision
: wdt1-a's header command line is cut to 160 bytes or fewer by shortening its dyndbg (same kernel, same ramdisk init otherwise); the pair is rebuilt twice equal from recipes and declared with the new sha256s in [images.wdt1-a]/[images.wdt1-b]; [kernels] test keeps them. The old 168-byte image is not declared bootable. The new image's first phone boot rides on the next pmic-watchdog-v1 run.

Why
: procedures/pmic-watchdog-v1-on-the-pixel-2.rs and walleye-tries Try::Pmic still boot the pair (settings.rs), and the PMIC watchdog items stay open; the cmdline budget (land-check, research walleye-image-recipes-wdt1-rebuilt-equal, C1's cut at 1141 chars) excuses only not-to-boot images.

Rejected
: Retire the pair from [kernels] test: would leave the open PMIC watchdog try with no image and need a walleye-tries change; excuse wdt1-a in cmdline-over-budget.toml: only not-to-boot images may be excused.

About
: walleye-bootimage

Research
: walleye-image-recipes-wdt1-rebuilt-equal

Scope
: google-walleye-lab: walleye-builder

Tracked by
: walleye-image-recipes-other-images


<a id="2026-11-26-walleye-android-connection-user-root"></a>
### 2026-11-26-walleye-android-connection-user-root

Date
: 2026-11-26

Brief
: walleye's [connections.android] is transport = adb, user = root; walleye's own adb root step stays before the library's install steps

Decision
: device.toml declares [connections.android] transport = adb, user = root. tools/walleye-tries keeps its adb root step (android.rs is_up_as_root, install.rs the_phone_is_on_android_as_root) and calls it before the library's read_slot and adb_write_partition with phone_on("android"). su is not used, and nothing is tried to see whether su exists.

Why
: Walleye reaches root on its stock Android b by adb root (adbd restarted as root), measured on the real phone in the Android visits of 2026-11-24 and 2026-11-25 (research walleye-android-read-visit-2026-11-24, walleye-android-touch-capture-2026-11-25). The library's user = shell runs adb shell su -c sh, which is proven only on a fake adb (orchestration 2026-11-26). With user = root it runs bare, which is what adb root gives.

Rejected
: (b) prove first that su exists on the stock Android: a phone visit for a path walleye does not need, and a stock user build is not expected to carry su (not measured, so not claimed). Asking lab-tools to run adb root itself is filed for its owner, not waited on.

About
: walleye-bootimage

Research
: walleye-android-read-visit-2026-11-24

Scope
: google-walleye-lab: walleye-builder, walleye-keeper

Tracked by
: walleye-install-steps-from-library


<a id="2026-11-26-walleye-way-back-is-a-procedure"></a>
### 2026-11-26-walleye-way-back-is-a-procedure

Date
: 2026-11-26

Brief
: walleye's [kernels] way_back names its own procedure, bin/attended run way-back-on-the-pixel-2, so the library's step groups end a run the way walleye does

Decision
: device.toml [kernels] declares way_back = ["bin/attended run way-back-on-the-pixel-2"] and back_on = "android". The procedure runs the lab's existing Lab::way_back (Android already: nothing sent; bootloader: fastboot reboot, a second only if it still lists; a test image's shell: reboot -f, then the sysrq reboot) and checks Android answers. lpoco-attended is pinned to 0.46.2 (manifest 0.51.0) and the schema line to lpoco-lab 0.53.4, the first release that reads way_back. The procedures move onto phone_ready and leave_known_good after this, one keeper try each.

Why
: lpoco-attended 0.46.2 runs [kernels] way_back in the device folder, then waits for back_on; without it the library says systemctl reboot on a busybox shell with no systemd (the 2026-11-26 read of the step groups). One way back in one place, not a copy per procedure. The check lpoco-lab-v0.53.3 refused the key (unknown field way_back); v0.53.4 reads it. All 25 procedures dry-run and the 477 crate tests pass; not run on the phone.

Rejected
: Declaring fastboot reboot alone: a phone on a test image's shell is not in fastboot and would stay. A new host binary for the way back: a procedure already is one command with --dry-run and a log, and bin/attended pins the runner. Keeping the cmdline-cut slot-switch plan in it: that way back is the install procedures' own, it sets Android's slot first and stays with them.

About
: walleye-attend-program-display

Scope
: walleye procedures, lpoco-attended step groups


<a id="2026-11-26-walleye-display-delay-not-the-variable"></a>
### 2026-11-26-walleye-display-delay-not-the-variable

Date
: 2026-11-26

Brief
: walleye's display signs do not follow boot delay: the delay is dropped as a variable, the dts mdss reset (B-r2, clean at 2 s) stays the path

Decision
: The delay bisect stops being a means. The display's path stays the mdss reset from the kernel's own dts form: B-r2 and B-rp2 were clean at 2 s (walleye-display-any-order-b-r2-b-rp2-clean). walleye-display-scanout-registers is dropped, because its question (what stops the scan-out near 25 s) rested on a flip the run did not show. walleye-display-handover-driver stays conditional on the reset leaving signs.

Why
: On the step groups the b-d* images (no reset) showed signs at 5, 15, 35 and 50 s and none only at 25 s (walleye-display-delay-step-groups-run-result). The signs are not monotone in delay, so the earlier flip at 25 s (walleye-display-delay-bisect-flips-at-25s) was one clean boot, not a threshold.

Rejected
: Repeat the bisect with more delays or more boots per delay: it measures a variable that does not order the signs. Read the scan-out registers at 5 s and 30 s: its premise is gone.

About
: walleye-display-s6e3fa5

Research
: walleye-display-delay-step-groups-run-result

Scope
: walleye-display-s6e3fa5


<a id="2026-11-26-walleye-pmic-one-image-two-groups"></a>
### 2026-11-26-walleye-pmic-one-image-two-groups

Date
: 2026-11-26

Brief
: The PMIC try boots wdt1-a in each of its two tests by steps::phone_ready, each ended by leave_known_good; the fallback to image B goes

Decision
: procedures/pmic-watchdog-v1-on-the-pixel-2.rs runs the reboot test and the bite as two groups on [images.wdt1-a] (phone_ready, leave_known_good). The try's own boot_image, A-then-B fallback, the both-images checks, watch/way_back and their tests are removed; settings read one image.

Why
: wdt1-b is wdt1-a with the S2 reset type changed (device.toml), so the try's own check 'S2 is type 7' would stop on it: it was no fallback any more. A failed check or an unanswered ask runs the way back of the open group (library, lab-tools #302), which the watching parent did by hand. Same move as the display and touch procedures.

Rejected
: Keeping the A-then-B fallback inside a group (the library's phone_ready boots one named kernel; a fallback would be a second boot path of our own). Keeping watch.rs for the PMIC (a second way back beside the group's).

About
: walleye-attend-program-display

Scope
: walleye procedures, tools/walleye-tries pmic

Tracked by
: walleye-procedures-on-step-groups


<a id="2026-11-26-walleye-adb-root-is-the-librarys"></a>
### 2026-11-26-walleye-adb-root-is-the-librarys

Date
: 2026-11-26

Brief
: walleye leaves adb root to the library where a library call comes first (transport, install-rootfs); its own root stays where its own adb calls come first

Decision
: [connections.android] user = root now makes lab-tools 0.53.5 run adb root once per Phone. The transport run and the install-rootfs run no longer ask for root themselves: the phone is on Android (Android::is_up), then the library's read_slot asks adbd for root, and install-rootfs stages the image only after it (the staging push is walleye's own adb call and needs the root the library asked for). Android::is_up_as_root and the_phone_is_on_android_as_root stay for every try whose first reads are walleye's own adb calls with no library Phone before them (flash_boot, rootfs_boot, the rehearsals of install), because adb root of the library is asked only when a library Phone runs. device.toml's schema pin moves to lpoco-lab-v0.53.5 (lpoco-bringup was already 0.53.5).

Why
: lab-tools #456/#457 (lpoco 0.53.5, phone.rs: user = root on adb runs adb root and waits up to 30 s once per Phone); decision 2026-11-26-walleye-android-connection-user-root said walleye's step stays until the library does it. A refusal text of the library is tested only against a stand-in, so the keeper's run is its first live proof.

Rejected
: (a) drop is_up_as_root everywhere: the tries that push or hash over adb before any library call would then run as shell and fail; (b) leave both roots in place: two adb root calls per run, the library's untested live; (c) call the library's phone root from walleye's own steps: a new surface for no gain.

About
: walleye-bootimage

Amends
: 2026-11-26-walleye-android-connection-user-root

Scope
: google-walleye-lab: walleye-builder, walleye-keeper

Tracked by
: walleye-adb-root-from-library


<a id="2026-11-26-walleye-bisect-scripts-retired-series-stay"></a>
### 2026-11-26-walleye-bisect-scripts-retired-series-stay

Date
: 2026-11-26

Brief
: The four dtb-bisect scripts (dtb, fdt, property, taimen-walleye) retire as history; their series files stay as data

Decision
: build-dtb-bisect, build-fdt-bisect, build-property-bisect and build-taimen-walleye are removed (git keeps them); build/series/*.toml and the recorded dtbs stay.

Why
: Nothing live calls them (review, grep); the experiments are finished.

Rejected
: Keeping them until a recipe makes their dtbs: the dtbs are recorded by sha256 and the experiments are over.

About
: walleye-kernel-dts

Research
: walleye-build-scripts-batch-2-retired

Amends
: 2026-11-19-walleye-bisect-by-series

Tracked by
: walleye-retire-build-scripts


<a id="2026-11-26-walleye-ramdisk-on-net-43"></a>
### 2026-11-26-walleye-ramdisk-on-net-43

Date
: 2026-11-26

Brief
: walleye's roof-init ramdisks are built at walleye's own net 43 (172.16.43.1), never surya's 42; the nfc image is rebuilt so

Decision
: build-initramfs.sh phone takes walleye's net from device.toml (shell_address 172.16.43.1), and [images.nfc] is rebuilt at NET=43 with its new sha256. No procedure reads 172.16.42.1.

Why
: The nfc ramdisk (a3d5dd79) came out at NET=42, so walleye would answer on surya's address while device.toml and gadget-up.sh say 43.1 (keeper session log 2026-11-26-2330-how-the-phone-stands). Two phones on one host must not share an address.

Rejected
: Let the procedure read 172.16.42.1: it bends walleye's declared address to a build slip and collides with surya when both are plugged in.

About
: walleye-bootimage

Scope
: walleye-bootimage


<a id="2026-11-26-walleye-nfc-poll-stops-but-does-not-power-down"></a>
### 2026-11-26-walleye-nfc-poll-stops-but-does-not-power-down

Date
: 2026-11-26

Brief
: walleye-nfc-up --poll ends with STOP_POLL only: nfc0 stays powered, so the procedure's i2c and clock reads after the open still see the chip

Decision
: After the poll walleye-nfc-up sends NFC_CMD_STOP_POLL (only when no target came) and no NFC_CMD_DEV_DOWN. The item's note said STOP_POLL and DEV_DOWN; DEV_DOWN is left out. It prints a target found as the event's word only, not its data.

Why
: The procedure reads i2cdetect at 0x28 and ln_bb_clk3 after the open; DEV_DOWN drops VEN and the clock, so 'no ACK' would read as VEN whatever the chip did. The opener already leaves nfc0 up at exit. The phone is rebooted by the way back right after the read.

Rejected
: DEV_DOWN after the poll (the item's note): changes what the reads after it mean. GET_TARGET for protocols and NFCID1: a tag's identifier is the holder's data and the run item only needs found / not found; it can be added when a run wants the protocol.

About
: nfc

Research
: walleye-nfc-poll-in-tool-built

Tracked by
: walleye-nfc-poll-in-tool


<a id="2026-11-26-pon-reasons-read-in-our-image-after-a-control"></a>
### 2026-11-26-pon-reasons-read-in-our-image-after-a-control

Date
: 2026-11-26

Brief
: After a bite read 0xC0..0xCB raw in our image via fastboot (one vol-down+power hold); a no-bite control read comes first; Android getprop is the second reading

Decision
: The procedure reads the PON block 0xC0..0xCB (and 0x08..0x0d) raw, naming 0xC0 PON_REASON1, 0xC2 WARM_RESET_REASON1, 0xC5 POFF_REASON1, 0xC7 PON_OFF_REASON. Where: at the first place that answers without a hand (adb on a warm return: getprop bootreason); else the author does one act, power+volume-down to the bootloader, and the lab fastboot-boots the reader image before Android ever boots. Before any bite, a control read after a known power-off settles what the key press and bootloader leave.

Why
: Vendor driver read whole: offsets are gen2 and PON_OFF_REASON selects which reason register holds the cause; the vendor kernel clears WARM_RESET_REASON at probe, so Android booting first destroys it. A control costs no bite and no risk.

Rejected
: Android-only read after a power press: its kernel eats WARM_RESET_REASON and the key press rewrites PON_REASON1. Reading only 0xC5: misses fault and S3 sequences. A pstore line: our kernel's log is of the run before the bite, not the PMIC's reason after it. Bootloader/PON handover bit (SOFT_RB_SPARE): works only if the closed bootloader reads it, unproven.

About
: walleye-pmic-wdt-v1-image

Research
: walleye-pon-read-after-bite-the-way

Amends
: 2026-11-20-pon-bites-two-images-and-one-ask-before-the-bite

Scope
: walleye keeper, walleye-wdt-pon-bites-procedure

Tracked by
: walleye-wdt-pon-control-read


<a id="2026-11-26-pon-read-is-wdt1-a-plus-one-file"></a>
### 2026-11-26-pon-read-is-wdt1-a-plus-one-file

Date
: 2026-11-26

Brief
: The PON reader image is wdt1-a with /bin/pon-block as one more file of its ramdisk; init-wdt1 and the wdt1 pair stay as they are

Decision
: Image pon-read = wdt1-a (kernel, dtb, command line, init) whose ramdisk holds one more file, build/initramfs-mainline/pon-block, which prints registers 0xC0..0xCB raw from every regmap of debugfs. The control procedure procedures/pon-control-read-on-the-pixel-2.rs boots it with steps::phone_ready after adb reboot -p and the author's one hold, saves the raw lines, and leaves by the declared way back.

Why
: The control counts what a key press and the bootloader leave; the first reader should change nothing else (research walleye-pon-read-image-built: the packing is proven on wdt1-a's own ramdisk byte for byte). The wdt1 pair is the bite images' sha and keeps it.

Rejected
: Adding pon-block to init-wdt1: changes wdt1-a and wdt1-b's ramdisks and their declared sha256 for a try that has run. A new init copy: 300 duplicated lines for one tool. Reading with the older pon-regs only: it reads seven registers (0x54..0x5b, 0xc5), not the block, and never read on this phone.

About
: walleye-pmic-wdt-v1-image

Research
: walleye-pon-read-image-built


<a id="2026-11-26-pon-block-judges-the-subtype-prints-the-type"></a>
### 2026-11-26-pon-block-judges-the-subtype-prints-the-type

Date
: 2026-11-26

Brief
: pon-block proves its regmap by PON_PERPH_SUBTYPE 0x805 (04 or 05) and prints TYPE 0x804 raw, judged by no value

Decision
: /bin/pon-block prints a block only for a regmap whose 0x805 reads 04 or 05 (printed type=VV subtype=VV beside the block); any other or unread subtype prints 'pon-block refused subtype=VV want=04|05 src=[R]'. TYPE 0x804 is read and printed raw. The steps crate's is_a_reading also requires the subtype.

Why
: The only values named in driver source are SUBTYPE's (pm8941-pwrkey.c, qpnp-power-on.c: GEN2 primary 04, secondary 05); no source names a TYPE value, so a check on one would be a stand-in value typed by us (practice: each expected value names its source).

Rejected
: Judging 0x804 against 09 from memory of the SPMI peripheral type: no source read, so it would be a typed stand-in; refusing the block on an unexpected type would also cost the author's one hold for a value nobody can name. Accepting only 04: the secondary PMIC's PON (05) is a PON too.

About
: walleye-pmic-wdt-v1-image

Research
: walleye-pon-subtype-values

Tracked by
: walleye-pon-block-reads-type


<a id="2026-11-26-walleye-ufs-stays-on-the-legacy-freq-table"></a>
### 2026-11-26-walleye-ufs-stays-on-the-legacy-freq-table

Date
: 2026-11-26

Brief
: walleye's UFS stays on the legacy freq-table path; no OPP-table image or patch: with msm8998's clocks an OPP table caps the link at G2

Decision
: Item walleye-ufs-opp-table-image is dropped. msm8998's ufshc keeps freq-table-hz (the legacy path, which trains up to the card's G3). No operating-points-v2 table is proposed upstream for msm8998 from this lane.

Why
: Research walleye-ufs-opp-g3-needs-201mhz: ufs_qcom_freq_to_gear_speed maps only 201.5 MHz unipro to G3; msm8998's top is 150 MHz (G2), so a table of its real clocks gives G1/G2, below today's G3.

Rejected
: (a) a ufs-qcom change mapping 150 MHz to G3 for msm8998: a driver change no research decided, with the PHY's G3 at 150 MHz unmeasured; (b) a G1/G2 table image: it measures a worse gear than the path in use.

About
: walleye-ufs-match-android-z

Research
: walleye-ufs-opp-g3-needs-201mhz

Scope
: the walleye lane and the upstreams lane's ufs candidates


<a id="2026-11-26-walleye-display-dtb-scripts-retired-series-stay"></a>
### 2026-11-26-walleye-display-dtb-scripts-retired-series-stay

Date
: 2026-11-26

Brief
: The seven display dtb scripts and their seven check scripts retire as history; their series files and dtbs stay as data

Decision
: build-display-bisect-dtbs, -dtb-bisect-dtbs, -f3-split-dtbs, -late-l-dtb, -late-l3-dtb, -late-l4-dtb, -late-l5-dtb and their check-*.sh are removed (git keeps them); build/series/display-*.toml stay, their comments say the maker is retired. build-display-late.sh, build-display-any-order-images.sh and build-reboot-bin.sh stay.

Why
: Nothing live calls them; the experiments are finished (the path is the dts mdss reset, decision 2026-11-26-walleye-display-delay-not-the-variable); the check scripts were the only callers kept alive.

Rejected
: Retiring build-reboot-bin.sh now: the declared walleye-reboot has no recipe and image ensure cannot rebuild it; retiring display-late: the any-order script reads its output.

About
: walleye-kernel-dts

Research
: walleye-build-scripts-batch-3-retired

Amends
: 2026-11-19-walleye-bisect-by-series

Tracked by
: walleye-retire-build-scripts


<a id="2026-11-27-walleye-tools-keep-scripts-until-ramdisk-packs-parts"></a>
### 2026-11-27-walleye-tools-keep-scripts-until-ramdisk-packs-parts

Date
: 2026-11-27

Brief
: walleye keeps build-reboot-bin.sh and build-nfc-up-bin.sh until lab-tools packs parts into ramdisks; then nix's bytes are accepted and the images re-proven

Decision
: Option (c) now, (a) later: the two scripts and their [images.*] rows stay. When lab-tools part-ramdisk-packs-parts is released and the attended NFC tag poll and PON control read have run, walleye declares [part_builds.*] with nix's own sha256, packs them by the part ramdisk, and re-proves the nfc and pon-read images (rebuild equal, UFS-off gate, one no-tag poll run).

Why
: Research walleye-part-builds-nix-bytes-differ: nix's builds differ from the scripts' (other toolchain), and the ramdisk cannot take a part yet, so switching now gains nothing and would change the binaries in the two images the author's attended runs are about to use.

Rejected
: (a) now: re-proves images just before attended runs, with no ramdisk packing to use the parts; (b) a toolchain matching the old script's from lab-tools: pins a hand toolchain instead of the reproducible nix one.

About
: walleye-retire-build-scripts

Research
: walleye-part-builds-nix-bytes-differ

Scope
: the walleye lane

Tracked by
: walleye-part-builds-reboot-nfc-up


<a id="2026-11-27-s2-type-topic-stacks-on-the-reset-type-patch"></a>
### 2026-11-27-s2-type-topic-stacks-on-the-reset-type-patch

Date
: 2026-11-27

Brief
: The S2-type patch is topic/pmic-wdt-s2-type: v7.3, the series' reset-type patch, then the property patch

Decision
: topic/pmic-wdt-s2-type is branched from v7.3 and carries two commits: the cherry-picked 'Set the reset type with S2 disabled, and check it' (it adds pm8916_wdt_set_reset_type, which the property patch changes) and 'Take the S2 reset type from qcom,s2-type'. The property is read by one helper that keeps hard when the property is absent (-EINVAL) and fails the probe on any other read error or an unknown type, and logs the chosen type at debug level: this is review blocker 3 of the old branch. Blockers 1 and 2 (look_for text, the_host_lost_the_phone after the bite) and the smaller fixes belong to the procedure, slice 4 (walleye-wdt-pon-bites-procedure).

Why
: The kernel's branch rule wants one series on a mainline tag, never a .patch file; the property patch cannot apply on v7.3 alone because set_reset_type is not there. Fixing the read result in the patch is what makes a warm bite never run as hard unnoticed.

Rejected
: Bringing the old .patch file back (the branch rule forbids it); porting the whole old branch (538 commits behind, its home tools/walleye-tries is gone); branching on topic/pmic-wdt-wake-in-suspend (not a mainline tag, and it would carry the gen2 and wake series along); a dev_dbg line alone, requiring it in the test (a log line can be missing for other reasons, the probe failing is stronger); the binding patch in this commit (its own patch, with dt_binding_check, a later item)

About
: walleye-pmic-wdt-v1-image


<a id="2026-11-27-s2-type-topic-restacked-on-the-wake-topic"></a>
### 2026-11-27-s2-type-topic-restacked-on-the-wake-topic

Date
: 2026-11-27

Brief
: topic/pmic-wdt-s2-type is restacked on topic/pmic-wdt-wake-in-suspend: the property patch alone, so the two merge in a list

Decision
: topic/pmic-wdt-s2-type is now one commit, 'Take the S2 reset type from qcom,s2-type', on the tip of topic/pmic-wdt-wake-in-suspend (52c1efae), which already carries the series' reset-type patch (537cf912). Its old tip a6628ef0 (v7.3, reset-type cherry-pick, property) stays as the tag pre-restack/2026-11-27/pmic-wdt-s2-type. The list ufs-off-wdt2 merges the two (tag int/walleye/ufs-off-wdt2/v7.3/1, tree equal to the topic's tip tree). The property patch's own code is unchanged (cherry-pick applied clean).

Why
: lpoco-bringup kernel assemble stopped on a conflict in pm8916_wdt.c: both topics add pm8916_wdt_set_reset_type from v7.3 and the property patch changes it, so git cannot take both as one change. The reset-type patch is already in the wake topic, so the duplicate commit had no reason to be in the property topic.

Rejected
: Keeping the topic on v7.3 with its copy of the reset-type patch (the list cannot merge it); putting the property patch into topic/pmic-wdt-wake-in-suspend (a different series: its gen2 and wake patches are held as an RFC, send-back drafts from its subjects); a list of s2-type alone (it lacks the gen2 PON support and the wake patches of the shipped ufs-off kernel); resolving the conflict by hand in the assemble worktree (a tag must be a merge of named branches, never edited)

About
: walleye-pmic-wdt-v1-image

Amends
: 2026-11-27-s2-type-topic-stacks-on-the-reset-type-patch

Tracked by
: walleye-wdt2-images-from-tag


<a id="2026-11-27-walleye-modem-rmtfs-region-not-known-yet"></a>
### 2026-11-27-walleye-modem-rmtfs-region-not-known-yet

Date
: 2026-11-27

Brief
: The modem variant keeps mainline's rmtfs_mem (0x88f00000): the phone's running fdt names no rmtfs region, so its place is shown by the try, not guessed

Decision
: dt/msm8998-google-walleye-modem.dts changes only remoteproc_mss. rmtfs_mem, mdata_mem stay as msm8998.dtsi has them, the check judges their kind and size but not the rmtfs address, and the first try reads whether rmtfs and the modem come up.

Why
: tests/fixtures/phone-text/walleye-running-fdt-memory.cap lists the phone's reserved regions (modem_region, pil_mba_region and others) and no rmtfs one; 0x88f00000 lies right after removed_regions@85800000 and inside no phone region. Nothing read so far says where the stock system puts it.

Rejected
: Moving rmtfs_mem to a guessed address (a guess wearing a source's clothes); dropping rmtfs_mem (the userspace rmtfs needs /dev/qcom_rmtfs_mem1); reading the dtbo for it first (a research of its own, queued by the try's outcome, not a blocker for one read-only boot)

About
: walleye-modem-mss-proof

Tracked by
: walleye-modem-mss-image


<a id="2026-11-27-walleye-modem-image-stays-out-of-the-store"></a>
### 2026-11-27-walleye-modem-image-stays-out-of-the-store

Date
: 2026-11-27

Brief
: The modem image has no recipe and never enters the Nix store or the binary cache: its ramdisk holds the phone's modemst1, modemst2, fsg and fsc

Decision
: [images.modem] is a path and a sha256 only, built by build/build-modem-ramdisk.sh and build/build-modem-image.sh into ~/Projects/walleye-build/images-modem (mode 700), as [images.z20] is; the firmware tar sits beside it. The kernel is the one declared, rebuilt in the sandbox ([kernel_builds.walleye-ufs-off-modem]); the dtb has no private content.

Why
: A store path is readable by every user of the machine and a cache is copied about; modemst1/2 are the modem's own NV storage (calibration, identity numbers) and the brief of the item says they stay in ~/lab-material, never git. The slpi and nfc ramdisks went through the seed because they hold firmware only.

Rejected
: A recipe with the ramdisk as a seeded part: the store would hold the partitions. The ramdisk built in the sandbox from material: the sandbox has no reach into ~/lab-material by design.

About
: walleye-modem-mss-proof

Tracked by
: walleye-modem-mss-image


<a id="2026-11-27-walleye-modem-firmware-is-pushed-not-packed"></a>
### 2026-11-27-walleye-modem-firmware-is-pushed-not-packed

Date
: 2026-11-27

Brief
: The modem image does not carry the modem firmware: the 61 MB set goes into RAM over the USB network (firmware-recv, one tar), because kernel plus ramdisk would not fit the 32 MiB boot image

Decision
: The ramdisk of image modem holds the tools (rmtfs, qrtr-ns, qrtr-lookup, tqftpserv), the slpi init, modem-up, firmware-recv and the four storage copies; the firmware set (mba.mbn, modem.mdt, b00-b27 less b15 and b19, qdsp6m.qdb, modemr.jsn) is a tar built beside it (build/build-modem-ramdisk.sh) that the host pushes: firmware-recv on the phone, nc to 172.16.43.1:9000, then modem-up, which starts nothing unless mba.mbn, modem.mdt and the tar's own SHA256SUMS are whole. b15 and b19 are not in the partition: the mdt's program headers 15 and 19 have file size 0, so the loader reads no file for them (tests/host/modem-firmware.sh, selftested).

Why
: Measured on the lab: the firmware set is 61.5 MB raw and 28.7 MiB at xz -9e (34.3 MiB at the ramdisk's preset), the kernel Image.gz 14.4 MiB, the boot partition 32 MiB (device.toml [boot] partition_size; /proc/partitions sda9 32768 KiB), so about 17 MiB are left for a ramdisk. lpoco-bringup's AVB footer refuses an image over the partition size (bringup/src/avb.rs add_footer). Over that size the image could not be flashed or made by the lab tools, and whether the bootloader's fastboot boot takes it is not known.

Rejected
: A boot image over 32 MiB with a larger partition_size in the footer: the lab tools refuse it, nobody has shown the bootloader takes it, and it is a change to a tool another session owns. Dropping segments: the mba loads all of them. Compressing harder: xz -9e leaves 28.7 MiB against 17. Starting the modem at boot (auto-start in init): the 180 s watchdog window and an unread firmware state; the keeper's procedure starts it once.

About
: walleye-modem-mss-proof

Scope
: walleye builder, walleye keeper, the modem try

Tracked by
: walleye-modem-mss-image


<a id="2026-11-27-walleye-calls-signalling-first-audio-last"></a>
### 2026-11-27-walleye-calls-signalling-first-audio-last

Date
: 2026-11-27

Brief
: Calls on walleye: ModemManager over qrtr first (IMEI, SIM, registration, a call without audio), q6voice audio last, after the ADSP tone path

Decision
: Take vector A: read QMI over qrtr (qmicli, read only), then ModemManager, then SIM, registration and SMS, then call signalling with a dial and hang-up, and only then in-call audio by porting the q6voice series on top of a working ADSP audio path. First step, which settles the biggest unknown: a read-only qmicli over qrtr DMS get-ids (IMEI) and the service list on the existing modem image.

Why
: Each step is userspace on mainline, proven by a check, and cheap on the phone (the modem image already boots, 21 of 21 steps). The biggest unknown (does the QMI set answer on this phone) is settled by one read. Audio is the only kernel work, depends on the unproven tone path, and has no mainline code to wait for.

Rejected
: B port q6voice first: no call to hear, tone path unproven, 25-40 h blind. C oFono plus q6voiced: ModemManager is the shell default (Phosh, Plasma Mobile); q6voiced still serves as the audio opener under A. D Android RIL/libhybris: proprietary, against mainline-first. E wait for OnePlus 5 fixes: nobody is on it, and the first steps need no fix. Data over IPA: out of this decision (MM issue 386, unstable on OnePlus 5); its own item later.

About
: modem-calls

Research
: walleye-modem-to-calls-how-it-stands

Scope
: walleye keeper, walleye builder


<a id="2026-11-27-walleye-qmicli-names-the-node-with-d-not-p"></a>
### 2026-11-27-walleye-qmicli-names-the-node-with-d-not-p

Date
: 2026-11-27

Brief
: qmicli asks the modem with -d qrtr://0 (the item's -p is libqmi's proxy flag); ids kept only in lab-material

Decision
: The modem boot runs 'timeout 15 qmicli -d qrtr://0 --dms-get-ids' after the read; the answer holds the IMEI, so it is saved only as qmi-ids.txt in the run's folder under ~/lab-material and the step prints only its shape (answered, error, none; lines), never a value.

Why
: libqmi 1.38 src/qmicli/qmicli.c: -d/--device takes 'device path or QRTR URI (e.g. qrtr://0)', -p/--device-open-proxy is a flag with no value that asks for qmi-proxy, which does not run here; qmicli-dms.c dms-get-ids prints the IMEI.

Rejected
: -p qrtr://0 as the item's text had it (a proxy flag: qmicli would fail on the URI as a stray argument); redacting the IMEI in a kept log (a redaction is a second place for a mistake: no copy outside lab-material is made at all); a stripped or dynamic qmicli (glib static from nix with musl links fully static and rebuilds equal at 12 MB, 2.7 MB xz, the image keeps its headroom).

About
: modem-calls

Research
: walleye-modem-to-calls-how-it-stands

Tracked by
: walleye-modem-qmicli-in-image


<a id="2026-11-27-walleye-mm-runs-in-a-pushed-alpine-rootfs"></a>
### 2026-11-27-walleye-mm-runs-in-a-pushed-alpine-rootfs

Date
: 2026-11-27

Brief
: ModemManager on walleye runs in an Alpine aarch64 rootfs pushed into RAM over USB and chrooted, like the firmware: nothing flashed

Decision
: Build an Alpine edge aarch64 rootfs tarball on the host (apk-tools-static --root --arch aarch64 --no-scripts: modemmanager, libmm-glib, libqmi, libqrtr-glib, dbus, eudev, busybox), keep it in ~/Projects/walleye-build/images-modem beside the firmware tar, push it with firmware-recv, unpack to tmpfs and run dbus and ModemManager in a chroot with /proc /sys /dev /lib/firmware and /rmtfs bind-mounted; the first try settles udev and polkit.

Why
: The boot image has only about 10 MB free; the pushed firmware proves the way to carry more; the packages are the ones postmarketOS runs on the same SoC; no flash, no gate change.

Rejected
: Static ModemManager in the ramdisk (nix pkgsStatic): static glib, gio and gudev unproven and it eats the 10 MB headroom - the fallback if the chroot fails. Rootfs on UFS or the card: refused by the UFS-off gate. ModemManager on the host over a qrtr tunnel: not the product, no mainline qrtr-over-IP in the image. qmicli only: no voice-call state machine, mmcli is what the next items need.

About
: modem-calls

Research
: walleye-modem-mm-runs-where-research

Scope
: walleye builder, walleye keeper

Tracked by
: walleye-modem-mm-rootfs-build


<a id="2026-11-27-walleye-mm-rootfs-built-by-nix"></a>
### 2026-11-27-walleye-mm-rootfs-built-by-nix

Date
: 2026-11-27

Brief
: The pushed ModemManager rootfs is built by nix (the closure of ModemManager, dbus, libqmi with QRTR) beside build/modem-tools.nix; Alpine edge by apk is the fallback

Decision
: Keep the vector (a rootfs pushed into RAM, a chroot, nothing flashed). Its source changes: a nix expression builds the aarch64 closure of ModemManager (polkit off, udev from libudev-zero or eudev as nix gives), dbus, mmcli and qmicli with QRTR, packed as a tar with a recorded sha256 that rebuilds equal. If nix cannot give a working closure, the Alpine way stands, pinned to a release branch (not edge) with each package's checksum recorded.

Why
: Edge removes old package versions, so pinned edge versions stop being fetchable and the tar stops being rebuildable; the lab already builds the modem tools reproducibly with nix (build/modem-tools.nix, research walleye-rmtfs-static-nix-ok) and is retiring hand build scripts (walleye-retire-build-scripts); nix also sets -Dpolkit=no directly, the research's own fallback.

Rejected
: Alpine edge by a new build-modem-rootfs.sh as first choice: not rebuildable later, and a new hand script.

About
: modem-calls

Amends
: 2026-11-27-walleye-mm-runs-in-a-pushed-alpine-rootfs

Scope
: the walleye lane's modem rootfs

Tracked by
: walleye-modem-mm-rootfs-build


<a id="2026-11-27-modem-nix-builds-pin-one-nixpkgs"></a>
### 2026-11-27-modem-nix-builds-pin-one-nixpkgs

Date
: 2026-11-27

Brief
: The modem nix builds take nixpkgs from build/nixpkgs-pin.nix: one fetchTarball with its narHash, not the registry

Decision
: build/modem-tools.nix and build/modem-mm-rootfs.nix import build/nixpkgs-pin.nix (releases.nixos.org tarball of rev 619c39f6eac5, nixpkgs-26.11pre1126808, narHash sha256-3Xq+XlDu5l+UJ0cc+Jigs84+tz7Qu92NgXVHgJwC52M=). No flakes, no --impure needed. Moving the pin means changing url and sha256 together and re-recording every hash that moves.

Why
: builtins.getFlake nixpkgs follows the registry, so a recorded sha256 held for one revision only. Rebuilt from the pin 2026-11-27: the rootfs tar (70d239a9...) and rmtfs, qrtr-ns, qrtr-lookup, tqftpserv and qmicli all equal their records.

Rejected
: The lab's flake input: the lab has no flake.nix, and a flake would add a lock file to keep for two expressions. builtins.getFlake with a github: rev: a different tarball than the registry's, so a different narHash and a rebuild of nothing proven.

About
: modem-calls

Tracked by
: walleye-nix-pin-nixpkgs


<a id="2026-11-27-walleye-mm-dbus-starts-from-the-store-config"></a>
### 2026-11-27-walleye-mm-dbus-starts-from-the-store-config

Date
: 2026-11-27

Brief
: mm-up starts dbus-daemon with --config-file to the env's share/dbus-1/system.conf; the tar carries passwd, group and the policy, not a copy of the config in /etc

Decision
: dbus in the nix rootfs reads its bus config from the store through mm-up's --config-file=/env/share/dbus-1/system.conf; ModemManager's policy comes in the same merged system.d; /etc/passwd and /etc/group (root, messagebus) are in the tar; /etc/machine-id is made by dbus-uuidgen at mm-up.

Why
: run 2's dbus.log: Failed to open /etc/dbus-1/system.conf; the daemon's compiled default is that path and share/dbus-1/system.conf includes it as a legacy file, so a link there includes itself.

Rejected
: A copy or link of the config at /etc/dbus-1/system.conf (self-include, a second copy of the policy); a fixed machine-id in the tar (one id on every phone).

About
: modem-calls

Research
: walleye-modem-mm-first-try-run-2-dbus-no-config

Tracked by
: walleye-modem-mm-rootfs-dbus-config


<a id="2026-11-27-walleye-modem-boot-way-back-measures"></a>
### 2026-11-27-walleye-modem-boot-way-back-measures

Date
: 2026-11-27

Brief
: The modem boot ends in a way back that measures: way back, then card, boot chain and flags against before

Decision
: RootfsBoot::way_back_measured (the shared lab way back, then the_post_run_is_measured, nothing when the phone did not return) is the modem boot's way back, in place of the rehearsal's way back that only returned the phone.

Why
: Run 3 stopped at mm-up after the boot: the phone came back, but the parent's way back (rehearsal_way_back) never read the card, boot chain and flags, so 'the phone is as it was' was not said (coordinator 2026-11-27). The measure already existed in RootfsBoot::way_back.

Rejected
: Using RootfsBoot::way_back whole: it waits device_wait seconds for ssh first, and the modem image has a telnet shell, no ssh. Measuring inside mm-up's step: a stop ends the child, nothing after it runs.

About
: modem-calls

Research
: walleye-modem-mm-first-try-run-3-dbus-system-and-config-file


<a id="2026-11-27-walleye-net-port-from-mainline-ipa"></a>
### 2026-11-27-walleye-net-port-from-mainline-ipa

Date
: 2026-11-27

Brief
: The modem's net port for ModemManager comes from mainline ipa (msm8998-ipa) with a DT node in the modem test kernel; ModemManager no-net-port patch is the fallback

Decision
: Vector A: add an msm8998 ipa node (values from the wahoo GPL dtsi, checked against the OnePlus 5 patch) and CONFIG_QCOM_IPA to the modem test kernel, host-built first; the phone try is the keeper's. B is the fallback only if ipa probe stops on the phone for a reason we cannot fix.

Why
: A is how the only mainline MSM8998 phone gets MM to list its modem (pmaports MR 3531), uses the driver already in v7.3, and gives the real data path later; the OnePlus ipa stability warning is the unknown the first phone try settles, at the lowest risk (nothing flashed, RAM boot).

Rejected
: B patch ModemManager: works for calls/SMS only, carries a fork, data never works; kept as fallback. C dummy netdev: no real data path and MM groups by physdev, unlikely to work over qrtr, proves nothing about the phone.

About
: modem-calls

Research
: walleye-modem-net-port-how-it-stands

Tracked by
: walleye-modem-net-port-ipa-node


<a id="2026-11-27-walleye-ipa-node-ap-loads-no-interconnects"></a>
### 2026-11-27-walleye-ipa-node-ap-loads-no-interconnects

Date
: 2026-11-27

Brief
: The walleye modem dts has the msm8998 ipa node with the AP loading ipa_fws (gsi-loader self) and no interconnects; the provider is its own item

Decision
: dt/msm8998-google-walleye-modem.dts carries ipa@1e40000 (qcom,msm8998-ipa), qcom,gsi-loader self, memory-region the phone's ipa_gpu_mem block, firmware-name qcom/msm8998/google/walleye/ipa_fws.mdt, the ipa smp2p entries; build/walleye-modem.config sets CONFIG_QCOM_IPA=y. No interconnects property until an msm8998 provider exists (item walleye-msm8998-interconnect-provider).

Why
: The phone's vendor firmware holds ipa_fws.mdt and wahoo's dtsi loads it through Trust Zone (pas-id 0xF); the OnePlus 5 node has the AP load it; the driver takes NULL interconnect paths when the property is absent, so the first host-built try is not blocked; dtbs_check names only that one missing property.

Rejected
: gsi-loader modem: no source says the modem loads it on this phone. Carrying the fork's interconnect driver in this item: a driver series (six NoC providers) is a separate change with its own proof. A made-up interconnects line: it would name a provider that does not exist.

About
: modem-calls

Research
: walleye-modem-ipa-node-values

Tracked by
: walleye-modem-net-port-ipa-node


<a id="2026-11-27-walleye-mm-up-starts-udevd-for-the-candidate-tags"></a>
### 2026-11-27-walleye-mm-up-starts-udevd-for-the-candidate-tags

Date
: 2026-11-27

Brief
: mm-up starts udevd in the chroot and replays the devices before ModemManager: the candidate tags of a net port exist only from udev's rules

Decision
: mm-up links /etc/udev/rules.d to the env's lib/udev/rules.d, starts udevd after dbus, runs udevadm trigger --action=add and settle, then starts ModemManager. The rootfs tar is unchanged.

Why
: ModemManager 1.24.2 tags a port ID_MM_CANDIDATE only from udev (80-mm-candidate.rules, 77-mm-qcom-soc.rules); run 7 had none, and said 'not candidate'.

Rejected
: A tagged fake udev database written by hand (ID_MM_* files in /run/udev/data): tied to ModemManager's rule text, wrong the day a rule changes. Patching ModemManager to skip the tag: a fork where running its own rules is enough. Rebuilding the tar to put a rules link in /etc: the link is made by mm-up, so the recorded tar keeps its sha.

About
: modem-calls

Research
: walleye-modem-mm-candidate-needs-udev

Tracked by
: walleye-modem-mm-net-port-candidate


<a id="2026-11-27-walleye-mm-up-replays-by-uevent-writes"></a>
### 2026-11-27-walleye-mm-up-replays-by-uevent-writes

Date
: 2026-11-27

Brief
: mm-up replays the devices by writing add to the uevent files of the classes ModemManager reads, and waits for ID_MM_CANDIDATE in udev's database

Decision
: mm-up (outside the chroot, udevd running) writes add to /sys/class/{net,tty,usbmisc,wwan,rpmsg}/*/uevent, then waits up to MM_UDEV_WAIT s for ID_MM_CANDIDATE in the chroot's /run/udev/data; a timeout is said and ModemManager starts anyway. udevadm trigger and settle are not called.

Why
: Run 8 (research walleye-modem-mm-first-try-run-8-udev-trigger-refused-in-chroot): the chroot's udevadm prints 'Running in chroot, ignoring request.' for both, so rmnet_ipa0, made before udevd, stayed 'not candidate'. A uevent write is what trigger does.

Rejected
: Starting udevd before modem-up binds ipa: moves the order of modem-up, a proven script, for a thing a replay does without. A ModemManager patch to take the port without the tag: carries a fork of a package (decision 2026-11-27-walleye-mm-up-starts-udevd-for-the-candidate-tags). A hand-made udev database: it would state the answer the rules are there to give.

About
: modem-calls

Research
: walleye-modem-mm-first-try-run-8-udev-trigger-refused-in-chroot

Amends
: 2026-11-27-walleye-mm-up-starts-udevd-for-the-candidate-tags

Tracked by
: walleye-modem-mm-udev-replay-by-uevent


<a id="2026-11-27-walleye-modem-image-ends-by-sysrq-b-with-ipa"></a>
### 2026-11-27-walleye-modem-image-ends-by-sysrq-b-with-ipa

Date
: 2026-11-27

Brief
: The modem image ends its 180 s window with sync and sysrq b (no device_shutdown) when ipa is bound; back_wait stays 240 s; the hang is settled by a measured unbind

Decision
: 1) back_wait and the way back's legs are not changed. 2) The modem image's petter ends with 'sync; echo b > /proc/sysrq-trigger' (reboot -f only as the fallback after it) so a bound ipa cannot hold the reboot. 3) In the same image a later keeper try writes the ipa unbind with timestamps to learn whether ipa_remove returns; its answer decides whether the real fix is in the kernel (ipa shutdown path) or only in the image.

Why
: Measured: image gone 180 s after up in every non-IPA run, 484 s after read in all three IPA runs, the moment sysrq b is sent; reboot -f never ended with ipa bound. Source: ipa .shutdown = ipa_remove. A longer wait would only hide a hang the phone never leaves by itself.

Rejected
: Raising back_wait: the phone does not come back by itself inside any wait, only sysrq ends it. Dropping ipa from the modem kernel: ipa is the net port ModemManager needs (decision 2026-11-27-walleye-net-port-from-mainline-ipa). Patching ipa's .shutdown in the kernel first: the hang is read from source, not counted; the unbind measure comes first. Putting sysrq b first in the lab's shared way back: it serves every image and belongs to lab-tools after this is counted once.

About
: modem-calls

Research
: walleye-modem-way-back-slow-read-reboot-f-hangs-with-ipa


<a id="2026-11-27-walleye-modem-stock-android-reference-no-sim-goal"></a>
### 2026-11-27-walleye-modem-stock-android-reference-no-sim-goal

Date
: 2026-11-27

Brief
: walleye's modem work takes stock Android as its clean-room reference, never LineageOS's modem stack; with no SIM in the phone the goal stops at what works without one

Decision
: (1) Modem research reads stock Android - its dtb, vendor configs and logs - as the reference; LineageOS's modem stack is not used as one. (2) The phone has no SIM, so the modem goal for now is: modem up, QMI answers, ModemManager lists the modem, and the no-SIM state reported. Calls, SMS and data proofs wait for a SIM and are shown as not known yet.

Why
: The author, 2026-11-27 (relayed by the Top Coordinator): 'for clean room, i think its better to look at stock android, as on lineageos on walleye the sim cellmodem was working unstably. (walleye currently has no sim installed, just so you know.)'

Rejected
: LineageOS's modem configuration as a reference: the author saw its cell modem work unstably on walleye.

About
: modem-calls

Amends
: 2026-11-27-walleye-calls-signalling-first-audio-last

Scope
: the walleye lane's modem work and its research leads


<a id="2026-11-28-walleye-modem-push-the-rootfs-compressed"></a>
### 2026-11-28-walleye-modem-push-the-rootfs-compressed

Date
: 2026-11-27

Brief
: The modem boot fits its window by pushing the rootfs compressed, not by cutting the mmcli ask; a longer window only if that still does not fit

Decision
: 1) The ModemManager rootfs is pushed compressed (gzip or xz, whichever busybox in the modem ramdisk unpacks and gives the smaller measured size), built by nix beside the plain tar, its sha256 recorded and rebuilt equal; rootfs-recv unpacks it; the push time is computed from the compressed size. 2) Every guard then counts the ask at its real bound (45 s). 3) Only if firmware + compressed push + mm-up + 45 s ask + read still exceed INIT_WINDOW_S (180) is the window raised, with the way back's wait re-derived and said in the PR.

Why
: PR 1334: counting the 45 s ask needs 182 s of a 180 s window; the push of the 194,375,680-byte tar at 2.4 MB/s is 81 s, the largest share; a nix closure compresses well, and a smaller push shortens every modem run.

Rejected
: Cutting the ask below ~43 s minus elapsed: it cuts the window of the question the run exists to answer. Raising the window first: it lengthens every run and moves the way back's timing, without removing the push's cost.

About
: modem-calls

Scope
: the walleye modem boot

Tracked by
: walleye-modem-guards-count-the-ask


<a id="2026-11-28-walleye-nfc-tag-poll-waits-no-tag"></a>
### 2026-11-28-walleye-nfc-tag-poll-waits-no-tag

Date
: 2026-11-28

Brief
: walleye's NFC tag poll waits: the lab has no NFC tag; its later form is surya and walleye talking over NFC peer-to-peer, not now

Decision
: walleye-nfc-nxp-nci-node's tag poll stays parked with no new NFC work. When NFC is taken up again, its proof is surya and walleye exchanging over NFC (peer-to-peer), not a tag.

Why
: The author, 2026-11-28 (relayed by the Top Coordinator): 'i dont have anything with nfc at the moment. i think later on we can use surya to communicate with walleye over nfc, but not now to not spread our efforts thin'

Rejected
: Buying or borrowing a tag now, or starting the peer-to-peer work now: the author asked not to spread the efforts thin.

About
: nfc

Scope
: the walleye lane's NFC work

Tracked by
: walleye-nfc-nxp-nci-node


<a id="2026-11-28-walleye-osfact-skeleton-proven-parts-grow-it"></a>
### 2026-11-28-walleye-osfact-skeleton-proven-parts-grow-it

Date
: 2026-11-28

Brief
: walleye's osfact image is a proven walking skeleton (run 4); the modem and NFC grow the same image as their own items

Decision
: walleye-osfact-image-installs is done on run 4 (PR 1392): the osfact 0.3.0 Alpine image boots from RAM by its one command, the root is pushed, checked and entered (/sbin/init), touch is present, and the declared way back returns Android slot b with nothing flashed. Its proof's modem and NFC checks move to walleye-osfact-image-modem and walleye-osfact-image-nfc, each growing the same image.

Why
: The author's walking-skeleton order (osfact first; lab-tools decision 2026-11-28-osfact-is-first-released-with-the-walking): the skeleton is the boot, the enter and the way back; parts follow on it rather than holding it open.

Rejected
: Keeping the install item open until the modem and NFC are in the image: it would hold the skeleton's proof, and lab-tools' osfact-walleye-alpine-skeleton, on parts the skeleton does not need.

About
: walleye-bootimage

Scope
: the walleye lane's osfact image

Tracked by
: walleye-osfact-image-modem


<a id="2026-11-28-walleye-iommu-stays-on-per-device-fix"></a>
### 2026-11-28-walleye-iommu-stays-on-per-device-fix

Date
: 2026-11-28

Brief
: walleye keeps the SMMU on: iommu.passthrough=1 was a bring-up shortcut and goes away; the display gets the upstream per-device answer for msm8998

Decision
: The display part does not declare iommu.passthrough=1. walleye-iommu-how-android-and-mainline-map-display-and-modem picks the upstream per-device answer for msm8998 (the qcom SMMU identity-domain client list for MDSS, reserved-memory iommu-addresses for the bootloader framebuffer, or the splash handover of decision 2026-11-19-walleye-display-early-load-splash-handover), cited from upstream sources and stock Android's dtb; the display part declares that. walleye-modem-image-iommu-passthrough and walleye-modem-ipa-under-iommu-passthrough are dropped, superseded by the per-device fix.

Why
: The author, 2026-11-28 (relayed by the Top): 'stock android has that protection on, mainline kernel has that protection on, why the fuck we need to toggle it off in the first place ?'

Rejected
: A global iommu.passthrough=1 in the image: it turns off a protection both stock Android and mainline keep on, and forces every part (the modem's IPA too) to be re-proven under it.

About
: walleye-display-s6e3fa5

Amends
: 2026-11-19-walleye-display-iommu-reading

Scope
: the walleye lane's display and its osfact image

Tracked by
: walleye-iommu-how-android-and-mainline-map-display-and-modem


<a id="2026-11-28-walleye-display-smmu-on-reset-first"></a>
### 2026-11-28-walleye-display-smmu-on-reset-first

Date
: 2026-11-28

Brief
: SMMU stays on: the MDSS reset (B-r5) is tried without iommu.passthrough first; stock Android's map-before-attach is the fallback

Decision
: Chosen: the display part declares resets = <&mmcc MDSS_BCR> on mdss (already decided 2026-11-20) and no iommu.passthrough. First step: B-r5's image with the board's own command line, one RAM try (backlog walleye-display-reset-smmu-on-image, -try), proof display-boot-clean. Fallback, only if it fails: stock Android's step, mapping the reserved splash region iova=phys in msm's own domain before attach (walleye-display-map-splash-before-attach), after the real region is read (walleye-display-splash-region-real-address). The modem's IPA is its own item (walleye-modem-ipa-dts-under-smmu).

Why
: Stock Android keeps the SMMU on and never lets the live scan-out fault: it maps the splash before attaching. The reset removes the scan-out, so nothing reads the splash when msm attaches, at the cost of one property already upstream-shaped (msm_mdss_reset); B-r5 measured 0 faults. The only open point is whether that run had passthrough, one try settles it.

Rejected
: Adding qcom,msm8998-mdss to the identity client list: sets the default domain only, msm allocates its own paging domain, faults stay. reserved-memory iommu-addresses alone: applied to default domains only. simple-framebuffer on the splash (OnePlus way): never loads msm, no panel control. iommu.passthrough=1: the author's decision 2026-11-28-walleye-iommu-stays-on-per-device-fix. Stock's map-before-attach first: needs a new msm patch and the unread region address, dearer than a property that already measured clean.

About
: walleye-display-s6e3fa5

Research
: walleye-iommu-stock-android-maps-splash-before-attach

Amends
: 2026-11-28-walleye-iommu-stays-on-per-device-fix

Tracked by
: walleye-display-reset-smmu-on-try


<a id="2026-11-28-walleye-display-try-needs-its-console-first"></a>
### 2026-11-28-walleye-display-try-needs-its-console-first

Date
: 2026-11-28

Brief
: Before another SMMU-on display try, the image's console must survive a failed boot in a ramoops stock Android reads

Decision
: No retry and no fallback try yet. B-r5-smmu (and every display try image after it) gets a ramoops node matching stock Android's pstore (address, size, record and console sizes, ecc), so the way back's console-ramoops read (2026-11-24) shows the mainline boot's last lines. Then the same try runs again; the fallback (map splash before attach) waits on what that console says.

Why
: Run 1 (PR 1418) left fastboot and never put its gadget on the bus, and pstore held only Android's own later boot, with an oops in persistent_ram_save_old at 17.9 s - a sign the region held something Android could not read. A try failing for a reason no log shows is not retried blind.

Rejected
: Retrying the same image: the same blind stop. Going straight to the map-splash-before-attach fallback: it changes the kernel without knowing why the boot died.

About
: walleye-display-s6e3fa5

Scope
: the walleye lane's display tries

Tracked by
: walleye-display-image-console-in-ramoops


<a id="2026-11-28-walleye-display-identity-client-list-first"></a>
### 2026-11-28-walleye-display-identity-client-list-first

Date
: 2026-11-28

Brief
: Add qcom,msm8998-mdss to the arm-smmu-qcom identity client list (with B-r5's reset) as the next SMMU-on try; map-before-attach only if it fails

Decision
: Next SMMU-on display try: B-r5-smmu plus one kernel line adding qcom,msm8998-mdss to qcom_smmu_client_of_match, run from RAM by the keeper. If the console passes 'Adding to iommu group 0' and the display stays clean (smmu_faults 0, rcg 0, dsi_110 0), send the line to iommu/linux-arm-msm as a mainline-sized patch (precedent sdm845, sdm670). If a fault window between identity and msm's attach remains, then and only then do stock's way: msm_iommu_new maps the splash 1:1 after attach, from a reserved-memory iommu-addresses node once the framebuffer address is measured.

Why
: It acts at the place the death is (default-domain attach before the reset), is one line, has two upstream precedents, touches only the display SMMU, and one RAM try settles it. Nothing on the phone changes in the research.

Rejected
: Map-before-attach in msm (stock's way): too late for the death, which precedes msm's domain, and likely impossible before attach on arm-smmu; kept as the fallback. reserved-memory iommu-addresses alone: reaches default domains only and needs the unknown framebuffer address. iommu.passthrough=1: known clean but turns the SMMU off for every device, which the modem and IPA work should not rest on. Leaving it to the reset alone: run 2 died before the reset could run.

About
: walleye-display-s6e3fa5

Research
: walleye-display-splash-identity-default-domain-before-reset

Scope
: walleye keeper, kernel tree


<a id="2026-11-28-walleye-display-identity-image-old-kernel-config"></a>
### 2026-11-28-walleye-display-identity-image-old-kernel-config

Date
: 2026-11-28

Brief
: The identity-client image's kernel keeps the config of the display kernel it replaces; its ramdisk takes the new kernel's modules

Decision
: B-r5-smmu-id is built from the display-smmu-id list with the config fragments of lab commit e121ca26 (the day of the old kernel), so its .config equals the old one and the only change is the one arm-smmu-qcom line; the 13 display modules and depmod files in its ramdisk are the new build's (module version strings must match the kernel), the rest of the ramdisk, the dtb and the command line are B-r5-smmu's.

Why
: A try that changes one thing: today's walleye.config builds QRTR, PAS and SYSMON in, which would change the boot's early path and mix a second change into the SMMU try. The old config is reproduced line for line, and the ramdisk method is proved on the old modules (cpio byte-equal).

Rejected
: Today's fragments: a second change in the same try. A Nix [kernel_builds] row: it builds Image.gz only, no modules, and the ramdisk needs them at the same version. Old modules in the ramdisk: insmod refuses a version mismatch. Editing build/walleye.config back: other images (SLPI, modem) rest on it.

About
: walleye-display-s6e3fa5

Research
: walleye-display-identity-client-list-image-built

Scope
: walleye builder, display images


<a id="2026-11-28-walleye-osfact-parts-join-in-one-build-and-run"></a>
### 2026-11-28-walleye-osfact-parts-join-in-one-build-and-run

Date
: 2026-11-28

Brief
: Proven parts join walleye's osfact image together: one builder session packs every ready part into one image, one keeper run checks them all

Decision
: When a slot comes, one builder session takes the items in order without ending between them (now: the notify guard, then walleye-osfact-image-display-and-nfc, one image carrying the display on the identity-list kernel and NFC), and one keeper run boots it and checks each part's signs in the same boot (display: 0 SMMU faults, fbcon; NFC: nfc0, DEV_UP, the no-tag poll). Each part keeps its own proof row, recorded from that run. The modem joins the same way next.

Why
: The author, 2026-11-28 (relayed by the Top): 'i thought with all that it should be easy to bring working pieces together'; each part's own build and run multiplied the sessions and phone runs, not the work.

Rejected
: One build and one phone run per part: the same proofs, at several times the handoffs.

About
: walleye-bootimage

Scope
: the walleye lane's osfact image


<a id="2026-11-28-walleye-osfact-display-nfc-kernel-old-config-nfc-overlay"></a>
### 2026-11-28-walleye-osfact-display-nfc-kernel-old-config-nfc-overlay

Date
: 2026-11-28

Brief
: The combined osfact image keeps the identity image's kernel config and display dtb and adds only NFC: a config fragment and a dtb overlay

Decision
: The kernel is the tag int/walleye/display-smmu-id/v7.3/1 built with the config of the identity image (build-display-late.sh of lab e121ca26) plus build/walleye-nfc.config; the dtb is B-r5-smmu's with dt/msm8998-google-walleye-nfc.dtso applied. One procedure (osfact-display-nfc-on-the-pixel-2) reads the display's and the NFC's signs in one boot.

Why
: Nothing of the proven display changes but the five NFC symbols and the NFC nodes, and each is checked against the image that proved it; a failure in the keeper's run then points at the join, not at a new base.

Rejected
: Today's walleye.config (QRTR, PAS, SYSMON built in: another kernel than the one the display was built on); compiling today's walleye-display dts (its memory map differs from the proven display dtb); a second boot per part.

About
: walleye-bootimage

Research
: walleye-osfact-display-nfc-image-packed-equal


<a id="2026-11-28-walleye-a-dmesg-stall-keeps-its-evidence"></a>
### 2026-11-28-walleye-a-dmesg-stall-keeps-its-evidence

Date
: 2026-11-28

Brief
: A dmesg that is not answered is kept, probed on a new connection and asked again once; the stall is never a verdict on the display

Decision
: Lab::read_dmesg replaces a bare sh.run("dmesg") in the display signs read: partial lines kept, a new connection probed (uptime, load, ps), dmesg asked once more there; a read that still fails is said not known yet.

Why
: Run 1's files cannot say why dmesg stalled, and the read threw away what it had (research walleye-osfact-display-dmesg-silent-read); decision 2026-11-23-a-stop-is-read-before-the-fix says the cause is read before the change - here the read is that the cause is not in the files, so the change makes the next stall carry its own cause.

Rejected
: Raising the 20 s bound: no file shows the answer was merely late. Redirecting dmesg to a file on the phone and fetching it: still blind to a wedged kernel, and a second step with its own failure. Retrying the same connection: a lost line on it would stay lost.

About
: walleye-display-s6e3fa5

Research
: walleye-osfact-display-dmesg-silent-read

Scope
: walleye procedures reading dmesg on a test image (display_smmu first)

Tracked by
: walleye-osfact-display-dmesg-read-fixed


<a id="2026-11-28-walleye-osfact-shell-death-told-by-order"></a>
### 2026-11-28-walleye-osfact-shell-death-told-by-order

Date
: 2026-11-28

Brief
: The display+NFC image's dead shell is told apart by one reordered run (display read first, NFC open after, uptime at each step), not by splitting into two images

Decision
: osfact-display-nfc-on-the-pixel-2 reads the display signs before it opens nfc0, and records the phone's uptime at every step and the uptime the shell stops answering; the same image (5e294989) runs once. If the display reads clean and the shell dies only after the NFC open, the open kills it (next: what nxp-nci or VEN does with the display present); if it dies before the open at a like uptime, it is time-bound (the image's init window, a watchdog), not a part.

Why
: Runs 1 and 2 (PRs 1447, 1451) lost the shell right after the NFC open, at check 13; each half kept its shell alone (the identity-list run read its signs; the NFC runs on the nfc kernel). One run with the order swapped tells the two causes apart.

Rejected
: Splitting into a display-only and an NFC-only osfact image: two builds and two runs for what one reordered run tells.

About
: walleye-bootimage

Scope
: the walleye lane's osfact image

Tracked by
: walleye-osfact-display-nfc-order-swapped


<a id="2026-11-28-walleye-osfact-check-13-cut-in-one-run"></a>
### 2026-11-28-walleye-osfact-check-13-cut-in-one-run

Date
: 2026-11-28

Brief
: The osfact image's shell death at check 13 is cut into its four pieces, each a step with its uptime, in one run on the same image

Decision
: Check 13 (nfc0 open, gpio debugfs read, i2cdetect, clk_summary) becomes four steps, the clock read last; one keeper run of the same image names the piece after which the shell stops. The display half is proven clean in this image (run 3, PR 1455): 13/13 modules, no passthrough, 0 SMMU faults, drm up.

Why
: Three runs (PRs 1447, 1451, 1455) lost the shell at check 13, and the same compound step ran on the NFC-only kernel; the display kernel adds mmcc clocks, and a clk_summary read under a powered-down domain can hang the bus (suspect, not measured). One cut run tells the pieces apart.

Rejected
: Dropping the clock read untried: a fix before the stop is read. Separate images per piece: more builds for what one run's steps tell.

About
: walleye-bootimage

Scope
: the walleye lane's osfact image

Tracked by
: walleye-osfact-nfc-open-step-cut


<a id="2026-11-28-walleye-holds-for-the-whole-stack-research"></a>
### 2026-11-28-walleye-holds-for-the-whole-stack-research

Date
: 2026-11-28

Brief
: walleye holds every phone run and the check-13 cut while one research lead looks at the whole stack, on the author's word

Decision
: No walleye phone run, no cut run, no new launch until the Top's whole-stack research reports; a look-around builder already running may finish its read and report. walleye-osfact-image-display waits on that research.

Why
: The author, 2026-11-28 (relayed by the Top): 'maybe that problem should not exist at all, and something is faulting in how big picture comes together, how we fit this all together, and maybe we reimplement a wheel with something that is well known in the world'.

Rejected
: Running the four-step cut now: it tests a position in a stack the author asks to look at whole first.

About
: walleye-bootimage

Scope
: the walleye lane


<a id="2026-11-28-walleye-osfact-cut-order-tests-the-open-s-aftermath"></a>
### 2026-11-28-walleye-osfact-cut-order-tests-the-open-s-aftermath

Date
: 2026-11-28

Brief
: The check-13 cut is five steps (state before, open alone, state after, i2cdetect, clk_summary last) with the interrupt count and, on a dead shell, the host's USB and ping view

Decision
: The cut keeps the open alone but adds a control read before it and a state read right after it (pins and /proc/interrupts), restoring the pin movement; i2cdetect and clk_summary follow. On a dead shell the host's view (gadget 1d6b:0104 on the bus, one ping) is kept in uptimes.txt. The likeliest cause is what the open leaves behind, not a read.

Why
: Run 2 answered the whole one-line read, clk_summary included, on this kernel and lost the shell only afterwards (research walleye-osfact-shell-and-nfc-share-what): a cut that only splits the reads would put the death at the open or after it and not say which mechanism (interrupt storm, reset, hang).

Rejected
: clk_summary first or alone: it answered in run 2. A shorter poll or no poll in this run: changing one thing at a time, the poll is the next try if the open's aftermath is the cause. Reading without the control: a death at the first read could not be told from the open.

About
: walleye-bootimage

Research
: walleye-osfact-shell-and-nfc-share-what

Amends
: 2026-11-28-walleye-osfact-check-13-cut-in-one-run

Scope
: walleye-bootimage, osfact-display-nfc procedure


<a id="2026-11-28-walleye-osfact-judge-and-window-agree"></a>
### 2026-11-28-walleye-osfact-judge-and-window-agree

Date
: 2026-11-28

Brief
: Before the cut run: the judge counts the image's done line and every osfact step ends inside the init's declared self-reboot window, then the image is run once

Decision
: The cut run waits. One build change first: the image says its done line in the one vocabulary the judge reads (display-load says 'display modules: done', or LOOP_DONE accepts both - the builder picks one, the failing test pins it), and the osfact procedure budgets its steps against the init's window as modem_boot does (INIT_WINDOW_S), refusing before the phone is touched when device_wait plus the NFC steps cannot end before it. Then one keeper run of the procedure with the cut steps (#1459). Larger direction in docs decision 2026-11-28-test-image-boots-its-root-by-a-real-init.

Why
: Run 3's own log has the done line at 6.18 s and the shell's last answer at 176 s = 5 s + device_wait 170 s; the init reboots itself at ~180 s; run 2's host times put its death at uptime ~183 s. The cut run as built would answer until ~176 s again and stop at the first piece after it, telling nothing new.

Rejected
: Running the cut now (decision 2026-11-28-walleye-osfact-check-13-cut-in-one-run): it measures the pieces of a step that dies of the clock, not of its commands. Dropping the clock read: no evidence it hangs anything. Raising the petter's 90 beats: hides the mismatch and makes every failed image hold the phone longer. Lowering device_wait alone: the display read would then pass on time but judge 'finished false' forever.

About
: walleye-bootimage

Research
: walleye-osfact-check-13-is-the-harness-own-deadman

Amends
: 2026-11-28-walleye-osfact-check-13-cut-in-one-run

Tracked by
: walleye-osfact-judge-and-window-agree


<a id="2026-11-29-walleye-panel-series-carries-the-graph-board-topic-stays-display-free"></a>
### 2026-11-29-walleye-panel-series-carries-the-graph-board-topic-stays-display-free

Date
: 2026-11-29

Brief
: The DSI-to-panel graph endpoint lives in the panel series on the board, not in the board topic; ufs-off and its board image stay as they are

Decision
: The graph endpoint (panel port, mdss_dsi0_out remote-endpoint and data-lanes) is carried by topic/walleye-panel-s6e3fa5, remade as four commits on topic/walleye-board: the panel binding, the HDMI children of qcom,msm8998-mdss.yaml, the driver and the board's MDSS/DSI/panel nodes. The board topic gets no display node. The old driver-only tip is kept at archive/walleye-panel-s6e3fa5-db21bdf17 (build-display-late.sh reads it). List ufs-off-panel-series assembles board plus panel series for checks only. int/walleye/ufs-off stays at /2 and [images.board] is not rebuilt: the board topic did not change.

Why
: The v4 binding applies to an enabled DSI and dtschema skips disabled nodes (measured: the board dtb alone is clean with v4). The decision 2026-11-29-walleye-kernel-work-in-topics-one-proven-list point 1 has each part's topic add its own node on the board, so the panel nodes belong to the panel series. Without topic/walleye-mdss-reset and the identity topic the SMMU-on display dies at the iommu probe (research walleye-display-splash-identity-default-domain-before-reset), so the panel nodes must not enter a list a keeper boots.

Rejected
: Display nodes in topic/walleye-board: the board stays what v7.3 supports with UFS off, and a keeper boot of the board image would carry a panel that hangs without the two display fixes. The panel nodes in the existing ufs-off list: same hang. Keeping the driver-only topic and adding the dts on top: a panel topic cannot modify a file the base lacks, it would not apply alone. Rewriting the topic with no archive ref: build-display-late.sh pins the old driver's sha256 and would refuse. Leaving the panel without a binding or the mdss HDMI children: dtbs_check fails on both once the MDSS is enabled.

About
: walleye-display-s6e3fa5

Research
: walleye-dsi-panel-graph-endpoint-dtbs-check

Scope
: walleye lane; topic/walleye-board, topic/walleye-panel-s6e3fa5

Tracked by
: walleye-dsi-panel-graph-endpoint


<a id="2026-11-29-walleye-binding-maintainer-is-the-author"></a>
### 2026-11-29-walleye-binding-maintainer-is-the-author

Date
: 2026-11-29

Brief
: Where a binding or MAINTAINERS entry needs a person, walleye's fork writes the author: Vladimir Kanishchev <grenudi@gmail.com>; his Signed-off-by stays his to add at send time

Decision
: The s6e3fa5 panel binding's maintainers: line, and any other binding or MAINTAINERS entry that needs a person, carry 'Vladimir Kanishchev <grenudi@gmail.com>' in linux-phone-oco/linux as is. No agent adds his Signed-off-by; he adds it when he sends.

Why
: The author, 2026-11-29 (relayed by the Top): 'more work in trying to avoid it then its worth. lets use it where needed "Vladimir Kanishchev" grenudi@gmail.com . its gonna be open on the kernel lore, so not much point in hiding it anyway'.

Rejected
: Leaving the line out or using a placeholder: more work than it is worth, in his words.

About
: walleye-display-s6e3fa5

Scope
: walleye's kernel topics and their bindings


<a id="2026-11-29-walleye-board-wrapper-disables-tps61099"></a>
### 2026-11-29-walleye-board-wrapper-disables-tps61099

Date
: 2026-11-29

Brief
: The board image's wrapper disables /soc@0/tps61099; the board topic stays upstream-clean; the gpio try runs on a kernel with DYNAMIC_DEBUG

Decision
: Vendor-overlay nodes with no driver are disabled in the image wrapper (research/walleye-board-image-from-tag), as dt/ does; the board-gpio image uses its own kernel build with DYNAMIC_DEBUG only.

Why
: The topic is the upstream file and holds no vendor node; the board kernel has no DYNAMIC_DEBUG so dyndbg on it prints nothing (read from build/walleye.config).

Rejected
: Disabling in the topic (upstream gets a vendor node); dyndbg words on the existing board kernel (silent); DEBUG_GPIO via walleye-diag.config (more output than the question needs).

About
: walleye-bootimage

Research
: walleye-board-tps61099-wrapper-built


<a id="2026-11-30-walleye-named-image-boot-chosen-by-environment"></a>
### 2026-11-30-walleye-named-image-boot-chosen-by-environment

Date
: 2026-11-30

Brief
: The named image boot takes its image from WALLEYE_BOOT_IMAGE (argenv), one of [kernels] test; a procedure per image is not made

Decision
: procedures/boot-image-on-the-pixel-2.rs boots [images.NAME] where NAME is WALLEYE_BOOT_IMAGE, checked against [kernels] test and the image's path and sha256 before any phone step; no oops/panic/BUG line in the kernel log is a check, no power supply is an answer said in the verdict.

Why
: The attended runner declares and refuses every flag, so --image NAME would be refused before the procedure ran (precedent: procedures/steps/src/ufs/choice.rs, WALLEYE_UFS_PIN). The board boot by hand (PR 1499) showed a lab with no power_supply is a state to read, not a fault: research walleye-board-tps61099-vbus-deferral-read.

Rejected
: a flag --image: the runner refuses it. A procedure file per image: a copy per image is what steps::phone_ready(NAME) already avoids; one file reads like the procedure and the name is data.

About
: walleye-bootimage

Research
: walleye-board-image-first-boot-boots-shell-and-gadget

Tracked by
: walleye-boot-named-image-procedure


<a id="2026-11-30-walleye-owns-its-osfact-alpine-profile"></a>
### 2026-11-30-walleye-owns-its-osfact-alpine-profile

Date
: 2026-11-30

Brief
: walleye's Alpine test root is packed from rootfs/osfact-alpine.toml in this lab, a profile of its own, not lab-tools' fixture

Decision
: The distro profile osfact packs walleye's test root from lives in this lab (rootfs/osfact-alpine.toml): packages, [[enable]] runlevel links, usb0 [[file]]s. It started as lab-tools' fixture at osfact 0.7.2 and is owned here; tests/host/osfact-alpine-profile.sh packs it twice equal and checks each link and file against the profile's own tables.

Why
: Item walleye-alpine-profile-enables-services; the fixture is lab-tools' test input (its usb0 address is walleye's only by coincidence of net 43); the earlier profiles sat in ~/Projects/walleye-build outside git.

Rejected
: Pack from lab-tools' fixture (it changes with lab-tools' tests, not with the phone); keep the profile in walleye-build outside git (unreviewed, unrecorded).

About
: walleye-bootimage

Scope
: google-walleye-lab


<a id="2026-11-30-walleye-osfact-handover-by-a-request-to-pid-1"></a>
### 2026-11-30-walleye-osfact-handover-by-a-request-to-pid-1

Date
: 2026-11-30

Brief
: The osfact image's switch_root is a shim that asks PID 1; PID 1 stops udhcpd and telnetd, moves proc, sys and dev, and execs busybox switch_root

Decision
: In the osfact ramdisk /bin/switch_root links to walleye-switch-root: it checks ROOT is a mount point holding COMMAND, writes ROOT COMMAND to /tmp/handover.req and ends; the init's last loop looks for the file each second and execs /bin/walleye-handover with it. The handover stops udhcpd and telnetd, moves /proc /sys /dev into ROOT, and execs busybox switch_root. The SoC watchdog petter is left running and finds its commands in the root's busybox links.

Why
: osfact's enter line (osfact 0.7.2 install.rs) is run by the telnet shell, and busybox switch_root works only as PID 1. osfact refuses binds on a switch-root plan, and the root's init needs /dev/console and the gadget's configfs, as the old root init (build/initramfs-root/init) moved them. udhcpd would hold dnsmasq off port 67 and telnetd is an open root shell.

Rejected
: A chroot (what osfact 0.7.2 packs): keeps the ramdisk's shell, so no real init is proven. A signal trap in the init: sleep 3600 blocks it. Starting a new petter in the root: the watchdog device may be opened once, so a second open could fail; keeping the old one open is kept. Leaving telnetd and udhcpd running: port 67 clash and an open root shell. A request over a fifo: a polled file is simpler to test.

About
: walleye-bootimage

Research
: walleye-osfact-switch-root-handover-built


<a id="2026-11-30-walleye-test-images-get-their-own-ssh-key"></a>
### 2026-11-30-walleye-test-images-get-their-own-ssh-key

Date
: 2026-11-30

Brief
: walleye's test images get a new ed25519 key of their own, never the lab's existing key: private half mode 600 in ~/lab-material/walleye, public half labelled in the Alpine profile

Decision
: A new ed25519 keypair used only for test images: the private half a mode-600 file under ~/lab-material/walleye, never in git, never printed or copied into a message or a log; the public half in rootfs/osfact-alpine.toml's authorized_keys, labelled as the lab's test-image key so it can be replaced at any time. The lab's existing key is not used.

Why
: The author, 2026-11-30 (relayed by the Top): 'yes, new test key'.

Rejected
: Using the lab's existing key: a test image would then hold the key to the lab's other machines.

About
: walleye-bootimage

Scope
: walleye's test images

Tracked by
: walleye-osfact-switch-root-handover


<a id="2026-11-30-walleye-msm-silent-read-by-dtb-diff-first"></a>
### 2026-11-30-walleye-msm-silent-read-by-dtb-diff-first

Date
: 2026-11-30

Brief
: Why msm does not probe on the panel-series image is read first by diffing its dtb against B-r5-smmu-id's known-good one on the host; a phone debug try only if the diff does not explain it

Decision
: A builder compiles both dtbs to source (dtc -I dtb -O dts) and diffs the display subtree (mdss, mdp, dsi0/phy, the panel, their compatibles, status, clocks, iommus, the new port/endpoint graph and the HDMI children) and the msm module's alias/OF match table against those compatibles; it names the difference and fixes the topic. Only if no difference explains a silent probe does one phone try run with drm.debug and fw_devlink's dyndbg.

Why
: Run 1 (PR 1548, research walleye-display-panel-series-run-1-msm-silent): 12/12 modules, SMMU on, 0 faults, but no drm card0 and no msm/dpu/dsi probe or deferral line; a loaded driver that never probes usually matches no node, and B-r5-smmu-id (#1435, witnessed) is a known-good dtb with the same SMMU fix.

Rejected
: A debug try on the phone first: a phone run for what a host diff may tell.

About
: walleye-display-s6e3fa5

Scope
: the walleye lane's display topics


<a id="2026-11-30-walleye-dsi-defer-halved-by-crossover"></a>
### 2026-11-30-walleye-dsi-defer-halved-by-crossover

Date
: 2026-11-30

Brief
: After five runs of debug variants, the DSI host's defer is halved by one crossover image: the panel-series kernel with B-r5-smmu-id's known-good dtb

Decision
: Build display-panel-series-xdtb: the panel-series kernel and ramdisk (tag v7.3/3) with B-r5-smmu-id's dtb, everything else equal; one keeper run. Lit or c994000.dsi bound: the cause is in the dtb, whatever the diffs said - diff again with the crossover as the oracle. Still deferred: the cause is in the kernel or its modules - then a function_graph trace of msm_dsi_host_init (after checking CONFIG_FUNCTION_GRAPH_TRACER) names the callee that defers. No more debug-flag variants.

Why
: Runs 1-5 (PRs 1548, 1552, 1557, 1560, 1563): dtb diff, kernel diff, vdd-supply, dyndbg and drm.debug each left c994000.dsi deferring with no reason; drm.debug printed no [drm line at all (inert on this kernel). B-r5-smmu-id (#1435, witnessed) is a known-good pair; a crossover splits kernel from dtb in one run (the hindrance rule: look wider before patching past).

Rejected
: A dyndbg variant on the drm debug sites: another instrument that may be inert, when a crossover gives a yes/no in one run.

About
: walleye-display-s6e3fa5

Scope
: the walleye lane's display topics

Tracked by
: walleye-display-panel-series-boot


<a id="2026-11-30-walleye-dtb-groups-laid-by-dtc-merge"></a>
### 2026-11-30-walleye-dtb-groups-laid-by-dtc-merge

Date
: 2026-11-30

Brief
: A dtb group is a dtsi in the base's labels, laid over the decompiled base by dtc's own merge and delete; proven against the captured diff, not by eye

Decision
: The crossover groups are dtsi files (build/dtb-crossover) naming nodes by the base dtb's labels, appended to the base's decompiled source and compiled with symbols by tools/walleye-dtb-crossover; dtc merges a node defined twice, replaces a property set twice, deletes with /delete-node/. Each group is proven by tests/host/dtb-crossover.sh against research walleye-display-dsi-whole-tree-dtb-diff's captured diff: it removes only that diff's lines and adds none. Group 3 carries the rails l6 and l28 its touchscreen supplies need.

Why
: The base dtb round-trips through dtc with only two label orders changed, so the text edit is by meaning; labels keep phandle numbers out of the groups, which a property-by-property edit could not.

Rejected
: fdtput per property: phandle cells of the touchscreen, clocks and memory-region would be typed by number, and a deleted node leaves dangling numbers. fdtoverlay: cannot delete the base's four reserved-memory nodes. Editing the board topic's dts: the base dtb is a built part of the image, the topic stays untouched until the cause is named. Two separate images for rails and touch with no shared rails: the touchscreen's supplies do not resolve without them.

About
: walleye-display-s6e3fa5

Research
: walleye-display-dsi-crossover-images-built

Scope
: walleye lab: tools/walleye-dtb-crossover, build/dtb-crossover

Tracked by
: walleye-display-dsi-crossover-bisect-images


<a id="2026-11-30-walleye-boot-the-symbol-image-before-the-reverse-six"></a>
### 2026-11-30-walleye-boot-the-symbol-image-before-the-reverse-six

Date
: 2026-11-30

Brief
: Boot display-panel-series-xstub first; the six reverse images xr1..xr6 follow only if it does not bind

Decision
: The keeper boots display-panel-series-xstub (the panel series' dtb, symbol mdss_dsi0 naming a stub) before xr1..xr6, and reads pinctrl-names of /proc/device-tree/.../dsi@c994000 in that run. If xstub binds, the cause is the symbol, the board topic or the image wrapper's stub generation is fixed and xr1..xr6 and the groups retire unbooted. If it does not, xr1..xr6 run in order and the one that loses the bind names a necessary piece.

Why
: The dtbo's fragments target mdss_dsi0; on the panel series' dtb they land in the real dsi node (fdtoverlay, host-measured), on the known-good dtb in a stub. That is a difference of the two dtbs the five groups did not contain (the normaliser drops __symbols__), it fits the silent 76-microsecond defer, and the forward images xg1..xg5 could not test it. One boot may settle what six would, and all six xrN keep mdss_dsi0 on a stub, so they probably all bind.

Rejected
: Booting the six reverse images first, as the item said: most likely six binds that name nothing. A kernel patch for the pinctrl bind: the defer is the overlay's, the kernel is right. Setting the mmcc clocks list to the panel series' raw numbers in the good dtb: it would point the clocks at other nodes; the list is equal by meaning.

About
: walleye-display-s6e3fa5

Research
: walleye-display-dsi-reverse-bisect-images-built

Amends
: 2026-11-30-walleye-dsi-defer-halved-by-crossover

Scope
: walleye lane: keeper's order of the bisect boots

Tracked by
: walleye-display-dsi-symbol-image-boot


<a id="2026-11-30-walleye-vendor-overlay-targets-resolve-to-stubs"></a>
### 2026-11-30-walleye-vendor-overlay-targets-resolve-to-stubs

Date
: 2026-11-30

Brief
: Every label the bootloader-merged vendor dtbo targets resolves to a stub in walleye's images, never to a real mainline node; a host check enforces it on every image

Decision
: walleye's dtb wrapper (or the board topic's label set) keeps each symbol the phone's dtbo entry 3 targets (mdss_dsi0 and every other) on an empty stub node; a host check reads the dtbo's fixup targets and fails any image whose dtb resolves one to a real node. The panel series gets this fix, its image is rebuilt, and the display run passes on it.

Why
: Run 8 (PR 1581, research walleye-display-panel-series-xstub-binds): with only mdss_dsi0 on a stub, c994000.dsi binds, drm comes up and the panel binds; the vendor overlay had poured lab/ibb/vci/wqhd-vddio supplies and pinctrl into the real DSI host. Second instance of the class after the tps61099 (#1509), so the root is fixed once for all labels, not label by label.

Rejected
: Stubbing mdss_dsi0 alone: the next vendor target would bite the same way. The reverse six (xr1..xr6): not needed after the symbol image bound.

About
: walleye-bootimage

Scope
: every walleye image the bootloader merges a vendor dtbo into


<a id="2026-11-30-walleye-overlay-targets-real-labels-by-allow-list"></a>
### 2026-11-30-walleye-overlay-targets-real-labels-by-allow-list

Date
: 2026-11-30

Brief
: The host check lets 11 patched labels of the board's own name real nodes by an allow list with source, and exempts older images by name; mdss_dsi0 is never allowed

Decision
: tests/host/dtb-overlay-targets-stubbed.allow names the 11 labels dtbo entry 3 PATCHES (a fragment target) that are real in the images that bind (b-r5-smmu-id, display-panel-series-xstub), each with source and reason; every other patched label must name a stub under /vendor-overlay-stubs. Labels the overlay only references (clocks, pinctrl-0) need a symbol, not a stub. A target with no symbol fails. tests/host/dtb-overlay-targets-stubbed.exempt names the 13 test images that predate the decision and are not rebuilt, each with its reason, and must name only images of the [kernels] test list; the check prints them as not known yet. A new image goes in neither list.

Why
: Read on the real images (2026-11-30): xstub, which bound the DSI host, and the known-good b-r5-smmu-id keep 10 and 11 patched labels on real nodes (soc, tlmm, spmi_bus, mdss_mdp, mdss_dsi1 ...), and the item's proof says both pass. Whether the vendor's patches are harmless there is NOT known yet; only that the images that bind carry them. Programmer review of the branch found the first version mixed patched labels with referenced ones.

Rejected
: Failing every real target: fails the images that bind. An allow list without source: the same trap as an unnamed ALLOW in overlay-collisions. Rebuilding all 13 older images: xg1..xg5 belong to a closed bisect and a rebuild would rewrite the sha of dyndbg, which ran. Requiring the stub node to be empty (review finding 3): the stub container is generated by gen-overlay-stubs.sh; left to a follow-up.

About
: walleye-bootimage

Amends
: 2026-11-30-walleye-vendor-overlay-targets-resolve-to-stubs

Scope
: walleye images: tests/host/dtb-overlay-targets-stubbed.sh


<a id="2026-11-30-walleye-display-modules-per-image-flat-key"></a>
### 2026-11-30-walleye-display-modules-per-image-flat-key

Date
: 2026-11-30

Brief
: The SMMU-on display try reads an image's module count from modules_of_IMAGE in its procedure table, default the procedure's modules

Decision
: device.toml [procedures.display-smmu-on-on-the-pixel-2] gains modules_of_display-panel-series-defconfig = 15; Settings::for_display_smmu applies modules_for(). An image without the key keeps modules = 12.

Why
: The item named an optional modules key on [images.NAME]; lpoco-lab 0.55.16/0.56.1 refuses it (unknown field) and refuses a nested table under a procedure (ProcValue is scalar), seen in check-device-toml and the dry run. The 15 is run 1's count (research walleye-display-defconfig-image-run-1-clean-count-stop). Tests: both images' counts, wiring, every modules_of_ key names an image.

Rejected
: modules in [images.NAME]: schema refuses it, and a schema change is lab-tools' (ask lab-tools-builder if wanted); a nested image_modules table: refused; one procedure per image: the named-image boot decision rejects it.

About
: walleye-display-s6e3fa5

Scope
: walleye display procedure; lab-tools lpoco-lab schema

Tracked by
: walleye-display-modules-want-per-image


<a id="2026-12-01-walleye-nfc-node-is-its-own-topic-on-the-board"></a>
### 2026-12-01-walleye-nfc-node-is-its-own-topic-on-the-board

Date
: 2026-12-01

Brief
: The Pixel 2's NFC node is a topic of its own on the board topic, not part of the board file and not a dt/ overlay

Decision
: topic/walleye-nfc is one commit on topic/walleye-board (the PN553 node and its pin states); list ufs-off-nfc assembles the board, the watchdog and it; the image's kernel is defconfig + build/walleye.config, the NFC drivers as modules loaded from /modules.list

Why
: The board topic is the upstream-clean file that leaves each part to its own topic (its note says so); arm64 defconfig already builds the NFC drivers as modules, so the part needs no defconfig commit and no fragment; one topic per part lets the proven list name it and a patch go upstream alone

Rejected
: the node inside topic/walleye-board (it would carry a part nobody proved on the tag, and the board patch goes upstream first); a dt/ overlay file kept in the lab (a second copy of the node, the thing the item retires); build/walleye-nfc.config with =y (defconfig's =m with a module list in the ramdisk is what an upstream-built kernel does)

About
: walleye-bootimage

Research
: walleye-nfc-defconfig-image-built


<a id="2026-12-02-walleye-qup-renamed-by-a-dtb-text-pass"></a>
### 2026-12-02-walleye-qup-renamed-by-a-dtb-text-pass

Date
: 2026-12-01

Brief
: The touch image's QUP controller is renamed after dtc, by tools/walleye-dtb-rename

Decision
: The image's dtb names the QUP i2c controller qup@c179000 (the touchscreen still on it) by a text pass over the compiled dtb: decompile with labels, rename the node header and the symbol paths, compile again. The tag's board and touch topic stay as upstream would take them (i2c@c179000).

Why
: dtc cannot rename a node and a delete takes its children; the vendor overlay writes i2c@c179000 by name (decision 2026-11-19-walleye-overlay-collisions-as-a-class), so the controller must carry another name in the image; the pass is proved by the diff of the decompiled dtbs (header and symbols only) and by tests/host/i2c-qup-after-merge.sh

Rejected
: /delete-node/ &blsp1_i2c5 in the wrapper, as the NFC image does: the touchscreen is its child and goes with it; a new qup@c179000 node and a second touchscreen@20 in the wrapper, as the old dt/ file had it: the touch values typed twice, beside the tag instead of from it; renaming the node in topic/walleye-touch: upstream would refuse a node name the binding does not give; extending walleye-dtb-crossover: its groups retire with the display bisect.

About
: walleye-bootimage

Research
: walleye-touch-image-built


<a id="2026-12-01-walleye-touch-on-the-composed-base-guided-on-screen"></a>
### 2026-12-01-walleye-touch-on-the-composed-base-guided-on-screen

Date
: 2026-12-01

Brief
: Touch is tested on the composed base (display + touch topics, the osfact root with login and services) by a Rust test that guides the author on the screen, not on a topic's image alone

Decision
: 1. Compose touch onto the proven base: the board, display and touch topics (touch with RMI4 F12), booted into the osfact root that logs in with its services and shows the screen. A part that needs a person is tested on the composed image; a topic alone is proven by host checks and dmesg, not the glass. 2. The attended test drives the screen: on tty1 it asks one thing at a time (top-left corner, then the other corners, then a left-to-right swipe), waits for the matching evdev events in the right area with a timeout, and shows pass or fail per step on the screen; a Rust test in our procedure tooling, no Python. The author then needs only the glass, with the instructions in front of him. 3. It also tests run 19's display-off question; if the composed image shows no events, the Android-derived irq, reset and rails comparison comes before any re-run. The author is called only when it is one command away. Items: walleye-touch-topic-enables-rmi4-f12, walleye-touch-composed-image, walleye-touch-guided-test, walleye-touch-composed-guided-run.

Why
: The author, 2026-12-01 after run 19, verbatim (relayed by the Top): "dont we have a running base by now ? we have the thing booting, have login, services, screen. i mean, why havent they composed work for touch with those working topics, features, parts ? and why dont we display simple dialog in tty that asks to touch speciffic corner, make a gesture, and expects it ? and we even have our tooling for this and rust-script, procedures and so on ?" Run 19 showed the cost of the isolated way: two windows with no screen to guide him, and the reason (no RMI4 F12) was read only afterwards from saved files.

Rejected
: Touching an isolated topic image with no screen to guide him (walleye-touch-image-run, runs 19 and the z21 tries): it costs the author's time, gives him no instructions or per-step result, and leaves display-off as a cause it cannot tell apart.

About
: walleye-bootimage

Research
: walleye-touch-run-19-no-f12

Scope
: walleye lane: coordinator, builders, keeper; every part that needs a person

Tracked by
: walleye-touch-composed-guided-run


<a id="2026-12-01-walleye-guided-test-starts-on-a-touch-and-reads-at-arms-length"></a>
### 2026-12-01-walleye-guided-test-starts-on-a-touch-and-reads-at-arms-length

Date
: 2026-12-01

Brief
: The guided touch test sets Terminus 16x32 on tty1, starts on a touch anywhere, shows few words and a drawn target, and calls him by ntfy first

Decision
: The test is paced by the author, not by a clock he cannot see: (1) the root carries kbd and font-terminus (parts/lab/console-font.toml) and the procedure sets ter-v32n on tty1 before the first screen, a failure stopping the run; (2) the first screen says TOUCH ANYWHERE TO START and nothing is asked before that touch (45 s; none means no step was run); (3) each ask is at most four words with its corner drawn as a block of # (or an arrow line for the swipe), no seconds on the glass, 25 s from its showing; (4) each verdict is PASS or FAIL with two or three words for why, held 3 s, and a touch made while it shows is discarded, not taken as the next answer; (5) before the reader starts, the attended library's prompt (ntfy to his phone, answered ok) says the test is coming about 20 s later and what comes first.

Why
: The author, 2026-12-01, during run 20: 'i saw the test on the screen but could not read what it says in time and touched the screen randomly'. The asks showed and the touch reached the host, so the screen and the touch worked; the console font, the wording and the 20 s clock did not fit a person.

Rejected
: A countdown on the glass: adds words and pressure, and the clock is generous now. Pushing a font file from the host over the shell: needs setfont on the phone anyway and a binary push through a telnet line. A font in the ramdisk: every image would be rebuilt for one test. A hold-time rule for strays (ignore touches inside N ms of the verdict): the touch node's lines are stamped on arrival, so the discard is exact. A one-way ntfy: the library has only prompts, and his ok also says the phone is in his hand.

About
: walleye-bootimage

Research
: walleye-console-font-in-alpine

Amends
: 2026-12-01-walleye-touch-on-the-composed-base-guided-on-screen

Scope
: walleye guided touch test; the touch-composed image's root

Tracked by
: walleye-touch-guided-test-readable-his-pace


<a id="2026-12-01-walleye-ufs-board-half-is-its-own-topic-on-the-board"></a>
### 2026-12-01-walleye-ufs-board-half-is-its-own-topic-on-the-board

Date
: 2026-12-01

Brief
: The Pixel 2's UFS board half is topic/walleye-ufs on the board topic, next to topic/ufs-match-android (the driver half), as list ufs-on-board

Decision
: The board's UFS lines (ufshc and ufsphy on, reset-gpios on TLMM 153, gpio-ranges 154 with the sdc2 pads reserved, l26 always on) and defconfig's OVERLAY_FS=y are two commits of topic/walleye-ufs on topic/walleye-board; list ufs-on-board is board, the PMIC watchdog, ufs-match-android, walleye-ufs. dt/msm8998-google-walleye-ufs-match.dtso, build/walleye-ufs-root.config and build/build-ufs-match.sh (the overlay's only consumer) retire in the same change. No OPP table is carried: the overlay had none.

Why
: Decision 2026-12-01-walleye-nfc-node-is-its-own-topic-on-the-board and the touch and modem parts: a board node is a topic of its own on the board, and topic/ITEM is one series alone (MAP.md). topic/ufs-match-android is the driver series on v7.3, already pushed with its tip named by older lists; rebasing it onto the board file would move its tip and mix a board file into a driver series. The overlay's lines are the whole of the board half (research walleye-ufs-opp-g3-needs-201mhz: an OPP table of the msm8998's own clocks cannot hold HS-G3, and the overlay never carried one). OVERLAY_FS=y was the fragment's only line; the UFS root mounts a read-only system under a tmpfs overlay from an initramfs with no modules, so it moves into the topic's defconfig commit as touch's RMI4 did.

Rejected
: The dts commit on topic/ufs-match-android rebased on the board: moves a pushed series' tip and mixes board and driver; the item's own wording, set aside here. Keeping the fragment: the item says it retires, and a part fragment is what parts-into-topics removes. OVERLAY_FS=y in build/walleye.config: it would change the sha256 of every kernel build that merges it and so every image recipe. An OPP table in the topic: no value of the vendor's holds G3 (the research).

About
: walleye-bootimage


<a id="2026-12-02-walleye-proven-touch-is-an-unattended-axes-check"></a>
### 2026-12-02-walleye-proven-touch-is-an-unattended-axes-check

Date
: 2026-12-02

Brief
: On the proven list, touch is checked unattended - the touchscreen is bound with its multi-touch axes and F12 - not by a person each boot; the person's guided test stays for touch changes

Decision
: A phone-side health check touch-axes (tests/health/base/touch-axes.sh) passes when /proc/bus/input/devices lists the Synaptics touchscreen with EV_ABS and ABS_MT_POSITION_X/Y and dmesg has its rmi4 F12 line. It joins the proven-list report and every kernel propose's health. The guided test (a person) runs again only when a touch topic changes.

Why
: Run 24 (the keeper, 2026-12-02): kernel-from-proven-list and display-boot-clean passed on the phone, but no phone-side touch check exists; tests/host/touch-check.sh needs a person. Touch itself was proven by run 21 on the same tree (proven/1's tree equals the composed touch tag). Run 19 showed what an unattended check must catch: a device bound without F12 (EV=1, no axes) gave no events.

Rejected
: Narrowing proven-list's proof to drop touch: a later topic could lose F12 again unseen. Calling the author at every proven-list boot: costs his time for what run 21 settled.

About
: walleye-bootimage

Research
: walleye-touch-guided-run-21-proven

Scope
: walleye lane: proven-list runs and every kernel propose

Tracked by
: walleye-touch-axes-health-check


<a id="2026-12-02-walleye-root-suite-read-through-osfact-install"></a>
### 2026-12-02-walleye-root-suite-read-through-osfact-install

Date
: 2026-12-02

Brief
: The root's health suite is read through osfact's install plan (push, handover, ssh, its [install] check) with the proven/1 pack, not by adding those steps to the proven-1 procedure

Decision
: Run osfact install now with the proven/1 pack; device.toml's [install] check (over ssh, after switch_root) waits for the after-boot service's settle, then prints rc-status, the lpoco-health service's status and /var/lib/lpoco-health/latest.jsonl; the keeper keeps install.log as root.txt. The proven-1 health procedure stays the ramdisk-shell check of the three kernel-side checks.

Why
: osfact's install plan already does the push to nc 9001, walleye-handover and ssh by [install.root_connection]; runs 14, 18 and 22 used it on the phone. Research walleye-proven-1-health-shell-is-the-ramdisks-root-never-entered: run 25's shell was the ramdisk's and the root was never entered.

Rejected
: Extending procedures/proven-1-health-on-the-pixel-2.rs with push and handover steps: a second copy of a path osfact owns and has proven; two places to keep in step.

About
: walleye-bootimage

Research
: walleye-proven-1-health-shell-is-the-ramdisks-root-never-entered

Scope
: walleye lane: the root-health run and later root runs

Tracked by
: walleye-root-health-suite-reports-on-the-phone


<a id="2026-12-02-walleye-one-proven-parts-list-in-the-pack-env"></a>
### 2026-12-02-walleye-one-proven-parts-list-in-the-pack-env

Date
: 2026-12-02

Brief
: Every proven image's parts are one list, osfact_proven_with in tests/host/osfact-pack-env.sh, until osfact or the manifest can name an image's parts

Decision
: The parts of every proven image are named once, in osfact_proven_with of tests/host/osfact-pack-env.sh: core, modem, nfc, lab/usb-access, console/readable, health/suite, health/awake, lab/health. A proven image's pack.sh sources it (no typed --with); every host test packs that list; tests/host/proven-parts-one-list.sh refuses the newest proven image (the N of [layer.kernel] tag) whose pack.log or root composition differs from the list's dry run. The console font is the commons part console/readable (service lpoco-console-scale, enabled by osfact's init adapter); parts/lab/console-font.toml is retired. device.toml [health] composed_kernel_mark = -proven- (the schema pin moves to lpoco-lab-v0.59.25, which reads it) and walleye's own composed-base.sh and its selftest are dropped for lpoco-health's 96-composed-base.sh.

Why
: Run 28: proven/2's pack.sh typed its own --with and lacked health/awake (it was added to proven/1's only). The test that failed first said so: proven/2's pack.log named lab/console-font and no health/awake; after the repack it passes (research walleye-run-27-composed-base-reads-the-scm-suffix, run 28 findings).

Rejected
: A [proven] table in device.toml: lpoco-lab 0.59.25 refuses an unknown table (checked with bin/check-device-toml.sh). A list in each pack.sh: that is the drift. A list in a shell test file is itself a stopgap: osfact's command line has no variant or parts key and the manifest has no field for an image's parts, so the gap goes to lab-tools (an osfact way to name an image's parts, read from device.toml or its plan).

About
: walleye-bootimage

Tracked by
: walleye-proven-2-repack-awake-and-mark


<a id="2026-12-02-walleye-proven-parts-name-their-runs"></a>
### 2026-12-02-walleye-proven-parts-name-their-runs

Date
: 2026-12-02

Brief
: The proven root carries only parts proven on the base, each naming its run (26 or 29); nfc, modem and qcom/modem-userland leave it and come back one at a time

Decision
: Proven on the phone: core, lab/usb-access, health/suite, lab/health (run 26: ssh, usb network, the suite's report) and health/awake, console/readable (run 29: both pass). Not proven on the base: nfc (proven on its own image, runs 16/18, not on the base), modem and qcom/modem-userland (the modem crashes, run 22). The proven pack drops the three; each returns as the one unproven part of a later run, as the check's rule says.

Why
: lpoco-health's 96-composed-base.sh allows one unproven part per boot (one part at a time is how the base grows); run 29 counted nine because no part named its run.

Rejected
: Recording run numbers for nfc and modem to pass the check: they were never shown on the base. Loosening the check: it is lab-tools', and its rule is the decision 2026-12-01-bringup-on-the-composed-base.

About
: walleye-bootimage

Research
: walleye-proven-2-root-run-29-awake-passes-composed-base-fails-too-many-parts

Scope
: walleye lane: the proven pack and every root run

Tracked by
: walleye-proven-parts-name-their-runs


<a id="2026-12-02-walleye-proven-parts-are-declared-in-device-toml"></a>
### 2026-12-02-walleye-proven-parts-are-declared-in-device-toml

Date
: 2026-12-02

Brief
: The proven root's parts and their runs are device.toml's [[composition]] of alpine (osfact 0.31.0); the shell list osfact_proven_with is gone

Decision
: device.toml declares [[composition]] distribution alpine with six [[composition.part]]: core, lab/usb-access, health/suite, lab/health (run 26), health/awake, console/readable (run 29). A pack names no --with; osfact writes 'part NAME RUN' for each into the root's composition. tests/host/osfact-pack-env.sh keeps only WITH=nfc,modem for host tests that read those parts' files, never for a proven image. tests/host/proven-parts-one-list.sh fails a proven root whose composition is not exactly those six with those runs. bin/install-osfact.sh pins 0.31.0; device.toml's schema line moves to lpoco-lab-v0.59.28 (the first release whose manifest reads [[composition]]). proven/2's root is repacked (rootfs.img e2cf1974, root.tar.gz a5b24525, boot.img unchanged).

Why
: Run 29 counted nine parts with no run: lpoco-health's 96-composed-base.sh allows one unproven part. osfact 0.31.0 (lab-tools #727, asked by research walleye-osfact-cannot-name-a-commons-parts-run) takes the declaration, commons parts included; the failing test said the run-29 pack lacked runs and held nfc and modem, the repack passes it (research walleye-proven-2-root-repacked-with-runs).

Rejected
: Keeping the list in the pack env and putting runs in walleye's part files: commons parts (health/suite, health/awake, console/readable) cannot carry a walleye run, and a device never shadows a commons part. A second typed list of runs in the test beside device.toml: the test's expected runs are the item's proof text, the declaration is the source the pack reads.

About
: walleye-bootimage

Research
: walleye-proven-2-root-repacked-with-runs

Amends
: 2026-12-02-walleye-one-proven-parts-list-in-the-pack-env

Scope
: walleye lane: the proven pack and every root run

Tracked by
: walleye-proven-parts-name-their-runs


<a id="2026-12-03-walleye-a-tag-booted-before-its-record-is-written-known-good-by-hand"></a>
### 2026-12-03-walleye-a-tag-booted-before-its-record-is-written-known-good-by-hand

Date
: 2026-12-03

Brief
: A topic whose int/ tag was assembled and booted before its record is written known-good by hand, pinned to its commit in that tag; kernel propose is for a tag it assembles itself

Decision
: topic/walleye-pm-wakelocks is known-good in [lists.proven] with test_run walleye-proven-2-root-run-32-composed-base-passes and tested_commit 4785a68ed620, the topic's tip merged into int/walleye/proven/v7.3/2 (the tag run 32 booted), written by hand as proven/1's six entries were. Checked: tests/host/proven-2-image.sh counts seven tested commits in the tag; assembling the pinned list gives the tree of tag /2 (4946cfc5c857).

Why
: lab-tools bringup/src/propose.rs: propose sets the topic to trying in a scratch list and asks rhizoid for the next tag; a recipe a tag already holds is refused ('nothing new to prove'), and a health file must name the tag propose itself made. proven/2 was made by kernel assemble and booted by the keeper (runs 28, 32) before any record, so propose has nothing it can take. The item's note allowed the known-good record 'as proven/1's parts were'.

Rejected
: kernel propose with run 32's results: refused by its own rules (the tag exists; the results name /2, not N+1). A new tag /3 through propose and a new keeper boot: a phone boot to prove an equal tree. Leaving the entry trying: the phone half is measured, and the item stays open for nothing.

About
: walleye-bootimage

Research
: walleye-proven-2-root-run-32-composed-base-passes

Tracked by
: walleye-proven-2-release-mark-and-wakelocks


<a id="2026-12-03-walleye-a-declared-image-is-named-or-excused-and-its-sums-line-read-at-landing"></a>
### 2026-12-03-walleye-a-declared-image-is-named-or-excused-and-its-sums-line-read-at-landing

Date
: 2026-12-03

Brief
: A declared image is named ([kernels] test, a procedure's image, a recipe's control) or excused with a reason; a seed image's SHA256SUMS line is read at landing, for the images the landing declares

Decision
: tools/walleye-images-complete (Rust, argenv) refuses: an [images.NAME] that nothing names - not [kernels] test, no [procedures.X] image, no other recipe's control, no NOT-TO-BOOT path - and has no row with a why in tests/host/images-outside-test.toml; a row for an image that is gone or named; a [kernels] test name no image declares; an image without path or sha256; a seed image (no recipe) whose folder's SHA256SUMS* has no line for it, a line differing from the declared sha256, or two differing lines. CI runs the rules on device.toml and says the lines are not known (the images are outside git). make land-check, on the lab, reads the lines in ~/Projects/walleye-build for the images whose [images.NAME] differs from LAND_BASE's (--unchanged-in). The run's step image_is_the_built_one asks the tool's sums_line: one reading of such a line. The procedure's dry run does not repeat it: a landing is refused before a keeper is started.

Why
: Keeper runs 20 (PR 1701: touch-composed not in [kernels] test) and 31 (PR 1813: proven-2 without its SHA256SUMS line) found each only at the run. On main 463f383b, 15 declared images are rightly outside [kernels] test (procedures name slpi and b-a5 themselves; l6, b1, z20 and others are recipe controls; five rootfs images and two static programs are not boot images), so the item's plain rule 'every image in the list' would refuse main. The first full run on the lab found 8 seed images with a missing or stale line (modem's line was an older build's sum; the five rootfs, display-panel-series-unstubbed, osfact-display-nfc had none), each file equal to its declared sha256; their lines were written from the files.

Rejected
: Every image in [kernels] test, the rest in an exceptions table: 15 typed excuses for relations the manifest already states. The check inside bin/check-device-toml.sh: its stand-in selftest has no images, and a check with logic is Rust; it is its own CI job and land-check step. Reading every image's line at every landing: the images are outside git, so another session's rebuild not yet landed would refuse every landing; a landing answers for what it declares. Hashing the files at landing: the run's steps do (image_has_sha256).

About
: walleye-bootimage

Scope
: google-walleye-lab: builders who declare an image, land

Tracked by
: walleye-check-device-toml-new-image-complete


<a id="2026-12-03-walleye-a-hold-is-declared-only-where-the-init-has-it"></a>
### 2026-12-03-walleye-a-hold-is-declared-only-where-the-init-has-it

Date
: 2026-12-03

Brief
: An image declares self_reboot_hold only where its init keeps petting on /tmp/hold; built images are not rebuilt for it - a person is asked before their boot

Decision
: wdt1-a, wdt1-b and pon-read (init-wdt1, whose petter goes on while /tmp/hold exists) declare self_reboot_window = 180 and self_reboot_hold = touch /tmp/hold; pmic.rs no longer sends the hold by hand. touch-composed, proven-1, proven-2, osfact-display-nfc and modem run inits with no hold (build/initramfs-osfact-display/init, build/initramfs-slpi/init) and declare none: the guided touch test calls the author before the phone leaves Android. procedures/steps/src/reboot_hold.rs reads each image's petter loop from its init and holds device.toml to it. The next image built from those inits may take init-wdt1's loop line and then declare the hold.

Why
: lpoco-attended 0.47.27 (lab-tools #737, #741) sends a declared hold before an ask inside the window and refuses the ask where none is declared; a hold the init ignores would let the phone restart under the answer (run 30). The proven images are known-good by their runs (25, 32): a new ramdisk makes a new, never-booted image. Precedent: decision 2026-11-24-walleye-ufs-procedure-fits-the-image-not-the-image-the-procedure.

Rejected
: Adding the hold line to the osfact-display and slpi inits now: every image packed from them (slpi, nfc, osfact-nfc, modem, osfact-display-nfc, touch-composed, proven-1, proven-2) would need a rebuild and a first boot, and tests/host compare their packed /init with these files. Declaring the hold on the composed images as they are: their init never reads /tmp/hold. A hold script that kills the petter and pets in its place: the petter's pid is not recorded and a closed watchdog fd may bite. The call after the boot with the window recut (as before): 0.47.27 refuses it, and run 30 lost its window to it.

About
: walleye-bootimage

Research
: walleye-touch-guided-run-30-no-answer-glass-not-drawn

Tracked by
: walleye-images-declare-self-reboot-hold


<a id="2026-12-03-walleye-console-read-is-on-the-proven-root-touch-composed-not-repacked"></a>
### 2026-12-03-walleye-console-read-is-on-the-proven-root-touch-composed-not-repacked

Date
: 2026-12-03

Brief
: The console is read on the proven root, which holds modetest through console/readable; touch-composed's root is not repacked for it

Decision
: Item walleye-console-root-with-modetest is met by the proven/2 root (root.tar.gz a5b24525): it holds usr/bin/modetest through the commons part console/readable (libdrm-tests), and tests/host/proven-2-image.sh (5c) fails a proven root without it. touch-composed's root (root.tar.gz 8300aa5f, osfact 0.18.1, parts/lab/console-font) stays as built and is not repacked.

Why
: The item was written on 2026-12-01 for touch-composed's root and parts/lab/console-font. Since then the part was retired for console/readable, the parts became device.toml's [[composition]], and run 32 booted the proven/2 root: console-readable read 62x110 mm and passed at 2.7 mm a row (research walleye-proven-2-root-run-32-composed-base-passes). What the item was for - the console read reporting a reading, not a skip - is measured.

Rejected
: Repacking touch-composed with today's osfact: the pack would take device.toml's [[composition]] and [layer.kernel] tag, so its root would name the kernel int/walleye/proven/v7.3/2 while its boot.img carries ufs-off-display-touch - composed-base would then read a mismatch, and a kept image's checksums would move for no reading anyone waits on. Adding the modetest line to touch-composed-image.sh: it would fail on the kept pack for a root that is not where the console is read.

About
: walleye-bootimage

Research
: walleye-proven-2-root-run-32-composed-base-passes

Tracked by
: walleye-console-root-with-modetest


<a id="2026-12-03-the-guided-touch-test-lets-the-framebuffer"></a>
### 2026-12-03-the-guided-touch-test-lets-the-framebuffer

Date
: 2026-12-03

Brief
: The guided touch test lets the framebuffer console go by its vtconsole bind and proves each screen by a hash read back after a kernel log line

Decision
: Before the first frame the procedure reads /sys/class/vtconsole, writes 0 to the bind of each bound driver named 'frame buffer device' and reads it back unbound (else it stops). After every screen it writes one line to /dev/kmsg and hashes the framebuffer on the phone (dd of stride x height bytes into sha256sum); the hash must equal the sha256 of the frame sent, else the run stops saying the picture does not own the glass. The console drivers before and after and each screen's two hashes are saved as glass.txt.

Why
: Run 31's photo showed about six console lines over the first screen; the author's witness covered the words and the asks, not who owns the glass (coordinator, 2026-12-03). The image's command line says ignore_loglevel, so a bound console draws every kernel log line: a line written after the draw makes the read-back a measure, with no person looking. The vtconsole lines are those a phone printed (display run 20261119-222155, stripes.log: vtcon1 '(M) frame buffer device' bind 1); the unbind is Documentation/fb/fbcon.rst's.

Rejected
: KD_GRAPHICS on /dev/tty0 (decision 2026-11-19-walleye-stripes-text-mode-off-while-held): an ioctl needs a program in the image, the line shell has only busybox, and the composed roots are not repacked for a test. Reading the frame back over the cable to compare bytes: 8 MB a screen through a telnet line shell; only the digest crosses. A person's look at each screen: a witness for what can be measured. Rebinding the console at the end: it would draw over the last verdict, and the way back restarts the phone.

About
: walleye-bootimage

Scope
: walleye builder, keeper; procedures/touch-guided-on-the-pixel-2.rs

Tracked by
: walleye-touch-guided-picture-owns-the-glass


<a id="2026-12-03-walleye-modem-config-checks-read-defconfig-modules"></a>
### 2026-12-03-walleye-modem-config-checks-read-defconfig-modules

Date
: 2026-12-03

Brief
: With the modem fragment retired, the modem config checks require that no fragment names the modem drivers and a built config reads them =m; the old image and its list go with the fragment

Decision
: The modem part's retirement (item walleye-parts-into-topics) removes build/walleye-modem.config, dt/msm8998-google-walleye-modem.dts, [kernel_builds.walleye-ufs-off-modem], [images.modem] and the list ufs-off-modem in one change; the modem procedures declare modem-defconfig, which takes the image's self_reboot_window (same init end). tests/host/kernel-modem-mss.sh and kernel-modem-ipa.sh now judge: build/walleye.config keeps what the drivers need =y; no build/*.config names QCOM_Q6V5_MSS, QCOM_RMTFS_MEM or QCOM_IPA (their type is defconfig's, =m, and the ramdisk loads them: modem-ramdisk.sh MODULES=1); a built config, and defconfig + walleye.config merged on a kernel tree, read them =m. Their selftests start from the captured built config of the image run 22 booted (tests/fixtures/kernel-text/modem-defconfig-kernel.config). The tag int/walleye/ufs-off-modem/v7.3/1 stays in the kernel clone and fork as history; the image file and the two tars stay in ~/Projects/walleye-build/images-modem (the tars are still the procedures' inputs).

Why
: Run 22 booted modem-defconfig: modules load, ipa bound, remoteproc_mss running at 23 s, way back equal (research walleye-modem-defconfig-image-run-ipa-bound-modem-crashes-at-40s); the keeper's note on walleye-modem-image-run names these deletions for a builder. A fragment that set a driver =y again would leave the ramdisk's modules.list naming a .ko the build no longer makes, so naming a driver at all is refused.

Rejected
: Keeping [images.modem] as history beside the new image, as NFC's old image was kept: its kernel build row names the retired fragment's hash, so the image could not be rebuilt or ensured and tools/walleye-images-complete would hold a row nothing can reproduce. Deleting the two kernel-config checks with the fragment: then nothing would stop a later fragment from turning QRTR, SYSMON or GLINK_SMEM to =m, which silently changes the drivers' type. Deleting the old image file and the pushed int/ tag: outward and irreversible, not a builder's to do; they are named in the record instead. Rewriting the two shell checks in Rust in this change: the retirement would then wait on a new tool; it is left as the lane's to rank.

About
: walleye-bootimage

Research
: walleye-modem-defconfig-image-run-ipa-bound-modem-crashes-at-40s

Tracked by
: walleye-parts-into-topics


<a id="2026-12-03-walleye-touch-part-retires-its-config-lines-the-old-board-file-goes-whole"></a>
### 2026-12-03-walleye-touch-part-retires-its-config-lines-the-old-board-file-goes-whole

Date
: 2026-12-03

Brief
: The touch part retires build/walleye.config's three RMI4 =y lines and build-z20.sh; the touch block of the lab's old board file stays until that file goes whole

Decision
: The touch part of walleye-parts-into-topics retires what carries touch as a fragment: the three CONFIG_RMI4_*=y lines of build/walleye.config (and their comment), the RMI4 words of build-kernel.sh's built-in list, and build/build-z20.sh, whose check wanted RMI4_I2C=y from that fragment. tests/host/kernel-touch-f12.sh now fails when any build/*.config names an RMI4 symbol, set or unset. The touch block of dt/msm8998-google-walleye.dts (pins, touch-power regulator, rails l6 and l28, touchscreen@20) is not deleted here: that file is the lab's old board, not a touch variant, and it goes as a whole with build-kernel.sh and the scripts built on it (item walleye-old-board-file-retires).

Why
: Read on main 6b0f12a9: dt/ holds no touch variant or overlay; touch is carried by the fragment's three lines and by the old board file. The touch, touch-composed, proven-1 and proven-2 kernels were built with research/walleye-bootimage/2026-12-02-touch-image/walleye-without-rmi4.config, and after this change build/walleye.config's config lines equal that file's (sha256 of the non-comment lines 1c2583a8 for both), so the fragment is now the file the proven kernels were built with; their built config reads RMI4_CORE=m, RMI4_I2C=m, RMI4_F12=y (tests/fixtures/kernel-text/touch-defconfig-2-rmi4.txt, captured). Touch is proven on the composed base (research walleye-touch-guided-run-33-picture-owns-the-glass). The kernels pinned to the fragment's old sha256 695954ce (walleye-ufs-off-slpi, -board, -board-dyndbg, walleye-wdt2) and the config itself are held in the Nix store by hash (config-695954ce3402), as the earlier pin 5424de9b is; the file is in git at 6b0f12a9. The NFC and modem retirements left their nodes in the old board file too (nfc@28 is still there).

Rejected
: Deleting the touch block of dt/msm8998-google-walleye.dts in this change, as the touch image's research README proposed: build-pmic-wdt-v1.sh and build-modem-image.sh run touch-gpio-single-claimant and touch-power-after-merge on the dtb built from it, and three host tests read its touch_power_regulator label - the block leaves with the file and those scripts, in one change of its own. Keeping build-z20.sh with RMI4_I2C dropped from its check: it would then pass on a kernel that cannot probe the touch chip, which is the one thing z20 was built to read. Rebuilding a kernel to read the merged config back: the fragment's config lines equal the file the proven kernels were built from, and their built config is captured.

About
: walleye-bootimage

Tracked by
: walleye-parts-into-topics


<a id="2026-12-03-walleye-ufs-joins-the-proven-list-as-trying-its-board-half-one-block"></a>
### 2026-12-03-walleye-ufs-joins-the-proven-list-as-trying-its-board-half-one-block

Date
: 2026-12-03

Brief
: UFS enters [lists.proven] as two trying topics (tag /4, image proven-4, part ufs unproven); the board half is one block so it merges with its sibling board topics

Decision
: 1. UFS on the composed base is the list proven with its two topics added as trying (topic/ufs-match-android, topic/walleye-ufs): the tag int/walleye/proven/v7.3/4, the image [images.proven-4], release 7.3.0-proven-4, [layer.kernel] tag /4. The root is device.toml's [[composition]] plus the lab's part ufs, named to the pack with --with, so its composition says `part ufs unproven`. If the stage's step 1 fails, both topics leave the list and the next tag is the list without them; when it passes, they become known-good with that run and the part enters [[composition]] with it.
2. proven-4 has UFS on: it is in no [kernels] test list (tests/host/images-outside-test.toml says why) and boots only by the stage's step 1 plan. Until that run, a tag assembled from [lists.proven] carries UFS: no other part is proposed onto the list before step 1 is judged.
3. topic/walleye-ufs's dts commit is one block after the host's node (&ufshc okay with reset-gpios, &tlmm gpio-ranges and reserved pads, &vreg_l26a_1p2 always on) and the PHY's status in its own node. A board topic changes no line next to one a sibling board topic adds.
4. The part an image brings up and its first run's plan are named in tests/host/proven-images.toml, read by tools/walleye-proven-image and tests/host/proven-parts-one-list.sh.

Why
: Docs decision 2026-12-01-bringup-on-the-composed-base point 1 (the kernel is the list proven plus the part's topic; one unproven part) and lpoco-health's 96-composed-base.sh, which passes only when the release ends in -proven-N, the root's kernel line ends in the same N and at most one part is unproven. proven/2 and proven/3 were made the same way (a trying topic, tag N+1). The author's stage go, 2026-12-03: UFS composed onto the proven base, the one unproven part, nothing one-off. The remade board half compiles to the same device tree as the old tip (research walleye-proven-4-ufs-image-built).

Rejected
: A list of its own for UFS on the proven topics (int/walleye/proven-ufs/v7.3/1): its release cannot end in -proven-N with the root naming the same N, so composed-base fails, or the pack needs a second device.toml with another [layer.kernel] tag. Naming the image outside the proven-N names with tag /4: the lab's layer test and the suite tie the root's kernel line to the newest proven-N image. Resolving the merge conflict by hand in the assembled tree: rhizoid tags only what its recipe merges, and the next assemble would stop again. Rebasing topic/walleye-ufs onto topic/walleye-touch: the panel topic still conflicts, and list ufs-on-board would take touch with it. Moving gpio-ranges into msm8998.dtsi within topic/ufs-match-android: moves a driver series' pushed tip that older lists name. The part's name as a key of [images.proven-4]: the device manifest refuses an unknown key (lpoco-lab 0.59.33), so it stands in the tool's table until lab-tools has a key for it. A new shell copy tests/host/proven-4-image.sh: host logic is Rust (item walleye-proven-image-checks-one-tool folds the older copies into the tool this change starts). A new attended procedure for step 1: runs 32 and 34 booted the proven root with osfact install and the pack's plan, and step 1 is that plan with read-only lines.

About
: walleye-bootimage

Research
: walleye-proven-4-ufs-image-built

Tracked by
: walleye-ufs-on-the-base-stage-go


<a id="2026-12-03-ufs-step-2-waits-on-the-host-lease-not-on-a"></a>
### 2026-12-03-ufs-step-2-waits-on-the-host-lease-not-on-a

Date
: 2026-12-03

Brief
: UFS step 2 waits on the host lease, not on a shorter health settle: no OpenRC-only conf.d interim

Decision
: walleye-ufs-step-2-prepared no longer waits on walleye-suite-reports-well-before-the-restart; it waits on walleye-ram-boot-held-by-a-host-lease, which removes the 180 s race whatever the settle is. The settle item stays open, waiting on lab-tools' lpoco-health-settle-declared-by-the-device; no etc/conf.d/lpoco-health interim.

Why
: #1872 read the late report: lpoco-health's 120 s default settle. A conf.d file is OpenRC-only (osfact refuses it for Debian) - a one-off; running step 2 on a 21 s margin is a race. The lease (the author's turn 2026-12-04) answers the root cause: the root's time is the host's, not a fixed 180 s.

Rejected
: conf.d interim (one-off, OpenRC-only); step 2 on the 21 s margin (a race for a write step)

About
: walleye-bootimage

Scope
: walleye lane

Tracked by
: walleye-ram-boot-held-by-a-host-lease


<a id="2026-12-04-walleye-the-lease-is-an-uptime-deadline-read-by-a-petter-that-enters-the-root"></a>
### 2026-12-04-walleye-the-lease-is-an-uptime-deadline-read-by-a-petter-that-enters-the-root

Date
: 2026-12-04

Brief
: The lease is one line, an uptime deadline in /run/walleye/lease, read by tools/walleye-petter: a Rust deadman that holds its handles and enters the root; window kept, reach bounded, a hard limit

Decision
: The thing: a lease on one RAM boot (kind: a fact of this one boot; it ends with the boot). Whose: the host that booted the image owns it - the keeper's install plan; the petter only reads. How it is asked and renewed: one line in /run/walleye/lease, a deadline in whole seconds of the phone's uptime, written over the shell the plan has at that moment (telnet in the ramdisk, ssh in the root; the petter reads both places); the exact command is the tool's own --help (it makes the folder itself: the root's /run is new). Until: its deadline; it is only moved ahead (the host ends a boot sooner by its way back); a deadline further ahead than --lease-ahead is refused, said on the kernel log and never weighed again, so a quiet host is followed by the fall back within that reach and one beat of its last write; no lease holds a boot past --hard-limit; a petter that cannot read the clock falls back. Whence: the three bounds are the image's values, given on the init's petter line and declared in device.toml beside self_reboot_window (the next piece). With no lease the boot lives its window exactly as today (180 s), so nothing proven changes. The reader is tools/walleye-petter (Rust, argenv): each beat it enters the root once it is a mount (chroot, before the unpack ends; it holds that mount until the restart), reads the lease (bounded, never blocking; a half-written or unreadable file keeps the one held), and by the rule pets or falls back: sysrq s then b through the handle held since the start (the composed images' own way back; no device shutdown), then reboot(2), then its end, which leaves the watchdog to bite. A watchdog that was busy at the start is opened when free. The existing inits and images are not touched; the next composed image's init starts the petter in place of the subshell.

Why
: The author's turn 2026-12-04-003501: boot the composed image, prolong the safety reboot, read the system live. The research: the subshell petter cannot read anything of the root nor restart after switch_root, so a hold file (init-late's /tmp/hold) cannot be carried over. The rule has logic (a parse, three bounds), so it is a program, not init shell (practice 21); walleye-reboot and walleye-nfc-up are the precedent for a static tool in a ramdisk. The programmer review of the first cut found the fail-open clock, the restart behind a write that could block, renewals lost between the entering and the switch, and a refused deadline that became a lease by waiting: each is now in the rule or the QEMU run.

Rejected
: A hold file as init-late's /tmp/hold: one write holds forever, a dead host session never falls back, and after switch_root the subshell cannot see it. A relative 'hold N more seconds' file: needs the write detected (mtime) and is not idempotent; an absolute deadline is. The petter watching the host by ping on usb0: a cabled, idle host would hold the phone until the hard limit. The hand-over (PID 1) asking the petter to enter, with an ack: a second protocol and a change to walleye-handover, which packed images compare byte for byte; the root is mounted tens of seconds before it is entered, and a petter that missed it only falls back at the window's end. Restarting the petter from the hand-over inside the root: closes the watchdog handle in between. A service of the root that pets: the root under test may be the thing that is broken. Changing build/initramfs-osfact-display/init now: every image packed from it is compared with that file (decision 2026-12-03-walleye-a-hold-is-declared-only-where-the-init-has-it). libc sync() before the restart: it waits on a stuck filesystem; sysrq s does not.

About
: walleye-bootimage

Research
: walleye-petter-is-stranded-after-switch-root

Scope
: walleye lane; the next composed image's init; lab-tools' osfact install (to renew it)

Tracked by
: walleye-ram-boot-held-by-a-host-lease


<a id="2026-12-12-a-proven-n-image-s-row-names-its-unproven-part-s"></a>
### 2026-12-12-a-proven-n-image-s-row-names-its-unproven-part-s

Date
: 2026-12-12

Brief
: A proven-N image's row names its unproven part's kernel topics: they may be known-good by a run while the root part stays unproven

Decision
: tests/host/proven-images.toml rows carry topics = [...]: the kernel topics of the image's unproven root part. tools/walleye-proven-image (part_topics_fit) holds: each named topic is an entry of [lists.proven], trying or known-good by its run; no other entry is trying; an image with no part names none; a known-good entry needs its tested_commit and its test_run; no entry or topic twice. With it topic/ufs-match-android (d0b0b5fe91ac) and topic/walleye-ufs (f8202bcac426) are known-good by keeper run 35, written by hand as decision 2026-12-03-walleye-a-tag-booted-before-its-record-is-written-known-good-by-hand says, while part ufs stays proven-4's one unproven part.

Why
: Run 35 (research walleye-proven-4-run-35-ufs-reads-on-the-composed-base) proved the kernel half: the card read on the composed base, nothing written. The root part is not proven by it: proven-4's packed composition says 'part ufs unproven' (its sha is fixed) and the stage's step 2 is ahead. The old rule (an unproven part if and only if the list has trying entries) could not say that: with both topics known-good the proven-4 check failed 'no trying topic'.

Rejected
: Dropping the rows and entering ufs in [[composition]] with run 35: the packed root would no longer equal what device.toml declares, and step 1 read only. Leaving the topics trying: the list would deny what run 35 measured, and item walleye-ufs-step-2-prepared builds on a proven kernel. Inferring the part's topics from the newest list entries: a guess where a declared relation is one line. A known-good topic named by a row is only checked to exist in the list (said in the code); tying it to the tag's merges is not done.

About
: walleye-bootimage

Research
: walleye-proven-4-run-35-ufs-reads-on-the-composed-base

Scope
: google-walleye-lab: tools/walleye-proven-image, kernel/topics.toml, builders and keepers of proven-N images

Tracked by
: walleye-ufs-topics-known-good-run-35


<a id="2026-12-12-ufs-step-2-root-write-and-mount"></a>
### 2026-12-12-ufs-step-2-root-write-and-mount

Date
: 2026-12-12

Brief
: UFS step 2 writes proven-4-lease's root by Android's dd (as device.toml declares), mounted read-only under an overlay; it waits on osfact carrying out the declared steps (docs item)

Decision
: The three choices #1924 left open: (1) the root is proven-4-lease's (9693053f), the image whose init the host lease is proven on (run 36), since step 2 waits on the lease (decision 2026-12-03-ufs-step-2-waits-on-the-host-lease-not-on-a); (2) the write is Android's dd of rootfs to system_{other} and fastboot of boot to boot_{other}, as device.toml's [[install.step]] rows declare and install-rootfs/install-boot proved on the phone; our kernel's UFS write path is not exercised by step 2; (3) the root on system_{other} is mounted read-only with a tmpfs overlay, so the try writes nothing to the card beyond the declared write. The build is osfact's (docs item osfact-carries-out-declared-install-steps, lab-tools rank 1; docs decision 2026-12-12-ufs-step-2-by-osfact-carrying-out-declared-steps); this lane then adds install-step-2.toml, its check lines and the host test that it names only system_{other} and boot_{other}.

Why
: Research walleye-ufs-step-2-needs-osfact-to-carry-out-install-steps (#1924): osfact types the steps but its plan only RAM-boots; only osfact keeps the lease. The author's stage go (walleye-ufs-on-the-base-stage-go) bounds step 2 to the root onto the spare slot, a one-off try falling back by itself, never bootloader/GPT/erase/purge; the declared, proven dd stays inside those bounds with the least new on the card; read-only keeps the first boot from the card a pure read, as step 1 was. The go's words 'by the rw-write procedure' name the write's shape (system_{other}, boot_{other}, set_active, fallback), which osfact's plan carries out.

Rejected
: (b) a second install in procedures/steps beside osfact: bends around a relation osfact declares (practice 26), and keeps the lease outside osfact. proven-4's root (4e48ad0a): its init has no lease. Our kernel's write: a new write path on the first boot from the card, two unknowns in one try. A read-write root: writes to the card on the first boot, not needed to prove the slot boots.

About
: walleye-bootimage

Research
: walleye-ufs-step-2-needs-osfact-to-carry-out-install-steps

Tracked by
: walleye-ufs-step-2-prepared


<a id="2026-12-12-a-root-run-on-the-phone-is-held-to-its-part-s"></a>
### 2026-12-12-a-root-run-on-the-phone-is-held-to-its-part-s

Date
: 2026-12-12

Brief
: A root run on the phone is held to its part's check as packed (check_as_packed in proven-images.toml), not repacked, when the lab's check changes

Decision
: When a part's check changes after a proven-N root holding it was run on the phone, that root is not repacked: its row of tests/host/proven-images.toml names a kept copy of the check as packed (check_as_packed, a file in the image's research folder) and tools/walleye-proven-image holds the root to that copy byte for byte. A root packed since holds the lab's check and its row has no such line; the part's copy equals the lab's check by a test.

Why
: walleye-proven-image compared every UFS root's check to the lab's file, so a change of the check failed --strict for proven-4 and proven-4-lease, the pre-run check of images runs 35 and 36 proved. Those roots' sha256 are what the runs and plans name.

Rejected
: Repacking the two roots (another root under a proven name); a sha256 pin (unreadable, needs hashing in the tool); waiting with the check's fix until the next root is packed (the fix then depends on someone remembering it).

About
: walleye-bootimage

Scope
: walleye lane

Tracked by
: walleye-ufs-sustained-read-has-a-deadline


<a id="2026-12-12-ufs-step-2-root-repacked-with-the-deadlined-check"></a>
### 2026-12-12-ufs-step-2-root-repacked-with-the-deadlined-check

Date
: 2026-12-12

Brief
: UFS step 2's root is proven-4-lease repacked with #1926's deadlined ufs-sustained-read, not 9693053f as packed

Decision
: When osfact carries out the declared steps, step 2 writes a repack of proven-4-lease's root that carries parts/ufs.toml's check with its own 60 s deadline (#1926); the repack's sha is named in the item and the go, and walleye-proven-image checks it before the run.

Why
: Earlier UFS-on images went silent under sustained read; a check that waits on a hung dd leaves no report, and step 2 is the first boot from the card. 9693053f carries the old check (builder's report, #1926). The lease lives in the init and osfact, not in the check, so the repack keeps it.

Rejected
: 9693053f as packed: a hang in the read would show only as silence, not as a fail line naming the bytes.

About
: walleye-bootimage

Amends
: 2026-12-12-ufs-step-2-root-write-and-mount

Tracked by
: walleye-ufs-step-2-prepared


<a id="2026-12-13-the-enter-is-proven-in-qemu-on-the-image-s-own"></a>
### 2026-12-13-the-enter-is-proven-in-qemu-on-the-image-s-own

Date
: 2026-12-13

Brief
: The enter is proven in QEMU on the image's own kernel and ramdisk by a Rust tool; only the cable is stood in (usb0 by an added rdinit), no ramdisk file replaced

Decision
: tools/walleye-enter-qemu boots the plan's boot.img itself - its kernel and its ramdisk, unpacked from the image - on QEMU's aarch64 virt board (build/qemu.nix from the lab's nixpkgs pin), the plan's rootfs.img as the named GPT partition of a writable virtio disk, and sends the lines the pinned osfact's dry run of the built plan prints, over the ramdisk's own telnetd. The one stand-in is the cable: a second cpio archive adds /qemu-init, named by rdinit=, which renames QEMU's network card to usb0 and execs the image's /init unchanged. The partition's sha256 is taken over its range of the disk before and after.

Why
: The item asks for the image's ramdisk and osfact's exact commands. The image's kernel has virtio, ext4 and overlayfs built in, so the same kernel that will mount the overlay on the phone mounts it here; its busybox is aarch64, so the mount that takes the options is the phone's own binary. A writable disk makes an unwanted write show in the sum, where a read-only one would only refuse it.

Rejected
: A shell test beside tests/host/ufs-root-init.sh as the item's proof words say: a check with logic starts in Rust (practice 21), and that test runs the host's x86 kernel and an x86 busybox with a stand-in init - not this ramdisk. Replacing a ramdisk file (/bin/display-load runs early) to bring a network up: it changes the image under test. QEMU's usb-net to get a real usb0: the image's kernel has USB_NET_CDCETHER as a module the ramdisk does not carry. Sending the lines over the serial console: the image's command loop is on ttyGS0, the gadget's port, which QEMU's board has not. The reviewed dry-run.txt as the lines' source: the pinned osfact is asked each run, so a moved pin is read, not a kept copy (the tests tie the kept run's lines to the reviewed text). A disk read-only to QEMU: see why.

About
: walleye-bootimage

Research
: step-2-enter-in-qemu

Scope
: google-walleye-lab: builders, the keeper before step 2

Tracked by
: walleye-step-2-mount-proven-in-qemu


<a id="2026-12-13-slot-a-stays-unmarked"></a>
### 2026-12-13-slot-a-stays-unmarked

Date
: 2026-12-13

Brief
: Slot a stays unmarked after run 38; marking a slot successful is raised again only when our root is meant to become the phone's default boot

Decision
: No slot is marked successful while each try is a one-off the way back undoes. The question goes to the author again only when our root is to be the phone's default; until then it is not carried as an open question.

Why
: Run 38 (#1948) passed with slot a unmarked (retry count 0, not unbootable); nothing next needs a kept boot. The coordinator recommended not marking; the author, asked via the Top 2026-12-13: 'why asking me then ? the choice seems to be clear.' - a clear choice is the lane's to make, not his to be asked.

Rejected
: Marking slot a now: writes GPT attribute bits for a boot nothing uses; asking him at each passed step: he named the choice clear.

About
: walleye-ufs-on-the-base-stage-go


<a id="2026-12-13-the-shim-s-comment-is-corrected-and-the-ramdisk-checks"></a>
### 2026-12-13-the-shim-s-comment-is-corrected-and-the-ramdisk-checks

Date
: 2026-12-13

Brief
: walleye-switch-root's comment names the foreground line; ramdisk checks hold the hand-over files equal in every line that is no comment; no image rebuilt

Decision
: build/initramfs-osfact-display/walleye-switch-root's comment says what the plan does with its line today (run in the foreground, its status and words read), and the two by-hand ramdisk checks (tests/host/osfact-display-ramdisk.sh, osfact-display-nfc-ramdisk.sh) hold a ramdisk's walleye-switch-root and walleye-handover equal to the lab's files in every line that is no comment. No image is rebuilt for the comment: the ramdisks of every composed image (touch-composed, proven-1 to proven-4, proven-4-lease, osfact-display-nfc) keep the file as built, the same program.

Why
: The comment said the plan sends the shell's output to /dev/null and that nothing reads it; since osfact runs the line in the foreground that is false, and it is what the next person changing the shim reads first (orchestration's item walleye-switch-root-follow-ups-0-41-2 names it). The file is packed into every composed image's ramdisk, and each later ramdisk copies it from the earlier one's unpacked files (research/walleye-bootimage/2026-12-04-proven-4-lease/ramdisk-steps.sh.txt), so a rebuild of a declared image stays byte-equal whatever the lab's comment says; only the two by-hand checks compared the lab's file with a ramdisk's byte for byte.

Rejected
: Leaving the comment and correcting it only in a README: the false sentence stays in the file itself. Rebuilding the ramdisks for a comment: new sums for images proven on the phone, for no change of behaviour. Keeping the byte compare in the two checks: they would fail on every ramdisk built before today, for a comment.

About
: walleye-bootimage

Research
: switch-root-foreground-read

Scope
: google-walleye-lab: build/initramfs-osfact-display, tests/host ramdisk checks

Tracked by
: walleye-switch-root-follow-ups-0-41-2


<a id="2026-12-14-the-fall-back-is-step-2-s-plan-without-its-hand-over"></a>
### 2026-12-14-the-fall-back-is-step-2-s-plan-without-its-hand-over

Date
: 2026-12-13

Brief
: The retry-count fall-back is shown by step 2's own plan without its hand-over, carried out by osfact, then nothing sent; tries a declared 1; the run's gate on the plan is its own

Decision
: The fall-back by the retry count is shown by a procedure of the lab (procedures/slot-fallback-on-the-pixel-2.rs) that makes its plan from step 2's own packed plan - the hand-over's tables taken out, after = "stay" - and lets the pinned osfact carry it out; after osfact's end the host sends nothing and only looks (tests/host/phone-state.sh) until Android answers, then reads the flags. The tries of the slot are a declared value (device.toml [procedures.slot-fallback-on-the-pixel-2] tries = 1, from the flags the phone printed after a set_active), not read at the run: the bound is tries x the image's window + fallback_wait, and a start of our image seen once more than the tries ends the wait as a failure. The run's gate on the plan is its own: the boot image's sum is [images.proven-4-lease]'s, the root's sum the lab's steps_rootfs_sha256, the dry run the reviewed text line for line.

Why
: osfact already holds the writes, their read-backs, the activation and the start (run 38 took exactly these); it accepts the plan without the hand-over and stays, so nothing of it is copied. What is new is only what osfact does not model - leaving the phone alone and judging the flags - and the lab's procedure crate already has those pieces (the slot flags' reader, the safe-way-back check, the watching parent). osfact refuses a start without its activation in the same plan, so no host read fits between set_active and the start; the count the phone gives is known from its own printed flags (retry count 1 after set_active, three reads).

Rejected
: An osfact option (start and stay, or read the flags after the activation): lab-tools' to build, and the item's proof allows a plan; named in the report as a gap a second device would share. A hand-written plan file in the lab: a second copy of step 2's plan that drifts from the pack. A new tool crate beside the procedures: the flags' reader, the way back and the stand-in bench would be written again. tools/walleye-proven-image --strict as this run's gate: it holds the hand-over's lines, which this plan never sends, and would have stopped the run on a change that does not touch it. Reading the tries by a second visit to the bootloader after set_active: a restart between the activation and the start, which may itself spend the try. A lease kept and then dropped: the image's window ends the boot without any lease; a lease adds a second cause.

About
: walleye-bootimage

Research
: slot-fallback-prepared

Scope
: google-walleye-lab: procedures, the walleye keeper

Tracked by
: walleye-step-2-fallback-by-retry-count


<a id="2026-12-20-walleye-stale-builder-work-is-covered-by-main"></a>
### 2026-12-20-walleye-stale-builder-work-is-covered-by-main

Date
: 2026-12-20

Brief
: Three stale walleye builder leftovers are covered by main: the branch builder/next-item and two old worktrees are removed, their patches kept in the Top's notes

Decision
: Remove the local branch builder/next-item (aa3def9e, 5e85a6d9: SLPI PAS config and host check) and the worktrees walleye-builder/install-boot-procedure and walleye-builder/display-late-l4-1795096405 with their uncommitted changes; queue nothing. Their patches are kept outside git in the Top Coordinator's notes folder, walleye-stale-work-2026-12-20/.

Why
: Read 2026-12-20 against origin/main 2716f2e7. builder/next-item serves walleye-slpi-image-kernel-pas, which main has done (2026-11-25) with build/walleye.config lines 42-45 setting QCOM_Q6V5_PAS, QCOM_SYSMON, RPMSG_QCOM_GLINK_SMEM =y. install-boot-procedure serves walleye-install-boot-procedure, done on main (#697); its uncommitted decision 2026-11-21-the-ufs-root-boot-carries-its-gates-and-its-ssh is superseded on main by 2026-11-22-walleye-rootfs-boot-gates-in-the-program, and tools/walleye-tries/src is gone from main. display-late-l4 edits build/build-display-late.sh, retired by #1624; series/display-late-l4.toml is on main; the display line moved to walleye-display-identity-client-list-try. Asked by the Top Coordinator (practice 48: every branch has an owner and an end).

Rejected
: Handing the commits to a builder: nothing in them is missing from main. Leaving them as found: a branch and worktrees with no owner or end, which other agents keep reporting.

About
: walleye-bootimage


<a id="2026-12-20-walleye-charger-stays-built-in-the-root-carries-its-check"></a>
### 2026-12-20-walleye-charger-stays-built-in-the-root-carries-its-check

Date
: 2026-12-20

Brief
: Walleye's charger stays built in (way A): no kernel change; a root part carries charger-online on the newest proven root and one keeper run reads it

Decision
: Way A of research charger-built-in. The proven kernels keep CHARGER_QCOM_SMB2 and QCOM_SPMI_RRADC =y (build/walleye.config lines 29-30). Item walleye-charger-defconfig-topic is dropped; new item walleye-charger-online-on-the-proven-root carries tests/health/base/charger-online.sh (its stale comment corrected) in a root part on the newest proven image, and a keeper run then reads whether pmi8998-charger appears. topic/walleye-charger-defconfig (443eac32cb60) stays out of every list; its upstream-item draft walleye-charger-defconfig stays a draft, for when the fragment's =y lines retire with the parts-into-topics work.

Why
: Read by walleye's builder 2026-12-20 (#1978): every proven kernel 1-4 builds both drivers in, from each built kernel.config (sum-checked) and proven-4's System.map (smb_probe, rradc_probe); the 2026-12-03 research read only the fork's defconfig. So charger-online does not wait on the kernel's config, and what is not known yet is whether the charger probes on a proven kernel - a root check answers that with no kernel change. Way B would move [layer.kernel]'s tag, after which tools/walleye-proven-image refuses proven-4-lease, the image of step 2 and of the slot fall-back, our way back to Android.

Rejected
: Way B (retire the two =y lines for the topic, proven/5 with qcom_smbx.ko and qcom-spmi-rradc.ko in the ramdisk): it spends a new proven tag and the way back's image to answer a question the root check answers first; it stays the path for when the fragment retires as a whole.

About
: walleye-bootimage

Research
: charger-built-in


<a id="2026-12-20-walleye-modem-diag-router-first"></a>
### 2026-12-20-walleye-modem-diag-router-first

Date
: 2026-12-20

Brief
: walleye's modem gets a DIAG server first: diag-router started before the remoteproc in the modem image; neither UFS nor a userspace pd-mapper comes before it

Decision
: The next modem step is diag-router (linux-msm/diag, static, by build/modem-tools.nix) in the modem image, started by modem-up before rmtfs starts the remoteproc; one run decides it: remoteproc up past 120 s with no DOG_HB. In the same image modem-up makes /tmp/tqftpserv/ota_firewall/ruleset (empty) before tqftpserv, as stock keeps it on /persist. If the fault stays: read which transport diag wants (rpmsg DIAG channels: RPMSG_CHAR + udev), then tqftpserv past b3f1bf4, then ADSP and SLPI up before the modem as stock does. The order question is answered: neither UFS first nor pd-mapper first.

Why
: Three independent msm8998 sources name the same line and the same cure (Bjorn Andersson 2019; msm8998-mainline issues 15, 28; pmaports' SoC package), and the sibling Pixel 2 XL measured it. Our own runs rule out ModemManager, IPA and wlanmdsp; run 22's qrtr-lookup shows the kernel pd-mapper serving (64 on node 1) and no DIAG service on the AP; the phone has no fsg_oem partition and the ramdisk already holds its four modem partitions. One package and one run settle the biggest unknown; nothing is copied off or written to the phone.

Rejected
: UFS read-only on the base first: the four partitions rmtfs needs are already served whole from the ramdisk and fsg_oem exists on no partition, so UFS adds nothing to this proof and waits on the author's stage go. A userspace pd-mapper first: the kernel's already answered in run 22. Patching rmtfs to answer fsg_oem: nothing on the phone to serve, others run with the same rejects. IPA before the modem: measured both ways here and on taimen, same cadence. tqftpserv bump first: no source ties the mcfg.tmp loop to DOG_HB; kept as the second step. ADSP/SLPI before the modem first: Bjorn had ADSP up and still starved; kept as the third. Remoteproc coredump to name the task: far more work than one run with diag-router.

About
: modem-calls

Research
: modem-dog-hb-needs-diag

Scope
: walleye lane: its builders, its keeper

Tracked by
: walleye-modem-diag-router-in-image


<a id="2026-12-20-walleye-modem-tqftpserv-and-whole-logs"></a>
### 2026-12-20-walleye-modem-tqftpserv-and-whole-logs

Date
: 2026-12-20

Brief
: Next modem image: tqftpserv past the short-WRQ fix and every daemon's log whole; diag-router stays as it is, packet 28 is not answered; a run is judged by its first boot only

Decision
: The next image change is one behaviour change and one instrument repair, in one image: (a) tqftpserv from the pin 408ca1ed to eb4b9a0, which has 9ef11c0 (a short last DATA block of a WRQ is written and ACKed) and b3f1bf4; (b) stdout line-buffered in all four daemons and diag-router printing a failed write to the modem, so the logs are whole. diag-router stays at 29277ef and gets no handler for control packet 28. The run's verdict is read from the FIRST boot only (the read before the first recovery, or the first 'fatal error' line's distance from the first 'now up'): after a recovery the AP's services are not announced to the modem, so later boots prove nothing. The outcomes the run tells apart: 1. no DOG_HB past 120 s and mcfg.tmp written once - the tftp write loop was the starving task; diag-router stays, the item is done. 2. DOG_HB stays and the mcfg.tmp loop is gone - not tftp; the whole diag-router log now shows packet 28's bytes, whether the CMD socket connected and whether a write failed, and the next step is read from it (then ADSP and SLPI before the modem as stock, then the wlan protection domain's MSA-ready question of msm8998-mainline issue 15). 3. DOG_HB stays and the loop stays - the whole tqftpserv log shows the options and the failing step of the write. 4. a daemon is gone at the read - its log's last lines say why.

Why
: Stock Android's own diag driver has no id 28 and ignores unknown ids, as diag-router does (src-wahoo-44-diag), so 28 is not the cause and no patch for it has a source. The first boot died 16.04 s after up exactly as without diag-router, with DIAG connected; what is left visible in it is the mcfg.tmp loop, and our tqftpserv pin sits between the commit that brought write windows and the one that fixed their short last block - a fault reported with a modem crash elsewhere (issue 38). The loop counts recorded so far were buffer flushes, and diag-router's own words after its first line never reached the file: an instrument that was never proven. One image settles the cheapest candidate and repairs the instrument, so whichever way it goes the next read is of whole logs.

Rejected
: A diag-router handler for packet 28, or a later diag commit: no kernel or router source defines 28, stock skips it, and the six commits after 29277ef do not touch control packets; pmaports runs our very commit. Diag over rpmsg (RPMSG_CHAR + udev): the firmware's mask says SOCKETS and it did connect over QRTR 4097. A peripheral-specific setting: none found in any source. ADSP and SLPI before the modem now: no source ties them to this line (Bjorn had ADSP up and starved), far more image work; kept as outcome 2's second step. The logs repaired alone, tqftpserv left: a whole run spent to learn only what the same run with the bump also shows. tqftpserv bumped alone, logs left: outcome 2 or 3 would again end in a cut log. Fixing the name service's failed announce after recovery first: it only affects boots after the first; filed as its own item.

About
: modem-calls

Research
: modem-diag-packet-read

Amends
: 2026-12-20-walleye-modem-diag-router-first

Scope
: walleye lane: its builders, its keeper

Tracked by
: walleye-modem-image-whole-logs-tqftp


<a id="2026-12-20-the-slot-fall-back-takes-the-plan-osfact-packs"></a>
### 2026-12-20-the-slot-fall-back-takes-the-plan-osfact-packs

Date
: 2026-12-20

Brief
: The slot fall-back takes the plan osfact packs for a start left to itself, and reads the slot's tries from what osfact says in the run; the lab cuts no plan and declares no tries

Decision
: device.toml's start step says also_left_to_itself = true; procedures/slot-fallback-on-the-pixel-2.rs takes the pack's install-steps-left-to-itself.toml as it is (read, found to hand nothing over, held to its reviewed dry run) and bounds its wait by the retry count osfact says after set_active (1 to 7; anything else is no count). [procedures.slot-fallback-on-the-pixel-2] tries is gone. A run whose output does not say the count stops at the step that reads it and sends nothing more; its way back, not knowing the count, leaves the phone alone as long as 7 tries could last before the lab's way back restarts an image that answers.

Why
: One declaration, one pack: the plan a run takes is the one osfact wrote, so a change of osfact's plan form reaches the dry-run gate and not a cutter of our own (the gate stopped the procedure on 0.42.0 for that). The tries are the bootloader's own; the lab held a copy of what the phone printed once (1), which the phone itself now says in each run.

Rejected
: Keeping the cutter beside the packed plan (two makers of one plan). Keeping tries in device.toml as a fall-back when osfact does not say the count: a guess where a run should stop and be read. Waiting one try's bound in a way back that does not know the count (the programmer review's finding 1): the shortest wait, and a restart sent between two tries is not the phone's own fall-back. Judging the count against 1: osfact says it and never judges it, and the wait holds for any count a bootloader gives. Making tools/walleye-proven-image ask osfact's library for the plan a declaration packs, in this change: it needs osfact as a pinned dependency of that tool, a new edge that is orchestration's to add - named as a follow-up; until then that tool leaves the one word out of its text comparison.

About
: walleye-bootimage

Research
: slot-fallback-left-to-itself

Scope
: walleye's slot fall-back procedure and its builders

Tracked by
: walleye-slot-fallback-takes-the-hand-over-false-plan


<a id="2026-12-22-walleye-modem-fsg-oem-and-timed-logs"></a>
### 2026-12-22-walleye-modem-fsg-oem-and-timed-logs

Date
: 2026-12-22

Brief
: Next modem image: rmtfs answers fsg_oem_1/2 from the fsg copy; daemon log lines carry the kernel time; two reads, the first with diag-router own state - its stall is measured before it is patched

Decision
: One behaviour change and one instrument repair, in one image and its procedure. (a) rmtfs answers /boot/modem_fsg_oem_1 and _2 as the Mi 6 port does - from the ramdisk fsg copy, in the read-only shadow mode the image already runs, nothing on the phone. (b) Each line of the four daemon logs carries the kernel monotonic time, so it lines up with dmesg. (c) The procedure reads twice - once within 12 s of the first "now up", once after 120 s - and the first read holds diag-router /proc/PID/syscall, its state from /proc/PID/stat and /proc/PID/stack: arm64 syscall 2 (io_submit) there is the stall, seen before the crash. diag-router, tqftpserv and the tftp files stay as they are. Judged by the first boot only. Outcomes: 1. no DOG_HB past 120 s - the fsg_oem refusal was the starving wait; the item is done, the rmtfs entry goes upstream through the coordinator. 2. DOG_HB stays and the first read shows diag-router in io_submit (or failed writes timed before the crash) - the flow-control stall is real: next image, diag-router whose reads never wait on its writes, tried first by not queuing the 25 msg masks. 3. DOG_HB stays and diag-router is not stalled before the crash - not diag: /readonly/mbn served from the phone own /vendor/mbn as stock does, then the wlan protection domain (issue 15), then ADSP and SLPI before the modem. 4. a daemon is gone at a read - its last timed lines say why.

Why
: Of the four signs three are survived elsewhere or ignored by stock, and the fourth - the failed writes - is by source a stall whose start the untimed logs cannot place: an instrument question, answered by a read of diag-router state at no cost in behaviour. The one refusal left that somebody on this SoC reports as the fix for this very line is fsg_oem (Mi 6), and walleye dies 16.04 s after up with or without diag-router, which a wait outside diag explains at least as well. So the run changes the reported fix and measures the stall: whichever way it goes, the next step is read, not guessed.

Rejected
: Patching diag-router first (skip the msg masks, or a writer thread): its stall is inferred from untimed logs and may be a symptom; OnePlus 5 runs the same commit; the read of its state settles it without a behaviour change. Serving /readonly/mbn first: stock does serve it, but others note the refusal with the modem staying up; kept as outcome 3. A 4-byte ruleset: no source says what it holds; porthole runs it empty. A handler for packet 28: defined nowhere. fsg_oem from empty files (porthole): unproven there and the size the modem expects is not known; the fsg mapping is the one reported to work. Both rmtfs and diag-router changed in one image: two behaviour changes, the run could not say which helped. ADSP and SLPI first, or the wlan domain first: no source ties them to a fix; kept as outcome 3.

About
: modem-calls

Research
: modem-run-41-logs-read

Amends
: 2026-12-20-walleye-modem-tqftpserv-and-whole-logs

Scope
: walleye lane: its builders, its keeper

Tracked by
: walleye-modem-image-fsg-oem-timed


<a id="2026-12-23-walleye-charger-root-waits-for-its-pins"></a>
### 2026-12-23-walleye-charger-root-waits-for-its-pins

Date
: 2026-12-22

Brief
: The charger-online root is not run on the phone unpinned: it waits for osfact to keep the step-2 root's pinned apks, so the root changes by one check only

Decision
: walleye-charger-online-on-the-proven-root stays in progress, waiting on docs item osfact-keeps-a-root-s-pinned-apks (lab-tools). The candidate root packed without pins (proven-4-lease/pack-charger, rootfs 8be70f14) is not given a go.

Why
: Research charger-online-root (#2020): Alpine has dropped busybox r32, apk-tools 3.0.12 and mdev-conf r1, which step 2's root 8b06d486 pins; the unpinned root also brings busybox r35, apk-tools 3.0.14, mdev-conf r2 and lpoco-health 0.61.6. A run of it would change four things beside the check, so a charger-online fail could not be told from a package change. The root boots from system_a, so the run is also a slot-a write and set_active, the step-2 path, for a read-only check.

Rejected
: A keeper run of the unpinned root now: its outcomes could not tell a charger fail from the four package changes, and it spends a slot-a write. Waiting with no item filed: the gap is lab-tools', filed the same day.

About
: walleye-bootimage

Research
: charger-online-root


<a id="2026-12-23-walleye-modem-timed-by-awk-120-s-is-uptime"></a>
### 2026-12-23-walleye-modem-timed-by-awk-120-s-is-uptime

Date
: 2026-12-23

Brief
: Modem image: logs timed by the ramdisk busybox awk from /proc/uptime; 'after 120 s' is the phone uptime; rmtfs table asked on the host through a C shim of its own storage.c

Decision
: Three choices made while building item walleye-modem-image-fsg-oem-timed, the builder own, for the walleye coordinator to overrule. (1) The time before each daemon log line is put by the ramdisk own busybox awk (build/initramfs-modem/log-timed.awk) reading /proc/uptime when the line arrives: no new program in the image, 1/100 s. (2) The second read waits for 120 s of the phone uptime - the clock of dmesg and of the timed logs - not 120 s after the modem up. (3) The built rmtfs is not run on the host; its patched storage.c is asked through a 60-line C program built by the daemons compiler (rmtfs-storage-open), and every judgement is in the Rust tool walleye-rmtfs-fsg-oem.

Why
: (1) The decision asked for the least way that keeps the logs whole and line-buffered; the daemons files stay as they are but rmtfs, and walleye-modem-logs-whole reads the same pipe on the built files. (2) The 180 s init window: up came at 24.26 s in run 41, so 120 s after it is 144 s and the ids read no longer fits the guards; the run item proof says 'a dmesg read after 120 s'. (3) rmtfs binds QRTR port 14, which the host kernel gives only with CAP_NET_ADMIN (net/qrtr/af_qrtr.c); no root on the lab host for a builder.

Rejected
: A static Rust stamper (exact to the microsecond): a new binary and a cross build for what 1/100 s answers. Stamping inside the daemons (the constructor object forking a reader or a thread): changes every daemon. Daemon output to /dev/kmsg: rate-limited by default and the logs leave their files. busybox ts: its clock is the wall or its own start, not the kernel. For the rmtfs proof: a Rust program linking storage.o by FFI - practice 21 asks for it (the programmer review named the C file), but it needs a static aarch64 Rust build that links musl objects, which the lab does not have (build-reboot-bin.sh links glibc); raised to the coordinator as a gap, the C file only passes one question on. Running rmtfs in a VM or as root: not a builder to do. 120 s after the up: does not fit the window with the ids read.

About
: modem-calls

Research
: modem-fsg-oem-timed-built

Amends
: 2026-12-22-walleye-modem-fsg-oem-and-timed-logs

Scope
: walleye lane: its builders, its keeper

Tracked by
: walleye-modem-run-with-diag-router


<a id="2026-12-23-walleye-modem-read-mode-and-chosen-radio"></a>
### 2026-12-23-walleye-modem-read-mode-and-chosen-radio

Date
: 2026-12-23

Brief
: Next on walleye's modem: read, changing nothing, the operating mode and /chosen/radio on both systems; the factory-test mode comes before any SIM; no mode set, no slot switch yet

Decision
: (1) The SIM question is closed for now: none is in the tray (the author's word, and the modem's own slot status), slot 2 is taken as the embedded SIM; failed/sim-missing is ModemManager's ordinary answer and needs no fix. (2) The open fault is the modem's factory-test mode with no bands: it stands before registration whatever SIM comes. (3) The next phone step is one read on each system, nothing changed - walleye-modem-mode-and-radio-read - after the builder adds the reads and a failing modem-operating-mode check (walleye-modem-mode-reads-built). (4) By its outcome: write the HTC radio SMEM item as stock does (walleye-modem-htc-radio-smem), or drop that lead. (5) The no-SIM goal gains one line: the modem reports a mode other than factory-test and non-zero bands.

Why
: Run 42's log, read whole: DMS operating mode factory-test, an empty radio interface list, no modes, no bands. The stock kernel hands the modem a run mode through SMEM that our kernel never writes - the one difference found that is per boot and ours; it costs one read to test. Others who asked a modem in factory-test for online got InvalidTransition. The author's order stands: stock Android is the reference.

Rejected
: Ask for online with qmicli now: a state change on a guess, refused elsewhere from factory-test, and it would hide the cause if it worked. Switch the active slot to the embedded SIM: a write to the modem's file system that proves only the card path, and with no profile ModemManager still fails. Wait for a SIM from the author: a SIM would not register in factory-test; the wait stays on the call items only. Build the SMEM writer at once: its values are not read yet. Treat missing RF calibration as the cause: the ids load and fs1 is read; kept as the fallback if the SMEM lead closes.

About
: modem-calls

Research
: modem-after-up-read

Amends
: 2026-11-27-walleye-modem-stock-android-reference-no-sim-goal

Scope
: the walleye lane: its coordinator, keeper, builder and research leads

Tracked by
: walleye-modem-mode-and-radio-read


<a id="2026-12-23-osfact-pin-asked-of-the-installer"></a>
### 2026-12-23-osfact-pin-asked-of-the-installer

Date
: 2026-12-23

Brief
: osfact's pin is asked of bin/install-osfact.sh (verb pin); no test reads its version line as text

Decision
: A host test that needs the pinned osfact release runs: env -u OSFACT_VERSION sh bin/install-osfact.sh pin. The version line stays as rhizoid's edge matches it.

Why
: Patrol's sign of 2026-12-23 (look-around-first, Ask the model): four tests re-derived the pin by sed. The installer is the pin's reader (docs decision 2026-11-23-pins-stay-with-their-readers) and can answer with or without a rhizoid edge.

Rejected
: Asking rhizoid (rhizoid bump): its osfact edge to this lab is held since 2026-12-22, so it lists no such pin today, and a host test would need docs' graph beside the lab. Reading the version out of the path the installer prints: text again, and it installs. bin/install-bringup.sh gets no pin verb here: nothing reads its line by text.

About
: walleye-bootimage

Research
: pin-asked-of-installer

Tracked by
: walleye-install-test-reads-the-pin-by-sed


<a id="2026-12-23-walleye-htc-radio-item-by-a-built-in-driver"></a>
### 2026-12-23-walleye-htc-radio-item-by-a-built-in-driver

Date
: 2026-12-23

Brief
: The HTC radio item is written by a small built-in driver on the bootloader's htc,htc_radio_smem node, in an image of its own (modem-radio) beside modem-defconfig

Decision
: topic/htc-radio-smem: a platform driver in drivers/soc/qcom bound to the node the phone's dtbo adds, allocating item 134 for any host and filling it from /chosen/radio; QCOM_HTC_RADIO_SMEM=y in build/walleye.config; list ufs-off-modem-radio; image [images.modem-radio], run with WALLEYE_BOOT_IMAGE=modem-radio. [images.modem-defconfig] and the procedure tables stay as they are until a run shows which image the modem work goes on with.

Why
: Stock does it this way and the node is already on our live tree; mainline's other SMEM writers are platform drivers of the same shape; built in, the item is there before modem-up starts the modem, with no module order to keep. A second image keeps run 44's image as the control: one change between the two.

Rejected
: Writing from qcom_q6v5_mss's start path: vendor data in a generic driver, a larger change, for an order the init already gives. A node of our own in the board dts: the bootloader's node is there, a second one would probe twice. A module: it would have to load before modem-up, one more thing a run could get wrong. Replacing modem-defconfig's bytes: the control would be gone. No new check in tests/health/base/modem-up.sh for the dmesg line: no phone has printed it yet, and a check is tested on captured text; the run's dmesg is read by the keeper and the line becomes a fixture then.

About
: modem-calls

Research
: htc-radio-smem-built

Tracked by
: walleye-modem-htc-radio-smem


<a id="2026-12-23-walleye-radio-item-moves-the-modem-out-of-factory-test"></a>
### 2026-12-23-walleye-radio-item-moves-the-modem-out-of-factory-test

Date
: 2026-12-23

Brief
: Run 45 between outcomes (a) and (b): the HTC radio item moves the modem out of factory-test (bands listed), and it reads 'shutting-down'; the item is done, the mode is the next read

Decision
: walleye-modem-htc-radio-smem is done: its proof's aim, the modem out of factory-test, is met; the item is written at 1.04 s and the bands are now listed (GSM, WCDMA, LTE 1..66; run 44: none). The causation stays inferred: beside the item the image changed by clang 23.1.7 and today's walleye.config. modem-operating-mode still fails, now on 'shutting-down' (HW restricted no) at 84 s and 120 s; what that mode means with no SIM in slot 1 and nothing set goes to a research item before any setting is tried. The upstream item htc-radio-smem is reworded from run 45 before any sending: the driver moves the modem out of factory-test, not 'stays in factory test without the item' alone.

Why
: Run 45 (#2072): 28 of 28, image af5cbe0d hashed, RAM only; no DOG_HB, 62 QRTR services, ModemManager failed sim-missing. The go named (a) for online or low-power and (b) for factory-test; the modem landed on neither, so the coordinator places it.

Rejected
: Calling it (b) and closing the SMEM lead: the mode did change and the bands appeared, which the item's absence never showed. Asking for online with qmicli now: a guess before the mode is read.

About
: modem-calls

Research
: modem-run-45-radio-item


<a id="2026-12-23-walleye-modem-mode-is-ours-to-set"></a>
### 2026-12-23-walleye-modem-mode-is-ours-to-set

Date
: 2026-12-23

Brief
: 'shutting-down' is where the modem waits for a client; the next phone step sets low-power, then online, once, with the refusals named beforehand; the check's wanted modes stand

Decision
: The mode is ours to set, as the RIL sets it on Android. Next phone step, one RAM boot of the modem image with a set step added to the modem run after its first read: (1) qmicli --dms-set-operating-mode=low-power, read the mode; (2) qmicli --dms-set-operating-mode=online, read the mode, the serving system and the signal; each answer kept whole. Outcomes: (a) both accepted, mode online - modem-operating-mode passes; next a SIM in slot 1 and ModemManager's enable. (b) low-power accepted, online refused (DeviceNotReady, InvalidTransition, Internal or another, the word kept) - the check passes on low-power; next a read of what online waits on (FCC auth, the card, stock's order). (c) low-power refused - the word kept, online still asked once; accepted is (a) with that note. (d) both refused - mode 5 is not left by DMS from here; next the stock read and Android's order. The modem down or a DOG_HB after a set ends the run as its own outcome (e). Before the boot, on stock Android, read only: dumpsys telephony.registry's service state and the airplane setting, so stock's radio state with no SIM is known. modem-operating-mode's wanted modes stand: online or low-power is a modem a client has taken up; shutting-down fails until our side does, and that fail now names our missing step, not a fault of the modem. ModemManager moves to a version that reads mode 5 (31cbf9c1 or later): a build item, not a gate for the run.

Why
: Research modem-shutting-down-read: ModemManager read mode 5 at 59.05 s, before any other client, and no Set was sent in run 45 (measured); ModemManager never enables a failed modem and no libqmi tool sets a mode unasked (source); qcril sets the mode at boot and reads 5 as radio off; msm8953, msm8916 and sdm845 phones under mainline show the same mode at start. Low-power first: it keeps the radio off, passes the check by itself, and tells whether mode 5 can be left at all before online's own unknowns (no SIM, FCC auth) are mixed in.

Rejected
: Online alone, at once: one refusal would not say whether mode 5 or online is the trouble. Waiting for a SIM so ModemManager enables it: needs hands, and 1.24.2 cannot read mode 5, so two unknowns in one try. Passing the check on shutting-down: it is radio off with no client, not a modem in use, and SIM reads may fail in it (Fairphone 3+). Reading stock's mode with a QMI client on Android: needs root on stock, which the reference does not have; dumpsys gives the radio state without it. FCC auth before any refusal: a guess.

About
: modem-calls

Research
: modem-shutting-down-read

Tracked by
: walleye-modem-set-mode-run


<a id="2026-12-23-walleye-gadget-up-moves-to-rust-phone-reads-stay-glue"></a>
### 2026-12-23-walleye-gadget-up-moves-to-rust-phone-reads-stay-glue

Date
: 2026-12-23

Brief
: Of the shell the drift round counted: the host's gadget-up wait moves into the Rust steps; the phone-side reads, modem-up's mode parse and log-timed.awk stay as phone-side glue

Decision
: tests/host/gadget-up.sh moves into procedures/steps as one Rust step in place of the four copies of the_gadget_is_up (its wait for the host's route through the gadget's interface, then the ping, bounded, the stop naming the host address) - it runs on the host, where the Rust already drives it. Stay: modem_reads.rs's FIRST, SECOND, CHOSEN_RADIO, REST, DIAG_ROUTER strings and tests/health/base/modem-up.sh's mode_asked/mode_logged run on the phone's ramdisk, which has busybox and no Rust program of ours; each loop stays bounded and its words are proven by the host tests that already parse their output; log-timed.awk keeps its own decision (2026-12-23-walleye-modem-timed-by-awk-120-s-is-uptime).

Why
: Practice 21: logic in Rust where a Rust program already runs; the phone side runs from a busybox ramdisk where a static Rust reader would be a new binary in every modem image, for reads the host already checks. The builder of #2046 named gadget-up's two polling loops as the next change of substance.

Rejected
: A static Rust reader for the phone side now: one more binary in the image beside a working, host-proven read, while the modem work is in flight. Leaving gadget-up as shell: it is host code beside the Rust that calls it.

About
: walleye-bootimage


<a id="2026-12-23-walleye-cleanup-takes-a-groups-readers-with-it"></a>
### 2026-12-23-walleye-cleanup-takes-a-groups-readers-with-it

Date
: 2026-12-23

Brief
: A cleanup landing takes with its group the entries of later groups that stand only on what it removes; steps modules the way back uses stay whole

Decision
: Landing 1 of walleye-lab-cleanup (group own-ufs-root-stage2) also took out, from later groups: cmdline-cut-c1 with its rehearsal, tables and steps module cmdline_cut.rs (group try-cmdline-cut, whole: its image was this group's debug image); install-boot with its rehearsal and tables (two of own-alpine-root-stage1's members: their image was this group's production image); tests/host/ramroot-init.sh (of try-alpine-ramroot: it compared its init with build/initramfs-root/init). Kept whole: steps rootfs_boot.rs, rw_write.rs, wdt0.rs and flash_boot.rs with the Try variants their tests' stand-ins read, since the slot fall-back and the modem boot use them; shedding their stage 2 kinds is item walleye-steps-shed-the-stage-2-kinds. Tests that read a removed file were removed where their subject went (three rehearsal-entry tests, the init loop of the flash gate's test, the manifest-does-not-declare-2477 test) and re-pointed to the kept past manifest tests/fixtures/device-toml/at-463f383b.device.toml where the function they prove stays (the rw recipe's header test, the slot guard's line, the go gate's 64 hex; the budget tool's long-header and no-why cases); the budget tool's tests on the live manifest moved to image slpi. build/build-initramfs.sh lost its ufs-root modes; the five kernel selftests append to walleye-wdt.config. The group's six items are dropped, not done, each with what was not measured.

Why
: The inventory's groups are landings that CAN go together, and its README asks that no kept entry read a removed one: the three images could not leave while a procedure's table named them, and CI walks every procedure's dry run. The item's bounds were kept: nothing on the lab disk or the phone was touched, removal not archive, the Top's ruling that items closed by inference are dropped with what was not measured. Measured after the change: steps 778 tests, the budget tool 9, bin/attended check 26 procedures ok, the three named dry runs pass, root 8b06d486 packs byte-equal from its kept packages (and main's declaration to 50fa1f0a, as before).

Rejected
: Keeping the debug and production images (and their recipe controls) until their procedures' own groups land: leaves most of the group in, against largest-first. Leaving the procedures with a table that names no image: their dry runs fail in CI. Excising the rw-write and wdt0 kinds from rootfs_boot.rs in this landing: a refactor of the code the way back runs, wider than a removal; it gets its own item and review.

About
: walleye-bootimage

Research
: walleye-lab-inventory

Scope
: google-walleye-lab; walleye-builder, the walleye coordinator

Tracked by
: walleye-lab-cleanup


<a id="2026-12-23-walleye-modem-run-stops-on-an-empty-tray"></a>
### 2026-12-23-walleye-modem-run-stops-on-an-empty-tray

Date
: 2026-12-23

Brief
: The modem run's first check reads gsm.sim.state on stock Android; only ABSENT stops it as an empty tray, a read not answered stops it as not read, any other state goes on

Decision
: procedures/modem-boot-on-the-pixel-2.rs begins with one adb read, getprop gsm.sim.state (steps/src/sim_tray.rs), before the battery, the images and the bootloader; it sets nothing and keeps no file (the run's own output holds the line). Every state ABSENT: the run stops there, naming the empty tray. adb not answering, or an answer holding text that is none of the eleven state names (adb's own '*' lines of a starting server are skipped): the run stops as 'not read' - it starts with the phone on Android. Any other state (READY, LOADED, PIN_REQUIRED, NOT_READY ...) or an empty property ('not known yet') lets it go on: the run's own card read (modem_card.rs) judges the card. The rehearsal is unchanged: it needs no card. A modem run without a card is no longer this procedure's. The UICC slot status the item names 'if it reads' is not read.

Why
: The item's word (the Top, 2026-12-23): ABSENT stops the run before anything else, the go not used. ABSENT is what this phone printed with no card in (research modem-run-43-stock-radio, the fixture); the other names are Android 11's IccCardConstants.State (source aosp-11-icc-card-constants), whose iccCardExist() holds for all of them but UNKNOWN - none printed by this phone yet, so none is judged. The programmer review found the read is the run's first adb call, so adb's server-start lines can stand beside the answer (host::run joins both streams): the answer is parsed into the known names, never compared whole.

Rejected
: Stopping on every answer that is not READY or LOADED: NOT_READY and UNKNOWN are passing states Android names with a card in (radio powering on), and no capture of this phone says which it prints when; a run refused with a card in would cost the author a visit. Reading after 'the phone is on Android' (step 8): the tray would be read after five host checks and a possible fastboot reboot, not first. The UICC slot status beside the property: no captured form of it on this phone, and the property alone answered in run 43. A setting to run without a card: nobody asked; the next runs are card runs.

About
: modem-calls

Research
: modem-run-43-stock-radio

Scope
: google-walleye-lab: procedures/modem-boot-on-the-pixel-2.rs, the keeper that runs it

Tracked by
: walleye-modem-run-reads-the-tray-first


<a id="2026-12-23-walleye-cleanup-takes-an-answered-look"></a>
### 2026-12-23-walleye-cleanup-takes-an-answered-look

Date
: 2026-12-23

Brief
: A cleanup takes out an attended look that research answers, though an item waiting on the author still names it in its proof; the item is left for the queue triage

Decision
: Landing 2 of walleye-lab-cleanup removed display-at-boot-on-the-pixel-2, display-stripes-on-the-pixel-2 and image l7, although items walleye-display-at-boot, -look-b2 and -stripes-try-held name them in their proofs or waits. The items are not touched: the landing's brief leaves an item that waits on the author or a person, while the queue triage (PR #2117) left the same items to the cleanup, so who closes them is not settled. walleye-display-backlight-sysfs-write, left too, names image B1, which stays.

Why
: The looks are answered: research walleye-display-l7-looks-seen (kernel log and four held stripes, seen by the author) and walleye-proven-2-root-run-28-author-witness-console-font-not-activated (the display at boot). The inventory's verdict for both procedures is remove, and the author's words of 2026-12-23 are that agents do not stall on him for what they can research and design.

Rejected
: Keeping the two procedures and l7 until the triage closes the items (the inventory README's rule for a kept item's proof): the group would shrink to the item drops and one test, and a look nobody will ask for would stay walked by CI. Editing or dropping the four items here: the landing's brief says to leave them.

About
: walleye-bootimage

Amends
: 2026-12-23-walleye-cleanup-takes-a-groups-readers-with-it

Scope
: google-walleye-lab; walleye-builder, the walleye coordinator, the queue triage

Tracked by
: walleye-lab-cleanup


<a id="2026-12-23-walleye-own-key-research-is-design-the-relock-is-direction"></a>
### 2026-12-23-walleye-own-key-research-is-design-the-relock-is-direction

Date
: 2026-12-23

Brief
: walleye's own-key verified boot: the research and proposed decision are design, waiting on nothing of the author; only the relock is his word on direction

Decision
: Item walleye-verified-boot-own-key's research and proposed decision are design work, done when bring-up is over with nothing of the author asked. Relocking the bootloader with our key is a word on direction that is his, asked only with the research's proposed decision in hand, never during bring-up.

Why
: The author asked for it (2026-11-19, relayed by the Top); the Top's rule of 2026-12-23 lets only hands, money, a post under his name and a word on direction wait on him. What to build and how is design; whether to relock - it ends the fastboot-boot tries the lane runs on and risks the phone if OEM unlocking is not reachable - is his.

Rejected
: All of it as direction, waiting on his go before any research: it stalls work a session can do (his words, 2026-12-23). All of it as design, relocking on a session's judgment: the relock is irreversible in practice for a lab phone and changes what the lane can do; that choice is his.

About
: walleye-install-stage-decision

Scope
: walleye lane; item walleye-verified-boot-own-key

Tracked by
: walleye-verified-boot-own-key


<a id="2026-12-23-walleye-modem-run-is-told-the-card"></a>
### 2026-12-23-walleye-modem-run-is-told-the-card

Date
: 2026-12-23

Brief
: The modem run is told what to expect of the SIM tray: WALLEYE_MODEM_CARD=required or none; a run without the word stops at check 1, and none skips the card reads

Decision
: The entry resolves WALLEYE_MODEM_CARD once, declared with argenv (steps/src/sim_tray.rs choice, beside WALLEYE_BOOT_IMAGE). required: check 1 is as #2120 left it - ABSENT stops the run. none: the tray is read and said, nothing it says stops the run (an empty tray, a card named, a read that failed), and the card step reads nothing. Not said: check 1 stops before asking the phone anything and names both words. Another word, or a misspelled variable, is refused before any step. The tray's line is kept in the run's sim-tray.txt whichever way it goes. The rehearsal takes no word: it has neither the tray check nor the card step. Amends the earlier decision's 'a modem run without a card is no longer this procedure's'.

Why
: The coordinator's item (2026-12-23): the no-SIM proofs (scan, signal) and the modem-radio runs must run again, by an explicit word of the go, with no default that guesses. Host tests: required with the phone's own printed ABSENT stops, none goes on over it, the word missing stops naming it; the dry run lists the read first with either word (34 steps).

Rejected
: Unset meaning required: my first build - the item rules it out, a go that forgot the word would look like a card run. A key in device.toml [procedures.modem-boot-on-the-pixel-2]: the expectation is the run's, not the phone's, and changes from go to go. A flag of the procedure's own: the runner refuses flags it does not declare (as boot_image.rs says of the image). Stopping a none run when a card is named: nothing was asked of it, and the card reads are skipped all the same.

About
: modem-calls

Amends
: 2026-12-23-walleye-modem-run-stops-on-an-empty-tray

Scope
: google-walleye-lab: procedures/modem-boot-on-the-pixel-2.rs; the keeper and the go that run it

Tracked by
: walleye-modem-run-takes-the-card-expectation


<a id="2026-12-23-walleye-glass-read-by-the-panel-s-own-answer"></a>
### 2026-12-23-walleye-glass-read-by-the-panel-s-own-answer

Date
: 2026-12-23

Brief
: The glass is read by the panel-s own answer - TE rate and DCS 0x0A - beside the fb0 hash, the pipe CRC and no DSI error; first on a known case, lit then blanked; a camera is the author-s choice

Decision
: A look at the Pixel 2-s glass is replaced by one reading with five signs, all taken over the existing shell: (a) /dev/fb0 sha256 equals the frame sent; (b) the CRC of the pipe (crtc crc, source auto) is stable for a still frame; (c) the vsync count of the encoder runs at the panel-s 60 per second while a vblank user holds it, the TE sign; (d) dmesg has no dsi_err_worker, underrun or frame-done timeout line; (e) once our panel driver reads it, DCS 0x0A has display-on and sleep-out set. First step, with no kernel change: signs a-d read on a known case - an image of the kind the author saw lit (research walleye-display-defconfig-glass-witnessed), then the same boot blanked (fb blank), the reading must differ; and Android-s own reference for 0x0A and battery current, screen on then off. The reading says "lit by the panel-s answer"; it never says light was seen.

Why
: The item asks the cheapest way proven on a known case. Signs a-d cost no kernel work and no money: debugfs CRC, the encoder status and dmesg are in v7.3 as walleye builds it. The TE rate and 0x0A are the only software signs that come from the panel itself rather than from the SoC; the biggest unknown - whether any sign differs between lit and blank on this panel - is settled by one keeper run. Research walleye-glass-by-machine.

Rejected
: fb0 readback alone (run 33): proves the frame, not the glass - kept as sign a. Pipe CRC alone: a signature inside the SoC, untested by anyone on msm8998 or a command-mode panel - kept as sign b. Writeback capture: msm8998-s DPU catalog has no writeback block. Battery current white against black: the one cheap physical sign, but the fuel gauge-s current resolution is not known and it is slow and noisy - read once on Android in the reference run, taken up only if the numbers separate. Surya face to face: needs hands for a placement that is the opposite of the NFC back-to-back one, and runs on surya-s Android. A USB webcam (about EUR 20-40, a mount made once): the only way that proves the picture and the light; it is money and hands, so it is put to the author as a choice with this reason, and nothing waits on it.

About
: walleye-display-s6e3fa5

Research
: walleye-glass-by-machine

Scope
: walleye lane: keeper, builder, coordinator; the look items of walleye-display-s6e3fa5

Tracked by
: walleye-glass-read-known-case


<a id="2026-12-23-walleye-userdata-holds-surya-way-back-tell-surya-before-a-wipe"></a>
### 2026-12-23-walleye-userdata-holds-surya-way-back-tell-surya-before-a-wipe

Date
: 2026-12-23

Brief
: The Pixel 2's userdata holds surya's way back; no walleye run wipes, resets or formats userdata without telling surya's lane first

Decision
: The copy at /data/local/tmp/surya-way-back/surya-way-back.tar.zst (688858621 bytes, sha256 f1a46ab7ae5697d3ddcbd2eeeef0c63cfbfcdf7e3d4a7cccda968f2fddb0d98d) stays there. Before any fastboot -w, erase or format of userdata, a factory reset, or a slot write that takes userdata with it, walleye's coordinator tells surya's coordinator first and the copy is moved or surya's lane says it is no longer needed. A go that could reach userdata names this decision.

Why
: Run 50 (#2143) put the copy there, its sum equal before and after a restart; the lab machine has one disk, so the Pixel is the only other medium (the Top 2026-12-23); surya-lab research surya-way-back-two-places points to it, and surya's flashing page says to ask walleye's lane for the archive if the disk is lost.

Rejected
: No rule, trusting that no walleye procedure wipes userdata today: a later procedure or a factory reset could, and the copy would vanish unseen.

About
: walleye-bootimage

Research
: walleye-way-back-copy


<a id="2026-12-23-walleye-charger-restart-gate-is-overtaken"></a>
### 2026-12-23-walleye-charger-restart-gate-is-overtaken

Date
: 2026-12-23

Brief
: The charger restart gate of 2026-11-18 is overtaken: its tries are closed, restart-check.sh is out, and the proven root with the charger built in came back by sysrq b (run 47)

Decision
: Decision 2026-11-18-walleye-restart-gate-before-charger-try binds nothing any more: no image has to pass tests/host/restart-check.sh before it is tried. The script and its selftest are removed (walleye-lab-cleanup, landing 6). A try of a charger-probing image keeps the way back its own plan or procedure declares.

Why
: The gate's scope is the tries of c4, c5 and c6: c5 ran and passed (research walleye-c5-tried); c6 and c4 are dropped as moot by the coordinator's word of 2026-12-23. The charger is online on the proven kernel, where its driver is built in, and that run came back by sysrq b (research charger-root-run-47). NOT measured: c6 and c4, so the cause of c3's hang is still not known (research walleye-c3-hang-how-it-stands).

Rejected
: Keeping restart-check.sh for a decision whose tries are all closed: no image left to gate, and every proven kernel probes the charger, so read literally the gate would hold them all. Leaving the decision as it was: a standing rule would name a script that is gone.

About
: walleye-first-fastboot-boot

Research
: charger-root-run-47

Supersedes
: 2026-11-18-walleye-restart-gate-before-charger-try

Scope
: google-walleye-lab; walleye keeper, builder

Tracked by
: walleye-lab-cleanup


<a id="2026-12-23-walleye-proven-1-health-procedure-goes"></a>
### 2026-12-23-walleye-proven-1-health-procedure-goes

Date
: 2026-12-23

Brief
: The proven/1 health procedure goes: the root's suite read through osfact's install is how a proven root's health is read

Decision
: Cleanup landing 8 removes procedures/proven-1-health-on-the-pixel-2.rs, its table and its steps module. The sentence of 2026-12-02 that the procedure stays as the ramdisk-shell check of the three kernel-side checks no longer holds; the rest of that decision stands. The three checks stay as tests/health/base files; the host tests of display-boot-clean.sh and kernel-from-proven-list.sh moved to tools/walleye-health-roots.

Why
: The Top's ruling on the cleanup (item walleye-lab-cleanup): proven-1-health is removed if no open item names it, and none does (searched 2026-12-23). kernel-from-proven-list and touch-axes are in the composed root's own suite (parts/lab/health.toml), and the display try and glass read judge display-boot-clean's signs.

Rejected
: Keeping the procedure as CI-guarded code no item waits on: the ruling's condition for keeping it (an open item naming it) is not met. Removing the moved host tests with the procedure: the checks stay, so their proof stays.

About
: walleye-bootimage

Amends
: 2026-12-02-walleye-root-suite-read-through-osfact-install

Scope
: google-walleye-lab; walleye-builder, the walleye coordinator and keeper

Tracked by
: walleye-lab-cleanup


<a id="2026-12-23-walleye-modules-expected-from-the-image"></a>
### 2026-12-23-walleye-modules-expected-from-the-image

Date
: 2026-12-23

Brief
: The modules a display boot must load are the image's own /display-modules.list, read from the image file, in the dry run too; no count is kept in any table

Decision
: procedures/steps/src/image_modules.rs reads the list from the declared image's ramdisk; display-smmu-on, osfact-display-nfc, glass-read and its rehearsal expect every name of it to say ok; the modules and modules_of_IMAGE keys are gone from device.toml.

Why
: Two keeper runs stopped on a count that was not the image's (display-defconfig run 1, glass read run 51: 15 loaded, 12 expected, though modules_of_IMAGE said 15 in another procedure's table). The coordinator's item walleye-module-count-from-the-image asked for the root fix.

Rejected
: A count per image in each procedure table (the decision this replaces): every procedure must remember to take it, and one did not. Reading the list only from the booted phone's /display-modules.list: the dry run could not refuse before a boot.

About
: walleye-display-s6e3fa5

Research
: walleye-module-list-read-from-image

Supersedes
: 2026-11-30-walleye-display-modules-per-image-flat-key

Scope
: walleye display procedures

Tracked by
: walleye-module-count-from-the-image


<a id="2026-12-23-walleye-cleanup-takes-what-of-rootfs-nothing-reads"></a>
### 2026-12-23-walleye-cleanup-takes-what-of-rootfs-nothing-reads

Date
: 2026-12-23

Brief
: The cleanup takes rootfs/'s unread files and leaves its pins, which one kept host test reads; dt/ stays whole

Decision
: Landing 9 of walleye-lab-cleanup removed rootfs/packages, rootfs/runlevels and rootfs/overlay, and kept rootfs/pins with its README: tests/host/qrtr-lookup.sh reads the qrtr row of pins. dt/ is kept whole: build/build-kernel.sh, build/gen-overlay-stubs.sh, tools/walleye-tas2557-builds and tests/host/audio-adsp-q6-builds.sh read it.

Why
: The item's ruling takes rootfs/ and dt/ last, once nothing kept reads them, and this is the last group landing. Nothing kept reads those three, and no open item names them. The inventory's one doubt about them - whether system_a still holds the root they made - is answered by the record: run 38 wrote the composed root to system_a and read it back equal after it ran (research step-2-run-38-root-boots).

Rejected
: Keeping rootfs/ whole until the qrtr row has another home: three parts with no reader would stay only for their folder's sake. Moving the qrtr row in this landing so the folder could go: a change to a kept test, not a removal.

About
: walleye-bootimage

Research
: walleye-lab-inventory

Amends
: 2026-12-23-walleye-cleanup-takes-a-groups-readers-with-it

Scope
: google-walleye-lab; walleye-builder

Tracked by
: walleye-lab-cleanup


<a id="2026-12-23-the-panel-s-on-demand-power-mode-read-is-a"></a>
### 2026-12-23-the-panel-s-on-demand-power-mode-read-is-a

Date
: 2026-12-23

Brief
: The panel's on-demand power-mode read is a carried topic of its own; the read after display on never fails prepare

Decision
: The upstreamable half (DCS 0x0A read after display on, an error line when display-on or sleep-out is not set) is a commit of topic/walleye-panel-s6e3fa5. The lab's on-demand read (debugfs power_mode) is topic/panel-power-mode-debugfs, one commit on the panel topic, held (upstream item panel-power-mode-debugfs), and an entry of list ufs-off-panel-series. A failed read or a panel that says it does not show is logged; prepare still succeeds. An unprepared panel is not asked. The file gives the read's own return code beside the value; the DSI host's error status stays the log's dsi_err_worker line.

Why
: A topic is one upstream series alone (MAP.md, the kernel's branches): send-back drafts the whole branch, so a lab-only commit on it would go into the draft. Whether a DSI read returns on our host is not known yet, and the display works today without it, so a read that fails must not take the picture away. With the panel unprepared its DSI host may be down (stock Android: no value and DSI clock -110 with the screen off, research walleye-glass-android-ref). A panel driver has no call that returns the host's ack/error status.

Rejected
: Both commits on topic/walleye-panel-s6e3fa5 (the item's wording): the carried commit would ride into every send-back draft. Failing prepare on a bad read: it would turn a working display dark on a host whose read path does not work. Reading DCS 0x05 (the panel's DSI error count) beside 0x0A: the read clears the count, and nothing asks for it yet. A new list for the debugfs topic: one more tag to keep in step for one carried commit.

About
: walleye-display-s6e3fa5

Research
: walleye-panel-power-mode-image-built

Tracked by
: walleye-panel-power-mode-read


<a id="2026-12-23-ram-boot-leaves-marks-refused-image-does-not"></a>
### 2026-12-23-ram-boot-leaves-marks-refused-image-does-not

Date
: 2026-12-23

Brief
: A candidate's RAM boot is allowed while the current slot is marked successful; none between set_active and the mark; a refused image marking the current slot unbootable is the outcome to guard

Decision
: (1) The flow may RAM-boot a candidate while the phone's current slot is marked successful, before the first write and after N is marked: such a boot marks nothing and consumes no try. (2) No RAM boot is sent while the current slot is not marked successful - between N's set_active and its mark the order is write, set_active, start from the slot, judge, mark, with nothing from RAM in between. (3) The guarded outcome is the other direction: an image the bootloader refuses marks the CURRENT slot unbootable and moves to the other slot. So the host gate on every image stays before it is sent, the flags are read before and after every RAM boot as now, and once N's slot is the current one a candidate that leaves it unbootable is put back by set_active and the mark - two writes, to be named in the one ask of the author for the first write and the slot mark, not decided here. (4) No keeper read run is asked for.

Why
: 22 kept before/after pairs around RAM boots that certainly ran, all equal, 14 of them with a slot holding an unused try; the single change in the phone's history (2026-11-17) is the one the published ABL makes for a sent image that fails to load, and that source never sets successful. The state in (2) is not measured and cannot be reached without a write, so a rule that costs nothing replaces the measure.

Rejected
: A keeper read run (getvar, RAM boot, way back, getvar): it would be a 23rd equal pair in a measured state and cannot reach the unmeasured ones. Taking the Qualcomm source as walleye's behaviour: Google's binary differs (tries 1, not 7). Measuring the unmarked-current-slot state on purpose: it needs set_active, a write before the author's ask, to learn what rule (2) makes unnecessary. A counter of our own beside the bootloader's: the design already chose ABL's.

About
: walleye-bootimage

Research
: fastboot-boot-slot-state

Scope
: walleye lane: coordinator, keeper, the flow's procedures; docs design one-flow-and-lab-layout section on open questions

Tracked by
: walleye-ram-boot-slot-rules


<a id="2026-12-24-proven-5-is-a-base-of-its-own-on-proven-4-s"></a>
### 2026-12-24-proven-5-is-a-base-of-its-own-on-proven-4-s

Date
: 2026-12-24

Brief
: proven/5 is a base of its own on proven-4's kernel: an image's number counts compositions, a tag's counts kernels; its checks judge the verdict; its hold is 4500 s

Decision
: (1) A proven image may keep an earlier proven image's kernel when its step changes none: tests/host/proven-images.toml says keeps_kernel_of, and tools/walleye-proven-image refuses it unless kernel and dtb are byte for byte the kept image's; an image on another tag with no such key stays refused. (2) proven-5's ramdisk is proven-4-lease's with the petter's hard limit 4500 (surya's hour's number), [install.lease.proven-5] the same; window 180, lease-ahead 120, reach 90, period 30 stay. The limit is the lab's hold, not a part of the composition. (3) proven/5 stands as a base of its own, everything that differs from proven-4's root named in its record; from proven/6 on a step is one change against it, held by its package pins. (4) [install.root] check and the hour's check fail the run unless the health verdict says healthy with 0 fail. (5) The reviewed steps dry-run text is the pinned image-install's own, with the started_slot line read against its source.

Why
: The design numbers proven/N by composition (5 the charger, 6 the modem, 7 the glass); the walleye coordinator's words of 2026-12-24. A quiet host is still followed by the fall-back within 90 s, the guard that matters. One image proven whole beats an hour proven on bytes that are not declared. Run 54 counted an UNHEALTHY report as passed.

Rejected
: A kernel tag /5 of the same tree: the release string changes, so kernel, modules and ramdisk become bytes no run showed. Naming the image proven-4-charger: the numbering falls out of step with the design. Proving the hour on another ramdisk than the declared one. Leaving the verdict to be read by a person after a run that ended 0.

About
: walleye-bootimage

Research
: walleye-proven-5-built

Tracked by
: walleye-proven-5-charger


<a id="2026-12-24-walleye-glass-health-is-a-rust-program"></a>
### 2026-12-24-walleye-glass-health-is-a-rust-program

Date
: 2026-12-24

Brief
: The glass health check is walleye's Rust program (tools/walleye-glass-health); tests/health/base/glass-health.sh only mounts debugfs and pipes it the kernel log; in no image until a root can hold it

Decision
: The reading and judging of the lit glass is a Rust program in this lab, sharing the DRM state, encoder count and power-mode parsers with the attended glass read. Its shell file in tests/health/base mounts debugfs when it is away and runs klog | walleye-glass-health, and skips where the root has no such program. It judges four signs apart: the vsync rate within a tenth of the mode's refresh, the underrun count 0, no dsi_err_worker line, the power mode 0x9c; a number not read is skip. A dsi_err_worker line fails lit or not (a fault can leave the display dark); none counts only while lit and in a log that still starts at the boot. proven/7 decides how the program reaches the root.

Why
: A check that has to count or parse is Rust. Runs 52 and 53's kept readings are what a phone prints, so it is proven on the host. lpoco-health runs only shell files, so the shell file stays as its way in.

Rejected
: The counting and parsing in the shell file (the lab's earlier checks): a check with logic is Rust. A subcommand of lpoco-health now: lab-tools is its owner's, the item asks for walleye's own check and the power-mode line is walleye's driver; the three DPU signs are a candidate to move there, which also solves the root's delivery. A second copy of the parsers beside the attended read's.

About
: walleye-display-s6e3fa5

Research
: walleye-glass-health-check

Scope
: walleye lab: proven/7's builder; lab-tools: lpoco-health or osfact if the program is to reach the Alpine root

Tracked by
: walleye-proven-7-glass-health


<a id="2026-12-24-proven-6-kernel-is-tag-5"></a>
### 2026-12-24-proven-6-kernel-is-tag-5

Date
: 2026-12-24

Brief
: proven-6's kernel is the tag int/walleye/proven/v7.3/5; the panel is held at its tested commit by an archive ref, so the step holds the modem's two topics and nothing else

Decision
: (1) The tag is /5: rhizoid numbers it, and a tag's number counts kernels (2026-12-24-proven-5-is-a-base-of-its-own-on-proven-4-s). walleye-proven-image takes an image ahead of its tag on the next tag after the earlier images', or on an earlier image's tag whose kernel it keeps. (2) [lists.proven]'s panel entry names archive/walleye-panel-s6e3fa5-635fe258b until the step that brings the panel's power mode read; it then returns to topic/walleye-panel-s6e3fa5. (3) The tool does not ask an older image's tag for the topics a later image's row names.

Why
: rhizoid assemble merges an entry's branch at its tip, known-good or not: the first /5 it made held f2ea0c8d8aa3, the panel's power mode read, never booted, a second change beside the modem. proven/6 is proven/5 plus ONE change (design one-flow-and-lab-layout section 7).

Rejected
: A tag /6 made by hand, as the brief named: a git flow given to rhizoid runs through it, and tags count kernels. Merging the panel topic's tip: two changes in one step. A separate candidate list for the modem: one proven list with trying entries (decision 2026-11-29-walleye-kernel-work-in-topics-one-proven-list).

About
: walleye-bootimage

Scope
: walleye lab: kernel/topics.toml, tools/walleye-proven-image

Tracked by
: walleye-proven-6-modem
