# Walleye's kernel and device layer as .deb parts (2026-12-23)

Item walleye-debian-root-deb-parts, the part split off on 2026-12-23: the .deb parts that do not depend on USB access.
`lpoco layer pack --format deb` (lpoco 0.62.9, nfpm on the lab host) on device.toml's `[layer]` at 65e46345, with
proven-4's kernel and dtb as the finished build. Nothing was built into a root, and no phone was touched.

| File | What it is |
|---|---|
| pack-deb-parts.sh.txt | the commands as run |
| SHA256SUMS.deb-parts | the two packages (kept in ~/Projects/walleye-build/deb-parts); two packs equal |
| linux-google-walleye.nfpm.yaml.txt, google-walleye-boot.nfpm.yaml.txt | the nfpm configs lpoco wrote (build paths shortened to BUILD) |
| install-amd64-trixie-arm64-foreign.txt | text a clean debian:trixie container printed: both installed by apt, listed `ii`, each file's sha256 and mode, the two generated scripts |

What it shows:

- `linux-google-walleye_0.1.0_arm64.deb` (19cbeea3) holds `/usr/lib/modules/7.3.0-proven-4/vmlinuz` (5aded97f, proven-4's
  Image.gz 90c13323 unpacked) and `dtb/qcom/msm8998-google-walleye.dtb` (1755e49b, proven-4's dtb byte for byte).
- `google-walleye-boot_0.1.0_all.deb` (644031e1) holds the kernel-install plugin and `/usr/libexec/google-walleye-bootimg`;
  it depends on `mkbootimg`, which trixie has (1:34.0.5-12, arch all).
- Both install and list in trixie 13 on amd64 with arm64 as a foreign architecture; neither has a maintainer script.

What it does not show (not known yet):

- The install in an arm64 trixie: the lab host has no arm64 emulator. lab-tools' CI job osfact-deb-arm64 can.
- The root's pack with these parts and its first boot: they wait on usb0's reader on Debian.

Seen on the way, each lab-tools' to answer (sent to the walleye coordinator):

1. No `google-walleye-config` package is written: `[layer]` declares no file and boots by android-bootimg, so the
   device layer in .deb is `google-walleye-boot` alone. The item's proof names google-walleye-config.
2. The kernel package has no modules: proven-4's build kept none (its config has 1503 `=m`), as the proven Alpine
   root runs with none.
3. The generated `google-walleye-bootimg` joins vmlinuz and the dtb as they are and calls mkbootimg: it does not
   read `[boot]` kernel_compression = "gzip", avb_footer = true or partition_size. With this vmlinuz (42236416
   bytes) the image it would write is larger than the 32 MiB boot partition. The lab's images are packed by osfact
   from --built, not by this hook, so nothing made today is affected.
