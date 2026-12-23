//! The check proves itself on programs built here from the lab's own source
//! (build/modem-tools-stdout-line-buffered.c, the object build/modem-tools.nix links into the daemons),
//! with the machine's C compiler: every reading below is measured, none is typed.
//! The C library here may be glibc, which holds even the first line back; the daemons' musl is read in
//! the lab, on the built files (research/modem-calls/2026-12-20-modem-tools-logs-whole).

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;
use walleye_modem_logs_whole::{check, judge, probe, Daemon, Mode, Verdict};

const WAIT: Duration = Duration::from_millis(3000);
/// A main the probe never lets run: it would wait without a word.
const QUIET_MAIN: &str = "#include <unistd.h>\nint main(void) { for (;;) pause(); }\n";
/// A program that says all three lines and ends: its file is whole, but it is not a running daemon.
const SAYS_AND_ENDS: &str = "#include <stdio.h>\nint main(void) { puts(\"stdout-probe: line 1\"); puts(\"stdout-probe: line 2\"); puts(\"stdout-probe: ready\"); return 0; }\n";
/// The same lines past stdio, then 50 ms more before its end: at `ready` it still runs, a daemon it is not.
const SAYS_LINGERS_AND_ENDS: &str = "#include <unistd.h>\nint main(void) { if (write(1, \"stdout-probe: line 1\\nstdout-probe: line 2\\nstdout-probe: ready\\n\", 62) < 0) return 1; usleep(50000); return 0; }\n";
/// A program that cannot do its work: one line to stderr and status 3, as an emulator without its file.
const COMPLAINS: &str =
    "#include <stdio.h>\nint main(void) { fputs(\"no such emulator\\n\", stderr); return 3; }\n";
/// What musl does with a file's stdout, made by hand on any C library: the first line out at once, the
/// second held in the buffer, then the probe's ready past stdio and its wait.
const FIRST_LINE_ONLY: &str = "#include <stdio.h>\n#include <unistd.h>\nint main(void) { static char b[4096]; setvbuf(stdout, b, _IOFBF, sizeof b); puts(\"stdout-probe: line 1\"); fflush(stdout); puts(\"stdout-probe: line 2\"); if (write(1, \"stdout-probe: ready\\n\", 20) < 0) return 1; for (;;) pause(); }\n";
/// A line cut before its end: the second line without its newline, pushed out past the buffer.
const SECOND_LINE_CUT: &str = "#include <unistd.h>\nint main(void) { if (write(1, \"stdout-probe: line 1\\nstdout-probe: ready\\nstdout-probe: line 2\", 61) < 0) return 1; for (;;) pause(); }\n";

fn shim() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../build/modem-tools-stdout-line-buffered.c")
}

/// Compile `main_c`, with the lab's line-buffering source when `with_shim`, into a program of this test's own.
fn built(name: &str, main_c: &str, with_shim: bool) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(&dir).expect("the test's folder");
    let main_file = dir.join("main.c");
    std::fs::write(&main_file, main_c).expect("main.c written");
    let program = dir.join("program");
    let mut cc = Command::new("cc");
    cc.arg("-Wall")
        .arg("-Werror")
        .arg("-o")
        .arg(&program)
        .arg(&main_file);
    if with_shim {
        cc.arg(shim());
    }
    let status = cc
        .status()
        .expect("a C compiler named cc is on the machine");
    assert!(status.success(), "cc built {name}");
    program
}

#[test]
fn a_program_with_the_line_buffering_has_both_lines_in_its_file_while_it_runs() {
    let program = built("with-shim", QUIET_MAIN, true);
    let reading = probe(&program, None, Mode::LineBuffered, WAIT).expect("the probe ran");
    assert_eq!(
        judge(Mode::LineBuffered, &reading),
        (
            true,
            "both probe lines in the file while it ran, the probe at its wait".into()
        )
    );
}

