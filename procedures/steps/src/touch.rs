//! The touch try's steps (item walleye-attend-program-touch): the touch reader open and showing EVENTS-READY BEFORE the author is
//! asked, the window long enough for the touches, the count. The boot of the image and the way back are the library's groups
//! (steps::phone_ready, steps::leave_known_good) in procedures/touch-guided-on-the-pixel-2.rs; each step of it is one method here and fails with
//! what it saw, and the entry file's runner stops the run there. Nothing is written to the phone beyond /tmp.
//! `reader_is_started`, the unguided reader of the touch count on z21, is run by this module's tests alone since item
//! walleye-lab-cleanup took that procedure out.

use crate::host;
use crate::lab::Lab;
use crate::reader::Reader;
use crate::settings::Settings;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

/// z21's init pets the SoC watchdog for 90 beats of 2 s and then restarts the phone; nothing keeps it up.
pub const SELF_REBOOT_S: u64 = 180;
/// What is left of the budget for the phone to be seen and the reader to be closed.
const MARGIN_S: u64 = 8;

use crate::touch_glass::FbGlass;
use crate::touch_guided::{self as guided, Panel};

/// The reader's live lines, each stamped when it arrived (a thread of its own stamps them, so a touch made while the test was busy
/// with the glass keeps its time).
struct Live {
    lines: std::sync::mpsc::Receiver<(Instant, Option<String>)>,
    kept: std::collections::VecDeque<(Instant, Option<String>)>,
}

impl Live {
    fn new(reader: std::sync::mpsc::Receiver<Option<String>>) -> Live {
        let (tx, lines) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for line in reader {
                if tx.send((Instant::now(), line)).is_err() {
                    break;
                }
            }
        });
        Live {
            lines,
            kept: Default::default(),
        }
    }
}

impl guided::Events for Live {
    fn next(&mut self, wait: Duration) -> Option<Option<String>> {
        if let Some((_, line)) = self.kept.pop_front() {
            return Some(line);
        }
        match self.lines.recv_timeout(wait) {
            Ok((_, line)) => Some(line),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => None,
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => Some(None),
        }
    }
    fn discard_since(&mut self, t: Instant) {
        while let Ok(item) = self.lines.try_recv() {
            self.kept.push_back(item);
        }
        self.kept
            .retain(|(arrived, line)| *arrived < t || line.is_none());
    }
}

/// What the try learned about the phone while it ran: the touch node and the window.
#[derive(Default)]
struct Facts {
    node: String,
    window: u64,
    /// when the reader was started (the guided test ends before its window does)
    started: Option<Instant>,
    /// the phone's uptime when it was read, and when: the window is cut again at the reader's start, for the steps run since
    uptime_read: Option<(u64, Instant)>,
}

/// The try: its settings, what it learned, the reader while it runs. Cheap to clone: each step takes its own.
#[derive(Clone)]
pub struct Touch {
    s: Rc<Settings>,
    lab: Lab,
    facts: Rc<RefCell<Facts>>,
    reader: Rc<RefCell<Option<Reader>>>,
    /// the guided test's live events: what the reader sends as it reads
    taps: Rc<RefCell<Option<std::sync::mpsc::Receiver<Option<String>>>>>,
}

type Done = Result<(), String>;

/// How long the reader may stay open: the wanted window, or what the phone's own restart at SELF_REBOOT_S leaves
/// after `uptime` seconds, less the margin (z21's init has no hold: research walleye-z21-init-has-no-hold).
pub fn window_for(uptime: u64, wanted: u64) -> u64 {
    wanted.min(SELF_REBOOT_S.saturating_sub(uptime + MARGIN_S))
}

/// The uptime (whole seconds) from /proc/uptime's text.
pub fn parse_uptime(text: &str) -> Option<u64> {
    text.split_whitespace()
        .next()?
        .split('.')
        .next()?
        .parse()
        .ok()
}

