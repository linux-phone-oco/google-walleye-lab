Run 2026-11-30 by walleye-keeper, osfact 0.9.0, boot.img c96d34bb, root.tar.gz 53d27aef (packed equal to the handover run's), from fastboot (adb reboot bootloader), parts ~/Projects/walleye-build/osfact-display-nfc/parts.

| File | What it shows |
|---|---|
| install-run1-refused-check.txt | run 1: the switch_root passed, sshd answered, but the check was refused ten times: osfact sends each word of the check to ssh quoted, so `&&` reached `test` as an argument ("sh: &&: unknown operand"); the way back by osfact's own line, adb back at 120 s |
| install.log | run 2 (check wrapped as `sh -c '...'`, one word for ssh): passed; the whole read |
| rc-status.txt | the read: rc-status -a, rc-service status, init scripts, logs, nodes, dmesg lines |
| read-over-ssh.txt | one more read through lpoco lab phone root (scratch manifest, transport ssh, key): dbus start, tqftpserv start, qrtr config, messagebus user |

Read: rmtfs started (29 s); tqftpserv failed at boot, but `rc-service tqftpserv start` answered ok by hand after (why it failed at boot: NOT KNOWN YET; CONFIG_QRTR=m, no AF_QIPCRTR in /proc/net/protocols, no log: the profile has no syslog); dbus stopped: "checkpath: owner 'root:messagebus' not found" - the packed root has no messagebus user (nor /etc/machine-id), so dbus never starts and modemmanager (needs dbus, polkit) stays stopped; udev, udev-trigger, udev-settle, udev-postmount, dnsmasq, sshd, networking started. /var/log is empty. /sys/class/remoteproc lists nothing. No oops. Way back: sysrq b over ssh (lpoco lab phone root), adb get-state device, slot _b, nothing flashed.
