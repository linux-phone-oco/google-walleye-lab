#!/bin/sh
# walleye-profile-drops-script-glue, run on the lab host: does walleye's Alpine root pack from the ONE Alpine distribution file of lab-tools plus
# this lab's parts (the proven ones from device.toml's [[composition]], nfc and modem from tests/host/osfact-pack-env.sh) and the commons' qcom/modem-userland, with no hand script glue (no profile of its own, no [[file]] of a distribution, no
# [[link_list]], no user entry, no user typed over dnsmasq's own)? Passes only when (1) rootfs/osfact-alpine.toml is gone and no file of rootfs/ is a distro profile, (2) `osfact pack now` built its root twice equal
# (its own line "built twice: equal") and two packs agree on every sha256 (rootfs.img, boot.img, root.tar.gz), (3) root.tar.gz holds /sbin/init, no /etc/machine-id (absent for OpenRC since lab-tools #617), the messagebus user in
# etc/passwd (made by dbus's own install script under the emulator, never typed), and - for each service a part names (modemmanager, rmtfs, tqftpserv, neard, dnsmasq) and each base
# service of the distribution (udev, udev-trigger, udev-settle, udev-postmount, dbus, sshd, networking) - its runlevel link into /etc/init.d/NAME and that init script,
# and (4) each [[file]] of the lab's parts is in the root. The expected services are read from the distribution file's [services] and the parts' `services`, not retyped.
# What it does not say: that the services start on the phone (rc-status.txt from the keeper's run: NOT KNOWN YET until it is kept). Read-only on the lab; writes only under OUT.
# Prints `pass|fail|skip walleye-profile-drops-script-glue root DETAIL`; exit 0 only on pass.
# Sources of what is expected: the item's proof (data/backlog.json walleye-profile-drops-script-glue), lab-tools osfact/docs/design.md section 4 (walleye's parts) and the
# fixtures tests/fixtures/apk/init-scripts of osfact (each service's -openrc package ships /etc/init.d/NAME).
# Environment: OSFACT (an osfact binary; first run with the release research version-words-moved names), LAB_TOOLS (a lab-tools checkout at that release's tag), BUILT (kernel, ramdisk, qcom/msm8998-google-walleye.dtb), OUT (a new or empty folder); no defaults.
# IMAGE: the [images.NAME] whose built files BUILT holds (the pinned osfact refuses a pack that names none while device.toml declares a lease: `--image NAME`; research charger-online-root); no default.
HERE=$(cd "$(dirname "$0")/../.." && pwd)
say() { echo "$1 walleye-profile-drops-script-glue root $2"; [ "$1" = pass ]; exit $?; }
[ -x "${OSFACT:-}" ] && [ -d "${BUILT:-}" ] && [ -d "${LAB_TOOLS:-}" ] && [ -n "${OUT:-}" ] && [ -n "${IMAGE:-}" ] || say skip "need OSFACT=binary, LAB_TOOLS=folder, BUILT=folder, OUT=folder and IMAGE=name: not known yet"
. "$HERE/tests/host/osfact-pack-env.sh"
mkdir -p "$OUT" && [ -z "$(ls -A "$OUT")" ] || say fail "OUT must be empty or new"
osfact_pack_env "$OUT" || say fail "LAB_TOOLS has no osfact/distributions/alpine/distribution.toml and parts/"
[ ! -e "$HERE/rootfs/osfact-alpine.toml" ] && ! grep -rlE "^\[(\[enable\]|\[link_list\]|distro)\]" "$HERE/rootfs" --include=*.toml >/dev/null 2>&1 || say fail "a distro profile of this lab's own is in rootfs/"
for n in 1 2; do
  "$OSFACT" pack now --device "$HERE/device.toml" --distro "$DISTRO" --commons "$COMMONS" --with "$WITH" --built "$BUILT" --image "$IMAGE" --out "$OUT/pack$n" > "$OUT/pack$n.log" 2>&1 || say fail "pack $n stopped: see $OUT/pack$n.log"
  grep -q '^built twice: equal$' "$OUT/pack$n.log" || say fail "pack $n did not build its root twice equal"
done
P1=$(osfact_pack_folder "$OUT/pack1.log") && P2=$(osfact_pack_folder "$OUT/pack2.log") || say fail "a pack named no folder: see $OUT/pack1.log and $OUT/pack2.log"
for f in rootfs.img boot.img root.tar.gz; do
  [ "$(sha256sum < "$P1/$f")" = "$(sha256sum < "$P2/$f")" ] || say fail "$f differs between the two packs"
