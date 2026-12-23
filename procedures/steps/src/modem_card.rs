//! The modem run's reads of a SIM card and of the network, after the mode is set online (item walleye-modem-card-reads-step): the card's status - is one in, what its application
//! says, whether PIN1 is asked and how many tries are left - and, when a card is in and no PIN or PUK is asked, the serving system, the signal, the band and ModemManager's view
//! of the modem. READ ONLY: every question is in [`CARD_ASKS`] and [`NETWORK_ASKS`], and [`NEVER_ASKED`] names what the run never sends - no PIN is entered or verified, no call,
//! no SMS, no data bearer, no connect. A PIN asked stops the reads here: the author is asked, never the card (three wrong tries block it).
//!
//! Where each judged word comes from (libqmi 1.38.0, tag 1.38.0 e3d79ed3, the version of the image's qmicli; ModemManager 1.24.2, tag 1.24.2 f2b9ab1a). No phone of ours has
//! printed a card's status or a registration yet: the first run with a card is the capture, and until then the tests stand on these format strings:
//!  - the card: src/qmicli/qmicli-uim.c get_card_status_ready - `[%s] Successfully got card status`, `Slot [%u]:`, `\tCard state: '%s'` (an error: `'%s: %s (%u)'`),
//!    `\tApplication [%u]:`, `\t\tApplication state: '%s'`, `\t\tPIN1 state: '%s'`, `\t\t\tPIN1 retries: '%u'`, `\t\t\tPUK1 retries: '%u'`; its failure `error: couldn't get card status: %s`;
//!  - the words: src/libqmi-glib/qmi-enums-uim.h - QmiUimCardState absent, present, error; QmiUimCardApplicationState unknown, detected, pin1-or-upin-pin-required,
//!    puk1-or-upin-puk-required, check-personalization-state, pin1-blocked, illegal, ready; QmiUimPinState not-initialized, enabled-not-verified, enabled-verified, disabled,
//!    blocked, permanently-blocked (each the enum's name in lower case with dashes, as glib-mkenums makes the strings);
//!  - the network: src/qmicli/qmicli-nas.c get_serving_system_ready - `\tRegistration state: '%s'` (qmi-enums-nas.h QmiNasRegistrationState: not-registered, registered,
//!    not-registered-searching, registration-denied, unknown), `\tRadio interfaces: '%u'` then `\t\t[%u]: '%s'`; get_signal_info_ready - `LTE:`, `\tRSSI: '%d dBm'`,
//!    `\tRSRQ: '%d dB'`, `\tRSRP: '%d dBm'`, `\tSNR: '%.1lf dB'` (and `GSM:`, `WCDMA:` with their own lines); get_rf_band_info_ready - `\tRadio Interface:   '%s'`,
//!    `\tActive Band Class: '%s'`, `\tActive Channel:    '%u'`;
//!  - ModemManager: cli/mmcli-output.c:126 `state`, :142 `registration`, :129 `access tech` (a section, a bar, the field, a colon, the value).

use crate::modem_reads::{qmi, CUT_WORDS, QMI_ASK_S};
use crate::slpi_boot::section;

/// The card's question: its part of the read and qmicli's option. Read only (UIM Get Card Status).
pub const CARD_ASKS: [(&str, &str); 1] = [("card-status", "--uim-get-card-status")];
/// The network's questions, each read only: is the modem registered and where, how strong, on what band.
pub const NETWORK_ASKS: [(&str, &str); 3] = [
    ("serving-system", "--nas-get-serving-system"),
    ("signal-info", "--nas-get-signal-info"),
    ("rf-band-info", "--nas-get-rf-band-info"),
];
/// ModemManager's view of the modem, asked in its chroot as the run's list is (modem_boot.rs MMCLI_TEMPLATE; `-m 0`: the one modem it lists), bounded like a QMI question.
pub const MMCLI_MODEM: &str = "timeout -k 1 3 chroot /mm /env/bin/mmcli -m 0 2>&1";
/// What no line of this step may hold: a PIN's entry or change (qmicli-uim.c's options and mmcli's), a call, an SMS, a data bearer, a connect, a mode or slot change, an
/// enable (ModemManager's enable registers and may attach). The test below reads every command this module makes against it.
pub const NEVER_ASKED: [&str; 22] = [
    "verify-pin",
    "unblock-pin",
    "change-pin",
    "set-pin-protection",
    "depersonalization",
    "--pin",
    "--puk",
    "--voice",
    "--messaging",
    "--wms-",
    "--wds-",
    "--simple-connect",
    "--create-bearer",
    "--connect",
    "--enable",
    "--disable",
    "--set-",
    "set-operating-mode",
    "switch-slot",
    "sim-power",
    "--uim-reset",
    "send-apdu",
];

