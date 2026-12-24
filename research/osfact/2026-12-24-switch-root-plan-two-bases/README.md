# The switch-root plan's dry run after [install.root] serves two bases

tests/host/osfact-switch-root-plan.sh on the lab host, 2026-12-24, no phone: osfact 0.61.2, image-install 0.1.0, lab-tools at tag
osfact-v0.61.2, IMAGE=proven-4-lease with the built files of proven-4-lease. `dry-run.txt` is the run's own output, whole;
`against-the-capture-before.diff` is what changed against research/osfact/2026-12-24-switch-root-plan: the tmpfs the root unpacks into
(400 -> 1024 MiB) and the check line (it asks rc-status on the OpenRC root and the journal under systemd). The boot image's and the
root's sha256 and the output folder in it are that run's own.
