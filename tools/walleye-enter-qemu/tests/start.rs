//! The judge of a start from storage on what four real QEMU starts left (research/walleye-bootimage/
//! 2026-12-27-default-system-a/vm, the plan beside them). Each failing case is a captured start with one thing of it
//! changed, named in the test. No QEMU here.

use walleye_enter_qemu::start::{judge, Case, ItsPlan, Seen, CASES};

const PLAN: &str = include_str!(
    "../../../research/walleye-bootimage/2026-12-27-default-system-a/install-steps.toml"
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
    }
}

fn plan() -> ItsPlan {
    ItsPlan::of(&PLAN.parse().unwrap(), "a").unwrap()
}

fn captured(case: Case) -> Seen {
    match case {
        Case::AsWritten => left_by!("as-written"),
        Case::InitCrashes => left_by!("init-crashes"),
        Case::InitHangs => left_by!("init-hangs"),
        Case::OtherLabel => left_by!("other-label"),
    }
}

fn failing(case: Case, seen: &Seen) -> Vec<&'static str> {
    judge(case, &plan(), seen)
        .into_iter()
        .filter(|(_, found)| found.is_err())
        .map(|(name, _)| name)
        .collect()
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
