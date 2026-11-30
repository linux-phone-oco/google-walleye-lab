# rootfs - the Alpine root filesystem written to system_a

`packages`, `pins` (exact versions), `runlevels` and `overlay/` (files laid over the root). Built by
`tools/walleye-rootfs` into an image a keeper writes: the system_a image of the older install path.

The test root of osfact's install is not made here: it has no profile of this lab's own. It is packed from lab-tools' one Alpine
distribution file (`osfact/distributions/alpine/distribution.toml`) plus this lab's `parts/` (core, modem, lab/usb-access) and the
commons' `qcom/modem-userland`, and osfact runs the packages' own install scripts (the messagebus user, `/sbin/init`). Proof:
`tests/host/osfact-alpine-profile.sh`.
