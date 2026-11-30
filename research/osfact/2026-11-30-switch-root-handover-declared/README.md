# switch_root handover declared (item walleye-osfact-switch-root-handover)

Built 2026-11-30 by walleye-builder with osfact 0.8.0 and lpoco-lab 0.55.10 (the first release that reads device.toml's root_connection, how and root_command; 0.55.6-0.55.9 refuse it, shown by running each).

| File | What it shows |
|---|---|
| osfact-version.txt | the osfact that ran |
| install.toml | the plan `osfact pack now` wrote from device.toml: [install.root_connection], how = "switch-root" without binds, check test -e /sbin/init, way_back.root_command |
| dry-run-from-device-toml.txt | `osfact install now --dry-run` on it: the switch_root enter, the ssh wait and check, the root way back; equal, from the enter line, to the captured switch-root-plan-dry-run.txt of the hand-edited plan (tests/host/osfact-switch-root-plan.sh) |
| root-ssh-listing.txt | root.tar.gz: root/.ssh 755 and authorized_keys mode 600 |

The test key: ~/lab-material/walleye/walleye-test-image-ed25519 (mode 600, never printed), its public half in rootfs/osfact-alpine.toml. Not run on the phone: the first keeper run reads whether PID 1 hands over and sshd answers (NOT KNOWN YET).
| lpoco-lab-reads-device-toml.txt | `lpoco-lab manifest check` of this device.toml by 0.55.6 to 0.55.10: the first four refuse `how`, 0.55.10 reads it. dry-run-from-device-toml.txt came from a pack of the same inputs in another output folder (same root sha 53d27aef) |
