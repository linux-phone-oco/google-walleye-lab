# The services read: device.toml's ssh check reads why the services did not start (item walleye-alpine-profile-enables-services)

Made 2026-11-30 by walleye-builder, osfact 0.9.0 (lab-tools osfact-v0.9.0), parts of an older osfact display pack (only the plan is read; no image is run).

| File | What it shows |
|---|---|
| dry-run.txt | `osfact install now --dry-run` on the plan `osfact pack now` writes from device.toml: the root's ssh check is `test -e /sbin/init && { sleep 20; rc-status -a; rc-service NAME status for rmtfs, tqftpserv, dbus, modemmanager; their init scripts; /var/log; the qrtr/rmtfs nodes; the kernel's lines; ps; true; }`, the run leaves the phone in the root (`after = "stay"`) |

Found while building it: osfact 0.9.0 reads `after = "way-back"` in a PLAN (lab-tools #570), but its declaration reader refuses `[install] after` ("unknown field `after`, expected one of connection, root_connection, root, way_back, step") and pack writes `after = "stay"` (pack.rs). So device.toml cannot say the run returns to Android by itself yet: lab-tools' item osfact-pack-declares-after. The way back stays by hand (lpoco lab phone root) until then.

Not measured: that the reads print what is wanted on the phone (NOT KNOWN YET: the keeper's run keeps them), that 20 s is long enough for the services to settle (rc-status shows a service still starting as such), that /var/log has anything (syslog is not enabled in the profile; whether busybox-openrc ships it: NOT KNOWN YET).
