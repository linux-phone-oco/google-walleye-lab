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
