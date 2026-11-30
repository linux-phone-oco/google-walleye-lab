// SPDX-License-Identifier: MIT OR Apache-2.0
//! walleye-dtb-crossover's invocation surface, declared once with argenv.
//!   walleye-dtb-crossover --base DTB --group DTSI --out DTB [--include-dir DIR] [--dtc PROGRAM]

use argenv_resolve::*;

contract! {
    BASE: String = Input {
        key: "base",
        ty: Type::String,
        arg: Some(Arg { value_name: "DTB", ..Arg::long("base") }),
        env: Some(Env::new("WALLEYE_DTB_CROSSOVER_BASE")),
        summary: "The dtb the group is laid over (built with symbols: dtc -@).",
        ..Input::EMPTY
    };

    GROUP: String = Input {
        key: "group",
        ty: Type::String,
        arg: Some(Arg { value_name: "DTSI", ..Arg::long("group") }),
        env: Some(Env::new("WALLEYE_DTB_CROSSOVER_GROUP")),
        summary: "The group's dtsi: the nodes and properties of the known-good dtb, named by the base's labels.",
        ..Input::EMPTY
    };

    OUT: String = Input {
        key: "out",
        ty: Type::String,
        arg: Some(Arg { value_name: "DTB", ..Arg::long("out") }),
        env: Some(Env::new("WALLEYE_DTB_CROSSOVER_OUT")),
        summary: "The dtb to write.",
        ..Input::EMPTY
    };

    INCLUDE_DIR: String = Input {
        key: "include_dir",
        ty: Type::String,
        arg: Some(Arg { value_name: "DIR", ..Arg::long("include-dir") }),
        env: Some(Env::new("WALLEYE_DTB_CROSSOVER_INCLUDE_DIR")),
        summary: "Where the group's /include/ lines are looked for (default: the group's own folder).",
        ..Input::EMPTY
    };

    DTC: String = Input {
        key: "dtc",
        ty: Type::String,
        arg: Some(Arg { value_name: "PROGRAM", ..Arg::long("dtc") }),
        env: Some(Env::new("WALLEYE_DTB_CROSSOVER_DTC")),
        summary: "The device tree compiler (dtc on PATH when none is given).",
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
        "Usage: walleye-dtb-crossover --base DTB --group DTSI --out DTB [--include-dir DIR] [--dtc PROGRAM]\n\nDecompile the base dtb, append one group's dtsi, compile again with symbols: the base with that group of the known-good dtb's differences laid over it.\n\nArguments:\n",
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
