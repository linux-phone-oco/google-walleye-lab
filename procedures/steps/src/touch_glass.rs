//! The phone's framebuffer as the glass of the guided touch test, and the proof that the picture owns it (item
//! walleye-touch-guided-picture-owns-the-glass): run 31's photo showed a strip of console lines over the first screen, so the
//! framebuffer console is let go before the first frame, and every screen is measured - a line is written to the kernel log after the
//! draw (the command line says `ignore_loglevel`, device.toml [boot] cmdline: a bound console would draw it), then the framebuffer is
//! hashed on the phone and compared with the frame that was sent. No person has to look.
//!
//! Sources: the vtconsole lines are the ones a phone printed, `fixtures/vtconsole-display-run-20261119.txt` (lines 1-3 of
//! ~/lab-material/walleye/display-20261119-222155/stripes.log, research walleye-display-l7-looks-seen); the unbind is the kernel's own
//! way, Documentation/fb/fbcon.rst ("echo 0 > /sys/class/vtconsole/vtcon1/bind"), and "frame buffer device" is the name fbcon gives
//! (drivers/video/fbdev/core/fbcon.c, fbcon_startup). No phone has printed the unbound state or the hash line yet: the run saves the
//! first (glass.txt).
//!
//! What it does not measure: the kernel log line and the hash are two commands with nothing between them but the cable's round
//! trip, so a console that drew later than that would be missed; and where /proc/consoles lists no terminal, the log line draws
//! nothing bound or not - glass.txt says which, so an equal read-back is read with it.

use crate::phone::Shell;
use crate::touch_guided::{Glass, Screen};
use crate::touch_words::{self, Geometry};
use sha2::{Digest, Sha256};
use std::time::Duration;

type Done = Result<(), String>;

/// How long the phone has for one command of the glass.
const ANSWER: Duration = Duration::from_secs(10);

/// The phone's line shell: one command, what it printed.
pub trait Line {
    fn say(&mut self, command: &str, wait: Duration) -> Result<String, String>;
}

impl Line for Shell {
    fn say(&mut self, command: &str, wait: Duration) -> Result<String, String> {
        self.run(command, wait)
    }
}

/// Prints every console driver of the virtual terminals as `vtconN: name = NAME | bind = 0|1`, the line walleye-stripes logged.
pub const VTCONSOLE_COMMAND: &str = "for v in /sys/class/vtconsole/vtcon*; do echo \"${v##*/}: name = $(cat $v/name) | bind = $(cat $v/bind)\"; done";

/// The name fbcon registers under (fbcon_startup).
const FRAMEBUFFER_CONSOLE: &str = "frame buffer device";

/// One console driver as the kernel lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VtConsole {
    /// `vtconN`
    pub node: String,
    pub name: String,
    pub bound: bool,
}

impl VtConsole {
    pub fn draws_on_the_framebuffer(&self) -> bool {
        self.name.contains(FRAMEBUFFER_CONSOLE)
    }
}

/// The console drivers from what `VTCONSOLE_COMMAND` printed; a line that is not one is refused.
pub fn read_vtconsoles(printed: &str) -> Result<Vec<VtConsole>, String> {
    let all: Vec<VtConsole> = printed
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| read_vtconsole(l).ok_or_else(|| format!("not a console driver's line: {l:?}")))
        .collect::<Result<_, _>>()?;
    if all.is_empty() {
        return Err("the phone listed no console driver (/sys/class/vtconsole)".into());
    }
    Ok(all)
}

fn read_vtconsole(line: &str) -> Option<VtConsole> {
    let (node, rest) = line.split_once(": name = ")?;
    let (name, bind) = rest.rsplit_once(" | bind = ")?;
    let number = node.strip_prefix("vtcon")?;
    if number.is_empty() || !number.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let bound = match bind {
        "0" => false,
        "1" => true,
        _ => return None,
    };
    Some(VtConsole {
        node: node.into(),
        name: name.into(),
        bound,
    })
}

/// The command that takes a console driver off the terminals (Documentation/fb/fbcon.rst).
pub fn unbind_command(console: &VtConsole) -> String {
    format!("echo 0 > /sys/class/vtconsole/{}/bind", console.node)
}

