// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a petter line says, asked of the program's own declaration (cli::line): the lab's check of an image's init
//! asks this instead of reading the flags as text. Sources: cli.rs's declaration; the rule's refusals are lib.rs's.

use walleye_petter::cli::{line, LEASE, WATCHDOG};

fn args(text: &str) -> Vec<String> {
    text.split_whitespace().map(String::from).collect()
}

#[test]
fn a_line_is_read_with_its_defaults() {
    let l = line(&args(
        "--window 180 --hard-limit 900 --lease-ahead 120 --root /mm",
    ))
    .unwrap();
    assert_eq!(
        (
            l.limits.window_s(),
            l.limits.hard_s(),
            l.limits.lease_ahead_s()
        ),
        (180, 900, 120)
    );
    assert_eq!(l.root.as_deref(), Some("/mm"));
    assert_eq!(
        (l.lease.as_str(), l.watchdog.as_str(), l.beat_s),
        (LEASE, WATCHDOG, 2)
    );
}

#[test]
fn a_line_the_program_would_refuse_is_refused() {
    for (text, why) in [
        ("--window 180 --hard-limit 900", "required"),
        (
            "--window 180 --hard-limit 900 --lease-ahead 120 --rot /mm",
            "--rot",
        ),
        (
            "--window 180 --hard-limit 100 --lease-ahead 60",
            "past the window",
        ),
        (
            "--window 180 --hard-limit 900 --lease-ahead 900",
            "short of the hard limit",
        ),
        ("--window many --hard-limit 900 --lease-ahead 120", "window"),
    ] {
        let e = line(&args(text)).expect_err(text);
        assert!(e.contains(why), "{text}: {e}");
    }
}