/// Seconds the card read may take on the phone: its one question and its KILL a second later.
pub const CARD_S: u64 = QMI_ASK_S + 1;
/// Seconds one network read may take on the phone once its wait is over: its three questions and ModemManager's.
pub const NETWORK_S: u64 = (NETWORK_ASKS.len() as u64 + 1) * (QMI_ASK_S + 1);
/// The phone's uptime the later network read waits for, when the init's window covers the wait: a card that has just gone online needs time to find its network,
/// and the phone restarts itself at 180 s (modem_boot.rs INIT_WINDOW_S). 140 s is the latest that still leaves this read's and the ids read's worst cases
/// (18 s and 20 s) inside the window; run 46 set online at 85.8 s (research modem-run-46-set-mode), so the read comes some 54 s after it.
pub const LATER_READ_AT_S: u64 = 140;

/// The uptime the later read waits for: [`LATER_READ_AT_S`] when the wait and the `after_s` seconds of this read and the steps after it still fit the init's
/// window of `window_s`, `elapsed_s` seconds in on the host's count; else 0 - the read is taken at once and says its own time, never skipped for the wait.
pub fn later_read_at(uptime_s: f64, elapsed_s: u64, after_s: u64, window_s: u64) -> u64 {
    let wait = (LATER_READ_AT_S as f64 - uptime_s).max(0.0).ceil() as u64;
    if elapsed_s + wait + after_s <= window_s {
        LATER_READ_AT_S
    } else {
        0
    }
}

/// The card read, one line to the phone: when (its uptime, read from `uptime`), then the question.
pub fn card_command_on(uptime: &str) -> String {
    let asks: String = CARD_ASKS
        .iter()
        .map(|(part, option)| {
            format!(
                "echo ---{part}; echo \"at $(cut -d' ' -f1 {uptime})\"; {}; ",
                qmi(option)
            )
        })
        .collect();
    format!("{asks}echo ---end")
}

/// One network read, one line to the phone: it waits until the phone's uptime is `at_s` (0: no wait), says when it asks, then every question of [`NETWORK_ASKS`]
/// and ModemManager's view, each in its own part.
pub fn network_command_on(uptime: &str, at_s: u64) -> String {
    let asks: String = NETWORK_ASKS
        .iter()
        .map(|(part, option)| format!("echo ---{part}; {}; ", qmi(option)))
        .collect();
    format!(
        "echo ---network; while [ $(cut -d. -f1 {uptime}) -lt {at_s} ]; do sleep 1; done; echo \"at $(cut -d' ' -f1 {uptime}), asked {at_s}\"; \
         {asks}echo ---mmcli-modem; {MMCLI_MODEM}; echo ---end"
    )
}

/// The value between the single quotes of the first line of `lines` that starts (after its tabs) with `label:`.
fn quoted<'a>(lines: &[&'a str], label: &str) -> Option<&'a str> {
    lines.iter().find_map(|line| {
        let rest = line.trim_start().strip_prefix(label)?.strip_prefix(':')?;
        let value = rest.trim().strip_prefix('\'')?;
        value.rfind('\'').map(|end| &value[..end])
    })
}

/// One application of a card, as its status lists it.
#[derive(Debug, PartialEq)]
struct Application {
    state: String,
    pin1: String,
    pin1_retries: String,
    puk1_retries: String,
}

/// One slot of the card status.
#[derive(Debug, PartialEq)]
struct Slot {
    number: String,
    card: String,
    applications: Vec<Application>,
}

/// The lines of `lines` cut into runs, each starting at a line whose trimmed text starts with `head`; what stands before the first is left out.
fn runs_from<'a>(lines: &[&'a str], head: &str) -> Vec<Vec<&'a str>> {
    let mut runs: Vec<Vec<&str>> = Vec::new();
    for line in lines {
        if line.trim_start().starts_with(head) {
            runs.push(vec![line]);
        } else if let Some(run) = runs.last_mut() {
            run.push(line);
        }
    }
    runs
}