/// The event node (eventN) of the RMI4 / Synaptics device in /proc/bus/input/devices.
pub fn touch_node(devices: &str) -> Option<String> {
    devices.split("\n\n").find_map(|block| {
        let named = block.lines().any(|l| {
            let l = l.to_lowercase();
            l.starts_with("n: name=") && (l.contains("rmi") || l.contains("synaptics"))
        });
        if !named {
            return None;
        }
        let h = block.lines().find(|l| l.starts_with("H: Handlers="))?;
        h.trim_start_matches("H: Handlers=")
            .split_whitespace()
            .find(|w| w.starts_with("event"))
            .map(String::from)
    })
}

/// The phone's serial number (androidboot.serialno=) is not kept in what the try saves.
pub fn redact(text: &str) -> String {
    text.lines()
        .map(|l| {
            l.split(' ')
                .map(|w| {
                    if w.starts_with("androidboot.serialno=") {
                        "androidboot.serialno=REDACTED"
                    } else {
                        w
                    }
                })
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

impl Touch {
    /// The same try on other settings: the lab follows them.
    #[cfg(test)]
    fn with(&self, s: Settings) -> Touch {
        let s = Rc::new(s);
        Touch {
            lab: Lab::new(s.clone()),
            s,
            ..self.clone()
        }
    }

    pub fn new(s: Settings) -> Touch {
        let s = Rc::new(s);
        Touch {
            lab: Lab::new(s.clone()),
            s,
            facts: Rc::default(),
            reader: Rc::default(),
            taps: Rc::default(),
        }
    }

    fn save(&self, name: &str, text: &str) -> Done {
        std::fs::write(self.s.out.join(name), format!("{text}\n"))
            .map_err(|e| format!("{name}: {e}"))
    }

    /// The battery is above the lab's minimum (the shared step).
    pub fn battery_is_good(&self) -> impl FnOnce() -> Done + 'static {
        let lab = self.lab.clone();
        move || lab.battery_is_good()
    }

    /// The test kernel the try boots (its `[images.NAME]` and `[kernels] test` entry): z21, or the image WALLEYE_BOOT_IMAGE names; steps::phone_ready names it.
    pub fn kernel(&self) -> String {
        self.s.image_name.clone()
    }

    /// The image is the declared one (a recipe image is ensured by its sha256 from device.toml; a seed also has its SHA256SUMS line).
    pub fn image_is_the_declared_one(&self) -> impl FnOnce() -> Done + 'static {
        let t = self.clone();
        move || {
            println!(
                "  {}",
                host::the_image_is_declared(
                    &t.s.bringup,
                    &t.s.image_name,
                    &t.s.device_toml(),
                    &t.s.image,
                    &t.s.image_sha256
                )?
            );
            Ok(())
        }
    }

    /// UFS is off in the image (the gate every image passes before a boot, decision 2026-11-19-walleye-ufs-off-by-a-gate).
    pub fn ufs_is_off(&self) -> impl FnOnce() -> Done + 'static {
        let t = self.clone();
        move || t.lab.ufs_is_off(&t.s.image)
    }

    /// The phone is in fastboot: from Android `adb reboot bootloader` takes it there; when fastboot lists it already,
    /// nothing is done (the shared step). Nothing is written to the phone.
    pub fn phone_is_in_fastboot(&self) -> impl FnOnce() -> Done + 'static {
        let lab = self.lab.clone();
        move || lab.phone_is_in_fastboot()
    }

    /// The phone's dmesg is saved (the gadget and the shell are already up: steps::phone_ready brought the image up).
    pub fn dmesg_is_saved(&self) -> impl FnOnce() -> Done + 'static {
        let t = self.clone();
        move || {
            std::fs::create_dir_all(&t.s.out).map_err(|e| format!("{}: {e}", t.s.out.display()))?;
            let _ = std::fs::set_permissions(
                &t.s.out,
                std::os::unix::fs::PermissionsExt::from_mode(0o700),
            );
            let mut sh = t.lab.shell(10)?;
            let dmesg = sh.run("dmesg", Duration::from_secs(20))?;
            if dmesg.trim().is_empty() {
                return Err("the shell answered, but dmesg is empty".into());
            }
            t.save("dmesg.txt", &redact(&dmesg))
        }
    }

    /// The touch controller's input node is listed (the saved list names it); the window is then known.
    pub fn touch_device_is_listed(&self) -> impl FnOnce() -> Done + 'static {
        let t = self.clone();
        move || {
            let until = Instant::now() + Duration::from_secs(t.s.device_wait);
            let mut sh = t.lab.shell(10)?;
            loop {
                let devices = sh.run("cat /proc/bus/input/devices", Duration::from_secs(10))?;
                if let Some(node) = touch_node(&devices) {
                    t.save("input-devices.txt", &devices)?;
                    let dmesg = sh.run("dmesg", Duration::from_secs(20))?;
                    t.save("dmesg.txt", &redact(&dmesg))?;
                    let up = sh.run("cat /proc/uptime", Duration::from_secs(10))?;
                    let uptime = parse_uptime(&up).ok_or(format!("no uptime in {up:?}"))?;
                    let mut f = t.facts.borrow_mut();
                    f.node = node;
                    f.window = window_for(uptime, t.s.window);
                    f.uptime_read = Some((uptime, Instant::now()));
                    return Ok(());
                }
                if Instant::now() >= until {
                    return Err(format!(
                        "no RMI4/Synaptics input device within {} s",
                        t.s.device_wait
                    ));
                }
                std::thread::sleep(Duration::from_secs(2));
            }
        }
    }

    /// The window is long enough to be worth asking the author for: said before he is asked.
    pub fn window_is_long_enough(&self) -> impl FnOnce() -> Done + 'static {
        let t = self.clone();
        move || {
            let f = t.facts.borrow();
            println!(
                "  the reader's window is {} s (the phone restarts by itself at {} s of uptime)",
                f.window, SELF_REBOOT_S
            );
            if f.window >= t.s.min_window {
                Ok(())
            } else {
                Err(format!(
                    "the window would be {} s (less than {} s): the touches are not asked for; the phone restarts by itself at {} s of uptime",
                    f.window, t.s.min_window, SELF_REBOOT_S
                ))
            }
        }
    }

    /// The reader opens the touch node for the window, on a session of its own.
    pub fn reader_is_started(&self) -> impl FnOnce() -> Done + 'static {
        let t = self.clone();
        move || {
            let f = t.facts.borrow();
            let node = format!("/dev/input/{}", f.node);
            let r = Reader::start(
                &t.s.address,
                t.s.port,
                &node,
                f.window,
                t.s.out.join("events.txt"),
            );
            *t.reader.borrow_mut() = Some(r);
            Ok(())
        }
    }

    /// What the call to the author's phone says before the phone leaves Android: the test is coming, about when, and what comes first on the
    /// glass (the attended library's prompt, answered `ok` when the phone is in his hand).
    pub fn coming_text(&self) -> String {
        guided::coming_text(guided::ASKS.len(), self.s.step_timeout)
    }

    /// The reader opens the touch node for the window, and sends each event line on as it reads it (the guided test judges the touches live).
    pub fn guided_reader_is_started(&self) -> impl FnOnce() -> Done + 'static {
        let t = self.clone();
        move || {
            let (tx, rx) = std::sync::mpsc::channel();
            *t.taps.borrow_mut() = Some(rx);
            let mut f = t.facts.borrow_mut();
            f.started = Some(Instant::now());
            // the steps since the uptime was read took their time: the phone restarts at its own time, so the window is cut again
            if let Some((uptime, at)) = f.uptime_read {
                f.window = window_for(uptime + at.elapsed().as_secs(), t.s.window);
                if f.window < t.s.min_window {
                    return Err(format!(
                        "at the reader's start the window is {} s (less than {} s): the phone restarts by itself at {} s of uptime",
                        f.window, t.s.min_window, SELF_REBOOT_S
                    ));
                }
            }
            let node = format!("/dev/input/{}", f.node);
            let r = Reader::start_tapped(
                &t.s.address,
                t.s.port,
                &node,
                f.window,
                t.s.out.join("events.txt"),
                Some(tx),
            );
            *t.reader.borrow_mut() = Some(r);
            Ok(())
        }
    }

    /// The glass asks the author one touch at a time (each corner, then a left-to-right swipe) and the touch node's events answer; the
    /// result of each step is shown on the glass and saved in guided.txt, and each screen is read back from the framebuffer equal to the frame sent (glass.txt). A step that fails stops the run after all steps were asked.
    pub fn author_is_guided_on_the_glass(&self) -> impl FnOnce() -> Done + 'static {
        let t = self.clone();
        move || {
            let rx = t
                .taps
                .borrow_mut()
                .take()
                .ok_or("the guided reader was not started")?;
            let (window, started) = {
                let f = t.facts.borrow();
                (f.window, f.started.ok_or("the reader was not started")?)
            };
            let mut glass = FbGlass::new(
                t.lab.shell(10)?,
                (t.s.panel_max_x as usize + 1, t.s.panel_max_y as usize + 1),
            );
            let mut events = Live::new(rx);
            let panel = Panel {
                max_x: t.s.panel_max_x,
                max_y: t.s.panel_max_y,
            };
            // the reader's own window ends a little after the last ask: the margin keeps the last verdict on the glass
            let deadline = started + Duration::from_secs(window.saturating_sub(2));
            let mut steps = Vec::new();
            let ran = guided::run_into(
                &mut glass,
                &mut events,
                &panel,
                guided::Timing {
                    start_wait: Duration::from_secs(t.s.start_timeout),
                    step_timeout: Duration::from_secs(t.s.step_timeout),
                },
                deadline,
                &mut steps,
            );
            let report = guided::report(&steps);
            // what was judged and what was measured are both kept, even when the glass failed or one of the files could not be written
            let judged = t.save("guided.txt", &report);
            let measured = t.save("glass.txt", &glass.record.join("\n")); // the console drivers before and after, and each screen's hash sent and read back
            judged.and(measured)?;
            ran?;
            glass.picture_owned_the_glass()?; // the closing screen too, whose failure the test itself only notes
            println!(
                "{}",
                report
                    .lines()
                    .map(|l| format!("  {l}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            );
            if steps.iter().all(|s| s.verdict.is_ok()) {
                Ok(())
            } else {
                Err(format!(
                    "the author's touches did not all match what the glass asked:\n{report}"
                ))
            }
        }
    }

    /// The reader says EVENTS-READY: the node is open and nothing the author does is lost.
    pub fn reader_shows_events_ready(&self) -> impl FnOnce() -> Done + 'static {
        let t = self.clone();
        move || {
            let reader = t.reader.borrow();
            let r = reader.as_ref().ok_or("the reader was not started")?;
            let s = r.wait_ready(Duration::from_secs(15));
            if s.ready {
                println!(
                    "  EVENTS-READY: the reader has the touch node open for {} s",
                    t.facts.borrow().window
                );
                Ok(())
            } else {
                Err(s
                    .error
                    .unwrap_or_else(|| "the reader never said EVENTS-READY".into()))
            }
        }
    }

    /// The window closes: the reader's events are all saved.
    pub fn window_has_closed(&self) -> impl FnOnce() -> Done + 'static {
        let t = self.clone();
        move || {
            let r = t
                .reader
                .borrow_mut()
                .take()
                .ok_or("the reader was not started")?;
            let s = r.finish();
            println!("  the reader saw {} event lines", s.lines);
            match s.error {
                Some(e) => Err(format!("the reader ended with: {e}")),
                None => Ok(()),
            }
        }
    }

    /// The saved files say the touch probed and a touch made events (the lab's touch-check: a `skip` - nobody
    /// touched - is not a pass, and says "not known yet").
    pub fn events_are_counted(&self) -> impl FnOnce() -> Done + 'static {
        let t = self.clone();
        move || {
            let out = t.s.out.to_string_lossy().into_owned();
            let line = t.lab.script("touch-check.sh", &[&out], &[])?;
            println!("  {line}");
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEVICES: &str = "I: Bus=0000 Vendor=0000 Product=0000 Version=0000\nN: Name=\"qpnp_pon\"\nH: Handlers=kbd event0\n\nI: Bus=0018 Vendor=0000 Product=0000 Version=0000\nN: Name=\"Synaptics S3708AR\"\nH: Handlers=event1 \nB: EV=b\n";

    #[test]
    fn the_window_is_the_wanted_one_or_what_the_restart_leaves() {
        assert_eq!(window_for(107, 120), 65);
        assert_eq!(window_for(20, 120), 120);
        assert_eq!(window_for(175, 120), 0);
    }

    #[test]
    fn uptime_and_the_touch_node_are_read_from_the_phones_text() {
        assert_eq!(parse_uptime("107.42 200.1"), Some(107));
        assert_eq!(parse_uptime(""), None);
        assert_eq!(touch_node(DEVICES).as_deref(), Some("event1"));
        assert_eq!(
            touch_node("N: Name=\"qpnp_pon\"\nH: Handlers=kbd event0\n"),
            None
        );
    }

    #[test]
    fn the_serial_is_not_kept() {
        assert_eq!(
            redact("a androidboot.serialno=ABC123 b\nx"),
            "a androidboot.serialno=REDACTED b\nx"
        );
    }
}

