# walleye's Debian root, as packed on the lab host

The material of research walleye-debian-root-built (2026-12-24, no phone): the run of `tools/walleye-debian-root` that kept
`~/Projects/walleye-build/debian-root/root/8248ca994673`. `SHA256SUMS` and `dry-run.txt` are that folder's own files, whole.
`proof.txt` is its `proof.txt` cut to the lines that carry a claim: `osfact verify`'s, then what the arm64 chroot printed (the
installed package, dpkg's audit, the judged packages, /etc/ssh, the keygen unit, sshd's lines on logins, the masked units' states).