fn word_or_unread(value: Option<&str>) -> String {
    value.unwrap_or("not read").to_string()
}

fn slots_in(lines: &[&str]) -> Vec<Slot> {
    runs_from(lines, "Slot [")
        .into_iter()
        .map(|slot| Slot {
            number: slot[0]
                .trim()
                .trim_start_matches("Slot [")
                .trim_end_matches("]:")
                .to_string(),
            card: word_or_unread(quoted(&slot, "Card state")),
            applications: runs_from(&slot, "Application [")
                .into_iter()
                .map(|application| {
                    // a card whose universal PIN stands for PIN1 counts its tries on the slot's UPIN lines (qmicli-uim.c `UPIN replaces PIN1: 'yes'`)
                    let upin = quoted(&application, "UPIN replaces PIN1") == Some("yes");
                    let tries = |own: &str, universal: &str| {
                        if upin {
                            format!("{} of the UPIN", word_or_unread(quoted(&slot, universal)))
                        } else {
                            word_or_unread(quoted(&application, own))
                        }
                    };
                    Application {
                        state: word_or_unread(quoted(&application, "Application state")),
                        pin1: word_or_unread(quoted(&application, "PIN1 state")),
                        pin1_retries: tries("PIN1 retries", "UPIN retries"),
                        puk1_retries: tries("PUK1 retries", "UPUK retries"),
                    }
                })
                .collect(),
        })
        .collect()
}

/// What the card read found, named before any run with a card.
#[derive(Debug, PartialEq)]
pub enum Card {
    /// no slot holds a card
    Absent,
    /// a card is in and its application is ready: no PIN is asked (PIN1 disabled, or verified already)
    Ready { slot: String, pin1: String },
    /// a card is in and asks for PIN1: nothing is entered, the reads stop, the author is asked
    PinAsked { slot: String, retries: String },
    /// PIN1 is blocked: the card asks for its PUK, or is blocked for good
    PukAsked {
        slot: String,
        pin1: String,
        retries: String,
    },
    /// the modem says the card is in error, by its words
    InError { slot: String, words: String },
    /// a card is in and its application is neither ready nor asking for a code, by its words
    NotReady { slot: String, states: String },
    /// the question was not answered: cut by the phone's timeout, an error of qmicli, or nothing printed
    NotAnswered(String),
}

impl Card {
    /// The card's state, judged from the kept read alone. A slot asking for a code comes first, whatever the other slot says: nothing may go on past it.
    pub fn in_read(text: &str) -> Card {
        let part = CARD_ASKS[0].0;
        let Some(lines) = section(text, part) else {
            return Card::NotAnswered(format!("the read has no {part} part"));
        };
        if !lines
            .iter()
            .any(|l| l.contains("Successfully got card status"))
        {
            let said: Vec<&str> = lines
                .iter()
                .map(|l| l.trim())
                .filter(|l| !l.is_empty() && !l.starts_with("at "))
                .collect();
            return Card::NotAnswered(if said.iter().any(|l| CUT_WORDS.contains(l)) {
                format!("cut at {QMI_ASK_S} s, no answer")
            } else if let Some(error) = said.iter().find(|l| l.starts_with("error:")) {
                format!("qmicli said: {error}")
            } else if said.is_empty() {
                "printed nothing".to_string()
            } else {
                format!("not qmicli's answer: {}", said[0])
            });
        }
        let slots = slots_in(&lines);
        let with_application = |wanted: &dyn Fn(&Application) -> bool| {
            slots.iter().find_map(|slot| {
                slot.applications
                    .iter()
                    .find(|a| wanted(a))
                    .map(|a| (slot, a))
            })
        };
        if let Some((slot, a)) = with_application(&|a| {
            a.state == "pin1-or-upin-pin-required" || a.pin1 == "enabled-not-verified"
        }) {
            return Card::PinAsked {
                slot: slot.number.clone(),
                retries: a.pin1_retries.clone(),
            };
        }
        if let Some((slot, a)) = with_application(&|a| {
            ["puk1-or-upin-puk-required", "pin1-blocked"].contains(&a.state.as_str())
                || ["blocked", "permanently-blocked"].contains(&a.pin1.as_str())
        }) {
            return Card::PukAsked {
                slot: slot.number.clone(),
                pin1: a.pin1.clone(),
                retries: a.puk1_retries.clone(),
            };
        }
        if let Some((slot, a)) = with_application(&|a| a.state == "ready") {
            return Card::Ready {
                slot: slot.number.clone(),
                pin1: a.pin1.clone(),
            };
        }
        if let Some(slot) = slots.iter().find(|s| s.card.starts_with("error")) {
            return Card::InError {
                slot: slot.number.clone(),
                words: slot.card.clone(),
            };
        }
        if let Some(slot) = slots.iter().find(|s| s.card != "absent") {
            let states: Vec<&str> = slot.applications.iter().map(|a| a.state.as_str()).collect();
            return Card::NotReady {
                slot: slot.number.clone(),
                states: if states.is_empty() {
                    format!("card state '{}', no application listed", slot.card)
                } else {
                    states.join(", ")
                },
            };
        }
        if slots.is_empty() {
            return Card::NotAnswered("qmicli answered and listed no slot".to_string());
        }
        Card::Absent
    }

