//! The modem set up at boot, as keeper runs did it, the functional core and the steps; how qmicli and sysfs
//! are asked is main.rs's ([`Modem`], [`Ipa`]).
//!
//!  - [`bind_ipa`]: the modem's net port. The ramdisk loads ipa.ko before the root has the phone's firmware,
//!    and the AP loads the IPA's own (qcom,gsi-loader self) inside its probe, which then fails for good, so
//!    the device is bound again once the firmware is linked and before rmtfs starts the modem
//!    (build/initramfs-modem/modem-up, runs 7 on; research walleye-modem-mm-first-try-run-6-ipa-probes-before-firmware).
//!  - [`online`]: the operating mode, as keeper run 46's step set it (research modem-run-46-set-mode; decision
//!    2026-12-23-walleye-modem-mode-is-ours-to-set: low-power, then online, once). The kernel's modem comes up
//!    in `shutting-down` (research modem-shutting-down-read) and ModemManager never enables a modem whose SIM
//!    is missing, so nothing else sets it.
//!  - [`low_power`]: the same first step alone, for a start on which nothing may register (the Debian root's unit).
//!
//! The judged words are libqmi's qmicli's (1.38.0, the image of run 46 and Alpine 3.24's qmi-utils):
//!  - the mode: a line `Mode: 'WORD'` (captured, run 46: tests/fixtures/);
//!  - a set accepted: a line ending `Operating mode set successfully` (captured, run 46);
//!  - a set refused: `error: couldn't set operating mode: QMI protocol error (N): 'WORD'` (libqmi
//!    src/qmicli/qmicli-dms.c set_operating_mode_ready; no phone has printed one: not captured).

use std::time::Duration;

/// The two modes set, in order.
pub const SETS: [&str; 2] = ["low-power", "online"];

/// The word of the mode qmicli's answer to Get Operating Mode gives, when it gives one.
pub fn mode_in(answer: &str) -> Option<&str> {
    answer.lines().find_map(|l| {
        l.trim()
            .strip_prefix("Mode: '")
            .and_then(|rest| rest.strip_suffix('\''))
    })
}

/// Whether qmicli's answer to a set says the modem took it.
pub fn set_accepted(answer: &str) -> bool {
    answer
        .lines()
        .any(|l| l.trim().ends_with("Operating mode set successfully"))
}

/// The modem as this program asks it: qmicli, each question bounded by the caller. An error is qmicli not
/// run at all, which no waiting cures.
pub trait Modem {
    /// qmicli's words (output and errors) on reading the operating mode.
    fn read_mode(&mut self) -> Result<String, String>;
    /// qmicli's words on setting it to `mode`.
    fn set_mode(&mut self, mode: &str) -> Result<String, String>;
    /// The time since the program started.
    fn elapsed(&self) -> Duration;
    /// Wait this long before asking again.
    fn pause(&mut self, how_long: Duration);
}

/// How long between two readings while the modem does not answer yet.
pub const AGAIN: Duration = Duration::from_secs(2);

/// The mode once the modem answers, within `wait` of the start.
pub fn mode_once_answering(modem: &mut impl Modem, wait: Duration) -> Result<String, String> {
    loop {
        let answer = modem.read_mode()?;
        if let Some(mode) = mode_in(&answer) {
            return Ok(mode.to_string());
        }
        if modem.elapsed() >= wait {
            return Err(format!(
                "the modem gave no operating mode within {} s; qmicli's last words: {}",
                wait.as_secs(),
                one_line(&answer)
            ));
        }
        modem.pause(AGAIN);
    }
}

/// One set and the mode read back after it.
fn set_and_read(modem: &mut impl Modem, mode: &str) -> Result<(), String> {
    let said = modem.set_mode(mode)?;
    if !set_accepted(&said) {
        return Err(format!(
            "the set to {mode} was not accepted: {}",
            one_line(&said)
        ));
    }
    let read = modem.read_mode()?;
    match mode_in(&read) {
        Some(now) if now == mode => Ok(()),
        Some(now) => Err(format!(
            "after the set to {mode} was accepted the modem reads {now}"
        )),
        None => Err(format!(
            "after the set to {mode} the mode was not read: {}",
            one_line(&read)
        )),
    }
}

/// The modem online: nothing is set where it already is; else low-power, then online, once each, each read
/// back. The answer is the line to log.
pub fn online(modem: &mut impl Modem, wait: Duration) -> Result<String, String> {
    let before = mode_once_answering(modem, wait)?;
    if before == "online" {
        return Ok("the modem already reads online: nothing set".to_string());
    }
    for mode in SETS {
        set_and_read(modem, mode)?;
    }
    Ok(format!(
        "the modem read {before}; set low-power, then online, and it reads online"
    ))
}

/// The modem with its radio off: low-power, once, read back; nothing is set where it already is. Never online,
/// so the modem cannot register on a network, whatever is in its SIM slot. The answer is the line to log.
pub fn low_power(modem: &mut impl Modem, wait: Duration) -> Result<String, String> {
    let before = mode_once_answering(modem, wait)?;
    if before == "low-power" {
        return Ok("the modem already reads low-power: nothing set".to_string());
    }
    set_and_read(modem, "low-power")?;
    Ok(format!(
        "the modem read {before}; set low-power, and it reads low-power"
    ))
}

/// The IPA's platform device and its driver's bind.
pub trait Ipa {
    /// Whether the driver holds the device.
    fn bound(&self) -> bool;
    /// Ask the driver to take it (a write to its `bind`).
    fn bind(&mut self) -> Result<(), String>;
}

/// The IPA held by its driver: left as it is where it is (its probe had its firmware), else bound once.
pub fn bind_ipa(ipa: &mut impl Ipa) -> Result<String, String> {
    if ipa.bound() {
        return Ok("the ipa is already bound: nothing done".to_string());
    }
    ipa.bind()?;
    if ipa.bound() {
        Ok("the ipa is bound".to_string())
    } else {
        Err(
            "the bind of the ipa was taken and it is not bound: its probe failed (dmesg says why)"
                .to_string(),
        )
    }
}

/// qmicli's words on one line, so that a log holds them whole.
fn one_line(text: &str) -> String {
    let joined = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" | ");
    if joined.is_empty() {
        "nothing".to_string()
    } else {
        joined
    }
}
