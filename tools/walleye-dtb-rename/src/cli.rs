// SPDX-License-Identifier: MIT OR Apache-2.0
//! walleye-dtb-rename's invocation surface, declared once with argenv.
//!   walleye-dtb-rename --base DTB --path NODE --name NAME --out DTB [--dtc PROGRAM]

use argenv_resolve::*;

contract! {
    BASE: String = Input {
        key: "base",
        ty: Type::String,
        arg: Some(Arg { value_name: "DTB", ..Arg::long("base") }),
        env: Some(Env::new("WALLEYE_DTB_RENAME_BASE")),
        summary: "The dtb whose node is renamed (built with symbols: dtc -@).",
        ..Input::EMPTY
    };

    PATH: String = Input {
        key: "path",
        ty: Type::String,
        arg: Some(Arg { value_name: "NODE", ..Arg::long("path") }),
        env: Some(Env::new("WALLEYE_DTB_RENAME_PATH")),
        summary: "The node's full path in the base, e.g. /soc@0/i2c@c179000.",
        ..Input::EMPTY
    };

    NAME: String = Input {
        key: "name",
        ty: Type::String,
        arg: Some(Arg { value_name: "NAME", ..Arg::long("name") }),
        env: Some(Env::new("WALLEYE_DTB_RENAME_NAME")),
        summary: "The node's new name, without a path, e.g. qup@c179000.",
        ..Input::EMPTY
    };

    OUT: String = Input {
        key: "out",
        ty: Type::String,
        arg: Some(Arg { value_name: "DTB", ..Arg::long("out") }),
        env: Some(Env::new("WALLEYE_DTB_RENAME_OUT")),
        summary: "The dtb to write.",
        ..Input::EMPTY
    };

    DTC: String = Input {
        key: "dtc",
        ty: Type::String,
        arg: Some(Arg { value_name: "PROGRAM", ..Arg::long("dtc") }),
        env: Some(Env::new("WALLEYE_DTB_RENAME_DTC")),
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
        "Usage: walleye-dtb-rename --base DTB --path NODE --name NAME --out DTB [--dtc PROGRAM]\n\nDecompile the base dtb, give one node a new name (its children, label and symbol follow), compile again with symbols.\n\nArguments:\n",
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