    /// Whether the network is read after this: only with a card in that asks for no code. With none there is nothing to register; with a code asked nothing goes on.
    pub fn network_is_read(&self) -> bool {
        matches!(self, Card::Ready { .. } | Card::NotReady { .. })
    }

    /// Whether the card is asked again before the later read: one in whose application was not ready yet may ask for its PIN once it is.
    pub fn is_asked_again(&self) -> bool {
        matches!(self, Card::NotReady { .. })
    }

    /// The outcome in words. No id stands in it: the status holds states and counts, and the application's id stays in the kept file.
    pub fn says(&self) -> String {
        match self {
            Card::Absent => "card absent: no slot holds a card; the network is not read".to_string(),
            Card::Ready { slot, pin1 } => {
                format!("card present and ready in slot {slot}: no PIN asked (PIN1 {pin1}); the network is read")
            }
            Card::PinAsked { slot, retries } => format!(
                "card present in slot {slot} and PIN-locked: it asks for PIN1 ({retries} tries left). NOTHING IS ENTERED and the network is not read: the author is asked"
            ),
            Card::PukAsked { slot, pin1, retries } => format!(
                "card present in slot {slot} and PIN1 is {pin1}: it asks for its PUK ({retries} tries left). NOTHING IS ENTERED and the network is not read: the author is asked"
            ),
            Card::InError { slot, words } => {
                format!("card in error in slot {slot} ({words}); the network is not read")
            }
            Card::NotReady { slot, states } => {
                format!("card present in slot {slot}, its application not ready ({states}); the network is read")
            }
            Card::NotAnswered(why) => {
                format!("not known yet: the card status was not read ({why}); the network is not read")
            }
        }
    }
}

/// What one answered part says of `label`, or how the part stands when it was not answered.
fn part_says(text: &str, part: &str, labels: &[&str]) -> String {
    let lines: Vec<&str> = section(text, part)
        .unwrap_or_default()
        .into_iter()
        .filter(|l| !l.trim().is_empty())
        .collect();
    if lines.iter().any(|l| CUT_WORDS.contains(&l.trim())) {
        return format!("cut at {QMI_ASK_S} s");
    }
    if lines.iter().any(|l| l.trim_start().starts_with("error:")) {
        return "qmicli said an error".to_string();
    }
    if lines.is_empty() {
        return "printed nothing".to_string();
    }
    let said: Vec<String> = labels
        .iter()
        .filter_map(|label| quoted(&lines, label).map(|value| format!("{label} {value}")))
        .collect();
    if said.is_empty() {
        format!("answered, none of {} in it", labels.join(", "))
    } else {
        said.join(", ")
    }
}

/// ModemManager's own words for the modem: the value after `field:` in mmcli's lines (a section, a bar, the field, a colon).
fn mmcli_field<'a>(lines: &[&'a str], field: &str) -> Option<&'a str> {
    lines.iter().find_map(|line| {
        let (_, after_bar) = line.split_once('|')?;
        let value = after_bar.trim().strip_prefix(field)?.strip_prefix(':')?;
        Some(value.trim())
    })
}

