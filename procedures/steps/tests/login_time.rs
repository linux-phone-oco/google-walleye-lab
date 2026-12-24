//! What boot-to-login a run's install.log says (walleye_tries::login_time), on lines captured from the phone's runs. The `reading login` line is the
//! root's check saying it (device.toml's [install.root] check); no run of the phone has said one yet. Its text is the line's own as it printed beside a
//! real sshd on the lab host (2026-12-24: `reading login: sshd listener started at 138921.19 s of kernel time, read at 138923.36 s`), with times of the
//! size of a boot's put in.

use walleye_tries::login_time::{of, LoginTime};

/// Run 59, debian-1 (research walleye-debian-1-run-59): the lines of ~/lab-material/walleye/debian-1-run-59-2026-12-24/install.log.this-run.txt.
const DEBIAN_RUN_59: &str = "\
[   63.9 s] > switch_root /mm /sbin/init
[   64.9 s] < (up to 60 s) shell status 0
[   64.9 s] > connect to the root over ssh (up to 60 s)
[   78.8 s] second: < ssh: connect to host 172.16.43.1 port 22: Connection refused
[   93.9 s] < connect root answered
[   94.3 s] < ---petter
";

/// Run 58's second start, proven-5's Alpine root (research walleye-proven-5-run-58).
const ALPINE_RUN_58: &str = "\
[   26.0 s] > switch_root /mm /sbin/init
[   26.1 s] < switch_root /mm /sbin/init
[   26.1 s] > connect to the root over ssh (up to 60 s)
[   39.7 s] < connect root answered
";

#[test]
fn the_kept_logs_of_both_roots_give_the_first_ssh_answer_after_switch_root() {
    for (name, log, seconds) in [
        ("debian", DEBIAN_RUN_59, 30.0),
        ("alpine", ALPINE_RUN_58, 13.7),
    ] {
        let LoginTime {
            first_answer_s,
            sshd,
        } = of(log).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(
            (first_answer_s - seconds).abs() < 0.01,
            "{name}: {first_answer_s}"
        );
        assert_eq!(sshd, None, "{name}");
    }
}

#[test]
fn a_run_whose_root_said_the_reading_gives_the_sshd_listener_after_switch_root() {
    // the second line was said at once: at 147.0 s of the run, read at 137.6 s of kernel time, so the kernel's clock began at 9.4 s of the run. The
    // first was said when its try ended, 40 s after its read, so it places switch_root earlier and is not taken.
    let log = format!(
        "{DEBIAN_RUN_59}[  134.3 s] < reading login: sshd listener started at 80.55 s of kernel time, read at 84.90 s\n\
         [  147.0 s] < reading login: sshd listener started at 80.55 s of kernel time, read at 137.60 s\n"
    );
    let sshd = of(&log).unwrap().sshd.expect("a reading");
    assert!((sshd.started_s - 80.55).abs() < 0.001);
    // switch_root was sent at 63.9 s of the run: 54.5 s of kernel time
    assert!(
        (sshd.switch_root_s - 54.5).abs() < 0.01,
        "{}",
        sshd.switch_root_s
    );
    assert!((sshd.after_switch_root_s() - 26.05).abs() < 0.01);
}

#[test]
fn a_reading_that_was_not_taken_is_none_and_a_log_of_two_runs_or_none_is_refused() {
    let unread = format!(
        "{DEBIAN_RUN_59}[   94.3 s] < reading login: not read: no sshd listener named by /run/sshd.pid\n"
    );
    assert_eq!(of(&unread).unwrap().sshd, None);
    let two = format!("{ALPINE_RUN_58}{ALPINE_RUN_58}");
    assert!(of(&two).unwrap_err().contains("more than one switch_root"));
    assert!(of("[    0.0 s] > open a second connection\n")
        .unwrap_err()
        .contains("no switch_root"));
    let cut: String = ALPINE_RUN_58
        .lines()
        .take(3)
        .map(|l| format!("{l}\n"))
        .collect();
    assert!(of(&cut).unwrap_err().contains("never answered"));
}
