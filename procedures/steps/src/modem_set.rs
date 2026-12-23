//! The one write of the modem run (item walleye-modem-set-mode-step, decision 2026-12-23-walleye-modem-mode-is-ours-to-set): after the run's reads of the untouched modem, its
//! operating mode is set once to low-power and read back, then once to online and read back, with the serving system and the signal; qmicli's own answer to each set is kept
//! whole (set-mode.txt), and the outcome the decision named beforehand, (a) to (e), is judged from the kept files alone ([`outcome`]).
//!
//! NOT SET BACK: the run does not put the mode back, the way back's restart resets it ([`NOT_SET_BACK`]). The mode is state of the running modem firmware, which the restart of
//! the phone ends and Android's kernel loads anew; whatever the firmware would store goes to the ramdisk's copies of the modem's storage (rmtfs -r, build/initramfs-modem/modem-up)
//! and the image has UFS off, so the phone's flash is not written; and Android's telephony sets radio power itself at each boot (research modem-shutting-down-read).
//! The stock radio read after the way back (stock_radio.rs) is the run's own look at it.
//!
//! Where each judged word comes from (libqmi 1.38.0, the version of the image's qmicli, sha256 acd5b8b5; no phone has printed a set's answer yet: the first real run is the capture):
//!  - accepted: src/qmicli/qmicli-dms.c set_operating_mode_ready, `[%s] Operating mode set successfully`;
//!  - refused by the modem: the same function, `error: couldn't set operating mode: %s`, the %s being `QMI protocol error (%u): '%s'` (build-aux/qmi-codegen/FieldResult.py),
//!    the word among DeviceNotReady, InvalidTransition, Internal and the rest of src/libqmi-glib/qmi-errors.h;
//!  - qmicli waits 10 s for a set's answer (qmicli-dms.c: qmi_client_dms_set_operating_mode, 10) and then says `error: operation failed: %s`;
//!  - the mode: `\tMode: 'WORD'` (the phone printed it: fixtures/modem-run45-operating-mode.txt);
//!  - a crash: `crash detected in NAME: type ..` and the modem's own `DOG_HB` (the phone printed both: fixtures/modem-run41-dmesg-modem-lines.txt).

use crate::modem_boot::{MSS_NAME, STATE_ANSWER_S};
use crate::modem_reads::{kernel_time, qmi, qmi_within, CUT_WORDS, QMI_ASK_S};
use crate::slpi_boot::{remoteprocs_in, section, State};

/// Seconds a set may take before the phone's own `timeout` ends it: one past qmicli's own 10 s, so its own word is kept and never cut off.
pub const SET_ASK_S: u64 = 11;
/// Seconds the low-power line may take, the host's margin included: the set (and its KILL a second later), one read of the mode.
pub const LOW_POWER_S: u64 = (SET_ASK_S + 1) + (QMI_ASK_S + 1) + STATE_ANSWER_S;
/// Seconds the online line may take: the set, then the mode, the serving system and the signal.
pub const ONLINE_S: u64 = (SET_ASK_S + 1) + 3 * (QMI_ASK_S + 1) + STATE_ANSWER_S;
/// What the run says of the mode at its end.
pub const NOT_SET_BACK: &str = "the mode is not set back: the way back's restart resets it (the modem's firmware ends with the phone's restart, its storage in this boot is the ramdisk's copies, and Android sets its radio itself)";

/// The modes the run sets, in the decision's order.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mode {
    LowPower,
    Online,
}

impl Mode {
    /// qmicli's word for the mode, in the option and in its answer.
    pub fn word(self) -> &'static str {
        match self {
            Mode::LowPower => "low-power",
            Mode::Online => "online",
        }
    }
}

