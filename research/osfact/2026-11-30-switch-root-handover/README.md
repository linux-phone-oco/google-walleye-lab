# The switch_root hand-over of walleye's osfact image (item walleye-osfact-switch-root-handover)

Built 2026-11-30 by walleye-builder, on the lab machine, osfact 0.7.2 built from lab-tools origin/main c77a6b7 (tag osfact-v0.7.2).

| File | What it shows |
|---|---|
| osfact-version.txt | the osfact that ran |
| declaration-with-root-connection-refused.txt | osfact pack on device.toml plus a `[install.root_connection]` table: refused, "TOML parse error ... [install.root_connection]" - the declaration reader (declaration.rs InstallTables, deny_unknown_fields) does not know the table, nor `how` on [install.root], nor `root_command` on [install.way_back]; pack.rs writes `root_connection: None` and `Enter::Chroot` |
| plan-switch-root-by-hand.toml | pack's install.toml with its enter step turned to `how = "switch-root"`, `binds` removed (osfact: "binds belong to a chroot"), and a stand-in root_connection (key /tmp/stand-in-key, not a real key) and root_command |
| switch-root-plan-dry-run.txt | `osfact install now --dry-run` on that plan: the line the device is told is `setsid switch_root /mm /sbin/init > /dev/null 2>&1 &`, then the ssh wait and the ssh check - what build/initramfs-osfact-display/walleye-switch-root receives |
| handover-test.txt | tests/host/osfact-handover.sh passing |
| pack-twice-equal.txt | two packs equal (boot.img, root.tar.gz), the UFS-off gate |

Not measured: that the phone's PID 1 hands over, that the root's sshd answers, and that the petter survives the switch (NOT KNOWN YET).
