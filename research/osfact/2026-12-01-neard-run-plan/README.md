# The neard run's plan: osfact 0.18.1's pack and dry run from device.toml, whose ssh check now reads nfc0, neard and a bounded nfctool poll (item walleye-nfc-neard-procedure)

Made 2026-12-01 by walleye-builder with osfact 0.18.1 (lab-tools osfact-v0.18.1), parts of the osfact display-and-NFC build (only the plan is read; no phone was touched, nothing run on one).

| File | What it shows |
|---|---|
| dry-run.txt | `osfact install now --plan install.toml --dry-run`: `fastboot boot` of the osfact image from RAM, the root pushed to port 9001 and entered by switch_root, then over ssh the check: the services read of 2026-11-30, then `ls -l /sys/class/nfc/nfc0` (nfc-present), `rc-service neard status`, `nfctool -l`, `timeout 15 nfctool -d nfc0 -p`, ending in `true`; then the way back (after = "way-back") |
| install.toml | the plan `osfact pack now` wrote |

Why `timeout 15`: nfctool's `-p` starts polling and runs its main loop until a target is found or it is signalled (neard tools/nfctool/main.c: nfctool_start_poll, then nfctool_main_loop_start; nfctool_poll_cb quits on targets found), so in a lab with no tag an unbounded poll never ends (research walleye-nfc-poll-no-tag-run: the known answer is "no target"). SIGTERM ends it cleanly (sig_term calls nfctool_quit).
Test: tests/host/osfact-neard-run.sh. tests/host/osfact-switch-root-plan.sh compares the enter..end lines against this capture (the 2026-11-30-after-way-back one lacks the NFC reads and stays as history).

Not measured: that neard starts on the phone, that nfc0 is there in the osfact image's kernel, and what the poll prints: NOT KNOWN YET - one keeper run of `osfact install now` with this plan reads it.
