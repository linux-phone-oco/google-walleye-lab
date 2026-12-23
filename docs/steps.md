<!-- Generated from data/ by tad. Do not edit by hand. -->

# Steps

### Row 1

Step
: bootloader-unlocked

Status
: done

Proof
: fastboot-unlocked

Run
: google-walleye-bootloader-first-look

Proven on
: stock-bootloader

Updated
: 2026-11-18


### Row 2

Step
: stock-measured

Status
: partial

Proof
: android-reference

Run
: android-reference-walleye-measured

Notes
: read only on LineageOS 15 over the stock vendor; the stock Android of the Pixel 2 itself is not measured

Updated
: 2026-11-18


### Row 3

Step
: stock-facts-read

Status
: done

Proof
: stock-facts-recorded

Run
: walleye-stock-ids-recorded

Proven on
: stock-boot.img

Updated
: 2026-11-18


### Row 4

Step
: slot-state-known

Status
: done

Proof
: slot-report

Run
: walleye-first-state-control-accepted

Notes
: slot flags read and the first state restored; walleye-slot-flip-why says how a failed boot flips them

Updated
: 2026-11-18


### Row 5

Step
: control-image-boots

Status
: done

Proof
: fastboot-boot-control

Run
: walleye-try-s0-control-healthy-state

Proven on
: control

Updated
: 2026-11-18


### Row 6

Step
: boot-image-packs

Status
: done

Proof
: tests/host/land-check-rebuild.sh

Run
: walleye-bootimage

Proven on
: pk3/y2

Notes
: Proven on pk3/y2 by build/check-bootimg.sh, removed with the first images chain on 2026-12-23 (item walleye-lab-cleanup; in git history). What stands for it: each image a landing touches is packed from its recipe and must equal its declared sha256 (make land-check, image ensure --rebuild --changed-since), proven on z21 by tests/host/land-check-rebuild.sh. The header offsets, size and device-tree ids that the old script counted are not judged by that one.

Updated
: 2026-12-23


### Row 7

Step
: initramfs-gadget-emulated

Status
: done

Proof
: build/build-initramfs.sh

Run
: walleye-initramfs-usb-gadget

Updated
: 2026-11-18


### Row 8

Step
: stock-kernel-runs-our-init

Status
: done

Proof
: massstorage-window-read

Run
: 2026-11-17-walleye-m1-window-read

Proven on
: m1

Updated
: 2026-11-18


### Row 9

Step
: crash-window

Status
: partial

Proof
: crash-window-read

Run
: walleye-pstore-warm-reset-how-it-stands

Notes
: mass_storage window read on the vendor kernel (m1); pstore empty after every mainline try, so a mainline crash is not yet seen

Updated
: 2026-11-18


### Row 10

Step
: kernel-builds

Status
: done

Proof
: dtb-builds-with-ids

Run
: walleye-kernel-dts

Updated
: 2026-11-18


### Row 11

Step
: reference-kernel-boots

Status
: done

Proof
: reference-alive

Run
: walleye-pk-bisect-returns

Proven on
: pk3/pk5

Updated
: 2026-11-18


### Row 12

Step
: first-dmesg-mapped

Status
: done

Proof
: dmesg-map

Run
: walleye-z6-dmesg-mapped

Proven on
: z6

Updated
: 2026-11-18


### Row 13

Step
: uart-console

Status
: open

Notes
: waits the cable: walleye-get-uart-setup

Updated
: 2026-11-18


### Row 14

Step
: banner-on-console

Status
: done

Proof
: banner-seen

Run
: walleye-banner2-tried

Proven on
: banner2

Updated
: 2026-11-18


### Row 15

Step
: firmware-reachable

Status
: open

Updated
: 2026-11-18


### Row 16

Step
: pd-mapper-before-remoteproc

Status
: open

Updated
: 2026-11-18


### Row 17

Step
: camera-bus-bound

Status
: open

Updated
: 2026-11-18


### Row 18

Step
: gpu-renders

Status
: open

Updated
: 2026-11-18


### Row 19

Step
: bt-controller-up

Status
: open

Updated
: 2026-11-18


### Row 20

Step
: image-sensor-identified

Status
: open

Updated
: 2026-11-18


### Row 21

Step
: lab-link-held-awake

Status
: open

Updated
: 2026-11-18


### Row 22

