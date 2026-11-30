# rootfs - the Alpine root filesystem written to system_a

`packages`, `pins` (exact versions), `runlevels` and `overlay/` (files laid over the root). Built by
`tools/walleye-rootfs` into an image a keeper writes.

`osfact-alpine.toml` is walleye's own osfact distro profile of the Alpine test root (packages, the services it enables as runlevel
links, the usb0 network); `tests/host/osfact-alpine-profile.sh` packs it twice and checks every link. Not what `tools/walleye-rootfs`
builds from `packages`/`runlevels` above (the system_a image of the older install path).
