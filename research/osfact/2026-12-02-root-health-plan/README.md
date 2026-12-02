# The root health run's plan: osfact 0.26.4's dry run from device.toml, whose ssh check reads the root's own health suite (item walleye-root-health-suite-reports-on-the-phone)

Made 2026-12-02 by walleye-builder with osfact 0.26.4 (lab-tools tag osfact-vVERSION, VERSION as bin/install-osfact.sh pinned it that day), parts of proven/1 (only the plan is read; no phone was touched, nothing run on one).

| File | What it shows |
|---|---|
| dry-run.txt | the lines of `osfact install now --plan install.toml --dry-run` from "enter root:" to the end: the root entered by switch_root, then over ssh the check (waits up to 40 s per try for /var/lib/lpoco-health/latest.jsonl, prints rc-status -a, `rc-service lpoco-health status`, /var/log/lpoco-health-boot.log and latest.jsonl, ends in the report's existence test; tried every second for 300 s), then the way back |

Test: tests/host/osfact-root-health-read.sh reads the check's words; tests/host/osfact-switch-root-plan.sh compares the enter..end lines against this capture (the 2026-12-01-neard-run-plan one holds the neard reads and stays as history).
