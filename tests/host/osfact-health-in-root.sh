#!/bin/sh
# walleye-composed-base-health-in-root, run on the lab host: does walleye's Alpine root carry the health suite and run it after every boot?
# Passes only when `osfact pack now` (with the commons part health/suite) built the root twice equal (its own line "built twice: equal"; rootfs.img, boot.img
# and root.tar.gz of two packs agree on every sha256) and root.tar.gz holds
#  (1) the runner /usr/bin/lpoco-health and its library /usr/lib/lpoco-health/lib.sh (the package lpoco-health of our signed repository),
#  (2) the after-boot service: /etc/init.d/lpoco-health (the lpoco-health-openrc subpackage) linked into the default runlevel,
#  (3) walleye's own checks, tests/health/base/kernel-from-proven-list.sh, touch-axes.sh and charger-online.sh (composed-base is the suite's own 96-composed-base.sh, which reads COMPOSED_KERNEL_MARK), under /usr/lib/lpoco-health/device/base/, each byte for byte
#      the file of this lab (the part carries a copy: osfact has no way yet to take a lab's check folder),
#  (4) /etc/lpoco-health/health.env with the lines the manifest's [health] declares (DEVICE, ABSENT, GAPS, SOUND_CARDS), and
#  (5) /usr/share/osfact/composition, the file 96-composed-base.sh reads (osfact writes it).
# What it does not say: that the suite runs on the phone and what it finds (the keeper's run reads rc-status and /var/lib/lpoco-health: NOT KNOWN YET until it is kept).
# Read-only on the lab; writes only under OUT. Prints `pass|fail|skip walleye-composed-base-health-in-root root DETAIL`; exit 0 only on pass.
# Sources of what is expected: the item's proof (data/backlog.json walleye-composed-base-health-in-root); the package's files from lab-tools packaging/alpine/APKBUILD
# (usr/bin/lpoco-health, usr/lib/lpoco-health/lib.sh, etc/init.d/lpoco-health in the -openrc subpackage); the device checks' folder from lab-tools devlab/src/suite.rs
# device_checks (usr/lib/lpoco-health/device/LAYER/NAME.sh); the health.env lines from lab-tools manifest/src/lib.rs Health::env (single-quoted words: DEVICE from
# [device] codename, ABSENT, GAPS joined by a space, SOUND_CARDS by a semicolon); the composition path from osfact/src/pack.rs COMPOSITION_PATH.
# Environment: OSFACT (an osfact binary; first run with the release research version-words-moved names), LAB_TOOLS (a lab-tools checkout at the tag bin/install-osfact.sh pins: osfact-vVERSION), BUILT (kernel, ramdisk, qcom/msm8998-google-walleye.dtb), OUT (a new or empty folder); no defaults.
# IMAGE: the [images.NAME] whose built files BUILT holds (the pinned osfact refuses a pack that names none while device.toml declares a lease: `--image NAME`; research charger-online-root); no default.
HERE=$(cd "$(dirname "$0")/../.." && pwd)
say() { echo "$1 walleye-composed-base-health-in-root root $2"; [ "$1" = pass ]; exit $?; }
[ -x "${OSFACT:-}" ] && [ -d "${BUILT:-}" ] && [ -d "${LAB_TOOLS:-}" ] && [ -n "${OUT:-}" ] && [ -n "${IMAGE:-}" ] || say skip "need OSFACT=binary, LAB_TOOLS=folder, BUILT=folder, OUT=folder and IMAGE=name: not known yet"
. "$HERE/tests/host/osfact-pack-env.sh"
mkdir -p "$OUT" && [ -z "$(ls -A "$OUT")" ] || say fail "OUT must be empty or new"
osfact_pack_env "$OUT" || say fail "LAB_TOOLS has no osfact/distributions/alpine/distribution.toml and parts/"
[ -f "$LAB_TOOLS/parts/health/suite.toml" ] || say fail "LAB_TOOLS has no parts/health/suite.toml: a checkout older than the tag bin/install-osfact.sh pins"
[ -f "$HERE/parts/lab/health.toml" ] || say fail "the lab has no parts/lab/health.toml (walleye's checks and health.env)"
for n in 1 2; do
  "$OSFACT" pack now --device "$HERE/device.toml" --distro "$DISTRO" --commons "$COMMONS" --with "$WITH" --built "$BUILT" --image "$IMAGE" --out "$OUT/pack$n" > "$OUT/pack$n.log" 2>&1 || say fail "pack $n stopped: see $OUT/pack$n.log"
  grep -q '^built twice: equal$' "$OUT/pack$n.log" || say fail "pack $n did not build its root twice equal"
