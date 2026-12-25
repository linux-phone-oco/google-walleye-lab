//! walleye-modem-online's invocation surface, declared once with argenv.
//!   walleye-modem-online online|low-power|bind-ipa [--wait SECONDS] [--qmicli PROGRAM] [--device URI] [--ipa-driver DIR]

use argenv_resolve::*;

/// The wait for the modem's first answer when none is given: run 46's modem answered at 84 s of uptime.
pub const WAIT_DEFAULT: u64 = 120;

contract! {
    VERB: String = Input {
        key: "verb",
        ty: Type::String,
        arg: Some(Arg::positional(0)),
        summary: "online (set the modem online), low-power (turn its radio off) or bind-ipa (bind its net port).",
        ..Input::EMPTY
    };

    WAIT: String = Input {
        key: "wait",
        ty: Type::String,
        arg: Some(Arg { value_name: "SECONDS", ..Arg::long("wait") }),
        env: Some(Env::new("WALLEYE_MODEM_ONLINE_WAIT")),
        summary: "online: how long to wait for the modem's first answer (default: 120).",
        ..Input::EMPTY
    };

    QMICLI: String = Input {
        key: "qmicli",
        ty: Type::String,
        arg: Some(Arg { value_name: "PROGRAM", ..Arg::long("qmicli") }),
        env: Some(Env::new("WALLEYE_MODEM_ONLINE_QMICLI")),
        summary: "online: the qmicli to ask (default: qmicli on PATH).",
        ..Input::EMPTY
    };

    DEVICE: String = Input {
        key: "device",
        ty: Type::String,
        arg: Some(Arg { value_name: "URI", ..Arg::long("device") }),
        env: Some(Env::new("WALLEYE_MODEM_ONLINE_DEVICE")),
        summary: "online: the modem, as qmicli names it (default: qrtr://0).",
        ..Input::EMPTY
    };

    IPA_DRIVER: String = Input {
        key: "ipa_driver",
        ty: Type::String,
        arg: Some(Arg { value_name: "DIR", ..Arg::long("ipa-driver") }),
        env: Some(Env::new("WALLEYE_MODEM_ONLINE_IPA_DRIVER")),
        summary: "bind-ipa: the ipa driver's sysfs folder (default: /sys/bus/platform/drivers/ipa).",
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
        "Usage: walleye-modem-online online|low-power|bind-ipa [--wait SECONDS] [--qmicli PROGRAM] [--device URI] [--ipa-driver DIR]\n\nThe Pixel 2's modem set up at boot. online: low-power, then online, once, each read back; where it already reads online, set nothing (ModemManager never enables a modem with no SIM, so nothing else does). low-power: set low-power once and read it back, never online, so nothing registers on a network. bind-ipa: bind the modem's net port to its driver, once the phone's firmware is linked and before the modem starts.\nPrints one line; exit 0 when done, 1 with the reason when not (or on an unknown flag), 64 on a wrong verb or value.\n\nArguments:\n",
    );
    for r in &Contract::records() {
        let sig = r.usage();
        if !sig.is_empty() {
            out.push_str(&format!(
                "  {sig:<22} {}\n",
                r.summary.clone().unwrap_or_default()
            ));
        }
    }
    out
}
