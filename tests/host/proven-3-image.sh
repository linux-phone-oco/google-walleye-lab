#!/bin/sh
# walleye-kernel-takes-q6afe-clk-vote-fix, run on the lab host: is the proven/3 image the proven/2 kernel with the q6afe clk vote fix of stable 7.3.4 (4322459cc7a1, CVE-2026-142824) - the list proven re-tagged int/walleye/proven/v7.3/3 with topic/q6afe-clk-vote-packett, CONFIG_LOCALVERSION -proven-3 and no scm suffix, in the osfact root?
# Passes only when, read from the built folder DIR (default WALLEYE_BUILD/proven-3: kernel.config, SHA256SUMS, parts/{kernel,ramdisk,qcom/msm8998-google-walleye.dtb}, pack/boot.img and pack/root.tar.gz of `osfact pack now`, pack.log):
#   1. device.toml declares [images.proven-3] with a kernel_tag of the list proven (a number after it) and the sha256 of pack/boot.img; SHA256SUMS holds; pack.log says `built twice: equal`;
#   2. pack/boot.img holds the parts: its ramdisk and appended dtb are the files, its kernel starts with parts/kernel; the ramdisk holds 17 modules and a /display-modules.list of 17 insmod lines ending rmi_core, rmi_i2c;
#   3. the dtb holds the panel (a panel@ node compatible samsung,s6e3fa5, not disabled) and the touchscreen: syna,rmi4-i2c at 0x20 on the controller at 0xc179000, which is named qup@c179000 (the vendor overlay's
#      i2c@c179000 would merge into it by name: decision 2026-12-02-walleye-qup-renamed-by-a-dtb-text-pass), and no node i2c@c179000 is left;
#   4. the kernel config has the display (DRM_MSM, DRM_PANEL_SAMSUNG_S6E3FA5 as m or y) and touch (RMI4_CORE=m, RMI4_I2C=m, RMI4_F12=y);
#   5. the root is the osfact root: /sbin/init present, /etc/inittab has a getty on tty1, and usr/sbin/setfont and usr/share/consolefonts/ter-v32n.psf.gz are in it (the font the guided test sets; item walleye-touch-composed-root-with-console-font).
#   5b. the root carries the health suite (commons health/suite + parts/lab/health): /usr/bin/lpoco-health, its lib.sh, /etc/init.d/lpoco-health linked into the default runlevel, the composition file and health.env;
#       bin/install-osfact.sh pins 0.26.4 or later (the first release with health/suite); device.toml's [images.proven-3] comment names this pack's root.tar.gz sha256 (first 8 hex). Source: research 2026-12-02-builder-health-in-root, tests/host/osfact-health-in-root.sh.
#   5c. the root holds usr/bin/modetest (item walleye-console-root-with-modetest): the health check console-readable reads the panel's size in mm from `modetest -c` (lab-tools health/suite/checks/base/81-console-readable.sh); it comes with the commons part console/readable
#       (lab-tools parts/console/readable.toml packages: libdrm-tests). On the phone it read 62x110 mm in run 32 (research walleye-proven-2-root-run-32-composed-base-passes; before the part, run 26 said "no modetest (libdrm-tests)": research/walleye-bootimage/2026-12-02-root-health-suite-run/root.txt).
#   6. the kernel release is exactly 7.3.0-proven-3 (Image.gz holds `Linux version 7.3.0-proven-3 ` with nothing after the mark: CONFIG_LOCALVERSION="-proven-3", CONFIG_LOCALVERSION_AUTO off), so lpoco-health 96-composed-base.sh reads N=3 (its header: the release ENDS in the mark and a number N; research walleye-run-27-composed-base-reads-the-scm-suffix);
#   6b. the config holds CONFIG_PM_WAKELOCKS=y (the /sys/power/wake_lock lpoco-awake's wakelock check reads; research walleye-run-27-composed-base-reads-the-scm-suffix), and the root's usr/share/osfact/composition says `kernel int/walleye/proven/v7.3/3`;
#   7. eight tested_commits of [lists.proven] in kernel/topics.toml are in the history of this tag; one proven on a later tag (the UFS topics, tag /4) is that tag's check's to count and must be in the list's newest tag (the eight: proven/1's six, the wakelocks topic and the q6afe topic, known-good since keeper run 34, research walleye-proven-3-root-run-34-composed-base-passes) in the history of the tag int/walleye/proven/v7.3/3 in the kernel clone (KERNEL_REPO, default ~/Projects/linux-phone-oco/linux);
#   8. the tag holds the fix: topic/q6afe-clk-vote-packett is in its history, and the change from the tag /2 to the tag /3 has the git patch-id --stable of the stable commit's own patch
#      (captured text: research/walleye-bootimage/2026-12-03-q6afe-fix/stable-4322459cc7a1.patch.txt, from git.kernel.org stable/linux.git; research walleye-proven-3-carries-q6afe-fix) - so /3 is /2 and that one change.
# Sources: the item's proof (data/backlog.json walleye-kernel-takes-q6afe-clk-vote-fix); the checks proven/2 passed (tests/host/proven-2-image.sh, retired with its image, research walleye-w2-proven-1-2; item walleye-proven-2-release-mark-and-wakelocks); research walleye-touch-run-19-no-f12 (F12); decision 2026-12-02-walleye-qup-renamed-by-a-dtb-text-pass (the rename);
# research walleye-display-image-from-tag (the display's config and panel node); research walleye-bootimage 2026-11-25-b-a5 and Alpine's own /etc/inittab (getty on tty1, the glass).
# Usage: proven-3-image.sh [DIR]   Environment: WALLEYE_BUILD (default ~/Projects/walleye-build)
# Prints `pass|fail|skip walleye-proven-3-image host DETAIL`; exit 0 on pass, 2 on skip, 1 on fail. Writes only a temp folder.
HERE=$(cd "$(dirname "$0")/../.." && pwd)
D=${1:-${WALLEYE_BUILD:-$HOME/Projects/walleye-build}/proven-3}
say() {
	echo "$1 walleye-proven-3-image host $2"
	[ "$1" = pass ] && exit 0
	[ "$1" = skip ] && exit 2
	exit 1
}
awk '/^\[images\.proven-3\]/{e=1;next} /^\[/{e=0} e&&$1=="kernel_tag"{print $3}' "$HERE/device.toml" | grep -qx '"int/walleye/proven/v7.3/[0-9][0-9]*"' || say fail "device.toml has no [images.proven-3] with a kernel_tag of the list proven"
sha=$(awk '/^\[images\.proven-3\]/{e=1;next} /^\[/{e=0} e&&$1=="sha256"{gsub(/"/,"",$3);print $3}' "$HERE/device.toml")
[ -n "$sha" ] || say fail "[images.proven-3] declares no sha256"
[ -d "$D" ] || say skip "no $D (the composed parts are not on this machine): not known yet"
for t in dtc fdtget xz cpio lpoco-bringup strings git; do command -v "$t" >/dev/null || say skip "$t is not installed: not known yet"; done
DTB=$D/parts/qcom/msm8998-google-walleye.dtb
for f in kernel.config SHA256SUMS parts/kernel parts/ramdisk parts/qcom/msm8998-google-walleye.dtb pack/root.tar.gz pack/boot.img pack.log; do [ -r "$D/$f" ] || say fail "$D/$f is not there"; done
[ "$(sha256sum < "$D/pack/boot.img" | cut -d" " -f1)" = "$sha" ] || say fail "pack/boot.img is not the sha256 [images.proven-3] declares"
(cd "$D" && sha256sum -c SHA256SUMS >/dev/null 2>&1) || say fail "SHA256SUMS of $D does not hold"
grep -qx "built twice: equal" "$D/pack.log" || say fail "pack.log does not say the root was built twice equal"
T=$(mktemp -d) || say skip "no temp dir"
trap 'rm -rf "$T"' EXIT
lpoco-bringup image unpack "$D/pack/boot.img" --device "$HERE/device.toml" --out "$T/u" >/dev/null 2>&1 || say fail "lpoco-bringup cannot unpack pack/boot.img"
cmp -s "$T/u/ramdisk" "$D/parts/ramdisk" || say fail "the boot.img's ramdisk is not parts/ramdisk"
cmp -s "$T/u/appended.dtb" "$DTB" || say fail "the boot.img's dtb is not parts/qcom/msm8998-google-walleye.dtb"
cmp -s -n "$(wc -c < "$D/parts/kernel")" "$T/u/kernel" "$D/parts/kernel" || say fail "the boot.img's kernel does not start with parts/kernel"
xz -dc "$D/parts/ramdisk" | cpio -t 2>/dev/null > "$T/rd.list" || say fail "parts/ramdisk is not an xz cpio"
n=$(grep -c '\.ko$' "$T/rd.list")
[ "$n" = 17 ] || say fail "the ramdisk holds $n modules, want 17 (15 display, rmi_core, rmi_i2c)"
mkdir "$T/rd" && (cd "$T/rd" && xz -dc "$D/parts/ramdisk" | cpio -id display-modules.list >/dev/null 2>&1) || say fail "no /display-modules.list in the ramdisk"
[ "$(grep -c '^insmod ' "$T/rd/display-modules.list")" = 17 ] || say fail "/display-modules.list is not 17 insmod lines"
[ "$(tail -n2 "$T/rd/display-modules.list" | sed 's#.*/##' | tr '\n' ' ')" = "rmi_core.ko rmi_i2c.ko " ] || say fail "the module list does not end with rmi_core.ko, rmi_i2c.ko"
C=$D/kernel.config
for l in CONFIG_DRM_MSM CONFIG_DRM_PANEL_SAMSUNG_S6E3FA5; do
	grep -qE "^$l=(m|y)$" "$C" || say fail "$C does not read $l=m or =y"
