// SPDX-License-Identifier: MIT OR Apache-2.0
//! The guided touch test (item walleye-touch-guided-test; decision 2026-12-01-walleye-touch-on-the-composed-base-guided-on-screen):
//! the phone's screen asks the author for one touch at a time - each corner, then a left-to-right swipe - and the touch node's
//! events say whether he did it. The author needs only the glass; the host reads the events over the lab connection.
//!
//! Everything that decides is pure and tested on text a phone printed: the event layout and the contacts are read from
//! `fixtures/touch-corners-run-20261119.txt`, lines 928-1174 of the events the z21 touch run of 2026-11-19 saved
//! (research walleye-z21-touch-events-pass; its four taps are the bottom-right, bottom-left, top-left and top-right corners of the
//! 1080x1920 glass, the panel size the Android driver printed: "max x = 1079 max y = 1919", research walleye-android-touch-capture).
//! No captured left-to-right swipe exists yet: its tests rewrite the values of a captured line (`line_with`), and the run saves the
//! first real one.

use std::time::{Duration, Instant};

/// Linux input event types and codes (include/uapi/linux/input-event-codes.h), as the 24-byte `struct input_event` of a 64-bit
/// kernel prints them: 16 bytes of time, type u16, code u16, value i32, little endian.
const EV_SYN: u16 = 0;
const EV_ABS: u16 = 3;
const ABS_MT_SLOT: u16 = 0x2f;
const ABS_MT_POSITION_X: u16 = 0x35;
const ABS_MT_POSITION_Y: u16 = 0x36;
const ABS_MT_TRACKING_ID: u16 = 0x39;

/// One input event.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Event {
    pub kind: u16,
    pub code: u16,
    pub value: i32,
}

/// The event an `od -An -tx1 -w24` line spells; None for any other line.
pub fn parse_event(line: &str) -> Option<Event> {
    let b: Vec<u8> = line
        .split_whitespace()
        .map(|t| u8::from_str_radix(t, 16).ok())
        .collect::<Option<_>>()?;
    if b.len() != 24 {
        return None;
    }
    Some(Event {
        kind: u16::from_le_bytes([b[16], b[17]]),
        code: u16::from_le_bytes([b[18], b[19]]),
        value: i32::from_le_bytes([b[20], b[21], b[22], b[23]]),
    })
}

/// The glass: the largest x and y the touch reports.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Panel {
    pub max_x: i32,
    pub max_y: i32,
}

/// One finger's touch, from landing to lift (first finger only: the slot 0).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Contact {
    pub start: (i32, i32),
    pub end: (i32, i32),
}

/// Follows the events and says each time the first finger lifts.
#[derive(Default)]
pub struct Tracker {
    slot: i32,
    x: Option<i32>,
    y: Option<i32>,
    down: bool,
    start: Option<(i32, i32)>,
}

impl Tracker {
    /// A step that timed out: a finger still down is not the next ask's touch.
    pub fn abandon(&mut self) {
        self.down = false;
        self.start = None;
    }

    pub fn feed(&mut self, e: Event) -> Option<Contact> {
        match (e.kind, e.code) {
            (EV_ABS, ABS_MT_SLOT) => self.slot = e.value,
            _ if self.slot != 0 => {}
            (EV_ABS, ABS_MT_TRACKING_ID) if e.value >= 0 => {
                self.down = true;
                self.start = None; // x and y stay: the kernel sends only an axis that changed from the slot's last value
            }
            (EV_ABS, ABS_MT_TRACKING_ID) => {
                let c = self
                    .start
                    .zip(self.x.zip(self.y))
                    .map(|(start, end)| Contact { start, end });
                self.down = false;
                self.start = None;
                return c;
            }
            (EV_ABS, ABS_MT_POSITION_X) => self.x = Some(e.value),
            (EV_ABS, ABS_MT_POSITION_Y) => self.y = Some(e.value),
            (EV_SYN, _) if self.down && self.start.is_none() => {
                self.start = self.x.zip(self.y);
            }
            _ => {}
        }
        None
    }
}

