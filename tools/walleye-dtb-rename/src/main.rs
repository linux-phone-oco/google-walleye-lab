// SPDX-License-Identifier: MIT OR Apache-2.0
//! walleye-dtb-rename: one node of a dtb under a new name.

mod cli;

use argenv_resolve::InputResolveExt;
use cli::Contract as C;
use walleye_dtb_rename::{rename, Job};

fn main() {
    let r = C::parse_and_lint(argenv_resolve::OnProblems::FailOnError);
    if C::HELP.get_from(&r).unwrap_or(false) {
        print!("{}", cli::usage());
        return;
    }
    let need = |v: Option<String>, name: &str| {
        v.unwrap_or_else(|| {
            eprintln!("walleye-dtb-rename: --{name} is required");
            std::process::exit(2);
        })
    };
    let job = Job {
        base: need(C::BASE.get_from(&r), "base"),
        path: need(C::PATH.get_from(&r), "path"),
        name: need(C::NAME.get_from(&r), "name"),
        out: need(C::OUT.get_from(&r), "out"),
        dtc: C::DTC.get_from(&r).unwrap_or_else(|| "dtc".into()),
    };
    if let Err(e) = rename(&job) {
        eprintln!("walleye-dtb-rename: {e}");
        std::process::exit(1);
    }
}
