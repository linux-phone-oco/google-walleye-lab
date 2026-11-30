# Sourced by the osfact host tests: what `osfact pack now` / `osfact check` take for walleye's Alpine root since osfact 0.14.1.
# One Alpine for every device (lab-tools osfact/distributions/alpine/distribution.toml) and the shared parts (lab-tools parts/),
# both read from a lab-tools checkout at the osfact release tag: LAB_TOOLS (no default). The lab's own parts are ./parts (core,
# modem, lab/usb-access); they are unproven, so each is named in WITH. Sets DISTRO, COMMONS and WITH; COMMONS is a copy of lab-tools'
# parts/ without its README.md, because osfact 0.16.0 refuses any file in a parts/ folder that is not NAME.toml (lab-tools' own
# parts/README.md among them: reported to lab-tools, item osfact-commons-readme-refused). $1: the folder the copy is made in.
osfact_pack_env() {
	[ -d "${LAB_TOOLS:-}/parts" ] && [ -f "$LAB_TOOLS/osfact/distributions/alpine/distribution.toml" ] || return 1
	DISTRO="$LAB_TOOLS/osfact/distributions/alpine/distribution.toml"
	COMMONS="$1/commons"
	mkdir -p "$COMMONS" && cp -r "$LAB_TOOLS/parts" "$COMMONS/" && rm -f "$COMMONS/parts/README.md" || return 1
	WITH="core,modem,lab/usb-access"
}
