//! walleye-rmtfs-fsg-oem's invocation surface, declared once with argenv.
//!   walleye-rmtfs-fsg-oem --rmtfs FILE --storage-open FILE --storage DIR [--qemu FILE]
//! `--rmtfs` takes the environment name build/build-modem-ramdisk.sh reads (RMTFS).

use argenv_resolve::*;

contract! {
    RMTFS: String = Input {
        key: "rmtfs",
        ty: Type::String,
        arg: Some(Arg { value_name: "FILE", ..Arg::long("rmtfs") }),
        env: Some(Env::new("RMTFS")),
        summary: "The built rmtfs (build/modem-tools.nix: OUT/bin/rmtfs): the file the image packs.",
        ..Input::EMPTY
    };

    STORAGE_OPEN: String = Input {
        key: "storage_open",
        ty: Type::String,
        arg: Some(Arg { value_name: "FILE", ..Arg::long("storage-open") }),
        env: Some(Env::new("RMTFS_STORAGE_OPEN")),
        summary: "The built rmtfs-storage-open (build/modem-tools.nix: OUT/bin/rmtfs-storage-open): rmtfs's patched storage.c asked one open.",
        ..Input::EMPTY
    };

    STORAGE: String = Input {
        key: "storage",
        ty: Type::String,
        arg: Some(Arg { value_name: "DIR", ..Arg::long("storage") }),
        env: Some(Env::new("WALLEYE_RMTFS_FSG_OEM_STORAGE")),
        summary: "The folder of the ramdisk's rmtfs files (build/build-modem-ramdisk.sh: WORK_DIR/storage, packed as /rmtfs); it holds modem_fsg.",
        ..Input::EMPTY
    };

    QEMU: String = Input {
        key: "qemu",
        ty: Type::String,
        arg: Some(Arg { value_name: "FILE", ..Arg::long("qemu") }),
        env: Some(Env::new("WALLEYE_RMTFS_FSG_OEM_QEMU")),
        summary: "The user-mode emulator rmtfs-storage-open runs under (the lab: bin/qemu-aarch64 of `nix-build --no-out-link build/qemu.nix`); without it the file is run as it is.",
        ..Input::EMPTY
    };

    HELP: bool = Input {
        key: "help",
        ty: Type::Bool,
        arg: Some(Arg { short: Some('h'), ..Arg::long("help") }),
        summary: "Print this usage and stop.",
        ..Input::EMPTY
    };
}

/// The usage `--help` prints, read from the declaration above.
pub fn usage() -> String {
    let mut out = String::from(
        "Usage: walleye-rmtfs-fsg-oem --rmtfs FILE --storage-open FILE --storage DIR [--qemu FILE]\n\nRead that the built rmtfs holds /boot/modem_fsg_oem_1 and _2, and ask its storage table for each through rmtfs-storage-open: each must open and read as DIR/modem_fsg does, a name the table lacks must be refused in rmtfs's own words, and DIR/modem_fsg must be the same bytes afterwards.\nPrints `ok|FAIL WHAT: what was read` per reading, then `pass|fail|skip walleye-rmtfs-fsg-oem host DETAIL`; exit 0, 1 or 2.\n\nArguments:\n",
    );
    for r in &Contract::records() {
        let sig = r.usage();
        if !sig.is_empty() {
            out.push_str(&format!(
                "  {sig:<24} {}\n",
                r.summary.clone().unwrap_or_default()
            ));
        }
    }
    out
}
