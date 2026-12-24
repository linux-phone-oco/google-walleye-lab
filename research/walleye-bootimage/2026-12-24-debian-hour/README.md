# debian-1's hour plan, as packed on the lab host

The material of research walleye-debian-hour-built (2026-12-24, no phone): the plans and dry runs of
`~/Projects/walleye-build/debian-root/root/f18e98949556`. `SHA256SUMS` is that folder's own list of its images and packages;
`SHA256SUMS.plans` is the sums of its plans, dry runs and hour text as they lie there. `install.toml` and `install-hour.toml`
here are those files with one line before them, the plan's schema, so their sums are not the folder's.

- `install.toml`: one start from memory, the report, the way back. It differs from run 59's (folder 8710176f88a5) in the two
  image paths and in the check, which now says `reading login`.
- `install-hour.toml`: that plan with `hour-check.toml.txt` before its check and a check wait of 4200 s. Within the lease's
  4500 s: connect 60 + push 180 + root's ssh 60 + 4200.
- `dry-run.txt`, `dry-run-hour.txt`: image-install 0.1.0 `run now --dry-run` of each.

`boot.img`, `rootfs.img` and `root.tar.gz` are byte for byte those of 8710176f88a5.
