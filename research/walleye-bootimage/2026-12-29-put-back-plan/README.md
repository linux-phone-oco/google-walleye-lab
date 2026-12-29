# The promote's write pack again, with the battery line, and its put-back plan (2026-12-29, b-w-p14, no phone)

Pack: `~/Projects/walleye-build/debian-root/self-start/4154af8ff156`, made with `walleye-debian-root --plans-again` from
`self-start/436425bde934` (proven/10's write pack; left as it was). The same boot.img, ramdisk, rootfs.img and root.tar.gz;
the write declaration of this lab's device.toml now, which asks the battery (`getvar battery-voltage`, at least 3700 mV);
the write plan and the put-back plan made by image-install 0.9.0, whose sum `planned-by` holds: the folder's name covers it,
so a new pin makes a new folder.

Files here, copied from the pack:

- `install-steps.toml`, `dry-run.txt`: the write plan and its dry run.
- `install-steps-put-back.toml`, `dry-run-put-back.txt`: the put-back plan (`image-install plan now --put-back`) and its dry
  run. The plan differs from the write plan only in `[install.battery] not_passed = "goes on"` and its values' sum; the
  dry run only in the battery's line.
- `plan-device.toml.txt`, `SHA256SUMS.txt`, `NOTE.txt`, `planned-by.txt`: the pack's declaration, sums, note and planner.

Sums (sha256): install-steps.toml b0451e9e73a284ad1283295b45845b2c0087931f1947460062d42d4edff7250f;
install-steps-put-back.toml a8ac32442c5a4a73388886c41f59749ea2797d674e98e2de796885c25ede563c;
dry-run.txt 0a1630328668d43dd36ffe000b687237c74e5c16ef0833f74813ec590611c0ef;
dry-run-put-back.txt 1d32ccb803fce539844c3e02b812ff82d990c99c19b876a48071a0e47dbd7296.

Read: `walleye-proven-image --write-pack PACK --lab . --strict`: 1 check, pass. `way-back-dry-runs` from the lab: the slot
fall-back pass, the promote's put-back pass.
