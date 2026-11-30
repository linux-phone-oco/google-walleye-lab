#!/bin/sh
# walleye-alpine-profile-enables-services, run on the lab host: does walleye's own profile (rootfs/osfact-alpine.toml) pack, twice equal, a root that
# enables each service it declares? Passes only when `osfact pack now` built twice equal (its own line "built twice: equal"), two packs agree on every
# sha256 (rootfs.img, boot.img, root.tar.gz), and root.tar.gz holds, for EACH [[enable]] of the profile, the link `path -> target` and the init script
# the target names, plus each [[file]] path. The expected links are read from the profile's tables, not retyped. Read-only on the lab; writes only under OUT.
# What it does not say: that the services start on the phone (that is rc-status.txt from the keeper's run: NOT KNOWN YET until it is kept).
# Prints `pass|fail|skip walleye-alpine-profile-enables-services root DETAIL`; exit 0 only on pass.
# Environment: OSFACT (osfact 0.7.2 or later), PARTS (kernel, ramdisk, qcom/msm8998-google-walleye.dtb), OUT (a new or empty folder); no defaults. File contents are not compared: NOT KNOWN YET.
HERE=$(cd "$(dirname "$0")/../.." && pwd)
say() { echo "$1 walleye-alpine-profile-enables-services root $2"; [ "$1" = pass ]; exit $?; }
[ -x "${OSFACT:-}" ] && [ -d "${PARTS:-}" ] && [ -n "${OUT:-}" ] || say skip "need OSFACT=binary, PARTS=folder and OUT=folder: not known yet"
PROFILE="$HERE/rootfs/osfact-alpine.toml"
mkdir -p "$OUT" && [ -z "$(ls -A "$OUT")" ] || say fail "OUT must be empty or new"
for n in 1 2; do
  "$OSFACT" pack now --device "$HERE/device.toml" --distro "$PROFILE" --parts "$PARTS" --out "$OUT/pack$n" > "$OUT/pack$n.log" 2>&1 || say fail "pack $n stopped: see $OUT/pack$n.log"
  grep -q '^built twice: equal$' "$OUT/pack$n.log" || say fail "pack $n did not build its root twice equal"
done
for f in rootfs.img boot.img root.tar.gz; do
  [ "$(sha256sum < "$OUT/pack1/$f")" = "$(sha256sum < "$OUT/pack2/$f")" ] || say fail "$f differs between the two packs"
done
tar -tvzf "$OUT/pack1/root.tar.gz" | sed 's/^[^ ]* [^ ]* *[0-9]* [0-9-]* [0-9:]* //' > "$OUT/root.list"
# each [[enable]]: its link, and the init script the link points at
awk '/^\[\[enable\]\]/{e=1;next} /^\[/{e=0} e&&$1=="path"{gsub(/"/,"",$3);p=$3} e&&$1=="target"{gsub(/"/,"",$3);print p, $3}' "$PROFILE" > "$OUT/enables"
n=$(wc -l < "$OUT/enables")
[ "$n" -gt 0 ] || say fail "no [[enable]] read from the profile"
# the services the item names (its note: udev, dbus, sshd, modemmanager, rmtfs, tqftpserv, and usb0's networking, dnsmasq): each must be enabled, whatever else the profile says
for s in udev dbus sshd modemmanager rmtfs tqftpserv networking dnsmasq; do
  grep -q " /etc/init.d/$s\$" "$OUT/enables" || say fail "service $s is not enabled by the profile"
done
while read -r path target; do
  grep -qxF "./$path -> $target" "$OUT/root.list" || say fail "link $path -> $target is not in root.tar.gz"
  grep -qxF ".$target" "$OUT/root.list" || say fail "$target (the target of $path) is not in root.tar.gz"
done < "$OUT/enables"
awk '/^\[\[file\]\]/{e=1;next} /^\[/{e=0} e&&$1=="path"{gsub(/"/,"",$3);print $3}' "$PROFILE" > "$OUT/files"
while read -r path; do
  grep -qxF "./$path" "$OUT/root.list" || say fail "file $path is not in root.tar.gz"
done < "$OUT/files"
say pass "$n enabled services linked with their init scripts, $(wc -l < "$OUT/files") files, two packs equal (root.tar.gz $(sha256sum < "$OUT/pack1/root.tar.gz" | cut -c1-8))"
