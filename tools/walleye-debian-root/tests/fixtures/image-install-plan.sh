#!/bin/sh
# Stands in for image-install where the tool makes a kept pack's plans again (src/plan.rs, plans_again): `plan now
# --device FILE --set FILE` writes the three plans beside the set, each the set's text (the test puts a plan there)
# naming FILE as its declaration and an image by the set's own folder; every check and dry run is accepted and says
# nothing.
[ "$1" = plan ] || exit 0
folder=$(dirname "$6")
{ cat "$6"; printf '[install.declaration]\npath = "%s"\n# an image: %s/boot.img\n' "$4" "$folder"; } |
	tee "$folder/install.toml" "$folder/install-steps.toml" "$folder/install-steps-left-to-itself.toml" >/dev/null
