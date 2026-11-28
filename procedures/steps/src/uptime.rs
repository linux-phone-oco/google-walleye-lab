// SPDX-License-Identifier: MIT OR Apache-2.0
//! The phone's uptime at every step of a boot that may lose its shell (item walleye-osfact-display-nfc-order-swapped; decision 2026-11-28-walleye-osfact-shell-death-told-by-order).
//! A step wrapped by [`Lab::timed`] runs, then the phone is asked `cat /proc/uptime` on a NEW connection and one line is added to `uptimes.txt` in the run's folder:
//! `after STEP: passed, uptime N s`, or `after STEP: stopped (why), uptime N s`. A phone that does not answer is told with the last uptime it did answer
//! (`... no answer; the last uptime answered was N s, after STEP`), never as a verdict on a part: with the display read before the NFC open, the line where the
//! answers stop and the order of the steps say which of the two (the open, or the time the image has) the shell died of.
//! A step's judgement can be held ([`Held`]) so a failed display read does not hide the NFC read of the same boot: the held verdict is given back by its own step, after the reads.

use crate::lab::Lab;
use crate::touch::parse_uptime;
use std::{cell::RefCell, rc::Rc, time::Duration};

type Done = Result<(), String>;

/// The file of a run's folder that holds one line per step.
pub const UPTIMES_FILE: &str = "uptimes.txt";
/// What the phone is asked (busybox prints the file's two numbers).
const ASK: &str = "cat /proc/uptime";

/// The line for a step that ended: how it ended and what the phone answered, or that it did not.
pub fn line(
    at: &str,
    stopped: Option<&str>,
    answer: Result<&str, &str>,
    log_so_far: &str,
) -> String {
    let how = match stopped {
        None => "passed".to_string(),
        Some(why) => format!("stopped ({})", one_line(why)),
    };
    match answer {
        Ok(text) => match parse_uptime(text) {
            Some(n) => format!("after {at}: {how}, uptime {n} s"),
            None => format!(
                "after {at}: {how}, the uptime answer could not be read ({})",
                one_line(text)
            ),
        },
        Err(e) => match last_answered(log_so_far) {
            Some((n, step)) => format!(
                "after {at}: {how}, no answer ({}); the last uptime answered was {n} s, after {step}",
                one_line(e)
            ),
            None => format!(
                "after {at}: {how}, no answer ({}); no uptime was answered before",
                one_line(e)
            ),
        },
    }
}

/// The last uptime a run's lines say the phone answered, and the step it was after.
pub fn last_answered(log: &str) -> Option<(u64, String)> {
    log.lines().rev().find_map(|l| {
        let rest = l.strip_prefix("after ")?;
        let (step, tail) = rest.split_once(": ")?;
        let n = tail
            .rsplit_once(", uptime ")?
            .1
            .strip_suffix(" s")?
            .parse()
            .ok()?;
        Some((n, step.to_string()))
    })
}

/// A reason on one line: it is read in a file of one line per step, and a failed step's message may have many.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// How a timed step ends: its own answer, unless the phone did not answer the uptime (a step that passed on a phone that no longer answers is a stopped run) or the line could not be kept.
pub fn finish(done: Done, told: Result<(String, bool), String>) -> Done {
    match (done, told) {
        (Ok(()), Ok((_, true))) => Ok(()),
        (Ok(()), Ok((said, false))) => Err(format!(
            "the step passed but the phone does not answer [{said}]"
        )),
        (Ok(()), Err(e)) => Err(e),
        (Err(e), Ok((said, _))) => Err(format!("{e} [{said}]")),
        (Err(e), Err(k)) => Err(format!("{e} [{k}]")),
    }
}

impl Lab {
    /// The step `f`, then the phone's uptime on a new connection, kept as one line of `uptimes.txt`; see [`finish`].
    pub fn timed(
        &self,
        at: &str,
        f: impl FnOnce() -> Done + 'static,
    ) -> impl FnOnce() -> Done + 'static {
        let lab = self.clone();
        let at = at.to_string();
        move || {
            let done = f();
            let told = lab.tell_uptime(&at, done.as_ref().err().map(|e| e.as_str()));
            finish(done, told)
        }
    }

    /// Ask the uptime on a new connection and keep the line: the line, and whether the phone answered (an error only when the line could not be kept).
    fn tell_uptime(&self, at: &str, stopped: Option<&str>) -> Result<(String, bool), String> {
        let path = self.s.out.join(UPTIMES_FILE);
        let so_far = match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(format!("{}: {e}", path.display())),
        };
        let asked = self
            .shell_that_answers()
            .and_then(|mut sh| sh.run(ASK, Duration::from_secs(5)));
        let said = line(
            at,
            stopped,
            asked.as_deref().map_err(|e| e.as_str()),
            &so_far,
        );
        let said = if asked.is_err() {
            format!("{said}; {}", host_view(&self.s.address))
        } else {
            said
        };
        self.save(UPTIMES_FILE, &format!("{so_far}{said}"))?;
        println!("  {said}");
        Ok((said, asked.is_ok()))
    }
}

