//! The judge of a start from storage on what real QEMU starts left: the four that end at the petter's window or
//! before (research/walleye-bootimage/2026-12-27-default-system-a/vm) and the one kept past it with a stand-in
//! watchdog (2026-12-28-self-start-10-vm-kept/vm), each set with its plan beside it. Each failing case is a captured
//! start with one thing of it changed, named in the test. No QEMU here.

use walleye_enter_qemu::start::{judge, kept_long_enough, Case, ItsPlan, Pets, Seen, CASES};

const PLAN: &str = include_str!(
    "../../../research/walleye-bootimage/2026-12-27-default-system-a/install-steps.toml"
);

const KEPT_PLAN: &str = include_str!(
    "../../../research/walleye-bootimage/2026-12-28-self-start-10-vm-kept/install-steps.toml"
);

macro_rules! left_by {
    ($case:literal) => {
        seen(
            include_str!(concat!(
                "../../../research/walleye-bootimage/2026-12-27-default-system-a/vm/",
                $case,
                "/console.txt"
            )),
            include_str!(concat!(
                "../../../research/walleye-bootimage/2026-12-27-default-system-a/vm/",
                $case,
                "/partition.txt"
            )),
            include_str!(concat!(
                "../../../research/walleye-bootimage/2026-12-27-default-system-a/vm/",
                $case,
                "/end.txt"
            )),
        )
    };
}

fn seen(console: &str, partition: &str, end: &str) -> Seen {
    let sum = |word: &str| {
        partition
            .lines()
            .find_map(|line| line.strip_prefix(word))
            .unwrap()
            .trim()
            .to_string()
    };
    let mut words = end.split_whitespace();
    let restarted = words.next() == Some("restarted");
    let seconds = words.find_map(|w| w.parse().ok()).unwrap();
    Seen {
        console: console.into(),
        restarted,
        seconds,
        sum_before: sum("before "),
        sum_after: sum("after "),
        pets: Pets::default(),
    }
}

/// pets.txt as the tool writes it: `UPTIME PETS` at each of the petter's GUARDED lines, then `stray N`.
fn pets(text: &str) -> Pets {
    let mut pets = Pets::default();
    for line in text.lines() {
        match line.split_once(' ').unwrap() {
            ("stray", bytes) => pets.stray = bytes.parse().unwrap(),
            (uptime, count) => pets
                .at
                .push((uptime.parse().unwrap(), count.parse().unwrap())),
        }
    }
    pets
}

fn plan() -> ItsPlan {
    ItsPlan::of(&PLAN.parse().unwrap(), "a").unwrap()
}

/// The plan a case's captured start was made from.
fn plan_of(case: Case) -> ItsPlan {
    match case {
        Case::Kept => ItsPlan::of(&KEPT_PLAN.parse().unwrap(), "a").unwrap(),
        _ => plan(),
    }
}

fn captured(case: Case) -> Seen {
    match case {
        Case::AsWritten => left_by!("as-written"),
        Case::InitCrashes => left_by!("init-crashes"),
        Case::InitHangs => left_by!("init-hangs"),
        Case::OtherLabel => left_by!("other-label"),
        Case::Kept => {
            macro_rules! kept {
                ($file:literal) => {
                    include_str!(concat!(
                        "../../../research/walleye-bootimage/2026-12-28-self-start-10-vm-kept/vm/kept/",
                        $file
                    ))
                };
            }
            Seen {
                pets: pets(kept!("pets.txt")),
                ..seen(
                    kept!("console.txt"),
                    kept!("partition.txt"),
                    kept!("end.txt"),
                )
            }
        }
    }
}

fn failing(case: Case, seen: &Seen) -> Vec<&'static str> {
    judge(case, &plan_of(case), seen)
        .into_iter()
        .filter(|(_, found)| found.is_err())
        .map(|(name, _)| name)
        .collect()
}

/// The captured kept start with one thing of its pets changed, and what then fails.
fn kept_with(change: impl FnOnce(&mut Pets)) -> Vec<&'static str> {
    let mut seen = captured(Case::Kept);
    change(&mut seen.pets);
    failing(Case::Kept, &seen)
}

#[test]
fn pets_that_stop_or_do_not_reach_600_s_or_share_their_port_fail() {
    let no_pets = ["pets keep arriving past the window"];
    let neither = [
        "pets keep arriving past the window",
        "the root renews its lease: held past the first one's end",
    ];
    // stopped: the count of the last minute is the one before
    assert_eq!(
        kept_with(|pets| {
            let last = pets.at.len() - 1;
            pets.at[last].1 = pets.at[last - 1].1;
        }),
        no_pets
    );
    assert_eq!(kept_with(|pets| pets.at.retain(|at| at.0 < 600)), neither);
    assert_eq!(kept_with(|pets| pets.at.retain(|at| at.0 > 300)), no_pets);
    assert_eq!(kept_with(|pets| pets.stray = 1), no_pets);
    assert_eq!(kept_with(|pets| pets.at.clear()), neither);
    // a minute of 20 s with no pet, and one with a writer's own newlines beside the petter's
    for off in [-10_i64, 10] {
        assert_eq!(
            kept_with(|pets| {
                let last = pets.at.len() - 1;
                pets.at[last].1 = pets.at[last].1.checked_add_signed(off).unwrap();
            }),
            no_pets
        );
    }
}

