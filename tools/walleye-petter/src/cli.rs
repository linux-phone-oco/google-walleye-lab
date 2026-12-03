// SPDX-License-Identifier: MIT OR Apache-2.0
//! walleye-petter's invocation surface, declared once with argenv. The init's line gives the image's values.

use argenv_resolve::*;

contract! {
    WINDOW: u64 = Input {
        key: "window",
        ty: Type::Uint,
        arg: Some(Arg { value_name: "SECONDS", ..Arg::long("window") }),
        env: Some(Env::new("WALLEYE_PETTER_WINDOW")),
        summary: "Uptime the boot is held with no lease: the image's self_reboot_window (required).",
        ..Input::EMPTY
    };

    HARD_LIMIT: u64 = Input {
        key: "hard_limit",
        ty: Type::Uint,
        arg: Some(Arg { value_name: "SECONDS", ..Arg::long("hard-limit") }),
        env: Some(Env::new("WALLEYE_PETTER_HARD_LIMIT")),
        summary: "Uptime past which no lease holds the boot (required; past the window).",
        ..Input::EMPTY
    };

    LEASE_AHEAD: u64 = Input {
        key: "lease_ahead",
        ty: Type::Uint,
        arg: Some(Arg { value_name: "SECONDS", ..Arg::long("lease-ahead") }),
        env: Some(Env::new("WALLEYE_PETTER_LEASE_AHEAD")),
        summary: "The furthest ahead a lease's deadline may lie: a quiet host is followed by the fall back within this (required).",
        ..Input::EMPTY
    };

    LEASE: String = Input {
        key: "lease",
        ty: Type::String,
        arg: Some(Arg { value_name: "FILE", ..Arg::long("lease") }),
        env: Some(Env::new("WALLEYE_PETTER_LEASE")),
        summary: "The lease: one line, a deadline in whole seconds of uptime, read in the ramdisk and, once entered, in the root (default /run/walleye/lease).",
        ..Input::EMPTY
    };

    ROOT: String = Input {
        key: "root",
        ty: Type::String,
        arg: Some(Arg { value_name: "FOLDER", ..Arg::long("root") }),
        env: Some(Env::new("WALLEYE_PETTER_ROOT")),
        summary: "Where the install mounts the pushed root (device.toml [install.root] path); entered once mounted. None: the petter stays in the ramdisk.",
        ..Input::EMPTY
    };

    BEAT: u64 = Input {
        key: "beat",
        ty: Type::Uint,
        arg: Some(Arg { value_name: "SECONDS", ..Arg::long("beat") }),
        env: Some(Env::new("WALLEYE_PETTER_BEAT")),
        default: Some(2),
        summary: "Seconds between pets (default 2, as the inits' loop).",
        ..Input::EMPTY
    };

    WATCHDOG: String = Input {
        key: "watchdog",
        ty: Type::String,
        arg: Some(Arg { value_name: "DEVICE", ..Arg::long("watchdog") }),
        env: Some(Env::new("WALLEYE_PETTER_WATCHDOG")),
        summary: "The watchdog to pet (default /dev/watchdog).",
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
        "Usage: walleye-petter --window SECONDS --hard-limit SECONDS --lease-ahead SECONDS [--root FOLDER] [--lease FILE]\n\nPet the watchdog while the window is open or the lease's deadline is ahead; else, or at the hard limit, restart the phone.\nRenew the lease from the host, with N short of --lease-ahead: mkdir -p FOLDER && echo $(( $(cut -d. -f1 /proc/uptime) + N )) > FILE\n(the root's /run is new when its init mounts it, so the folder is made by the write's own command).\n\nArguments:\n",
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
