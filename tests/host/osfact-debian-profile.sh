#!/bin/sh
# walleye-debian-root-deb-parts, run on the lab host: the Debian twin of osfact-alpine-profile.sh (decision 2026-12-02-walleye-debian-beside-alpine-first-on-a-measure, docs).
# Does walleye's root pack, from lab-tools' ONE Debian distribution file (osfact/distributions/debian/distribution.toml) plus the same parts the Alpine root
# is packed from (core, modem, nfc, lab/usb-access, console/readable, lab/health, and the commons' qcom/modem-userland and health/suite), with walleye's
# kernel, device layer and our own packages (lpoco-health, lpoco-console-scale, neard: none is in Debian trixie) given as .deb parts in BUILT?
# Passes only when (1) no part composed here writes a file only OpenRC reads (etc/conf.d/, etc/init.d/, etc/runlevels/): a part is base-neutral,
# (2) `osfact pack now` built its root twice equal (its line "built twice: equal") and two packs agree on rootfs.img, boot.img and root.tar.gz,
# (3) root.tar.gz says ID=debian, its dpkg status lists lpoco-health, neard and linux-google-walleye (from their .deb parts, not copied files),
# (4) each service the parts name is a unit of the root (ModemManager, rmtfs, tqftpserv, neard, dnsmasq, lpoco-health) switched on by osfact's
# preset file, and sshd-keygen.service is there to make the host keys osfact removed (made_at_first_boot),
# (5) usb0 is brought up by what the root carries: ifupdown's ifup when a part writes etc/network/interfaces, and (6) each other [[file]] of the lab's parts is in the root.
# What it does not say: that the root boots on the phone, its services start, or its health suite reports no worse than the Alpine root's
# (item walleye-debian-root-boots-and-reports, the keeper's run: NOT KNOWN YET).
# Step (1) passes since item walleye-usb-access-drops-dnsmasq-user-root (the part no longer writes etc/conf.d/dnsmasq). Past it: NOT KNOWN YET on the lab host, which has no mmdebstrap
# (the pack stops at "mmdebstrap: No such file or directory", read 2026-12-03); usb0 on a Debian root is item walleye-usb-access-base-neutral.
# Read-only on the lab; writes only under OUT. Prints `pass|fail|skip walleye-debian-root-deb-parts root DETAIL`; exit 0 only on pass.
# Environment: OSFACT (an osfact binary), LAB_TOOLS (a lab-tools checkout), BUILT (kernel, ramdisk, qcom/msm8998-google-walleye.dtb and the .deb parts), OUT (a new or empty folder).
HERE=$(cd "$(dirname "$0")/../.." && pwd)
say() { echo "$1 walleye-debian-root-deb-parts root $2"; [ "$1" = pass ]; exit $?; }
set -- "$HERE"/parts/core.toml "$HERE"/parts/modem.toml "$HERE"/parts/nfc.toml "$HERE"/parts/lab/usb-access.toml "$HERE"/parts/lab/health.toml
# (1) needs only this lab's parts: it is decided before any build
OPENRC_ONLY=$(grep -HE '^path *= *"etc/(conf\.d|init\.d|runlevels)/' "$@")
[ -z "$OPENRC_ONLY" ] || say fail "a part writes a file only OpenRC reads: $OPENRC_ONLY"
[ -x "${OSFACT:-}" ] && [ -d "${BUILT:-}" ] && [ -d "${LAB_TOOLS:-}" ] && [ -n "${OUT:-}" ] || say skip "the parts are base-neutral; the pack needs OSFACT=binary, LAB_TOOLS=folder, BUILT=folder and OUT=folder: not known yet"
DISTRO="$LAB_TOOLS/osfact/distributions/debian/distribution.toml"
[ -f "$DISTRO" ] && [ -d "$LAB_TOOLS/parts" ] || say fail "LAB_TOOLS has no osfact/distributions/debian/distribution.toml and parts/"
mkdir -p "$OUT" && [ -z "$(ls -A "$OUT")" ] || say fail "OUT must be empty or new"
for n in 1 2; do
  "$OSFACT" pack now --device "$HERE/device.toml" --distro "$DISTRO" --commons "$LAB_TOOLS" --with core,modem,nfc,lab/usb-access,console/readable,lab/health --built "$BUILT" --out "$OUT/pack$n" > "$OUT/pack$n.log" 2>&1 || say fail "pack $n stopped: see $OUT/pack$n.log"
  grep -q '^built twice: equal$' "$OUT/pack$n.log" || say fail "pack $n did not build its root twice equal"
done
for f in rootfs.img boot.img root.tar.gz; do
  [ "$(sha256sum < "$OUT/pack1/$f")" = "$(sha256sum < "$OUT/pack2/$f")" ] || say fail "$f differs between the two packs"
done
mkdir "$OUT/x" || say fail "OUT/x not made"
tar -xzf "$OUT/pack1/root.tar.gz" -C "$OUT/x" || say fail "root.tar.gz not extractable"
R="$OUT/x"
grep -qx 'ID=debian' "$R/usr/lib/os-release" || say fail "the root's os-release does not say ID=debian"
for p in lpoco-health neard linux-google-walleye; do
  grep -qx "Package: $p" "$R/var/lib/dpkg/status" || say fail "dpkg status does not list $p: its .deb part was not installed"
done
for u in ModemManager rmtfs tqftpserv neard dnsmasq lpoco-health sshd-keygen; do
  [ -f "$R/usr/lib/systemd/system/$u.service" ] || [ -f "$R/lib/systemd/system/$u.service" ] || say fail "the root has no unit $u.service"
done
for u in ModemManager rmtfs tqftpserv neard dnsmasq lpoco-health; do
  grep -qE "^enable $u\.(service|timer)\$" "$R/etc/systemd/system-preset/50-osfact.preset" || say fail "osfact's preset does not switch $u on"
done
! grep -q '^path *= *"etc/network/interfaces"' "$@" || [ -x "$R/usr/sbin/ifup" ] || [ -x "$R/sbin/ifup" ] || say fail "a part writes etc/network/interfaces but the root has no ifup to read it: usb0 stays down"
grep -h '^path *= *"' "$@" | sed 's/^path *= *"\([^"]*\)".*/\1/' > "$OUT/files"
[ -s "$OUT/files" ] || say fail "no [[file]] read from the lab's parts"
while read -r path; do
  [ -e "$R/$path" ] || say fail "file $path is not in root.tar.gz"
done < "$OUT/files"
say pass "ID=debian, lpoco-health, neard and walleye's kernel from .deb parts, 6 services preset with their units, sshd-keygen, $(wc -l < "$OUT/files") part files, two packs equal (root.tar.gz $(sha256sum < "$OUT/pack1/root.tar.gz" | cut -c1-8))"
