//! The SIM tray, read on stock Android before the modem run does anything else (item walleye-modem-run-reads-the-tray-first): one adb read of the property `gsm.sim.state`,
//! nothing set. An empty tray stops the run there - before the battery, the images, the bootloader - so a run that asks for a card never spends a boot to learn there is none.
//! The property holds one state per phone, joined by commas; a state is a name of Android's `IccCardConstants.State` (frameworks/base, tag android-11.0.0_r1,
//! telephony/java/com/android/internal/telephony/IccCardConstants.java: UNKNOWN, ABSENT, PIN_REQUIRED, PUK_REQUIRED, NETWORK_LOCKED, READY, NOT_READY, PERM_DISABLED,
//! CARD_IO_ERROR, CARD_RESTRICTED, LOADED). Only ABSENT says the tray is empty; every other name lets the run go on, and the run's own card read (modem_card.rs) judges the card.

/// The one read, as adb's arguments; it sets nothing.
pub const ASK: [&str; 2] = ["shell", "getprop gsm.sim.state"];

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

#[cfg(test)]
mod tests {
    use super::*;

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
}
