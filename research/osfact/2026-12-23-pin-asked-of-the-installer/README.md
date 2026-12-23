# The pin is asked of the installer (item walleye-install-test-reads-the-pin-by-sed)

`sh bin/install-osfact.sh pin` prints the release the installer pins and installs nothing. The four host tests
that read the version line by sed (osfact-install-from-android.sh, proven-1/2/3-image.sh) ask it instead.

- `proof.txt`: four runs of tests/host/osfact-install-from-android.sh on the lab host with the pinned release
  (BUILD is the run's build folder, LAB the worktree): it passes; a copy of the installer with another number
  fails (the known bad case); OSFACT_VERSION in the environment is an override and not the pin; an installer
  that answers nothing fails.
- tests/ci/install-osfact.sh proves `pin` itself against its stand-in release: seen failing before the verb
  was there ("pin with OSFACT_VERSION=9.8.3 did not print 9.8.3"), passing after.

Why the installer and not rhizoid: rhizoid's graph (docs rhizoid.graph.toml on main) holds osfact's edge to this
lab as a comment since 2026-12-22, and `rhizoid bump` lists no osfact pin; the installer is the pin's reader
(decision 2026-11-23-pins-stay-with-their-readers) and answers whether the edge is there or not.
