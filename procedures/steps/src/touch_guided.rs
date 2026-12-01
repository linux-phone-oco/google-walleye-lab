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

/// How long a verdict stays on the glass before the next ask clears it: long enough to read a word at arm's length.
pub const VERDICT_HOLD: Duration = Duration::from_secs(3);

/// How long the author has: the first touch (to start) and each ask. The clock of an ask starts when its text is on the glass, and
/// the clock of the whole test not before the first touch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Timing {
    pub start_wait: Duration,
    pub step_timeout: Duration,
}

/// About how long after the author answers the call on his phone the first screen is up: the reader opens and says EVENTS-READY
/// (at most 15 s, touch.rs), then the font is set and the screen drawn. The call says it, rounded up.
pub const SCREEN_UP_AFTER_S: u64 = 20;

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

    /// The few words the glass shows for it, in capitals the size of the console font.
    pub fn words(self) -> &'static str {
        match self {
            Ask::TopLeft => "TAP TOP LEFT",
            Ask::TopRight => "TAP TOP RIGHT",
            Ask::BottomLeft => "TAP BOTTOM LEFT",
            Ask::BottomRight => "TAP BOTTOM RIGHT",
            Ask::SwipeRight => "SWIPE LEFT TO RIGHT",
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

const ESC: char = '\x1b';

/// The console's cursor to a row and column (counted from 1; the console clamps a number past its edge to the edge).
fn at(row: u32, col: u32) -> String {
    format!("{ESC}[{row};{col}H")
}

/// How far from the edge the text starts, so the corner marks have the rows above it.
const TEXT_ROW: u32 = 6;
/// A corner mark: this many rows of this many `#`.
const MARK_ROWS: u32 = 3;
const MARK_COLS: u32 = 6;
/// A row of the console's last column: `at(.., EDGE)` clamps to it.
const EDGE: u32 = 999;

/// The block that marks where to touch, drawn in the corner the ask names (the console clamps `EDGE`, so no size is assumed).
fn corner_mark(ask: Ask) -> String {
    let (bottom, right) = match ask {
        Ask::TopLeft => (false, false),
        Ask::TopRight => (false, true),
        Ask::BottomLeft => (true, false),
        Ask::BottomRight => (true, true),
        Ask::SwipeRight => return String::new(),
    };
    let mut s = String::new();
    for k in (0..MARK_ROWS).rev() {
        s += &at(
            if bottom { EDGE } else { MARK_ROWS - k },
            if right { EDGE } else { 1 },
        );
        if right {
            s += &format!("{ESC}[{}D", MARK_COLS - 1);
        }
        if bottom && k > 0 {
            s += &format!("{ESC}[{k}A");
        }
        s += &"#".repeat(MARK_COLS as usize);
    }
    s
}

/// The swipe's target: a line of arrows from the left edge to the right.
fn swipe_line() -> String {
    format!("#{}", ">".repeat(58))
}

/// What the glass shows before anything is asked: the clock has not started.
pub fn start_screen() -> String {
    format!("{}TOUCH TEST\n\nTOUCH ANYWHERE\nTO START", at(TEXT_ROW, 1))
}

/// What the glass shows while the author is asked: the step, a few words, the target drawn. No clock is shown.
pub fn ask_screen(n: usize, total: usize, ask: Ask) -> String {
    let mut s = format!("{}{n} OF {total}\n\n{}\n", at(TEXT_ROW, 1), ask.words());
    if ask == Ask::SwipeRight {
        s += &format!("\n{}", swipe_line());
    }
    s + &corner_mark(ask)
}

/// The two or three words that say why a step failed, for a person at arm's length; the long reason stays in the log.
pub fn short_why(why: &str) -> &'static str {
    if why.contains("no touch within") {
        "TOO LATE"
    } else if why.contains("outside the asked corner") {
        "WRONG CORNER"
    } else if why.contains("finger moved") {
        "JUST TAP"
    } else if why.contains("did not start at the left edge") {
        "START AT LEFT"
    } else if why.contains("swipe went right to left") {
        "WRONG WAY"
    } else if why.contains("drifted") {
        "SWIPE STRAIGHT"
    } else if why.contains("did not reach the right edge") {
        "SWIPE FARTHER"
    } else {
        "TEST ENDED"
    }
}