/// The line that sets `mode` and reads what followed, one part each, reading the phone's clock from `uptime` and its remoteprocs under `sys`:
/// `set-MODE` (the clock, then qmicli's answer to the set), `mode-after-MODE`, after online the serving system and the signal, and `modem-after-MODE`
/// (every remoteproc's state and the kernel's crash and DOG_HB lines).
pub fn set_command_on(mode: Mode, uptime: &str, sys: &str) -> String {
    let word = mode.word();
    let set = qmi_within(SET_ASK_S, &format!("--dms-set-operating-mode={word}"));
    let get = qmi("--dms-get-operating-mode");
    let procs = format!("for d in {sys}/class/remoteproc/*; do [ -e $d/name ] && echo \"$(cat $d/name) $(cat $d/state)\"; done");
    // the first line says first how the modem stood, so a modem already down is not blamed on a set
    let before = match mode {
        Mode::LowPower => format!("echo ---modem-before; {procs}; "),
        Mode::Online => String::new(),
    };
    let registration = match mode {
        Mode::LowPower => String::new(),
        Mode::Online => format!(
            "echo ---serving-system; {}; echo ---signal-strength; {}; ",
            qmi("--nas-get-serving-system"),
            qmi("--nas-get-signal-strength")
        ),
    };
    format!(
        "{before}echo ---set-{word}; echo \"at $(cut -d' ' -f1 {uptime})\"; {set}; echo ---mode-after-{word}; {get}; {registration}echo ---modem-after-{word}; \
         {procs}; dmesg | grep -e DOG_HB -e 'crash detected' | tail -n 5; echo ---end"
    )
}

/// Both sets, once each and in order, over `ask` (one line to the phone, given so many seconds; it answers what was printed and whether the line finished,
/// and fails only when the line never went out); `covers` says whether so many seconds still fit the run. Returns everything answered, a line cut short included,
/// and in a `---stopped` part why the sets ended early. A modem down after the first set is not asked the second.
pub fn set_the_mode(
    mut ask: impl FnMut(&str, u64) -> Result<(String, bool), String>,
    covers: impl Fn(u64) -> Result<(), String>,
) -> String {
    let mut kept = String::new();
    for (mode, bound_s) in [(Mode::LowPower, LOW_POWER_S), (Mode::Online, ONLINE_S)] {
        let word = mode.word();
        let stop = if let Some(why) = down_after_a_set(&kept, None) {
            format!("the {word} set was not sent: {why}")
        } else if let Err(late) = covers(bound_s) {
            format!("the {word} set was not sent: {late}")
        } else {
            match ask(&set_command_on(mode, "/proc/uptime", "/sys"), bound_s) {
                Ok((answer, finished)) => {
                    let answer = answer.trim_end();
                    if !answer.is_empty() {
                        kept.push_str(answer);
                        kept.push('\n');
                    }
                    // the line went out: a set with nothing back is one with no answer, never one not sent
                    if section(answer, &format!("set-{word}")).is_none() {
                        kept.push_str(&format!("---set-{word}\n"));
                    }
                    if finished {
                        continue;
                    }
                    format!("the {word} line was not finished within {bound_s} s")
                }
                Err(e) => format!("the {word} line was not taken by the phone: {e}"),
            }
        };
        kept.push_str(&format!("---stopped\n{stop}\n"));
        break;
    }
    kept
}

/// What qmicli answered to one set.
#[derive(Debug, PartialEq)]
enum SetAnswer {
    Accepted,
    /// the modem's refusal, by its word
    Refused(String),
    /// neither: qmicli's or the shell's words, or that nothing was printed
    NoAnswer(String),
    NotSent,
}

impl SetAnswer {
    fn of(kept: &str, mode: Mode) -> SetAnswer {
        let Some(lines) = section(kept, &format!("set-{}", mode.word())) else {
            return SetAnswer::NotSent;
        };
        let words: Vec<&str> = lines
            .iter()
            .map(|l| l.trim())
            .filter(|l| !l.is_empty() && !l.starts_with("at "))
            .collect();
        if words
            .iter()
            .any(|l| l.ends_with("Operating mode set successfully"))
        {
            return SetAnswer::Accepted;
        }
        if let Some(why) = words
            .iter()
            .find_map(|l| l.strip_prefix("error: couldn't set operating mode: "))
        {
            // `QMI protocol error (52): 'DeviceNotReady'`: the word; anything else is kept as said
            let word = why.split('\'').nth(1).unwrap_or(why);
            return SetAnswer::Refused(word.to_string());
        }
        if words.iter().any(|l| CUT_WORDS.contains(l)) {
            return SetAnswer::NoAnswer(format!("cut at {SET_ASK_S} s"));
        }
        match words.first() {
            Some(first) => SetAnswer::NoAnswer(first.to_string()),
            None => SetAnswer::NoAnswer("nothing printed".into()),
        }
    }

