#!/bin/sh
# Installs image-install from its pinned release (linux-phone-oco/lab-tools, tag image-install-vVERSION), never the host's own binary:
# the asset for this machine, checked against the release's own sha256 and against --version before it is kept. Prints
# the program's path (one line); `pin` prints the pinned number instead. The version line below is the one rhizoid's edge bumps. Place by environment.
set -eu
version="${IMAGE_INSTALL_VERSION:-0.1.0}"
# `pin` answers that number and installs nothing: who needs the pinned release asks here, never reads the line as text.
case "${1:-}" in pin) echo "$version"; exit 0 ;; "") ;; *) echo "install-image-install: takes no argument but pin" >&2; exit 2 ;; esac
[ "$(uname -m)" = x86_64 ] || { echo "install-image-install: no image-install release asset for $(uname -m)" >&2; exit 1; }
name="image-install-x86_64"
base="${IMAGE_INSTALL_BASE:-https://github.com/linux-phone-oco/lab-tools/releases/download}/image-install-v$version"
dest="${IMAGE_INSTALL_DEST:-${XDG_DATA_HOME:-$HOME/.local/share}/walleye-lab/bin}"; prog="$dest/image-install-$version"
if [ ! -x "$prog" ]; then
	work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
	curl -fsSL -o "$work/$name" "$base/$name" >&2
	curl -fsSL -o "$work/$name.sha256" "$base/$name.sha256" >&2
	want=$(cut -d' ' -f1 "$work/$name.sha256"); have=$(sha256sum "$work/$name" | cut -d' ' -f1)
	[ -n "$want" ] && [ "$want" = "$have" ] || { echo "install-image-install: the download does not match the release's checksum" >&2; exit 1; }
	chmod 755 "$work/$name"
	[ "$("$work/$name" --version)" = "image-install $version" ] || { echo "install-image-install: the download is not image-install $version" >&2; exit 1; }
	mkdir -p "$dest" && install -m 755 "$work/$name" "$prog"
fi
echo "$prog"