Step
: audio-codec-attached

Status
: open

Updated
: 2026-11-18


### Row 23

Step
: wifi-joins

Status
: open

Updated
: 2026-11-18


### Row 24

Step
: raw-frame-captured

Status
: open

Updated
: 2026-11-18


### Row 25

Step
: shell-autosleep-tamed

Status
: open

Updated
: 2026-11-18


### Row 26

Step
: sound-card-registered

Status
: open

Updated
: 2026-11-18


### Row 27

Step
: camera-stream-viewable

Status
: open

Updated
: 2026-11-18


### Row 28

Step
: speaker-amps-fed

Status
: open

Updated
: 2026-11-18


### Row 29

Step
: mic-captures

Status
: open

Updated
: 2026-11-18


### Row 30

Step
: focus-and-flash

Status
: open

Updated
: 2026-11-18


### Row 31

Step
: pon-reason-read

Status
: open

Updated
: 2026-11-18


### Row 32

Step
: reset-types-right

Status
: open

Updated
: 2026-11-18


### Row 33

Step
: reset-state-survives

Status
: open

Updated
: 2026-11-18


### Row 34

Step
: key-reset-recovers

Status
: open

Updated
: 2026-11-18


### Row 35

Step
: suspend-way-back

Status
: open

Updated
: 2026-11-18


### Row 36

Step
: power-off-stays-off

Status
: open

Updated
: 2026-11-18


### Row 37

Step
: thermal-zones-sane

Status
: open

Updated
: 2026-11-18


### Row 38

Step
: health-suite-runs

Status
: open

Updated
: 2026-11-18


### Row 39

Step
: fastrpc-helpers-stable

Status
: open

Updated
: 2026-11-18


### Row 40

Step
: buttons-report

Status
: open

Updated
: 2026-11-18


### Row 41

Step
: ucm-hifi-profile

Status
: open

Updated
: 2026-11-18


### Row 42

Step
: modem-file-services

Status
: open

Updated
: 2026-11-18


### Row 43

Step
: nfc-reads-tag

Status
: open

Updated
: 2026-11-18


### Row 44

Step
: usb-host-works

Status
: open

Updated
: 2026-11-18


### Row 45

Step
: s2idle-cycle-returns

Status
: open

Updated
: 2026-11-18


### Row 46

Step
: charger-mode-entered

Status
: open

Updated
: 2026-11-18


### Row 47

Step
: rtc-alarm-powers-on

Status
: open

Updated
: 2026-11-18


### Row 48

Step
: speaker-heard

Status
: open

Updated
: 2026-11-18


### Row 49

Step
: earpiece-plays

Status
: open

Updated
: 2026-11-18


### Row 50

Step
: headset-jack

Status
: open

Updated
: 2026-11-18


### Row 51

Step
: bt-pairs-carries-audio

Status
: open

Updated
: 2026-11-18


### Row 52

Step
: sensor-hub-stable

Status
: open

Updated
: 2026-11-18


### Row 53

Step
: suspend-wakes-quiet

Status
: open

Updated
: 2026-11-18


### Row 54

Step
: radios-survive-suspend

Status
: open

Updated
: 2026-11-18


### Row 55

Step
: shell-runs-with-hardware

Status
: open

Updated
: 2026-11-18


### Row 56

Step
: update-applies

Status
: open

Updated
: 2026-11-18


### Row 57

Step
: kernel-upgrade-keeps-steps

Status
: open

Updated
: 2026-11-18


### Row 58

Step
: linux-runs

Status
: open

Updated
: 2026-11-18


### Row 59

Step
: off-mode-charging

Status
: open

Updated
: 2026-11-18


### Row 60

Step
: mic-hears-speaker

Status
: open

Updated
: 2026-11-18


### Row 61

Step
: sim-ready

Status
: open

Updated
: 2026-11-18


### Row 62

Step
: emergency-numbers-known

Status
: open

Updated
: 2026-11-18


### Row 63

Step
: sensors-exposed

Status
: open

Updated
: 2026-11-18


### Row 64

Step
: gnss-fix

Status
: open

Updated
: 2026-11-18


### Row 65

Step
: fingerprint-unlocks

Status
: open

Updated
: 2026-11-18


### Row 66

Step
: photo-taken

Status
: open

Updated
: 2026-11-18


### Row 67

