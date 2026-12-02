# proven/1 root: its own health suite on the phone (run 26)

| file | what |
|---|---|
| root.txt | osfact 0.26.4 `install now` log (the run's own log): RAM boot of proven/1's boot.img, root.tar.gz pushed to :9001 (sha256 equal), switch_root, ssh at 56.7 s, the [install] check read twice (try 1 waited 40 s; try 2 waited 28 s more and found latest.jsonl), way back by sysrq b, adb back at 231.9 s |
| install.toml | the plan: the proven-1 pack's install.toml with only `check` and `check_wait` taken from device.toml on main (the pack was packed before the builder step) |
