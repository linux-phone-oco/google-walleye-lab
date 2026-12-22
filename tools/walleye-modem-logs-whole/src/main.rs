//! walleye-modem-logs-whole: each daemon of the modem image writes its stdout a line at a time.

mod cli;

use argenv_resolve::InputResolveExt;
use cli::Contract as C;
use std::ffi::OsString;
use std::path::Path;
use std::path::PathBuf;
use std::time::Duration;
use walleye_modem_logs_whole::{check_through, timer, Daemon, Verdict, DEFAULT_WAIT_MS};

/// The image's timer from its two files: none when neither is given; one without the other, or one
/// that is not a file, is said.
fn the_timer(
    qemu: Option<&Path>,
    busybox: Option<String>,
    log_timed: Option<String>,
) -> Result<Option<Vec<OsString>>, String> {
    match (busybox, log_timed) {
        (None, None) => Ok(None),
        (Some(b), Some(l)) => match [&b, &l].into_iter().find(|f| !Path::new(f).is_file()) {
            Some(f) => Err(format!("{f} is not a file (the timer)")),
            None => Ok(Some(timer(qemu, Path::new(&b), Path::new(&l)))),
        },
        (Some(_), None) => Err("--busybox without --log-timed".into()),
        (None, Some(_)) => Err("--log-timed without --busybox".into()),
    }
}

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
    let timer = match the_timer(
        qemu.as_deref(),
        C::BUSYBOX.get_from(&r),
        C::LOG_TIMED.get_from(&r),
    ) {
        Ok(timer) => timer,
        Err(missing) => {
            println!("skip walleye-modem-logs-whole host {missing}: not known yet");
            std::process::exit(2);
        }
    };
    let (text, verdict) = check_through(
        &daemons,
        qemu.as_deref(),
        Duration::from_millis(wait),
        timer.as_deref(),
    );
    print!("{text}");
    std::process::exit(match verdict {
        Verdict::Pass => 0,
        Verdict::Fail => 1,
        Verdict::Skip => 2,
    });
}
