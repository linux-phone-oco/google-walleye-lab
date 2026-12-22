//! The timed reading proves itself on a program built from the lab's own line-buffering source and on
//! timers built here with the machine's C compiler: one that does what build/initramfs-modem/log-timed.awk
//! does (the awk itself is read with the image's busybox in the lab, by build/build-modem-ramdisk.sh:
//! research/modem-calls/2026-12-23-fsg-oem-timed), and one for each way a log can lack its time.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;
use walleye_modem_logs_whole::{
    check_through, judge, probe_through, timed_line, timer, Daemon, Mode, Verdict,
};

const WAIT: Duration = Duration::from_millis(3000);
const QUIET_MAIN: &str = "#include <unistd.h>\nint main(void) { for (;;) pause(); }\n";
/// What log-timed.awk does, in C: each line out at once behind /proc/uptime's first number, right-aligned in 12.
const TIMES_FROM_UPTIME: &str = "#include <stdio.h>\nint main(void) { char l[512], u[64]; while (fgets(l, sizeof l, stdin)) { FILE *f = fopen(\"/proc/uptime\", \"r\"); if (!f || fscanf(f, \"%63s\", u) != 1) return 1; fclose(f); printf(\"[%12s] %s\", u, l); fflush(stdout); } return 0; }\n";
/// A timer that passes the lines on as they are: the logs as they were before this change.
const NO_TIME: &str = "#include <stdio.h>\nint main(void) { char l[512]; while (fgets(l, sizeof l, stdin)) { fputs(l, stdout); fflush(stdout); } return 0; }\n";
/// A timer whose clock is not this machine's uptime (a count from its own start, as busybox `ts -s` gives).
const OWN_CLOCK: &str = "#include <stdio.h>\nint main(void) { char l[512]; while (fgets(l, sizeof l, stdin)) { printf(\"[%12s] %s\", \"0.00\", l); fflush(stdout); } return 0; }\n";
/// A timer that holds its lines back until its input ends: timed, but not whole while the daemon runs.
const HOLDS_BACK: &str = "#include <stdio.h>\nint main(void) { static char b[65536]; char l[512]; setvbuf(stdout, b, _IOFBF, sizeof b); while (fgets(l, sizeof l, stdin)) printf(\"[%12s] %s\", \"0.00\", l); return 0; }\n";

fn built(name: &str, main_c: &str, with_shim: bool) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(&dir).expect("the test's folder");
    let main_file = dir.join("main.c");
    std::fs::write(&main_file, main_c).expect("main.c written");
    let program = dir.join("program");
    let mut cc = Command::new("cc");
    cc.args(["-Wall", "-Werror", "-o"])
        .arg(&program)
        .arg(&main_file);
    if with_shim {
        cc.arg(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../build/modem-tools-stdout-line-buffered.c"),
        );
    }
    assert!(cc.status().expect("cc is on the machine").success());
    program
}

fn argv(program: PathBuf) -> Vec<OsString> {
    vec![program.into_os_string()]
}

#[test]
fn through_a_timer_that_reads_the_uptime_both_lines_are_there_timed_while_it_runs() {
    let daemon = built("timed-daemon", QUIET_MAIN, true);
    let through = argv(built("timed-uptime", TIMES_FROM_UPTIME, false));
    let reading = probe_through(&daemon, None, Mode::LineBuffered, WAIT, Some(&through))
        .expect("the probe ran");
    assert_eq!(
        judge(Mode::LineBuffered, &reading),
        (
            true,
            "both probe lines in the file while it ran, the probe at its wait, every line after this machine's uptime".into()
        ),
        "{reading:?}"
    );
    for line in reading.text.lines() {
        assert!(timed_line(line).is_some(), "{line}");
    }
    // and the fault as it was is still seen through the timer
    let cut = probe_through(&daemon, None, Mode::LibcDefault, WAIT, Some(&through))
        .expect("the probe ran");
    assert!(judge(Mode::LibcDefault, &cut).0, "{cut:?}");
    assert!(!judge(Mode::LineBuffered, &cut).0, "{cut:?}");
}

#[test]
fn lines_without_a_time_fail() {
    let daemon = built("untimed-daemon", QUIET_MAIN, true);
    let through = argv(built("untimed-timer", NO_TIME, false));
    let reading = probe_through(&daemon, None, Mode::LineBuffered, WAIT, Some(&through))
        .expect("the probe ran");
    assert_eq!(
        judge(Mode::LineBuffered, &reading),
        (
            false,
            "no probe line in the file while it ran, the probe never said ready, 3 line(s) without a time of the reading's span".into()
        )
    );
}

