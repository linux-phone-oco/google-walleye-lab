//! The SIM tray, read on stock Android before the modem run does anything else (item walleye-modem-run-reads-the-tray-first): one adb read of the property `gsm.sim.state`,
//! nothing set. An empty tray stops the run there - before the battery, the images, the bootloader - so a run that asks for a card never spends a boot to learn there is none.
//! The property holds one state per phone, joined by commas; a state is a name of Android's `IccCardConstants.State` (frameworks/base, tag android-11.0.0_r1,
//! telephony/java/com/android/internal/telephony/IccCardConstants.java: UNKNOWN, ABSENT, PIN_REQUIRED, PUK_REQUIRED, NETWORK_LOCKED, READY, NOT_READY, PERM_DISABLED,
//! CARD_IO_ERROR, CARD_RESTRICTED, LOADED). Only ABSENT says the tray is empty; every other name lets the run go on, and the run's own card read (modem_card.rs) judges the card.

/// The one read, as adb's arguments; it sets nothing.
pub const ASK: [&str; 2] = ["shell", "getprop gsm.sim.state"];

/// The run's file that keeps what the read said (a state's name; a failed read's reason is kept with its ids masked by the step).
pub const KEPT: &str = "sim-tray.txt";

/// The state Android names for a tray with no card in it.
const ABSENT: &str = "ABSENT";

/// What the property's answer says of the tray.
#[derive(Debug, PartialEq, Eq)]
pub enum Tray {
    /// Every phone's state is ABSENT: no card is in.
    Empty,
    /// Android names another state: the answer as printed.
    Named(String),
    /// The property is empty: Android has not said yet.
    NotSaid,
    /// The answer holds text that is no state's name: it is not the property's answer.
    NotRead(String),
}

/// Every name the property can hold (`IccCardConstants.State`, the module's source).
const STATES: [&str; 11] = [
    "UNKNOWN",
    ABSENT,
    "PIN_REQUIRED",
    "PUK_REQUIRED",
    "NETWORK_LOCKED",
    "READY",
    "NOT_READY",
    "PERM_DISABLED",
    "CARD_IO_ERROR",
    "CARD_RESTRICTED",
    "LOADED",
];

/// The tray as `getprop gsm.sim.state` printed it. adb's own lines (they begin `*`: its server starting) are not the phone's.
pub fn tray(answer: &str) -> Tray {
    let states: Vec<&str> = answer
        .lines()
        .filter(|l| !l.trim_start().starts_with('*'))
        .flat_map(|l| l.split(','))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    if states.iter().any(|s| !STATES.contains(s)) {
        Tray::NotRead(answer.trim().to_string())
    } else if states.is_empty() {
        Tray::NotSaid
    } else if states.iter().all(|s| *s == ABSENT) {
        Tray::Empty
    } else {
        Tray::Named(states.join(","))
    }
}

/// The step's answer from the read: the line to print when the run goes on, or why it stops. A read that failed stops it too: the tray is read before anything else or not at all.
pub fn goes_on(read: Result<String, String>) -> Result<String, String> {
    let answer = read.map_err(|why| {
        format!("the SIM tray was not read, nothing set: stock Android did not answer `adb {}` ({why}); the run starts with the phone on Android", ASK.join(" "))
    })?;
    match tray(&answer) {
        Tray::Empty => Err(format!(
            "the SIM tray is empty: stock Android's gsm.sim.state is {ABSENT}; the run stops here with nothing set and nothing judged - put a card in the tray and run it again"
        )),
        Tray::NotRead(said) => Err(format!(
            "the SIM tray was not read, nothing set: `adb {}` answered what is no SIM state's name: {said}",
            ASK.join(" ")
        )),
        Tray::Named(states) => Ok(format!("gsm.sim.state: {states} - not ABSENT, the run goes on")),
        Tray::NotSaid => Ok("not known yet: gsm.sim.state is empty, Android has not said what the tray holds; the run goes on and its own card read says".into()),
    }
}

/// What the run expects of the tray: its word, said once by [`choice`] (item walleye-modem-run-takes-the-card-expectation).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Expect {
    /// A card is in: an empty tray stops the run at its first step.
    Card,
    /// No card is in: the tray is read and said, nothing it says stops the run, and the run's card reads are skipped.
    NoCard,
    /// The run was given no word: its first check stops it, naming the word - no default guesses.
    NotSaid,
}

/// Why a run without the word stops.
pub fn not_said() -> String {
    format!(
        "the run was not told what to expect of the SIM tray, nothing read, nothing set: say {v}=required (a card is in: an empty tray stops the run here) or {v}=none (no card: the run goes on and its card reads are skipped)",
        v = choice::VARIABLE
    )
}