    fn said(&self) -> String {
        match self {
            SetAnswer::Accepted => "accepted".into(),
            SetAnswer::Refused(word) => format!("refused ({word})"),
            SetAnswer::NoAnswer(why) => format!("no answer ({why})"),
            SetAnswer::NotSent => "not sent".into(),
        }
    }
}

/// The mode word a part's `Mode: 'WORD'` line holds.
fn mode_in(text: &str, part: &str) -> Option<String> {
    section(text, part)?
        .into_iter()
        .find_map(|l| l.trim().strip_prefix("Mode: '")?.strip_suffix('\''))
        .map(str::to_string)
}

/// Why the modem is down after a set, or nothing: a crash or DOG_HB line the kernel printed after the first set was sent, or a modem
/// remoteproc no longer running - in the sets' own `modem-after` parts, and in the later read when there is one.
fn down_after_a_set(set: &str, later: Option<&str>) -> Option<String> {
    // none sent, or the modem already down when the first was: nothing here is the sets' doing
    let sent = section(set, "set-low-power")?;
    if down_before(set).is_some() {
        return None;
    }
    // without the time of the first set (its line gave nothing back) no kernel line can be placed after it; the state still tells
    let first_at: Option<f64> = sent
        .into_iter()
        .find_map(|l| l.strip_prefix("at "))
        .and_then(|at| at.trim().parse().ok());
    let crash_after = |lines: Vec<&str>| {
        let first_at = first_at?;
        lines
            .into_iter()
            .filter(|l| l.contains("DOG_HB") || l.contains("crash detected"))
            .find(|l| kernel_time(l).is_some_and(|at| at >= first_at))
            .map(|l| format!("the kernel after the first set: {}", l.trim()))
    };
    for mode in [Mode::LowPower, Mode::Online] {
        let part = format!("modem-after-{}", mode.word());
        let Some(lines) = section(set, &part) else {
            continue;
        };
        if let Some(state) = not_running(&lines) {
            return Some(format!(
                "{MSS_NAME} is {state} after the {} set",
                mode.word()
            ));
        }
        if let Some(why) = crash_after(lines) {
            return Some(why);
        }
    }
    let later = later?;
    if let Some(state) = not_running(&section(later, "remoteproc").unwrap_or_default()) {
        return Some(format!("{MSS_NAME} is {state} at the run's last read"));
    }
    crash_after(section(later, "dmesg").unwrap_or_default())
}

/// The modem's remoteproc state when the step began, when it was not running then.
fn down_before(set: &str) -> Option<String> {
    not_running(&section(set, "modem-before").unwrap_or_default())
}

/// The modem remoteproc's state word among `NAME STATE` lines, when it is there and not running (the kernel's lines, which start `[`, are passed over).
fn not_running(lines: &[&str]) -> Option<String> {
    let procs: Vec<&str> = lines
        .iter()
        .copied()
        .filter(|l| !l.trim_start().starts_with('['))
        .collect();
    remoteprocs_in(&format!("---remoteproc\n{}", procs.join("\n")))
        .ok()?
        .into_iter()
        .find(|(name, state)| name == MSS_NAME && *state != State::Running)
        .map(|(_, state)| match state {
            State::Running => "running".to_string(),
            State::Offline => "offline".to_string(),
            State::Crashed => "crashed".to_string(),
            State::Other(word) => word,
        })
}

