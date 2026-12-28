//! reserved-ranges: each command is one call below.

use argenv_resolve::InputResolveExt;
use reserved_ranges::cli::{usage, Command, Contract as C};
use reserved_ranges::{compare, cut, Asked, UNREAD};
use std::path::PathBuf;

fn main() {
    // an unknown flag stops here, before anything is read
    let r = C::parse_and_lint(argenv_resolve::OnProblems::FailOnError);
    if C::HELP.get_from(&r).unwrap_or(false) {
        print!("{}", usage());
        return;
    }
    let need = |given: Option<String>, flag: &str| -> PathBuf {
        match given {
            Some(value) => PathBuf::from(value),
            None => {
                eprintln!("reserved-ranges: {flag} is required\n\n{}", usage());
                std::process::exit(UNREAD);
            }
        }
    };
    let asked = |label: Option<String>| Asked {
        name: C::NAME
            .get_from(&r)
            .unwrap_or_else(|| "reserved-ranges".into()),
        label: label.unwrap_or_else(|| "dtb".into()),
    };
    let code = match C::command(&r) {
        Some(Command::Compare) => compare::run(&compare::Files {
            ours: need(C::OURS.get_from(&r), "--ours"),
            phone: need(C::PHONE.get_from(&r), "--phone"),
            exceptions: C::EXCEPTIONS.get_from(&r).map(PathBuf::from),
            known_gap: C::KNOWN_GAP.get_from(&r).map(PathBuf::from),
            asked: asked(C::LABEL.get_from(&r)),
        }),
        Some(Command::Cut) => cut::print(
            &need(C::PHONE.get_from(&r), "--phone"),
            &need(C::KEEP.get_from(&r), "--keep"),
        ),
        Some(Command::CheckCut) => cut::check(
            &need(C::CUT_FILE.get_from(&r), "--cut"),
            &need(C::KEEP.get_from(&r), "--keep"),
            &asked(C::CUT_FILE.get_from(&r)),
        ),
        None => {
            eprintln!("reserved-ranges: a command is required\n\n{}", usage());
            UNREAD
        }
    };
    std::process::exit(code);
}
