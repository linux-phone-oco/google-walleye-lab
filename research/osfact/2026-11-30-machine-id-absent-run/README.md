Run 2026-11-30 by walleye-keeper (run 14), osfact 0.17.0 packed from lab-tools tag osfact-v0.17.0 (via tests/host/osfact-alpine-profile.sh, which passed: two packs equal, root.tar.gz 4add3a52, no /etc/machine-id, messagebus user in). Booted once from RAM (nothing flashed), the plan's own way back; adb device after.

| File | What it shows |
|---|---|
| install-run.log | the declared services check at 78 s: dbus, rmtfs, modemmanager and polkit started; tqftpserv failed. |

Read: with /etc/machine-id absent, dbus-uuidgen --ensure makes it and dbus starts, so modemmanager and polkit follow. rmtfs started at boot too (stopped in run 13). tqftpserv still fails at boot (ok by hand in run 13): not known yet why; the supervise-daemon pid-file complaint of run 13 is the lead.
