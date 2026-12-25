#!/bin/sh
# walleye-osfact-switch-root-plan, run on the lab host: does device.toml, packed by osfact, give the switch_root plan (item walleye-osfact-switch-root-handover)?
# Passes only when `osfact pack now` packs device.toml, `image-install plan now` takes its [install.root_connection], how = "switch-root" and way_back.root_command, and `image-install run now --dry-run` on the plan
# prints, from "enter root:" to its end (the way back after the root check included: after = "way-back", declared by device.toml), exactly the lines of the captured dry run research/osfact/2026-12-24-switch-root-plan-petter-line/dry-run.txt (research switch-root-plan-petter-line: the check says the petter's lines; before: switch-root-plan-two-bases, the root check asks either init, the tmpfs 1024 MiB; research/osfact/2026-12-02-root-health-plan, the background enter; before that research/osfact/2026-12-01-neard-run-plan, the neard check; before that a hand-edited
# plan on an earlier osfact; the same lines, the shape osfact reads since switch_root came - both releases in research version-words-moved); and root.tar.gz holds root/.ssh/authorized_keys mode 600 with exactly the profile's key line and no private key.
# The key file itself (mode 600, outside git) is checked when it exists. Read-only on the lab; writes only under OUT.
# Prints `pass|fail|skip walleye-osfact-switch-root-plan plan DETAIL`; exit 0 only on pass.
# Environment: OSFACT (an osfact binary; first run with the release research version-words-moved names, or a later one), IMAGE_INSTALL (an image-install binary: `sh bin/install-image-install.sh` prints the pinned one's path), BUILT (kernel, ramdisk, qcom/msm8998-google-walleye.dtb), LAB_TOOLS (a lab-tools checkout at the tag research version-words-moved names: the Alpine distribution and the commons parts), OUT (a new or empty folder); no defaults.
# IMAGE: the [images.NAME] whose built files BUILT holds (the pinned osfact refuses a pack that names none while device.toml declares a lease: `--image NAME`; research charger-online-root); no default.
HERE=$(cd "$(dirname "$0")/../.." && pwd)
say() { echo "$1 walleye-osfact-switch-root-plan plan $2"; [ "$1" = pass ]; exit $?; }
[ -x "${OSFACT:-}" ] && [ -x "${IMAGE_INSTALL:-}" ] && [ -d "${BUILT:-}" ] && [ -d "${LAB_TOOLS:-}" ] && [ -n "${OUT:-}" ] && [ -n "${IMAGE:-}" ] || say skip "need OSFACT=binary, IMAGE_INSTALL=binary, BUILT=folder, LAB_TOOLS=folder, OUT=folder and IMAGE=name: not known yet"
CAP="$HERE/research/osfact/2026-12-24-switch-root-plan-petter-line/dry-run.txt"
mkdir -p "$OUT" && [ -z "$(ls -A "$OUT")" ] || say fail "OUT must be empty or new"
. "$HERE/tests/host/osfact-pack-env.sh"; osfact_pack_env "$OUT" || say fail "LAB_TOOLS has no osfact/distributions/alpine/distribution.toml and parts/"
"$OSFACT" pack now --device "$HERE/device.toml" --distro "$DISTRO" --commons "$COMMONS" --with "$WITH" --built "$BUILT" --image "$IMAGE" --out "$OUT/pack" > "$OUT/pack.log" 2>&1 || say fail "pack stopped: see $OUT/pack.log"
P=$(osfact_pack_folder "$OUT/pack.log") || say fail "the pack named no folder: see $OUT/pack.log"
"$IMAGE_INSTALL" plan now --device "$HERE/device.toml" --set "$P/image-set.json" > "$OUT/plan.log" 2>&1 || say fail "no plan was made: see $OUT/plan.log"
"$IMAGE_INSTALL" run now --plan "$P/install.toml" --dry-run > "$OUT/dry-run.txt" 2>&1 || say fail "the dry run stopped: see $OUT/dry-run.txt"
sed -n '/^enter root:/,$p' "$OUT/dry-run.txt" > "$OUT/got"
sed -n '/^enter root:/,$p' "$CAP" > "$OUT/want"
[ -s "$OUT/want" ] || say fail "the captured dry run has no enter line"
cmp -s "$OUT/got" "$OUT/want" || say fail "the dry run's enter..end lines differ from the captured ones: diff $OUT/got $OUT/want"
awk '/^\[/{s=$0} $0=="after = \"way-back\"" && s=="[install]"{f=1} END{exit !f}' "$P/install.toml" || say fail "the plan does not say after = \"way-back\""
grep -qxF 'after the last step: the way back below is run (after = "way-back")' "$OUT/dry-run.txt" || say fail "the dry run does not list the way back after the root check"
tar -tvzf "$P/root.tar.gz" | grep -E ' \./root/\.ssh/authorized_keys$' | grep -q '^-rw------- ' || say fail "root/.ssh/authorized_keys is not in root.tar.gz with mode 600"
if tar -tzf "$P/root.tar.gz" | grep -E -q 'id_(ed25519|rsa|ecdsa)$|walleye-test-image-ed25519$'; then say fail "root.tar.gz holds a private key's file name"; fi
mkdir "$OUT/x" && tar -xzf "$P/root.tar.gz" -C "$OUT/x" ./root/.ssh/authorized_keys 2>/dev/null || say fail "authorized_keys not extractable"
if grep -a -q "PRIVATE KEY" "$OUT/x/root/.ssh/authorized_keys"; then say fail "authorized_keys holds private key text"; fi
[ "$(wc -l < "$OUT/x/root/.ssh/authorized_keys")" -eq 1 ] && grep -q '^ssh-ed25519 ' "$OUT/x/root/.ssh/authorized_keys" || say fail "authorized_keys is not one ssh-ed25519 line"
grep -qF "$(cat "$OUT/x/root/.ssh/authorized_keys")" "$HERE/parts/lab/usb-access.toml" || say fail "the key line is not the lab part's"
KEY=$(awk '/^\[install.root_connection\]/{e=1;next} /^\[/{e=0} e&&$1=="key"{gsub(/"/,"",$3);print $3}' "$HERE/device.toml")
[ -n "$KEY" ] || say fail "device.toml names no root_connection key"
k=""
if [ -e "$KEY" ]; then
  [ "$(stat -c %a "$KEY")" = 600 ] || say fail "the key file is not mode 600"
  [ "$(ssh-keygen -y -f "$KEY" </dev/null | cut -d' ' -f1,2)" = "$(cut -d' ' -f1,2 "$OUT/x/root/.ssh/authorized_keys")" ] || say fail "the key file's public half is not the image's authorized key"
  k=", key file mode 600 and its public half is the image's"
fi
say pass "plan reads after = way-back, root_connection, switch-root enter and ssh check equal the captured lines, authorized_keys mode 600 one key line, no private key$k (root.tar.gz $(sha256sum < "$P/root.tar.gz" | cut -c1-8))"