/// What the glass shows once the step is judged.
pub fn result_screen(n: usize, total: usize, verdict: &Result<(), String>) -> String {
    let head = format!("{}{n} OF {total}\n\n", at(TEXT_ROW, 1));
    match verdict {
        Ok(()) => format!("{head}PASS"),
        Err(why) => format!("{head}FAIL\n{}", short_why(why)),
    }
}

/// What the glass shows when the author did not touch to start: nothing was asked.
pub fn not_started_screen() -> String {
    format!("{}NO TOUCH\nTEST NOT RUN", at(TEXT_ROW, 1))
}

/// What the glass shows at the end.
pub fn final_screen(steps: &[Step]) -> String {
    let failed = steps.iter().filter(|s| s.verdict.is_err()).count();
    let head = at(TEXT_ROW, 1);
    if failed == 0 {
        format!("{head}ALL {} PASSED", steps.len())
    } else {
        format!("{head}{failed} OF {} FAILED", steps.len())
    }
}

/// The shell command that clears the glass and writes `screen` on it (tty1): the escape and the line break become their `printf`
/// spelling; any other control character, a quote, a backslash or a percent sign is refused (it would end or change the command).
pub fn tty_command(screen: &str) -> Result<String, String> {
    let mut text = String::new();
    for c in screen.chars() {
        match c {
            ESC => text += "\\033",
            '\n' => text += "\\n",
            '\'' | '\\' | '%' => {
                return Err(format!(
                    "the glass text has a quote, a backslash or a percent sign: {screen:?}"
                ))
            }
            c if c.is_control() => {
                return Err(format!(
                    "the glass text has a control character: {screen:?}"
                ))
            }
            c => text.push(c),
        }
    }
    Ok(format!("printf '\\033[2J\\033[H{text}' > /dev/tty1"))
}

/// The shell command that sets the console font of tty1 (kbd's setfont; the font files of Alpine's font-terminus are in
/// /usr/share/consolefonts). `PATH` names /usr/sbin, where kbd puts it.
pub fn font_command(font: &str) -> Result<String, String> {
    if font.is_empty()
        || !font
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    {
        return Err(format!(
            "the console font's name is not a plain name: {font:?}"
        ));
    }
    Ok(format!(
        "PATH=/usr/sbin:/usr/bin:/sbin:/bin setfont -C /dev/tty1 {font}"
    ))
}

/// What the call to the author's phone says, before the test is on the glass: that it is coming, about when, what will be on the
/// screen first and what is asked ("what to do / what to check", the attended library's prompt).
pub fn coming_text(asks: usize, step_timeout_s: u64) -> String {
    format!(
        "Take the phone in your hand and answer ok: the touch test comes on its screen about {SCREEN_UP_AFTER_S} s later. \
         It starts with big letters TOUCH ANYWHERE TO START - touch the glass once, then touch what each of the {asks} screens shows \
         (about {step_timeout_s} s for each; the screen says PASS or FAIL before the next) / the big letters are on the screen"
    )
}

/// Where the asks are shown: the phone's tty1, or a recording in a test.
pub trait Glass {
    /// Make the glass readable (the console font) before the first screen.
    fn prepare(&mut self) -> Result<(), String> {
        Ok(())
    }
    fn show(&mut self, text: &str) -> Result<(), String>;
    /// Keep the text on the glass long enough to read (the next ask clears it).
    fn hold(&mut self) {
        std::thread::sleep(VERDICT_HOLD);
    }
}

/// Where the events come from: each line the reader saw, until the reader ends (None).
pub trait Events {
    fn next(&mut self, wait: Duration) -> Option<Option<String>>; // Some(Some(line)), Some(None) = ended, None = nothing yet
    /// Forget the lines that came in at or after `t`: a touch made while a verdict was on the glass is not the next ask's answer.
    fn discard_since(&mut self, _t: Instant) {}
}

