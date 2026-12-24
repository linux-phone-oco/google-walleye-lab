//! walleye-version-words' invocation surface, declared once with argenv.
//!   walleye-version-words [--root DIR] [--tool NAME] [--allowed FILE]

use argenv_resolve::*;

contract! {
    ROOT: String = Input {
        key: "root",
        ty: Type::String,
        arg: Some(Arg { value_name: "DIR", ..Arg::long("root") }),
        env: Some(Env::new("WALLEYE_VERSION_WORDS_ROOT")),
        summary: "The lab's checkout whose tracked files are read (default: .).",
        ..Input::EMPTY
    };

    TOOL: String = Input {
        key: "tool",
        ty: Type::String,
        arg: Some(Arg { value_name: "NAME", ..Arg::long("tool") }),
        env: Some(Env::new("WALLEYE_VERSION_WORDS_TOOL")),
        summary: "The pinned tool whose version words are looked for (default: osfact).",
        ..Input::EMPTY
    };

    ALLOWED: String = Input {
        key: "allowed",
        ty: Type::String,
        arg: Some(Arg { value_name: "FILE", ..Arg::long("allowed") }),
        env: Some(Env::new("WALLEYE_VERSION_WORDS_ALLOWED")),
        summary: "The table of files that may name a version, each with why, its path from the root (default: tests/host/version-words-allowed.toml).",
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
        "Usage: walleye-version-words [--root DIR] [--tool NAME] [--allowed FILE]\n\nFail a tracked file that names a version of the tool, unless git marks it rhizoid-records (history) or the table allows it with a why; fail an allowed row that allows nothing. A lock file another tool writes (a Cargo.lock) may stand in the table as derived, with a why: its version words are counted and said, not refused.\n\nArguments:\n",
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
