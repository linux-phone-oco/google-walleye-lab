#!/bin/sh
# walleye-dtb-crossover-reverse, run on the lab host: does each reverse group take exactly its own differences of the panel-series dtb over the known-good dtb?
# (item walleye-display-dsi-reverse-bisect-images; research walleye-display-dsi-whole-tree-dtb-diff, whose captured diff the groups are checked against)
# Usage: dtb-crossover-reverse.sh BASE.dtb DONOR.dtb. BASE is the panel series' dtb (3c5af651), DONOR the known-good dtb (c6d840a7); the reverse groups are laid over DONOR.
# Each group build/dtb-crossover/rN-*.dtsi is laid over DONOR with walleye-dtb-crossover, twice equal; every dtb is compared by meaning as the research did (dtc -I dtb -O dts -s, labels stripped, build/dts-norm.awk, sorted).
# Per group: the lines it changes against DONOR are all in the research's captured whole-tree.norm.diff (the lines only DONOR has, the lines only BASE has), at least one, and none of its own;
# groups 1 to 5 change no line in common (6 is inside 3: the fuel gauge's power-supplies cell goes with its node); over all groups every line of the captured difference is changed but the mmcc clocks list
# (renumbered phandles of the same three phys in the same order, equal by meaning: the research's own reading, no value to set). Prints `pass|fail|skip walleye-dtb-crossover-reverse DETAIL`; exit 0 only on pass.
HERE=$(cd "$(dirname "$0")" && pwd); LAB=$HERE/../..
say() { echo "$1 walleye-dtb-crossover-reverse $2"; [ "$1" = pass ]; exit $?; }
for c in dtc gawk sort comm diff cmp sed grep fdtget; do command -v "$c" >/dev/null || say skip "$c not installed: not known yet"; done
BASE=${1:-}; DONOR=${2:-}
[ -n "$BASE" ] && [ -n "$DONOR" ] || say fail "usage: dtb-crossover-reverse.sh BASE.dtb DONOR.dtb"
[ -r "$BASE" ] || say skip "no file at $BASE: not known yet"
[ -r "$DONOR" ] || say skip "no file at $DONOR: not known yet"
CAP=$LAB/research/walleye-display-dsi-whole-tree-dtb-diff/2026-11-30/whole-tree.norm.diff
[ -r "$CAP" ] || say fail "the captured diff $CAP is missing"
GROUPS_DIR=${REVERSE_GROUPS_DIR:-$LAB/build/dtb-crossover}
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
symbols() { # DTB -> "name path" lines of __symbols__, sorted
  dtc -I dtb -O dts -s "$1" 2>/dev/null | sed -n '/^\t__symbols__ {/,/^\t};/p' | sed -n 's/^[[:space:]]*\([A-Za-z0-9_]*\) = "\(.*\)";$/\1 \2/p' | LC_ALL=C sort
}
dead_symbols() { # DTB -> the __symbols__ paths of DTB that name no node
  dtc -I dtb -O dts -s "$1" 2>/dev/null | sed -n '/^\t__symbols__ {/,/^\t};/p' | grep -oE '"/[^"]*"' | tr -d '"' | sort -u | while read -r p; do
    fdtget -p "$1" "$p" >/dev/null 2>&1 || echo "$p"
  done
}
norm "$DONOR" > "$T/good.n" || say fail "cannot read $DONOR"
norm "$BASE" > "$T/base.n" || say fail "cannot read $BASE"
symbols "$DONOR" > "$T/donor.sym"; symbols "$BASE" > "$T/base.sym"
# the groups are exactly r1..r6 and each changes the number of captured lines this build recorded (README of the research, table)
expected_files="r1 r2 r3 r4 r5 r6"; found_files=$(for g in "$GROUPS_DIR"/r?-*.dtsi; do basename "$g" | cut -c1-2; done | tr "\n" " " | sed "s/ $//")
[ "$found_files" = "$expected_files" ] || say fail "the reverse groups are [$found_files], not [$expected_files]"
diff "$T/good.n" "$T/base.n" | grep '^[<>]' | sort > "$T/d0"
grep '^[<>]' "$CAP" | sort > "$T/cap"
cmp -s "$T/d0" "$T/cap" || say fail "the donor against the base differs from the research's captured diff: these are not the dtbs it read"
: > "$T/changed.all"
for g in "$GROUPS_DIR"/r?-*.dtsi; do
  n=$(basename "$g" .dtsi)
  tool --base "$DONOR" --group "$g" --out "$T/$n.1.dtb" || say fail "$n: the tool failed"
  tool --base "$DONOR" --group "$g" --out "$T/$n.2.dtb" || say fail "$n: the tool failed on the second run"
  cmp -s "$T/$n.1.dtb" "$T/$n.2.dtb" || say fail "$n: two runs differ"
  norm "$T/$n.1.dtb" > "$T/$n.n" || say fail "$n: the dtb does not decompile"
  diff "$T/good.n" "$T/$n.n" | grep '^[<>]' | sort > "$T/$n.changed"
  [ -s "$T/$n.changed" ] || say fail "$n: changes none of the donor's lines"
  case $n in r1*) want=25;; r2*) want=6;; r3*) want=56;; r4*) want=29;; r5*) want=2;; r6*) want=1;; esac
  [ "$(wc -l < "$T/$n.changed")" -eq "$want" ] || say fail "$n: changes $(wc -l < "$T/$n.changed") lines, this build recorded $want"
  comm -13 "$T/cap" "$T/$n.changed" > "$T/$n.extra"
  [ -s "$T/$n.extra" ] && say fail "$n: changes a line the captured difference does not name: $(head -1 "$T/$n.extra")"
  # a symbol of __symbols__ naming a node that is gone would fail the bootloader's merge of the phone's own dtbo (seen: UFS-off gate, FDT_ERR_NOTFOUND)
  dead=$(dead_symbols "$T/$n.1.dtb"); [ -z "$dead" ] || say fail "$n: __symbols__ names a node that is gone: $dead"
  # a symbol a group changes against DONOR takes the BASE's value, or goes when BASE has none (a symbol on the wrong existing node would pass the dead-symbol check)
  symbols "$T/$n.1.dtb" > "$T/$n.sym"; comm -13 "$T/donor.sym" "$T/$n.sym" | grep -v '^\(r4\|s1\)_' > "$T/$n.symnew" || true
  while read -r sname spath; do
    [ -n "$sname" ] || continue
    [ "$(grep "^$sname " "$T/base.sym" | cut -d' ' -f2)" = "$spath" ] || say fail "$n: symbol $sname names $spath, which the base does not have"
  done < "$T/$n.symnew"
  comm -23 "$T/donor.sym" "$T/$n.sym" | while read -r sname spath; do
    ! grep -q "^$sname " "$T/$n.sym" && grep -q "^$sname " "$T/base.sym" && echo "$sname"
  done > "$T/$n.symlost"; [ -s "$T/$n.symlost" ] && say fail "$n: drops symbol $(head -1 "$T/$n.symlost"), which the base has"
  cat "$T/$n.changed" >> "$T/changed.all"
  echo "$n: changes $(wc -l < "$T/$n.changed") of the $(wc -l < "$T/d0") differences, sha256 $(sha256sum "$T/$n.1.dtb" | cut -d' ' -f1)" >&2
