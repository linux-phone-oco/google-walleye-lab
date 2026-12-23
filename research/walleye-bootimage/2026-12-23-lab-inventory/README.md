# The walleye lab's inventory, 2026-12-23

Item walleye-lab-inventory (research walleye-lab-inventory). A steward's read of main at e8f449a9. Nothing was removed or moved, and no phone or image was touched.
The cleanup that follows is walleye-lab-cleanup: small landings, one group at a time.

- `inventory.tsv` has 675 rows, one per entry, tab separated, with these columns:
  - `kind`
  - `name`
  - `serves_today`
  - `users`: procedures, steps modules, tests, tools, CI jobs of .github/workflows/check.yml, and open items.
  - `replaced_by`: the record that replaced the entry or answers it.
  - `verdict`: one of keep, move-to-lab-tools, fold-into-part-or-topic or remove.
  - `unsure_why`: empty when the verdict is sure.
  - `group`: the landing it can go in.

## How it was read

The rows were read in five parts. The steward read the top-level folders. Four forks of the steward, in parallel, read the rest:

| part | what it covers |
|---|---|
| A | device.toml's [images.*], [kernel_builds.*], [install.lease.*], [layer] and [[composition]]; every folder and file in build/ |
| B | procedures/*.rs and the steps crate's modules; device.toml's [procedures.*]; tools/, bin/, tests/ci, tests/health |
| C | tests/host/, tests/fixtures |
| D | every open or in-progress item, from `tad q next` and `tad q ready` |

Users were found by rg over the lab and by the base's queries. For Rust callers, the IDE bridge pointed at a worktree that is gone, so part B followed the `use crate::` graph instead.

The steward then reconciled the parts against each other, in rows marked "reconciled:":
- An entry kept only by an item that part D finds answered takes that item's group, and its verdict follows unless something else reads it.
- An entry marked remove while a kept item's proof needs it is kept. This applied to proven-1, -2 and -3, which walleye-proven-image-checks-one-tool's proof passes and steps reboot_hold.rs reads.

The group labels of the four parts were unified into one label per landing.

## Counts, checked against the Top's

| what | the Top said | measured |
|---|---|---|
| device.toml lines | 1581 | 1581 |
| [procedures.*] tables | about 30 | 36, one per procedure file; 3 are empty (transport, rehearse-transport, way-back) |
| images | - | 75 [images.X] (55 with a .recipe), 6 [kernel_builds.X], 1 [install.lease.X] |
| build/ files | 147 | 147 |
| build/ ramdisk folders | 18 | 19 initramfs-* folders; initramfs-vendor5 is the one beyond 18 |
| build/ folders in all | - | 21 (the ramdisk folders, dtb-crossover/, and series/ with 13 bisect .toml) |
| procedures/ | about 38 | 36 .rs (10 rehearse-*), README.md, steps/ |
| shell outside research/ | 9828 lines | 9750 lines in 217 tracked *.sh files; 9953 lines by `file`; 15865 lines with the 65 scripts that have a shebang and no .sh (the initramfs inits, bin/attended) |
| open items | 142 | 143: 134 open and 9 in progress. Likely 142 plus this item, which was opened the same day |

## Counts by verdict

| verdict | rows |
|---|---|
| keep | 430 |
| remove | 219 |
| fold-into-part-or-topic | 15 |
| move-to-lab-tools | 11 |

By kind, keep / remove / other:

| kind | keep | remove | other |
|---|---|---|---|
| top-level | 28 | 1 (rootfs/) | 1 fold (dt/) |
| images | 33 | 42 | - |
| kernel builds | 4 | 2 | - |
| ramdisk folders | 8 | 11 | - |
| other build/ folders | 1 (dtb-crossover/) | 1 (series/) | - |
| build files | 26 | 12 | 3 move |
| procedures | 11 | 26 | - |
| [procedures.*] tables | 10 | 26 | - |
| steps modules | 44 | 5 | - |
| tools | 16 | 2 | 2 move |
| host tests and selftests | 104 | 57 | 6 fold, 4 move |
| host data | 11 | - | 1 move |
| open items | 100 | 34 | 8 fold, 1 move |

Every row of `inventory.tsv` carries its kind and verdict. The table above leaves out the kinds that are all keep: bin, CI tests, health checks, fixtures, the lease and the layer.

## Kept by the brief, whatever their own try

These are kept whatever their own try's state:
- **Proven images in use**: proven-4-lease and its kept packages (~/lab-material/walleye/kept-packages/8b06d486), modem-defconfig, modem-radio, and pack-charger-kept (a pack on the lab, research charger-root-kept; not a device.toml image).
- **What they are built from**: their kernel builds, their ramdisk folders (initramfs-osfact-lease, initramfs-modem) and their build scripts.
- **The way back**: slot-fallback-on-the-pixel-2 and the 25 steps modules it reaches, most of them through settings.rs; [install.way_back*]; the walleye-reboot image and build-reboot-bin.sh.
- **The CI jobs that guard those.**

Some images are kept only as another kept image's recipe control:
- l6 → b1 → b2 → b-d5 → b-r5 → b-r5-smmu → b-r5-smmu-id
- z20 → z21 → slpi → nfc → nfc-defconfig → ufs-on-board
- z20 → wdt1-a → pon-read, wdt1-b, wdt2-hard

## Groups that can go in one landing (members not kept)

| group | members | what goes together |
|---|---|---|
| own-ufs-root-stage2 | 41 | the lab's own UFS root of stage 2: 7 ufs-root* images, 6 initramfs-root* folders, kernel build walleye-ufs-on, walleye-diag.config, the rootfs-boots, rw-write and wdt0-state procedures with their rehearsals and tables, 8 ufs-root init tests, and 6 stage-2 items answered by walleye-install-flash-boot-run. Replaced by osfact's step 2 (proven-4-lease). Same landing: tests/host/cmdline-over-budget.toml's ufs-root exceptions and the steps tests that read ufs-root-booted-slot-production-rw and initramfs-root |
| display-finished | 18 | 11 display items answered (research walleye-display-l7-looks-seen, walleye-display-reset-image-b-r5-tried-signs-vanish, walleye-display-defconfig-glass-witnessed, walleye-display-identity-client-list-run-1-witnessed, the proven-2 root runs 28 and 29); the display-at-boot and display-stripes procedures with their tables; l7; display-at-boot-init.sh |
| try-display-dsi-crossover | 17 | 15 display-panel-series-x*/dyndbg/drmdebug images, build/dtb-crossover's g/r/rails dtsi, dts-norm.awk; tools/walleye-dtb-crossover and dtb-crossover*.sh follow once walleye-display-dsi-whole-tree-dtb-diff closes |
| own-alpine-root-stage1 | 14 | the old Alpine root for system_a: alpine-rootfs v1-v4, the install-rootfs and install-boot procedures with their rehearsals and tables, tools/walleye-rootfs, rootfs/ |
| old-board-file | 9 | build-all.sh, build-bootimg.sh, check-bootimg.sh, build-kernel.sh, dt/, the 4 touch dtb tests: item walleye-old-board-file-retires is this landing |
| banner-z5-z6-tries, try-display-delay-bisect, vendor-facts-vf-tries | 8 each | the banner checks with their selftests; b-d15..50 and b-s5 with the bisect procedure; the vf readers with initramfs-vendor* |
| charger-hang-chain-moot, try-alpine-ramroot | 7 each | the c4, c6 and charger-init-bisect items with restart-check and charger-check (folded); b-a5, alpine-rootfs-v5, initramfs-ramroot, alpine-login-on-the-glass, tools/walleye-ramroot |

