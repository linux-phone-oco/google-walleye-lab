// SPDX-License-Identifier: MIT OR Apache-2.0
//! walleye-dtb-overlay-targets' invocation surface, declared once with argenv.
//!   walleye-dtb-overlay-targets --dtb DTB --dtbo DTBO_IMG --allow FILE [--idx N] [--dtc PROGRAM]

use argenv_resolve::*;

contract! {
    DTB: String = Input {
        key: "dtb",
        ty: Type::String,
        arg: Some(Arg { value_name: "DTB", ..Arg::long("dtb") }),
        env: Some(Env::new("WALLEYE_OVERLAY_TARGETS_DTB")),
        summary: "The dtb the bootloader starts (built with symbols: dtc -@).",
        ..Input::EMPTY
    };

    DTBO: String = Input {
        key: "dtbo",
        ty: Type::String,
        arg: Some(Arg { value_name: "DTBO_IMG", ..Arg::long("dtbo") }),
        env: Some(Env::new("WALLEYE_OVERLAY_TARGETS_DTBO")),
        summary: "The dtbo image holding the overlay the bootloader merges.",
        ..Input::EMPTY
    };

    ALLOW: String = Input {
        key: "allow",
        ty: Type::String,
        arg: Some(Arg { value_name: "FILE", ..Arg::long("allow") }),
        env: Some(Env::new("WALLEYE_OVERLAY_TARGETS_ALLOW")),
        summary: "The labels allowed to name a real node, each with its source and reason.",
        ..Input::EMPTY
    };

    IDX: String = Input {
        key: "idx",
        ty: Type::String,
        arg: Some(Arg { value_name: "N", ..Arg::long("idx") }),
        env: Some(Env::new("WALLEYE_OVERLAY_TARGETS_IDX")),
        summary: "The dtbo entry the bootloader picks (androidboot.dtbo_idx; default 3).",
        ..Input::EMPTY
    };

    DTC: String = Input {
        key: "dtc",
        ty: Type::String,
        arg: Some(Arg { value_name: "PROGRAM", ..Arg::long("dtc") }),
        env: Some(Env::new("WALLEYE_OVERLAY_TARGETS_DTC")),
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
        "Usage: walleye-dtb-overlay-targets --dtb DTB --dtbo DTBO_IMG --allow FILE [--idx N] [--dtc PROGRAM]\n\nRead which node each label the vendor overlay targets names in the dtb; print `pass|fail walleye-dtb-overlay-targets-stubbed DETAIL`, exit 0 only on pass.\n\nArguments:\n",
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