#[cfg(test)]
mod walkthrough {
    //! The whole try against a stand-in phone and stand-in host scripts (the real touch-check is used): the
    //! steps in the entry file's order, with a synthetic touch - no phone, no author.
    use super::*;
    use crate::phone::fake;

    /// Read from the entry file itself: the image is the declared one or the one WALLEYE_BOOT_IMAGE names, checked before any step, and the boot uses that name.
    #[test]
    fn the_entry_takes_an_image_key_and_boots_the_name_it_resolved() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../procedures/");
        let real = std::fs::read_to_string(format!("{dir}touch-guided-on-the-pixel-2.rs")).unwrap();
        for wanted in [
            "boot_image::override_from_process_env(\"z21\")",
            "Settings::for_touch_guided(image)",
            "steps::phone_ready(&kernel)",
            "image_is_the_declared_one",
        ] {
            assert!(real.contains(wanted), "{wanted}");
        }
    }

    fn event(kind: &str) -> String {
        let mut b = vec!["00"; 24];
        b[16] = kind;
        b.join(" ")
    }

    fn lab(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("wt-lab-{name}-{}", std::process::id()));
        let hosts = d.join("tests/host");
        std::fs::create_dir_all(&hosts).unwrap();
        std::fs::write(
            d.join("device.toml"),
            "[connection]\naddresses = [\"127.0.0.1\"]\n",
        )
        .unwrap();
        for (script, says) in [
            ("battery-ok.sh", "pass walleye-battery-ok host 4100 mV"),
            ("ufs-off-image.sh", "pass walleye-ufs-off image"),
        ] {
            std::fs::write(hosts.join(script), format!("echo '{says}'\n")).unwrap();
        }
        let real = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/host/touch-check.sh"
        ))
        .unwrap();
        std::fs::write(hosts.join("touch-check.sh"), real).unwrap();
        d
    }

    fn the_try(name: &str, port: u16) -> (Touch, std::path::PathBuf) {
        let d = lab(name);
        let mut s = Settings::stand_in(crate::settings::Try::Touch);
        s.lab = d.clone();
        s.out = d.join("out");
        s.address = "127.0.0.1".into();
        s.port = port;
        s.window = 5;
        s.min_window = 3;
        s.device_wait = 5;
        let image = d.join("boot-z.img");
        std::fs::write(&image, "image").unwrap();
        s.image = image;
        (Touch::new(s), d)
    }

    fn phone(uptime: &'static str, events: Vec<String>) -> u16 {
        fake::phone(
            vec![
                ("input/devices", "N: Name=\"Synaptics S3708AR\"\nH: Handlers=event1\n"),
                ("uptime", uptime),
                ("dmesg", "Linux version 7.3 androidboot.serialno=SECRET\nrmi4_i2c 0-0020: found RMI device"),
            ],
            events,
        )
    }

    fn all_steps(t: &Touch) -> Done {
        t.dmesg_is_saved()()?;
        t.touch_device_is_listed()()?;
        t.window_is_long_enough()()?;
        t.reader_is_started()()?;
        t.reader_shows_events_ready()()?;
        t.window_has_closed()()?;
        t.events_are_counted()()
    }

    #[test]
    fn a_touch_is_counted_and_nothing_secret_is_saved() {
        let (t, d) = the_try(
            "pass",
            phone("107.4 5.0", vec![event("03"), event("03"), event("00")]),
        );
        t.ufs_is_off()().unwrap();
        t.battery_is_good()().unwrap();
        all_steps(&t).unwrap();
        let dmesg = std::fs::read_to_string(d.join("out/dmesg.txt")).unwrap();
        assert!(dmesg.contains("androidboot.serialno=REDACTED") && !dmesg.contains("SECRET"));
        assert_eq!(
            std::fs::read_to_string(d.join("out/events.txt"))
                .unwrap()
                .lines()
                .count(),
            3
        );
        std::fs::remove_dir_all(d).ok();
    }

    #[test]
    fn nobody_touching_is_not_known_yet_not_a_pass() {
        let (t, d) = the_try("nobody", phone("107.4 5.0", vec![]));
        let e = all_steps(&t).unwrap_err();
        assert!(e.starts_with("skip walleye-touch-events"), "{e}");
        std::fs::remove_dir_all(d).ok();
    }

    #[test]
    fn the_try_starts_from_android_and_takes_the_phone_to_fastboot_itself() {
        let (t, d) = the_try("fb", 1);
        std::fs::write(
            d.join("device.toml"),
            "[connection]\naddresses = [\"127.0.0.1\"]\nserial = \"SER1\"\n",
        )
        .unwrap();
        let m = d.join("bootloader");
        for (n, body) in [
            (
                "adb",
                format!("case \"$*\" in *get-state*) echo device; exit 0;; esac; echo \"$*\" > \"{0}.args\"; : > \"{0}\"", m.display()),
            ),
            (
                "fastboot",
                format!("[ -e \"{}\" ] && echo 'SER1 fastboot'; exit 0", m.display()),
            ),
        ] {
            let p = d.join(n);
            crate::fixture::executable(&p, &format!("#!/bin/sh\n{body}\n"));
        }
        let t = t.with(Settings {
            adb: d.join("adb").to_string_lossy().into_owned(),
            fastboot: d.join("fastboot").to_string_lossy().into_owned(),
            ..(*t.s).clone()
        });
        t.phone_is_in_fastboot()().unwrap();
        assert_eq!(
            std::fs::read_to_string(d.join("bootloader.args"))
                .unwrap()
                .trim(),
            "-s SER1 reboot bootloader"
        );
        std::fs::remove_dir_all(d).ok();
    }

    #[test]
    fn a_window_the_restart_would_cut_short_stops_before_the_author_is_asked() {
        let (t, d) = the_try("short", phone("170.0 5.0", vec![]));
        t.dmesg_is_saved()().unwrap();
        t.touch_device_is_listed()().unwrap();
        let e = t.window_is_long_enough()().unwrap_err();
        assert!(e.contains("the touches are not asked for"), "{e}");
        std::fs::remove_dir_all(d).ok();
    }
}

