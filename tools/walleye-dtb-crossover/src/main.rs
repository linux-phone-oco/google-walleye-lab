// SPDX-License-Identifier: MIT OR Apache-2.0
//! walleye-dtb-crossover: one group of a known-good dtb's differences laid over another dtb.

mod cli;

use argenv_resolve::InputResolveExt;
use cli::Contract as C;
use walleye_dtb_crossover::{crossover, Job};

fn main() {
    let r = C::parse_and_lint(argenv_resolve::OnProblems::FailOnError);
    if C::HELP.get_from(&r).unwrap_or(false) {
        print!("{}", cli::usage());
        return;
    }
    let need = |v: Option<String>, name: &str| {
        v.unwrap_or_else(|| {
            eprintln!("walleye-dtb-crossover: --{name} is required");
            std::process::exit(2);
        })
    };
    let job = Job {
        base: need(C::BASE.get_from(&r), "base"),
        group: need(C::GROUP.get_from(&r), "group"),
        out: need(C::OUT.get_from(&r), "out"),
        include_dir: C::INCLUDE_DIR.get_from(&r),
        dtc: C::DTC.get_from(&r).unwrap_or_else(|| "dtc".into()),
    };
    if let Err(e) = crossover(&job) {
        eprintln!("walleye-dtb-crossover: {e}");
        std::process::exit(1);
    }
}
