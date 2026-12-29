What image-install 0.8.0 (the pin of `bin/image-install-version`) wrote and printed, once device.toml declares
`[install.battery] variable = "battery-voltage"`. Captured 2026-12-29 on the lab machine; no phone was asked.

- `install-steps.toml`, `install-steps-left-to-itself.toml`, `proven-5-install-steps.toml`, `debian-6-install-steps.toml`:
  `image-install plan now` of the lab's device.toml over the kept packs of proven-4-lease, proven-5 and debian-6, each
  set made of links to the pack's files in a scratch folder, its path then written as the pack's (the folder of
  2026-12-28-slot-rules-dry-run says how). Nothing was written into a pack.
- `write-plan-device.toml.txt`: the plan's declaration `walleye-debian-root` makes of device.toml now, with
  `[install.battery]` and `[health] battery_floor_mv`; `write-install-steps.toml`: the plan of the first write made
  from it over `debian-root/self-start/f6860ef2c2fa`.
- `*dry-run*.txt`: `WALLEYE_SERIAL=dryrun image-install run now --plan FILE --dry-run` of each.

The plans and dry runs name the lab's main clone, `/home/mll/Projects/linux-phone-oco/google-walleye-lab`, where the
captures were made in a worktree: that one path is rewritten, nothing else.

Against the captures before them: each plan gained `[install.battery] variable, floor_mv = 3700`, each dry run one
line, line 2 (`fastboot -s $WALLEYE_SERIAL getvar battery-voltage`, at least 3700 mV). Against the captures of 0.4.0
(2026-12-28-slot-rules-dry-run) the left-to-itself dry run also words line 1 and the write of the root differently: releases between the two.