done
tar -tvzf "$P1/root.tar.gz" | sed 's/^[^ ]* [^ ]* *[0-9]* [0-9-]* [0-9:]* //' > "$OUT/root.list"
grep -qxF "./sbin/init -> /bin/busybox" "$OUT/root.list" || grep -qxF "./sbin/init" "$OUT/root.list" || say fail "the root has no /sbin/init"
mkdir "$OUT/x" && tar -xzf "$P1/root.tar.gz" -C "$OUT/x" ./etc/passwd || say fail "etc/passwd not extractable"
grep -q '^messagebus:' "$OUT/x/etc/passwd" || say fail "the root has no messagebus user (dbus's install script did not run)"
mkdir "$OUT/g" && tar -xzf "$P1/root.tar.gz" -C "$OUT/g" ./etc/group || say fail "etc/group not extractable"
grep -q "^messagebus:" "$OUT/g/etc/group" || say fail "the root has no messagebus group"
# dnsmasq runs as the user its own package script made (item walleye-usb-access-drops-dnsmasq-user-root): no part types root over it. Sources: Alpine's dnsmasq
# is built with the default user "dnsmasq" (strings of usr/sbin/dnsmasq in proven/2's root a5b24525: "dnsmasq", no "nobody") and its /etc/init.d/dnsmasq gives the
# lease file to ${user:=dnsmasq}:${group:=dnsmasq}, read from etc/conf.d/dnsmasq (the same root). Read: etc/dnsmasq.conf, etc/dnsmasq.d/ and etc/conf.d/dnsmasq of the packed root.
# The [[link_list]] the header names: osfact's part schema has none (schema --kind part), so osfact refuses one itself; nothing is checked for it here.
grep -q '^dnsmasq:' "$OUT/x/etc/passwd" || say fail "the root has no dnsmasq user (dnsmasq's install script did not run)"
grep -q '^dnsmasq:' "$OUT/g/etc/group" || say fail "the root has no dnsmasq group"
tar -xzf "$P1/root.tar.gz" -C "$OUT/x" ./etc/dnsmasq.conf || say fail "etc/dnsmasq.conf not extractable"
grep -qxF 'dhcp-range=172.16.43.2,172.16.43.2,255.255.255.0,12h' "$OUT/x/etc/dnsmasq.conf" || say fail "the packed etc/dnsmasq.conf is not the lab/usb-access part's (no usb0 lease range)"
mkdir -p "$OUT/x/etc/dnsmasq.d" "$OUT/x/etc/conf.d" && tar -xzf "$P1/root.tar.gz" -C "$OUT/x" --wildcards './etc/dnsmasq.d/*' './etc/conf.d/dnsmasq' 2>/dev/null
TYPED=$(grep -rHE '^[[:space:]]*(user|group)=' "$OUT/x/etc/dnsmasq.conf" "$OUT/x/etc/dnsmasq.d" "$OUT/x/etc/conf.d" | tr '\n' ' ')
[ -z "$TYPED" ] || say fail "the packed root names a user or group for dnsmasq: $TYPED"
! grep -qxF "./etc/machine-id" "$OUT/root.list" || say fail "the root has /etc/machine-id: osfact leaves it absent for OpenRC (lab-tools #617)"
# the services: the distribution's [services] lists and every part's `services`
{ awk '/^\[services\]/{e=1;next} /^\[/{e=0} e' "$DISTRO" | grep -o '"[^"]*"' | tr -d '"'
  for p in core modem nfc lab/usb-access; do grep -h '^services' "$HERE/parts/$p.toml" | grep -o '"[^"]*"' | tr -d '"'; done
  grep -h '^services' "$COMMONS/parts/qcom/modem-userland.toml" | grep -o '"[^"]*"' | tr -d '"'; } | sort -u > "$OUT/services"
for s in udev udev-trigger udev-settle udev-postmount dbus sshd networking modemmanager rmtfs tqftpserv neard dnsmasq; do grep -qxF "$s" "$OUT/services" || say fail "service $s is not read from the distribution or the parts"; done
while read -r s; do
  grep -qE "^\./etc/runlevels/(sysinit|boot|default)/$s -> /etc/init.d/$s\$" "$OUT/root.list" || say fail "service $s has no runlevel link into /etc/init.d/$s"
  grep -qxF "./etc/init.d/$s" "$OUT/root.list" || say fail "the init script /etc/init.d/$s is not in root.tar.gz"
done < "$OUT/services"
for p in lab/usb-access; do
  awk '/^\[\[file\]\]/{e=1;next} /^\[/{e=0} e&&$1=="path"{gsub(/"/,"",$3);print $3}' "$HERE/parts/$p.toml"
done > "$OUT/files"
for b in ./usr/libexec/nfc/neard ./usr/bin/nfctool; do grep -qxF "$b" "$OUT/root.list" || say fail "the nfc part's $b is not in root.tar.gz (neard 0.20 built --enable-tools: lab-tools packaging/neard/APKBUILD)"; done
# the console/readable part: kbd's setfont and Terminus 16x32 (Alpine index of 2026-12-01: kbd holds usr/sbin/setfont, font-terminus holds usr/share/consolefonts/ter-v32n.psf.gz), which the guided touch test sets on tty1
for b in ./usr/sbin/setfont ./usr/share/consolefonts/ter-v32n.psf.gz; do grep -qE "^$b( -> .*)?\$" "$OUT/root.list" || say fail "the console/readable part's $b is not in root.tar.gz (the commons parts/console/readable.toml: kbd, font-terminus)"; done
[ -s "$OUT/files" ] || say fail "no [[file]] read from the lab's parts"
while read -r path; do
  grep -qxF "./$path" "$OUT/root.list" || say fail "file $path is not in root.tar.gz"
done < "$OUT/files"
tar -xzf "$P1/root.tar.gz" -C "$OUT/x" ./etc/network || say fail "etc/network not extractable"
NET=$(osfact_network_files_in_root "$OUT/x" "$DISTRO" "$COMMONS" "$WITH" "$OUT") || say fail "the root does not hold, byte for byte, the file osfact composes for the part's [[network]] (usb0): see $OUT/composition.json"
say pass "$(wc -l < "$OUT/services") services linked with their init scripts, messagebus user and /sbin/init present, $(wc -l < "$OUT/files") part files, usb0's address in $NET as osfact composes it, two packs equal (root.tar.gz $(sha256sum < "$P1/root.tar.gz" | cut -c1-8))"