#[cfg(test)]
mod guided_walkthrough {
    //! The guided test against a stand-in phone: its tty1 takes the asks, its touch node streams strokes; the real touch-check reads the saved events.
    use super::*;
    use crate::phone::fake;
    use crate::touch_guided::tests::stroke;

    fn the_guided_try(name: &str, strokes: &[(i32, i32, i32, i32)]) -> (Touch, std::path::PathBuf) {
        the_guided_try_on(name, strokes, None)
    }

    /// The same on a phone whose row `faulty` answers before the stand-in glass does (a framebuffer that reads back something else).
    fn the_guided_try_on(
        name: &str,
        strokes: &[(i32, i32, i32, i32)],
        faulty: Option<(&'static str, &'static str)>,
    ) -> (Touch, std::path::PathBuf) {
        let d = std::env::temp_dir().join(format!("wt-guided-{name}-{}", std::process::id()));
        std::fs::create_dir_all(d.join("tests/host")).unwrap();
        std::fs::write(
            d.join("device.toml"),
            "[connection]\naddresses = [\"127.0.0.1\"]\n",
        )
        .unwrap();
        let start = [(540, 960, 540, 960)]; // the first touch, anywhere: the glass asks for it before the asks
        let events: Vec<String> = start
            .iter()
            .chain(strokes)
            .flat_map(|&(a, b, c, e)| stroke(a, b, c, e))
            .collect();
        // the frame, the console drivers and the read-back are the stand-in glass's (touch_glass::stand_in)
        let mut table = vec![
            (
                "input/devices",
                "N: Name=\"Synaptics S3708AR\"\nH: Handlers=event1\n",
            ),
            ("uptime", "20.0 5.0"),
            ("dmesg", "rmi4_i2c 0-0020: found RMI device"),
            ("/sys/class/graphics/fb0", "32\n4320\n1080,1920"),
            ("/dev/tty1", ""),
        ];
        table.extend(faulty);
        let port = fake::phone(table, events);
        let mut s = Settings::stand_in(crate::settings::Try::TouchGuided);
        s.lab = d.clone();
        s.out = d.join("out");
        s.address = "127.0.0.1".into();
        s.port = port;
        s.window = 60;
        s.min_window = 3;
        s.device_wait = 5;
        (Touch::new(s), d)
    }

