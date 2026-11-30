# The switch_root hand-over of walleye's osfact image (item walleye-osfact-switch-root-handover)

Built 2026-11-30 by walleye-builder, on the lab machine, the osfact that bin/install-osfact.sh pins at the time (its version line; osfact-version.txt says which ran).

| File | What it shows |
|---|---|
| osfact-version.txt | the osfact that ran |
| declaration-with-root-connection-refused.txt | osfact pack on device.toml plus a `[install.root_connection]` table: refused, "TOML parse error ... [install.root_connection]" - the declaration reader (declaration.rs InstallTables, deny_unknown_fields) does not know the table, nor `how` on [install.root], nor `root_command` on [install.way_back]; pack.rs writes `root_connection: None` and `Enter::Chroot` |
| plan-switch-root-by-hand.toml | pack's install.toml with its enter step turned to `how = "switch-root"`, `binds` removed (osfact: "binds belong to a chroot"), and a stand-in root_connection (key /tmp/stand-in-key, not a real key) and root_command |
| switch-root-plan-dry-run.txt | `osfact install now --dry-run` on that plan: the line the device is told is `setsid switch_root /mm /sbin/init > /dev/null 2>&1 &`, then the ssh wait and the ssh check - what build/initramfs-osfact-display/walleye-switch-root receives |
| handover-test.txt | tests/host/osfact-handover.sh passing |
| pack-twice-equal.txt | two packs equal (boot.img, root.tar.gz), the UFS-off gate |

Not measured: that the phone's PID 1 hands over, that the root's sshd answers, and that the petter survives the switch (NOT KNOWN YET).

Review fixes (programmer, same day): PID 1 never exits (stay); the shim resolves a link inside the root and wants an executable; the banner writer and the serial command loop are stopped (pids in /tmp/handover.kill); the test runs the recorded x86 busybox's ash, quotes its asks, and holds the failed-move case. The by-hand plan's check is `test -e /sbin/init`: after the switch, /mm is `/` - a check derived from the root's path (`/mm/sbin/init`, as osfact packed it then) would fail over ssh; for lab-tools.
