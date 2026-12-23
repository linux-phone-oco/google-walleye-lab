#!/bin/sh
# Proves tests/health/base/modem-up.sh on text our phone printed (tests/fixtures/phone-text/modem-read-20261127-104225.cap: the first modem boot's read, research walleye-modem-mss-first-boot), never touching the phone:
# the kept read passes both tests; the same read without the 4080000.remoteproc line fails the remoteproc test; without the qrtr services, or without service 2 or 21, it fails the services test; no read skips.
# The suite's words (lib.sh) are lab-tools' own, read from its origin/main (a missing lib is an error, not a skip).
set -eu
HERE=$(cd "$(dirname "$0")" && pwd)
F="$HERE/../fixtures/phone-text/modem-read-20261127-104225.cap"
CHECK="$HERE/../health/base/modem-up.sh"
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
git -C "${LAB_TOOLS:-$HOME/Projects/linux-phone-oco/lab-tools}" show origin/main:health/suite/lib.sh > "$T/lib.sh"
total=0
want() { # NAME TEST EXPECTED_WORD READ_FILE
  got=$(LPOCO_HEALTH_LIB="$T/lib.sh" LPOCO_MODEM_READ="$4" sh "$CHECK" | awk -v t="$2" '$2 == t { print $1 }')
  if [ "$got" = "$3" ]; then echo "ok   $1"; else echo "FAIL $1: got '$got', want $3"; total=$((total+1)); fi
}
grep -v '^#' "$F" > "$T/kept.txt"
grep -v '^4080000.remoteproc ' "$T/kept.txt" > "$T/no-mss.txt"
sed '/^---qrtr$/,/^---end$/{/^---/!d}' "$T/kept.txt" > "$T/no-qrtr.txt"
grep -v " Device Management Service$" "$T/kept.txt" > "$T/no-dms.txt"
grep -v " Modem embedded file system service$" "$T/kept.txt" > "$T/no-efs.txt"
: > "$T/empty.txt"
want "the kept read: remoteproc running"                  modem-remoteproc-running pass "$T/kept.txt"
want "the kept read: the required qrtr services listed"   modem-qrtr-services      pass "$T/kept.txt"
want "a stand-in without the 4080000.remoteproc line"     modem-remoteproc-running fail "$T/no-mss.txt"
want "a read with no qrtr services"                       modem-qrtr-services      fail "$T/no-qrtr.txt"
want "a read without service 2 (device management)"       modem-qrtr-services      fail "$T/no-dms.txt"
want "a read without service 21 (embedded file system)"    modem-qrtr-services      fail "$T/no-efs.txt"
want "an empty read skips remoteproc"                     modem-remoteproc-running skip "$T/empty.txt"
want "an empty read skips services"                       modem-qrtr-services      skip "$T/empty.txt"
detail=$(LPOCO_HEALTH_LIB="$T/lib.sh" LPOCO_MODEM_READ="$T/kept.txt" sh "$CHECK" | grep ' modem-qrtr-services ')
case "$detail" in *"35 services"*"NAS 3 present"*"WDS 1 present"*"voice 9 present"*) echo "ok   the detail counts the 35 node-0 services and prints NAS, WDS, voice" ;; *) echo "FAIL detail: $detail"; total=$((total+1)) ;; esac
# The operating mode (item walleye-modem-mode-reads-built, decision 2026-12-23-walleye-modem-read-mode-and-chosen-radio). Phone text: run 42's Get Operating Mode exchange as ModemManager logged it
# (tests/fixtures/phone-text/modem-operating-mode-20261223-005640.cap: the answer was factory-test). The other modes are that capture with its one word changed to another nick of
# libqmi's QmiDmsOperatingMode (the strings of the image's own qmicli, sha256 acd5b8b5 in build/initramfs-modem/tools.sha256: online, low-power, offline): no phone of ours has printed them yet.
# qmicli's own answer has not been printed by the phone either (the keeper's run of walleye-modem-mode-and-radio-read is its capture): its form here is the format of that qmicli's strings,
# "[%s] Operating mode retrieved:" then "\tMode: '%s'" and "\tHW restricted: '%s'", filled with the captured word; qmicli's error line is the one research walleye-modem-qmicli-qrtr-uri-error kept.
M="$HERE/../fixtures/phone-text/modem-operating-mode-20261223-005640.cap"
grep -v '^#' "$M" > "$T/run42.txt"
for m in online low-power offline; do sed "s/factory-test/$m/" "$T/run42.txt" > "$T/logged-$m.txt"; done
asked() { printf -- "---operating-mode\nat 121.52\n[qrtr://0] Operating mode retrieved:\n\tMode: '%s'\n\tHW restricted: 'no'\n---end\n" "$1"; } # MODE
asked factory-test > "$T/asked-factory-test.txt"
asked online > "$T/asked-online.txt"
{ cat "$T/run42.txt"; asked online; } > "$T/asked-online-after-logged-factory-test.txt"
{ cat "$T/logged-online.txt"; asked factory-test; } > "$T/asked-factory-test-after-logged-online.txt"
printf -- "---operating-mode\nat 121.52\nerror: URI is not a local file path: (NULL)\n---end\n" > "$T/asked-error.txt"
want "run 42's logged answer (factory-test)"                modem-operating-mode fail "$T/run42.txt"
want "the logged answer changed to online"                  modem-operating-mode pass "$T/logged-online.txt"
want "the logged answer changed to low-power"               modem-operating-mode pass "$T/logged-low-power.txt"
want "the logged answer changed to offline"                 modem-operating-mode fail "$T/logged-offline.txt"
want "qmicli's answer factory-test"                         modem-operating-mode fail "$T/asked-factory-test.txt"
want "qmicli's answer online"                               modem-operating-mode pass "$T/asked-online.txt"
want "qmicli's online at the read outweighs the log's older factory-test" modem-operating-mode pass "$T/asked-online-after-logged-factory-test.txt"
want "qmicli's factory-test at the read outweighs the log's older online" modem-operating-mode fail "$T/asked-factory-test-after-logged-online.txt"
want "qmicli's error and no logged answer skips"            modem-operating-mode skip "$T/asked-error.txt"
want "the first boot's read, which never asked, skips"      modem-operating-mode skip "$T/kept.txt"
want "an empty read skips the mode"                         modem-operating-mode skip "$T/empty.txt"
# Only a Get Operating Mode answer counts: the same captured lines once more after run 42's, renamed to the DMS message that also carries a "Mode" (0x01) TLV (libqmi: "Set Operating Mode", 0x002E)
# and saying online, must not outweigh the Get's factory-test. And an ask the phone's timeout cut (the shell's word, as the image's busybox printed it under qemu) falls back to the logged answer.
{ sed '$d' "$T/run42.txt"; sed '1d;$d' "$T/run42.txt" | sed 's/Get Operating Mode/Set Operating Mode/; s/factory-test/online/'; echo "---daemons"; } > "$T/logged-then-a-set-online.txt"
{ cat "$T/run42.txt"; printf -- "---operating-mode\nat 121.52\nTerminated\n---end\n"; } > "$T/asked-cut-after-logged-factory-test.txt"
want "a later Set Operating Mode saying online is not the answer" modem-operating-mode fail "$T/logged-then-a-set-online.txt"
want "a cut ask falls back to the logged factory-test"      modem-operating-mode fail "$T/asked-cut-after-logged-factory-test.txt"
detail=$(LPOCO_HEALTH_LIB="$T/lib.sh" LPOCO_MODEM_READ="$T/run42.txt" sh "$CHECK" | grep ' modem-operating-mode ')
case "$detail" in "fail modem-operating-mode modem-data "*"factory-test"*) echo "ok   run 42's line starts 'fail modem-operating-mode' and names factory-test" ;; *) echo "FAIL detail: $detail"; total=$((total+1)) ;; esac
[ $total -eq 0 ] || { echo "modem-up-selftest: $total failed" >&2; exit 1; }
echo "pass modem-up-selftest"