/// One step's result.
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub ask: Ask,
    pub verdict: Result<(), String>,
}

/// The whole guided test: the glass asks for a first touch anywhere (`start_wait`; the test is not run without it), then each ask is
/// shown and the next contact within `step_timeout` of its showing is judged, and the verdict is shown. All steps are asked even after
/// one fails; `deadline` (the reader's window) ends the test early, and the steps left are failures with that reason.
pub fn run(
    glass: &mut dyn Glass,
    events: &mut dyn Events,
    panel: &Panel,
    timing: Timing,
    deadline: Instant,
) -> Result<Vec<Step>, String> {
    let mut out = Vec::new();
    run_into(glass, events, panel, timing, deadline, &mut out)?;
    Ok(out)
}

/// The next whole contact within `wait`, or why none came. `ended` remembers that the reader ended, for the steps after.
fn contact_within(
    events: &mut dyn Events,
    tracker: &mut Tracker,
    wait: Duration,
    ended: &mut bool,
) -> Result<Contact, String> {
    if wait.is_zero() || *ended {
        return Err("the reader window had closed".into());
    }
    let until = Instant::now() + wait;
    loop {
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            tracker.abandon();
            return Err(format!("no touch within {} s", wait.as_secs()));
        }
        match events.next(left) {
            Some(Some(line)) => {
                if let Some(c) = parse_event(&line).and_then(|e| tracker.feed(e)) {
                    return Ok(c);
                }
            }
            Some(None) => {
                *ended = true;
                return Err("the reader ended before a touch came".into());
            }
            None => {}
        }
    }
}