/// How long a verdict stays on the glass before the next ask clears it.
pub const VERDICT_HOLD: Duration = Duration::from_secs(2);

/// What the author is asked for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Ask {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    SwipeRight,
}

/// The asks, in order.
pub const ASKS: [Ask; 5] = [
    Ask::TopLeft,
    Ask::TopRight,
    Ask::BottomLeft,
    Ask::BottomRight,
    Ask::SwipeRight,
];

/// A corner is the quarter of the glass in each direction; a tap stays within a fifth of the width; a swipe starts in the left
/// third, ends in the right third and keeps within a third of the height.
const CORNER_PERCENT: i32 = 25;
const TAP_TRAVEL_PERCENT: i32 = 20;
const SWIPE_EDGE_PERCENT: i32 = 33;
const SWIPE_DRIFT_PERCENT: i32 = 33;

impl Ask {
    pub fn what(self) -> &'static str {
        match self {
            Ask::TopLeft => "tap the TOP LEFT corner",
            Ask::TopRight => "tap the TOP RIGHT corner",
            Ask::BottomLeft => "tap the BOTTOM LEFT corner",
            Ask::BottomRight => "tap the BOTTOM RIGHT corner",
            Ask::SwipeRight => "swipe from the LEFT edge to the RIGHT edge",
        }
    }
}

fn percent(of: i32, p: i32) -> i32 {
    of * p / 100
}

/// Whether the contact is the asked touch; Err says what it was instead.
pub fn judge(ask: Ask, c: &Contact, p: &Panel) -> Result<(), String> {
    let (sx, sy) = c.start;
    let (ex, ey) = c.end;
    let seen = format!(
        "from ({sx},{sy}) to ({ex},{ey}) on a {}x{} glass",
        p.max_x + 1,
        p.max_y + 1
    );
    let (left, top) = (
        sx <= percent(p.max_x, CORNER_PERCENT),
        sy <= percent(p.max_y, CORNER_PERCENT),
    );
    let (right, bottom) = (
        sx >= p.max_x - percent(p.max_x, CORNER_PERCENT),
        sy >= p.max_y - percent(p.max_y, CORNER_PERCENT),
    );
    let in_corner = match ask {
        Ask::TopLeft => left && top,
        Ask::TopRight => right && top,
        Ask::BottomLeft => left && bottom,
        Ask::BottomRight => right && bottom,
        Ask::SwipeRight => false,
    };
    if ask == Ask::SwipeRight {
        let travel = ex - sx;
        if sx > percent(p.max_x, SWIPE_EDGE_PERCENT) {
            return Err(format!("the swipe did not start at the left edge: {seen}"));
        }
        if ex < p.max_x - percent(p.max_x, SWIPE_EDGE_PERCENT) {
            return Err(if travel < 0 {
                format!("the swipe went right to left: {seen}")
            } else {
                format!("the swipe did not reach the right edge: {seen}")
            });
        }
        if (ey - sy).abs() > percent(p.max_y, SWIPE_DRIFT_PERCENT) {
            return Err(format!("the swipe drifted up or down: {seen}"));
        }
        return Ok(());
    }
    if !in_corner {
        return Err(format!("the touch landed outside the asked corner: {seen}"));
    }
    if (ex - sx).abs() > percent(p.max_x, TAP_TRAVEL_PERCENT)
        || (ey - sy).abs() > percent(p.max_y, TAP_TRAVEL_PERCENT)
    {
        return Err(format!("the finger moved, a tap was asked: {seen}"));
    }
    Ok(())
}

/// What the glass shows while the author is asked: the step, the ask, the time he has.
pub fn ask_text(n: usize, total: usize, ask: Ask, seconds: u64) -> String {
    format!("TOUCH TEST {n}/{total}: {} ({seconds} s)", ask.what())
}

