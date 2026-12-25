# Sourced by the osfact host tests: what `osfact pack now` / `osfact check` take for walleye's Alpine root (the release it began with: research version-words-moved).
# One Alpine for every device (lab-tools osfact/distributions/alpine/distribution.toml) and the shared parts (lab-tools parts/),
# both read from a lab-tools checkout: LAB_TOOLS (no default). Sets DISTRO, COMMONS and WITH; COMMONS is the checkout itself:
# since lab-tools #613 a parts/ folder's README.md is skipped, so no copy without it is made.
#
# The parts of every proven image are named once, in device.toml's [[composition]] of distribution alpine, each with the run that proved it
# (item walleye-proven-parts-name-their-runs): a pack reads them from the declaration, so no --with names them and no test types
# its own (this file's osfact_proven_with, which did, is gone). tests/host/proven-parts-one-list.sh refuses the newest proven image whose root composes other parts.
# WITH is only what a host test packs BESIDE the proven ones: the parts not proven on the base yet (nfc, modem - with the commons' qcom/modem-userland it needs), so the
# tests that read their files in the root still have them. No proven image takes WITH.
osfact_pack_env() {
	[ -d "${LAB_TOOLS:-}/parts" ] && [ -f "$LAB_TOOLS/osfact/distributions/alpine/distribution.toml" ] || return 1
	DISTRO="$LAB_TOOLS/osfact/distributions/alpine/distribution.toml"
	COMMONS="$LAB_TOOLS"
	WITH="nfc,modem"
}

# usb0's address is a fact the lab part says ([[network]] of parts/lab/usb-access.toml); which file carries it is the distribution's
# (osfact docs/design.md, "An interface's address"). So the file is asked of osfact, never typed here: `osfact compose --format json`
# lists every file it lays, and each under etc/network/ or etc/systemd/network/ must be in the unpacked root ROOT with those bytes.
# Takes ROOT, the distribution file, the commons, the --with list and a work folder; prints the paths found, fails on none or a differing one.
osfact_network_files_in_root() {
	"$OSFACT" compose --device "$HERE/device.toml" --distro "$2" --commons "$3" --with "$4" --format json > "$5/composition.json" || return 1
	jq -r '.files[] | select(.content != null) | select(.path | test("^etc/(systemd/)?network/")) | .path' "$5/composition.json" > "$5/network-files" || return 1
	[ -s "$5/network-files" ] || return 1
	while read -r p; do
		jq -j --arg p "$p" '.files[] | select(.path == $p) | .content' "$5/composition.json" | cmp -s - "$1/$p" || return 1
	done < "$5/network-files"
	cat "$5/network-files"
}

# The folder a pack ended in, by the last line of its log LOG (`pack folder: DIR`: osfact names each pack's folder by its content, below --out); fails where the log says none.
osfact_pack_folder() {
	sed -n 's/^pack folder: \(\/.*\)$/\1/p' "$1" | grep .
}
