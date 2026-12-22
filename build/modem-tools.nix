# The modem ramdisk's userspace: rmtfs, qrtr-ns, tqftpserv, qmicli and diag-router, static aarch64 (musl), by nix, with no systemd and no glibc.
#   nix build -f build/modem-tools.nix -o OUT
#   (builds all; a named tool alone: `nix build ... -f build/modem-tools.nix NAME -o OUT` with NAME rmtfs, qrtr, tqftpserv, qmicli, diag-router or rmtfs-storage-open (the host-side asker of rmtfs's table, not packed), each OUT/bin/... - the order of the links of the one-call form is not relied on;
#   the toolchain builds on first use - about an hour with a cold cache)
# Why each override (research walleye-rmtfs-static-nix-ok): rmtfs links libudev only in sharedmem.c, so libudev-zero (a sysfs reader for systemd-less systems) stands in;
# qrtr's meson asks for systemd only to install a unit file (-Dsystemd-service=disabled) and builds a shared lib by itself (static_library);
# tqftpserv needs systemd only for its unit file, and keeps /lib/firmware (nixpkgs rewrites it to a nix path).
# Whole logs (item walleye-modem-image-whole-logs-tqftp, decision 2026-12-20-walleye-modem-tqftpserv-and-whole-logs): the four daemons link modem-tools-stdout-line-buffered.c, which sets stdout line-buffered before main (qrtr-ns prints to stderr only - qrtr lib/logging.c - and takes it like the rest).
# One object for all four, not a setvbuf patch in each main: it survives a source bump, and tools/walleye-modem-logs-whole proves it on each built file.
let
  pkgs = (import ./nixpkgs-pin.nix { config = { allowUnsupportedSystem = true; allowBroken = true; }; }).pkgsCross.aarch64-multiplatform-musl.pkgsStatic;
  lineBuffered = pkgs.runCommandCC "modem-tools-stdout-line-buffered.o" { } ''$CC -O2 -Wall -Werror -c ${./modem-tools-stdout-line-buffered.c} -o $out'';
  wholeLog = drv: drv.overrideAttrs (o: { env = (o.env or { }) // { NIX_CFLAGS_LINK = toString [ (o.env.NIX_CFLAGS_LINK or "") "${lineBuffered}" ]; }; });
  qrtr = wholeLog ((pkgs.qrtr.override { systemd = pkgs.libudev-zero; }).overrideAttrs (o: {
    buildInputs = [ ];
    mesonFlags = (o.mesonFlags or [ ]) ++ [ "-Dsystemd-service=disabled" ];
    postPatch = (o.postPatch or "") + ''
      sed -i "s/shared_library('qrtr'/static_library('qrtr'/; /version: meson.project_version(),/d" lib/meson.build
    '';
  }));
  libqrtr-glib = pkgs.libqrtr-glib.overrideAttrs (o: {
    nativeBuildInputs = builtins.filter (d: !(builtins.any (p: builtins.substring 0 (builtins.stringLength p) (d.name or "") == p) [ "gtk-doc" "gobject-introspection" "docbook" ])) (o.nativeBuildInputs or [ ]);
    mesonFlags = (o.mesonFlags or [ ]) ++ [ "-Dintrospection=false" "-Dgtk_doc=false" ];
  });
  # rmtfs answers /boot/modem_fsg_oem_1 and _2 from the fsg copy (item walleye-modem-image-fsg-oem-timed, decision 2026-12-22-walleye-modem-fsg-oem-and-timed-logs): two entries in storage.c's table.
  rmtfsPatches = [ ./modem-tools-rmtfs-fsg-oem.patch ];
  rmtfs = wholeLog ((pkgs.rmtfs.override { udev = pkgs.libudev-zero; inherit qrtr; }).overrideAttrs (o: { patches = (o.patches or [ ]) ++ rmtfsPatches; }));
in {
  inherit rmtfs qrtr;
  # The same patched storage.c, asked one open (modem-tools-rmtfs-storage-open.c): the built rmtfs binds QRTR port 14, which the lab host gives no unprivileged program, so tools/walleye-rmtfs-fsg-oem asks the table through this.
  # Built by the daemons' own compiler and C library and run under the same emulator. Upstream's file is compiled as upstream compiles it; -Werror is for ours.
  rmtfs-storage-open = pkgs.stdenv.mkDerivation {
    pname = "rmtfs-storage-open";
    inherit (rmtfs) version src patches;
    buildInputs = [ qrtr ];
    buildPhase = ''
      $CC -O2 -Wall -I. -c storage.c -o storage.o
      $CC -O2 -Wall -Werror -I. -o rmtfs-storage-open ${./modem-tools-rmtfs-storage-open.c} storage.o
    '';
    installPhase = "install -D rmtfs-storage-open $out/bin/rmtfs-storage-open";
  };
  # tqftpserv at eb4b9a0 (v1.1.1, 2026-10-27), past nixpkgs' 408ca1ed: it has 9ef11c0, a WRQ's short last DATA block written and ACKed (research modem-diag-packet-read, 5).
  # Since 408ca1ed it serves /readwrite from /var/lib/tqftpserv, which the ramdisk does not have (its mkdir makes no parents): kept at /tmp/tqftpserv, where modem-up makes ota_firewall/ruleset and the reads look.
  tqftpserv = wholeLog ((pkgs.tqftpserv.override { inherit qrtr; systemdLibs = pkgs.zstd; }).overrideAttrs (o: {
    version = "1.1.1-unstable-2026-10-27";
    src = pkgs.fetchFromGitHub {
      owner = "linux-msm";
      repo = "tqftpserv";
      rev = "eb4b9a04ff92d2753ededf32cc3b6ed287f6e29b";
      hash = "sha256-H33e1HRSedZZGZ8S00K8GCh3CNq7JZLQJuuaMHPacUc=";
    };
    postPatch = ''
      substituteInPlace translate.c --replace-fail '"/var/lib/tqftpserv"' '"/tmp/tqftpserv"'
    '';
  }));
  # diag-router (item walleye-modem-diag-router-in-image, decision 2026-12-20-walleye-modem-diag-router-first): linux-msm/diag at the commit the research read (modem-dog-hb-needs-diag), not in nixpkgs.
  # Its Makefile links -ludev (the rpmsg peripheral: libudev-zero stands in, as for rmtfs) and -lqrtr (the QRTR peripheral, service 4097: our static qrtr); it has no configure step and installs to $(prefix)/bin.
  # Its aio completion prints every result below 0 (modem-tools-diag-router-failed-aio.patch): a failed write to the modem is in its log.
  diag-router = wholeLog (pkgs.stdenv.mkDerivation {
    pname = "diag-router";
    version = "0-unstable-2024-11-25";
    src = pkgs.fetchFromGitHub {
      owner = "linux-msm";
      repo = "diag";
      rev = "29277ef0bcbe22468a3836b796dc525ba6df87f3";
      hash = "sha256-1VLpC7OsAtABOKBgHGkiRvZPljvIh70G5ubdEOLjITo=";
    };
    buildInputs = [ pkgs.libudev-zero qrtr ];
    patches = [ ./modem-tools-diag-router-failed-aio.patch ];
    makeFlags = [ "prefix=${placeholder "out"}" ];
  });
  # qmicli (items walleye-modem-qmicli-in-image, walleye-modem-qmicli-qrtr-enabled): libqmi 1.38 with its QRTR transport, no introspection, no man pages, no udev (libgudev is for the MBIM/QMI-over-cdc-wdm hotplug that the ramdisk does not have)
  # nixpkgs' libqmi expression sets `-Dqrtr` (libqmi 1.38 meson_options.txt) from withIntrospection and adds libqrtr-glib only then: with introspection off the transport was left out and `-d qrtr://0` read as a file path.
  # So qrtr is switched on by hand and libqrtr-glib (static, its introspection and docs off) is a build input.
  # (no gi-docgen means the `doc` output stays empty and nix refuses the build: it is dropped from outputs)
  qmicli = (pkgs.libqmi.override { withIntrospection = false; withMan = false; }).overrideAttrs (o: {
    outputs = [ "out" "dev" ];
    buildInputs = (o.buildInputs or [ ]) ++ [ libqrtr-glib ];
    mesonFlags = (builtins.filter (f: f != "-Dqrtr=false") (o.mesonFlags or [ ])) ++ [ "-Dqrtr=true" ];
  });
}
