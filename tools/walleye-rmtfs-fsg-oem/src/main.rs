//! walleye-rmtfs-fsg-oem: the modem image's rmtfs answers the two fsg_oem names from the fsg copy.

mod cli;

use argenv_resolve::InputResolveExt;
use cli::Contract as C;
use std::path::PathBuf;
use walleye_rmtfs_fsg_oem::{check, Inputs, Verdict};

fn main() {
    let r = C::parse_and_lint(argenv_resolve::OnProblems::FailOnError);
    if C::HELP.get_from(&r).unwrap_or(false) {
        print!("{}", cli::usage());
        return;
    }
    let inputs = Inputs {
        rmtfs: C::RMTFS.get_from(&r).map(PathBuf::from),
        storage_open: C::STORAGE_OPEN.get_from(&r).map(PathBuf::from),
        storage: C::STORAGE.get_from(&r).map(PathBuf::from),
        qemu: C::QEMU.get_from(&r).map(PathBuf::from),
    };
    let (text, verdict) = check(&inputs);
    print!("{text}");
    std::process::exit(match verdict {
        Verdict::Pass => 0,
        Verdict::Fail => 1,
        Verdict::Skip => 2,
    });
}
