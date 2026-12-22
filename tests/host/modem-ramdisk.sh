#!/bin/sh
# walleye-modem-ramdisk, run on the lab host: is the modem image's ramdisk what the item says (item walleye-modem-mss-image)?
# Passes only when the ramdisk (an xz cpio) holds: the six static tools (rmtfs, qrtr-ns, qrtr-lookup, tqftpserv, qmicli: item walleye-modem-qmicli-in-image; diag-router: item walleye-modem-diag-router-in-image) and busybox with the sha256 of build/initramfs-modem/tools.sha256 (each from its own record: the nix build's research walleye-rmtfs-static-nix-ok);
# the four scripts modem-up, firmware-recv, rootfs-recv and mm-up and modem-up's log-timed.awk equal to the files of build/initramfs-modem; /init the slpi ramdisk's init with its window end replaced (build/modem-init.sh); the four storage copies /rmtfs/modem_fs1, modem_fs2, modem_fsg and modem_fsc
# byte for byte the phone's reads modemst1, modemst2, fsg, fsc (the sha256sums beside them), read-only (mode 444); and NO firmware file and no partition image of any other name (the firmware goes by firmware-recv; the
# 32 MiB image has no room for it). Read-only; extracts to a temp folder (mode 700) that it removes. Prints `pass|fail|skip walleye-modem-ramdisk modem DETAIL`; exit 0 only on pass.
# Environment: RAMDISK (the file, no default), MATERIAL (default ~/lab-material/walleye/modem-2026-11-19), MODULES=1 (the ramdisk must be the modules image of item walleye-modem-image: it fails when the ramdisk has no /modules.list).
# A ramdisk with /modules.list is judged as the modules image: /init the derivation WITH build/initramfs-modem/modules-load; every listed path a file of the ramdisk; the list holds the three drivers of the modem part (qcom_q6v5_mss, ipa, rmtfs_mem: the module names are the built tree's file names, research walleye-modem-image-built) and no module before the modules it needs (the ramdisk's own modules.dep); the files are the old ones plus the list, the depmod files and the listed modules.
HERE=$(cd "$(dirname "$0")/../.." && pwd)
MATERIAL=${MATERIAL:-$HOME/lab-material/walleye/modem-2026-11-19}
say() { echo "$1 walleye-modem-ramdisk modem $2"; [ "$1" = pass ]; exit $?; }
[ -r "${RAMDISK:-}" ] || say skip "need RAMDISK=file: not known yet"
RAMDISK=$(realpath "$RAMDISK")
[ -r "$MATERIAL/sha256sums" ] || say skip "no $MATERIAL/sha256sums (the phone's reads): not known yet"
for c in xz cpio sha256sum; do command -v $c >/dev/null || say skip "$c not installed: not known yet"; done
umask 077; T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
# cpio cannot make the device nodes as a user and says so: judged by what came out, not by its exit
(cd "$T" && xz -dc "$RAMDISK" | cpio -id --quiet 2>/dev/null)
[ -f "$T/init" ] || say fail "$RAMDISK is not an xz cpio with an /init"
sum() { [ -f "$1" ] && sha256sum "$1" | cut -d' ' -f1; }
tool() { sed -n "s/^\([0-9a-f]\{64\}\)  $1\$/\1/p" "$HERE/build/initramfs-modem/tools.sha256"; }
for t in rmtfs qrtr-ns qrtr-lookup tqftpserv qmicli diag-router; do [ -n "$(tool $t)" ] && [ "$(sum "$T/bin/$t")" = "$(tool $t)" ] || say fail "/bin/$t is not the recorded static build"; done
[ -n "$(tool busybox-arm64)" ] && [ "$(sum "$T/bin/busybox")" = "$(tool busybox-arm64)" ] || say fail "/bin/busybox is not the recorded arm64 build"
for s in modem-up firmware-recv rootfs-recv mm-up log-timed.awk; do cmp -s "$T/bin/$s" "$HERE/build/initramfs-modem/$s" || say fail "/bin/$s differs from build/initramfs-modem/$s"; done
# /init is the derivation of slpi's init and build/initramfs-modem/window-end (build/modem-init.sh), byte for byte: the window end stays where slpi's is (decision 2026-11-27-walleye-modem-image-ends-by-sysrq-b-with-ipa)
LOADARG=; [ ! -f "$T/modules.list" ] || LOADARG="$HERE/build/initramfs-modem/modules-load"
[ -f "$T/modules.list" ] || [ "${MODULES:-}" != 1 ] || say fail "MODULES=1: the ramdisk has no /modules.list (it is not the modules image)"
sh "$HERE/build/modem-init.sh" "$HERE/build/initramfs-slpi/init" "$HERE/build/initramfs-modem/window-end" ${LOADARG:+"$LOADARG"} > "$T/init.want" 2>/dev/null && cmp -s "$T/init" "$T/init.want" || say fail "/init differs from the derivation of build/initramfs-slpi/init and window-end (the window end is not the modem one, or moved)"
rm -f "$T/init.want"
for pr in modem_fs1:modemst1 modem_fs2:modemst2 modem_fsg:fsg modem_fsc:fsc; do
  f=${pr%%:*}; p=${pr#*:}
  want=$(sed -n "s/^\([0-9a-f]\{64\}\)  $p.img\$/\1/p" "$MATERIAL/sha256sums")
  [ -n "$want" ] && [ "$(sum "$T/rmtfs/$f")" = "$want" ] || say fail "/rmtfs/$f is not the phone's $p read"
  [ "$(stat -c %a "$T/rmtfs/$f")" = 444 ] || say fail "/rmtfs/$f is not read-only (mode $(stat -c %a "$T/rmtfs/$f"))"
done
[ "$(ls "$T/rmtfs" | wc -l)" = 4 ] || say fail "/rmtfs holds more than the four storage copies"
fw=$(find "$T/lib/firmware" -type f | wc -l)
[ "$fw" = 0 ] || say fail "$fw firmware files are in the ramdisk (they go by firmware-recv)"
# nothing else: the files of the ramdisk are exactly these (no other partition image, no firmware, anywhere)
want="bin/busybox bin/diag-router bin/firmware-recv bin/log-timed.awk bin/mm-up bin/modem-up bin/qmicli bin/qrtr-lookup bin/qrtr-ns bin/rmtfs bin/rootfs-recv bin/tqftpserv etc/udhcpd.conf init rmtfs/modem_fs1 rmtfs/modem_fs2 rmtfs/modem_fsc rmtfs/modem_fsg"
got=$(cd "$T" && find . -type f | sed 's|^./||' | sort | tr '\n' ' ' | sed 's/ $//')
if [ -f "$T/modules.list" ]; then
  # the modules image: the listed files are there, are modules, the three drivers of the modem part are listed, and each module comes after every module its modules.dep line names
  VER=$(ls "$T/lib/modules" 2>/dev/null); [ "$(printf '%s\n' "$VER" | wc -l)" = 1 ] && [ -n "$VER" ] || say fail "/lib/modules does not hold exactly one kernel version: $VER"
  [ -z "$(tail -c1 "$T/modules.list")" ] || say fail "modules.list has no final newline: its last line would never be loaded"
  while read -r m; do
    case $m in /lib/modules/"$VER"/*.ko) ;; *) say fail "modules.list names $m: not a .ko under /lib/modules/$VER";; esac
    [ -f "$T$m" ] || say fail "modules.list names $m, which the ramdisk does not hold"
  done < "$T/modules.list"
  for n in qcom_q6v5_mss ipa rmtfs_mem; do grep -q "/$n\.ko\$" "$T/modules.list" || say fail "modules.list has no $n.ko: the modem part's driver is not in the image"; done
  [ -s "$T/lib/modules/$VER/modules.dep" ] || say fail "no modules.dep: modprobe and the order cannot be judged"
  late=$(awk -v V="/lib/modules/$VER/" 'NR==FNR { n=index($0,":"); dep[substr($0,1,n-1)]=substr($0,n+1); next } { rel=$0; sub("^" V, "", rel); if (!(rel in dep)) bad=bad " " rel "-not-in-modules.dep"; nd=split(dep[rel], a, " "); for (i=1;i<=nd;i++) if (!((V a[i]) in seen)) bad=bad " " rel "-needs-" a[i]; seen[$0]=1 } END { print bad }' "$T/lib/modules/$VER/modules.dep" "$T/modules.list") || say fail "the order check could not run"
  [ -z "$late" ] || say fail "modules.list is not in dependency order (a module before one it needs):$late"
  got=$(cd "$T" && find . -type f | sed 's|^./||' | awk -v V="lib/modules/$VER/" 'NR==FNR { l=$0; sub("^/", "", l); mod[l]=1; next } ($0 in mod) || $0 == "modules.list" || ($0 ~ "^" V "modules\\.(dep|alias|symbols|builtin|builtin\\.alias|builtin\\.modinfo|order|softdep|devname|weakdep)(\\.bin)?$") { next } { print }' "$T/modules.list" - | sort | tr '\n' ' ' | sed 's/ $//')
fi
[ "$got" = "$want" ] || say fail "the ramdisk's files are not exactly the expected ones: $got"
say pass "the six static tools (qmicli and diag-router among them), busybox, modem-up, its log-timed.awk, firmware-recv, rootfs-recv, mm-up and the derived init are the recorded ones; /rmtfs holds the phone's modemst1, modemst2, fsg and fsc, read-only; no firmware inside"
