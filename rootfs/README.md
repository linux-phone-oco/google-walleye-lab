# rootfs - the Alpine root filesystem written to system_a

`packages`, `pins` (exact versions), `runlevels` and `overlay/` (files laid over the root): the source of the
system_a image of the older install path. Its builder and the procedures that wrote it are out of the lab (item
walleye-lab-cleanup, 2026-12-23; in git history): nothing builds from this folder now. What still reads it:
`tests/host/qrtr-lookup.sh` reads the `qrtr` row of `pins`. The folder goes once that row has another home; what
system_a holds today is not read yet.

The test root of osfact's install is not made here: it has no profile of this lab's own. It is packed from lab-tools' one Alpine
distribution file (`osfact/distributions/alpine/distribution.toml`) plus this lab's `parts/` (core, modem, lab/usb-access) and the
commons' `qcom/modem-userland`, and osfact runs the packages' own install scripts (the messagebus user, `/sbin/init`). Proof:
`tests/host/osfact-alpine-profile.sh`.
