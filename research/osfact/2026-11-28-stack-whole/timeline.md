# The osfact display+nfc shell death, timed (research walleye-osfact-check-13-is-the-harness-own-deadman)

Host times are the kept files' mtimes in ~/lab-material/walleye/ (local time, +01:00); uptimes from the phone.

| run | boot (uptime 0) | last answer | first silence | uptime at silence |
|---|---|---|---|---|
| 3 (22:40, display first) | ~22:41:08 (nfc read at 22:44:04 = 176 s) | nfc read, 176 s | nfc0 open asked ~22:44:09 | ~181 s |
| 2 (21:59, nfc first) | ~22:00:00 (nfc dmesg read 22:00:04 ends at 2.34 s) | nfc0 open, 22:00:15 | dmesg asked ~22:03:03 (partial kept 22:03:23) | ~183 s |
| 1 (20:34, nfc first) | ~20:35:18 | nfc0 open, 20:35:32 | dmesg (host time not kept) | not known yet |

The init (build/initramfs-osfact-display/init) pets the watchdog 90 x 2 s, then `reboot -f`: ~180 s.
The judge (procedures/steps/src/display_smmu.rs, the_signs_are_read_and_judged) waits for LOOP_DONE
'display modules: done' up to boot.device_wait = 170 s; the image says 'walleye-display: modules done'
(run3-dmesg-display-tail.txt), so it always waits the whole 170 s.
