// SPDX-License-Identifier: MIT OR Apache-2.0
//! walleye-dtb-overlay-targets: does every label the vendor dtbo overlay targets name an empty stub in a dtb?

mod cli;

use argenv_resolve::InputResolveExt;
use cli::Contract as C;
use std::process::exit;
use walleye_dtb_overlay_targets::run;

fn main() {
    let r = C::parse_and_lint(argenv_resolve::OnProblems::FailOnError);
    if C::HELP.get_from(&r).unwrap_or(false) {
        print!("{}", cli::usage());
        return;
    }
    let need = |v: Option<String>, name: &str| {
        v.unwrap_or_else(|| {
            eprintln!("walleye-dtb-overlay-targets: --{name} is required");
            exit(2);
        })
    };
    let idx = C::IDX.get_from(&r).unwrap_or_else(|| "3".into());
    let idx: usize = idx.parse().unwrap_or_else(|_| {
        eprintln!("walleye-dtb-overlay-targets: --idx {idx} is not a number");
        exit(2);
    });
    let dtc = C::DTC.get_from(&r).unwrap_or_else(|| "dtc".into());
    match run(
        &need(C::DTB.get_from(&r), "dtb"),
        &need(C::DTBO.get_from(&r), "dtbo"),
        &need(C::ALLOW.get_from(&r), "allow"),
        idx,
        &dtc,
    ) {
        Ok((line, pass)) => {
            println!("{line}");
            exit(if pass { 0 } else { 1 });
        }
        Err(e) => {
            println!("fail walleye-dtb-overlay-targets-stubbed {e}");
            exit(1);
        }
    }
}
