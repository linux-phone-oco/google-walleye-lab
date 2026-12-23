#!/bin/sh
# walleye-gadget-up, run on the lab host (the phone cannot run it): did a boot image of ours leave fastboot?
# Passes only when (1) a USB device on this host enumerates as walleye's Linux gadget - found by the strings our init sets
# (serial walleye-first-boot, product "Pixel 2 walleye (mainline)"), never by VID:PID (surya's gadget 18d1:d001 is on the same
# host) and never by the fastboot serial alone (fastboot shows that serial too) - and (2) the manifest's address answers ping and
# telnet, asked only once this host has its own address on the gadget's link. Prints one line,
# `pass|fail|skip walleye-gadget-up kernel DETAIL`; exit 0 only on pass. Reads the host's USB tree and
# talks to the phone's address; changes nothing.
#
#   tests/host/gadget-up.sh [DEVICE_TOML]      (default: ../device.toml next to tests/)
# Environment: GADGET_WAIT seconds to wait for the gadget to show up (default 0: look once); GADGET_ADDR_WAIT seconds to wait
# for the host's own IPv4 address and route on the gadget's link once it is there (default 20); GADGET_SYS the sysfs root (default /sys;
# the test gives a stand-in host, procedures/steps/tests/gadget_up_waits_for_the_host_address.rs).
HERE=$(cd "$(dirname "$0")" && pwd)
TOML=${1:-$HERE/../../device.toml}
WAIT=${GADGET_WAIT:-0}
ADDR_WAIT=${GADGET_ADDR_WAIT:-20}
SYS=${GADGET_SYS:-/sys}
say() { echo "$1 walleye-gadget-up kernel $2"; [ "$1" = pass ]; exit $?; }
[ -r "$TOML" ] || say skip "no manifest $TOML"
ADDR=$(sed -n 's/^addresses *= *\["\([^"]*\)".*/\1/p' "$TOML" | head -n1)
[ -n "$ADDR" ] || say skip "no [connection] addresses in $TOML"
n=0; DEV=
while :; do
  for d in "$SYS"/bus/usb/devices/*; do
    [ -r "$d/serial" ] || continue
    if [ "$(cat "$d/serial" 2>/dev/null)" = walleye-first-boot ] || [ "$(cat "$d/product" 2>/dev/null)" = "Pixel 2 walleye (mainline)" ]; then DEV=${d##*/}; fi
  done
  [ -n "$DEV" ] || [ "$n" -ge "$WAIT" ] && break
  sleep 1; n=$((n+1))
done
[ -n "$DEV" ] || say fail "no USB device with our gadget strings; phone-state: $(sh "$(dirname "$0")/phone-state.sh" 2>&1 | grep "^verdict" | head -n1 | grep . || echo unavailable)"
# The host's own side of the link, before the phone is asked: this host has an IPv4 address on the gadget's network interface
# and its route to the phone goes through it (run 43: NetworkManager had the phone's lease 2.2 s after the gadget enumerated,
# and the ping asked before it had no route; with no link route `ip route get` names the default gateway's interface). The
# interface is looked up again each round - udev renames usb0 after it appears.
n=0; IF=; ROUTE=
while :; do
  for p in "$SYS"/bus/usb/devices/"$DEV":*/net/*; do [ -e "$p" ] && IF=${p##*/}; done
  [ -n "$IF" ] && case $(ip -4 -o route get "$ADDR" 2>/dev/null) in *" dev $IF src "*) ROUTE=$IF ;; esac
  [ -n "$ROUTE" ] || [ "$n" -ge "$ADDR_WAIT" ] && break
  sleep 1; n=$((n+1))
done
[ -n "$IF" ] || say fail "gadget $DEV enumerated but shows no network interface on this host after $ADDR_WAIT s"
[ -n "$ROUTE" ] || say fail "gadget $DEV enumerated but the host has no IPv4 address with a route to $ADDR on $IF after $ADDR_WAIT s (the host's side of the link; the phone was not asked)"
ping -c 2 -W 3 "$ADDR" >/dev/null 2>&1 || say fail "gadget $DEV enumerated but $ADDR does not answer ping"
if command -v nc >/dev/null 2>&1; then T="nc -w 5 $ADDR 23"; else T="timeout 8 telnet $ADDR 23"; fi
R=$( (sleep 1; echo "echo gadget-up-\$((6*7))"; sleep 2; echo exit) | $T 2>/dev/null | tr -d '\000-\010\013-\037\377' | grep -o 'gadget-up-42' | tail -1)
[ -n "$R" ] || say fail "gadget $DEV, $ADDR pings but telnet on 23 gives no answer"
say pass "gadget $DEV enumerated, $ADDR answers ping and telnet"
