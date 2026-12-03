// SPDX-License-Identifier: MIT OR Apache-2.0
//! walleye-images-complete's invocation surface, declared once with argenv.
//!   walleye-images-complete [--device FILE] [--outside FILE] [--images-dir DIR] [--unchanged-in FILE] [--verbose]

use argenv_resolve::*;

contract! {
    DEVICE: String = Input {
        key: "device",
        ty: Type::String,
        arg: Some(Arg { value_name: "FILE", ..Arg::long("device") }),
        env: Some(Env::new("WALLEYE_IMAGES_COMPLETE_DEVICE")),
        summary: "The manifest whose [images.NAME] are checked (default: device.toml).",
        ..Input::EMPTY
    };

    OUTSIDE: String = Input {
        key: "outside",
        ty: Type::String,
        arg: Some(Arg { value_name: "FILE", ..Arg::long("outside") }),
        env: Some(Env::new("WALLEYE_IMAGES_COMPLETE_OUTSIDE")),
        summary: "The table of images kept outside [kernels] test, each with its reason (default: tests/host/images-outside-test.toml).",
        ..Input::EMPTY
    };

    IMAGES_DIR: String = Input {
        key: "images_dir",
        ty: Type::String,
        arg: Some(Arg { value_name: "DIR", ..Arg::long("images-dir") }),
        env: Some(Env::new("WALLEYE_IMAGES_COMPLETE_IMAGES_DIR")),
        summary: "The folder the images' paths are below (default: the manifest's [images] dir, beside the manifest). Where it is absent the SHA256SUMS lines are not known and say so.",
        ..Input::EMPTY
    };

    UNCHANGED_IN: String = Input {
        key: "unchanged_in",
        ty: Type::String,
        arg: Some(Arg { value_name: "FILE", ..Arg::long("unchanged-in") }),
        env: Some(Env::new("WALLEYE_IMAGES_COMPLETE_UNCHANGED_IN")),
        summary: "The manifest as landed: the SHA256SUMS line of an image declared there in the same words is not read again (default: every seed image is read).",
        ..Input::EMPTY
    };

    VERBOSE: bool = Input {
        key: "verbose",
        ty: Type::Bool,
        arg: Some(Arg::long("verbose")),
        summary: "Say every pass, not only what Prints a line per finding (pass|fail|skip walleye-images-complete NAME: what was read; a pass only with --verbose), then the count.ed or is not known.",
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
        "Usage: walleye-images-complete [--device FILE] [--outside FILE] [--images-dir DIR] [--unchanged-in FILE] [--verbose]\n\nFail a declared image that nothing names ([kernels] test, a procedure, a recipe) and no row excuses, a stale or reasonless excuse, and a seed image whose folder's SHA256SUMS has no line for it or a line that differs from the declared sha256.\nPrints one line per finding: pass|fail|skip walleye-images-complete NAME: what was read.\n\nArguments:\n",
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
