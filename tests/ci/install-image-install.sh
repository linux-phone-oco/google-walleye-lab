#!/bin/sh
# Proof of bin/install-image-install.sh against a stand-in release (file://): it installs the pinned image-install and
# prints its path; a download whose sha256 differs from the release's is refused and kept nowhere; a --version that is
# not the pinned one is refused; a second run keeps the installed program. The real release's text
# (`image-install X.Y.Z`, the asset name image-install-x86_64 and its .sha256 line) is the shape the stand-in copies
# (lab-tools image-install/README.md, "Install a release").
set -eu
here=$(cd "$(dirname "$0")/../.." && pwd)
w=$(mktemp -d); trap 'rm -rf "$w"' EXIT
rel() { # VERSION SAYS: a stand-in release image-install-vVERSION whose program says SAYS
  d="$w/rel/image-install-v$1"; mkdir -p "$d"
  printf '#!/bin/sh\necho "image-install %s"\n' "$2" >"$d/image-install-x86_64"
  (cd "$d" && sha256sum image-install-x86_64 >image-install-x86_64.sha256)
}
run() { v=$1; shift; IMAGE_INSTALL_BASE="file://$w/rel" IMAGE_INSTALL_VERSION=$v IMAGE_INSTALL_DEST="$w/bin" sh "$here/bin/install-image-install.sh" "$@" 2>"$w/err"; }
fail() { echo "FAIL: $1" >&2; cat "$w/err" >&2; exit 1; }
refused() { # NAME VERSION WORDS
  if run "$2" >"$w/out"; then fail "$1: installed"; fi
  grep -q "$3" "$w/err" || fail "$1: did not say '$3'"
}

rel 9.8.7 "9.8.7"
p=$(run 9.8.7) || fail "a good release is not installed"
[ "$p" = "$w/bin/image-install-9.8.7" ] || fail "path printed is '$p'"
[ "$("$p" --version)" = "image-install 9.8.7" ] || fail "the installed program is not the release's"
touch "$p.kept"; [ "$(run 9.8.7)" = "$p" ] || fail "second run"

rel 9.8.6 "9.8.6"; echo "0000000000000000000000000000000000000000000000000000000000000000  image-install-x86_64" >"$w/rel/image-install-v9.8.6/image-install-x86_64.sha256"
refused "wrong sha256" 9.8.6 "does not match the release's checksum"
[ ! -e "$w/bin/image-install-9.8.6" ] || fail "a mismatching download was kept"

rel 9.8.5 "9.8.4"
refused "wrong --version" 9.8.5 "is not image-install 9.8.5"

# `pin` answers the release this installer would install and installs nothing: the number the host tests ask for,
# so none reads the version line as text.
rel 9.8.3 "9.8.3"
[ "$(run 9.8.3 pin)" = 9.8.3 ] || fail "pin with IMAGE_INSTALL_VERSION=9.8.3 did not print 9.8.3"
[ ! -e "$w/bin/image-install-9.8.3" ] || fail "pin installed the release"
own=$(env -u IMAGE_INSTALL_VERSION sh "$here/bin/install-image-install.sh" pin 2>"$w/err") || fail "pin without IMAGE_INSTALL_VERSION"
echo "$own" | grep -Eqx "[0-9]+(\.[0-9]+)+" || fail "the file own pin printed is \"$own\", not one release number"
rc=0; run 9.8.3 other >"$w/out" || rc=$?
[ "$rc" = 2 ] || fail "an unknown argument ended $rc, not 2"
grep -q "takes no argument but pin" "$w/err" || fail "an unknown argument: did not say so"
[ ! -e "$w/bin/image-install-9.8.3" ] || fail "an unknown argument installed the release"
echo "install-image-install: ok"
