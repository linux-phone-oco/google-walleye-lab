# rootfs - the version pins left of the older Alpine root

`pins` (exact versions, each download with its sha256) is what is left of the sources of the older Alpine root for system_a.
Its builder, the procedures that wrote it and then `packages`, `runlevels` and `overlay/`, which nothing read any more, are
out of the lab (item walleye-lab-cleanup, 2026-12-23; in git history). What still reads this folder:
`tests/host/qrtr-lookup.sh` reads the `qrtr` row of `pins`. The folder goes once that row has another home. system_a no
longer holds that root: the composed root was written to it and read back equal in run 38 (research
step-2-run-38-root-boots).

The test root of osfact's install is not made here: it has no profile of this lab's own. It is packed from lab-tools' one Alpine
distribution file (`osfact/distributions/alpine/distribution.toml`) plus this lab's `parts/` (core, modem, lab/usb-access) and the
commons' `qcom/modem-userland`, and osfact runs the packages' own install scripts (the messagebus user, `/sbin/init`). Proof:
`tests/host/osfact-alpine-profile.sh`.