Step
: soc-floor-reached

Status
: open

Updated
: 2026-11-18


### Row 68

Step
: on-screen-keyboard

Status
: open

Updated
: 2026-11-18


### Row 69

Step
: lock-and-unlock

Status
: open

Updated
: 2026-11-18


### Row 70

Step
: update-rolls-back

Status
: open

Updated
: 2026-11-18


### Row 71

Step
: proximity-reads

Status
: open

Updated
: 2026-11-18


### Row 72

Step
: auto-rotate-follows

Status
: open

Updated
: 2026-11-18


### Row 73

Step
: brightness-follows-light

Status
: open

Updated
: 2026-11-18


### Row 74

Step
: video-recorded

Status
: open

Updated
: 2026-11-18


### Row 75

Step
: sensors-across-suspend

Status
: open

Updated
: 2026-11-18


### Row 76

Step
: sms-both-ways

Status
: open

Updated
: 2026-11-18


### Row 77

Step
: mobile-data

Status
: open

Updated
: 2026-11-18


### Row 78

Step
: call-audio-path

Status
: open

Updated
: 2026-11-18


### Row 79

Step
: resume-without-stall

Status
: open

Updated
: 2026-11-18


### Row 80

Step
: coprocessor-restart-recovers

Status
: open

Updated
: 2026-11-18


### Row 81

Step
: mms-both-ways

Status
: open

Updated
: 2026-11-18


### Row 82

Step
: voice-call-both-ways

Status
: open

Updated
: 2026-11-18


### Row 83

Step
: hotspot-shares-data

Status
: open

Updated
: 2026-11-18


### Row 84

Step
: real-suspend-under-shell

Status
: open

Updated
: 2026-11-18


### Row 85

Step
: notifications-arrive

Status
: open

Updated
: 2026-11-18


### Row 86

Step
: cycles-repeat-clean

Status
: open

Updated
: 2026-11-18


### Row 87

Step
: proximity-blanks-in-call

Status
: open

Updated
: 2026-11-18


### Row 88

Step
: volte-call

Status
: open

Updated
: 2026-11-18


### Row 89

Step
: call-wakes-from-sleep

Status
: open

Updated
: 2026-11-18


### Row 90

Step
: standby-current

Status
: open

Updated
: 2026-11-18


### Row 91

Step
: alarm-wakes-from-sleep

Status
: open

Updated
: 2026-11-18


### Row 92

Step
: all-day-battery

Status
: open

Updated
: 2026-11-18


### Row 93

Step
: days-without-reboot

Status
: open

Updated
: 2026-11-18


### Row 94

Step
: daily-usable-phone

Status
: open

Updated
: 2026-11-18


### Row 95

Step
: complete-phone

Status
: open

Updated
: 2026-11-18


### Row 96

Step
: haptics-buzz

Status
: partial

Proof
: tests/host/drv2624-builds.sh

Run
: research walleye-drv1-tried-drv2624-probes (lab PR 518)

Proven on
: boot-drv1.img sha256 96e85804db5478aae4525266997dfcf65f6990493cbb00ac3398114cc3501e8b

Notes
: DRV2624 answers at 0-005a, id 0x03, input drv2624:haptics registered. No effect has been played yet.

Updated
: 2026-11-19


### Row 97

Step
: watchdog-way-back

Status
: partial

Proof
: way-back

Run
: research walleye-pmic-wdt-v1-try-result

Proven on
: boot-wdt1-a.img (images-wdt1-sysfsless) sha256 9dfea09637a813fa677449780ac475a3b859e81135a056fadd8811dadc2f40b4

