//! walleye-modem-logs-whole: each daemon of the modem image writes its stdout a line at a time.

mod cli;

use argenv_resolve::InputResolveExt;
use cli::Contract as C;
use std::path::PathBuf;
use std::time::Duration;
use walleye_modem_logs_whole::{check, Daemon, Verdict, DEFAULT_WAIT_MS};

fn main() {
    let r = C::parse_and_lint(argenv_resolve::OnProblems::FailOnError);
    if C::HELP.get_from(&r).unwrap_or(false) {
        print!("{}", cli::usage());
        return;
    }
    let daemons = [
        Daemon::new("rmtfs", C::RMTFS.get_from(&r)),
        Daemon::new("qrtr-ns", C::QRTR_NS.get_from(&r)),
        Daemon::new("tqftpserv", C::TQFTPSERV.get_from(&r)),
        Daemon::new("diag-router", C::DIAG_ROUTER.get_from(&r)),
    ];
    let qemu = C::QEMU.get_from(&r).map(PathBuf::from);
    let wait = match C::WAIT_MS.get_from(&r) {
        None => DEFAULT_WAIT_MS,
        Some(n) => match u64::try_from(n) {
            Ok(m) if m >= 1 => m,
            _ => {
                eprintln!("walleye-modem-logs-whole: --wait-ms must be 1 or more, not {n}");
                std::process::exit(2);
            }
        },
    };
    let (text, verdict) = check(&daemons, qemu.as_deref(), Duration::from_millis(wait));
    print!("{text}");
    std::process::exit(match verdict {
        Verdict::Pass => 0,
        Verdict::Fail => 1,
        Verdict::Skip => 2,
    });
}
