# Sourced by the osfact host tests: what `osfact pack now` / `osfact check` take for walleye's Alpine root since osfact 0.14.1.
# One Alpine for every device (lab-tools osfact/distributions/alpine/distribution.toml) and the shared parts (lab-tools parts/),
# both read from a lab-tools checkout: LAB_TOOLS (no default). Sets DISTRO, COMMONS and WITH; COMMONS is the checkout itself:
# since osfact 0.16.1 a parts/ folder's README.md is skipped (lab-tools #613), so no copy without it is made.
#
# osfact_proven_with prints THE list of parts of every proven image - the one place they are named (item walleye-proven-2-repack-awake-and-mark;
# run 28: proven/2's pack.sh typed its own --with and lacked health/awake). A pack of a proven image reads it (`osfact pack now --with "$(osfact_proven_with)"`),
# tests/host/proven-parts-one-list.sh refuses the newest proven image whose root composes other parts, and every other host test but the Debian one (no health parts) packs the same list, so none packs a root that is not walleye's.
# It is a list here, not a table of device.toml, because neither osfact (no variant or parts key on its command line) nor lpoco-lab's manifest can hold it yet: a gap sent to lab-tools.
# The parts: the lab's own (core, modem, nfc, lab/usb-access, lab/health) and the commons' (console/readable: the font from the panel's own size at boot, decision
# 2026-12-01-console-scale-from-the-panels-own-size-at-boot; health/suite, health/awake).
osfact_proven_with() {
	echo "core,modem,nfc,lab/usb-access,console/readable,health/suite,health/awake,lab/health"
}
osfact_pack_env() {
	[ -d "${LAB_TOOLS:-}/parts" ] && [ -f "$LAB_TOOLS/osfact/distributions/alpine/distribution.toml" ] || return 1
	DISTRO="$LAB_TOOLS/osfact/distributions/alpine/distribution.toml"
	COMMONS="$LAB_TOOLS"
	WITH=$(osfact_proven_with)
}
