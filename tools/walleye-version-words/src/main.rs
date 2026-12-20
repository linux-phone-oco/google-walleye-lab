//! walleye-version-words: no live file names a version of a pinned tool but its pin.

mod cli;

use argenv_resolve::InputResolveExt;
use cli::Contract as C;
use walleye_version_words::check;

fn main() {
    let r = C::parse_and_lint(argenv_resolve::OnProblems::FailOnError);
    if C::HELP.get_from(&r).unwrap_or(false) {
        print!("{}", cli::usage());
        return;
    }
    let root = C::ROOT.get_from(&r).unwrap_or_else(|| ".".into());
    let tool = C::TOOL.get_from(&r).unwrap_or_else(|| "osfact".into());
    let allowed = C::ALLOWED
        .get_from(&r)
        .unwrap_or_else(|| "tests/host/version-words-allowed.toml".into());
    let (text, ok) = check(&root, &tool, &allowed);
    print!("{text}");
    if !ok {
        std::process::exit(1);
    }
}
