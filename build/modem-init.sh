#!/bin/sh
# The modem image's /init on stdout: slpi's init with its window-end line (the one that starts 'sync; reboot -f') replaced, in place, by the one line of window-end
# (decision 2026-11-27-walleye-modem-image-ends-by-sysrq-b-with-ipa). Stops when slpi's init has no such line, or more than one. Used by build-modem-ramdisk.sh and tests/host/modem-ramdisk.sh.
#   modem-init.sh SLPI_INIT WINDOW_END [MODULES_LOAD]
# With MODULES_LOAD (the modules image, item walleye-modem-image: the drivers are modules, not =y), its lines go in before the line that starts the USB gadget ('G=/sys/kernel/config/usb_gadget/g1', after the watchdog petter),
# so the modules load - in the order of /modules.list - before the gadget and before anything the host does; stops when slpi's init has not exactly one such line.
# The init's header comment (line 8) still says 'reboot -f, sysrq b behind it': true of slpi, not of the modem image, which ends with sysrq b first.
set -eu
SLPI=${1:?usage: modem-init.sh SLPI_INIT WINDOW_END [MODULES_LOAD]}
END=${2:?usage: modem-init.sh SLPI_INIT WINDOW_END [MODULES_LOAD]}
LOAD=${3:-}
[ "$(wc -l < "$END")" = 1 ] || { echo "modem-init: $END is not one line" >&2; exit 1; }
[ "$(grep -c '^  sync; reboot -f; sleep 5; echo b > /proc/sysrq-trigger$' "$SLPI")" = 1 ] || { echo "modem-init: $SLPI has not exactly one window end" >&2; exit 1; }
if [ -z "$LOAD" ]; then
  NEW=$(cat "$END") awk '/^  sync; reboot -f; sleep 5; echo b > \/proc\/sysrq-trigger$/ { print ENVIRON["NEW"]; next } { print }' "$SLPI"
else
  [ -s "$LOAD" ] || { echo "modem-init: $LOAD is empty or missing" >&2; exit 1; }
  [ "$(grep -c '^G=/sys/kernel/config/usb_gadget/g1$' "$SLPI")" = 1 ] || { echo "modem-init: $SLPI has not exactly one gadget line" >&2; exit 1; }
  NEW=$(cat "$END") LOAD=$LOAD awk '
    /^  sync; reboot -f; sleep 5; echo b > \/proc\/sysrq-trigger$/ { print ENVIRON["NEW"]; next }
    /^G=\/sys\/kernel\/config\/usb_gadget\/g1$/ { while ((getline l < ENVIRON["LOAD"]) > 0) print l; print; next }
    { print }' "$SLPI"
fi
