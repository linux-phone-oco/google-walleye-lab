# Sourced by charger-online-selftest.sh and battery-capacity-selftest.sh: supply_root CAP ROOT makes ROOT/sys/class/power_supply from a
# power-supply-facts .cap of tests/fixtures/phone-text (text a phone printed: per supply a `== NAME` line, then KEY=VALUE lines) - a folder per
# supply and a file per key the phone could read; a key whose value is cat's "can't open" (the file was not there on the phone) gets no file.
# health_words FILE writes the two words of the suite's lib.sh the checks use (say, check: lab-tools health/suite/lib.sh), a stand-in for CI.
supply_root() {
	mkdir -p "$2/sys/class/power_supply"
	grep -v '^#' "$1" | while IFS= read -r l; do
		case "$l" in
		"== "*) d="$2/sys/class/power_supply/${l#== }"; mkdir -p "$d" ;;
		*"=cat: can't open"*) ;;
		*=*) printf '%s\n' "${l#*=}" > "$d/${l%%=*}" ;;
		esac
	done
}
health_words() {
	printf '%s\n' 'say() { printf "%s %s %s %s\n" "$3" "$1" "$2" "$4"; }' 'check() { if [ "$3" = true ]; then say "$1" "$2" pass "$4"; else say "$1" "$2" fail "$4"; fi; }' > "$1"
}