/// The consoles that still draw on the framebuffer: the bound ones.
fn still_drawing(consoles: &[VtConsole]) -> Vec<&VtConsole> {
    consoles
        .iter()
        .filter(|c| c.draws_on_the_framebuffer() && c.bound)
        .collect()
}

/// Prints where the kernel log is printed, one console a line.
pub const CONSOLES_COMMAND: &str = "cat /proc/consoles";

/// Whether the kernel log is printed on the virtual terminals (`tty0`, not a serial `ttyMSM0`): only then does a log line draw.
pub fn log_is_printed_on_the_terminals(consoles: &str) -> bool {
    consoles.lines().any(|l| {
        l.split_whitespace()
            .next()
            .and_then(|name| name.strip_prefix("tty"))
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    })
}

/// What a kernel-log line written after a draw prints when it was taken.
const KMSG_OK: &str = "KMSG-OK";

/// The line put in the kernel log after screen `n` is drawn: a console that still had the glass would draw it over the picture.
pub fn kmsg_command(n: usize) -> String {
    format!("echo 'walleye-glass: screen {n} drawn' > /dev/kmsg && echo {KMSG_OK}")
}

/// The command that hashes the framebuffer's bytes on the phone: only the digest line crosses the cable.
pub fn readback_command(g: &Geometry) -> String {
    format!(
        "dd if=/dev/fb0 bs={} count={} 2>/dev/null | sha256sum",
        g.stride, g.height
    )
}

/// The digest of `sha256sum`'s one line (`HEX  -`); anything else is refused.
pub fn read_digest(printed: &str) -> Result<String, String> {
    let lines: Vec<&str> = printed
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let digest = match lines[..] {
        [one] => one.split_whitespace().next().unwrap_or(""),
        _ => "",
    };
    if digest.len() == 64
        && digest
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        Ok(digest.into())
    } else {
        Err(format!(
            "the framebuffer's hash is one sha256sum line, not: {printed:?}"
        ))
    }
}

