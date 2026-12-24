//! walleye-debian-root's invocation surface, declared once with argenv.
//!   walleye-debian-root [--device FILE]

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
        "Usage: walleye-debian-root [--device FILE]\n\nPack walleye's Debian root and its RAM-boot image on this machine, prove them here, keep them in a folder named by their content and plan their install, one start and the hour. No phone is asked anything.\nRun it from the lab's folder under nice -n 40 ionice -c3; it needs the images link (build/images) and user namespaces.\n\nArguments:\n",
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