/// What the lab host sees of a phone whose shell does not answer: its gadget on the USB bus (`lsusb -d 1d6b:0104`) and whether its net answers one ping. Told apart: a phone that reset leaves the bus (and comes back as something else),
/// a hung one keeps the gadget listed and may still answer the ping (research walleye-osfact-shell-and-nfc-share-what). Each part is "not known yet" when its tool could not be run.
pub fn host_view(address: &str) -> String {
    let usb = std::process::Command::new("lsusb")
        .args(["-d", "1d6b:0104"])
        .output()
        .ok()
        .map(|o| !String::from_utf8_lossy(&o.stdout).trim().is_empty());
    let ping = std::process::Command::new("ping")
        .args(["-c", "1", "-W", "2", address])
        .output()
        .ok()
        .map(|o| o.status.success());
    view_text(usb, ping)
}

/// The words for [`host_view`]'s two answers.
pub fn view_text(usb: Option<bool>, ping: Option<bool>) -> String {
    let word = |known: Option<bool>, yes: &str, no: &str| match known {
        Some(true) => yes.to_string(),
        Some(false) => no.to_string(),
        None => "not known yet".to_string(),
    };
    format!(
        "the host sees: gadget 1d6b:0104 {}; ping {}",
        word(usb, "on the bus", "gone from the bus"),
        word(ping, "answered", "not answered")
    )
}

/// A judgement that failed, kept to be given back by a later step.
#[derive(Clone, Default)]
pub struct Held(Rc<RefCell<Option<String>>>);