/// The sha256 of the frame that was sent, as `sha256sum` spells it.
pub fn digest_of(frame: &[u8]) -> String {
    Sha256::digest(frame)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The phone's framebuffer as the glass the asks are drawn on: the words and marks are rendered (touch_words, 8 mm capitals, white on
/// black) and sent as a compressed frame, not typed on the console, whose font is 1.8 mm tall on this panel.
pub struct FbGlass<L: Line> {
    line: L,
    /// the visible panel in pixels
    panel: (usize, usize),
    geometry: Option<Geometry>,
    screens: usize,
    /// what was measured, a line each: the console drivers before and after, then every screen's hash sent and read back (glass.txt)
    pub record: Vec<String>,
}

impl<L: Line> FbGlass<L> {
    pub fn new(line: L, panel: (usize, usize)) -> FbGlass<L> {
        FbGlass {
            line,
            panel,
            geometry: None,
            screens: 0,
            record: Vec::new(),
        }
    }

    fn geometry_is_read(&mut self) -> Done {
        let printed = self
            .line
            .say(touch_words::GEOMETRY_COMMAND, ANSWER)
            .map_err(|e| format!("the framebuffer was not read (/sys/class/graphics/fb0): {e}"))?;
        self.geometry = Some(touch_words::read_geometry(&printed)?);
        Ok(())
    }

    fn console_is_cleared(&mut self) -> Done {
        self.line
            .say(touch_words::CONSOLE_QUIET_COMMAND, ANSWER)
            .map(|_| ())
    }

    fn consoles(&mut self, when: &str) -> Result<Vec<VtConsole>, String> {
        let printed = self.line.say(VTCONSOLE_COMMAND, ANSWER)?;
        let all = read_vtconsoles(&printed)?;
        for c in &all {
            let bind = u8::from(c.bound);
            self.record.push(format!(
                "{when}: {}: name = {} | bind = {bind}",
                c.node, c.name
            ));
        }
        Ok(all)
    }

    /// The framebuffer console is taken off the terminals and read back unbound. A phone that lists no console driver at all is refused
    /// (read_vtconsoles); one that lists drivers but no framebuffer console has nothing to let go.
    fn framebuffer_console_is_let_go(&mut self) -> Done {
        let before = self.consoles("before")?;
        for c in still_drawing(&before) {
            self.line.say(&unbind_command(c), ANSWER)?;
        }
        let after = self.consoles("after")?;
        match still_drawing(&after)[..] {
            [] => Ok(()),
            [c, ..] => Err(format!(
                "the framebuffer console {} ({}) is still bound after the unbind: the picture would not own the glass",
                c.node, c.name
            )),
        }
    }

    /// Where the kernel log is printed is kept: the log line after a draw measures only where a terminal is listed.
    fn log_consoles_are_noted(&mut self) -> Done {
        let printed = self.line.say(CONSOLES_COMMAND, ANSWER)?;
        let reaches = log_is_printed_on_the_terminals(&printed);
        self.record.extend(
            printed
                .lines()
                .map(|l| format!("/proc/consoles: {}", l.trim())),
        );
        self.record.push(format!(
            "the kernel log is printed on the terminals: {}",
            if reaches {
                "yes"
            } else {
                "no - a log line draws nothing here"
            }
        ));
        Ok(())
    }

    fn frame_is_sent(&mut self, frame: &[u8]) -> Done {
        let commands = touch_words::commands(&touch_words::packed(frame)?);
        let last = commands.len() - 1;
        for (i, command) in commands.iter().enumerate() {
            let said = self.line.say(command, ANSWER)?;
            let want = if i == last { touch_words::GLASS_OK } else { "" };
            if said.trim() != want {
                return Err(format!(
                    "the glass was not drawn: step {} of {} said {said:?}, expected {want:?}",
                    i + 1,
                    commands.len()
                ));
            }
        }
        Ok(())
    }

    fn kernel_log_line_is_written(&mut self, n: usize) -> Done {
        let said = self.line.say(&kmsg_command(n), ANSWER)?;
        if said.trim() == KMSG_OK {
            Ok(())
        } else {
            Err(format!(
                "the kernel log did not take the line after screen {n}: {said:?}"
            ))
        }
    }

    /// The framebuffer holds exactly the frame that was sent; the two hashes are kept either way.
    fn frame_is_read_back_equal(&mut self, n: usize, frame: &[u8], g: &Geometry) -> Done {
        let sent = digest_of(frame);
        let read = self
            .line
            .say(&readback_command(g), ANSWER)
            .and_then(|printed| read_digest(&printed));
        let back = match read {
            Ok(back) => back,
            Err(why) => {
                self.record
                    .push(format!("screen {n}: sent {sent} read-back FAILED: {why}"));
                return Err(format!("screen {n}'s framebuffer was not read back: {why}"));
            }
        };
        let verdict = if sent == back { "equal" } else { "DIFFERENT" };
        self.record.push(format!(
            "screen {n}: sent {sent} read-back {back} {verdict}"
        ));
        if sent == back {
            Ok(())
        } else {
            Err(format!(
                "the picture does not own the glass: after a kernel log line, screen {n}'s framebuffer reads back {back}, the frame sent is {sent}"
            ))
        }
    }
}

impl<L: Line> FbGlass<L> {
    /// Every screen shown was read back equal: the closing screen's too, whose failure the test itself only notes.
    pub fn picture_owned_the_glass(&self) -> Done {
        match self
            .record
            .iter()
            .find(|l| l.starts_with("screen ") && !l.ends_with(" equal"))
        {
            None => Ok(()),
            Some(l) => Err(format!("the picture does not own the glass: {l}")),
        }
    }
}

impl<L: Line> Glass for FbGlass<L> {
    fn prepare(&mut self) -> Done {
        self.geometry_is_read()?;
        self.console_is_cleared()?;
        self.log_consoles_are_noted()?;
        self.framebuffer_console_is_let_go()
    }

    fn show(&mut self, screen: &Screen) -> Done {
        let g = self.geometry.ok_or("the glass was not made ready")?;
        let (canvas, _) = touch_words::draw(screen, self.panel.0, self.panel.1)?;
        let frame = touch_words::frame(&canvas, &g)?;
        self.screens += 1;
        let n = self.screens;
        self.frame_is_sent(&frame)?;
        self.kernel_log_line_is_written(n)?;
        self.frame_is_read_back_equal(n, &frame, &g)
    }
}

pub(crate) mod stand_in {
    //! A stand-in for the phone's glass: it keeps what was staged, decodes it into its framebuffer as the phone's `base64 -d | gunzip`
    //! would, and a console that still has the glass draws over it when the kernel log gets a line.
    //! Built outside the tests too since the glass read's fake phone (`glass_fake`, its rehearsal's) answers the glass commands through it.
    use super::*;
    use std::io::Read;

    pub(crate) struct Phone {
        consoles: Vec<VtConsole>,
        /// an unbind that does not take
        pub stuck: bool,
        /// something other than fbcon draws on the framebuffer after each log line
        pub stray: bool,
        staged: String,
        fb: Vec<u8>,
        /// every command it was sent, in order
        pub said: Vec<String>,
    }

    const CAPTURED: &str = include_str!("../fixtures/vtconsole-display-run-20261119.txt");

    /// Where the captured phone printed its kernel log: the log's ` | ` between consoles put back as lines.
    pub(crate) fn captured_log_consoles() -> String {
        let line = CAPTURED.lines().next().unwrap();
        line.strip_prefix("walleye-stripes: /proc/consoles = ")
            .unwrap()
            .replace(" | ", "\n")
    }

    /// The console drivers a phone printed, the log's prefix cut (the command prints the line without it).
    pub(crate) fn captured_consoles() -> String {
        CAPTURED
            .lines()
            .skip(1)
            .map(|l| l.strip_prefix("walleye-stripes: ").unwrap())
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn unbase64(text: &str) -> Vec<u8> {
        const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let (mut out, mut acc, mut bits) = (Vec::new(), 0u32, 0);
        for b in text.bytes().take_while(|&b| b != b'=') {
            acc = acc << 6 | B64.iter().position(|&k| k == b).unwrap() as u32;
            bits += 6;
            if bits >= 8 {
                bits -= 8;
                out.push((acc >> bits & 0xff) as u8);
            }
        }
        out
    }

    impl Phone {
        /// A phone as the captured one stood: the framebuffer console bound.
        pub(crate) fn new() -> Phone {
            Phone {
                consoles: read_vtconsoles(&captured_consoles()).unwrap(),
                stuck: false,
                stray: false,
                staged: String::new(),
                fb: Vec::new(),
                said: Vec::new(),
            }
        }

        /// What the phone prints for a command of the glass; None for any other command.
        pub(crate) fn answer(&mut self, command: &str) -> Option<String> {
            self.said.push(command.into());
            if command == CONSOLES_COMMAND {
                return Some(captured_log_consoles());
            }
            if command == VTCONSOLE_COMMAND {
                let lines: Vec<String> = self
                    .consoles
                    .iter()
                    .map(|c| {
                        format!(
                            "{}: name = {} | bind = {}",
                            c.node,
                            c.name,
                            u8::from(c.bound)
                        )
                    })
                    .collect();
                return Some(lines.join("\n"));
            }
            if let Some(c) = self
                .consoles
                .iter_mut()
                .find(|c| command == unbind_command(c))
            {
                c.bound = self.stuck;
                return Some(String::new());
            }
            if command == format!(": > {}", touch_words::STAGE) {
                self.staged.clear();
                return Some(String::new());
            }
            if let Some(chunk) = command
                .strip_prefix("echo '")
                .and_then(|c| c.strip_suffix(&format!("' >> {}", touch_words::STAGE)))
            {
                self.staged += chunk;
                return Some(String::new());
            }
            if command.contains("gunzip -c > /dev/fb0") {
                self.fb.clear();
                flate2::read::GzDecoder::new(&unbase64(&self.staged)[..])
                    .read_to_end(&mut self.fb)
                    .unwrap();
                return Some(touch_words::GLASS_OK.into());
            }
            if command.contains("walleye-glass:") && command.contains("> /dev/kmsg") {
                let console_draws = self
                    .consoles
                    .iter()
                    .any(|c| c.draws_on_the_framebuffer() && c.bound);
                if console_draws || self.stray {
                    self.fb.iter_mut().take(64).for_each(|b| *b ^= 0xff);
                }
                return Some(KMSG_OK.into());
            }
            if command.starts_with("dd if=/dev/fb0 ") && command.ends_with("| sha256sum") {
                return Some(format!("{}  -", digest_of(&self.fb)));
            }
            None
        }
    }

    impl Line for &mut Phone {
        fn say(&mut self, command: &str, _wait: Duration) -> Result<String, String> {
            if command == touch_words::GEOMETRY_COMMAND {
                self.said.push(command.into());
                return Ok("32\n4320\n1080,1920".into());
            }
            if command == touch_words::CONSOLE_QUIET_COMMAND {
                self.said.push(command.into());
                return Ok(String::new());
            }
            self.answer(command)
                .ok_or_else(|| format!("the stand-in glass does not know: {command}"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::stand_in::{captured_consoles, captured_log_consoles, Phone};
    use super::*;
    use crate::touch_guided::{ask_screen, start_screen, Ask};

    const PANEL: (usize, usize) = (1080, 1920);

    #[test]
    fn the_consoles_are_read_from_the_lines_a_phone_printed() {
        let all = read_vtconsoles(&captured_consoles()).unwrap();
        assert_eq!(all.len(), 2, "{all:?}");
        assert_eq!(
            (all[0].node.as_str(), all[0].draws_on_the_framebuffer()),
            ("vtcon0", false)
        );
        assert_eq!(
            all[1],
            VtConsole {
                node: "vtcon1".into(),
                name: "(M) frame buffer device".into(),
                bound: true
            }
        );
        assert_eq!(
            unbind_command(&all[1]),
            "echo 0 > /sys/class/vtconsole/vtcon1/bind"
        );
    }

    #[test]
    fn a_line_that_is_no_console_driver_is_refused() {
        // what ash prints when the folder is not there: the pattern itself
        let no_folder = "vtcon*: name =  | bind = ";
        for bad in [
            "",
            no_folder,
            "cat: can't open '/sys/class/vtconsole/vtcon1/name'",
            "vtcon1: name = (M) frame buffer device | bind = 2",
            "vtcon1/../x: name = n | bind = 1",
        ] {
            assert!(read_vtconsoles(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn the_captured_phone_prints_its_kernel_log_on_the_terminals() {
        let consoles = captured_log_consoles();
        assert!(consoles.starts_with("tty0 "), "{consoles}");
        assert!(log_is_printed_on_the_terminals(&consoles));
        // the same capture without its first line: the ramoops console alone draws nothing
        let ramoops_only = consoles.lines().nth(1).unwrap();
        assert!(ramoops_only.starts_with("ramoops-1 "), "{ramoops_only}");
        assert!(!log_is_printed_on_the_terminals(ramoops_only));
        assert!(!log_is_printed_on_the_terminals(
            &consoles.replace("tty0 ", "ttyMSM0 ")
        ));
    }

    /// The closing screen's failure is only noted by the test itself (the window may have closed): the record still refuses it.
    #[test]
    fn a_screen_that_was_not_equal_is_refused_from_the_record() {
        let mut phone = Phone::new();
        let mut glass = FbGlass::new(&mut phone, PANEL);
        glass.prepare().unwrap();
        glass.show(&start_screen()).unwrap();
        assert_eq!(glass.picture_owned_the_glass(), Ok(()));
        glass
            .record
            .push("screen 2: sent aa read-back FAILED: no answer".into());
        let e = glass.picture_owned_the_glass().unwrap_err();
        assert!(e.contains("screen 2") && e.contains("FAILED"), "{e}");
    }

    #[test]
    fn a_digest_is_one_sha256sum_line() {
        let d = digest_of(b"abc");
        // FIPS 180-2 appendix B.1: SHA-256("abc")
        assert_eq!(
            d,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(read_digest(&format!("{d}  -\n")), Ok(d.clone()));
        for bad in [
            "",
            "sha256sum: not found",
            &d[..63],
            &format!("{d}  -\n{d}  -"),
        ] {
            assert!(read_digest(bad).is_err(), "{bad:?}");
        }
        assert!(read_digest(&d.to_uppercase()).is_err());
    }

    fn at(said: &[String], what: &str) -> usize {
        said.iter()
            .position(|c| c.contains(what))
            .unwrap_or_else(|| panic!("never sent: {what}"))
    }

    #[test]
    fn the_console_is_let_go_after_the_clear_and_before_the_first_frame() {
        let mut phone = Phone::new();
        let mut glass = FbGlass::new(&mut phone, PANEL);
        glass.prepare().unwrap();
        glass.show(&start_screen()).unwrap();
        let record = glass.record.clone();
        let said = &phone.said;
        let (clear, unbind, frame) = (
            at(said, "> /dev/tty1"),
            at(said, "echo 0 > /sys/class/vtconsole/vtcon1/bind"),
            at(said, "/tmp/glass.b64"),
        );
        assert!(clear < unbind && unbind < frame, "{clear} {unbind} {frame}");
        assert!(
            !said
                .iter()
                .any(|c| c.contains("vtcon0/bind") && c.starts_with("echo 0")),
            "only the framebuffer console is unbound"
        );
        assert!(
            record.contains(&"before: vtcon1: name = (M) frame buffer device | bind = 1".into())
                && record
                    .contains(&"after: vtcon1: name = (M) frame buffer device | bind = 0".into()),
            "{record:?}"
        );
    }

    #[test]
    fn every_screen_is_read_back_equal_after_a_kernel_log_line() {
        let mut phone = Phone::new();
        let mut glass = FbGlass::new(&mut phone, PANEL);
        glass.prepare().unwrap();
        let screens = [start_screen(), ask_screen(1, 5, Ask::TopLeft)];
        for s in &screens {
            glass.show(s).unwrap();
        }
        let hashes: Vec<String> = glass
            .record
            .iter()
            .filter(|l| l.starts_with("screen "))
            .cloned()
            .collect();
        assert_eq!(hashes.len(), 2, "a hash per screen: {hashes:?}");
        for (i, l) in hashes.iter().enumerate() {
            assert!(
                l.starts_with(&format!("screen {}: sent ", i + 1)) && l.ends_with(" equal"),
                "{l}"
            );
        }
        assert_ne!(
            hashes[0].split(' ').nth(3),
            hashes[1].split(' ').nth(3),
            "two screens, two frames"
        );
        let said = &phone.said;
        for n in 1..=2 {
            let drawn = said
                .iter()
                .enumerate()
                .filter(|(_, c)| c.contains("gunzip -c > /dev/fb0"))
                .nth(n - 1)
                .unwrap()
                .0;
            let log = at(said, &format!("walleye-glass: screen {n} drawn"));
            let back = said
                .iter()
                .enumerate()
                .filter(|(_, c)| c.starts_with("dd if=/dev/fb0 bs=4320 count=1920 "))
                .nth(n - 1)
                .unwrap()
                .0;
            assert!(
                drawn < log && log < back,
                "screen {n}: {drawn} {log} {back}"
            );
        }
    }

    #[test]
    fn a_console_that_stays_bound_stops_the_test_before_any_frame() {
        let mut phone = Phone::new();
        phone.stuck = true;
        let mut glass = FbGlass::new(&mut phone, PANEL);
        let e = glass.prepare().unwrap_err();
        assert!(e.contains("vtcon1") && e.contains("still bound"), "{e}");
        assert!(!phone.said.iter().any(|c| c.contains("/tmp/glass.b64")));
    }

    #[test]
    fn a_picture_drawn_over_is_said_with_both_hashes() {
        let mut phone = Phone::new();
        phone.stray = true;
        let mut glass = FbGlass::new(&mut phone, PANEL);
        glass.prepare().unwrap();
        let e = glass.show(&start_screen()).unwrap_err();
        assert!(e.contains("does not own the glass"), "{e}");
        let line = glass.record.last().unwrap();
        assert!(
            line.starts_with("screen 1: sent ") && line.ends_with(" DIFFERENT"),
            "{line}"
        );
    }

    #[test]
    fn a_screen_is_not_shown_on_a_glass_that_was_not_made_ready() {
        let mut phone = Phone::new();
        let mut glass = FbGlass::new(&mut phone, PANEL);
        assert!(glass
            .show(&start_screen())
            .unwrap_err()
            .contains("not made ready"));
        assert!(phone.said.is_empty());
    }
}
