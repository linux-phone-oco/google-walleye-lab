//! walleye-slot-mark: each command is one call below; `mark`'s steps are in mark.rs.

use argenv_resolve::InputResolveExt;
use std::path::PathBuf;
use walleye_slot_mark::cli::{usage, Command, Contract as C};
use walleye_slot_mark::mark::{mark, Run};
use walleye_slot_mark::reads::{check, dump, judge, restart, Judge, UNREAD};

fn main() {
    // an unknown flag stops here, before anything is read or written
    let r = C::parse_and_lint(argenv_resolve::OnProblems::FailOnError);
    if C::HELP.get_from(&r).unwrap_or(false) {
        print!("{}", usage());
        return;
    }
    let path = |given: Option<String>, default: &str| {
        PathBuf::from(given.unwrap_or_else(|| default.into()))
    };
    let need = |given: Option<String>, flag: &str| -> PathBuf {
        match given {
            Some(value) => PathBuf::from(value),
            None => {
                eprintln!("walleye-slot-mark: {flag} is required\n\n{}", usage());
                std::process::exit(UNREAD);
            }
        }
    };
    let disks = || path(C::DISKS.get_from(&r), "/dev");
    let code = match C::command(&r) {
        Some(Command::Mark) => mark(&Run {
            disks: disks(),
            folder: path(C::DIR.get_from(&r), "/run/walleye-slot-mark.run"),
            qbootctl: path(C::QBOOTCTL.get_from(&r), "/run/qbootctl"),
        }),
        Some(Command::Restart) => restart(
            &disks(),
            &need(C::AGAINST.get_from(&r), "--against"),
            &path(C::OUT.get_from(&r), "/run/walleye-slot-mark.restart"),
        ),
        Some(Command::Dump) => dump(&disks(), &need(C::OUT.get_from(&r), "--out")),
        Some(Command::Check) => check(&need(C::DUMPS.get_from(&r), "--dumps")),
        Some(Command::Judge_) => match C::KIND.get_from(&r).as_deref().and_then(Judge::of) {
            Some(kind) => judge(
                kind,
                &need(C::BEFORE.get_from(&r), "--before"),
                &need(C::AFTER.get_from(&r), "--after"),
            ),
            None => {
                eprintln!(
                    "walleye-slot-mark: judge needs flash, mark or restart\n\n{}",
                    usage()
                );
                UNREAD
            }
        },
        None => {
            eprintln!("walleye-slot-mark: a command is required\n\n{}", usage());
            UNREAD
        }
    };
    std::process::exit(code);
}