/// What the glass shows once the step is judged.
pub fn result_text(n: usize, total: usize, ask: Ask, verdict: &Result<(), String>) -> String {
    match verdict {
        Ok(()) => format!("TOUCH TEST {n}/{total}: PASS - {}", ask.what()),
        Err(why) => format!("TOUCH TEST {n}/{total}: FAIL - {} - {why}", ask.what()),
    }
}

/// The shell command that clears the glass and writes `text` on it (tty1). The text holds no quote.
pub fn tty_command(text: &str) -> Result<String, String> {
    if text.contains('\'') || text.contains('%') {
        return Err(format!(
            "the glass text has a quote or a percent sign: {text:?}"
        ));
    }
    Ok(format!(
        "printf '\\033[2J\\033[H%s\\n' '{text}' > /dev/tty1"
    ))
}

/// Where the asks are shown: the phone's tty1, or a recording in a test.
pub trait Glass {
    fn show(&mut self, text: &str) -> Result<(), String>;
    /// Keep the text on the glass long enough to read (the next ask clears it).
    fn hold(&mut self) {
        std::thread::sleep(VERDICT_HOLD);
    }
}

/// Where the events come from: each line the reader saw, until the reader ends (None).
pub trait Events {
    fn next(&mut self, wait: Duration) -> Option<Option<String>>; // Some(Some(line)), Some(None) = ended, None = nothing yet
}

/// One step's result.
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub ask: Ask,
    pub verdict: Result<(), String>,
}

/// The whole guided test: each ask is shown, the next contact within `step_timeout` is judged, the verdict is shown. All steps are
/// asked even after one fails; `deadline` (the reader's window) ends the test early, and the steps left are failures with that reason.
pub fn run(
    glass: &mut dyn Glass,
    events: &mut dyn Events,
    panel: &Panel,
    step_timeout: Duration,
    deadline: Instant,
) -> Result<Vec<Step>, String> {
    let mut out = Vec::new();
    run_into(glass, events, panel, step_timeout, deadline, &mut out)?;
    Ok(out)
}

/// The same, the steps judged so far kept in `out` even when the glass cannot be written (the report still has them).
pub fn run_into(
    glass: &mut dyn Glass,
    events: &mut dyn Events,
    panel: &Panel,
    step_timeout: Duration,
    deadline: Instant,
    out: &mut Vec<Step>,
) -> Result<(), String> {
    let mut tracker = Tracker::default();
    let mut ended = false;
    for (i, &ask) in ASKS.iter().enumerate() {
        let (n, total) = (i + 1, ASKS.len());
        let left = deadline.saturating_duration_since(Instant::now());
        let wait = step_timeout.min(left);
        glass.show(&ask_text(n, total, ask, wait.as_secs()))?;
        let verdict = if wait.is_zero() || ended {
            Err("the reader window had closed".to_string())
        } else {
            let until = Instant::now() + wait;
            loop {
                let left = until.saturating_duration_since(Instant::now());
                if left.is_zero() {
                    tracker.abandon();
                    break Err(format!("no touch within {} s", wait.as_secs()));
                }
                match events.next(left) {
                    Some(Some(line)) => {
                        if let Some(c) = parse_event(&line).and_then(|e| tracker.feed(e)) {
                            break judge(ask, &c, panel);
                        }
                    }
                    Some(None) => {
                        ended = true;
                        break Err("the reader ended before a touch came".into());
                    }
                    None => {}
                }
            }
        };
        out.push(Step { ask, verdict });
        glass.show(&result_text(n, total, ask, &out[i].verdict))?;
        glass.hold();
    }
    Ok(())
}