    fn up_to_the_asks(t: &Touch) {
        t.dmesg_is_saved()().unwrap();
        t.touch_device_is_listed()().unwrap();
        t.window_is_long_enough()().unwrap();
        t.guided_reader_is_started()().unwrap();
        t.reader_shows_events_ready()().unwrap();
    }

    const RIGHT: [(i32, i32, i32, i32); 5] = [
        (30, 30, 30, 30),
        (1050, 20, 1050, 20),
        (30, 1880, 30, 1880),
        (1050, 1880, 1050, 1880),
        (40, 900, 1040, 920),
    ];

    /// Read from the entry file itself: the call to the author before the phone leaves Android (never inside the image's own 180 s: lpoco-attended 0.47.27 refuses an ask there without a declared hold), the glass asking only after EVENTS-READY, and the way back last.
    #[test]
    fn the_entry_asks_after_the_reader_is_ready_and_leaves_last() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../procedures/");
        let real = std::fs::read_to_string(format!("{dir}touch-guided-on-the-pixel-2.rs")).unwrap();
        let at = |w: &str| real.find(w).unwrap_or_else(|| panic!("{w}"));
        let order = [
            "coming_text",
            "phone_is_in_fastboot",
            "steps::phone_ready",
            "guided_reader_is_started",
            "reader_shows_events_ready",
            "author_is_guided_on_the_glass",
            "window_has_closed",
            "events_are_counted",
            "steps::leave_known_good()",
        ];
        for w in order.windows(2) {
            assert!(at(w[0]) < at(w[1]), "{} before {}", w[0], w[1]);
        }
        assert!(
            !real.contains("ask_author"),
            "the glass asks, not the terminal"
        );
    }

    #[test]
    fn the_right_touches_pass_and_the_glass_was_written_to() {
        let (t, d) = the_guided_try("pass", &RIGHT);
        up_to_the_asks(&t);
        t.author_is_guided_on_the_glass()().unwrap();
        t.window_has_closed()().unwrap();
        t.events_are_counted()().ok(); // the touch-check script is not in this stand-in lab; the saved files are what it reads
        let report = std::fs::read_to_string(d.join("out/guided.txt")).unwrap();
        assert_eq!(
            report.lines().filter(|l| l.starts_with("pass ")).count(),
            5,
            "{report}"
        );
        let events = std::fs::read_to_string(d.join("out/events.txt")).unwrap();
        assert_eq!(
            events.lines().count(),
            54,
            "the start touch and five strokes of nine lines each"
        );
        // the picture owned the glass: the console let go, then the start, five asks, five verdicts and the closing screen each read back equal
        let glass = std::fs::read_to_string(d.join("out/glass.txt")).unwrap();
        assert!(
            glass.contains("after: vtcon1: name = (M) frame buffer device | bind = 0"),
            "{glass}"
        );
        let screens: Vec<&str> = glass.lines().filter(|l| l.starts_with("screen ")).collect();
        assert_eq!(screens.len(), 12, "{glass}");
        assert!(screens.iter().all(|l| l.ends_with(" equal")), "{glass}");
        std::fs::remove_dir_all(d).ok();
    }

    /// A framebuffer that reads back another hash stops the run at the first screen, and what was measured is still saved.
    #[test]
    fn a_glass_that_reads_back_differently_stops_the_run_and_keeps_what_was_measured() {
        let other = (
            "| sha256sum",
            "0000000000000000000000000000000000000000000000000000000000000000  -",
        );
        let (t, d) = the_guided_try_on("drawn-over", &RIGHT, Some(other));
        up_to_the_asks(&t);
        let e = t.author_is_guided_on_the_glass()().unwrap_err();
        assert!(e.contains("does not own the glass"), "{e}");
        let glass = std::fs::read_to_string(d.join("out/glass.txt")).unwrap();
        let last = glass.lines().last().unwrap();
        assert!(
            last.starts_with("screen 1: sent ") && last.ends_with(" DIFFERENT"),
            "{glass}"
        );
        assert!(d.join("out/guided.txt").exists());
        std::fs::remove_dir_all(d).ok();
    }

    #[test]
    fn a_wrong_corner_stops_the_run_with_the_steps_said() {
        let mut wrong = RIGHT;
        wrong[1] = (30, 30, 30, 30);
        let (t, d) = the_guided_try("wrong", &wrong);
        up_to_the_asks(&t);
        let e = t.author_is_guided_on_the_glass()().unwrap_err();
        assert!(
            e.contains("fail tap the TOP RIGHT corner")
                && e.contains("pass tap the TOP LEFT corner"),
            "{e}"
        );
        std::fs::remove_dir_all(d).ok();
    }

    #[test]
    fn nobody_touching_fails_every_step_within_its_timeout() {
        let (t, d) = the_guided_try("nobody", &[]);
        let t = {
            let mut s = (*t.s).clone();
            s.step_timeout = 1;
            t.with(s)
        };
        up_to_the_asks(&t);
        let e = t.author_is_guided_on_the_glass()().unwrap_err();
        assert!(
            e.contains("reader ended") || e.contains("no touch within"),
            "{e}"
        );
        assert!(!e.contains("\npass "), "{e}");
        std::fs::remove_dir_all(d).ok();
    }
}

