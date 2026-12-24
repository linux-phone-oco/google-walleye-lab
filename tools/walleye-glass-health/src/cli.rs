//! walleye-glass-health's invocation surface, declared once with argenv.
//!   walleye-glass-health [--root DIR] [--window SECONDS]   (the kernel log on standard input)

use argenv_resolve::*;

contract! {
    ROOT: String = Input {
        key: "root",
        ty: Type::String,
        arg: Some(Arg { value_name: "DIR", ..Arg::long("root") }),
        env: Some(Env::new("LPOCO_HEALTH_ROOT")),
        summary: "The folder the phone's /sys and /proc are under (default: /; the tests give their own).",
        ..Input::EMPTY
    };

    WINDOW: u64 = Input {
        key: "window",
        ty: Type::Uint,
        arg: Some(Arg { value_name: "SECONDS", ..Arg::long("window") }),
        env: Some(Env::new("WALLEYE_GLASS_HEALTH_WINDOW")),
        summary: "The seconds the vsync count is taken over (default: 5, the attended read's).",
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
        "Usage: walleye-glass-health [--root DIR] [--window SECONDS] < kernel-log\n\nRead the lit display from debugfs and say a line per sign: pass|fail|skip glass-vsync-rate|glass-underruns|glass-dsi-errors|glass-power-mode display-panel DETAIL.\n\nArguments:\n",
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
