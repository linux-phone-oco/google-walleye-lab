# proven-5: proven-4-lease held for the flow's hour, with the root that says healthy (2026-12-24, item walleye-proven-5-charger)

Built on the lab host; no phone touched. **NOT BOOTED under this name: not known yet.** UFS is on in it, as in proven-4: it boots only through an install plan, under the stage go.

## What it is

proven-4-lease with two changes.

- **The petter's hard limit, 900 -> 4500 s** (surya's lab's figure for its hour). `/init` is `build/initramfs-osfact-lease/init` with that number changed and nothing else
  (`reboot_hold::init_of`, the number from `[install.lease.proven-5]`; `init.diff`: the petter's line and the two comments that say the limit). Window 180 and lease-ahead 120 are unchanged.
- **The root** is, since the key-only sshd drop-in (the last section), 46e7aabf: one file more than that of research walleye-root-health-0-65-4 (the one that passed in run 55): the charger check, the nine known gaps, lpoco-health 0.65.4. Against
  proven-4-lease's own root (9693053f) it also carries step 2's later files and packages: the ufs-sustained-read check with its deadline, and newer apk-tools, libapk, dbus,
  lpoco-console-scale, mdev-conf and xz-libs (`packages-against-proven-4-lease.diff`). The composition file says the same parts, ufs the one unproven.

Kernel (90c13323), dtb (1755e49b), kernel config and the static petter (6bd4cc9a) are proven-4-lease's files; nothing was compiled for the image.

## What was built (SHA256SUMS; ~/Projects/walleye-build/proven-5/root/46e7aabf061a, proven-5/parts and images-proven-5)

- ramdisk 25dbab3c (`ramdisk-steps.sh.txt`, `ramdisk.spec` = proven-4-lease's)
- boot.img 761d428c, rootfs.img 46e7aabf, root.tar.gz 37a65864 (run 55's root fa0bd96f plus the key-only sshd drop-in: the section below), packages c8a7e38c (`pack.sh.txt`, `pack.log.txt`; osfact at the pin, lab-tools at the pin's tag)
- install.toml a1676dd1: one start from memory (boot, push, enter, the health report and its verdict, the way back). The proof runs it three times in a row.
- install-hour.toml a203b522: the hour's start. `plans.sh.txt` makes both; `plan.diff` is their difference, two lines (the check and `check_wait = 4200`).

The copies of the plans kept here carry one line the built files lack, the plan's `#:schema`.

## The pack's folder is named by its content

proven-5's pack is `~/Projects/walleye-build/proven-5/root/46e7aabf061a`: the first 12 hex of its rootfs.img's sha256, as surya's lab names its root folders. Run 56 is why: a pack
rebuilt in place was booted under a go that named the one before.

These two scripts and `image_pack` are a BRIDGE, kept small: lab-tools' item pack-folder-named-by-content (filed by orchestration) will have `osfact pack` name the folder itself
for every lab, and they go when it does.

- `pack.sh.txt` packs in a folder of its own run and only then moves the pack there. `procedures/steps/examples/image_pack.rs` never writes over what is there: it compares byte for
  byte, changes nothing where equal and fails on other bytes under the same name.
- `plans.sh.txt` makes the plans in that folder (image-install writes absolute paths into them) and writes its `SHA256SUMS` last; a folder that has one takes nothing more.
- `walleye-proven-image` reads `root/<12 hex of root_sha256>` where device.toml declares a root, and refuses a folder whose rootfs.img is not that sum. An image without
  `root_sha256` keeps `pack/`, as does one packed before this: proven-4-lease, whose row of tests/host/proven-images.toml says `pack_beside` (its `pack/rootfs.img` is held to
  the declared root too).

`proven-5/pack`, `pack2`, `SHA256SUMS` and `parts` are as they were: `pack` is the earlier pack, run 56 booted from it, and it is the folder go 2 (#2205) names for the four runs of the proof; `plans.sh.txt` refuses to write into it (found by the review: it could have). rootfs.img, root.tar.gz, boot.img, packages,
image-set.json and distribution.toml of the two packs are byte-equal. The plans differ by the paths alone, two lines each: install.toml 09e57890 -> a1676dd1, install-hour.toml
5b8c35bf -> a203b522, install-steps.toml likewise.

What the name does not cover: it is the root's alone. A pack with the same root and another boot image (another ramdisk or kernel) or other plans cannot land beside this one: the
move fails and says so, and such a step needs a word on its name. `ramdisk-steps.sh.txt` still writes `proven-5/parts/ramdisk` in place; the folder's `SHA256SUMS` lists the parts,
so a changed one shows.

## The checks judge the verdict

Both plans' checks end 1 unless the verdict is healthy with 0 fail: `lpoco-health RUN: healthy: P pass, G in known gaps, S not measured, 0 fail` (lab-tools `health/src/main.rs`,
`verdict` and the `eprintln!` after it, tag `lpoco-health-v0.65.4`). The report and the verdict are printed first, on every try. The judging is one text: device.toml's `[install.root]
check`, which image-install writes into install.toml, judges the boot log, or the file `HEALTH_SAID` names; the hour's check is its own text (`hour-check.toml.txt`), which sets that
name to its own run's output, and then the same check (`procedures/steps/examples/image_hour_plan.rs`). `procedures/steps/tests/hour_plan.rs` runs it, and the lines the dry runs
say ssh sends, against what run 54 printed (UNHEALTHY: fails) and run 55 (healthy: holds).

**What the keeper sees on an unhealthy report.** image-install tries a failed check again until `check_wait`, a second apart (`image-install/src/install.rs`, `Started::run`, tag
`image-install-v0.1.0`): no status says "failed for good", a limit of image-install's. So the report stands once per try in the run's `install.log` until 300 s are over (the hour's:
4200 s), with `---the verdict is not healthy with 0 fail` after it; the suite is not run again. The run then ends `step 3 (enter root) failed: the check ... did not hold within N s
of the start (its last try: ...)` with that last try's words whole, takes its way back, and exits non-zero. `[install.partition_root] check` (step 2's) still judges no verdict.

## The hour's check

It does not hold before 3600 s of uptime (it sleeps 30 s a try). Then it starts `lpoco-health run` once, in the background, since image-install cuts one try at 60 s
(image-install/src/install.rs, `held`), and once that run has ended says its exit status, the lease, the petter's lines, both reports' names, the end of `dmesg` and the run's output
with its verdict; then the pack's check prints the report and judges that verdict. The boot's verdict is printed, not judged, by the hour's.

The waits: connection 60 + push 60 + sshd 60 + check 4200 = 4380 s, within the lease's 4500 (image-install/src/install.rs, `read` and `bounds`; image-install/src/lease.rs, `check_bounds`).

## Checks on the host

- control: proven-4-lease's unpacked files and spec pack to 956283cf again; the new ramdisk twice equal; read back, `/init` is the derived text and no other file or archive entry differs.
- pack: built twice equal, a second pack (pack2) equal; root.tar.gz, rootfs.img and packages equal to run 55's; `root_sha256` held by osfact. The three scripts run again gave every sum of SHA256SUMS again.
- boot.img unpacked: kernel, dtb and header as proven-4-lease's (the ramdisk's size apart), ramdisk = parts/ramdisk.
- `image-install check` of both plans: ok; the hour's plan with check_wait 4400 is refused (4580 s past 4500). Both dry runs: dry-run-install.txt, dry-run-install-hour.txt.
- procedures/steps: `cargo test --locked` (804 + 5 + 9 pass, 1 ignored), fmt, clippy `-D warnings`. The plans' check tests run them as shell lines against stand-ins, under the host's `sh` and under busybox 1.37.0.
  `touch::guided_walkthrough::the_right_touches_pass_and_the_glass_was_written_to` failed once in a full run under load and passed in the next three alone and two full ones.
- `walleye-images-complete`, `walleye-version-words`, `walleye-sources`, `make land-check`, `make verify`, `bin/attended check`, `bin/check-device-toml.sh` (lpoco-lab 0.65.4): pass.
- `walleye-proven-image --image proven-5`: 12 of 12 pass. An image's number counts compositions and a tag's counts kernels, so its row says `keeps_kernel_of = "proven-4"`
  (the tool holds its `parts/kernel` and dtb to proven-4's) and its release is 7.3.0-proven-4.

## proven/5 as a base: everything that differs from proven-4's

proven/5 stands as a base of its own, not as "proven-4 plus the charger". Each line below is a diff of the unpacked packs, run on the lab host. **From proven/6 on, each step is
one change against proven/5, held by the package pins: the pins file is `~/Projects/walleye-build/proven-5/root/46e7aabf061a/packages` (c8a7e38c).**

**The same** as in both older images: kernel (90c13323), dtb (1755e49b), kernel config, the boot image's header and command line, and the root's composition file byte for byte
(the same parts with their runs, ufs the one unproven).

**Against root 9693053f** (proven-4-lease's first root, `proven-4-lease/pack-2026-12-04`, boot 9cc8c10a):

- **Packages**, 12 of 72 at another version (`packages-against-proven-4-lease.diff`, which is also the diff from that root's `packages`): apk-tools and libapk 3.0.11 -> 3.0.12; dbus,
  dbus-daemon-launch-helper, dbus-libs, dbus-openrc 1.16.2-r2 -> 1.16.6-r0; lpoco-console-scale and -openrc 0.59.42 -> 0.60.5; lpoco-health and -openrc 0.59.42 -> 0.65.4;
  mdev-conf 4.10-r0 -> r1; xz-libs 5.8.4 -> 5.8.5.
- **Root files**: 54 differ, 4 added, 48 changed, 2 removed (`base-root-files-against-9693053f.txt`).
- **The lab's own health checks** (`usr/lib/lpoco-health/device/base`, `base-health-lab-checks.diff`): `charger-online.sh` added; `ufs-sustained-read.sh` changed (a deadline a
  step); `kernel-from-proven-list.sh` and `touch-axes.sh` the same.
- **The suite's** (lpoco-health 0.59.42 -> 0.65.4; lines differing per file in `base-health-suite-lines.txt`): `conditions/05-declaration.sh` added, none removed; changed: all 19
  files under `checks/`, `conditions/10-modem.sh`, `conditions/20-network.sh`, `lib.sh`. Where one line differs in a check, it is a removed licence line.
- **health.env** (`base-health-env.diff`): `GAPS` from empty to `wifi bluetooth camera-rear camera-front haptics nfc sensors usb-otg`; `PIECE_FILES` gains `charger-online.sh`.
- **Ramdisk**: `/init` alone, one number, the petter's hard limit 900 -> 4500 s (on its line and in two comments, `init.diff`). The boot image differs in the ramdisk only.

**Against proven-4** (root 4e48ad0a, boot bfc323a9), in short: health checks and `health.env` differ exactly as above (the two older roots hold the same ones). Packages: the same
list, but from lpoco-health 0.59.40 and lpoco-console-scale 0.59.13 (`base-packages-against-4e48ad0a.diff`). Root files: the same, and `usr/share/osfact/packages` is new
(`base-root-files-against-4e48ad0a.txt`). Ramdisk (`base-ramdisk-against-4e48ad0a.diff`): proven-4's `/init` restarts the phone itself at about 180 s, with no lease; proven-5
adds `bin/walleye-petter` and the petter's line in `/init`.

## Not for this proof

The pack folder also holds `install-steps.toml` and `install-steps-left-to-itself.toml`, made by `image-install plan` from the declared steps. **They write the spare slot.**
Neither is part of the flow's proof and neither is ever run for it: proven-5's proof writes nothing to a slot.

`install-steps.toml` is read by `walleye-proven-image`'s twelfth check, which fails a pack whose steps plan nobody reviewed: it is kept here (`install-steps.toml`, with the
schema's line), differs from proven-4-lease's reviewed plan in the lease's hard limit and the two images (`steps-plan.diff`), and is only dry-run by the check. No dry run of
it is kept: proven-4-lease's stands for it (`steps_dry_run_of`). The check does not read `install-steps-left-to-itself.toml`.

## Not known yet (no phone has shown it)

- that the image boots under this name;
- that a lease holds a boot past 900 s, and that the petter's 4500 s limit behaves on the phone as 900 did;
- that the hour passes: the USB link, ssh and the lease's writes staying up that long, the battery and heat over it;
- that the root's sshd and shell leave the background suite running and end the try at once (tried with a local shell only);
- what a second `lpoco-health run` in the same boot, from ssh and not from the service, says, and so what health says at the hour's end.

## 2026-12-24, later: ssh takes a key only (the root is fa0bd96f plus one file)

Read on the host in root fa0bd96f by the walleye coordinator: etc/ssh/sshd_config says nothing of passwords, so OpenSSH's default offers them, against decision
2026-11-20-walleye-rootfs-login-console-open-ssh-key-only. parts/lab/usb-access.toml (the lab's way into the root, in every composition) now lays
`etc/ssh/sshd_config.d/50-key-only.conf`: `PasswordAuthentication no`, `KbdInteractiveAuthentication no`. The root's sshd_config reads that folder first (its Include, line 15).

- **The root**: packed again by pack.sh.txt from the same pins and kept packages, twice equal: rootfs.img 46e7aabf, root.tar.gz 37a65864, packages c8a7e38c as before.
  Against fa0bd96f's tree one thing differs, the new file (`root-against-fa0bd96f.txt`). boot.img is 761d428c as before. [images.proven-5] root_sha256 says 46e7aabf: osfact
  refused the pack until it did.
- **sshd -T** on each root's etc/ssh, on the host (`sshd-T.txt`; the host's OpenSSH, not the root's 10.3_p1 binary): PasswordAuthentication yes -> no,
  KbdInteractiveAuthentication yes -> no; PubkeyAuthentication yes, PermitEmptyPasswords no and PermitRootLogin prohibit-password in both - so root's password was
  refused before too, by sshd's own default for root, though passwords were offered; root's shadow field is empty.
- **The replay**: run 55's 42 readings (`run-55-as-a-check.sh.txt`) through lpoco-health 0.65.4 with this root's health.env (equal to run 55's root's):
  `healthy: 22 pass, 9 in known gaps, 11 not measured, 0 fail` (`replay-run-55.txt`), run 55's own verdict.
- **The plans** made again (plans.sh.txt): install.toml 09e57890, install-hour.toml 5b8c35bf; against the plans before only the root's sha256 differs; `image-install check`
  passes both, the dry runs are renewed. install-steps.toml's kept copy and steps-plan.diff carry the new sum.
- **The reading from outside** on a started root, from the lab host: `ssh -o PubkeyAuthentication=no -o BatchMode=yes -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null root@172.16.43.1 true`
  must end with `root@172.16.43.1: Permission denied (publickey).` - the list in the brackets `publickey` alone, not `publickey,password,keyboard-interactive` (a line
  "Permanently added ... to the list of known hosts" comes before it). Without the two host-key options it says `Host key verification failed.` whatever the config: found by the
  review, which measured both texts with the host's sshd on 127.0.0.1 under the old and the new config. It cannot stand in install.toml's check: that check runs on the phone,
  and this is what the phone offers a stranger from outside. WHO RUNS IT IS NOT SETTLED: the lab's guard refuses a session's own ssh to the phone, and lpoco-lab has no
  outside-login check - a gap named to the coordinator; until a tool takes it, the reading is taken only by the way the coordinator names.
- **No timers**: the Debian timers surya found do not apply to this root - no crond in any runlevel (boot: networking; default: dbus dnsmasq lpoco-awake
  lpoco-console-scale lpoco-health sshd udev-postmount; sysinit: udev udev-settle udev-trigger), and etc/periodic holds no file. Read from the unpacked root.
- 8b06d486 packs byte-equal from its own declaration on the pinned osfact (`SHA256SUMS.8b06d486-after-the-drop-in`; packed again after this change; its declaration's usb-access is its own commit's).

Not known yet: that the root's own sshd 10.3 reads the drop-in as the host's 10.6 does (the keeper's reading says).

**What went wrong on the way, and what a phone then showed.** This repack was made IN PLACE, in ~/Projects/walleye-build/proven-5, at 02:17, by walleye-builder, while
walleye-keeper stood between its dry run of the old plans and its boot: run 56 (research walleye-proven-5-run-56) therefore booted this root, 46e7aabf, not the fa0bd96f its
go named, and the keeper stopped the series after that one start. The builder's fault; the move of a pin had no part in it. The rule taken from it: a pack a go names is never
rebuilt in place - the new one is built beside it and the declaration moved to it. What run 56 measured is that start: boot 761d428c with root 46e7aabf, rc 0, healthy with 0 fail.
The build folder's own SHA256SUMS lists no plan since the repack (pack.sh.txt writes it; the plans' sums are in this folder's SHA256SUMS); it was left as it is, the folder
not touched again while a run may read it.
