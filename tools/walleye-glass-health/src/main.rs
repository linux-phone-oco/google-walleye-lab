//! walleye-glass-health: the glass read as a health check. The kernel log comes on standard input (the suite's
//! `klog`), the display from debugfs; a line per sign goes out (tests/health/base/glass-health.sh runs it).

mod cli;

use argenv_resolve::InputResolveExt;
use cli::Contract as C;
use std::io::Read;
use std::path::PathBuf;
use std::time::Duration;
use walleye_glass_health::{health, phone};

/// The seconds of one count when none is given: the attended read's (runs 52 and 53).
const WINDOW: u64 = 5;

fn main() {
    let r = C::parse_and_lint(argenv_resolve::OnProblems::FailOnError);
    if C::HELP.get_from(&r).unwrap_or(false) {
        print!("{}", cli::usage());
        return;
    }
    let root = PathBuf::from(
        C::ROOT
            .get_from(&r)
            .filter(|d| !d.is_empty())
            .unwrap_or_else(|| "/".into()),
    );
    let window = Duration::from_secs(C::WINDOW.get_from(&r).unwrap_or(WINDOW));
    let log = the_kernel_log();
    let display = phone::read(&root, |crc| phone::drain(crc, window));
    for line in health::judge(&display, &log) {
        println!("{line}");
    }
}

/// Standard input whole; what is not UTF-8 is replaced, never a reason to lose the log.
fn the_kernel_log() -> String {
    let mut bytes = Vec::new();
    // a log that stops half way is judged on what came
    let _ = std::io::stdin().read_to_end(&mut bytes);
    String::from_utf8_lossy(&bytes).into_owned()
}