#[test]
fn the_ports_bytes_are_pets_by_their_newlines_and_anything_else_is_stray() {
    assert_eq!(Pets::counted(b"\r\n\r\n"), (2, 0));
    assert_eq!(Pets::counted(b"\r\nlogin: \r\n"), (2, 7));
}

#[test]
fn a_kept_root_is_watched_to_600_s_past_its_first_leases_end() {
    let console = captured(Case::Kept).console;
    assert!(kept_long_enough(&console));
    // without the petter's last line the watch goes on
    let before_the_last = &console[..console.rfind("GUARDED: ").unwrap()];
    assert!(!kept_long_enough(before_the_last));
    assert!(!kept_long_enough(&console.replace("lease taken at", "")));
}

#[test]
fn a_kept_start_without_the_stand_in_the_lease_or_its_end_fails() {
    let without = |words: &str| {
        let mut seen = captured(Case::Kept);
        seen.console = seen.console.replace(words, "");
        failing(Case::Kept, &seen)
    };
    assert_eq!(
        without(" stand-in.watchdog"),
        ["the petter holds the stand-in watchdog"]
    );
    assert_eq!(
        without("lease taken at"),
        [
            "the root's lease is taken",
            "the root renews its lease: held past the first one's end"
        ]
    );
    // a first lease that outlasts the watch shows no renewal
    let mut seen = captured(Case::Kept);
    seen.console = seen.console.replace("held until ", "held until 9");
    assert_eq!(
        failing(Case::Kept, &seen),
        ["the root renews its lease: held past the first one's end"]
    );
    let mut seen = captured(Case::Kept);
    seen.console
        .push_str("[  900.0] lpoco-lease-petter: falling back at 900 s: the lease lapsed\n");
    assert_eq!(failing(Case::Kept, &seen), ["the petter never falls back"]);
    let mut seen = captured(Case::Kept);
    seen.restarted = true;
    assert_eq!(failing(Case::Kept, &seen), ["the machine is still running"]);
    let mut seen = captured(Case::Kept);
    seen.console
        .push_str("[ 1400.0] Kernel panic - not syncing: a made-up one\n");
    assert_eq!(failing(Case::Kept, &seen), ["the kernel never panics"]);
    // a petter that took another driver's watchdog, as an image that asks for the wrong one would
    let mut seen = captured(Case::Kept);
    seen.console = seen.console.replace(" qcom_wdt ", " stand_in_wdt ");
    assert_eq!(
        failing(Case::Kept, &seen),
        ["the petter holds the stand-in watchdog"]
    );
}

#[test]
fn the_plan_writes_the_root_to_system_a() {
    let plan = plan();
    assert_eq!(plan.partition, "system_a");
    assert!(plan.rootfs.sha256.starts_with("76795754"));
    assert!(ItsPlan::of(&PLAN.parse().unwrap(), "c").is_err());
}

#[test]
fn every_captured_start_passes_its_case() {
    for case in CASES {
        assert_eq!(
            failing(case, &captured(case)),
            Vec::<&str>::new(),
            "{}",
            case.name()
        );
    }
}

#[test]
fn a_start_judged_as_another_case_fails() {
    for case in CASES {
        for other in CASES {
            if case != other {
                assert!(
                    !failing(case, &captured(other)).is_empty(),
                    "{} passed as {}",
                    other.name(),
                    case.name()
                );
            }
        }
    }
}

#[test]
fn a_machine_still_running_fails() {
    let mut seen = captured(Case::InitHangs);
    seen.restarted = false;
    assert_eq!(
        failing(Case::InitHangs, &seen),
        ["the machine ended by itself"]
    );
}

#[test]
fn a_partition_written_fails() {
    let mut seen = captured(Case::OtherLabel);
    seen.sum_after = seen.sum_before.replacen(&seen.sum_before[..2], "00", 1);
    assert_eq!(
        failing(Case::OtherLabel, &seen),
        ["the partition is not written"]
    );
}

#[test]
fn a_root_that_was_not_the_plans_fails_as_written() {
    let mut seen = captured(Case::AsWritten);
    seen.sum_before = seen.sum_before.replacen(&seen.sum_before[..2], "00", 1);
    seen.sum_after = seen.sum_before.clone();
    assert_eq!(
        failing(Case::AsWritten, &seen),
        ["the partition is not written"]
    );
}

#[test]
fn a_restart_that_was_not_the_petters_window_fails() {
    for case in [Case::AsWritten, Case::InitHangs] {
        let mut seen = captured(case);
        seen.console = seen.console.replace("the window ended", "");
        assert_eq!(failing(case, &seen), ["the petter's window ended it"]);
    }
}

#[test]
fn a_start_without_systemd_fails_as_written() {
    let mut seen = captured(Case::AsWritten);
    seen.console = seen.console.replace("running in system mode", "");
    assert_eq!(failing(Case::AsWritten, &seen), ["the root's systemd runs"]);
}
