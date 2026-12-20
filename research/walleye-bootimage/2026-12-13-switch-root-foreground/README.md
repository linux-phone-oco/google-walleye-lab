# The hand-over line in the foreground: step 2's dry run and three QEMU runs (2026-12-13)

What the pinned osfact prints and sends for UFS step 2 since its hand-over line runs in the foreground
(`switch_root /mm /sbin/init`, its status and words read by the plan; before, `setsid ... > /dev/null 2>&1 &`),
on the lab host, no phone touched (research row switch-root-foreground-read; item
walleye-switch-root-follow-ups-0-41-2).

| File or folder | What it is |
|---|---|
| `install-steps.toml` | step 2's plan, byte for byte the one of `../2026-12-13-step-2-plan` and of the built pack (sha256 aa3fc813): kept here so the dry run below stands beside its plan, as `tests/host/proven-images.toml` names it |
| `dry-run.txt` | `osfact install now --plan ~/Projects/walleye-build/proven-4-lease/pack/install-steps.toml --dry-run`, osfact 0.41.2: line 18 is the only line that differs from run 38's dry run |
| `pass/` | `tools/walleye-enter-qemu`, the lines as osfact sends them: pass, 5 of 5 checks; the hand-over line answered `walleye-switch-root: asked PID 1 to hand over to /mm /sbin/init` and ended 0 |
| `made-up-option/` | `--overlay-option-added walleye-made-up`: fail at the overlay line (ended 255), nothing after it sent |
| `no-root-init/` | `--root-init-removed` (the tool's own `rm /mm/sbin/init` in the overlay before the hand-over is asked): fail, the hand-over line ended 2 with `walleye-switch-root: /mm/sbin/init is not an executable of the root (/mm/sbin/init)`; the partition's sum unchanged |
| `NAME.verdict.txt` | what the tool printed for that run |

Each run folder: `sent.txt`, `telnet.txt`, `console.txt`, `partition.txt`, as `../2026-12-13-step-2-enter-in-qemu/README.md`
says them. QEMU 11.1.2 (`build/qemu.nix`), boot.img 9cc8c10a, rootfs.img 8b06d486 as `system_b`.

The tool's tests (`tools/walleye-enter-qemu/tests/judge.rs`) judge these files; `tools/walleye-proven-image` holds
the pinned osfact's dry run of the built plan to `dry-run.txt` line for line (until 2026-12-20: since osfact 0.42.0 to
`../2026-12-20-step-2-on-the-pin/dry-run.txt`, which has one line more).