done
for l in CONFIG_RMI4_CORE=m CONFIG_RMI4_I2C=m CONFIG_RMI4_F12=y; do
	grep -qx "$l" "$C" || say fail "$C does not read $l"
done
grep -qx CONFIG_PM_WAKELOCKS=y "$C" || say fail "$C does not read CONFIG_PM_WAKELOCKS=y (no /sys/power/wake_lock without it)"
grep -qx CONFIG_LOCALVERSION=\"-proven-3\" "$C" || say fail "$C does not read CONFIG_LOCALVERSION=\"-proven-3\""
! grep -qx CONFIG_LOCALVERSION_AUTO=y "$C" || say fail "$C reads CONFIG_LOCALVERSION_AUTO=y: setlocalversion would add the commit after the mark"
dtc -I dtb -O dts -o "$T/dtb.dts" "$DTB" 2>/dev/null || say fail "dtc cannot read the dtb"
sym=$(fdtget "$DTB" /__symbols__ blsp1_i2c5 2>/dev/null) || say fail "the dtb has no symbol blsp1_i2c5"
[ "$sym" = /soc@0/qup@c179000 ] || say fail "blsp1_i2c5 is $sym, want /soc@0/qup@c179000 (the controller carrying the touchscreen is renamed)"
fdtget -l "$DTB" /soc@0 2>/dev/null | grep -qx 'i2c@c179000' && say fail "a node /soc@0/i2c@c179000 is left: the overlay would merge into it by name"
[ "$(fdtget -t x "$DTB" "$sym" reg 2>/dev/null | cut -d' ' -f1)" = c179000 ] || say fail "$sym is not at 0xc179000"
[ "$(fdtget "$DTB" "$sym" compatible 2>/dev/null)" = qcom,i2c-qup-v2.2.1 ] || say fail "$sym is not qcom,i2c-qup-v2.2.1"
[ "$(fdtget "$DTB" "$sym/touchscreen@20" compatible 2>/dev/null)" = syna,rmi4-i2c ] || say fail "$sym has no touchscreen@20 syna,rmi4-i2c"
[ "$(fdtget -t x "$DTB" "$sym/touchscreen@20" reg 2>/dev/null)" = 20 ] || say fail "touchscreen@20 has no reg 0x20"
st=$(fdtget "$DTB" "$sym" status 2>/dev/null)
[ -z "$st" ] || [ "$st" = okay ] || say fail "$sym status is '$st'"
# the panel block of the decompiled dts: from its `panel@N {` line to the `};` at the same depth, so a child node's end does not close it
awk '/^\t+panel@[0-9a-f]+ \{$/ && !e { e=1; t=$0; sub(/panel@.*/, "", t); end=t "};"; next }
e && $0 == end { e=0 }
e && /^\t+compatible = "samsung,s6e3fa5/ { f=1 }
e && /^\t+status = "disabled"/ { bad=1 }
END { exit !(f && !bad) }' "$T/dtb.dts" || say fail "the dtb has no enabled panel@ node compatible samsung,s6e3fa5"
tar -tzf "$D/pack/root.tar.gz" > "$T/root.list" || say fail "root.tar.gz is not readable"
grep -qxF './sbin/init' "$T/root.list" || say fail "the root has no /sbin/init"
mkdir "$T/x" && tar -xzf "$D/pack/root.tar.gz" -C "$T/x" ./etc/inittab || say fail "root.tar.gz has no /etc/inittab"
[ -f "$T/x/etc/inittab" ] && [ ! -L "$T/x/etc/inittab" ] || say fail "/etc/inittab is not a plain file"
grep -qE '^tty1::respawn:.*getty.* tty1' "$T/x/etc/inittab" || say fail "/etc/inittab has no getty on tty1 (the glass)"
for b in ./usr/sbin/setfont ./usr/share/consolefonts/ter-v32n.psf.gz ./bin/base64 ./bin/gunzip; do
	grep -qE "^$b( -> .*)?\$" "$T/root.list" || say fail "the root has no $b (the commons part console/readable: kbd, font-terminus; busybox's base64 and gunzip are what the guided touch test draws its screens with)"
