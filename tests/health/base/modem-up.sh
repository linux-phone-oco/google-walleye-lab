#!/bin/sh
# the modem is up: remoteproc 4080000.remoteproc (qcom-q6v5-mss) runs and qrtr lists the modem's services.
# Sources: the remoteproc's name is the device's (the board file of topic/walleye-modem, the node at 0x4080000), its state a word of
# /sys/class/remoteproc/*/state (kernel Documentation/ABI/testing/sysfs-class-remoteproc); the service ids are libqmi's QMI_SERVICE_*
# (libqmi-glib/qmi-enums.h: WDS 0x01, DMS 0x02, NAS 0x03, WMS 0x05, VOICE 0x09, UIM 0x0b) and the name qrtr-lookup prints for 21,
# "Modem embedded file system service" (research walleye-modem-mss-first-boot, tests/fixtures/phone-text/modem-read-20261127-104225.cap).
# Only node 0 rows count (the modem's: in the captured read the apps side, node 1, lists 14, 4096 and 64). REQUIRED to be up: 2 (device management) and 21 (the modem's own embedded file system service), both listed on node 0 in that capture.
# NAS, WDS and voice are printed present or absent, never required: a modem without a SIM may still list them, and what it lists is not known until read.
# LPOCO_MODEM_READ=FILE reads a kept telnet read (its ---remoteproc, ---qrtr, ---operating-mode and ---logs sections) instead of the phone: the proof's way.
# shellcheck source=/dev/null
. "${LPOCO_HEALTH_LIB:-/usr/lib/devlab/health/lib.sh}"
MSS=4080000.remoteproc
REQUIRED="2 21"

# section NAME FILE - the lines between ---NAME and the next ---
section() { sed -n "/^---$1\$/,/^---/{/^---/!p}" "$2"; }

remoteprocs() { # NAME STATE per line
	if [ -n "${LPOCO_MODEM_READ:-}" ]; then section remoteproc "$LPOCO_MODEM_READ"; return; fi
	for d in /sys/class/remoteproc/remoteproc*; do
		[ -r "$d/name" ] && echo "$(cat "$d/name") $(cat "$d/state" 2>/dev/null)"
	done
}
qrtr_text() {
	if [ -n "${LPOCO_MODEM_READ:-}" ]; then section qrtr "$LPOCO_MODEM_READ"; else qrtr-lookup 2>/dev/null; fi
}

rp=$(remoteprocs)
if [ -z "$rp" ]; then
	say modem-remoteproc-running modem-data skip "no remoteproc listed: not read"
else
	state=$(printf '%s\n' "$rp" | awk -v n="$MSS" '$1 == n { print $2 }')
	check modem-remoteproc-running modem-data "$([ "$state" = running ] && echo true)" "$MSS: ${state:-not listed} (listed: $(printf '%s' "$rp" | tr '\n' ' '))"
fi

q=$(qrtr_text | awk 'NR > 1 && $1 ~ /^[0-9]+$/ && $4 == 0 { print $1 }' | sort -n -u)
if [ -z "$q" ]; then
	if [ -z "$rp" ]; then say modem-qrtr-services modem-data skip "no qrtr listing: not read"
	else say modem-qrtr-services modem-data fail "qrtr lists no service"; fi
else
	count=$(printf '%s\n' "$q" | wc -l | tr -d ' ')
	missing=""
	for s in $REQUIRED; do in_list "$s" "$(printf '%s' "$q" | tr '\n' ' ')" || missing="$missing $s"; done
	word() { if in_list "$2" "$(printf '%s' "$q" | tr '\n' ' ')"; then echo "$1 $2 present"; else echo "$1 $2 absent"; fi; }
	check modem-qrtr-services modem-data "$([ -z "$missing" ] && echo true)" "$count services; required 2 and 21${missing:+, missing:$missing}; $(word NAS 3), $(word WDS 1), $(word voice 9)"
fi

# The modem's operating mode (decision 2026-12-23-walleye-modem-read-mode-and-chosen-radio: run 42's modem sat in factory-test with no bands, and in that mode it registers with no SIM at all).
# It passes on online or low-power and fails on any other mode, factory-test first; no answer is a skip: not read. Sources: the mode is DMS Get Operating Mode's answer, its words the nicks of
# libqmi's QmiDmsOperatingMode (strings of the image's qmicli, build/initramfs-modem/tools.sha256: online, low-power, factory-test, offline, reset, shutting-down, persistent-low-power, mode-only-low-power).
# Asked: qmicli's own answer, "\tMode: 'WORD'" under "[qrtr://0] Operating mode retrieved:" (the same strings) - the read's ---operating-mode part, or qmicli asked now on the phone.
# Logged: with no such answer in a kept read, the last Get Operating Mode answer libqmi's debug lines hold in the daemons' logs, the "Mode" (0x01) TLV's translated word, as ModemManager printed it in run 42
# (tests/fixtures/phone-text/modem-operating-mode-20261223-005640.cap). The asked one is the newer and outweighs the logged one.
mode_asked() {
	if [ -n "${LPOCO_MODEM_READ:-}" ]; then section operating-mode "$LPOCO_MODEM_READ"
	elif command -v qmicli >/dev/null 2>&1; then timeout -k 1 5 qmicli -d qrtr://0 --dms-get-operating-mode 2>&1; fi
}
mode_logged() {
	[ -n "${LPOCO_MODEM_READ:-}" ] || return 0
	section logs "$LPOCO_MODEM_READ" | awk '
		/message +=/ { ours = /"Get Operating Mode"/; tlv = 0 }
		ours && /type +=/ { tlv = /"Mode" \(0x01\)/ }
		ours && tlv && /translated +=/ { mode = $NF }
		END { if (mode != "") print mode }'
}
mode=$(mode_asked | sed -n "s/^[[:space:]]*Mode: '\(.*\)'[[:space:]]*\$/\1/p" | tail -n 1)
from="qmicli's answer"
if [ -z "$mode" ]; then mode=$(mode_logged); from="the last Get Operating Mode answer in the daemons' logs"; fi
case "$mode" in
	"") say modem-operating-mode modem-data skip "no DMS operating mode answer: not read" ;;
	online|low-power) say modem-operating-mode modem-data pass "DMS operating mode: $mode ($from)" ;;
	*) say modem-operating-mode modem-data fail "DMS operating mode: $mode ($from); wanted online or low-power" ;;
esac