/// The same, the steps judged so far kept in `out` even when the glass cannot be written (the report still has them).
pub fn run_into(
    glass: &mut dyn Glass,
    events: &mut dyn Events,
    panel: &Panel,
    timing: Timing,
    deadline: Instant,
    out: &mut Vec<Step>,
) -> Result<(), String> {
    let mut tracker = Tracker::default();
    let mut ended = false;
    let time_left = || deadline.saturating_duration_since(Instant::now());
    glass.prepare()?;
    glass.show(&start_screen())?;
    if let Err(why) = contact_within(
        events,
        &mut tracker,
        timing.start_wait.min(time_left()),
        &mut ended,
    ) {
        let why = format!("the author did not touch to start: {why}");
        out.extend(ASKS.iter().map(|&ask| Step {
            ask,
            verdict: Err(why.clone()),
        }));
        glass.show(&not_started_screen())?;
        glass.hold();
        return Ok(());
    }
    for (i, &ask) in ASKS.iter().enumerate() {
        let (n, total) = (i + 1, ASKS.len());
        let wait = timing.step_timeout.min(time_left());
        if wait.is_zero() || ended {
            // the window is closed: the ask is not drawn nor held (the phone may be restarting), the step fails with that reason
            out.push(Step {
                ask,
                verdict: Err("the reader window had closed".into()),
            });
            continue;
        }
        glass.show(&ask_screen(n, total, ask))?;
        // the clock of the ask starts here, with its text on the glass
        let verdict = contact_within(events, &mut tracker, wait, &mut ended)
            .and_then(|c| judge(ask, &c, panel));
        out.push(Step { ask, verdict });
        let shown = Instant::now();
        glass.show(&result_screen(n, total, &out[i].verdict))?;
        glass.hold();
        events.discard_since(shown);
        tracker.abandon();
    }
    // the last screen is a courtesy: the window may have closed (the phone may have restarted), and the steps are judged already
    if let Err(e) = glass.show(&final_screen(out)) {
        eprintln!("  (the closing screen was not written: {e})");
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

    use std::cell::RefCell;
    use std::rc::Rc;

    /// What the author does in answer to a screen: after how long, which strokes (None: nothing).
    type Author = Box<dyn FnMut(&str) -> Option<(Duration, Vec<(i32, i32, i32, i32)>)>>;

    /// The room the glass and the touch node share: what the glass showed, and the touches the author made after seeing it
    /// (a touch is a line that comes at its due time; a test never reaches a real phone).
    struct Room {
        shown: Vec<String>,
        queue: VecDeque<(Instant, String)>,
        author: Author,
        ends: bool,
        dead_glass: bool,
    }

    #[derive(Clone)]
    struct Bench(Rc<RefCell<Room>>);

    impl Bench {
        fn new(author: Author) -> Bench {
            Bench(Rc::new(RefCell::new(Room {
                shown: Vec::new(),
                queue: VecDeque::new(),
                author,
                ends: false,
                dead_glass: false,
            })))
        }
        fn shown(&self) -> Vec<String> {
            self.0.borrow().shown.clone()
        }
    }

    impl Glass for Bench {
        fn prepare(&mut self) -> Result<(), String> {
            self.0.borrow_mut().shown.push("<prepare>".into());
            Ok(())
        }
        fn show(&mut self, text: &str) -> Result<(), String> {
            let mut r = self.0.borrow_mut();
            if r.dead_glass {
                return Err("the phone's shell is gone".into());
            }
            r.shown.push(text.into());
            if let Some((delay, strokes)) = (r.author)(text) {
                let due = Instant::now() + delay;
                for line in strokes.iter().flat_map(|&(a, b, c, d)| stroke(a, b, c, d)) {
                    r.queue.push_back((due, line));
                }
            }
            Ok(())
        }
        fn hold(&mut self) {
            self.0.borrow_mut().shown.push("<hold>".into());
        }
    }

    impl Events for Bench {
        fn next(&mut self, wait: Duration) -> Option<Option<String>> {
            let mut r = self.0.borrow_mut();
            match r.queue.front() {
                Some((due, _)) if *due <= Instant::now() => {
                    return Some(r.queue.pop_front().map(|(_, l)| l))
                }
                None if r.ends => return Some(None),
                _ => {}
            }
            drop(r);
            std::thread::sleep(wait.min(Duration::from_millis(5)));
            None
        }
        fn discard_since(&mut self, t: Instant) {
            self.0.borrow_mut().queue.retain(|(due, _)| *due < t);
        }
    }

    const CENTRE: (i32, i32, i32, i32) = (540, 960, 540, 960);

    /// An author who touches what the screen shows, at once.
    fn right_author() -> Author {
        author_with(Duration::ZERO, |_| None)
    }

    /// The right author, except that `change` may answer a screen (its text) differently, and `delay` is how long he takes.
    fn author_with(
        delay: Duration,
        mut change: impl FnMut(&str) -> Option<Option<(Duration, Vec<(i32, i32, i32, i32)>)>> + 'static,
    ) -> Author {
        Box::new(move |screen| {
            if let Some(own) = change(screen) {
                return own;
            }
            let at = if screen.contains("TOUCH ANYWHERE") {
                CENTRE
            } else if screen.contains("TAP TOP LEFT") {
                (30, 30, 30, 30)
            } else if screen.contains("TAP TOP RIGHT") {
                (1050, 20, 1050, 20)
            } else if screen.contains("TAP BOTTOM LEFT") {
                (30, 1880, 30, 1880)
            } else if screen.contains("TAP BOTTOM RIGHT") {
                (1050, 1880, 1050, 1880)
            } else if screen.contains("SWIPE LEFT TO RIGHT") {
                (40, 900, 1040, 920)
            } else {
                return None;
            };
            Some((delay, vec![at]))
        })
    }

    fn timing(start_ms: u64, step_ms: u64) -> Timing {
        Timing {
            start_wait: Duration::from_millis(start_ms),
            step_timeout: Duration::from_millis(step_ms),
        }
    }

    fn in_a_minute() -> Instant {
        Instant::now() + Duration::from_secs(60)
    }

    /// The words a person reads on a screen: its escape sequences and the marks drawn removed.
    fn visible(screen: &str) -> String {
        let mut out = String::new();
        let mut chars = screen.chars().peekable();
        while let Some(c) = chars.next() {
            if c == ESC {
                chars.next(); // [
                while chars.next_if(|c| !c.is_ascii_alphabetic()).is_some() {}
                chars.next(); // the letter that ends it
            } else if c != '#' && c != '>' {
                out.push(c);
            }
        }
        out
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
    fn each_ask_is_a_few_words_with_its_target_drawn_in_its_corner() {
        for ask in ASKS {
            let screen = ask_screen(2, 5, ask);
            let words = visible(&screen).split_whitespace().count();
            assert!(
                words <= 7 && ask.words().split_whitespace().count() <= 4,
                "{ask:?}: {words} words on the glass: {screen:?}"
            );
            assert!(!visible(&screen).contains("corner"), "{screen:?}");
        }
        let at_the = |ask| ask_screen(1, 5, ask);
        assert!(at_the(Ask::TopLeft).contains("\x1b[1;1H######\x1b[2;1H######\x1b[3;1H######"));
        assert!(at_the(Ask::TopRight).contains("\x1b[1;999H\x1b[5D######"));
        assert!(at_the(Ask::BottomLeft)
            .contains("\x1b[999;1H\x1b[2A######\x1b[999;1H\x1b[1A######\x1b[999;1H######"));
        assert!(at_the(Ask::BottomRight).ends_with("\x1b[999;999H\x1b[5D######"));
        let swipe = at_the(Ask::SwipeRight);
        assert!(swipe.contains("SWIPE LEFT TO RIGHT") && swipe.contains("#>>>>>>>>"));
        assert!(!swipe.contains("\x1b[999"), "a swipe has no corner mark");
        assert!(ask_screen(3, 5, Ask::TopLeft).starts_with("\x1b[6;1H3 OF 5"));
    }

    #[test]
    fn the_first_screen_asks_for_a_touch_anywhere_and_names_no_clock() {
        let s = visible(&start_screen());
        assert!(
            s.contains("TOUCH ANYWHERE") && s.contains("TO START"),
            "{s:?}"
        );
        assert!(s.split_whitespace().count() <= 6, "{s:?}");
        for text in std::iter::once(start_screen()).chain(ASKS.iter().map(|&a| ask_screen(1, 5, a)))
        {
            assert!(
                !visible(&text).contains(" s)"),
                "no seconds on the glass: {text:?}"
            );
        }
    }

    #[test]
    fn a_verdict_is_a_word_and_a_reason_of_two_or_three_words() {
        assert_eq!(
            visible(&result_screen(2, 5, &Ok(()))).trim(),
            "2 OF 5\n\nPASS"
        );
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
            Contact {
                start: (300, 900),
                end: (100, 900),
            },
        ];
        let mut reasons = std::collections::BTreeSet::new();
        for ask in ASKS {
            for c in &touches {
                if let Err(why) = judge(ask, c, &PANEL) {
                    let words = short_why(&why);
                    assert_ne!(words, "TEST ENDED", "{why}");
                    assert!(words.split_whitespace().count() <= 3, "{words}");
                    reasons.insert(words);
                }
            }
        }
        assert_eq!(
            reasons.into_iter().collect::<Vec<_>>(),
            [
                "JUST TAP",
                "START AT LEFT",
                "SWIPE FARTHER",
                "SWIPE STRAIGHT",
                "WRONG CORNER",
                "WRONG WAY"
            ]
        );
        assert_eq!(short_why("no touch within 25 s"), "TOO LATE");
        assert_eq!(
            short_why("the reader ended before a touch came"),
            "TEST ENDED"
        );
        let fail = result_screen(4, 5, &Err("no touch within 25 s".into()));
        assert!(
            visible(&fail).contains("FAIL") && visible(&fail).contains("TOO LATE"),
            "{fail:?}"
        );
    }

    #[test]
    fn the_glass_command_writes_the_screen_and_refuses_what_would_change_the_command() {
        assert_eq!(
            tty_command(&format!("{ESC}[6;1HA\nB")).unwrap(),
            "printf '\\033[2J\\033[H\\033[6;1HA\\nB' > /dev/tty1"
        );
        for bad in ["it's", "50%", "a\\b", "a\tb", "a\rb"] {
            assert!(tty_command(bad).is_err(), "{bad:?}");
        }
        assert_eq!(
            font_command("ter-v32n").unwrap(),
            "PATH=/usr/sbin:/usr/bin:/sbin:/bin setfont -C /dev/tty1 ter-v32n"
        );
        for bad in ["", "ter v32n", "ter;reboot", "a'b", "$(x)"] {
            assert!(font_command(bad).is_err(), "{bad:?}");
        }
    }

    /// Every screen the test can show goes through the tty command (a quote in a reason would stop the run at the glass).
    #[test]
    fn every_screen_the_glass_shows_can_be_written() {
        let mut screens = vec![start_screen(), not_started_screen()];
        for (i, ask) in ASKS.into_iter().enumerate() {
            screens.push(ask_screen(i + 1, 5, ask));
            for why in [
                "no touch within 25 s",
                "the reader ended before a touch came",
                "the reader window had closed",
                "the touch landed outside the asked corner: from (1,1) to (1,1) on a 1080x1920 glass",
            ] {
                screens.push(result_screen(i + 1, 5, &Err(why.into())));
            }
            screens.push(result_screen(i + 1, 5, &Ok(())));
        }
        let steps: Vec<Step> = ASKS
            .iter()
            .map(|&ask| Step {
                ask,
                verdict: Ok(()),
            })
            .collect();
        screens.push(final_screen(&steps));
        screens.push(final_screen(&[Step {
            ask: Ask::TopLeft,
            verdict: Err("x".into()),
        }]));
        for s in screens {
            assert!(tty_command(&s).is_ok(), "{s:?}");
        }
    }

    #[test]
    fn the_call_to_the_author_says_the_test_is_coming_and_about_when() {
        let t = coming_text(5, 25);
        assert!(t.contains("about 20 s"), "{t}");
        assert!(t.contains("TOUCH ANYWHERE TO START"), "{t}");
        assert!(t.contains("5 screens") && t.contains("25 s"), "{t}");
        assert_eq!(
            t.matches(" / ").count(),
            1,
            "one what-to-do / what-to-check split: {t}"
        );
    }

    #[test]
    fn the_font_is_set_before_the_first_screen_and_each_ask_follows_its_verdict() {
        let bench = Bench::new(right_author());
        let steps = run(
            &mut bench.clone(),
            &mut bench.clone(),
            &PANEL,
            timing(3000, 3000),
            in_a_minute(),
        )
        .unwrap();
        assert!(
            steps.iter().all(|s| s.verdict.is_ok()),
            "{}",
            report(&steps)
        );
        let shown = bench.shown();
        assert_eq!(shown[0], "<prepare>");
        assert!(visible(&shown[1]).contains("TOUCH ANYWHERE"));
        // the start, then per step: the ask, its verdict, the hold; then the closing screen
        assert_eq!(shown.len(), 1 + 1 + 15 + 1, "{shown:?}");
        let words = [
            "TAP TOP LEFT",
            "TAP TOP RIGHT",
            "TAP BOTTOM LEFT",
            "TAP BOTTOM RIGHT",
            "SWIPE LEFT TO RIGHT",
        ];
        for (i, w) in words.iter().enumerate() {
            assert!(
                shown[2 + i * 3].contains(w),
                "ask {i}: {:?}",
                shown[2 + i * 3]
            );
            assert!(visible(&shown[3 + i * 3]).contains("PASS"));
            assert_eq!(
                shown[4 + i * 3],
                "<hold>",
                "the verdict stays on the glass before the next ask clears it"
            );
        }
        assert!(visible(&shown[17]).contains("ALL 5 PASSED"));
    }

    #[test]
    fn nobody_touching_to_start_asks_nothing_and_runs_no_step() {
        let bench = Bench::new(Box::new(|_| None));
        let began = Instant::now();
        let steps = run(
            &mut bench.clone(),
            &mut bench.clone(),
            &PANEL,
            timing(150, 5000),
            in_a_minute(),
        )
        .unwrap();
        assert!(began.elapsed() < Duration::from_secs(2));
        assert_eq!(steps.len(), 5);
        assert!(steps.iter().all(|s| s
            .verdict
            .as_ref()
            .unwrap_err()
            .starts_with("the author did not touch to start: no touch within")));
        let shown = bench.shown();
        assert!(
            shown.iter().all(|s| !s.contains("TAP ")),
            "no ask was shown: {shown:?}"
        );
        assert!(visible(&shown[2]).contains("NOT RUN"), "{shown:?}");
    }

    /// The clock of the asks starts after the first touch: an author slower than a step's time to get to the glass loses nothing.
    #[test]
    fn the_step_clock_starts_only_after_the_first_touch() {
        let slow_start = author_with(Duration::ZERO, |screen| {
            screen
                .contains("TOUCH ANYWHERE")
                .then(|| Some((Duration::from_millis(700), vec![CENTRE])))
        });
        let bench = Bench::new(slow_start);
        let steps = run(
            &mut bench.clone(),
            &mut bench.clone(),
            &PANEL,
            timing(3000, 400),
            in_a_minute(),
        )
        .unwrap();
        assert!(
            steps.iter().all(|s| s.verdict.is_ok()),
            "{}",
            report(&steps)
        );
    }

    /// Each ask waits for its own touch, up to its own time; a late one fails that step and the next is still asked.
    #[test]
    fn each_ask_waits_its_time_and_a_late_touch_fails_only_its_step() {
        let slow = author_with(Duration::ZERO, |screen| {
            if screen.contains("TAP TOP RIGHT") {
                Some(Some((
                    Duration::from_millis(250),
                    vec![(1050, 20, 1050, 20)],
                ))) // inside 600 ms
            } else if screen.contains("TAP BOTTOM LEFT") {
                Some(Some((
                    Duration::from_millis(2500),
                    vec![(30, 1880, 30, 1880)],
                ))) // after it
            } else {
                None
            }
        });
        let bench = Bench::new(slow);
        let steps = run(
            &mut bench.clone(),
            &mut bench.clone(),
            &PANEL,
            timing(3000, 600),
            in_a_minute(),
        )
        .unwrap();
        let verdicts: Vec<bool> = steps.iter().map(|s| s.verdict.is_ok()).collect();
        assert_eq!(
            verdicts,
            [true, true, false, true, true],
            "{}",
            report(&steps)
        );
        assert!(steps[2]
            .verdict
            .as_ref()
            .unwrap_err()
            .starts_with("no touch within"));
    }

    /// A touch made while a verdict is on the glass is not the answer to the next ask (the author touched at random).
    #[test]
    fn a_touch_while_the_verdict_shows_is_not_the_next_asks_answer() {
        let restless = author_with(Duration::ZERO, |screen| {
            if screen.contains("PASS") && screen.contains("1 OF 5") {
                Some(Some((Duration::ZERO, vec![(1050, 20, 1050, 20)]))) // exactly what the next ask wants
            } else if screen.contains("TAP TOP RIGHT") {
                Some(None) // and then he does nothing for the ask itself
            } else {
                None
            }
        });
        let bench = Bench::new(restless);
        let steps = run(
            &mut bench.clone(),
            &mut bench.clone(),
            &PANEL,
            timing(3000, 300),
            in_a_minute(),
        )
        .unwrap();
        assert!(steps[0].verdict.is_ok());
        assert!(
            steps[1]
                .verdict
                .as_ref()
                .unwrap_err()
                .starts_with("no touch within"),
            "{}",
            report(&steps)
        );
        assert!(steps[2..].iter().all(|s| s.verdict.is_ok()));
    }

    #[test]
    fn a_wrong_corner_fails_that_step_and_the_next_is_still_asked() {
        let wrong = author_with(Duration::ZERO, |screen| {
            screen
                .contains("TAP TOP RIGHT")
                .then(|| Some((Duration::ZERO, vec![(30, 30, 30, 30)])))
        });
        let bench = Bench::new(wrong);
        let steps = run(
            &mut bench.clone(),
            &mut bench.clone(),
            &PANEL,
            timing(3000, 3000),
            in_a_minute(),
        )
        .unwrap();
        let verdicts: Vec<bool> = steps.iter().map(|s| s.verdict.is_ok()).collect();
        assert_eq!(verdicts, [true, false, true, true, true]);
        assert!(report(&steps)
            .contains("fail tap the TOP RIGHT corner: the touch landed outside the asked corner"));
        assert!(bench
            .shown()
            .iter()
            .any(|s| visible(s).contains("WRONG CORNER")));
    }

    #[test]
    fn a_right_to_left_swipe_fails_the_last_step() {
        let wrong = author_with(Duration::ZERO, |screen| {
            screen
                .contains("SWIPE")
                .then(|| Some((Duration::ZERO, vec![(1040, 900, 40, 900)])))
        });
        let bench = Bench::new(wrong);
        let steps = run(
            &mut bench.clone(),
            &mut bench.clone(),
            &PANEL,
            timing(3000, 3000),
            in_a_minute(),
        )
        .unwrap();
        assert!(steps[..4].iter().all(|s| s.verdict.is_ok()));
        assert!(steps[4]
            .verdict
            .as_ref()
            .unwrap_err()
            .contains("did not start at the left edge"));
    }

    #[test]
    fn a_closed_window_fails_the_steps_left_without_waiting() {
        let bench = Bench::new(Box::new(|_| None));
        let began = Instant::now();
        let steps = run(
            &mut bench.clone(),
            &mut bench.clone(),
            &PANEL,
            timing(30_000, 30_000),
            Instant::now(),
        )
        .unwrap();
        assert!(began.elapsed() < Duration::from_secs(2));
        assert!(steps.iter().all(|s| s
            .verdict
            .as_ref()
            .unwrap_err()
            .contains("window had closed")));
    }

    #[test]
    fn a_reader_that_ends_is_said_and_the_later_steps_say_so_too() {
        let bench = Bench::new(right_author());
        // the room's author answers the start and the first ask only: the queue then runs dry and the reader ends
        let mut asked = 0;
        {
            let mut room = bench.0.borrow_mut();
            let mut inner = std::mem::replace(&mut room.author, Box::new(|_| None));
            room.author = Box::new(move |s| {
                asked += 1;
                if asked <= 2 {
                    inner(s)
                } else {
                    None
                }
            });
            room.ends = true;
        }
        let steps = run(
            &mut bench.clone(),
            &mut bench.clone(),
            &PANEL,
            timing(3000, 3000),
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

    #[test]
    fn a_glass_that_cannot_be_written_stops_the_test_and_keeps_the_steps_judged() {
        let bench = Bench::new(right_author());
        bench.0.borrow_mut().dead_glass = true;
        let mut out = Vec::new();
        let e = run_into(
            &mut bench.clone(),
            &mut bench.clone(),
            &PANEL,
            timing(3000, 3000),
            in_a_minute(),
            &mut out,
        )
        .unwrap_err();
        assert!(e.contains("shell is gone"), "{e}");
        assert!(out.is_empty());
    }

    #[test]
    fn a_font_that_cannot_be_set_stops_the_test_before_any_screen() {
        struct NoFont(Vec<String>);
        impl Glass for NoFont {
            fn prepare(&mut self) -> Result<(), String> {
                Err("setfont: not found (the root has no kbd)".into())
            }
            fn show(&mut self, text: &str) -> Result<(), String> {
                self.0.push(text.into());
                Ok(())
            }
        }
        let mut glass = NoFont(Vec::new());
        let bench = Bench::new(right_author());
        let e = run(
            &mut glass,
            &mut bench.clone(),
            &PANEL,
            timing(3000, 3000),
            in_a_minute(),
        )
        .unwrap_err();
        assert!(e.contains("no kbd"), "{e}");
        assert!(glass.0.is_empty());
    }
}
