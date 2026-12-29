//! reserved-ranges: each command is one call below.

use argenv_resolve::InputResolveExt;
use reserved_ranges::cli::{usage, Command, Contract as C};
use reserved_ranges::{compare, cut, supplies, tags, Asked, UNREAD};
use std::path::PathBuf;

/// The value of a flag the command cannot go without.
fn need<T>(given: Option<T>, flag: &str) -> T {
    given.unwrap_or_else(|| {
        eprintln!("reserved-ranges: {flag} is required\n\n{}", usage());
        std::process::exit(UNREAD);
    })
}

fn main() {
    // an unknown flag stops here, before anything is read
    let r = C::parse_and_lint(argenv_resolve::OnProblems::FailOnError);
    if C::HELP.get_from(&r).unwrap_or(false) {
        print!("{}", usage());
        return;
    }
    let file = |given: Option<String>, flag: &str| need(given.map(PathBuf::from), flag);
    let asked = |label: Option<String>| Asked {
        name: C::NAME
            .get_from(&r)
            .unwrap_or_else(|| "reserved-ranges".into()),
        label: label.unwrap_or_else(|| "dtb".into()),
    };
    let code = match C::command(&r) {
        Some(Command::Compare) => compare::run(&compare::Files {
            ours: file(C::OURS.get_from(&r), "--ours"),
            phone: file(C::PHONE.get_from(&r), "--phone"),
            exceptions: C::EXCEPTIONS.get_from(&r).map(PathBuf::from),
            known_gap: C::KNOWN_GAP.get_from(&r).map(PathBuf::from),
            asked: asked(C::LABEL.get_from(&r)),
        }),
        Some(Command::Supplies) => supplies::run(&supplies::Files {
            ours: file(C::OURS.get_from(&r), "--ours"),
            ours_node: need(C::OURS_NODE.get_from(&r), "--ours-node"),
            phone: file(C::PHONE.get_from(&r), "--phone"),
            phone_node: need(C::PHONE_NODE.get_from(&r), "--phone-node"),
            asked: asked(C::LABEL.get_from(&r)),
        }),
        Some(Command::Cut) => cut::print(
            &file(C::PHONE.get_from(&r), "--phone"),
            &file(C::KEEP.get_from(&r), "--keep"),
        ),
        Some(Command::CheckCut) => cut::check(
            &file(C::CUT_FILE.get_from(&r), "--cut"),
            &file(C::KEEP.get_from(&r), "--keep"),
            &asked(C::CUT_FILE.get_from(&r)),
        ),
        Some(Command::Tags) => tags::print(
            &file(C::DEVICE.get_from(&r), "--device"),
            &need(C::PROCEDURE.get_from(&r), "--procedure"),
        ),
        None => {
            eprintln!("reserved-ranges: a command is required\n\n{}", usage());
            UNREAD
        }
    };
    std::process::exit(code);
}
