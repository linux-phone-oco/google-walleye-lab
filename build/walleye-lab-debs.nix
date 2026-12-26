# The Debian root's lab packages (research walleye-modem-debian-plan): the modem's userland Debian does not package,
# or packages without what the Pixel 2 needs, as arm64 .debs built from this repository.
#   nix build -f build/walleye-lab-debs.nix -o OUT          OUT/{rmtfs,diag-router,walleye-modem}_*.deb and SHA256SUMS
#   nix build -f build/walleye-lab-debs.nix --rebuild       builds them again and fails on any byte's difference
#   nix build -f build/walleye-lab-debs.nix online --rebuild   the same for walleye-modem-online's binary
# rmtfs and diag-router are build/modem-tools.nix's, and the build stops unless each is, byte for byte, the file that ran
# on the phone (build/initramfs-modem/tools.sha256, keeper runs 42-46). This root's diag-router is that one and
# build/modem-tools-diag-router-held-write.patch, which the modem ramdisk does not take: its recorded line is
# diag-router-held-write (it ran as debian-4n, keeper run 76). The patch cuts a qrtr write the modem holds and sends it
# again; that this ends the first-up death is EXPECTED, not seen. The firmware links are device.toml's
# [[layer.firmware.source]]; the units are the files under build/lab-debs/.
let
  pkgs = import ./nixpkgs-pin.nix { };
  inherit (pkgs.lib) concatMapStrings concatMapStringsSep fileset;
  device = builtins.fromTOML (builtins.readFile ../device.toml);
  modem = import ./modem-tools.nix;

  recorded = name:
    builtins.substring 0 64 (builtins.head (builtins.filter
      (l: builtins.isString l && builtins.match "[0-9a-f]{64}  ${name}" l != null)
      (builtins.split "\n" (builtins.readFile ./initramfs-modem/tools.sha256))));
  ranOnThePhone = drv: name: line:
    let file = "${drv}/bin/${name}"; in
    assert builtins.hashFile "sha256" file == recorded line; file;

  online = pkgs.pkgsCross.aarch64-multiplatform-musl.rustPlatform.buildRustPackage {
    pname = "walleye-modem-online";
    version = "0.1.0";
    src = fileset.toSource {
      root = ../tools/walleye-modem-online;
      fileset = fileset.unions [ ../tools/walleye-modem-online/Cargo.toml ../tools/walleye-modem-online/Cargo.lock ../tools/walleye-modem-online/src ];
    };
    cargoLock.lockFile = ../tools/walleye-modem-online/Cargo.lock;
    env.RUSTFLAGS = "-C target-feature=+crt-static";   # no library of the root's and none of the store's
    doCheck = false;                                   # the crate's tests run in CI (.github/workflows/check.yml)
  };

  diagRouter = modem.diag-router.overrideAttrs (o: { patches = o.patches ++ [ ./modem-tools-diag-router-held-write.patch ]; });

  sources = device.layer.firmware.source;
  # the partitions walleye-modem-firmware.service mounts: a source on another stops the build
  firmwareLinks = assert map (s: s.partition) sources == [ "modem_b" "vendor_b" ];
    builtins.concatMap (s: map (f: {
      link = "usr/lib/firmware/${s.destination}/${f.name}";
      target = "/run/walleye-firmware/${s.partition}/${s.origin}/${f.name}";
    }) s.files) sources;
  masked = unit: { link = "etc/systemd/system/${unit}.service"; target = "/dev/null"; };
  wanted = unit: { link = "usr/lib/systemd/system/multi-user.target.wants/${unit}.service"; target = "../${unit}.service"; };
  program = name: from: { path = "usr/bin/${name}"; inherit from; mode = "755"; };

  packages = [
    {
      name = "rmtfs";
      version = "1.3-1+walleye1";   # above Debian's 1.3-1 and its backport, which have no fsg_oem
      depends = "";
      description = "Qualcomm remote file system, patched for the Pixel 2's fsg_oem names";
      tree = ./lab-debs/rmtfs;
      files = [ (program "rmtfs" (ranOnThePhone modem.rmtfs "rmtfs" "rmtfs")) ];
      links = [ (wanted "rmtfs") ];
    }
    {
      name = "diag-router";
      version = "0+git20241125.29277ef-1+walleye1";   # the held write patch
      depends = "";
      description = "Qualcomm DIAG router (linux-msm/diag), a held qrtr write cut and sent again";
      tree = ./lab-debs/diag-router;
      files = [ (program "diag-router" (ranOnThePhone diagRouter "diag-router" "diag-router-held-write")) ];
      links = [ (wanted "diag-router") ];
    }
    {
      name = "walleye-modem";
      version = "1";
      depends = "rmtfs (>= 1.3-1+walleye1), diag-router, tqftpserv (>= 1.3), qrtr-tools, modemmanager, libqmi-utils, util-linux, mount, coreutils";
      description = "The Pixel 2's modem on Debian: its firmware, its storage copies and the order they start in";
      tree = ./lab-debs/walleye-modem;
      files = [
        (program "walleye-modem-online" "${online}/bin/walleye-modem-online")
        # tftp_server's /readwrite rules file, empty: stock keeps it on persist, which nothing here mounts
        { path = "var/lib/tqftpserv/ota_firewall/ruleset"; from = builtins.toFile "ruleset" ""; mode = "644"; }
      ];
      links = firmwareLinks
        ++ map wanted [ "walleye-modem-firmware" "walleye-modem-storage" "walleye-modem-ipa" "walleye-modem-online" ]
        # the kernel is the name service, and persist is never mounted
        ++ map masked [ "qrtr-ns" "tqftpserv-populate-readwrite" ];
    }
  ];

  control = p: builtins.toFile "control" (''
    Package: ${p.name}
    Version: ${p.version}
    Architecture: arm64
    Maintainer: linux-phone-oco google-walleye-lab
  '' + pkgs.lib.optionalString (p.depends != "") "Depends: ${p.depends}\n" + ''
    Description: ${p.description}
  '');

  pack = p: ''
    d=$NIX_BUILD_TOP/${p.name}
    mkdir -p $d/DEBIAN
    cp -r --no-preserve=mode ${p.tree}/. $d/
    ${concatMapStrings (f: "install -D -m ${f.mode} ${f.from} $d/${f.path}\n") p.files}
    ${concatMapStrings (l: "mkdir -p $d/${dirOf l.link}\nln -s ${l.target} $d/${l.link}\n") p.links}
    cp ${control p} $d/DEBIAN/control
    dpkg-deb --root-owner-group -Zxz --build $d $out/${p.name}_${p.version}_arm64.deb
  '';

  debs = pkgs.runCommand "walleye-lab-debs" {
    nativeBuildInputs = [ pkgs.dpkg ];
    SOURCE_DATE_EPOCH = toString device.procedures.walleye-debian-root.source_date_epoch;
  } ''
    umask 022
    mkdir $out
    ${concatMapStringsSep "\n" pack packages}
    cd $out && sha256sum *.deb > SHA256SUMS
  '';
in debs // { inherit online; }
