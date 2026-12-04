# The lease image's init (item walleye-ram-boot-held-by-a-host-lease)

`init` is `build/initramfs-osfact-display/init` with its watchdog petter changed and nothing else
(`procedures/steps/src/reboot_hold.rs`, `the_lease_init_is_the_composed_init_but_for_its_petter`): the subshell
that petted 90 times and restarted the phone is one line that runs `/bin/walleye-petter` (tools/walleye-petter,
built static by `build/build-petter-bin.sh`) with the image's bounds, and restarts the phone itself if the petter
ends without doing so. The other files of the ramdisk are the composed images' own
(`build/initramfs-osfact-display/`): no copy is kept here.

The bounds on the line are the image's: device.toml's `[images.NAME] self_reboot_window` is its `--window`, and
`[install.lease.NAME]` is the lease it reads (same test file). What the line says is asked of the petter itself
(`walleye_petter::cli::line`), never read from the flags as text.

First image: `[images.proven-4-lease]`, research/walleye-bootimage/2026-12-04-proven-4-lease.