done
grep -qxF './usr/bin/modetest' "$T/root.list" || say fail "the root has no ./usr/bin/modetest (the commons part console/readable: libdrm-tests; the health check console-readable reads the panel's mm with it: item walleye-console-root-with-modetest)"
for b in ./usr/bin/lpoco-health ./usr/lib/lpoco-health/lib.sh ./etc/init.d/lpoco-health ./usr/share/osfact/composition ./etc/lpoco-health/health.env; do
	grep -qxF "$b" "$T/root.list" || say fail "the root has no $b (osfact's commons part health/suite and lab/health: item walleye-proven-2-root-with-health)"
done
tar -xzf "$D/pack/root.tar.gz" -C "$T/x" ./etc/runlevels/default/lpoco-health 2>/dev/null
[ "$(readlink "$T/x/etc/runlevels/default/lpoco-health")" = /etc/init.d/lpoco-health ] || say fail "lpoco-health is not linked into the default runlevel of the root"
tar -xzf "$D/pack/root.tar.gz" -C "$T/x" ./usr/share/osfact/composition 2>/dev/null
grep -qx 'kernel int/walleye/proven/v7.3/3' "$T/x/usr/share/osfact/composition" || say fail "the root's composition does not say 'kernel int/walleye/proven/v7.3/3' (item walleye-kernel-takes-q6afe-clk-vote-fix)"
pinned=$(env -u OSFACT_VERSION sh "$HERE/bin/install-osfact.sh" pin) || say fail "bin/install-osfact.sh pin failed: the pin is not known"
[ -n "$pinned" ] && [ "$(printf "%s\n0.26.4\n" "$pinned" | sort -V | head -n1)" = 0.26.4 ] || say fail "bin/install-osfact.sh pins osfact '$pinned', older than 0.26.4 (the first release with health/suite)"
rt=$(sha256sum < "$D/pack/root.tar.gz" | cut -c1-8); rf=$(sha256sum < "$D/pack/rootfs.img" | cut -c1-8)
[ -n "$(grep -F "rootfs.img $rf and root.tar.gz $rt" "$HERE/device.toml")" ] || say fail "device.toml does not name this pack's rootfs.img $rf and root.tar.gz $rt (the comment above [images.proven-3])"
rel=$(gzip -dc "$D/parts/kernel" 2>/dev/null | strings | grep -m1 '^Linux version ' | cut -d" " -f3)
case "$rel" in 7.3.0-proven-3) ;; *) say fail "parts/kernel says release '$rel', want exactly 7.3.0-proven-3 (CONFIG_LOCALVERSION -proven-3, no scm suffix after it)" ;; esac
gzip -dc "$D/parts/kernel" 2>/dev/null | strings | grep -q wake_lock || say fail "parts/kernel holds no wake_lock string: it was not built with CONFIG_PM_WAKELOCKS (proven/1's holds none)"
K=${KERNEL_REPO:-$HOME/Projects/linux-phone-oco/linux}
[ -d "$K" ] || say skip "no kernel clone $K: not known yet"
tag=$(awk '/^\[images\.proven-3\]/{e=1;next} /^\[/{e=0} e&&$1=="kernel_tag"{gsub(/"/,"",$3);print $3}' "$HERE/device.toml")
n=${tag##*/}; n_tag=$n
sha12=$(git -C "$K" rev-parse -q --verify "refs/tags/$tag^{commit}" | cut -c1-12)
[ -n "$sha12" ] || say fail "the tag $tag is not in the kernel clone $K"
[ "$rel" = "7.3.0-proven-$n" ] || say fail "release '$rel' is not the tag's number: want 7.3.0-proven-$n exactly"
[ "$(grep -c '^lib/modules/[^/]*$' "$T/rd.list")" = 1 ] && grep -qx "lib/modules/$rel" "$T/rd.list" || say fail "the ramdisk's module folder is not lib/modules/$rel"
[ "$(grep -vc "^insmod /lib/modules/$rel/" "$T/rd/display-modules.list")" = 0 ] || say fail "a line of /display-modules.list is not under /lib/modules/$rel/"
cmp -s "$HOME/Projects/walleye-build/$(awk '/^\[images\.proven-3\]/{e=1;next} /^\[/{e=0} e&&$1=="path"{gsub(/"/,"",$3);print $3}' "$HERE/device.toml")" "$D/pack/boot.img" || say fail "the declared image path is not pack/boot.img"
n=0
newest=$(git -C "$K" tag -l "${tag%/*}/*" --sort=-v:refname | head -n 1)
[ -n "$newest" ] || say fail "the kernel clone $K has no tag ${tag%/*}/N"
for c in $(awk '/^\[\[lists\.proven\.entries\]\]/{e=1;next} /^\[/{e=0} e&&$1=="tested_commit"{gsub(/"/,"",$3);print $3}' "$HERE/kernel/topics.toml"); do
	# a commit proven on a later tag of the list (the two UFS topics, tag /4, keeper run 35) is that tag's check's to count: here it must only be in the list's newest tag
	if git -C "$K" merge-base --is-ancestor "$c" "$tag" 2>/dev/null; then n=$((n + 1)); else
		git -C "$K" merge-base --is-ancestor "$c" "$newest" 2>/dev/null || say fail "tested_commit $c of [lists.proven] is in the history of neither $tag nor $newest"
	fi