#[test]
fn without_the_line_buffering_the_second_line_is_not_in_the_file_and_that_is_seen() {
    let program = built("libc-default", QUIET_MAIN, true);
    let reading = probe(&program, None, Mode::LibcDefault, WAIT).expect("the probe ran");
    assert!(
        reading.text.contains("stdout-probe: ready\n") && !reading.text.contains("line 2"),
        "the probe got to its wait and the C library holds line 2 back: {reading:?}"
    );
    assert!(judge(Mode::LibcDefault, &reading).0);
    // the same reading, had it come from the image's mode, is a cut log
    let (good, what) = judge(Mode::LineBuffered, &reading);
    assert!(!good, "a cut log passed: {what}");
}

#[test]
fn a_first_line_out_and_a_second_held_back_is_the_fault_whatever_the_c_library() {
    let program = built("first-line-only", FIRST_LINE_ONLY, false);
    let reading = probe(&program, None, Mode::LibcDefault, WAIT).expect("the program ran");
    assert_eq!(
        judge(Mode::LibcDefault, &reading),
        (
            true,
            "the first probe line only in the file while it ran, the probe at its wait".into()
        )
    );
    assert_eq!(
        judge(Mode::LineBuffered, &reading),
        (
            false,
            "the first probe line only in the file while it ran, the probe at its wait".into()
        )
    );
}

#[test]
fn a_second_line_cut_before_its_end_is_not_that_line() {
    let program = built("second-line-cut", SECOND_LINE_CUT, false);
    let reading = probe(&program, None, Mode::LineBuffered, WAIT).expect("the program ran");
    assert!(
        reading.text.ends_with("stdout-probe: line 2"),
        "{reading:?}"
    );
    assert!(!judge(Mode::LineBuffered, &reading).0);
}

#[test]
fn a_program_built_without_the_object_fails_in_both_modes() {
    let program = built("no-shim", QUIET_MAIN, false);
    for mode in [Mode::LineBuffered, Mode::LibcDefault] {
        let reading = probe(&program, None, mode, Duration::from_millis(500)).expect("it ran");
        assert_eq!(
            judge(mode, &reading),
            (
                false,
                "no probe line in the file while it ran, the probe never said ready".into()
            )
        );
    }
}

#[test]
fn a_value_that_is_no_mode_is_no_probe() {
    // the daemons must not stop before main because the variable happens to be set to something else
    let program = built("other-value", SAYS_AND_ENDS, true);
    for value in ["", "1", "line-buffered "] {
        let out = Command::new(&program)
            .env("WALLEYE_STDOUT_PROBE", value)
            .output()
            .expect("the program ran");
        assert!(out.status.success(), "main ran and ended with {value:?}");
    }
}

#[test]
fn lines_left_by_a_program_that_ended_are_not_a_running_daemons() {
    let program = built("says-and-ends", SAYS_AND_ENDS, false);
    for mode in [Mode::LineBuffered, Mode::LibcDefault] {
        let reading = probe(&program, None, mode, WAIT).expect("the program ran");
        assert_eq!(
            judge(mode, &reading),
            (
                false,
                "both probe lines in the file after it had ended, the probe at its wait".into()
            )
        );
    }
}

/// The fault of #2053's CI run: the probe read `ready` while the program was still on its way out and
/// called it running. A program is running only if it still is a settle after its `ready`.
#[test]
fn a_program_still_ending_when_its_ready_is_read_is_not_a_running_daemon() {
    let program = built("says-lingers-and-ends", SAYS_LINGERS_AND_ENDS, false);
    let reading = probe(&program, None, Mode::LineBuffered, WAIT).expect("the program ran");
    assert_eq!(
        judge(Mode::LineBuffered, &reading),
        (
            false,
            "both probe lines in the file after it had ended, the probe at its wait".into()
        )
    );
}

