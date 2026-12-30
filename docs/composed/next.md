<!-- Written by `ikb compose` from the rows: change those, not this page. -->

# The work ahead

The open work in order: what is in progress first, then what is open by rank, the lowest rank first (an item with no rank comes last); the rank column shows it.

| rank | item | status | about | what |
|---|---|---|---|---|
| 2 | `walleye-door-answer-time` | in-progress | walleye-bootimage | Time the devlab door's answer from proven/10 on slot a, against the from-root plans' 4 s probe |
| 6 | `walleye-procedures-on-step-groups` | in-progress | walleye-attend-program-display | The walleye procedures use lpoco-attended's step groups: phone_ready and leave_known_good in place of the repeated gate, boot, shell and way-back lines |
| 7 | `walleye-adsp-q6-mi2s` | in-progress | walleye-audio-haptics | Take porthole's ADSP remoteproc, q6 and sound card patches (0084, 0085, 0159) onto our kernel |
| 8 | `walleye-tas2557-driver` | in-progress | walleye-audio-haptics | Build the TAS2557 series on walleye from Boiano's v3: binding, driver, walleye dts |
| 10 | `walleye-cable-lease-outlives-the-hour` | in-progress | walleye-bootimage | The cable's DHCP lease outlives any run: the ramdisk's udhcpd and the root's DHCP server give one lease length, and the root renews what the ramdisk gave |
| 11 | `walleye-alpine-profile-enables-services` | in-progress | walleye-bootimage | walleye's own osfact Alpine profile enables its services ([[enable]] links: udev, dbus, sshd, modemmanager, rmtfs, tqftpserv) and the phone's rc-status shows them started |
| 11 | `walleye-fuel-gauge-board-enable` | in-progress | walleye-bootimage | The fuel gauge is enabled on walleye's board (&pmi8998_fg okay with the battery) and BATTERY_PMI8998_FG built, on top of topic/walleye-fuel-gauge-rfc |
| 22 | `walleye-nfc-nxp-nci-node` | in-progress | nfc | NFC: nxp-nci node for the PN553 from the Android dtb |
| 2 | `walleye-ram-boot-slot-rules` | open | walleye-bootimage | The flow holds the two slot rules of a RAM boot: none while the current slot is unmarked, and a current slot found unbootable after one is a named outcome with its way back |
| 5 | `walleye-display-backlight-sysfs-write` | open | walleye-display-at-boot | B1: write the backlight through sysfs after boot and read the dsi errors |
| 6 | `walleye-checks-name-their-sources` | open | walleye-bootimage | Every check in procedures/*.rs and every expectation in tests/host/*.sh names its source, host selftest fixtures are text a phone printed kept as files, and a CI gate refuses the rest |
| 8 | `walleye-modem-first-card-run` | open | modem-calls | First modem run with a SIM in the Pixel 2: is the card seen, does it ask for a PIN, then online - does it register, on what network and band, how strong |
| 8 | `walleye-open-items-name-what-exists-check` | open | walleye-bootimage | A CI check refuses a landing that leaves an open item naming a device.toml table or a file the landing removes |
| 8 | `walleye-retire-build-scripts` | open | walleye-kernel-dts | Each build-*.sh is retired once its image rebuilds from an int/ tag, byte for byte, and the [images.*] row says so |
| 8 | `walleye-tas2557-try-image` | open | walleye-audio-haptics | A test image with the TAS2557 pair: topic/walleye-tas2557-v3 and the overlay, the phone's own firmware in the ramdisk |
| 8 | `walleye-touch-text-capture` | open | walleye-bootimage | Capture the touch text the remaining checks type: /proc/bus/input/devices read-only from Android, and a touch event stream (a finger on the glass: witnessed) |
| 8 | `walleye-wdt-pon-bites-procedure` | open | walleye-pmic-wdt-v1-image | The four PMIC bites as one command: procedures/pmic-wdt-pon-reasons-on-the-pixel-2.rs (S2 type 0x07 and 0x01, cable in and out), the PON registers read after each |
| 9 | `walleye-composed-base-root-login` | open | walleye-bootimage | The osfact root is a named connection with a login (ssh, the test-image key), so lpoco lab suite, health and watch read the composed base |
| 9 | `walleye-modem-online-holds-boot` | open | walleye-bootimage | walleye-modem-online.service holds the boot about two minutes |
| 9 | `walleye-remoteproc-stop-hangs` | open | walleye-bootimage | Writing stop to the running modem's remoteproc state hangs (113-115 s in run 66) |
| 9 | `walleye-tables-toml-not-own` | open | walleye-bootimage | idealkb.toml no longer lists tables.toml under own, so ikb follow lays idealkb's part of it and ikb compose works in this base |
| 10 | `day-choices-without-a-decision-row` | open | walleye-bootimage | Four choices of 2026-12-25/26 stand in research rows and commits, with no decision saying what was rejected |
| 10 | `diag-router-held-write-patch-has-no-end` | open | walleye-bootimage | build/modem-tools-diag-router-held-write.patch: say where it goes upstream, or when it is dropped |
| 10 | `walleye-charger-fg-checks-on-the-base` | open | walleye-bootimage | On-phone checks for the charger and the fuel gauge (charger-online, battery-capacity in tests/health/base), and the fuel gauge's topic proposed onto [lists.proven] |
| 10 | `walleye-composed-base-watch-run` | open | walleye-bootimage | One keeper run of the composed base under lpoco lab watch: every proven part's check and composed-base pass, the watch says nothing; the report gathered |
| 10 | `walleye-host-packs-name-a-declared-root` | open | walleye-bootimage | walleye's unpinned host packs can name an image with a lease whose root sum is not declared |
| 10 | `walleye-host-tests-read-osfact-compose` | open | walleye-bootimage | walleye's host tests that grep parts' TOML read osfact compose's resolved composition instead |
| 10 | `walleye-parts-into-topics` | open | walleye-bootimage | Each proven part's board node and 'arm64: defconfig: Enable X' move into its topic (display, NFC, modem, touch, UFS); the matching dt/ variant, overlay and build/ fragment retire |
| 10 | `walleye-profile-tests-use-osfact-verify` | open | walleye-bootimage | osfact-debian-profile.sh steps (3)-(6) and osfact-alpine-profile.sh's root checks become one osfact verify call |
| 10 | `walleye-qrtr-failed-to-announce` | open | walleye-bootimage | 'failed to announce new service' once in 4 of 10 short starts of proven/8: which send fails, and does anything go unannounced? |
| 10 | `walleye-rmtfs-stale-state-after-crash` | open | modem-calls | rmtfs keeps a crashed modem's state: a second up is served by the old handles and buffers |
| 10 | `walleye-upstream-panel-series` | open | walleye-display-s6e3fa5 | Upstream series for the Pixel 2's panel: dt-bindings for samsung,s6e3fa5 and the panel driver, as two patches, with a clean boot of the exact series |
| 11 | `walleye-enter-qemu-names-its-dry-run-by-record` | open | walleye-bootimage | tools/walleye-enter-qemu's comments name its dry-run capture by its record (2026-12-13-switch-root-foreground), not as 'the pinned osfact's' |
| 11 | `walleye-lab-old-local-branches-swept` | open | walleye-bootimage | The shared clone's old local branches are swept: each of the ~1879 local branches is gone, or kept with its owner and end named |
| 11 | `walleye-modem-on-composed-base` | open | walleye-bootimage | The modem joins the composed base: [lists.proven] + topic/walleye-modem, the root with the modem part's services; modem-up passes with every proven part's check, then kernel propose takes it to proven N+1 |
| 11 | `walleye-pages-follow-the-data-check` | open | walleye-bootimage | A check refuses a landing whose rendered pages (docs/) are behind its data (data/), so the base's pages never lag its records |
| 11 | `walleye-petter-comment-says-it-ran` | open | walleye-bootimage | device.toml's comment on the static petter (line ~548) says it ran on the phone in runs 36, 38 and 39, not 'NEVER BOOTED' |
| 11 | `walleye-proven-root-pinned-by-packages` | open | walleye-bootimage | proven roots keep osfact's OUT/packages with their inputs and repack pinned (osfact pack now --pins), so a proven root packs byte-equal later |
| 11 | `walleye-root-dnsmasq-serves-a-lease` | open | walleye-bootimage | The root's own dnsmasq (user dnsmasq) serves a fresh usb0 lease to the host |
| 11 | `walleye-root-syslog-and-qrtr-order` | open | walleye-bootimage | walleye's Alpine root keeps a log (syslog) and loads qrtr before tqftpserv, so why tqftpserv failed at boot is read and fixed |
| 11 | `walleye-suite-reports-well-before-the-restart` | open | walleye-bootimage | On a UFS image the root's suite reports well inside the init's 180 s window: why it reported only at ~150 s is read, and the read ramp and osfact's ssh wait fit with margin |
| 11 | `walleye-unproven-part-in-the-manifest` | open | walleye-bootimage | [images.proven-4]'s unproven_part moves from tests/host/proven-images.toml into device.toml, and tools/walleye-proven-image reads it from the manifest |
| 11 | `walleye-upstream-board-dts-next` | open | walleye-display-s6e3fa5 | The board dts series grows: touch, haptics, display and the PMIC watchdog nodes without the lab hacks, one clean boot of the exact dtb, then the bindings first |
| 12 | `walleye-cleanup-checks-not-replaced` | open | walleye-bootimage | Each check the cleanup removed with nothing in its place is either replaced where a kept thing needs it, or named as not needed with why |
| 12 | `walleye-fuel-gauge-binding-gap` | open | walleye-fuel-gauge-board-enable | dtbs_check is not clean on walleye's fuel gauge: qcom,spmi-pmic.yaml does not name fuel-gauge@4000 (the RFC v1's mfd binding gap) |
| 12 | `walleye-glass-read-settles-the-crc` | open | walleye-display-s6e3fa5 | The glass read settles its CRC sign: why the CRC gives no line after unblank, and whether it changes with the picture |
| 12 | `walleye-guided-start-touch-strays` | open | walleye-bootimage | The guided test's start touch: a tap made before the start screen, or a double tap, is taken as the start/ask 1 answer |
| 12 | `walleye-host-selftests-in-ci` | open | walleye-bootimage | CI checks lab-tools out, so modem-up-selftest.sh and the four other selftests that need its lib.sh run as jobs, or each says why not |
| 12 | `walleye-modem-and-gadget-checks-grow-in-shell` | open |  | The modem and gadget checks' new logic stands in shell: functions, awk and wait loops in kept checks, and shell loops kept in Rust strings |
| 12 | `walleye-modem-daemons-listed-once` | open | modem-calls | The modem step's daemon list stands once: the read command is built from DAEMONS |
| 12 | `walleye-modem-lease-held-image` | open | modem-calls | A modem image held by the host's lease instead of the fixed 180 s window, so a run can watch registration for minutes |
| 12 | `walleye-modem-tqftpserv-clean-reads-the-new-words` | open | modem-calls | tests/host/modem-tqftpserv-clean.sh reads tqftpserv eb4b9a0's log words, from the first run's captured log |
| 12 | `walleye-modemmanager-reads-mode-5` | open | modem-calls | ModemManager in the modem root reads 'shutting-down' as power state off (31cbf9c1, MR 1448, after 1.24.2) |
| 12 | `walleye-old-board-file-retires` | open | walleye-bootimage | The lab's old board file dt/msm8998-google-walleye.dts (with its -f and -ufs variants) and build-kernel.sh's family retire as a whole, once no image row or procedure needs a rebuild from them |
| 12 | `walleye-panel-binding-maintainer-line` | open | walleye-display-s6e3fa5 | The s6e3fa5 panel binding in topic/walleye-panel-s6e3fa5 carries maintainers: Vladimir Kanishchev <grenudi@gmail.com> |
| 12 | `walleye-proven-5-follow-ups` | open | walleye-bootimage | After proven-5: the review's findings and the gaps it met |
| 12 | `walleye-proven-image-checks-one-tool` | open | walleye-bootimage | The proven-N image checks (tests/host/proven-N-image.sh, shell copies per tag) become one Rust tool reading device.toml's [images.proven-N] and the tag |
| 12 | `walleye-proven-image-fake-dd-text-file-busy` | open | walleye-bootimage | tools/walleye-proven-image's tests write a fake dd and have sh run it: the same 'Text file busy' race as the rmtfs check's |
| 12 | `walleye-proven-image-ties-topics-to-tag-merges` | open | walleye-bootimage | walleye-proven-image ties each known-good topic a proven-images.toml row names to the tag's merges, not only to its presence in [lists.proven] |
| 12 | `walleye-readings-in-suite` | open | walleye-bootimage | The readings an hour plan judges on the Debian root are checks of the health suite, not shell in the plan |
| 12 | `walleye-receiver-wait-test-flaky` | open | walleye-bootimage | modem_boot::tests::a_receiver_that_never_listens_is_named_after_the_wait is timing-dependent: it failed once in 'the attended tries prove themselves' on a data-only PR and passed on rerun |
| 12 | `walleye-slot-fallback-asks-osfact-not-its-text` | open | walleye-bootimage | The slot-fallback step asks osfact for the tries and the plan, not its printed line or an untyped table |
| 12 | `walleye-steps-shed-the-stage-2-kinds` | open | walleye-bootimage | The steps crate sheds the stage 2 kinds no procedure runs: RootfsBoot's rw-write and wdt0 kinds, flash_boot's install run, and their Try variants |
| 13 | `run-judge-is-shell-rewritten-each-run` | open | walleye-bootimage | A run's row and its verdict are judged by shell written anew for each run; the judge belongs in a tool |
| 13 | `walleye-fuel-gauge-charger-link` | open | walleye-fuel-gauge-board-enable | The charger's status did not reach the fuel gauge in an hour: qcom-battery stays Unknown on a full battery on the cable |
| 13 | `walleye-modem-ramdisk-drops-qrtr-ns` | open | modem-calls | The modem ramdisk starts no userspace qrtr-ns, at its next rebuild that happens anyway |
| 13 | `walleye-pack-twice-and-compare-is-a-tool` | open | walleye-bootimage | Packing an image twice and comparing is one tool, not a script kept per image |
| 13 | `walleye-profile-tests-ask-osfact` | open | walleye-bootimage | walleye's osfact profile tests (alpine, debian) become one Rust test that asks osfact's model instead of re-reading parts' text |
| 13 | `walleye-proven-6-modem` | open | walleye-bootimage | proven/8 is the Debian base plus the modem: topic/walleye-modem and topic/htc-radio-smem, lab .debs for rmtfs (fsg_oem), diag-router and walleye's modem services |
| 13 | `walleye-proven-kernel-keeps-modules` | open | walleye-bootimage | The next proven kernel build keeps its modules, so linux-google-walleye carries them |
| 13 | `walleye-shell-logic-to-rust` | open | walleye-bootimage | walleye's logic-in-shell (tests/host, tests/ci, build/, bin/) moves into Rust after the cleanup; no new shell logic is added (ideal-agent shell-logic in CI) |
| 13 | `walleye-steps-shed-the-display-looks` | open | walleye-bootimage | The steps crate sheds what no procedure runs since the cleanup: the display looks, the delay bisect, the unguided touch count and the login on the glass |
| 13 | `walleye-topics-known-good-tested` | open | walleye-bootimage | Every known-good entry in walleye's kernel/topics.toml carries test_run and tested_commit, as real rhizoid needs |
| 14 | `walleye-declare-transport-login` | open | walleye-attend-program-display | Declare [connection] transport and login = none in device.toml and drop our own helpers for what the library then does (read_dmesg, back_to_known_good, phone(), boot_once) |
| 14 | `walleye-mdss-hdmi-children-lore-check` | open | walleye-display-s6e3fa5 | Check lore for an existing fix of the msm8998 mdss HDMI children before carrying ours in topic/walleye-panel-s6e3fa5 |
| 14 | `walleye-modem-boot-takes-osfact-push` | open | modem-calls | The modem boot takes osfact's root-to-RAM push (compressed, sha256 checked on the device, entered by chroot) in place of its own rootfs-recv push |
| 14 | `walleye-osfact-image-modem` | open | modem-calls | The osfact walleye image carries the modem: ModemManager, dbus and udev in its root, ipa_fws in its ramdisk, proc/sys/dev in the chroot; modem-up passes on it |
| 14 | `walleye-proven-7-glass-health` | open | walleye-display-s6e3fa5 | proven/7 is proven/6 plus the glass read as a health check on the phone: vsync rate and DSI/underrun errors from debugfs while lit |
| 14 | `walleye-scripts-call-bringup` | open |  | walleye's build and check scripts become calls to bringup |
| 14 | `walleye-takes-lpoco-lease-petter` | open | walleye-bootimage | Walleye's next rebuilt image runs lab-tools' lpoco-lease-petter and restart2 in place of tools/walleye-petter and tools/walleye-reboot, which are then removed |
| 14 | `walleye-tas2557-v4-rebase` | open | walleye-tas2557-driver | Rebase topic/walleye-tas2557-v3 onto Boiano's v4 (b4 shazam of the same message-id, no -v, remakes the topic as v4) |
| 15 | `walleye-display-at-boot` | open | walleye-display-s6e3fa5 | The display comes up by itself at boot: the 13 display modules built in or loaded by the init, the kernel log and later a console on the glass, no host script |
| 15 | `walleye-install-log-per-run` | open | walleye-bootimage | A pack's install.log holds one run each, not every run appended; and a RAM-boot go reads the slot flags after the way back too |
| 15 | `walleye-touch-walkthrough-test-holds-under-load` | open | walleye-bootimage | touch::guided_walkthrough::the_right_touches_pass_and_the_glass_was_written_to passes on a loaded host, not only in CI |
| 16 | `walleye-modem-call-signalling` | open | modem-calls | Call signalling without audio: mmcli --voice-create-call, start, hangup; an incoming call is seen |
| 16 | `walleye-modem-sim-registers` | open | modem-calls | With a SIM: unlock state, registration on the network, one SMS received |
| 16 | `walleye-nfc-part-in-composition` | open | walleye-bootimage | NFC in the proven composition: the nfc part and its kernel topic join the proven image, so the root's nfc-device check passes |
| 16 | `walleye-tone-heard` | open | walleye-audio-haptics | A tone is heard from both speakers at low level |
| 18 | `walleye-display-panel-sign-judge-from-capture` | open | walleye-display-s6e3fa5 | The panel_bound sign judged from the captured panel-driver.txt of a real SMMU-on run |
| 18 | `walleye-installer-scripts-share-one-body` | open | walleye-bootimage | bin/install-osfact.sh, install-bringup.sh and install-image-install.sh share one body instead of three copies |
| 18 | `walleye-modem-guards-count-the-ask` | open | modem-calls | The modem boot's earlier guards count the mmcli ask as its real bound (45 s), not MMCLI_USUAL_S = 3 |
| 19 | `walleye-usb-role-switch` | open | walleye-bootimage | USB role switch on the composed base: the Type-C port's role exposed, so the phone can be a host |
| 20 | `kernel-cocci-library-in-lane` | open |  | A home for our own semantic patches (patch mode, pure SmPL, no script:python) in the lane's repository, each with the fixture it was written against |
| 20 | `walleye-haptics-on-the-base` | open | walleye-bootimage | Haptics on the composed base: the DRV2624 vibrator as a force-feedback input device in the root |
| 20 | `walleye-q6afe-fix-exercised` | open | walleye-bootimage | Packett's q6afe clk vote fix exercised on the phone: the audio topic and the ADSP in one image |
| 20 | `walleye-sensors-on-the-base` | open | walleye-bootimage | Sensors on the composed base: motion, light and proximity exposed to the root (IIO, through the sensor DSP) |
| 20 | `walleye-slot-fallback-run-on-the-packed-plan` | open | walleye-bootimage | One keeper run of the slot fall-back on the plan osfact packs: osfact's own line for the slot's tries is read on the phone |
| 20 | `walleye-ufs-pin-capture-fixture` | open | walleye-bootimage | Save the first run's pin capture (pin-before/-after-*.txt, scaling log) as a fixture and test the step against it |
| 20 | `walleye-wdt-bite-pon-reasons-read` | open | walleye-pmic-wdt-v1-image | Read the PON registers after a bite, cable in and cable out, with S2 type 0x07 then 0x01 |
| 20 | `walleye-wdt-pon-control-read` | open | walleye-pmic-wdt-v1-image | A no-bite control read of the PON block after a known power-off |
| 21 | `walleye-modem-ipa-dts-under-smmu` | open | modem-calls | IPA node with iommus on the anoc2 SMMU (SIDs 0x18e0 ap, 0x18e2 uc) and the SMMU on: ipa probes and the modem stays up |
| 22 | `walleye-modem-ipa-unbind-measure` | open | modem-calls | Read whether ipa_remove returns: ipa unbind timed in the modem image |
| 22 | `walleye-modem-mm-sees-modem` | open | modem-calls | ModemManager over qrtr lists the modem (mmcli -L), SIM absent state read, MSS stays up 10 minutes |
| 22 | `walleye-nfc-peer-to-peer-with-surya` | open | nfc | NFC with no tag and no person: walleye and surya lying together, one polls and the other answers as a target |
| 23 | `walleye-deep-sleep-baseline` | open | deep-sleep | Deep sleep: measure Android's suspend current, then enable PSCI cpuidle + s2idle |
| 24 | `walleye-modem-tqftpserv-serves-what-the-modem-asks` | open | modem-calls | tqftpserv serves what the modem asks: a writable /readwrite (mcfg.tmp loop), wlanmdsp.mbn and ota_firewall/ruleset from the phone's own partitions, read only |
| 24 | `walleye-overlay-targets-allow-list-shrinks` | open | walleye-bootimage | The overlay-target check requires a stub to be empty, and each of the 11 allowed real labels is shown harmless or moved to a stub |
| 25 | `walleye-verified-boot-own-key` | open | walleye-install-stage-decision | Much later, optional: verified boot with our own key, so the unlocked-bootloader warning goes away (the GrapheneOS way): avb_custom_key, images signed with avbtool, the bootloader relocked |
| 30 | `android-reference-walleye` | open |  | Measure Android on the Pixel 2 before anything is flashed |
| 30 | `walleye-busybox-part` | open | walleye-retire-build-scripts | The ramdisks' busybox from lab-tools [part_builds] (nixpkgs static aarch64 1.37.0, musl) in place of build-busybox.sh's 1.36.1 |
| 30 | `walleye-gcc-sync-state-pending-consumers` | open | walleye-bootimage | gcc-msm8998's sync_state waits on four consumers that never probe in walleye's images (bt_wcn3990, c16f000.serial, mmc, c179000.i2c); find each and let gcc's sync_state run |
| 30 | `walleye-get-uart-setup` | open | walleye-first-fastboot-boot | Get the UART debug setup for the Pixel 2 (breakout + 1.8 V adapter, or USB-Cereal) and confirm it |
| 30 | `walleye-manifest-names-the-pack` | open | walleye-bootimage | A go's pack is named in the manifest, so the judge tells two packs of one root and boot apart |
| 30 | `walleye-modem-by-root-services` | open | modem-calls | walleye's modem runs from the booted root's services (udev, udev-trigger, dbus, ModemManager, rmtfs, pd-mapper, tqftpserv) instead of mm-up's udevd and uevent replay in a chroot |
| 30 | `walleye-msm8998-interconnect-provider` | open | modem-calls | An msm8998 interconnect provider for the ipa node's 'interconnects' (v7.3 has none) |
| 30 | `walleye-osfact-image-witnessed` | open | walleye-bootimage | The author sees the osfact-built walleye image on the glass (the witnessed look) |
| 30 | `walleye-proven-image-asks-osfact-library` | open | walleye-bootimage | tools/walleye-proven-image asks osfact's library for the packed plan's steps, instead of comparing declared steps with the plan as text |
| 30 | `walleye-ramdisk-by-roof-writer` | open | walleye-retire-build-scripts | build-initramfs.sh packs with lpoco bringup initramfs build in place of gen_init_cpio, then the ramdisk is a recipe |
| 30 | `walleye-usb-uart-cable` | open |  | USB-C debug UART cable for walleye (no display): decide on 'fastboot oem uart enable' first |
| 31 | `walleye-switch-root-plan-capture-stale` | open | walleye-bootimage | The host test switch-root-plan's capture is renewed after #2241's login() reading |
| 31 | `walleye-wifi-wcn3990` | open | walleye-first-fastboot-boot | Wi-Fi and Bluetooth: WCN3990 through ath10k snoc, firmware read from the phone's own vendor partition |
| 32 | `walleye-ipa-checks-selftest-runs` | open | modem-calls | dtb-modem-ipa-selftest.sh runs in the build, and kernel-modem-ipa.sh guards QCOM_IPA's dependencies |
| 32 | `walleye-wcd934x-slimbus` | open | walleye-audio-haptics | WCD934x on SLIMbus: microphones (after the speaker is heard) |
| 34 | `walleye-ipa-check-values-from-fixtures` | open | modem-calls | The ipa checks read their expected values from the captured text, and the fixtures are verbatim |
| 34 | `walleye-pmic-wdt-proof` | open | deep-sleep | Prove the PMIC watchdog way back on walleye (pm8998): it bites unpetted, and its bark wakes a suspend |
| 34 | `walleye-tas2557-list-reply` | open | walleye-audio-haptics | Reply to Boiano's v3 on linux-sound with walleye's TAS2557 result |
| 35 | `walleye-debug-without-display` | open |  | Reach a hung or crashed walleye without a display: warm reset, pstore, UART |
| 35 | `walleye-stock-kernel-reference-confirmed` | open | walleye-bootimage | Confirm walleye's stock kernel reference: is kernel/msm android-msm-wahoo-4.4-android11 @52750b8f the phone's own stock kernel, or which commit is |
| 40 | `walleye-ice-port` | open | walleye-ufs-match-android-z | Inline crypto engine port for msm8998 (ICE node, binding compatible), only if inline encryption is wanted |
| 40 | `walleye-modem-q6voice-port` | open | modem-calls | Call audio: diff the q6voice series (sdm845-mainline wip/q6voice, sc7280-mainline PR 27) against walleye's kernel and the Pixel 2 earpiece/mic route; go or no-go for a port |
| 40 | `walleye-qrtr-announce-after-recovery` | open | modem-calls | After a modem recovery the AP's QRTR services are not announced to it ('failed to announce new service', 'failed while handling packet from 0:-2'): find the failing send and whether upstream knows |
| 40 | `walleye-run-judge-as-a-tool` | open | walleye-bootimage | The run's judge as a tool, not a shell file written anew for each run |
| 40 | `walleye-tas2557-builds-review-left` | open | walleye-tas2557-driver | walleye-tas2557-builds: the review's leftovers - main.rs as one Check list, board facts out of steps.rs into data, apk add pinned beyond a digest |
| 45 | `walleye-way-back-measures-in-the-other-boots` | open | walleye-first-fastboot-boot | slpi-boot and reboot-twice end in rehearsal_way_back: a stop after their boot skips the after-reads too |
| 45 | `walleye-wdt-s2-binding-patch` | open | walleye-pmic-wdt-v1-image | The dt-bindings patch for qcom,s2-type in qcom,pm8916-wdt.yaml, first in the series, dt_binding_check clean |
| 70 | `walleye-claim-test-layer-boots` | open | walleye-first-fastboot-boot | Claim the bring-up step test-layer-boots when the test layer reports booted=test on walleye |
| 90 | `walleye-camera-camss-diff` | open | camera-rear | Camera: diff wahoo downstream camera dtsi against sdm660 camss tables (host only), then port |
| 95 | `walleye-fingerprint-spi-hwid` | open | fingerprint | Fingerprint: read the sensor's HWID over SPI from a test kernel (one try), find the QUP and whether TrustZone blocks it |
| - | `battery-comment-says-not-known-after-run-89` | open | walleye-bootimage | [install.battery]'s comment says NOT KNOWN YET after run 89 asked the battery through a plan three times |
| - | `end-state-and-battery-rule-disagree` | open | walleye-bootimage | The keeper's end state is our root on slot a, while the battery rule beside it reads only Android and fastboot |
| - | `image-install-stood-in-by-shell-in-kept-tests` | open | walleye-bootimage | Kept tests stand image-install in by hand-written shell with sed, where the pinned tool is there |
| - | `kernel-b4-config-in-lane` | open |  | The lane's b4 config takes the pack's lines (rust-ide-check b4-config: prep-perpatch-check-cmd set to the gate's own checkpatch command) and adds only the lane's recipients; b4 am for FROMLIST topics; sending stays the author's word |
| - | `kernel-gate-in-walleye-land-check` | open |  | The walleye lane's land-check runs the kernel gate (lab-tools' kernel check verb, which runs the pack's rust-ide-check) for each topic with an upstream item and refuses on a finding; trailers: upstream-bound commits carry Assisted-by naming the tools the run record shows, no agent Signed-off-by, no Co-Authored-By (the author: 'yes, obviously') |
| - | `lease-reach-typed-again` | open | walleye-bootimage | lease_reach is typed again beside lpoco-health's REACH_S and follows it by hand |
| - | `promote-table-says-two-things` | open | walleye-bootimage | [procedures.promote] says NOT RUNNABLE YET and mark not known beside a default written and marked; AGENTS.md types the default again |
| - | `walleye-build-steps-in-rust` | open | walleye-bootimage | The kernel, dtb and ramdisk steps of a walleye image are a tool's verbs, not shell records copied from the last image's folder |
| - | `walleye-cpu-clock-at-bootloader-rate` | open | walleye-bootimage | walleye's CPUs may run at the bootloader's clock: measure each core's rate |
| - | `walleye-disp-snapshot-null-oops` | open | walleye-display-s6e3fa5 | Display: a NULL oops in dpu_crtc_duplicate_state from msm_disp_snapshot_capture_state right after SMMU faults |
| - | `walleye-door-user-manager-at-each-login` | open | walleye-bootimage | walleye's cold door call waits 9.6 s on user@0 loading its units at each login |
| - | `walleye-fuel-gauge-charge-counter` | open | walleye-bootimage | walleye's battery supply gives no charge counter: CHARGE_COUNTER and CHARGE_FULL are missing from the RFC fuel gauge driver |
| - | `walleye-haptics-felt` | open | walleye-audio-haptics | The Pixel 2 vibrates and a person feels it |
| - | `walleye-ipa-shutdown-with-modem-live` | open | walleye-bootimage | A restart with the modem live tears ipa down under it: GSI timeouts, 2 kernel WARNINGs, about 4 s, once minutes |
| - | `walleye-kernel-config-slim` | open | walleye-bootimage | walleye's kernel builds only what walleye has: a config made from the board, not arm64 defconfig (no nouveau, Mellanox and the like) |
| - | `walleye-qcom-wdt-bite-resets` | open | walleye-bootimage | Does a qcom_wdt bite reset walleye, and how slowly? |
| - | `walleye-ramoops-across-restart` | open | walleye-first-fastboot-boot | Keep a crash log across a restart in the phone's second ramoops ranges (alt_ramoops 0xa3800000, ramoops_meta 0xaffff000) |
| - | `walleye-strict-check-before-land` | open | walleye-bootimage | The strict check of a new pack can pass only after its declaration lands |
| - | `walleye-tools-ask-the-manifest-crates` | open | walleye-bootimage | walleye's new tools parse device.toml themselves where lpoco-manifest and lpoco-promote hold the types |
| - | `write-pack-names-typed-in-three-crates` | open | walleye-bootimage | The write pack's file names and the battery's 'goes on' word are typed again in three crates |