/// The step's answer for what the run expects. With a card expected it is [`goes_on`]; with none expected the read is said and the run always goes on; with no word it stops.
pub fn goes_on_expecting(expect: Expect, read: Result<String, String>) -> Result<String, String> {
    let skipped = format!(
        "no card is expected ({}=none): the run goes on and its card reads are skipped",
        choice::VARIABLE
    );
    match expect {
        Expect::NotSaid => Err(not_said()),
        Expect::Card => goes_on(read),
        Expect::NoCard => Ok(match read.as_deref().map(tray) {
            Ok(Tray::Empty) => format!("gsm.sim.state: {ABSENT}; {skipped}"),
            Ok(Tray::Named(states)) => {
                format!("gsm.sim.state: {states} - a card is named; {skipped}")
            }
            Ok(Tray::NotSaid) => format!("not known yet: gsm.sim.state is empty; {skipped}"),
            Ok(Tray::NotRead(said)) => {
                format!("not known yet: the tray was not read ({said}); {skipped}")
            }
            Err(why) => format!("not known yet: the tray was not read ({why}); {skipped}"),
        }),
    }
}

/// The run's word on the card, declared once with argenv: an environment variable, as the image's is ([`crate::boot_image::choice`]: the runner refuses a flag of the procedure's own).
pub mod choice {
    use super::Expect;
    use argenv_resolve::*;

    /// The variable's name, for the lines that say it.
    pub const VARIABLE: &str = "WALLEYE_MODEM_CARD";

    contract! {
        CARD: String = Input {
            key: "card",
            ty: Type::String,
            env: Some(Env::new("WALLEYE_MODEM_CARD")),
            summary: "what the modem run expects of the SIM tray: required (an empty tray stops the run at its first step) or none (an empty tray goes on and the card reads are skipped). No default: a run that says neither stops at its first step.",
            ..Input::EMPTY
        };
    }

    /// The word from the process's environment.
    pub fn from_process_env() -> Result<Expect, String> {
        from_env(&ProcessEnv)
    }