done
P1=$(osfact_pack_folder "$OUT/pack1.log") && P2=$(osfact_pack_folder "$OUT/pack2.log") || say fail "a pack named no folder: see $OUT/pack1.log and $OUT/pack2.log"
for f in rootfs.img boot.img root.tar.gz; do
  [ "$(sha256sum < "$P1/$f")" = "$(sha256sum < "$P2/$f")" ] || say fail "$f differs between the two packs"
done
mkdir "$OUT/x" && tar -xzf "$P1/root.tar.gz" -C "$OUT/x" || say fail "root.tar.gz not extractable"
for f in usr/bin/lpoco-health usr/lib/lpoco-health/lib.sh etc/init.d/lpoco-health usr/share/osfact/composition etc/lpoco-health/health.env; do
  [ -e "$OUT/x/$f" ] || say fail "the root has no /$f"
done
[ -L "$OUT/x/etc/runlevels/default/lpoco-health" ] && [ "$(readlink "$OUT/x/etc/runlevels/default/lpoco-health")" = /etc/init.d/lpoco-health ] || say fail "lpoco-health is not linked into the default runlevel"
[ -e "$OUT/x/etc/init.d/lpoco-awake" ] || say fail "the root has no /etc/init.d/lpoco-awake (commons part health/awake: the keep-awake service of lpoco-health-openrc)"
[ -L "$OUT/x/etc/runlevels/default/lpoco-awake" ] && [ "$(readlink "$OUT/x/etc/runlevels/default/lpoco-awake")" = /etc/init.d/lpoco-awake ] || say fail "lpoco-awake is not linked into the default runlevel"
[ -L "$OUT/x/etc/runlevels/default/lpoco-console-scale" ] && [ "$(readlink "$OUT/x/etc/runlevels/default/lpoco-console-scale")" = /etc/init.d/lpoco-console-scale ] || say fail "lpoco-console-scale is not linked into the default runlevel (commons part console/readable: the font from the panel's own size at boot)"
for c in kernel-from-proven-list touch-axes charger-online; do
  [ -f "$OUT/x/usr/lib/lpoco-health/device/base/$c.sh" ] || say fail "the root has no device check $c.sh under usr/lib/lpoco-health/device/base/"
  cmp -s "$HERE/tests/health/base/$c.sh" "$OUT/x/usr/lib/lpoco-health/device/base/$c.sh" || say fail "the root's $c.sh is not tests/health/base/$c.sh byte for byte"
done
# the [health] values of the manifest, as Health::env words them
words() { awk -v key="$1" '/^\[/{h=($0=="[health]")} h&&$1==key&&$2=="="{s=$0;sub(/^[^[]*\[/,"",s);sub(/\].*$/,"",s);gsub(/[",]/,"",s);gsub(/^ +| +$/,"",s);print s}' "$HERE/device.toml"; }
codename=$(awk '/^\[/{d=($0=="[device]")} d&&$1=="codename"{gsub(/"/,"",$3);print $3}' "$HERE/device.toml")
absent=$(words absent)
gaps=$(words gaps)
cards=$(words sound_cards | tr ' ' ';')
mark=$(awk '/^\[/{h=($0=="[health]")} h&&$1=="composed_kernel_mark"{gsub(/"/,"",$3);print $3}' "$HERE/device.toml")
[ -n "$mark" ] || say fail "device.toml's [health] has no composed_kernel_mark"
[ -n "$codename" ] && [ -n "$absent" ] || say fail "device.toml gives no codename or no [health] absent to expect"
for want in "DEVICE='$codename'" "ABSENT='$absent'" "GAPS='$gaps'" "SOUND_CARDS='$cards'" "COMPOSED_KERNEL_MARK='$mark'"; do
  grep -qxF "$want" "$OUT/x/etc/lpoco-health/health.env" || say fail "health.env lacks the line $want (from device.toml)"
done
say pass "lpoco-health, its lib, the after-boot service in default, 3 device checks equal to tests/health/base, health.env (DEVICE $codename, ABSENT $absent), composition present; two packs equal (root.tar.gz $(sha256sum < "$P1/root.tar.gz" | cut -c1-8))"
