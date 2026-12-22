<!-- Generated from data/ by tad. Do not edit by hand. -->

# Parts

### Row 1

Component
: audio-earpiece

Status
: unknown

Notes
: No source found reporting this on this phone (surveyed 2026-11-17: the Nura wiki, pmaports, the mainline tree, kcxt/linux-wahoo). Nobody here has measured it. Settles with: the phone's own test on a booted Linux kernel.

Updated
: 2026-11-17

Judged
: unknown


### Row 2

Component
: audio-headphone

Status
: unknown

Notes
: No source found reporting this on this phone (surveyed 2026-11-17: the Nura wiki, pmaports, the mainline tree, kcxt/linux-wahoo). Nobody here has measured it. Settles with: the phone's own test on a booted Linux kernel.

Updated
: 2026-11-17

Judged
: unknown


### Row 3

Component
: audio-mic

Status
: unknown

Notes
: No source found reporting this on this phone (surveyed 2026-11-17: the Nura wiki, pmaports, the mainline tree, kcxt/linux-wahoo). Nobody here has measured it. Settles with: the phone's own test on a booted Linux kernel.

Updated
: 2026-11-17

Judged
: unknown


### Row 4

Component
: audio-speaker

Status
: unknown

Notes
: No source found reporting this on this phone (surveyed 2026-11-17: the Nura wiki, pmaports, the mainline tree, kcxt/linux-wahoo). Nobody here has measured it. Settles with: the phone's own test on a booted Linux kernel.

Updated
: 2026-11-17

Judged
: unknown


### Row 5

Component
: bluetooth

Status
: unknown

Notes
: No source found reporting this on this phone (surveyed 2026-11-17: the Nura wiki, pmaports, the mainline tree, kcxt/linux-wahoo). Nobody here has measured it. Settles with: the phone's own test on a booted Linux kernel.

Updated
: 2026-11-17

Judged
: unknown


### Row 6

Component
: camera-front

Status
: unknown

Notes
: No source found reporting this on this phone (surveyed 2026-11-17: the Nura wiki, pmaports, the mainline tree, kcxt/linux-wahoo). Nobody here has measured it. Settles with: the phone's own test on a booted Linux kernel.

Updated
: 2026-11-17

Judged
: unknown


### Row 7

Component
: camera-rear

Status
: unknown

Notes
: No source found reporting this on this phone (surveyed 2026-11-17: the Nura wiki, pmaports, the mainline tree, kcxt/linux-wahoo). Nobody here has measured it. Settles with: the phone's own test on a booted Linux kernel.

Updated
: 2026-11-17

Judged
: unknown


### Row 8

Component
: deep-sleep

Status
: unknown

Notes
: No source found reporting this on this phone (surveyed 2026-11-17: the Nura wiki, pmaports, the mainline tree, kcxt/linux-wahoo). Nobody here has measured it. Settles with: the phone's own test on a booted Linux kernel.

Updated
: 2026-11-17

Judged
: unknown


### Row 9

Component
: fastboot

Status
: unknown

Notes
: No source found reporting this on this phone (surveyed 2026-11-17: the Nura wiki, pmaports, the mainline tree, kcxt/linux-wahoo). Nobody here has measured it. Settles with: the phone's own test on a booted Linux kernel.

Updated
: 2026-11-17

Judged
: unknown


### Row 10

Component
: modem-calls

Status
: unknown

Notes
: No source found reporting this on this phone (surveyed 2026-11-17: the Nura wiki, pmaports, the mainline tree, kcxt/linux-wahoo). Nobody here has measured it. Settles with: the phone's own test on a booted Linux kernel.

Updated
: 2026-11-17

Judged
: unknown


### Row 11

Component
: modem-data

Status
: unknown

Notes
: No source found reporting this on this phone (surveyed 2026-11-17: the Nura wiki, pmaports, the mainline tree, kcxt/linux-wahoo). Nobody here has measured it. Settles with: the phone's own test on a booted Linux kernel.

Updated
: 2026-11-17

Judged
: unknown


### Row 12

Component
: modem-sms

Status
: unknown

Notes
: No source found reporting this on this phone (surveyed 2026-11-17: the Nura wiki, pmaports, the mainline tree, kcxt/linux-wahoo). Nobody here has measured it. Settles with: the phone's own test on a booted Linux kernel.

Updated
: 2026-11-17

Judged
: unknown


### Row 13

Component
: nfc

Status
: partial

Evidence
: walleye-nfc-by-neard-run

Notes
: nfc0 opens and neard polls (run 18); no tag read. Not on the composed base yet.

Updated
: 2026-12-01

Judged
: unknown


### Row 14

Component
: sensors

Status
: unknown

Notes
: No source found reporting this on this phone (surveyed 2026-11-17: the Nura wiki, pmaports, the mainline tree, kcxt/linux-wahoo). Nobody here has measured it. Settles with: the phone's own test on a booted Linux kernel.

Updated
: 2026-11-17

Judged
: unknown


### Row 15

Component
: usb-otg

Status
: unknown

Notes
: No source found reporting this on this phone (surveyed 2026-11-17: the Nura wiki, pmaports, the mainline tree, kcxt/linux-wahoo). Nobody here has measured it. Settles with: the phone's own test on a booted Linux kernel.

Updated
: 2026-11-17

Judged
: unknown


### Row 16

Component
: wifi

Status
: unknown

Notes
: No source found reporting this on this phone (surveyed 2026-11-17: the Nura wiki, pmaports, the mainline tree, kcxt/linux-wahoo). Nobody here has measured it. Settles with: the phone's own test on a booted Linux kernel.

Updated
: 2026-11-17

Judged
: unknown


### Row 17

Component
: fingerprint

Status
: unknown

Evidence
: research/walleye-fingerprint/2026-11-19/README.md

Notes
: Identified from the vendor dtb 2026-11-19: FPC (compatible fpc,fpc1020), irq GPIO86, reset GPIO128, vdd_io PM8998 S4, SPI bus not named (TrustZone side). Exact chip and bus settle with an SPI HWID read; no driver on mainline or libfprint.

Updated
: 2026-11-19


### Row 18

Component
: haptics

Status
: partial

Evidence
: research walleye-drv1-tried-drv2624-probes

Notes
: DRV2624 bound at 0-005a with its input device (2026-11-19); no effect played yet; the rail that powers it is unread.

Updated
: 2026-11-19


### Row 19

Component
: kernel

Status
: partial

Evidence
: step-2-run-38-root-boots

Notes
: The composed base int/walleye/proven/v7.3/4 boots our root from the slot; it falls back to Android by itself (run 39).

Updated
: 2026-12-13


### Row 20

Component
: storage

Status
: partial

Evidence
: step-2-run-38-root-boots

Notes
: 1344 MiB read on the composed base (run 35); the root boots from system_a, read only under a memory overlay (run 38). Writes under mainline not tried.

Updated
: 2026-12-13


### Row 21

Component
: display-panel

Status
: partial

Evidence
: walleye-touch-guided-run-21-proven

Notes
: Lit on the composed base and seen by the author (run 21). Partial, not works: three cold boots in any module order are still open (step display-boots-any-order).

Updated
: 2026-12-01


### Row 22

Component
: touchscreen

Status
: works

Evidence
: walleye-touch-guided-run-33-picture-owns-the-glass

Notes
: Five asks pass on the author's touches on the composed base (runs 31 and 33).

Updated
: 2026-12-03
