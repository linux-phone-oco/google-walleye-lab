#!/bin/sh
# Stands in for image-install where the tool makes a kept pack's plans again (src/plan.rs, plans_again and writes_only):
# `plan now --device FILE --set FILE` writes the three plans beside the set, each the set's text (the test puts a plan
# there) naming FILE as its declaration and an image by the set's own folder; `plan now --put-back --device FILE --set
# FILE` writes the put-back plan alone, ending in a line that says so; every check and dry run is accepted and says
# nothing.
[ "$1" = plan ] || exit 0
if [ "$3" = --put-back ]; then
	{ sed 's/^\[install\.battery\]$/&\nnot_passed = "goes on"/' "$7"; printf '[install.declaration]\npath = "%s"\n# put back\n' "$5"; } >"$(dirname "$7")/install-steps-put-back.toml"
	exit 0
fi
folder=$(dirname "$6")
{ cat "$6"; printf '[install.declaration]\npath = "%s"\n# an image: %s/boot.img\n' "$4" "$folder"; } |
	tee "$folder/install.toml" "$folder/install-steps.toml" "$folder/install-steps-left-to-itself.toml" >/dev/null