Groups of 5: ml-pstore-tries, modem-runs-40-46-answered, pmic-superseded-by-v1, try-cmdline-cut, try-reboot-twice, try-transport.

Every removal also does these, in the same landing:
- drops its tests/host/SOURCES.toml row, or tools/walleye-sources refuses;
- drops its [procedures.X] table, its Try in steps settings.rs, and any stand-in line in CI's attended-tries job;
- re-points a build/claim-steps.sh claim that names it as proof;
- leaves tools/walleye-images-complete whole: no kept image's recipe may name a removed control.

## Open items answered by recent work (part D)

**Runs 40-46**, all answered by research modem-run-42-stays-up:

| item | verdict |
|---|---|
| walleye-modem-mm-lists-modem-after-init | remove |
| walleye-modem-mm-net-port-candidate | remove |
| walleye-modem-net-port-ipa-try | remove |
| walleye-modem-net-port-mm-nonet | remove |
| walleye-modem-mm-sees-modem | fold into walleye-modem-lease-held-image (only its 10 minutes are left) |

The three items the Top named are **not** answered by those runs:
- **walleye-modem-sim-registers**: no SIM was in the tray (research modem-after-up-read). Kept.
- **walleye-modem-by-root-services**: runs 40-46 used the ramdisk image. Folded into walleye-modem-on-composed-base.
- **walleye-modem-tqftpserv-serves-what-the-modem-asks**: answered in part (modem-whole-logs-run, modem-run-41-logs-read). Folded into walleye-modem-tqftpserv-clean-reads-the-new-words.