done
# each of groups 1 to 5 has a scope of its own; group 6's one line is inside group 3's
for a in "$T"/r?-*.changed; do
  for b in "$T"/r?-*.changed; do
    [ "$a" \< "$b" ] || continue
    comm -12 "$a" "$b" > "$T/overlap"
    case "$(basename "$a")$(basename "$b")" in
      r3-*r6-*) [ "$(comm -23 "$b" "$a" | grep -c .)" -eq 0 ] || say fail "group 6 changes a line group 3 does not: $(comm -23 "$b" "$a" | head -1)" ;;
      *) [ -s "$T/overlap" ] && say fail "$(basename "$a" .changed) and $(basename "$b" .changed) both change: $(head -1 "$T/overlap")" ;;
    esac
  done
done
sort -u "$T/changed.all" > "$T/changed.u"
comm -23 "$T/cap" "$T/changed.u" | grep -v 'clock-controller@c8c0000 clocks = <RAW' > "$T/left" || true
[ -s "$T/left" ] && say fail "no group changes: $(head -1 "$T/left")"
# the one difference the normaliser cannot see, __symbols__: s1 laid over BASE names a stub (under /vendor-overlay-stubs) by mdss_dsi0, as DONOR does, and changes no property by meaning
s1=$GROUPS_DIR/s1-dsi-symbol-stub.dtsi
[ -r "$s1" ] || say fail "$s1 is missing"
tool --base "$BASE" --group "$s1" --out "$T/s1.dtb" || say fail "s1: the tool failed"
sym=$(fdtget "$T/s1.dtb" /__symbols__ mdss_dsi0 2>/dev/null) || say fail "s1: no mdss_dsi0 symbol"
case "$sym" in /vendor-overlay-stubs/*) ;; *) say fail "s1: mdss_dsi0 names $sym, not a stub" ;; esac
dsym=$(fdtget "$DONOR" /__symbols__ mdss_dsi0 2>/dev/null); base_sym=$(fdtget "$BASE" /__symbols__ mdss_dsi0 2>/dev/null)
case "$dsym" in /vendor-overlay-stubs/*) ;; *) say fail "the donor's mdss_dsi0 names $dsym, not a stub: s1 would not make the base as the donor has it" ;; esac
case "$base_sym" in /vendor-overlay-stubs/*) say fail "the base's mdss_dsi0 already names a stub: s1 changes nothing" ;; esac
norm "$T/s1.dtb" > "$T/s1.n" || say fail "s1 does not decompile"
cmp -s "$T/s1.n" "$T/base.n" || say fail "s1 changes a property by meaning: $(diff "$T/base.n" "$T/s1.n" | head -1)"
[ -z "$(dead_symbols "$T/s1.dtb")" ] || say fail "s1: __symbols__ names a node that is gone"
echo "s1-dsi-symbol-stub: mdss_dsi0 names $sym (the base's: $base_sym), sha256 $(sha256sum "$T/s1.dtb" | cut -d' ' -f1)" >&2
say pass "six reverse groups, each changes only lines of the captured difference and none of another group's, none leaves a symbol naming a gone node; together every captured difference but the mmcc clocks renumbering; s1 names a stub by mdss_dsi0 and changes no property"
