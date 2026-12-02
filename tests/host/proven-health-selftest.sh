#!/bin/sh
# walleye-proven-health, run on the lab host: does procedures/proven-1-health-on-the-pixel-2.rs (item walleye-proven-list) walk its steps in the order the item names, and does its verdict follow the health lines?
# Proves, never touching the phone (a dry run and the steps crate's own tests against a stand-in shell):
#   1. the procedure's dry run lists, in this order: the battery, the declared image with UFS off, what to expect, the phone to fastboot, the boot of the image from memory (the library's group), the gadget,
#      the health checks read, the root's own suite read, the verdict, and the way back as the LAST step;
#   2. the verdict is a pure function of the health text (module proven_health of procedures/steps): all pass -> pass; one fail -> fail; a skip or a missing line -> not known yet, never pass;
#   3. the lab's own checks (kernel-from-proven-list, display-boot-clean) run as the one line the phone's shell takes, on this host's sh, and print the lines the verdict reads.
# Prints `pass|fail|skip walleye-proven-health host DETAIL`; exit 0 only on pass. Reads only (a build folder of cargo's, a temp folder).
# Usage: proven-health-selftest.sh
HERE=$(cd "$(dirname "$0")/../.." && pwd)
say() { echo "$1 walleye-proven-health host $2"; [ "$1" = pass ]; exit $?; }
cd "$HERE" || say fail "no repository"
P=procedures/proven-1-health-on-the-pixel-2.rs
[ -f "$P" ] || say fail "$P is not there: the procedure is missing"
command -v cargo >/dev/null && command -v jq >/dev/null && command -v rust-script >/dev/null || say skip "cargo, jq or rust-script not installed: not known yet"
out=$(bin/attended run proven-1-health-on-the-pixel-2 --dry-run 2>&1) || say fail "the dry run failed: $(echo "$out" | tail -n3 | tr '\n' '|')"
last=0
for w in "the battery is good enough" "the image is the declared one" "say what to expect" "take the phone to fastboot" "the phone is ready on proven-1" "the gadget is up" "the health checks are run" "the root's own suite is read" "the verdict is pass" "step [0-9]+: come back to the known good"; do
	n=$(printf '%s\n' "$out" | grep -n -E -m1 "$w" | cut -d: -f1)
	[ -n "$n" ] || say fail "the dry run lists no step '$w'"
	[ "$n" -gt "$last" ] || say fail "the step '$w' is out of order (line $n after line $last)"
	last=$n
done
printf '%s\n' "$out" | grep -E '^ *(step|check) [0-9]+:' | tail -n1 | grep -q "come back to the known good" || say fail "the way back is not the last step of the dry run"
t=$(cargo test --locked --manifest-path procedures/steps/Cargo.toml proven_health 2>&1) || say fail "the steps crate's proven_health tests fail: $(echo "$t" | grep -E 'FAILED|panicked|error' | head -n3 | tr '\n' '|')"
n=$(printf '%s\n' "$t" | sed -n 's/^test result: ok\. \([0-9][0-9]*\) passed.*/\1/p' | head -n1)
[ "${n:-0}" -ge 20 ] || say fail "the proven_health tests ran ${n:-0} tests, want at least 20 (the verdict, the short commands, the walkthroughs, a command not answered)"
say pass "the dry run walks the steps in order with the way back last; $n proven_health tests pass (the verdict, the short commands, the walkthroughs on a stand-in shell, a command not answered kept)"
