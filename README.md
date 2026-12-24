---
what: the bring-up lab of the Google Pixel 2 (walleye, MSM8998) - mainline Linux on it, Android kept as the reference
kept by: walleye coordinator (the lane); records by every role working on walleye
records in: this repository's own base (data/, through ikb); what helps every phone in linux-phone-oco/docs
branches: ROLE/WHAT (keeper/, builder/, research/, coord/), one change each, deleted when landed
project map: linux-phone-oco/docs MAP.md
---

# google-walleye-lab

The Pixel 2's lab: what the phone is (`device.toml`), what is queued, tried and learned about it (its own
base), the procedures a keeper runs on it, and how its root filesystem, kernel and boot images are built.
The tools it runs on are [lab-tools](https://github.com/linux-phone-oco/lab-tools)' `lpoco`; this lab was
made from [device-template](https://github.com/linux-phone-oco/device-template), whose README explains the
conveyor. Start with `AGENTS.md`; ask the base with `tad q phone-stands` and `tad q phone-queue`.

## Map

| folder or file | what it is |
|---|---|
| `device.toml` | the phone as facts: transports, partitions, images (`[images.*]`, by sha256: those something still reads; a retired one stays in git, named by its batch's research row; a proven one says the part it brings up and its root's sum, `unproven_part` and `root_sha256`), kernel, health |
| `boot-chain.toml` | the boot chain's partitions, which a flash must never change |
| `procedures/` | one whole try per file, as one command a keeper runs under a go |
| `tools/` | this lab's own programs (boot images, the tries' plumbing) |
| `build/` | scripts that build the kernel, initramfs and boot images into `~/Projects/walleye-build/` |
| `kernel/` | what the kernel is made of: `topics.toml`, the lists of topics the test kernels are assembled from, the series' records, the config fragments over arm64 defconfig (`walleye.config`, the base every build merges; `walleye-wdt.config`, the watchdog images' dynamic debug) |
| `dt/` | device-tree sources; moving to kernel branches |
| `rootfs/` | the version pins left of the older Alpine root (`tests/host/qrtr-lookup.sh` reads one); the test root of today is packed by osfact from `parts/` |
| `parts/` | osfact parts of this phone (`core`, `modem`, `nfc`, `ufs`, `lab/usb-access`, `lab/health`; the console font is the commons part `console/readable`): what one piece of an image needs, named by path; device.toml's `[[composition]]` names the proven ones with their runs, `osfact pack now --with` any other |
| `provision/` | what a freshly flashed phone is given |
| `tests/` | checks by where they run: CI, the lab machine, the phone (a proven image's shell check lives while its image is declared); and the phone's reports |
| `research/` | the material behind research rows, `research/ABOUT/DATE/` |
| `data/`, `queries/`, `records/`, `tables.toml`, `idealkb.toml`, `devicebase.toml` | the base: its rows, its named queries and records, its schema and pins |
| `docs/` | composed pages (`ikb compose`), for people |
| `bin/` | the base's small install and check scripts |
| `LICENSES/` | the licence texts of others' work kept here |

Never at the top: run logs, worktrees, copies of other repositories. Each folder's README says what belongs in it.

## Licence

[0BSD](LICENSE).
