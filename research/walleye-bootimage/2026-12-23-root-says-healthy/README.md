# The root's verdict with its known gaps, replayed on the host (2026-12-23, item walleye-root-says-healthy)

Made by walleye-builder on the lab host. Nothing was run on a phone. What a phone said is run 54's 42 outcomes
(research/walleye-bootimage/2026-12-23-migration-run-54/checks-run-54.txt); everything here is that text given again to the root's own verdict.

## The declaration

device.toml `[health] gaps` names the eight components never brought up on the proven root (nine failing checks: sensors has two), each with the open item
that ends it; parts/lab/health.toml's `GAPS` line carries the same words into the root (tests/host/osfact-health-in-root.sh holds the two together: pass).
Four items were filed for parts that had none: walleye-haptics-on-the-base, walleye-sensors-on-the-base, walleye-usb-role-switch,
walleye-nfc-part-in-composition.

## The root

Packed from this declaration as the charger root was (osfact 0.61.0, lab-tools at osfact-v0.61.0, `--pins` the proven pack's packages, `--kept` 8b06d486's
files, "built twice: equal", packages equal to the proven pack's): rootfs.img 3981a59f, root.tar.gz 84039370, boot.img 9cc8c10a (the proven one).
Against run 54's root (50fa1f0a, pack-charger-kept) the unpacked trees differ in one file, etc/lpoco-health/health.env, in one line (health-env.diff).
Kept for the keeper: ~/Projects/walleye-build/proven-4-lease/pack-gaps-kept, its plans by image-install 0.1.0 (SHA256SUMS.gaps-kept); the dry run of its
install.toml lists the charger plan's 17 steps, with this root's sum.
8b06d486 itself: its own declaration is not this one, and it packed byte-equal on these pins today (research walleye-image-install-migrated).

## The replay

lpoco-health 0.60.5 (the root's own release, built for the host from tag lpoco-health-v0.60.5) run in a sandbox whose one check prints run 54's lines
(run-54-as-a-check.sh.txt), with the health.env of each root:

| health.env | Verdict | File |
|---|---|---|
| run 54's root (GAPS empty): the known case | `UNHEALTHY: 10 failing of 42`, the ten run 54 named | replay-as-run-54.txt |
| this declaration | `UNHEALTHY: 1 failing of 42 - kernel/root-has-room (/ is % full)` | replay-with-the-gaps.txt |
| this declaration, root-has-room said as not measured (what a fixed check would say; not what a phone said) | `healthy: 21 pass, 9 in known gaps, 12 not measured, 0 fail` | replay-with-the-gaps-and-room-not-measured.txt |

## root-has-room: why the number is empty

The check is lab-tools' (health/suite/checks/base/10-storage.sh): `df --output=pcent /`, and for the partition `findmnt` and `df -B1 --output=size`.
Walleye's root has busybox only (no coreutils, no util-linux): busybox df refuses `--output` and has no findmnt applet (busybox-df.txt), so the number is
empty and `${use:-100}` turns the unread number into a fail. surya's root has the GNU tools and reads 27 %. Not walleye's to change: the fix is asked of
lab-tools' owner through the walleye coordinator - read the number in a way both df answer (`df -P`), and say skip when it is not read.

## Not known yet

That the phone says the same: one keeper run from RAM of pack-gaps-kept/install.toml. Until lab-tools' check is fixed and its release is in the root, the
root says `UNHEALTHY: 1 failing` - the item's "0 fail" waits on that.