#[test]
fn a_time_that_is_not_this_machines_uptime_fails() {
    let daemon = built("own-clock-daemon", QUIET_MAIN, true);
    let through = argv(built("own-clock-timer", OWN_CLOCK, false));
    let reading = probe_through(&daemon, None, Mode::LineBuffered, WAIT, Some(&through))
        .expect("the probe ran");
    let (good, what) = judge(Mode::LineBuffered, &reading);
    assert!(!good, "{what}");
    assert!(
        what.ends_with("3 line(s) without a time of the reading's span"),
        "{what}"
    );
}

#[test]
fn a_timer_that_holds_its_lines_back_fails() {
    let daemon = built("held-daemon", QUIET_MAIN, true);
    let through = argv(built("held-timer", HOLDS_BACK, false));
    let reading = probe_through(
        &daemon,
        None,
        Mode::LineBuffered,
        Duration::from_millis(500),
        Some(&through),
    )
    .expect("the probe ran");
    assert_eq!(reading.text, "");
    assert!(!judge(Mode::LineBuffered, &reading).0);
}

/// The layout is the image's: the first line is what its busybox awk printed with log-timed.awk on the
/// lab host (research/modem-calls/2026-12-23-fsg-oem-timed/awk.txt); dmesg's own lines have the same width.
#[test]
fn a_timed_line_is_the_awks_layout_and_nothing_else() {
    let captured = include_str!("../../../research/modem-calls/2026-12-23-fsg-oem-timed/awk.txt");
    assert_eq!(
        captured.lines().map(timed_line).collect::<Vec<_>>(),
        [Some((2431.47, "one")), Some((2431.47, "two words"))]
    );
    assert_eq!(
        timed_line(
            "[   24.259086] remoteproc remoteproc0: remote processor 4080000.remoteproc is now up"
        ),
        Some((
            24.259086,
            "remoteproc remoteproc0: remote processor 4080000.remoteproc is now up"
        ))
    );
    for not_timed in [
        "two words",
        "[1997.67] two words",
        "[     1997.67]two words",
        "[         soon] two words",
        "[RMTFS] open /boot/modem_fs1 => 0 (0:0)",
    ] {
        assert_eq!(timed_line(not_timed), None, "{not_timed}");
    }
}

#[test]
fn the_whole_check_through_a_timer_passes_and_names_the_daemon_whose_lines_lack_a_time() {
    let daemon = built("check-timed-daemon", QUIET_MAIN, true);
    let four = ["rmtfs", "qrtr-ns", "tqftpserv", "diag-router"]
        .map(|name| Daemon::new(name, Some(daemon.display().to_string())));
    let good = argv(built("check-timed-uptime", TIMES_FROM_UPTIME, false));
    let (text, verdict) = check_through(&four, None, WAIT, Some(&good));
    assert_eq!(verdict, Verdict::Pass, "{text}");
    assert_eq!(
        text.lines()
            .filter(
                |l| l.starts_with("ok  ") && l.ends_with("every line after this machine's uptime")
            )
            .count(),
        8,
        "{text}"
    );
    let bad = argv(built("check-timed-none", NO_TIME, false));
    let (text, verdict) = check_through(&four, None, Duration::from_millis(500), Some(&bad));
    assert_eq!(verdict, Verdict::Fail, "{text}");
    assert!(text.contains("FAIL rmtfs line-buffered: "), "{text}");
}

#[test]
fn the_timer_is_the_emulator_the_busybox_and_the_awk_file_as_modem_up_calls_it() {
    let (q, b, l) = (Path::new("/q"), Path::new("/b"), Path::new("/l.awk"));
    assert_eq!(timer(Some(q), b, l), ["/q", "/b", "awk", "-f", "/l.awk"]);
    assert_eq!(timer(None, b, l), ["/b", "awk", "-f", "/l.awk"]);
    let modem_up = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../build/initramfs-modem/modem-up"),
    )
    .expect("modem-up is read");
    assert_eq!(
        modem_up
            .lines()
            .filter(|l| l.starts_with("setsid ")
                && l.contains(" 2>&1 | setsid awk -f /bin/log-timed.awk > /tmp/"))
            .count(),
        4,
        "each of the four daemons' lines passes the timer"
    );
}

#[test]
fn one_timer_file_without_the_other_is_a_skip() {
    let program = env!("CARGO_BIN_EXE_walleye-modem-logs-whole");
    let out = Command::new(program)
        .args(["--busybox", "/bin/sh"])
        .env_remove("WALLEYE_MODEM_LOGS_WHOLE_LOG_TIMED")
        .output()
        .expect("it ran");
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "skip walleye-modem-logs-whole host --busybox without --log-timed: not known yet\n"
    );
}