/// The steps as lines for the log and the saved file: `pass|fail ASK: detail`.
pub fn report(steps: &[Step]) -> String {
    steps
        .iter()
        .map(|s| match &s.verdict {
            Ok(()) => format!("pass {}", s.ask.what()),
            Err(w) => format!("fail {}: {w}", s.ask.what()),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::collections::VecDeque;

    const PANEL: Panel = Panel {
        max_x: 1079,
        max_y: 1919,
    };
    /// Lines 928-1174 of the events of the z21 touch run of 2026-11-19 (research walleye-z21-touch-events-pass): four corner taps.
    const CAPTURED: &str = include_str!("../fixtures/touch-corners-run-20261119.txt");

    /// A captured line with another type, code and value (the layout of the line is the captured one).
    pub(crate) fn line_with(kind: u16, code: u16, value: i32) -> String {
        let template = CAPTURED.lines().next().unwrap();
        let mut b: Vec<String> = template.split_whitespace().map(String::from).collect();
        for (i, byte) in kind
            .to_le_bytes()
            .iter()
            .chain(code.to_le_bytes().iter())
            .chain(value.to_le_bytes().iter())
            .enumerate()
        {
            b[16 + i] = format!("{byte:02x}");
        }
        b.join(" ")
    }

    /// A touch from (sx,sy) to (ex,ey) as the touch node reports it: down, position, report, move, report, lift, report.
    pub(crate) fn stroke(sx: i32, sy: i32, ex: i32, ey: i32) -> Vec<String> {
        vec![
            line_with(EV_ABS, ABS_MT_TRACKING_ID, 7),
            line_with(EV_ABS, ABS_MT_POSITION_X, sx),
            line_with(EV_ABS, ABS_MT_POSITION_Y, sy),
            line_with(EV_SYN, 0, 0),
            line_with(EV_ABS, ABS_MT_POSITION_X, ex),
            line_with(EV_ABS, ABS_MT_POSITION_Y, ey),
            line_with(EV_SYN, 0, 0),
            line_with(EV_ABS, ABS_MT_TRACKING_ID, -1),
            line_with(EV_SYN, 0, 0),
        ]
    }

    fn contacts(lines: &str) -> Vec<Contact> {
        let mut t = Tracker::default();
        lines
            .lines()
            .filter_map(parse_event)
            .filter_map(|e| t.feed(e))
            .collect()
    }

    struct Script(VecDeque<String>);
    impl Events for Script {
        fn next(&mut self, _wait: Duration) -> Option<Option<String>> {
            Some(self.0.pop_front())
        }
    }
    /// A quiet node: nothing comes, the wait is short.
    struct Quiet;
    impl Events for Quiet {
        fn next(&mut self, _wait: Duration) -> Option<Option<String>> {
            std::thread::sleep(Duration::from_millis(20));
            None
        }
    }
    #[derive(Default)]
    struct Shown(Vec<String>);
    impl Glass for Shown {
        fn show(&mut self, text: &str) -> Result<(), String> {
            self.0.push(text.into());
            Ok(())
        }
        fn hold(&mut self) {
            self.0.push("<hold>".into());
        }
    }

    fn script(strokes: &[(i32, i32, i32, i32)]) -> Script {
        Script(
            strokes
                .iter()
                .flat_map(|&(a, b, c, d)| stroke(a, b, c, d))
                .collect(),
        )
    }

    fn in_a_minute() -> Instant {
        Instant::now() + Duration::from_secs(60)
    }

    #[test]
    fn an_event_is_read_from_the_bytes_a_phone_printed() {
        // the run's own bytes: `03 00 39 00` is type 3 (EV_ABS), code 0x39 (tracking id); the excerpt starts on the previous contact's BTN_TOUCH line
        let first = CAPTURED
            .lines()
            .find(|l| l.contains(" 03 00 39 00 "))
            .unwrap();
        assert_eq!(
            parse_event(first).map(|e| (e.kind, e.code)),
            Some((EV_ABS, ABS_MT_TRACKING_ID))
        );
        let x = CAPTURED
            .lines()
            .find(|l| parse_event(l).map(|e| e.code) == Some(ABS_MT_POSITION_X))
            .unwrap();
        assert_eq!(parse_event(x).unwrap().kind, EV_ABS);
        assert_eq!(parse_event("od: /dev/input/event1: No such file"), None);
        assert_eq!(parse_event("00 00"), None);
    }

    #[test]
    fn the_four_captured_corner_taps_are_read_as_their_corners() {
        let c = contacts(CAPTURED);
        assert_eq!(c.len(), 4, "{c:?}");
        // the run's own order: bottom right, bottom left, top left, top right (the starts the awk read from the same lines)
        assert_eq!(c[0].start, (1052, 1850));
        assert_eq!(c[1].start, (46, 1874));
        assert_eq!(c[2].start, (30, 31));
        assert_eq!(c[3].start, (1079, 0));
        for (contact, ask) in c.iter().zip([
            Ask::BottomRight,
            Ask::BottomLeft,
            Ask::TopLeft,
            Ask::TopRight,
        ]) {
            assert_eq!(judge(ask, contact, &PANEL), Ok(()), "{ask:?} {contact:?}");
        }
    }

    #[test]
    fn a_captured_corner_is_not_another_corner_nor_a_swipe() {
        let c = contacts(CAPTURED);
        let e = judge(Ask::TopLeft, &c[0], &PANEL).unwrap_err();
        assert!(
            e.contains("outside the asked corner") && e.contains("(1052,1850)"),
            "{e}"
        );
        assert!(judge(Ask::SwipeRight, &c[0], &PANEL)
            .unwrap_err()
            .contains("did not start at the left edge"));
    }

    #[test]
    fn a_left_to_right_swipe_passes_and_a_right_to_left_one_fails() {
        let ltr = Contact {
            start: (40, 900),
            end: (1040, 940),
        };
        let rtl = Contact {
            start: (1040, 940),
            end: (40, 900),
        };
        assert_eq!(judge(Ask::SwipeRight, &ltr, &PANEL), Ok(()));
        assert!(judge(Ask::SwipeRight, &rtl, &PANEL).is_err());
        let short = Contact {
            start: (40, 900),
            end: (400, 900),
        };
        assert!(judge(Ask::SwipeRight, &short, &PANEL)
            .unwrap_err()
            .contains("did not reach the right edge"));
        let tilted = Contact {
            start: (40, 100),
            end: (1040, 1500),
        };
        assert!(judge(Ask::SwipeRight, &tilted, &PANEL)
            .unwrap_err()
            .contains("drifted"));
        assert!(
            judge(Ask::TopLeft, &ltr, &PANEL).is_err(),
            "a swipe is not a corner tap"
        );
    }

    #[test]
    fn a_tap_that_travels_is_not_a_tap() {
        let drag = Contact {
            start: (30, 31),
            end: (700, 31),
        };
        assert!(judge(Ask::TopLeft, &drag, &PANEL)
            .unwrap_err()
            .contains("moved"));
    }

    /// The kernel sends an axis only when it changed from the slot's last value: a tap at the same y as the one before comes without Y (reviewer finding 2, the kernel's input_handle_abs_event filter).
    #[test]
    fn a_tap_whose_first_frame_lacks_an_axis_still_counts() {
        let mut lines = stroke(1050, 20, 1050, 20);
        let mut second = stroke(30, 20, 30, 20);
        second.retain(|l| parse_event(l).map(|e| e.code) != Some(ABS_MT_POSITION_Y));
        lines.extend(second);
        let mut t = Tracker::default();
        let got: Vec<Contact> = lines
            .iter()
            .filter_map(|l| parse_event(l))
            .filter_map(|e| t.feed(e))
            .collect();
        assert_eq!(got.len(), 2, "{got:?}");
        assert_eq!(got[1].start, (30, 20));
    }

    #[test]
    fn a_second_finger_is_not_the_first_ones_contact() {
        let mut lines = stroke(40, 40, 40, 40);
        let second = [
            line_with(EV_ABS, ABS_MT_SLOT, 1),
            line_with(EV_ABS, ABS_MT_TRACKING_ID, 8),
            line_with(EV_ABS, ABS_MT_POSITION_X, 900),
            line_with(EV_ABS, ABS_MT_POSITION_Y, 900),
            line_with(EV_SYN, 0, 0),
            line_with(EV_ABS, ABS_MT_TRACKING_ID, -1),
            line_with(EV_ABS, ABS_MT_SLOT, 0),
        ];
        lines.splice(4..4, second);
        let mut t = Tracker::default();
        let got: Vec<Contact> = lines
            .iter()
            .filter_map(|l| parse_event(l))
            .filter_map(|e| t.feed(e))
            .collect();
        assert_eq!(
            got,
            vec![Contact {
                start: (40, 40),
                end: (40, 40)
            }]
        );
    }

    #[test]
    fn the_glass_text_is_one_ask_at_a_time() {
        assert_eq!(
            ask_text(1, 5, Ask::TopLeft, 20),
            "TOUCH TEST 1/5: tap the TOP LEFT corner (20 s)"
        );
        assert_eq!(
            result_text(5, 5, Ask::SwipeRight, &Ok(())),
            "TOUCH TEST 5/5: PASS - swipe from the LEFT edge to the RIGHT edge"
        );
        assert!(
            result_text(2, 5, Ask::TopRight, &Err("no touch within 20 s".into()))
                .starts_with("TOUCH TEST 2/5: FAIL - tap the TOP RIGHT corner - no touch")
        );
        assert_eq!(
            tty_command("TOUCH TEST 1/5: tap").unwrap(),
            "printf '\\033[2J\\033[H%s\\n' 'TOUCH TEST 1/5: tap' > /dev/tty1"
        );
        assert!(tty_command("it's").is_err());
    }

    #[test]
    fn all_five_asks_pass_on_the_right_touches_and_each_is_shown_then_judged() {
        let mut glass = Shown::default();
        let mut ev = script(&[
            (30, 30, 30, 30),
            (1050, 20, 1050, 20),
            (30, 1880, 30, 1880),
            (1050, 1880, 1050, 1880),
            (40, 900, 1040, 920),
        ]);
        let steps = run(
            &mut glass,
            &mut ev,
            &PANEL,
            Duration::from_secs(5),
            in_a_minute(),
        )
        .unwrap();
        assert!(
            steps.iter().all(|s| s.verdict.is_ok()),
            "{}",
            report(&steps)
        );
        assert_eq!(glass.0.len(), 15, "an ask, a result and a hold per step");
        assert!(glass.0[0].starts_with("TOUCH TEST 1/5: tap the TOP LEFT"));
        assert!(glass.0[1].starts_with("TOUCH TEST 1/5: PASS"));
        for step in 0..5 {
            assert_eq!(
                glass.0[step * 3 + 2],
                "<hold>",
                "the verdict stays on the glass before the next ask clears it"
            );
        }
        assert!(glass.0[12].starts_with("TOUCH TEST 5/5: swipe"));
    }

    #[test]
    fn a_wrong_corner_fails_that_step_and_the_next_is_still_asked() {
        let mut glass = Shown::default();
        // the second ask (top right) gets a top-left tap; the rest are right
        let mut ev = script(&[
            (30, 30, 30, 30),
            (30, 30, 30, 30),
            (30, 1880, 30, 1880),
            (1050, 1880, 1050, 1880),
            (40, 900, 1040, 920),
        ]);
        let steps = run(
            &mut glass,
            &mut ev,
            &PANEL,
            Duration::from_secs(5),
            in_a_minute(),
        )
        .unwrap();
        let verdicts: Vec<bool> = steps.iter().map(|s| s.verdict.is_ok()).collect();
        assert_eq!(verdicts, [true, false, true, true, true]);
        assert!(report(&steps)
            .contains("fail tap the TOP RIGHT corner: the touch landed outside the asked corner"));
        assert!(glass.0[4].contains("FAIL"), "{:?}", glass.0);
    }

    #[test]
    fn a_right_to_left_swipe_fails_the_last_step() {
        let mut glass = Shown::default();
        let mut ev = script(&[
            (30, 30, 30, 30),
            (1050, 20, 1050, 20),
            (30, 1880, 30, 1880),
            (1050, 1880, 1050, 1880),
            (1040, 900, 40, 900),
        ]);
        let steps = run(
            &mut glass,
            &mut ev,
            &PANEL,
            Duration::from_secs(5),
            in_a_minute(),
        )
        .unwrap();
        assert!(steps[..4].iter().all(|s| s.verdict.is_ok()));
        assert!(steps[4]
            .verdict
            .as_ref()
            .unwrap_err()
            .contains("did not start at the left edge"));
        assert!(steps[4].verdict.is_err());
    }

    #[test]
    fn no_touch_within_the_timeout_fails_each_step() {
        let mut glass = Shown::default();
        let steps = run(
            &mut glass,
            &mut Quiet,
            &PANEL,
            Duration::from_millis(100),
            in_a_minute(),
        )
        .unwrap();
        assert!(
            steps.iter().all(|s| s
                .verdict
                .as_ref()
                .unwrap_err()
                .starts_with("no touch within")),
            "{}",
            report(&steps)
        );
        assert_eq!(steps.len(), 5);
    }

    #[test]
    fn a_closed_window_fails_the_steps_left_without_waiting() {
        let mut glass = Shown::default();
        let t = Instant::now();
        let steps = run(
            &mut glass,
            &mut Quiet,
            &PANEL,
            Duration::from_secs(30),
            Instant::now(),
        )
        .unwrap();
        assert!(t.elapsed() < Duration::from_secs(2));
        assert!(steps.iter().all(|s| s
            .verdict
            .as_ref()
            .unwrap_err()
            .contains("window had closed")));
    }

    #[test]
    fn a_reader_that_ends_is_said_and_the_later_steps_say_so_too() {
        let mut glass = Shown::default();
        let mut ev = script(&[(30, 30, 30, 30)]);
        let steps = run(
            &mut glass,
            &mut ev,
            &PANEL,
            Duration::from_secs(5),
            in_a_minute(),
        )
        .unwrap();
        assert!(steps[0].verdict.is_ok());
        assert!(steps[1]
            .verdict
            .as_ref()
            .unwrap_err()
            .contains("reader ended"));
        assert!(steps[2]
            .verdict
            .as_ref()
            .unwrap_err()
            .contains("window had closed"));
    }

    /// Every text the glass can be asked to show goes through the tty command (a quote in a reason would stop the run at the glass).
    #[test]
    fn every_text_the_glass_shows_can_be_written() {
        let touches = [
            Contact {
                start: (30, 30),
                end: (30, 30),
            },
            Contact {
                start: (30, 30),
                end: (700, 30),
            },
            Contact {
                start: (40, 900),
                end: (1040, 920),
            },
            Contact {
                start: (1040, 900),
                end: (40, 900),
            },
            Contact {
                start: (40, 900),
                end: (400, 900),
            },
            Contact {
                start: (40, 100),
                end: (1040, 1500),
            },
        ];
        for ask in ASKS {
            assert!(tty_command(&ask_text(1, 5, ask, 20)).is_ok());
            for c in &touches {
                let text = result_text(1, 5, ask, &judge(ask, c, &PANEL));
                assert!(tty_command(&text).is_ok(), "{text}");
            }
            for why in [
                "no touch within 20 s",
                "the reader ended before a touch came",
                "the reader window had closed",
            ] {
                assert!(
                    tty_command(&result_text(1, 5, ask, &Err(why.into()))).is_ok(),
                    "{why}"
                );
            }
        }
    }

    #[test]
    fn a_glass_that_cannot_be_written_stops_the_test() {
        struct Dead;
        impl Glass for Dead {
            fn show(&mut self, _: &str) -> Result<(), String> {
                Err("the phone's shell is gone".into())
            }
        }
        let e = run(
            &mut Dead,
            &mut Quiet,
            &PANEL,
            Duration::from_millis(50),
            in_a_minute(),
        )
        .unwrap_err();
        assert!(e.contains("shell is gone"));
    }
}
