//! walleye-modem-logs-whole's invocation surface, declared once with argenv.
//!   walleye-modem-logs-whole --rmtfs FILE --qrtr-ns FILE --tqftpserv FILE --diag-router FILE [--qemu FILE] [--wait-ms N]
//! The four files take the environment names build/build-modem-ramdisk.sh reads (RMTFS, QRTR_NS, TQFTPSERV, DIAG_ROUTER).

use argenv_resolve::*;

contract! {
    RMTFS: String = Input {
        key: "rmtfs",
        ty: Type::String,
        arg: Some(Arg { value_name: "FILE", ..Arg::long("rmtfs") }),
        env: Some(Env::new("RMTFS")),
        summary: "The built rmtfs (build/modem-tools.nix: OUT/bin/rmtfs).",
        ..Input::EMPTY
    };

    QRTR_NS: String = Input {
        key: "qrtr_ns",
        ty: Type::String,
        arg: Some(Arg { value_name: "FILE", ..Arg::long("qrtr-ns") }),
        env: Some(Env::new("QRTR_NS")),
        summary: "The built qrtr-ns (OUT/bin/qrtr-ns of qrtr).",
        ..Input::EMPTY
    };

    TQFTPSERV: String = Input {
        key: "tqftpserv",
        ty: Type::String,
        arg: Some(Arg { value_name: "FILE", ..Arg::long("tqftpserv") }),
        env: Some(Env::new("TQFTPSERV")),
        summary: "The built tqftpserv (OUT/bin/tqftpserv).",
        ..Input::EMPTY
    };

    DIAG_ROUTER: String = Input {
        key: "diag_router",
        ty: Type::String,
        arg: Some(Arg { value_name: "FILE", ..Arg::long("diag-router") }),
        env: Some(Env::new("DIAG_ROUTER")),
        summary: "The built diag-router (OUT/bin/diag-router).",
        ..Input::EMPTY
    };

    QEMU: String = Input {
        key: "qemu",
        ty: Type::String,
        arg: Some(Arg { value_name: "FILE", ..Arg::long("qemu") }),
        env: Some(Env::new("WALLEYE_MODEM_LOGS_WHOLE_QEMU")),
        summary: "The user-mode emulator the files run under (the lab: bin/qemu-aarch64 of `nix-build --no-out-link build/qemu.nix`); without it each file is run as it is.",
        ..Input::EMPTY
    };

    BUSYBOX: String = Input {
        key: "busybox",
        ty: Type::String,
        arg: Some(Arg { value_name: "FILE", ..Arg::long("busybox") }),
        env: Some(Env::new("BUSYBOX")),
        summary: "The image's busybox, whose awk times the lines (with --log-timed; build/build-modem-ramdisk.sh reads the same BUSYBOX).",
        ..Input::EMPTY
    };

    LOG_TIMED: String = Input {
        key: "log_timed",
        ty: Type::String,
        arg: Some(Arg { value_name: "FILE", ..Arg::long("log-timed") }),
        env: Some(Env::new("WALLEYE_MODEM_LOGS_WHOLE_LOG_TIMED")),
        summary: "The image's build/initramfs-modem/log-timed.awk: with --busybox, each probe's stdout passes `busybox awk -f FILE` as modem-up sends it, and every line must carry a time.",
        ..Input::EMPTY
    };

    WAIT_MS: i64 = Input {
        key: "wait_ms",
        ty: Type::Int,
        arg: Some(Arg { value_name: "N", ..Arg::long("wait-ms") }),
        env: Some(Env::new("WALLEYE_MODEM_LOGS_WHOLE_WAIT_MS")),
        summary: "The longest wait for a probe's lines, in milliseconds (default: 5000).",
        ..Input::EMPTY
    };

    HELP: bool = Input {
        key: "help",
        ty: Type::Bool,
        arg: Some(Arg { short: Some('h'), ..Arg::long("help") }),
        summary: "Print this usage and stop.",
        ..Input::EMPTY
    };
}

/// The usage `--help` prints, read from the declaration above.
pub fn usage() -> String {
    let mut out = String::from(
        "Usage: walleye-modem-logs-whole --rmtfs FILE --qrtr-ns FILE --tqftpserv FILE --diag-router FILE [--qemu FILE] [--busybox FILE --log-timed FILE] [--wait-ms N]\n\nRun each daemon's stdout probe with stdout in a file and read the file while the daemon still runs: both lines must be there. Then the same without the line buffering: the second line must not be. With --busybox and --log-timed the stdout passes the image's timer first, and every line must start with a time of this machine's uptime.\nPrints `ok|FAIL DAEMON MODE: what was read` per reading, then `pass|fail|skip walleye-modem-logs-whole host DETAIL`; exit 0, 1 or 2.\n\nArguments:\n",
    );
    for r in &Contract::records() {
        let sig = r.usage();
        if !sig.is_empty() {
            out.push_str(&format!(
                "  {sig:<24} {}\n",
                r.summary.clone().unwrap_or_default()
            ));
        }
    }
    out
}
