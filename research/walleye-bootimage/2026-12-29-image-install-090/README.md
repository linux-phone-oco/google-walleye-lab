What image-install 0.9.0 (the pin of `bin/install-image-install.sh`) wrote and printed of the same inputs as the
captures of 2026-12-29-image-install-080. Captured 2026-12-29 on the lab machine; no phone was asked.

- `install-steps.toml`, `install-steps-left-to-itself.toml`, `proven-5-install-steps.toml`, `debian-6-install-steps.toml`:
  `image-install plan now` of the lab's device.toml over the kept packs of proven-4-lease (the files of
  `proven-4-lease/pack/plans-b4fcf874af00`, the slot fall-back's), proven-5 and debian-6 (`debian-root/root/11679622fff7`),
  each set made of links to the pack's files in a scratch folder, its path then written as the pack's.
- `write-plan-device.toml.txt`: the captures' of 0.8.0, unchanged (`[install]` did not move); `write-install-steps.toml`:
  the plan of the first write made from it over `debian-root/self-start/f6860ef2c2fa`.
- `*dry-run*.txt`: `WALLEYE_SERIAL=dryrun image-install run now --plan FILE --dry-run` of each.

The plans and dry runs name the lab's main clone where the captures were made in a worktree: that one path is
rewritten, nothing else.

Against the captures of 0.8.0: each plan differs in its `#:schema` line's release alone, and no dry run differs but by
the folder its declaration or its pack's plans lie in. What 0.9.0 adds is the put-back plan (`plan now --put-back`, its
`[install.battery] not_passed = "goes on"`), which none of these is.
