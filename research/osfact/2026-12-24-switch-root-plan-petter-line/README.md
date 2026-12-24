# The switch-root plan's dry run after the watchdog's lines

tests/host/osfact-switch-root-plan.sh on the lab host, 2026-12-24, no phone: osfact 0.61.2, image-install 0.1.0, lab-tools at tag
osfact-v0.61.2, IMAGE=proven-4-lease with its built files. Run on a copy of the lab with ONE line of device.toml removed,
`[images.proven-4-lease] root_sha256`: since layout W3 declares it, the test's own pack (with nfc and modem added) is refused for
its other sum, on main too. `dry-run.txt` is the run's output, whole; `against-the-capture-before.diff` is what changed against
research/osfact/2026-12-24-switch-root-plan-two-bases: the receiver line (before "enter root:", which the test does not compare)
and the check line, besides that run's own paths and sums.
