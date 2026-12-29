//! walleye-debian-root's invocation surface, declared once with argenv.
//!   walleye-debian-root [--device FILE] [--self-start | --plans-again PACK] [--plans-held-to FILE]

use argenv_resolve::*;

contract! {
    DEVICE: String = Input {
        key: "device",
        ty: Type::String,
        arg: Some(Arg { value_name: "FILE", ..Arg::long("device") }),
        env: Some(Env::new("WALLEYE_DEBIAN_ROOT_DEVICE")),
        summary: "The lab's manifest, whose [procedures.walleye-debian-root] says what is packed (default: device.toml).",
        ..Input::EMPTY
    };

    SELF_START: bool = Input {
        key: "self_start",
        ty: Type::Bool,
        arg: Some(Arg::long("self-start")),
        env: Some(Env::new("WALLEYE_DEBIAN_ROOT_SELF_START")),
        summary: "Instead of packing the root: make the boot image that enters system_a by itself, from the proven parts and root, and the plan that writes only that image and that root.",
        ..Input::EMPTY
    };

    PLANS_HELD_TO: String = Input {
        key: "plans_held_to",
        ty: Type::String,
        arg: Some(Arg { value_name: "FILE", ..Arg::long("plans-held-to") }),
        env: Some(Env::new("WALLEYE_DEBIAN_ROOT_PLANS_HELD_TO")),
        summary: "The manifest the root's plans name, which image-install reads again at each run (default: the --device file). From a worktree, name the lab's main clone's: it stays when the worktree goes.",
        ..Input::EMPTY
    };

    PLANS_AGAIN: String = Input {
        key: "plans_again",
        ty: Type::String,
        arg: Some(Arg { value_name: "PACK", ..Arg::long("plans-again") }),
        env: Some(Env::new("WALLEYE_DEBIAN_ROOT_PLANS_AGAIN")),
        summary: "Instead of packing: make every plan of a kept pack again by the pinned image-install, in a folder of the pack's own named by their bytes; nothing in the pack is rewritten. The plans name the manifest the pack's plans name. A write pack (--self-start's) is kept again whole, in a new folder of OUT/self-start named by its content: the same images, the write declaration of this device.toml, its write plan and put-back plan.",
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
        "Usage: walleye-debian-root [--device FILE] [--self-start | --plans-again PACK] [--plans-held-to FILE]\n\nPack walleye's Debian root and its RAM-boot image on this machine, prove them here, keep them in a folder named by their content and plan their install, one start and the hour. No phone is asked anything.\nRun it from the lab's folder under nice -n 40 ionice -c3; it needs the images link (build/images) and user namespaces.\n\nArguments:\n",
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