**Other items answered** (record in brackets):
- walleye-try-pmic-wdt-v1 answers walleye-pmic-wdt-z10-read-pon-regs, -read-s2-regs and -bite-try-warm.
- walleye-install-flash-boot-run answers walleye-install-flash-boot and walleye-stage2-slot-a-pstore-try.
- walleye-reboot-reason-fix (walleye-rootfs-boots-run-7-bootloader-reached-android-late).
- walleye-usb-net (walleye-proven-4-lease-run-36-the-lease-holds-and-lapses and run 32).
- walleye-console-readable-composed ([[composition]] console/readable, run 29).
- walleye-go-lists-outcomes (idealkb backlog-go --outcomes).

**Moot**: walleye-try-c4, walleye-try-c6 and walleye-charger-init-bisect (charger-built-in, charger-root-run-47).

## Unsure

243 rows carry a note in `unsure_why`. Of those, 133 are rows not kept: they are the doubts to read before each landing. The others are notes on kept rows.

The verdicts most in doubt:

**Procedures to remove that may still be wanted:**
- proven-1-health: it is CI-guarded, and no one has confirmed that no keeper still boots this way.
- transport: worth keeping as a check after a lab-tools bump?
- nfc-boot: the nfc part may want a plain boot again.
- ufs-matched-image: walleye-ufs-pin-capture-fixture tests its step; both go together or neither.

**Items D closes by inference, not by a record naming them:**
- walleye-init-pets-from-first-act
- walleye-display-dsi-whole-tree-dtb-diff
- walleye-display-handover-driver
- walleye-display-backlight-sysfs-write
- walleye-display-backlight-defer-first-write
- walleye-way-back-measures-in-the-other-boots: moot only if slpi-boot, cmdline-cut-c1 and fastboot-reboot-twice go.

**Items whose proof's words ask more than the record shows:**
- walleye-usb-net: "within 60 s" was not measured as such.
- walleye-modem-mm-lists-modem-after-init: measured as modem-mm-starts.
- walleye-osfact-image-display and walleye-display-at-boot: the procedure or image named in the proof never ran.
- walleye-stage2-slot-a-pstore-try: not read whether pstore was read.

**Host tests with no caller found:**
- display-reset-gpio-single-claimant
- dtb-display-pinctrl-labels
- dtb-overlay-stub-refs: its replacement is inferred.

**Moves to lab-tools that need the owner's yes:**
- tools/walleye-cmdline-budget and tools/walleye-version-words
- tests/host/image-recipe.sh, kernel-build.sh (perhaps remove), part-compare.sh
- build/build-initramfs.sh: after walleye-ramdisk-by-roof-writer.

**Others:**
- build/series is research material: move it to research/ with a pointer, rather than remove it?
- rootfs/: slpi_boot.rs (kept) and qrtr-lookup.sh still read rootfs/overlay. Whether system_a still holds the v2 root was not read: no phone was touched.
- dt/: build-modem-image.sh, which builds the kept modem-defconfig, still reads it.

## Left

The table is whole for every kind the brief names. Not inventoried inside:
- research/: material, kept;
- docs/ and data/: the base;
- kernel/'s series records, except kernel/audio-adsp-q6, which keeps patch 0009 as a file beside its topic branch (noted on kernel/).