#[cfg(test)]
mod live_events {
    //! The reader's live lines as the guided test reads them: stamped on arrival, so a touch made while a verdict shows can be dropped.
    use super::*;
    use crate::touch_guided::Events;

    fn line(s: &str) -> Option<Option<String>> {
        Some(Some(s.to_string()))
    }

    #[test]
    fn a_line_that_came_after_the_mark_is_dropped_and_an_older_one_kept() {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut live = Live::new(rx);
        tx.send(Some("old".to_string())).unwrap();
        std::thread::sleep(Duration::from_millis(100));
        let mark = Instant::now();
        std::thread::sleep(Duration::from_millis(50));
        tx.send(Some("stray".to_string())).unwrap();
        std::thread::sleep(Duration::from_millis(100));
        live.discard_since(mark);
        assert_eq!(live.next(Duration::from_millis(200)), line("old"));
        assert_eq!(
            live.next(Duration::from_millis(50)),
            None,
            "the stray is gone"
        );
    }

    #[test]
    fn the_readers_end_survives_a_discard_and_a_dropped_sender_is_an_end() {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut live = Live::new(rx);
        let mark = Instant::now();
        std::thread::sleep(Duration::from_millis(20));
        tx.send(None).unwrap();
        std::thread::sleep(Duration::from_millis(100));
        live.discard_since(mark);
        assert_eq!(live.next(Duration::from_millis(200)), Some(None));
        let (tx2, rx2) = std::sync::mpsc::channel::<Option<String>>();
        let mut gone = Live::new(rx2);
        drop(tx2);
        assert_eq!(gone.next(Duration::from_millis(500)), Some(None));
    }
}
