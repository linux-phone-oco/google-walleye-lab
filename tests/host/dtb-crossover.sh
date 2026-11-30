#!/bin/sh
# walleye-dtb-crossover-groups, run on the lab host: does each crossover group lay exactly its own differences of the known-good dtb over the panel-series dtb?
# (item walleye-display-dsi-crossover-bisect-images; research walleye-display-dsi-whole-tree-dtb-diff, whose captured diff the groups are checked against)
# Usage: dtb-crossover.sh BASE.dtb DONOR.dtb. BASE is the panel series' dtb (3c5af651), DONOR the known-good dtb (c6d840a7, appended in the xdtb image).
# Each group of build/dtb-crossover is laid over BASE with walleye-dtb-crossover (the tool of tools/walleye-dtb-crossover, WALLEYE_DTB_CROSSOVER or cargo run), twice equal; every dtb is
# compared by meaning as the research did (dtc -I dtb -O dts -s, labels stripped, build/dts-norm.awk, sorted). Per group:
#   - the lines the group removes from the base-against-donor difference are all in the research's captured whole-tree.norm.diff, and are at least one;
#   - the group adds no difference of its own (but the fuel gauge's power-supplies cell, a raw phandle number the normaliser cannot name, which must be the charger's phandle);
# and over all groups every line of the captured difference is removed by some group, but the mmcc clocks list (renumbered phandles, equal by meaning: the research's own reading).
# Prints `pass|fail|skip walleye-dtb-crossover DETAIL`; exit 0 only on pass. A `skip` is not a pass.
HERE=$(cd "$(dirname "$0")" && pwd); LAB=$HERE/../..
say() { echo "$1 walleye-dtb-crossover $2"; [ "$1" = pass ]; exit $?; }
for c in dtc gawk sort comm diff cmp sed grep; do command -v "$c" >/dev/null || say skip "$c not installed: not known yet"; done
BASE=${1:-}; DONOR=${2:-}
[ -n "$BASE" ] && [ -n "$DONOR" ] || say fail "usage: dtb-crossover.sh BASE.dtb DONOR.dtb"
[ -r "$BASE" ] || say skip "no file at $BASE: not known yet"
[ -r "$DONOR" ] || say skip "no file at $DONOR: not known yet"
CAP=$LAB/research/walleye-display-dsi-whole-tree-dtb-diff/2026-11-30/whole-tree.norm.diff
[ -r "$CAP" ] || say fail "the captured diff $CAP is missing"
T=$(mktemp -d) || say skip "no temp dir"; trap 'rm -rf "$T"' EXIT
tool() {
  if [ -n "${WALLEYE_DTB_CROSSOVER:-}" ]; then "$WALLEYE_DTB_CROSSOVER" "$@"
  else cargo run --locked -q --manifest-path "$LAB/tools/walleye-dtb-crossover/Cargo.toml" -- "$@"; fi
}
norm() { # DTB -> sorted normalised lines
  dtc -I dtb -O dts -s "$1" > "$T/raw.dts" 2>/dev/null || return 1
  sed -E 's/^([[:space:]]*)([A-Za-z0-9_]+: )+/\1/' "$T/raw.dts" > "$T/n.dts" || return 1
  gawk -f "$LAB/build/dts-norm.awk" "$T/n.dts" "$T/n.dts" | LC_ALL=C sort
}
norm "$DONOR" > "$T/good.n" || say fail "cannot read $DONOR"
norm "$BASE" > "$T/base.n" || say fail "cannot read $BASE"
diff "$T/good.n" "$T/base.n" | grep '^[<>]' | sort > "$T/d0"
grep '^[<>]' "$CAP" | sort > "$T/cap"
cmp -s "$T/d0" "$T/cap" || say fail "the base against the donor differs from the research's captured diff: these are not the dtbs it read"
: > "$T/removed.all"
for g in "$LAB"/build/dtb-crossover/g?-*.dtsi; do
  n=$(basename "$g" .dtsi)
  tool --base "$BASE" --group "$g" --out "$T/$n.1.dtb" || say fail "$n: the tool failed"
  tool --base "$BASE" --group "$g" --out "$T/$n.2.dtb" || say fail "$n: the tool failed on the second run"
  cmp -s "$T/$n.1.dtb" "$T/$n.2.dtb" || say fail "$n: two runs differ"
  norm "$T/$n.1.dtb" > "$T/$n.n" || say fail "$n: the dtb does not decompile"
  diff "$T/good.n" "$T/$n.n" | grep '^[<>]' | sort > "$T/$n.d"
  comm -23 "$T/d0" "$T/$n.d" > "$T/$n.removed"
  comm -13 "$T/d0" "$T/$n.d" | grep -v 'fuel-gauge@4000 power-supplies = <0x' > "$T/$n.extra" || true
  [ -s "$T/$n.removed" ] || say fail "$n: removes none of the differences"
  [ -s "$T/$n.extra" ] && say fail "$n: adds a difference of its own: $(head -1 "$T/$n.extra")"
  cat "$T/$n.removed" >> "$T/removed.all"
  echo "$n: removes $(wc -l < "$T/$n.removed") of the $(wc -l < "$T/d0") differences, sha256 $(sha256sum "$T/$n.1.dtb" | cut -d' ' -f1)" >&2
done
# each group has a scope of its own: no two groups remove the same line, but groups 2 and 3, which share the rails l6 and l28 (group 3's supplies need them)
for a in "$T"/g?-*.removed; do
  for b in "$T"/g?-*.removed; do
    [ "$a" \< "$b" ] || continue
    comm -12 "$a" "$b" > "$T/overlap"
    case "$(basename "$a")$(basename "$b")" in
      g2-*g3-*) grep -v -e 'regulators-0/l6 regulator-m' -e 'regulators-0/l28 regulator-m' "$T/overlap" > "$T/overlap.x" || true; mv "$T/overlap.x" "$T/overlap"
        [ "$(grep -c . "$T/overlap")" -eq 0 ] || say fail "groups 2 and 3 share more than the rails' voltages: $(head -1 "$T/overlap")" ;;
      *) [ -s "$T/overlap" ] && say fail "$(basename "$a" .removed) and $(basename "$b" .removed) both remove: $(head -1 "$T/overlap")" ;;
    esac
  done
done
sort -u "$T/removed.all" > "$T/removed.u"
comm -23 "$T/cap" "$T/removed.u" | grep -v -e 'clock-controller@c8c0000 clocks = <RAW' -e 'fuel-gauge@4000 power-supplies = <0x' > "$T/left" || true
[ -s "$T/left" ] && say fail "no group removes: $(head -1 "$T/left")"
# the one raw cell the normaliser cannot name: the fuel gauge's power-supplies of group 3 is the charger's phandle
g3=$(ls "$T"/g3-*.1.dtb)
dtc -I dtb -O dts -s "$g3" 2>/dev/null > "$T/g3.dts" || say fail "g3 does not decompile"
cell=$(grep -A8 'fuel-gauge@4000 {' "$T/g3.dts" | sed -n 's/.*power-supplies = <\(0x[0-9a-f]*\)>;.*/\1/p')
chg=$(grep -A12 'charger@1000 {' "$T/g3.dts" | sed -n 's/.*phandle = <\(0x[0-9a-f]*\)>;.*/\1/p' | head -1)
[ -n "$cell" ] && [ "$cell" = "$chg" ] || say fail "g3: the fuel gauge's power-supplies ($cell) is not the charger's phandle ($chg)"
say pass "five groups, each removes only its own differences and adds none; together every captured difference but the mmcc clocks renumbering"