done
[ "$n" = 8 ] || say fail "$n tested commits of [lists.proven] are in the history of $tag, want 8 (board, watchdog, panel, mdss-reset, identity, touch, the wakelocks topic since keeper run 32 and the q6afe topic since keeper run 34)"
git -C "$K" merge-base --is-ancestor topic/walleye-pm-wakelocks "$tag" 2>/dev/null || say fail "topic/walleye-pm-wakelocks is not in the history of $tag"
[ "$(git -C "$K" show "$tag:arch/arm64/configs/defconfig" | grep -cx CONFIG_PM_WAKELOCKS=y)" = 1 ] || say fail "the defconfig of $tag does not enable CONFIG_PM_WAKELOCKS"
FIX=$HERE/research/walleye-bootimage/2026-12-03-q6afe-fix/stable-4322459cc7a1.patch.txt
[ -r "$FIX" ] || say fail "the stable commit's captured patch $FIX is not there"
git -C "$K" merge-base --is-ancestor topic/q6afe-clk-vote-packett "$tag" 2>/dev/null || say fail "topic/q6afe-clk-vote-packett is not in the history of $tag"
prev=${tag%/*}/$((n_tag - 1))
git -C "$K" rev-parse -q --verify "refs/tags/$prev^{commit}" >/dev/null || say fail "the tag $prev (the proven tag before $tag) is not in the kernel clone $K"
want=$(git patch-id --stable < "$FIX" | cut -d" " -f1)
have=$(git -C "$K" diff "$prev" "$tag" | git patch-id --stable | cut -d" " -f1)
[ -n "$want" ] && [ "$have" = "$want" ] || say fail "the change from $prev to $tag has patch-id ${have:-none}, the stable commit 4322459cc7a1's patch has ${want:-none}: $tag is not $prev and that one fix"
say pass "kernel release exactly 7.3.0-proven-3, CONFIG_PM_WAKELOCKS=y, the root names the tag /3, the eight proven topics (the q6afe topic among them) in the tag, and the tag is /2 and the q6afe clk vote fix (patch-id of stable 4322459cc7a1); boot.img holds the parts; dtb: panel and touchscreen on qup@c179000 (no i2c@c179000); config: display and RMI4 CORE/I2C/F12; ramdisk: 17 modules; root: /sbin/init, getty on tty1, setfont and Terminus 16x32, modetest"
