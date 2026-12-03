// SPDX-License-Identifier: MIT OR Apache-2.0
//! walleye-petter: the ramdisk's deadman. Every beat: enter the root once it is mounted, read the lease, and by
//! the rule (lib.rs) pet or restart the phone. It ends only by the restart.

mod cli;

use argenv_resolve::InputResolveExt;
use cli::Contract as C;

use walleye_petter::phone::{LeaseFiles, Phone, Standing};
use walleye_petter::{beat, Beat, Held, Limits, Written};

/// Where the lease and the watchdog are when the init's line does not say (cli.rs names the same in its usage).
const LEASE: &str = "/run/walleye/lease";
const WATCHDOG: &str = "/dev/watchdog";

fn main() {
    let r = C::parse_and_lint(argenv_resolve::OnProblems::FailOnError);
    if C::HELP.get_from(&r).unwrap_or(false) {
        print!("{}", cli::usage());
        return;
    }
    let limits = required(&r).unwrap_or_else(|why| refuse(&why));
    let pause = std::time::Duration::from_secs(C::BEAT.get_from(&r).unwrap_or(2).max(1));
    let mut standing = match C::ROOT.get_from(&r) {
        Some(root) => Standing::Ramdisk { root: root.into() },
        None => Standing::Root,
    };
    let lease = LeaseFiles::at(C::LEASE.get_from(&r).unwrap_or_else(|| LEASE.into()).into());
    let mut phone = Phone::open(
        C::WATCHDOG
            .get_from(&r)
            .unwrap_or_else(|| WATCHDOG.into())
            .into(),
    );
    let mut written = [Written::default(), Written::default()];
    let mut held = Held::default();
    loop {
        standing = entered(standing, &mut phone);
        let texts = lease.texts();
        let now = phone.uptime_s(); // after the read: a deadline written at the reach's end is not a second too far
        held = taken(held, &mut written, &texts, now, limits, &mut phone);
        match beat(now, held, limits) {
            Beat::Pet => phone.pet(),
            Beat::FallBack(why) => {
                phone.say(&format!("falling back at {} s: {why}", now.unwrap_or(0)));
                phone.fall_back();
                std::process::exit(1); // not restarted: the watchdog, no longer petted, bites
            }
        }
        std::thread::sleep(pause);
    }
}

fn required(r: &argenv_resolve::Resolution) -> Result<Limits, String> {
    match (
        C::WINDOW.get_from(r),
        C::HARD_LIMIT.get_from(r),
        C::LEASE_AHEAD.get_from(r),
    ) {
        (Some(window), Some(hard), Some(ahead)) => Limits::new(window, hard, ahead),
        _ => Err("--window, --hard-limit and --lease-ahead are required".into()),
    }
}

/// A petter that cannot start says so and ends 2: the init's line is wrong, and the image's tests read it.
fn refuse(why: &str) -> ! {
    eprintln!("walleye-petter: {why}\n\n{}", cli::usage());
    std::process::exit(2);
}

fn entered(standing: Standing, phone: &mut Phone) -> Standing {
    let was_outside = matches!(standing, Standing::Ramdisk { .. });
    match standing.entered_once_mounted() {
        Ok(Standing::Root) if was_outside => {
            phone.say(
                "entered the root: the lease is read there, and in the ramdisk while it is there",
            );
            Standing::Root
        }
        Ok(standing) => standing,
        Err((standing, e)) => {
            phone.say(&format!(
                "the root is mounted and could not be entered: {e}"
            ));
            standing
        }
    }
}

/// Take what the lease's places say now; the first lease and every refusal are said.
fn taken(
    held: Held,
    written: &mut [Written; 2],
    texts: &[Option<String>; 2],
    now: Option<u64>,
    limits: Limits,
    phone: &mut Phone,
) -> Held {
    let Some(now) = now else {
        return held;
    };
    let mut after = held;
    for (place, text) in written.iter_mut().zip(texts) {
        match place.read(text.as_deref(), now, limits) {
            Ok(deadline) => after = after.extended(deadline),
            Err(why) => phone.say(&format!("lease not taken: {why}")),
        }
    }
    if held == Held::default() && after != held {
        phone.say(&format!("lease taken at {now} s: {after}"));
    }
    after
}