/// A value of mmcli without its colours: mmcli paints the state (cli/mmcli-output.c mmcli_output_state: red failed, yellow on the way, green connected) with
/// `ESC[31m` .. `ESC[0m`, and the run's kept mmcli.txt holds them with the ESC byte gone (run 46: `state: [31mfailed[0m`).
fn plain(value: &str) -> String {
    ["\u{1b}", "[31m", "[32m", "[33m", "[0m"]
        .iter()
        .fold(value.to_string(), |text, paint| text.replace(paint, ""))
}

/// Whether the modem is registered, by the serving system's own word; `None` when it was not read.
pub fn registration_in(text: &str) -> Option<String> {
    let lines = section(text, "serving-system")?;
    quoted(&lines, "Registration state").map(str::to_string)
}

/// What one network read says: when it asked, registered or searching, the radio, the band, the signal, and ModemManager's state. The network's name, its MCC and MNC and
/// the cell stay in the kept file (the cell and the areas masked there): the sentence is printed, the file is private.
pub fn network_says(text: &str) -> String {
    let when = section(text, "network")
        .and_then(|lines| lines.into_iter().find(|l| l.starts_with("at ")))
        .unwrap_or("at a time not read");
    let radio = section(text, "serving-system")
        .map(|lines| {
            // only the list under `Radio interfaces:`: the data service capabilities and the roaming indicators are lists of the same form
            lines
                .iter()
                .skip_while(|l| !l.trim_start().starts_with("Radio interfaces:"))
                .skip(1)
                .take_while(|l| l.trim_start().starts_with('['))
                .filter_map(|l| {
                    let value = l.split_once(": '")?.1;
                    Some(value.trim_end_matches('\'').to_string())
                })
                .collect::<Vec<_>>()
                .join("+")
        })
        .filter(|radio| !radio.is_empty())
        .map_or(String::new(), |radio| format!(", radio {radio}"));
    let mmcli: Vec<&str> = section(text, "mmcli-modem").unwrap_or_default();
    let modemmanager = match (
        mmcli_field(&mmcli, "state"),
        mmcli_field(&mmcli, "registration"),
    ) {
        (Some(state), registration) => format!(
            "state {}, registration {}",
            plain(state),
            registration.map_or("not listed".to_string(), plain)
        ),
        (None, _) => "its state not read".to_string(),
    };
    format!(
        "{when}: serving system: {}{radio}; band: {}; signal: {}; ModemManager: {modemmanager}",
        part_says(text, "serving-system", &["Registration state"]),
        part_says(
            text,
            "rf-band-info",
            &["Active Band Class", "Active Channel"]
        ),
        part_says(text, "signal-info", &["RSSI", "RSRQ", "RSRP", "SNR"]),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    // The texts below are built from qmicli's own format strings (qmicli-uim.c get_card_status_ready, qmicli-nas.c; see the module's sources), with states of the enums and
    // made-up counts: no phone of ours has printed them yet. The application id is made up (A0 00 .. is no card's).

    /// qmicli-uim.c: one application as get_card_status_ready prints it.
    fn application(state: &str, pin1: &str, pin1_retries: u8, puk1_retries: u8) -> String {
        format!(
            "\tApplication [1]:\n\t\tApplication type:  'usim (2)'\n\t\tApplication state: '{state}'\n\t\tApplication ID:\n\t\t\tA0:00:00:00:00:00:00:00\n\
             \t\tPersonalization state: 'ready'\n\t\tUPIN replaces PIN1: 'no'\n\t\tPIN1 state: '{pin1}'\n\t\t\tPIN1 retries: '{pin1_retries}'\n\t\t\tPUK1 retries: '{puk1_retries}'\n\
             \t\tPIN2 state: 'enabled-not-verified'\n\t\t\tPIN2 retries: '3'\n\t\t\tPUK2 retries: '10'\n"
        )
    }

    /// qmicli-uim.c: one slot, its card state and its applications.
    fn slot(number: u8, card: &str, applications: &str) -> String {
        format!("Slot [{number}]:\n\tCard state: '{card}'\n\tUPIN state: 'not-initialized'\n\t\tUPIN retries: '0'\n\t\tUPUK retries: '0'\n{applications}")
    }

    /// The whole read as [`card_command_on`] lays it: the part, the clock, qmicli's answer.
    fn status(slots: &str) -> String {
        format!(
            "---card-status\nat 87.12\n[qrtr://0] Successfully got card status\nProvisioning applications:\n\tPrimary GW:   slot '1', application '1'\n\
             \tPrimary 1X:   session doesn't exist\n\tSecondary GW: session doesn't exist\n\tSecondary 1X: session doesn't exist\n{slots}---end\n"
        )
    }

    #[test]
    fn no_card_in_any_slot_is_card_absent() {
        let read = status(&format!(
            "{}{}",
            slot(1, "absent", ""),
            slot(2, "absent", "")
        ));
        let card = Card::in_read(&read);
        assert_eq!(card, Card::Absent);
        assert!(card.says().starts_with("card absent"), "{}", card.says());
        assert!(!card.network_is_read());
    }

    #[test]
    fn a_card_whose_application_is_ready_is_present_and_the_network_is_read() {
        let read = status(&format!(
            "{}{}",
            slot(1, "present", &application("ready", "disabled", 3, 10)),
            slot(2, "absent", "")
        ));
        let card = Card::in_read(&read);
        assert_eq!(
            card,
            Card::Ready {
                slot: "1".into(),
                pin1: "disabled".into()
            }
        );
        assert!(card.network_is_read());
        assert!(
            card.says()
                .starts_with("card present and ready in slot 1: no PIN asked (PIN1 disabled)"),
            "{}",
            card.says()
        );
    }

    /// A PIN-locked card: the application asks for PIN1. The outcome names the tries left, stops the reads and says nothing is entered.
    #[test]
    fn a_card_asking_for_pin1_is_pin_locked_and_stops_the_reads() {
        let read = status(&slot(
            1,
            "present",
            &application("pin1-or-upin-pin-required", "enabled-not-verified", 3, 10),
        ));
        let card = Card::in_read(&read);
        assert_eq!(
            card,
            Card::PinAsked {
                slot: "1".into(),
                retries: "3".into()
            }
        );
        assert!(!card.network_is_read());
        let says = card.says();
        assert!(
            says.contains("PIN-locked")
                && says.contains("3 tries left")
                && says.contains("NOTHING IS ENTERED")
                && says.contains("the author is asked"),
            "{says}"
        );
    }

    /// A code asked in one slot outweighs a ready card in the other: nothing goes on past a card that asks.
    #[test]
    fn a_slot_asking_for_a_code_comes_before_a_ready_one() {
        let read = status(&format!(
            "{}{}",
            slot(1, "present", &application("ready", "disabled", 3, 10)),
            slot(
                2,
                "present",
                &application("puk1-or-upin-puk-required", "blocked", 0, 10)
            )
        ));
        let card = Card::in_read(&read);
        assert_eq!(
            card,
            Card::PukAsked {
                slot: "2".into(),
                pin1: "blocked".into(),
                retries: "10".into()
            }
        );
        assert!(!card.network_is_read());
    }

    /// qmicli-uim.c prints an error card as `'error: WORDS (N)'`; a card in with an application only detected is not ready, and the network is still read.
    #[test]
    fn a_card_in_error_and_one_not_ready_are_named_by_their_words() {
        let error = Card::in_read(&status(&slot(1, "error: no-atr-received (3)", "")));
        assert_eq!(
            error,
            Card::InError {
                slot: "1".into(),
                words: "error: no-atr-received (3)".into()
            }
        );
        assert!(!error.network_is_read());
        let detected = Card::in_read(&status(&slot(
            1,
            "present",
            &application("detected", "not-initialized", 0, 0),
        )));
        assert_eq!(
            detected,
            Card::NotReady {
                slot: "1".into(),
                states: "detected".into()
            }
        );
        assert!(detected.network_is_read());
    }

    /// The question not answered is not a card absent: qmicli's error (qmicli-uim.c `error: couldn't get card status: %s`), the phone's timeout (CUT_WORDS), nothing at all.
    #[test]
    fn a_status_not_answered_is_not_known_yet_never_absent() {
        for (read, wanted) in [
            (
                "---card-status\nat 87.1\nerror: couldn't get card status: QMI protocol error (3): 'Internal'\n---end\n",
                "qmicli said: error: couldn't get card status",
            ),
            ("---card-status\nat 87.1\nTerminated\n---end\n", "cut at 3 s"),
            ("---card-status\nat 87.1\n---end\n", "printed nothing"),
            ("---end\n", "no card-status part"),
        ] {
            let card = Card::in_read(read);
            let says = card.says();
            assert!(
                matches!(card, Card::NotAnswered(_))
                    && says.starts_with("not known yet")
                    && says.contains(wanted),
                "{read}: {says}"
            );
            assert!(!card.network_is_read());
        }
    }

    /// The proof's second part: nothing this step sends enters a PIN, calls, sends an SMS, connects or sets anything - every command it makes is read against NEVER_ASKED,
    /// and every qmicli option in them is one of the read-only questions listed.
    #[test]
    fn the_step_holds_no_pin_entry_no_call_no_sms_and_no_connect() {
        let commands = [
            card_command_on("/proc/uptime"),
            network_command_on("/proc/uptime", 0),
            network_command_on("/proc/uptime", LATER_READ_AT_S),
        ];
        let allowed: Vec<&str> = CARD_ASKS
            .iter()
            .chain(NETWORK_ASKS.iter())
            .map(|(_, option)| *option)
            .collect();
        for command in &commands {
            for never in NEVER_ASKED {
                assert!(!command.contains(never), "{never} in: {command}");
            }
            for option in command
                .split_whitespace()
                .filter(|word| word.starts_with("--") && !word.starts_with("---"))
            {
                assert!(allowed.contains(&option), "{option} in: {command}");
            }
            // mmcli is asked one thing: the modem's own page
            assert_eq!(
                command.matches("/mmcli").count(),
                command.matches("/mmcli -m 0 2>&1").count()
            );
        }
        for (_, option) in CARD_ASKS.iter().chain(NETWORK_ASKS.iter()) {
            assert!(option.contains("-get-"), "{option} is not a get");
        }
    }

    /// qmicli-nas.c's lines for a registered LTE modem (the values made up), and mmcli's for the same (cli/mmcli-output.c: section, bar, field, colon).
    const REGISTERED: &str = "---network\nat 150.04, asked 150\n---serving-system\n[qrtr://0] Successfully got serving system:\n\tRegistration state: 'registered'\n\tCS: 'attached'\n\tPS: 'attached'\n\tSelected network: '3gpp'\n\tRadio interfaces: '1'\n\t\t[0]: 'lte'\n\tRoaming status: 'off'\n\tData service capabilities: '1'\n\t\t[0]: 'lte'\n\tCurrent PLMN:\n\t\tMCC: '1'\n\t\tMNC: '1'\n\t\tDescription: 'Test Net'\n---signal-info\n[qrtr://0] Successfully got signal info\nLTE:\n\tRSSI: '-67 dBm'\n\tRSRQ: '-11 dB'\n\tRSRP: '-98 dBm'\n\tSNR: '7.2 dB'\n---rf-band-info\n[qrtr://0] Successfully got RF band info\nBand Information:\n\tRadio Interface:   'lte'\n\tActive Band Class: 'eutran-3'\n\tActive Channel:    '1300'\n---mmcli-modem\n  Status   |             state: registered\n           |       power state: on\n           |       access tech: lte\n  3GPP     |      registration: home\n           |     operator name: Test Net\n---end\n";

    #[test]
    fn a_registered_read_says_the_state_the_radio_the_band_and_the_signal_and_no_network_name() {
        let says = network_says(REGISTERED);
        assert_eq!(
            says,
            "at 150.04, asked 150: serving system: Registration state registered, radio lte; band: Active Band Class eutran-3, Active Channel 1300; \
             signal: RSSI -67 dBm, RSRQ -11 dB, RSRP -98 dBm, SNR 7.2 dB; ModemManager: state registered, registration home"
        );
        assert!(
            !says.contains("Test Net") && !says.contains("MCC"),
            "{says}"
        );
        assert_eq!(registration_in(REGISTERED).as_deref(), Some("registered"));
    }

    /// A modem still searching, a question cut by the timeout and one never asked each say how they stand; nothing is read as registered.
    #[test]
    fn a_searching_read_and_unanswered_parts_say_how_they_stand() {
        let searching = "---network\nat 88.2, asked 0\n---serving-system\n[qrtr://0] Successfully got serving system:\n\tRegistration state: 'not-registered-searching'\n\tCS: 'detached'\n\tPS: 'detached'\n\tSelected network: 'unknown'\n\tRadio interfaces: '1'\n\t\t[0]: 'none'\n---signal-info\nTerminated\n---rf-band-info\nerror: couldn't get rf band info: QMI protocol error (74): 'InformationUnavailable'\n---mmcli-modem\n---end\n";
        assert_eq!(
            network_says(searching),
            "at 88.2, asked 0: serving system: Registration state not-registered-searching, radio none; band: qmicli said an error; signal: cut at 3 s; ModemManager: its state not read"
        );
        assert_eq!(
            registration_in(searching).as_deref(),
            Some("not-registered-searching")
        );
        assert_eq!(registration_in("---network\n---end\n"), None);
    }

    /// mmcli paints a failed state red; the run's kept text holds the paint with or without its ESC byte (run 46's mmcli.txt line 58: `state: [31mfailed[0m`).
    #[test]
    fn modemmanagers_state_is_said_without_its_colours() {
        for state in ["\u{1b}[31mfailed\u{1b}[0m", "[31mfailed[0m"] {
            let read = format!("---network\nat 88.0, asked 0\n---mmcli-modem\n  Status   |             state: {state}\n           |     failed reason: sim-missing\n---end\n");
            assert!(
                network_says(&read)
                    .ends_with("ModemManager: state failed, registration not listed"),
                "{}",
                network_says(&read)
            );
        }
    }

    /// qmicli-uim.c `UPIN replaces PIN1: 'yes'`: the tries that count are the slot's UPIN tries, and the outcome says whose they are.
    #[test]
    fn a_card_whose_upin_stands_for_pin1_counts_the_upins_tries() {
        let read = status(&slot(
            1,
            "present",
            &application("pin1-or-upin-pin-required", "enabled-not-verified", 3, 10),
        ))
        .replace("UPIN replaces PIN1: 'no'", "UPIN replaces PIN1: 'yes'")
        .replace("UPIN retries: '0'", "UPIN retries: '2'");
        assert_eq!(
            Card::in_read(&read),
            Card::PinAsked {
                slot: "1".into(),
                retries: "2 of the UPIN".into()
            }
        );
    }

    /// The later read waits for 140 s only while the window (180 s) covers the wait and what follows (38 s: this read 18, the ids 20); else it asks at once.
    #[test]
    fn the_later_read_waits_only_when_the_window_covers_it() {
        // the last read ended at 124 s on both clocks: 16 s of wait and 38 s after it end at 178 s
        assert_eq!(later_read_at(124.0, 124, 38, 180), LATER_READ_AT_S);
        // the host's count 3 s ahead of that: 181 s
        assert_eq!(later_read_at(124.0, 127, 38, 180), 0);
        // already past 140 s: no wait, and it still fits
        assert_eq!(later_read_at(141.5, 142, 38, 180), LATER_READ_AT_S);
        assert_eq!(later_read_at(141.5, 143, 38, 180), 0);
    }

    /// The network read waits on the phone's own clock and says when it asked; with 0 it asks at once.
    #[test]
    fn the_network_read_waits_for_the_uptime_asked_and_lists_every_question() {
        let later = network_command_on("/proc/uptime", 150);
        assert!(later.contains("-lt 150 ]; do sleep 1; done") && later.contains("asked 150"));
        for (part, option) in NETWORK_ASKS {
            assert!(later.contains(&format!(
                "echo ---{part}; timeout -k 1 3 qmicli -d qrtr://0 {option} 2>&1"
            )));
        }
        assert!(later.ends_with(
            "echo ---mmcli-modem; timeout -k 1 3 chroot /mm /env/bin/mmcli -m 0 2>&1; echo ---end"
        ));
        assert!(card_command_on("/proc/uptime").contains("echo ---card-status; echo \"at $(cut -d' ' -f1 /proc/uptime)\"; timeout -k 1 3 qmicli -d qrtr://0 --uim-get-card-status 2>&1"));
    }
}
