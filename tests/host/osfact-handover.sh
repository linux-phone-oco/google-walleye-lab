#!/bin/sh
# walleye-osfact-handover, run on the lab host: does the osfact image's PID 1 hand over to the pushed root when the plan's enter line asks (item walleye-osfact-switch-root-handover)?
# Source of the enter line: lab-tools osfact/src/install.rs (Enter::SwitchRoot), `setsid switch_root ROOT COMMAND > /dev/null 2>&1 &`, the tag bin/install-osfact.sh pins (its version line); the test runs that line's
# command part (`switch_root /mm /sbin/init`) in the shim, then the init's loop's exec as the handover script, with busybox, killall, mountpoint and the kernel log replaced by stand-ins that write
# the order of their calls. Holds: (1) the shim, given ROOT and COMMAND, writes exactly "ROOT COMMAND" to the request and refuses a non-mount, a missing command, a relative path, odd characters
# and a wrong argument count (each ends 2, no request); (2) the handover calls killall udhcpd, killall telnetd, mount --move of /proc /sys /dev into ROOT (osfact refuses binds on a switch-root plan: the pinned tag's install.rs, "binds belong to a chroot"), THEN busybox switch_root ROOT COMMAND, nothing after; (3) the init links /bin/switch_root to
# the shim after busybox's own links, loops on the request and execs the handover with it, and the old `sleep 3600` loop is gone; (4) the ramdisk specs carry both files, mode 755.
# What it does not say: that busybox switch_root takes the pushed tmpfs on the phone (needs PID 1): NOT KNOWN YET until the keeper's run.
# Prints `pass|fail|skip walleye-osfact-handover host DETAIL`; exit 0 only on pass. Writes only under a temp folder it removes.
HERE=$(cd "$(dirname "$0")/../.." && pwd)
D=$HERE/build/initramfs-osfact-display
say() { echo "$1 walleye-osfact-handover host $2"; [ "$1" = pass ]; exit $?; }
for f in init walleye-switch-root walleye-handover spec; do [ -f "$D/$f" ] || say fail "$D/$f is missing"; done
BB=${BUSYBOX_X86_64:-$HOME/Projects/walleye-build/busybox-x86_64}   # the recorded busybox's sh (ash), as the ramdisk's, built for this host; plain sh when it is not there
[ -x "$BB" ] && SH="$BB sh" || SH=sh
umask 077; T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
mkdir "$T/bin" "$T/root" "$T/tmp"
# stand-ins: each writes its name and arguments to $T/calls (order kept); `busybox sh` is the real one (the handover's stay); mountpoint says yes for the folder the test made; mount fails when $T/mount-fails exists
for c in killall busybox; do printf '#!/bin/sh\n[ "$1" = sh ] && [ "%s" = busybox ] && exec %s "$@"\necho "%s $*" >> "%s/calls"\n' "$c" "${BB:-/bin/busybox}" "$c" "$T" > "$T/bin/$c"; done
printf '#!/bin/sh\n[ ! -e "%s/mount-fails" ] || exit 1\necho "mount $*" >> "%s/calls"\n' "$T" "$T" > "$T/bin/mount"
printf '#!/bin/sh\n[ "$2" = "%s/root" ]\n' "$T" > "$T/bin/mountpoint"
chmod 755 "$T/bin/"*
# the scripts read /dev/kmsg and /tmp: run them on copies whose absolute paths point into $T (the same text, only the folder moved)
sed "s|/tmp/|$T/tmp/|g; s|/dev/kmsg|$T/kmsg|g" "$D/walleye-switch-root" > "$T/shim"
sed "s|/tmp/|$T/tmp/|g; s|/dev/kmsg|$T/kmsg|g" "$D/walleye-handover" > "$T/handover"
mkdir -p "$T/root/sbin" "$T/root/bin"; : > "$T/root/sbin/init"; chmod 755 "$T/root/sbin/init"
R=$T/root
run_shim() { PATH="$T/bin:$PATH" $SH "$T/shim" "$@" > /dev/null 2>&1; }
run_shim "$R" /sbin/init || say fail "the shim refused a root that is a mount point and holds an executable /sbin/init"
[ "$(cat "$T/tmp/handover.req")" = "$R /sbin/init" ] || say fail "the request is not exactly 'ROOT COMMAND': $(cat "$T/tmp/handover.req")"
rm -f "$T/tmp/handover.req"
# an Alpine /sbin/init is a link to /bin/busybox of the root: accepted when that is an executable of the root, refused while it dangles (switch_root would have emptied the old root before failing to exec)
ln -s /bin/busybox "$R/sbin/link"
run_shim "$R" /sbin/link; [ $? -eq 2 ] || say fail "the shim accepted a link that dangles inside the root"
: > "$R/bin/busybox"; chmod 755 "$R/bin/busybox"
run_shim "$R" /sbin/link || say fail "the shim refused a link to an executable of the root"
rm -f "$T/tmp/handover.req"
: > "$R/sbin/plain"   # there, not executable
: > "$R/sbin/in it"; chmod 755 "$R/sbin/in it"   # there and executable: only the character check refuses it
refused() { run_shim "$@"; [ $? -eq 2 ] || say fail "the shim did not refuse with 2: $*"; [ ! -e "$T/tmp/handover.req" ] || say fail "a refused ask left a request: $*"; }
refused "$R/nope" /sbin/init
refused "$R" /sbin/missing
refused "$R" /sbin/plain
refused root /sbin/init
refused "$R" sbin/init
refused "$R" "/sbin/in it"
refused "$R"
refused "$R" /sbin/init extra
# the handover: stand-ins give the order
printf '%s\n%s\n' 99999991 99999992 > "$T/tmp/handover.kill"   # pids of no process: kill says nothing and goes on
PATH="$T/bin:$PATH" $SH "$T/handover" "$R" /sbin/init
want="killall udhcpd
killall telnetd
mount --move /proc $R/proc
mount --move /sys $R/sys
mount --move /dev $R/dev
busybox switch_root $R /sbin/init"
[ "$(cat "$T/calls")" = "$want" ] || say fail "the handover's calls are not 'killall udhcpd, killall telnetd, mount --move proc, sys, dev into ROOT, busybox switch_root ROOT COMMAND' in that order: $(tr '\n' ';' < "$T/calls")"
# PID 1 never exits: a failed move leaves the handover running (timeout ends it: status 124), and switch_root is not reached
: > "$T/calls"; : > "$T/mount-fails"
PATH="$T/bin:$PATH" timeout 3 $SH "$T/handover" "$R" /sbin/init; [ $? -eq 124 ] || say fail "a failed mount --move ended the handover (PID 1 would exit)"
grep -q switch_root "$T/calls" && say fail "switch_root ran after a failed move"
rm -f "$T/mount-fails"
: > "$T/calls"
PATH="$T/bin:$PATH" timeout 3 $SH "$T/handover"; [ $? -eq 124 ] || say fail "a handover without arguments ended (PID 1 would exit)"
n=$(grep -n "^exec busybox switch_root" "$D/walleye-handover" | cut -d: -f1); last=$(grep -c "" "$D/walleye-handover")
[ "$((n + 1))" = "$last" ] && tail -n1 "$D/walleye-handover" | grep -q "^stay " || say fail "walleye-handover has more after its exec than the stay that keeps PID 1 alive"
# the init
i=$(grep -n '^/bin/busybox --install -s /bin$' "$D/init" | cut -d: -f1); l=$(grep -n '^ln -sf walleye-switch-root /bin/switch_root' "$D/init" | cut -d: -f1)
[ -n "$i" ] && [ -n "$l" ] && [ "$l" -gt "$i" ] || say fail "the init does not link /bin/switch_root to the shim after busybox's links"
grep -q 'exec /bin/walleye-handover \$(cat /tmp/handover.req)' "$D/init" || say fail "the init's loop does not exec the handover with the request"
grep -q 'sleep 3600' "$D/init" && say fail "the init still ends in a loop that never looks for a request"
sh -n "$D/init" && sh -n "$D/walleye-switch-root" && sh -n "$D/walleye-handover" || say fail "a script does not parse"
for s in "$D/spec" "$HERE/build/initramfs-osfact-display-nfc/spec"; do
  for f in walleye-switch-root walleye-handover; do
    grep -qx "file /bin/$f $f 755 0 0" "$s" || say fail "$s does not carry /bin/$f at mode 755"
  done
done
say pass "the shim writes the request only for a mount point holding the command and refuses seven wrong asks (2); the handover stops udhcpd, then telnetd, moves proc, sys and dev into the root, then execs switch_root; the init links, loops and execs it; both specs carry both files"