impl Held {
    /// The step `f` run so that its failure is kept, not returned: the run goes on to its next step.
    pub fn hold(&self, f: impl FnOnce() -> Done + 'static) -> impl FnOnce() -> Done + 'static {
        let cell = self.0.clone();
        move || {
            if let Err(e) = f() {
                println!("  held until the reads are done: {e}");
                *cell.borrow_mut() = Some(e);
            }
            Ok(())
        }
    }

    /// A later step `f`, run so that a failure of it also says what is held: the display's judgement is not lost when a step after it stops the run.
    pub fn alongside(&self, f: impl FnOnce() -> Done + 'static) -> impl FnOnce() -> Done + 'static {
        let cell = self.0.clone();
        move || {
            f().map_err(|e| match cell.borrow().as_ref() {
                Some(held) => format!("{e}; the display's judgement, held: {held}"),
                None => e,
            })
        }
    }
    /// The held failure, given back: the step that fails the run with what the held step said.
    pub fn give_back(&self) -> impl FnOnce() -> Done + 'static {
        let cell = self.0.clone();
        move || match cell.borrow_mut().take() {
            Some(e) => Err(e),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lab machine's own /proc/uptime (research walleye-bootimage/2026-11-28-uptime-format): the format the phone's `cat /proc/uptime` prints.
    const CAPTURED: &str =
        include_str!("../../../tests/fixtures/phone-text/proc-uptime-lab-host-2026-11-28.cap");

    #[test]
    fn a_step_that_passed_is_told_with_the_captured_uptime() {
        assert_eq!(
            line("the display read", None, Ok(CAPTURED), ""),
            "after the display read: passed, uptime 562809 s"
        );
    }

    #[test]
    fn a_step_that_stopped_says_why_on_one_line() {
        let l = line("the display read", Some("a\nb  c"), Ok(CAPTURED), "");
        assert!(
            l.starts_with("after the display read: stopped (a b c), uptime "),
            "{l}"
        );
    }

    #[test]
    fn a_dead_shell_is_told_with_the_last_uptime_it_answered() {
        let first = line("the shell answers", None, Ok("17.50 30.0"), "");
        let second = line(
            "the display read",
            None,
            Ok("41.25 90.0"),
            &format!("{first}\n"),
        );
        let log = format!("{first}\n{second}\n");
        let dead = line(
            "the nfc0 open",
            Some("no shell"),
            Err("connection refused"),
            &log,
        );
        assert_eq!(
            dead,
            "after the nfc0 open: stopped (no shell), no answer (connection refused); the last uptime answered was 41 s, after the display read"
        );
    }

    #[test]
    fn a_shell_dead_from_the_first_step_says_no_uptime_was_answered() {
        let dead = line("the shell answers", Some("x"), Err("refused"), "");
        assert!(dead.ends_with("no uptime was answered before"), "{dead}");
    }

    #[test]
    fn the_last_answered_skips_the_lines_that_were_not_answers() {
        let log = "after a: passed, uptime 7 s\nafter b: stopped (x), no answer (y); the last uptime answered was 7 s, after a\n";
        assert_eq!(last_answered(log), Some((7, "a".to_string())));
        assert_eq!(last_answered(""), None);
    }

    #[test]
    fn the_host_view_tells_a_reset_from_a_hang() {
        assert_eq!(
            view_text(Some(false), Some(false)),
            "the host sees: gadget 1d6b:0104 gone from the bus; ping not answered"
        );
        assert_eq!(
            view_text(Some(true), Some(false)),
            "the host sees: gadget 1d6b:0104 on the bus; ping not answered"
        );
        assert_eq!(
            view_text(None, Some(true)),
            "the host sees: gadget 1d6b:0104 not known yet; ping answered"
        );
    }

    #[test]
    fn a_dead_line_with_the_host_view_still_gives_the_last_uptime() {
        let first = line("the shell answers", None, Ok("17.50 30.0"), "");
        let dead = line(
            "the nfc0 open",
            Some("x"),
            Err("refused"),
            &format!("{first}\n"),
        );
        let with_view = format!("{dead}; {}", view_text(Some(true), Some(true)));
        let log = format!("{first}\n{with_view}\n");
        assert_eq!(
            last_answered(&log),
            Some((17, "the shell answers".to_string()))
        );
    }
    #[test]
    fn a_held_failure_is_given_back_once_and_the_run_goes_on_meanwhile() {
        let held = Held::default();
        assert_eq!(held.hold(|| Err("signs failed".into()))(), Ok(()));
        assert_eq!(held.give_back()(), Err("signs failed".to_string()));
        assert_eq!(held.give_back()(), Ok(()));
        assert_eq!(held.hold(|| Ok(()))(), Ok(()));
        assert_eq!(held.give_back()(), Ok(()));
    }
}

#[test]
fn a_step_that_passed_on_a_phone_that_does_not_answer_is_a_stopped_run() {
    let e = finish(
        Ok(()),
        Ok(("after x: passed, no answer (gone)".into(), false)),
    )
    .unwrap_err();
    assert!(
        e.contains("does not answer") && e.contains("no answer (gone)"),
        "{e}"
    );
    assert_eq!(
        finish(Ok(()), Ok(("after x: passed, uptime 5 s".into(), true))),
        Ok(())
    );
    let e = finish(
        Err("signs".into()),
        Ok(("after x: stopped (signs), uptime 5 s".into(), true)),
    )
    .unwrap_err();
    assert!(e.starts_with("signs [after x"), "{e}");
    assert_eq!(
        finish(Ok(()), Err("not kept".into())),
        Err("not kept".to_string())
    );
}

#[test]
fn a_step_that_stops_the_run_carries_the_held_judgement() {
    let held = Held::default();
    assert_eq!(
        held.alongside(|| Err("open failed".into()))(),
        Err("open failed".to_string())
    );
    held.hold(|| Err("signs failed".into()))().unwrap();
    let e = held.alongside(|| Err("open failed".into()))().unwrap_err();
    assert!(
        e.contains("open failed") && e.contains("held: signs failed"),
        "{e}"
    );
    assert_eq!(held.alongside(|| Ok(()))(), Ok(()));
}

#[cfg(test)]
mod procedure_order {
    /// The decision's order, read from the procedure's own source: the shell answers, the display is read, then nfc0 is opened; every phone step is timed.
    #[test]
    fn the_osfact_procedure_reads_the_display_before_it_opens_nfc0_and_times_each_step() {
        let src = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../osfact-display-nfc-on-the-pixel-2.rs"
        ))
        .unwrap();
        let at = |needle: &str| {
            src.find(needle)
                .unwrap_or_else(|| panic!("the procedure has no `{needle}`"))
        };
        let shell = at("shell_answers_and_the_image_has_its_delay");
        let display = at("the_signs_are_read_and_judged");
        let read = at("the_nfc_is_read");
        let open = at("the_nfc0_is_opened()");
        let clock = at("the_clock_summary_is_read()");
        let judged = at("give_back()");
        assert!(
            shell < display && display < read && read < open && open < clock && clock < judged,
            "{shell} {display} {read} {open} {clock} {judged}"
        );
        assert_eq!(
            src.matches(".timed(").count(),
            8,
            "the shell, the display, the nfc read and the five pieces of the open are each timed"
        );
    }
}