Notes
: A hung kernel is RESET by itself 20 s after arming, unpetted (PMIC watchdog v1, S2 type 7). It does not yet COME BACK to Android by itself with USB in: the phone boots off-mode charging and Android starts after a short power press (the author's words in the research row). Item walleye-wdt-reset-boots-charger-mode.

Updated
: 2026-11-19


### Row 98

Step
: display-any-order

Status
: partial

Proof
: display-boots-any-order

Run
: walleye-display-any-order-b-r2-b-rp2-clean

Proven on
: B-r2 c05ae4ec, B-rp2 29fce8b7

Notes
: two orders at 2 s clean (0/0/0, 13 of 13); autoload by modalias and three cold boots not yet

Updated
: 2026-11-23


### Row 99

Step
: storage-full-speed

Status
: partial

Proof
: ufs-matched-image-on-the-pixel-2

Run
: walleye-ufs-try-2-run-10-unpinned-ramp-passes-at-hs-gear3

Proven on
: ufs-match image sha256 461077869fb2

Notes
: Run 10: under an unpinned read the card chose HS_GEAR3, 2 lanes, HS_RATE_B, 200 MHz, reads to 2048 MiB fine. Idle stays HS_GEAR1 at 50 MHz. Reads only; writes not tried (stage 3).

Updated
: 2026-11-24


### Row 100

Step
: test-layer-boots

Status
: open

Notes
: not measured yet: lpoco-health test-layer-quiet has not run on a walleye boot; the rootfs-boots step is done (stage 1 Alpine, run 6) but its image is not shown to be the test layer

Updated
: 2026-11-26


### Row 101

Step
: display-boots-any-order

Status
: partial

Proof
: tests/host/dtb-display-reset.sh

Run
: research walleye-display-at-boot-step-groups-run-passed

Notes
: b2 at boot (2.5 s): 13 of 13 modules ok, connector connected on the step-group run; still not looked at on the glass, and three cold boots not yet

Updated
: 2026-11-26


### Row 102

Step
: remoteprocs-running

Status
: partial

Proof
: walleye-modem-up

Run
: walleye-modem-mss-second-boot

Proven on
: modem image ae22f965 (kernel int/walleye/ufs-off-modem/v7.3/1)

Notes
: mss runs (remoteproc 4080000 'now up', modem-up.sh passed live in run 2, PR 1270; first in run 1, PR 1265); adsp and cdsp not measured yet.

Updated
: 2026-11-27


### Row 103

Step
: panel-lit

Status
: done

Proof
: touch-guided-on-the-pixel-2

Run
: research walleye-touch-guided-run-21-proven

Topic
: topic/walleye-panel-s6e3fa5

Proven on
: proven/1

Notes
: The panel showed the guided test's asks and marks on the composed base (run 21); the author saw them and said the words are too small, a separate item.

Updated
: 2026-12-01


### Row 104

Step
: battery-gauge-reads

Status
: unknown

Proof
: tests/host/fuel-gauge-check.sh

Run
: research walleye-fg1-tried-capacity-matches

Topic
: topic/walleye-fuel-gauge-rfc

Notes
: Earlier proof was on a one-off image; not run on the composed base (decision 2026-12-01-bringup-on-the-composed-base), so not known yet. Its topic is not on [lists.proven]; the checks are walleye-charger-fg-checks-on-the-base.

Updated
: 2026-12-01


### Row 105

Step
: pmic-bound

Status
: unknown

Proof
: pmic-bound

Run
: research walleye-pmic-wdt-v1-try-result

Topic
: topic/pmic-wdt-wake-in-suspend

Notes
: Earlier proof was on a one-off image; not run on the composed base (decision 2026-12-01-bringup-on-the-composed-base), so not known yet. The topic is on proven/1 and in the composed boot, but no check there reads the PMIC or watchdog yet.

Updated
: 2026-12-01


### Row 106

Step
: kernel-reaches-init

Status
: done

Proof
: touch-guided-on-the-pixel-2

Run
: research walleye-touch-guided-run-21-proven

Topic
: topic/walleye-board

Proven on
: proven/1

Notes
: Run 21: the composed kernel started the osfact init, which ran the guided test (17 of 17 steps).

Updated
: 2026-12-01


### Row 107

Step
: gadget-enumerates

Status
: unknown

Proof
: gadget-enumerates

Run
: walleye-y-tried

Topic
: topic/walleye-board

Notes
: Proven on a one-off image (see the earlier proof); the composed base has not read it yet (decision 2026-12-01-bringup-on-the-composed-base), so not known yet.

Updated
: 2026-12-01


### Row 108

Step
: usb-network

Status
: unknown

Proof
: tests/host/gadget-up.sh

Run
: research walleye-z14-tried

Topic
: topic/walleye-board

Notes
: Proven on a one-off image (see the earlier proof); the composed base has not read it yet (decision 2026-12-01-bringup-on-the-composed-base), so not known yet.

Updated
: 2026-12-01


### Row 109

Step
: shell-on-console

Status
: unknown

Proof
: tests/host/mainline-shell-read.sh

Run
: walleye-z6-tried

Topic
: topic/walleye-board

Notes
: Proven on a one-off image (see the earlier proof); the composed base has not read it yet (decision 2026-12-01-bringup-on-the-composed-base), so not known yet.

Updated
: 2026-12-01


### Row 110

Step
: dmesg-clean

Status
: unknown

Proof
: tests/host/dmesg-clean-check.sh

Run
: walleye-z7-tried

Topic
: topic/walleye-board

Notes
: Proven on a one-off image (see the earlier proof); the composed base has not read it yet (decision 2026-12-01-bringup-on-the-composed-base), so not known yet.

Updated
: 2026-12-01


### Row 111

Step
: dtbo-accepted

Status
: unknown

Proof
: tests/host/dtbo-overlay-merges.sh

Run
: walleye-s4-overlay-symbols-try

Topic
: topic/walleye-board

Notes
: Proven on a one-off image (see the earlier proof); the composed base has not read it yet (decision 2026-12-01-bringup-on-the-composed-base), so not known yet.

Updated
: 2026-12-01


### Row 112

Step
: touch-input

Status
: done

Proof
: touch-guided-on-the-pixel-2

Run
: research walleye-touch-guided-run-33-picture-owns-the-glass

Proven on
: proven/2

Notes
: guided test with drawn words, five asks pass on the author's touches (runs 31 and 33); run 33 also measures the picture owning the glass (fbcon unbound, 12 screens read back equal); run 21 proved it on proven/1's base

Updated
: 2026-12-03


### Row 113

Step
: storage-readonly

Status
: done

Proof
: ufs-sustained-read

Run
: research walleye-proven-4-run-35-ufs-reads-on-the-composed-base

Proven on
: proven-4 boot.img bfc323a947174364bd8830cfa2e7680ce8d061a235b6f8f1c493b3121bfc33b2

Notes
: run 35: the composed base with UFS reads 1344 MiB of the card from RAM, rc=0 each step, boot chain equal after; the two UFS topics are still trying in [lists.proven] (a builder's to write known-good)

Updated
: 2026-12-03


### Row 114

Step
: rootfs-boots

Status
: partial

Proof
: ufs-sustained-read

Run
: research step-2-run-38-root-boots

Proven on
: proven-4-lease boot.img 9cc8c10a, rootfs.img 8b06d486

Notes
: Run 38: on the composed base (int/walleye/proven/v7.3/4) the root on system_a, read-only under a tmpfs overlay, reached OpenRC, sshd and the suite's report from the phone's own UFS. Partial: the step's own procedure (procedures/rootfs-boots-on-the-pixel-2.rs) was not run, and the root is entered from the lab's ramdisk by osfact, not by the image itself.

Updated
: 2026-12-13


### Row 115

Step
: modem-seen

Status
: done

Proof
: modem-mm-starts

Run
: modem-run-42-stays-up

Proven on
: modem image f59a6fbf (kernel int/walleye/ufs-off-modem-part/v7.3/1)

Notes
: run modem-boot-20261223-005640: ModemManager lists 1 modem (qcom-soc, qrtr0 qmi, rmnet_ipa0 net) from about 82 s of uptime; no DOG_HB to the 121 s read; state failed, sim-missing; RAM-booted test image, not an installed system

Updated
: 2026-12-23


### Row 116

Step
: modem-registered

Status
: partial

Proof
: modem-operating-mode

Run
: modem-run-46-set-mode

Proven on
: modem image af5cbe0d (kernel int/walleye/ufs-off-modem-radio/v7.3/1)

Notes
: run modem-boot-20261223-085326: set to low-power, then online, the modem accepts both and reads online at 120 s (outcome a), stays up; not registered - no SIM in slot 1, so registration is not measured yet; RAM-booted test image

Updated
: 2026-12-23


### Row 117

Step
: charger-online

Status
: partial

Proof
: tests/health/base/charger-online.sh

Run
: research charger-root-run-47

Proven on
: proven-4-lease boot.img 9cc8c10a, root 50fa1f0a

Notes
: On the proven kernel (7.3.0-proven-4) the root's own check passes: pmi8998-charger type USB, online 1 (run 47). Partial: only the cable-in state seen (the cable is the link); voltage and current not read.

Updated
: 2026-12-23