    /// The word from `env` (a test gives it a map): unset or blank is [`Expect::NotSaid`]; a word that is neither, or a misspelled variable, is refused.
    pub fn from_env(env: &impl EnvSource) -> Result<Expect, String> {
        let model = Contract::records();
        let resolved = Invocation::from_env(env).resolve(&model);
        let refused: Vec<String> = lint(&model, &resolved)
            .iter()
            .filter(|f| f.severity() == Severity::Error || matches!(f, Finding::UnknownEnv { .. }))
            .map(|f| f.to_string())
            .collect();
        if !refused.is_empty() {
            return Err(format!(
                "{} ({VARIABLE} says required or none)",
                refused.join("; ")
            ));
        }
        match Contract::CARD.get_from(&resolved).as_deref().map(str::trim) {
            None | Some("") => Ok(Expect::NotSaid),
            Some("required") => Ok(Expect::Card),
            Some("none") => Ok(Expect::NoCard),
            Some(other) => Err(format!("{VARIABLE}={other}: say required (a card is in the tray) or none (the run goes on without one)")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    /// What this phone printed for `getprop gsm.sim.state` on stock Android with no card in (research modem-run-43-stock-radio; line 2 of
    /// ~/lab-material/walleye/modem-mode-radio-read-stock-20261223-022344/stock-first.txt).
    const PRINTED_WITH_NO_CARD: &str =
        include_str!("../fixtures/stock-getprop-gsm-sim-state-20261223.txt");

    #[test]
    fn the_read_is_one_getprop_and_sets_nothing() {
        assert_eq!(ASK, ["shell", "getprop gsm.sim.state"]);
    }

    #[test]
    fn what_the_phone_printed_with_no_card_stops_the_run_and_names_the_empty_tray() {
        assert_eq!(tray(PRINTED_WITH_NO_CARD), Tray::Empty);
        let why = goes_on(Ok(PRINTED_WITH_NO_CARD.into())).unwrap_err();
        assert!(why.contains("the SIM tray is empty"), "{why}");
        assert!(why.contains("gsm.sim.state is ABSENT"), "{why}");
        assert!(why.contains("nothing set"), "{why}");
    }

    /// READY and LOADED are IccCardConstants.State's names (the module's source line); this phone has not printed them yet: no card has been in its tray.
    #[test]
    fn a_card_android_names_ready_or_loaded_lets_the_run_go_on() {
        for state in ["READY", "LOADED", "PIN_REQUIRED"] {
            let said = goes_on(Ok(format!("{state}\n"))).unwrap();
            assert!(said.contains(state), "{said}");
        }
    }

    /// One state per phone: a second phone's ABSENT beside a card does not empty the tray, and two ABSENT do.
    #[test]
    fn the_tray_is_empty_only_when_every_state_is_absent() {
        assert_eq!(tray("ABSENT,LOADED\n"), Tray::Named("ABSENT,LOADED".into()));
        assert_eq!(tray("ABSENT,ABSENT\n"), Tray::Empty);
    }

    /// The read is the run's first adb call: with no adb server up, adb's own start lines come with the answer (host::run joins both streams). The lines are adb's
    /// (`strings $(command -v adb)`: "* daemon not running; starting now at %s", "* daemon started successfully"); the tray is still the phone's ABSENT.
    #[test]
    fn adbs_own_start_lines_beside_the_answer_leave_the_tray_empty() {
        let said = format!("{PRINTED_WITH_NO_CARD}* daemon not running; starting now at tcp:5037\n* daemon started successfully\n");
        assert_eq!(tray(&said), Tray::Empty);
        assert!(goes_on(Ok(said)).is_err());
    }

    /// Text that is no state's name is no read of the tray: the run stops as not read, never goes on as if a card were named.
    #[test]
    fn an_answer_that_names_no_state_stops_the_run_as_not_read() {
        let why = goes_on(Ok("error: closed\n".into())).unwrap_err();
        assert!(
            why.contains("was not read") && why.contains("error: closed"),
            "{why}"
        );
    }

    #[test]
    fn an_empty_property_is_not_known_yet_and_the_run_goes_on() {
        assert_eq!(tray("\n"), Tray::NotSaid);
        assert!(goes_on(Ok("\n".into()))
            .unwrap()
            .starts_with("not known yet"));
    }

    #[test]
    fn a_read_that_failed_stops_the_run_as_not_read() {
        let why = goes_on(Err("adb shell getprop gsm.sim.state: no devices".into())).unwrap_err();
        assert!(
            why.contains("was not read") && why.contains("no devices"),
            "{why}"
        );
        assert!(!why.contains("is empty"), "{why}");
    }

    fn env(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn the_declaration_holds() {
        assert!(
            choice::Contract::problems().is_empty(),
            "{:#?}",
            choice::Contract::problems()
        );
    }

    /// A run without the word stops at its first check, naming the word and both answers, whatever the tray holds: no default guesses (the item's word).
    #[test]
    fn a_run_without_the_word_stops_naming_it() {
        for read in [Ok(PRINTED_WITH_NO_CARD.to_string()), Ok("LOADED\n".into())] {
            let why = goes_on_expecting(Expect::NotSaid, read).unwrap_err();
            assert!(
                why.contains("WALLEYE_MODEM_CARD=required")
                    && why.contains("WALLEYE_MODEM_CARD=none"),
                "{why}"
            );
        }
    }

    /// The run's word on the card: `required` or `none`; unset or blank is not said; anything else and a misspelled variable are refused.
    #[test]
    fn the_expectation_is_the_word_said() {
        assert_eq!(choice::from_env(&env(&[])), Ok(Expect::NotSaid));
        assert_eq!(
            choice::from_env(&env(&[("WALLEYE_MODEM_CARD", " ")])),
            Ok(Expect::NotSaid)
        );
        assert_eq!(
            choice::from_env(&env(&[("WALLEYE_MODEM_CARD", "required")])),
            Ok(Expect::Card)
        );
        assert_eq!(
            choice::from_env(&env(&[("WALLEYE_MODEM_CARD", " none\n")])),
            Ok(Expect::NoCard)
        );
        let e = choice::from_env(&env(&[("WALLEYE_MODEM_CARD", "absent")])).unwrap_err();
        assert!(
            e.contains("WALLEYE_MODEM_CARD=absent") && e.contains("required") && e.contains("none"),
            "{e}"
        );
        assert!(choice::from_env(&env(&[("WALLEYE_MODEM_CRAD", "none")])).is_err());
    }

    /// The image's own variable beside this one is refused by neither declaration: a modem-radio run without a card sets both.
    #[test]
    fn the_image_and_the_card_are_said_together() {
        let both = env(&[
            ("WALLEYE_BOOT_IMAGE", "modem-radio"),
            ("WALLEYE_MODEM_CARD", "none"),
        ]);
        assert_eq!(choice::from_env(&both), Ok(Expect::NoCard));
        assert_eq!(
            crate::boot_image::choice::optional_from_env(&both),
            Ok(Some("modem-radio".into()))
        );
    }

    /// A run that expects no card goes on over the empty tray the phone printed, and says its card reads are skipped; with a card expected the same answer stops it.
    #[test]
    fn a_run_that_expects_no_card_goes_on_over_an_empty_tray() {
        let said = goes_on_expecting(Expect::NoCard, Ok(PRINTED_WITH_NO_CARD.into())).unwrap();
        assert!(
            said.contains("ABSENT") && said.contains("WALLEYE_MODEM_CARD=none"),
            "{said}"
        );
        assert!(goes_on_expecting(Expect::Card, Ok(PRINTED_WITH_NO_CARD.into())).is_err());
    }

    /// Nothing the tray read says stops a run that expects no card: a card in is named (its reads are skipped all the same), a read that failed is not known yet.
    #[test]
    fn a_run_that_expects_no_card_is_never_stopped_by_the_tray() {
        let named = goes_on_expecting(Expect::NoCard, Ok("LOADED\n".into())).unwrap();
        assert!(
            named.contains("LOADED") && named.contains("skipped"),
            "{named}"
        );
        let failed = goes_on_expecting(Expect::NoCard, Err("no devices".into())).unwrap();
        assert!(
            failed.starts_with("not known yet") && failed.contains("no devices"),
            "{failed}"
        );
    }
}