/// Built by the compiler like the others, never a script this test writes and runs: a file a test's thread
/// holds open for writing while another forks is refused as 'Text file busy' (tools/walleye-rmtfs-fsg-oem).
#[test]
fn a_program_that_cannot_start_says_why_in_the_fail_line() {
    let program = built("complains", COMPLAINS, false);
    let reading = probe(&program, None, Mode::LineBuffered, WAIT).expect("the program ran");
    assert_eq!(
        judge(Mode::LineBuffered, &reading),
        (
            false,
            "no probe line in the file after it had ended, the probe never said ready; it said: no such emulator".into()
        )
    );
}

#[test]
fn the_whole_check_passes_four_good_files_and_fails_when_one_lacks_the_object() {
    let good = built("check-good", QUIET_MAIN, true);
    let bad = built("check-bad", QUIET_MAIN, false);
    let four = |last: &Path| {
        ["rmtfs", "qrtr-ns", "tqftpserv", "diag-router"].map(|name| {
            let file = if name == "diag-router" { last } else { &good };
            Daemon::new(name, Some(file.display().to_string()))
        })
    };
    let (text, verdict) = check(&four(&good), None, WAIT);
    assert_eq!(verdict, Verdict::Pass, "{text}");
    assert_eq!(
        text.lines().filter(|l| l.starts_with("ok  ")).count(),
        8,
        "{text}"
    );

    let (text, verdict) = check(&four(&bad), None, Duration::from_millis(500));
    assert_eq!(verdict, Verdict::Fail, "{text}");
    for mode in ["line-buffered", "libc-default"] {
        assert!(
            text.contains(&format!(
                "FAIL diag-router {mode}: no probe line in the file while it ran, the probe never said ready"
            )),
            "{text}"
        );
    }
    assert!(text.ends_with("(the FAIL lines above)\n"), "{text}");
}

#[test]
fn a_file_that_is_not_there_is_a_skip_and_nothing_is_run() {
    let daemons = [
        Daemon::new("rmtfs", Some("/nonexistent/rmtfs".into())),
        Daemon::new("qrtr-ns", None),
    ];
    let (text, verdict) = check(&daemons, None, WAIT);
    assert_eq!(verdict, Verdict::Skip);
    assert_eq!(
        text,
        "skip walleye-modem-logs-whole host /nonexistent/rmtfs is not a file (rmtfs): not known yet\n"
    );
}

#[test]
fn the_probes_words_are_the_c_sources() {
    let c = std::fs::read_to_string(shim()).expect("the lab's source is read");
    for word in [
        "#define PROBE \"WALLEYE_STDOUT_PROBE\"",
        "#define READY \"stdout-probe: ready\\n\"",
        "printf(\"stdout-probe: line 1\\n\");",
        "printf(\"stdout-probe: line 2\\n\");",
        "strcmp(probe, \"libc-default\")",
        "strcmp(probe, \"line-buffered\")",
    ] {
        assert!(c.contains(word), "the source no longer has: {word}");
    }
}

#[test]
fn the_program_says_how_to_ask_it_and_skips_when_given_nothing() {
    let program = env!("CARGO_BIN_EXE_walleye-modem-logs-whole");
    let help = Command::new(program)
        .arg("--help")
        .output()
        .expect("--help ran");
    assert!(help.status.success());
    let text = String::from_utf8_lossy(&help.stdout);
    for word in [
        "--rmtfs FILE",
        "--qrtr-ns FILE",
        "--tqftpserv FILE",
        "--diag-router FILE",
        "--qemu FILE",
        "--wait-ms N",
    ] {
        assert!(text.contains(word), "--help lacks {word}: {text}");
    }
    let bare = Command::new(program)
        .env_remove("RMTFS")
        .env_remove("BUSYBOX")
        .env_remove("WALLEYE_MODEM_LOGS_WHOLE_LOG_TIMED")
        .output()
        .expect("the bare run ran");
    assert_eq!(bare.status.code(), Some(2));
    assert_eq!(
        String::from_utf8_lossy(&bare.stdout),
        "skip walleye-modem-logs-whole host no file given for rmtfs: not known yet\n"
    );
}
