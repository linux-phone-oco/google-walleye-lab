# proven-6's host half: the kernel, dtb, ramdisk and boot.img with the modem (2026-12-24, item walleye-proven-6-modem)

Built on the lab host; no phone touched. **Not proven-6 yet: no root, no plan, no `[images.proven-6]`, nothing booted.** The root waits on lab-built programs in an Alpine root (lab-tools).
The tag `int/walleye/proven/v7.3/5` is local and not pushed.

## What it is

proven-5's files with one change, the modem: the kernel of the tag /5 (`[lists.proven]` with `topic/walleye-modem` and `topic/htc-radio-smem`), its dtb, proven-5's ramdisk with this
kernel's modules and the three modem ones, and the boot image the pinned osfact packs of them.

## Where it is kept (the lab machine, folders named by content; none is written again)

| folder under `~/Projects/walleye-build/proven-6/` | file | sha256 |
|---|---|---|
| `kernel/30048a784e7a/` | `Image.gz` | `30048a784e7a4c65dfa85d05ffbff1e88c5e2cee5964aaac7e49f8b850da9bcf` |
| | `System.map` | `5953745e2fc8aa9f35971fcc04143f48fd89829211cead79dc65d1edacdf5813` |
| | `kernel.config` | `066550406adfaf64743b9d440fa1f3da6c5f5155536ddc793e761ca9685252b2` |
| | `SHA256SUMS` (these three and `modules/`, 1667 of them `.ko`) | `fe49cfd2620e8f23e74d854a0195e833604abcad95580beab387860f0892932e` |
| `dtb/2b6e1f31eff5/` | `msm8998-google-walleye.dtb`, beside it `dtb.diff` | `2b6e1f31eff5cb2ede513f58251ff812a2ddc3a15e6b6c443d2d5ed57138a9d8` |
| `boot/97c936e795e8/` | `boot.img` | `97c936e795e8b4a77f96ed0f873108ddca2dca1b3b6ced89ab3542476bc7dc8f` |
| | `parts/ramdisk` | `7aadbef7d1e07091dd2cbcbc44ed28921e661f1998fdac9cc2e743c69df1e4df` |

## The scripts, as run

`build-kernel.sh.txt` (with `release.config`), `dtb-steps.sh.txt` (the stub nodes it generates beside itself are not kept: the script makes them again from the control's dtbo), `ramdisk-steps.sh.txt` (it wrote `ramdisk.spec` and `display-modules.list`).

## Checks

- Kernel built twice, every one of the 1684 summed files equal. The first pair was equal but for `msm.ko`'s 20 build-id bytes: the display driver's `gen_header.py` writes blocks in
  Python's hash order (upstream item `msm-headers-hash-order`; `PYTHONHASHSEED=0`). The first of the kept pair is an earlier clean build with `drivers/gpu/drm/msm` built again under the
  seed; the second is from an empty folder.
- The compiler is clang 23.1.7; proven-4's kernel, which proven-5 runs, was built by 23.1.5. A second difference from proven-5 that was not chosen.
- Against proven-5's dtb: the modem and IPA nodes, their smp2p entries, and phandle numbers (`dtb.diff`).
- Controls: proven-5's files pack to proven-5's ramdisk again, and osfact packs its parts into its boot.img again (761d428c). The new ramdisk and boot.img are each equal twice.
  `lpoco-bringup image swap` into proven-5's boot.img keeps that image's AVB salt, so it does not give osfact's file for new parts: the image is osfact's.
- Stacked entries (rhizoid `assemble-stacked-entry-untested`): no branch of `[lists.proven]` has a commit past its tested commit (`git rev-list TESTED..BRANCH` empty for all ten), so the
  modem topics bring no untested commit of a proven entry. `rhizoid assemble` of the list answers /5 unchanged under 0.5.2 and 0.6.0.
- Root 8b06d486 packs byte-equal from its own declaration (rootfs.img 8b06d486, root.tar.gz 6d8bec42, boot.img 9cc8c10a).

## Not known yet

Everything on the phone: that the image boots, that the modules load beside display, touch and UFS, that ipa binds after its firmware is linked, that the modem comes online.