/// The outcome of the decision, judged from the kept text of the sets and, when there is one, the run's later read (read.txt), whose mode is the newest.
pub fn outcome(set: &str, later: Option<&str>) -> Outcome {
    if let Some(why) = down_after_a_set(set, later) {
        return Outcome::E(why);
    }
    let low = SetAnswer::of(set, Mode::LowPower);
    let online = SetAnswer::of(set, Mode::Online);
    let reads_online = later
        .and_then(|read| mode_in(read, "operating-mode"))
        .or_else(|| mode_in(set, "mode-after-online"));
    let none = |why: &str| {
        Outcome::NoLetter(format!(
            "{why} (low-power {}, online {}, the mode then {})",
            low.said(),
            online.said(),
            reads_online.as_deref().unwrap_or("not read")
        ))
    };
    let is_online = reads_online.as_deref() == Some("online");
    if let Some(state) = down_before(set) {
        return none(&format!(
            "{MSS_NAME} was {state} before the first set, so the sets say nothing of the mode"
        ));
    }
    match (&low, &online) {
        (SetAnswer::Accepted, SetAnswer::Accepted) if is_online => Outcome::A,
        (SetAnswer::Refused(word), SetAnswer::Accepted) if is_online => Outcome::C(word.clone()),
        (_, SetAnswer::Accepted) if !is_online => {
            none("online was accepted and the mode is not online")
        }
        (SetAnswer::Accepted, SetAnswer::Refused(word)) => Outcome::B(word.clone()),
        (SetAnswer::Refused(low), SetAnswer::Refused(online)) => Outcome::D {
            low_power: low.clone(),
            online: online.clone(),
        },
        _ => none("not one of the five"),
    }
}

/// The outcomes decision 2026-12-23-walleye-modem-mode-is-ours-to-set named beforehand.
#[derive(Debug, PartialEq)]
pub enum Outcome {
    /// (a) both accepted, the mode reads online
    A,
    /// (b) low-power accepted, online refused with this word
    B(String),
    /// (c) low-power refused with this word, online accepted and read: (a) with that note
    C(String),
    /// (d) both refused
    D { low_power: String, online: String },
    /// (e) the modem down or a DOG_HB after a set
    E(String),
    /// none of the five: why
    NoLetter(String),
}

impl Outcome {
    fn said(&self) -> String {
        match self {
            Outcome::A => "outcome (a): both sets accepted, the mode reads online".into(),
            Outcome::B(word) => format!("outcome (b): low-power accepted, online refused ({word})"),
            Outcome::C(word) => format!(
                "outcome (c): low-power refused ({word}), online accepted, the mode reads online: (a) with that note"
            ),
            Outcome::D { low_power, online } => format!(
                "outcome (d): both sets refused (low-power {low_power}, online {online})"
            ),
            Outcome::E(why) => format!("outcome (e): the modem down or DOG_HB after a set: {why}"),
            Outcome::NoLetter(why) => format!("no outcome letter: {why}"),
        }
    }
}

