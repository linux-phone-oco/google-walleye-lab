# Walleye's two .deb parts installed in an arm64 trixie (2026-12-23)

Item walleye-debs-install-in-arm64-trixie: the "not known yet" of research deb-parts-packed. The two packages of
`~/Projects/walleye-build/deb-parts` were installed by apt in the official arm64 trixie root on the lab host, in a user
namespace with qemu-aarch64 registered only there - surya-lab's way (its `debian/check.sh`). Nothing was installed on
the host, and no phone was touched.

| File | What it is |
|---|---|
| run.sh.txt | the commands as run: surya's check.sh line for line, handing walleye's packages and in-root script to surya's own `debian/enter-arm64.sh` (surya-lab at 1de5010), run unchanged |
| in-the-root.sh.txt | what ran inside the arm64 root; its expected hashes are from 2026-12-23-deb-parts/install-amd64-trixie-arm64-foreign.txt |
| install-arm64-trixie.txt | text the run printed, whole |

What it shows:

- In debian 13, `dpkg --print-architecture` arm64 and `uname -m` aarch64: `linux-google-walleye_0.1.0_arm64.deb` (19cbeea3)
  and `google-walleye-boot_0.1.0_all.deb` (644031e1) install by apt from the dated archive (snapshot 2026-12-18), both
  listed `ii`, `dpkg --audit` empty; mkbootimg 1:34.0.5-12 comes in as the dependency and runs.
- `dpkg -L linux-google-walleye` lists `/usr/lib/modules/7.3.0-proven-4/vmlinuz` (5aded97f) and
  `/usr/lib/modules/7.3.0-proven-4/dtb/qcom/msm8998-google-walleye.dtb` (1755e49b): the same bytes and modes as the amd64
  install, the dtb proven-4's.
- The host's `/proc/sys/fs/binfmt_misc` listed the same entries before and after.

What it does not show (not known yet): the root's pack with these parts and its boot; that the kernel-install plugin
writes a usable image (deb-parts-packed, point 3).

Surya's `enter-arm64.sh` served walleye without a change; what differs per phone is the packages and the script run in
the root. So the way fits both phones and is proposed to lab-tools as one tool (research row, "Proposed"); the two
files here are kept as text and are no program of this lab.
