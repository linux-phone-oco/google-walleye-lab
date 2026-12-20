# Which osfact release each live line named (2026-12-20, item walleye-live-comments-name-no-tool-version)

Made 2026-12-20 by walleye-builder. Nothing was run on a phone.

| File | What it shows |
|---|---|
| lines-on-main-2716f2e7.txt | every line of a live file (one git does not mark rhizoid-records) that named an osfact release on main at 2716f2e7, whole, as `FILE:LINE: text` - the places tools/walleye-version-words refuses in that tree with an empty allowed table, each line as that tree holds it (tests/ci/install-osfact.sh's made-up 9.8.x left out) |

57 lines in 15 files. Since this change 51 of them name no release: a comment says what osfact does and which lab-tools
change brought it. Six stay, allowed by tests/host/version-words-allowed.toml: the floor tests/host/proven-N-image.sh hold
as code (the pin at least 0.26.4) and its comment. The pin stays in one place, bin/install-osfact.sh, moved by rhizoid's
bump alone.

What the reworded lines said, in short (each whole in the file above):

| Place | Release it named |
|---|---|
| tests/host/osfact-alpine-profile.sh | OSFACT 0.18.1, LAB_TOOLS at tag osfact-v0.18.1; the part schema read at 0.31.0 |
| tests/host/osfact-health-in-root.sh | OSFACT 0.26.4 (the first with the commons part health/suite) |
| tests/host/osfact-root-health-read.sh | OSFACT 0.26.4 or later |
| tests/host/osfact-switch-root-plan.sh | OSFACT 0.10.0 or later, LAB_TOOLS at tag osfact-v0.18.1; the plan captured on 0.7.2, the shape 0.8.0 reads |
| tests/host/osfact-pack-env.sh | what pack takes since 0.14.1; a parts/ README.md skipped since 0.16.1; [[composition]] read since 0.31.0 |
| tests/host/proven-parts-one-list.sh | OSFACT 0.31.0 or newer (the first that reads [[composition]]) |
| tests/host/osfact-install-from-android.sh | captured with 0.12.0, checked with 0.18.1 (now research/osfact/2026-11-30-install-from-android/checked-with.txt) |
| device.toml [images.touch-composed] | packed by 0.18.1 |
| device.toml [images.proven-1] | root packed by 0.26.4, the last repack with parts at tag osfact-v0.30.1 |
| device.toml [images.proven-2] | 0.26.4 with parts at osfact-v0.30.1, then at osfact-v0.30.2, then 0.31.0 with parts at osfact-v0.31.0 |
| device.toml [images.proven-3], [images.proven-4] | 0.31.0, parts at osfact-v0.31.0 |
| device.toml, the osfact display-and-NFC image | 0.4.1 |
| device.toml [install] and its tables | `after` read since 0.10.0 (0.9.0 refused it); switch_root since 0.8.0; from_android since 0.12.0; [install.android] since 0.40.0; the start step and the partition root since 0.41.0 |
| procedures/steps/src/slot_fallback.rs, tools/walleye-proven-image/src/steps.rs | the dry runs and the plan they hold were printed by 0.41.2 and packed by 0.41.0 |

tests/host/osfact-install-from-android.sh's one line of code that demanded a release now reads it from its capture's
checked-with.txt (the line the test held on main, moved, not changed: making the test follow the pin is item
walleye-osfact-install-from-android-test-follows-the-pin; on the pin 0.42.0 the dry run's wording differs from the capture
in two lines, seen 2026-12-20).