/// The run's sentence of the sets (set-mode-outcome.txt, printed and part of verdict.txt): the outcome's letter, the mode read after each set and at the later read,
/// why a set was not sent, and that nothing is set back. No answer of the serving system or the signal is in it (they can hold the cell).
pub fn said(set: &str, later: Option<&str>) -> String {
    let read = |mode: Option<String>| mode.unwrap_or_else(|| "not read".into());
    let mut said = format!(
        "{}; the mode read after low-power: {}, after online: {}",
        outcome(set, later).said(),
        read(mode_in(set, "mode-after-low-power")),
        read(mode_in(set, "mode-after-online")),
    );
    if let Some(later) = later {
        said.push_str(&format!(
            ", at the last read: {}",
            read(mode_in(later, "operating-mode"))
        ));
    }
    for why in section(set, "stopped").unwrap_or_default() {
        said.push_str(&format!("; {why}"));
    }
    format!("{said}; {NOT_SET_BACK}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;
    use std::process::Command;

    /// The modem's kernel lines of run 41, as the phone printed them: the first crash at 40.30 s.
    const RUN41: &str = include_str!("../fixtures/modem-run41-dmesg-modem-lines.txt");
    /// Run 45's first mode answer, as the phone printed it.
    const RUN45_MODE: &str = include_str!("../fixtures/modem-run45-operating-mode.txt");

    /// qmicli's answers to a set, in the format of its source (see the module's sources): NOT captured, no phone has printed one yet.
    const ACCEPTED: &str = "[qrtr://0] Operating mode set successfully";
    fn refused(n: u32, word: &str) -> String {
        format!("error: couldn't set operating mode: QMI protocol error ({n}): '{word}'")
    }

    /// A fake phone in a folder: a clock, a remoteproc, `dmesg` printing a file, and a stand-in `qmicli` that records what it was asked,
    /// answers each set from a file and reads back the mode the last accepted set left (else run 45's `shutting-down`).
    struct FakePhone(PathBuf);

    impl FakePhone {
        fn new(name: &str, low_power: &str, online: &str) -> FakePhone {
            let dir =
                std::env::temp_dir().join(format!("wt-modem-set-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(dir.join("sys/class/remoteproc/remoteproc0")).unwrap();
            let p = FakePhone(dir);
            p.write(
                "sys/class/remoteproc/remoteproc0/name",
                &format!("{MSS_NAME}\n"),
            );
            p.write("sys/class/remoteproc/remoteproc0/state", "running\n");
            p.write("uptime", "85.00 0.00\n");
            p.write("dmesg.txt", "");
            p.write("set-low-power", &format!("{low_power}\n"));
            p.write("set-online", &format!("{online}\n"));
            let d = p.0.display().to_string();
            p.tool(
                "qmicli",
                &format!(
                    r#"echo "$3" >> {d}/calls
case "$3" in
--dms-set-operating-mode=*) m=${{3#*=}}; cat {d}/set-$m; grep -q successfully {d}/set-$m && echo $m > {d}/mode; [ -e {d}/after-$m ] && . {d}/after-$m; true ;;
--dms-get-operating-mode) if [ -e {d}/mode ]; then printf "[qrtr://0] Operating mode retrieved:\n\tMode: '%s'\n\tHW restricted: 'no'\n" $(cat {d}/mode); else printf '%s\n' "$(sed -n '/Operating mode retrieved/,$p' {d}/run45)"; fi ;;
--nas-get-serving-system) echo "a stand-in serving system" ;;
--nas-get-signal-strength) echo "a stand-in signal strength" ;;
esac"#
                ),
            );
            p.write("run45", RUN45_MODE);
            p.tool("dmesg", &format!("cat {d}/dmesg.txt"));
            p
        }

        fn write(&self, name: &str, text: &str) {
            std::fs::write(self.0.join(name), text).unwrap();
        }

        fn tool(&self, name: &str, body: &str) {
            self.write(name, &format!("#!/bin/sh\n{body}\n"));
            std::fs::set_permissions(self.0.join(name), PermissionsExt::from_mode(0o755)).unwrap();
        }

        /// One line of the step run as the phone's shell runs it, between its markers; the phone's places are this folder's.
        fn ask(&self, line: &str) -> String {
            let d = self.0.display().to_string();
            let line = line
                .replace("/proc/uptime", &format!("{d}/uptime"))
                .replace("/sys/class", &format!("{d}/sys/class"));
            let path = format!("{d}:{}", std::env::var("PATH").unwrap());
            let out = Command::new("sh")
                .args(["-c", &crate::phone::marked(1, &line)])
                .env("PATH", path)
                .output()
                .unwrap();
            let said = String::from_utf8_lossy(&out.stdout).into_owned();
            said.strip_prefix("WT-BEGIN-1\n")
                .and_then(|s| s.strip_suffix("WT-END-1\n"))
                .unwrap_or_else(|| panic!("the line did not run from marker to marker: {said}"))
                .to_string()
        }

        /// The whole step on this phone with all the time it wants.
        fn set(&self) -> String {
            set_the_mode(|line, _| Ok((self.ask(line), true)), |_| Ok(()))
        }

        /// What qmicli was asked, in order.
        fn asked(&self) -> Vec<String> {
            std::fs::read_to_string(self.0.join("calls"))
                .unwrap_or_default()
                .lines()
                .map(str::to_string)
                .collect()
        }
    }

    impl Drop for FakePhone {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    const BOTH: [&str; 6] = [
        "--dms-set-operating-mode=low-power",
        "--dms-get-operating-mode",
        "--dms-set-operating-mode=online",
        "--dms-get-operating-mode",
        "--nas-get-serving-system",
        "--nas-get-signal-strength",
    ];

    #[test]
    fn low_power_then_online_are_asked_once_each_and_every_answer_is_kept() {
        let phone = FakePhone::new("a", ACCEPTED, ACCEPTED);
        let kept = phone.set();
        assert_eq!(phone.asked(), BOTH);
        for part in [
            "---set-low-power\nat 85.00\n[qrtr://0] Operating mode set successfully\n---mode-after-low-power\n[qrtr://0] Operating mode retrieved:\n\tMode: 'low-power'",
            "---set-online\nat 85.00\n[qrtr://0] Operating mode set successfully\n---mode-after-online\n[qrtr://0] Operating mode retrieved:\n\tMode: 'online'",
            "---serving-system\na stand-in serving system\n---signal-strength\na stand-in signal strength\n",
        ] {
            assert!(kept.contains(part), "{part:?} is not in {kept}");
        }
        assert_eq!(outcome(&kept, None), Outcome::A);
    }

    #[test]
    fn online_refused_after_low_power_is_b_and_keeps_the_modems_word() {
        for (n, word) in [
            (52, "DeviceNotReady"),
            (60, "InvalidTransition"),
            (3, "Internal"),
        ] {
            let phone = FakePhone::new(&format!("b{n}"), ACCEPTED, &refused(n, word));
            let kept = phone.set();
            assert!(kept.contains(&refused(n, word)), "{kept}");
            assert_eq!(outcome(&kept, None), Outcome::B(word.into()));
        }
    }

    /// (c) and (d): after a refused low-power, online is still asked once.
    #[test]
    fn low_power_refused_still_asks_online_once() {
        let phone = FakePhone::new("c", &refused(60, "InvalidTransition"), ACCEPTED);
        let kept = phone.set();
        assert_eq!(phone.asked(), BOTH);
        assert_eq!(outcome(&kept, None), Outcome::C("InvalidTransition".into()));

        let phone = FakePhone::new(
            "d",
            &refused(60, "InvalidTransition"),
            &refused(52, "DeviceNotReady"),
        );
        let kept = phone.set();
        assert_eq!(phone.asked(), BOTH);
        assert_eq!(
            outcome(&kept, None),
            Outcome::D {
                low_power: "InvalidTransition".into(),
                online: "DeviceNotReady".into()
            }
        );
        // the mode read back is the captured one, untouched
        assert!(kept.contains("Mode: 'shutting-down'"), "{kept}");
    }

    /// (e): a crash the kernel prints after the first set ends the sets; one from before it (run 41's at 40.30 s, the set at 85 s) does not.
    #[test]
    fn a_modem_crash_after_a_set_is_e_and_online_is_not_asked() {
        let phone = FakePhone::new("e", ACCEPTED, ACCEPTED);
        phone.write("uptime", "30.00 0.00\n");
        phone.write(
            "after-low-power",
            &format!(
                "cat > {}/dmesg.txt <<'EOF'\n{RUN41}EOF\n",
                phone.0.display()
            ),
        );
        let kept = phone.set();
        assert_eq!(phone.asked(), BOTH[..2]);
        let Outcome::E(why) = outcome(&kept, None) else {
            panic!("{:?}: {kept}", outcome(&kept, None))
        };
        assert!(why.contains("DOG_HB"), "{why}");

        let phone = FakePhone::new("e-before", ACCEPTED, ACCEPTED);
        phone.write("dmesg.txt", RUN41);
        let kept = phone.set();
        assert_eq!(phone.asked(), BOTH);
        assert_eq!(outcome(&kept, None), Outcome::A);
    }

    #[test]
    fn a_remoteproc_no_longer_running_after_a_set_is_e() {
        let phone = FakePhone::new("e-state", ACCEPTED, ACCEPTED);
        phone.write(
            "after-low-power",
            &format!(
                "echo crashed > {}/sys/class/remoteproc/remoteproc0/state\n",
                phone.0.display()
            ),
        );
        let kept = phone.set();
        assert_eq!(phone.asked(), BOTH[..2]);
        assert_eq!(
            outcome(&kept, None),
            Outcome::E(format!("{MSS_NAME} is crashed after the low-power set"))
        );
    }

    /// A dog that bites after the step is seen by the run's last read, and outweighs what the sets said.
    #[test]
    fn a_dog_in_the_later_read_is_e() {
        let phone = FakePhone::new("e-later", ACCEPTED, ACCEPTED);
        phone.write("uptime", "30.00 0.00\n");
        let kept = phone.set();
        assert_eq!(outcome(&kept, None), Outcome::A);
        let read = format!("---remoteproc\n{MSS_NAME} running\n---dmesg\n{RUN41}---end");
        assert!(matches!(outcome(&kept, Some(&read)), Outcome::E(_)));
        // the last read's mode is the newest: online accepted and read, then not online any more, is none of the five
        let read = format!("{RUN45_MODE}---remoteproc\n{MSS_NAME} running\n---dmesg\n---end");
        let Outcome::NoLetter(why) = outcome(&kept, Some(&read)) else {
            panic!("{:?}", outcome(&kept, Some(&read)))
        };
        assert!(why.contains("shutting-down"), "{why}");
    }

    /// A set the modem never answered is not a refusal: no letter, its words kept, and online still asked.
    #[test]
    fn an_unanswered_set_has_no_letter() {
        for (name, words) in [
            ("timeout", "error: operation failed: Transaction timed out"),
            ("cut", "Terminated"),
        ] {
            let phone = FakePhone::new(name, words, ACCEPTED);
            let kept = phone.set();
            assert_eq!(phone.asked(), BOTH);
            let Outcome::NoLetter(why) = outcome(&kept, None) else {
                panic!("{:?}", outcome(&kept, None))
            };
            assert!(
                why.contains("low-power") && why.contains("no answer"),
                "{why}"
            );
        }
    }

    /// A line that does not finish was still sent: with nothing printed it is a set with no answer, never one not sent, and a modem the
    /// later read finds down is (e) all the same.
    #[test]
    fn a_set_line_that_does_not_finish_was_sent_and_a_modem_then_down_is_e() {
        let kept = set_the_mode(|_, _| Ok((String::new(), false)), |_| Ok(()));
        assert!(
            kept.contains("---stopped\nthe low-power line was not finished within 18 s"),
            "{kept}"
        );
        let Outcome::NoLetter(why) = outcome(&kept, None) else {
            panic!("{:?}", outcome(&kept, None))
        };
        assert!(
            why.contains("low-power no answer (nothing printed), online not sent"),
            "{why}"
        );
        let read = format!("---remoteproc\n{MSS_NAME} crashed\n---dmesg\n{RUN41}---end");
        assert_eq!(
            outcome(&kept, Some(&read)),
            Outcome::E(format!("{MSS_NAME} is crashed at the run's last read"))
        );
    }

    /// What an unfinished line had printed is kept: qmicli's answer to the online set stands.
    #[test]
    fn what_an_unfinished_line_printed_is_kept() {
        let phone = FakePhone::new("cut-online", ACCEPTED, ACCEPTED);
        let kept = set_the_mode(
            |line, _| {
                let whole = phone.ask(line);
                Ok(match whole.split_once("---mode-after-online") {
                    Some((head, _)) => (head.to_string(), false),
                    None => (whole, true),
                })
            },
            |_| Ok(()),
        );
        assert!(
            kept.contains("---set-online\nat 85.00\n[qrtr://0] Operating mode set successfully"),
            "{kept}"
        );
        assert!(
            kept.contains("the online line was not finished within 26 s"),
            "{kept}"
        );
        let read = format!("---operating-mode\nat 120.00\n[qrtr://0] Operating mode retrieved:\n\tMode: 'online'\n---remoteproc\n{MSS_NAME} running\n---dmesg\n---end");
        assert_eq!(outcome(&kept, Some(&read)), Outcome::A);
    }

    /// A modem already down when the step starts is not the sets' doing: no letter, and it is said.
    #[test]
    fn a_modem_down_before_the_first_set_is_not_e() {
        let phone = FakePhone::new(
            "down-before",
            &refused(3, "Internal"),
            &refused(3, "Internal"),
        );
        phone.write("sys/class/remoteproc/remoteproc0/state", "offline\n");
        let kept = phone.set();
        let Outcome::NoLetter(why) = outcome(&kept, None) else {
            panic!("{:?}: {kept}", outcome(&kept, None))
        };
        assert!(why.contains("offline before the first set"), "{why}");
    }

    /// The sentence carries the letter, each mode read, the reset, and no word of the serving system.
    #[test]
    fn the_sentence_names_the_outcome_the_modes_and_that_nothing_is_set_back() {
        let phone = FakePhone::new("said", ACCEPTED, &refused(52, "DeviceNotReady"));
        let kept = phone.set();
        let read = format!("---operating-mode\nat 120.00\n[qrtr://0] Operating mode retrieved:\n\tMode: 'low-power'\n---remoteproc\n{MSS_NAME} running\n---dmesg\n---end");
        assert_eq!(
            said(&kept, Some(&read)),
            format!("outcome (b): low-power accepted, online refused (DeviceNotReady); the mode read after low-power: low-power, after online: low-power, at the last read: low-power; {NOT_SET_BACK}")
        );
    }

    /// A set that would not fit the run's window is not sent, and the kept text says so.
    #[test]
    fn a_set_that_does_not_fit_is_not_sent_and_said() {
        let phone = FakePhone::new("late", ACCEPTED, ACCEPTED);
        let kept = set_the_mode(
            |line, _| Ok((phone.ask(line), true)),
            |_| Err("too late".into()),
        );
        assert!(phone.asked().is_empty());
        assert!(
            kept.contains("---stopped\nthe low-power set was not sent: too late"),
            "{kept}"
        );
        assert!(matches!(outcome(&kept, None), Outcome::NoLetter(_)));

        let kept = set_the_mode(
            |line, _| Ok((phone.ask(line), true)),
            |need| {
                if need == LOW_POWER_S {
                    Ok(())
                } else {
                    Err("too late".into())
                }
            },
        );
        assert_eq!(phone.asked(), BOTH[..2]);
        assert!(
            kept.contains("---stopped\nthe online set was not sent: too late"),
            "{kept}"
        );

        let kept = set_the_mode(|_, _| Err("the link is closed".into()), |_| Ok(()));
        assert!(
            kept.contains(
                "---stopped\nthe low-power line was not taken by the phone: the link is closed"
            ),
            "{kept}"
        );
    }

    /// Each line fits the phone's shell and is given its phone-side bounds and the host's margin; qmicli's own 10 s for a set is inside ours.
    #[test]
    fn the_lines_fit_the_shell_and_their_bounds_follow_their_questions() {
        for mode in [Mode::LowPower, Mode::Online] {
            let line =
                crate::phone::marked(u32::MAX, &set_command_on(mode, "/proc/uptime", "/sys"));
            assert!(line.len() <= crate::phone::LINE_MAX, "{} bytes", line.len());
            assert_eq!(line.matches("--dms-set-operating-mode=").count(), 1);
            assert!(line.contains(&format!(
                "timeout -k 1 {SET_ASK_S} qmicli -d qrtr://0 --dms-set-operating-mode={}",
                mode.word()
            )));
        }
        const { assert!(SET_ASK_S > 10) };
        assert_eq!(LOW_POWER_S, (SET_ASK_S + 1) + (QMI_ASK_S + 1) + 2);
        assert_eq!(ONLINE_S, (SET_ASK_S + 1) + 3 * (QMI_ASK_S + 1) + 2);
    }
}
