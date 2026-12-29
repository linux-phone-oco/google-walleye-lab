//! One run of the host's side of the USB gadget proof, on walleye's port alone (item walleye-debian-12-gate-from-ram, step (a)): the sequence of the reproduction's unplug-while-suspended
//! scenario (docs research/usb-gadget-after-host-restart/2026-12-29) - cdc_ether unbound from walleye's interface, the port's device left to runtime-suspend, the port disabled and
//! enabled, cdc_ether bound again - then whether the link answers, and if it does not, one suspend and resume (the reproduction: a resume alone revives it).
//! Everything is put back at the end and when cut off. The author runs it with sudo: nothing but walleye on the named port is ever written to.

use std::cell::Cell;
use std::fs;
use std::io;
use std::net::SocketAddrV4;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const DEVICES: &str = "bus/usb/devices";
const DRIVER: &str = "bus/usb/drivers/cdc_ether";

/// What walleye is, as its own device.toml says it.
pub struct Walleye {
    pub usb_id: String,
    pub serial: String,
    /// The root shell's door, sshd: a TCP handshake with it says the link carries both ways.
    pub door: SocketAddrV4,
}

impl Walleye {
    /// `[[host.gadget]]`'s usb_id and serial, and `[install.root_connection]`'s address and port.
    pub fn declared(device_toml: &str) -> Result<Self, String> {
        let table: toml::Table = device_toml
            .parse()
            .map_err(|e| format!("device.toml: {e}"))?;
        let gadgets = table
            .get("host")
            .and_then(|h| h.get("gadget"))
            .and_then(|g| g.as_array())
            .filter(|g| g.len() == 1)
            .ok_or("device.toml: one [[host.gadget]] is expected")?;
        let text = |v: Option<&toml::Value>, key: &str| {
            v.and_then(|v| v.as_str())
                .map(str::to_string)
                .ok_or(format!("device.toml: no {key}"))
        };
        let door = table.get("install").and_then(|i| i.get("root_connection"));
        let address = text(
            door.and_then(|d| d.get("address")),
            "[install.root_connection] address",
        )?;
        let port = door
            .and_then(|d| d.get("port"))
            .and_then(|p| p.as_integer())
            .and_then(|p| u16::try_from(p).ok())
            .ok_or("device.toml: no [install.root_connection] port")?;
        Ok(Walleye {
            usb_id: text(gadgets[0].get("usb_id"), "[[host.gadget]] usb_id")?,
            serial: text(gadgets[0].get("serial"), "[[host.gadget]] serial")?,
            door: SocketAddrV4::new(
                address
                    .parse()
                    .map_err(|e| format!("device.toml: address {address}: {e}"))?,
                port,
            ),
        })
    }

    /// The host side's MAC of the gadget's ECM function as lpoco-bringup writes it for this address: 02:42:ac:10:NET:02, NET the address's third octet
    /// (lab-tools bringup/src/init.sh, host_addr; its test `the_address_is_a_variable_and_the_old_one_is_not_left_behind`).
    pub fn host_mac(&self) -> String {
        format!("02:42:ac:10:{:02x}:02", self.door.ip().octets()[2])
    }
}

/// How long each step is waited for. The sum of them is the run's bound, under five minutes.
pub struct Timing {
    pub poll: Duration,
    pub suspend: Duration,
    pub off: Duration,
    pub back: Duration,
    pub autoprobe: Duration,
    pub before: Duration,
    pub answer: Duration,
}

impl Default for Timing {
    fn default() -> Self {
        Timing {
            poll: Duration::from_millis(200),
            suspend: Duration::from_secs(30),
            off: Duration::from_secs(2),
            back: Duration::from_secs(30),
            autoprobe: Duration::from_secs(5),
            before: Duration::from_secs(10),
            answer: Duration::from_secs(45),
        }
    }
}

/// The result: one line and the exit status. 0 the link answered after the sequence, 1 it did not (or the device did not come back), 2 nothing was measured.
pub struct Outcome {
    pub code: u8,
    pub line: String,
}

/// The sysfs tree under `root` (/sys; a stand-in in the tests, where `after_write` plays the kernel).
pub struct Sys<'a> {
    pub root: PathBuf,
    pub after_write: &'a dyn Fn(&Path, &str),
}

impl Sys<'_> {
    fn read(&self, path: &Path) -> String {
        fs::read_to_string(path)
            .map(|s| s.trim().to_string())
            .unwrap_or_default()
    }

    fn write(&self, path: &Path, value: &str) -> io::Result<()> {
        fs::write(path, value)
            .map_err(|e| io::Error::new(e.kind(), format!("{value} > {}: {e}", path.display())))?;
        (self.after_write)(path, value);
        Ok(())
    }

    fn bound(&self, interface: &Path) -> bool {
        fs::read_link(interface.join("driver"))
            .is_ok_and(|d| d.file_name().is_some_and(|n| n == "cdc_ether"))
    }
}

/// Walleye's device and its cdc_ether interface, checked before anything is written.
#[derive(Debug)]
struct Found {
    device: PathBuf,
    name: String,
    interface: PathBuf,
    port: PathBuf,
}

fn find(sys: &Sys, walleye: &Walleye, port: &str) -> Result<Found, String> {
    let device = sys.root.join(DEVICES).join(port);
    if !device.is_dir() {
        return Err(format!("no USB device on {port}"));
    }
    let id = format!(
        "{}:{}",
        sys.read(&device.join("idVendor")),
        sys.read(&device.join("idProduct"))
    );
    let serial = sys.read(&device.join("serial"));
    if id != walleye.usb_id || serial != walleye.serial {
        return Err(format!(
            "what is on {port} is {id} '{serial}', not walleye ({} '{}')",
            walleye.usb_id, walleye.serial
        ));
    }
    let mac = walleye.host_mac();
    let mut mine = Vec::new();
    for entry in fs::read_dir(&device).map_err(|e| format!("{}: {e}", device.display()))? {
        let interface = entry.map_err(|e| e.to_string())?.path();
        let name = interface
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        if !name.starts_with(&format!("{port}:")) || !sys.bound(&interface) {
            continue;
        }
        let Ok(nets) = fs::read_dir(interface.join("net")) else {
            continue;
        };
        if nets
            .flatten()
            .any(|n| sys.read(&n.path().join("address")) == mac)
        {
            mine.push((name, interface));
        }
    }
    let [(name, interface)] = &mine[..] else {
        return Err(format!(
            "{port} has {} cdc_ether interfaces with walleye's address {mac}, not one",
            mine.len()
        ));
    };
    let port = fs::canonicalize(device.join("port"))
        .map_err(|e| format!("{port} names no port of a hub: {e}"))?;
    if !port.join("disable").is_file() {
        return Err(format!("{} has no `disable`", port.display()));
    }
    Ok(Found {
        device,
        name: name.clone(),
        interface: interface.clone(),
        port,
    })
}

/// Why a step stopped the run.
#[derive(Debug, PartialEq)]
enum Stop {
    Cut,
    Not(String),
}

struct Run<'a> {
    sys: &'a Sys<'a>,
    found: Found,
    control_was: String,
    timing: Timing,
    cut: &'a AtomicBool,
    /// Set once the port is disabled, cleared when the link answers again.
    stale: Cell<bool>,
}

impl Run<'_> {
    /// Waits for `ready`, at most `for_at_most`: true once it is, false when the time ran out.
    fn wait(&self, for_at_most: Duration, mut ready: impl FnMut() -> bool) -> Result<bool, Stop> {
        let start = Instant::now();
        loop {
            if self.cut.load(Ordering::SeqCst) {
                return Err(Stop::Cut);
            }
            if ready() {
                return Ok(true);
            }
            if start.elapsed() >= for_at_most {
                return Ok(false);
            }
            std::thread::sleep(self.timing.poll);
        }
    }

    fn write(&self, path: &Path, value: &str) -> Result<(), Stop> {
        if self.cut.load(Ordering::SeqCst) {
            return Err(Stop::Cut);
        }
        self.sys
            .write(path, value)
            .map_err(|e| Stop::Not(e.to_string()))
    }

    fn unbind(&self) -> Result<(), Stop> {
        self.write(&self.sys.root.join(DRIVER).join("unbind"), &self.found.name)
    }

    fn bind(&self) -> Result<(), Stop> {
        self.write(&self.sys.root.join(DRIVER).join("bind"), &self.found.name)
    }

    fn suspended(&self) -> Result<(), Stop> {
        let status = self.found.device.join("power/runtime_status");
        if self.wait(self.timing.suspend, || {
            self.sys.read(&status) == "suspended"
        })? {
            return Ok(());
        }
        Err(Stop::Not(format!(
            "the device did not suspend within {} s (runtime_status {})",
            self.timing.suspend.as_secs(),
            self.sys.read(&status)
        )))
    }

    /// cdc_ether unbound, the device left to suspend.
    fn suspend(&self) -> Result<(), Stop> {
        self.write(&self.found.device.join("power/control"), "auto")?;
        self.unbind()?;
        self.suspended()
    }

    /// The port off and on; whether the device came back. From here the link may be left silent.
    fn replug(&self) -> Result<bool, Stop> {
        let disable = self.found.port.join("disable");
        self.stale.set(true);
        self.write(&disable, "1")?;
        std::thread::sleep(self.timing.off);
        self.write(&disable, "0")?;
        self.wait(self.timing.back, || {
            self.found.device.join("idVendor").is_file()
        })
    }

    /// cdc_ether back on the interface: by the kernel's own probe, or asked for.
    fn rebind(&self) -> Result<(), Stop> {
        if !self.wait(self.timing.autoprobe, || {
            self.sys.bound(&self.found.interface)
        })? {
            self.bind()?;
        }
        Ok(())
    }

    fn answers_within(
        &self,
        for_at_most: Duration,
        answers: &dyn Fn() -> bool,
    ) -> Result<Option<Duration>, Stop> {
        let start = Instant::now();
        Ok(self.wait(for_at_most, answers)?.then(|| start.elapsed()))
    }

    /// The sequence: what happened, and the status it ends with. A silent link is left as it is: `put_back` revives it.
    fn sequence(&self, answers: &dyn Fn() -> bool) -> Result<(u8, String), Stop> {
        if self.answers_within(self.timing.before, answers)?.is_none() {
            return Err(Stop::Not(
                "the link did not answer before the sequence".to_string(),
            ));
        }
        self.suspend()?;
        if !self.replug()? {
            return Ok((
                1,
                format!(
                    "the device did not come back within {} s of the port's enable",
                    self.timing.back.as_secs()
                ),
            ));
        }
        self.rebind()?;
        if let Some(after) = self.answers_within(self.timing.answer, answers)? {
            self.stale.set(false);
            return Ok((
                0,
                format!(
                    "suspended, port off and on: ANSWERS after {} s",
                    after.as_secs()
                ),
            ));
        }
        Ok((
            1,
            format!(
                "suspended, port off and on: SILENT for {} s",
                self.timing.answer.as_secs()
            ),
        ))
    }

    /// Waits for `ready` whether or not the run is cut: what runs after a cut.
    fn until(&self, for_at_most: Duration, ready: impl Fn() -> bool) -> bool {
        let start = Instant::now();
        while !ready() {
            if start.elapsed() >= for_at_most {
                return false;
            }
            std::thread::sleep(self.timing.poll);
        }
        true
    }

    fn write_back(&self, path: &Path, value: &str, failed: &mut Vec<String>) {
        if let Err(e) = self.sys.write(path, value) {
            failed.push(e.to_string());
        }
    }

    /// cdc_ether on the interface again.
    fn bind_back(&self, failed: &mut Vec<String>) {
        let bound = || self.sys.bound(&self.found.interface);
        if !self.until(self.timing.autoprobe, bound) {
            self.write_back(
                &self.sys.root.join(DRIVER).join("bind"),
                &self.found.name,
                failed,
            );
        }
        if !self.until(self.timing.autoprobe, bound) {
            failed.push(format!("cdc_ether is not on {}", self.found.name));
        }
    }

    /// One suspend and resume, which brings back a link the replug left silent: what came of it.
    fn revive(&self, answers: &dyn Fn() -> bool, failed: &mut Vec<String>) -> String {
        let control = self.found.device.join("power/control");
        let status = self.found.device.join("power/runtime_status");
        self.write_back(&control, "auto", failed);
        self.write_back(
            &self.sys.root.join(DRIVER).join("unbind"),
            &self.found.name,
            failed,
        );
        let suspended = self.until(self.timing.suspend, || {
            self.sys.read(&status) == "suspended"
        });
        self.write_back(
            &self.sys.root.join(DRIVER).join("bind"),
            &self.found.name,
            failed,
        );
        let how = if suspended {
            "one suspend and resume"
        } else {
            "one rebind (the device did not suspend)"
        };
        let said = if self.until(self.timing.answer, answers) {
            format!("after {how} it answers")
        } else {
            format!("STILL SILENT after {how}: only hands bring the phone back")
        };
        self.write_back(&control, &self.control_was, failed);
        said
    }

    /// The port enabled, cdc_ether on the interface, power/control as it was, and a link the replug left silent brought back: what came of the revival, and what
    /// could not be put back. It does not look at `cut`.
    fn put_back(&self, answers: &dyn Fn() -> bool) -> (Option<String>, Vec<String>) {
        let mut failed = Vec::new();
        let disable = self.found.port.join("disable");
        if self.sys.read(&disable) != "0" {
            self.write_back(&disable, "0", &mut failed);
        }
        let control = self.found.device.join("power/control");
        if !self.until(self.timing.back, || control.is_file()) {
            failed.push("the device is not there".to_string());
            return (None, failed);
        }
        self.write_back(&control, &self.control_was, &mut failed);
        self.bind_back(&mut failed);
        let revived = (self.stale.get() && !self.until(self.timing.before, answers))
            .then(|| self.revive(answers, &mut failed));
        (revived, failed)
    }
}

/// Puts everything back once, also when the run panics.
struct Restore<'a, 'b> {
    run: &'a Run<'b>,
    answers: &'a dyn Fn() -> bool,
    done: bool,
}

impl Restore<'_, '_> {
    fn now(mut self) -> (Option<String>, Vec<String>) {
        self.done = true;
        self.run.put_back(self.answers)
    }
}

impl Drop for Restore<'_, '_> {
    fn drop(&mut self) {
        if !self.done {
            let _ = self.run.put_back(self.answers);
        }
    }
}

/// Checks that walleye is on `port`, runs the sequence, puts everything back and says it in one line. `answers` asks the link once; `cut` set ends the run early.
pub fn run(
    sys: &Sys,
    walleye: &Walleye,
    port: &str,
    timing: Timing,
    cut: &AtomicBool,
    answers: &dyn Fn() -> bool,
) -> Outcome {
    let say = |code, what: String| Outcome {
        code,
        line: format!("walleye-usb-suspend: {what}"),
    };
    let found = match find(sys, walleye, port) {
        Ok(found) => found,
        Err(why) => return say(2, format!("REFUSED, nothing touched: {why}")),
    };
    // a file no one but root can open for writing: asked before the first write, so a run without sudo touches nothing
    if let Err(e) = fs::OpenOptions::new()
        .write(true)
        .open(sys.root.join(DRIVER).join("unbind"))
    {
        return say(
            2,
            format!("REFUSED, nothing touched: run it with sudo ({e})"),
        );
    }
    let control_was = sys.read(&found.device.join("power/control"));
    if control_was.is_empty() {
        return say(
            2,
            "REFUSED, nothing touched: power/control cannot be read".to_string(),
        );
    }
    let run = Run {
        sys,
        found,
        control_was,
        timing,
        cut,
        stale: Cell::new(false),
    };
    let restore = Restore {
        run: &run,
        answers,
        done: false,
    };
    let ran = run.sequence(answers);
    let (revived, failed) = restore.now();
    let (code, mut what) = match ran {
        Ok(said) => said,
        Err(Stop::Cut) => (2, "cut off before its end".to_string()),
        Err(Stop::Not(why)) => (2, format!("NOT measured: {why}")),
    };
    if let Some(revived) = revived {
        what = format!("{what}; {revived}");
    }
    let back = if failed.is_empty() {
        "all put back".to_string()
    } else {
        format!("NOT ALL PUT BACK: {}", failed.join("; "))
    };
    say(code, format!("walleye on {port}: {what}; {back}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};
    use std::os::unix::fs::symlink;
    use std::sync::atomic::AtomicU32;

    const DEVICE_TOML: &str = "[[host.gadget]]\nserial = \"walleye-first-boot\"\nusb_id = \"1d6b:0104\"\n[install.root_connection]\naddress = \"172.16.43.1\"\nport = 22\n";

    /// A stand-in sysfs: walleye's gadget on 3-1 as grig's /sys showed it on 2026-12-29 (1d6b:0104, walleye-first-boot, ECM on 3-1:1.2, address 02:42:ac:10:2b:02).
    fn stand_in() -> PathBuf {
        static N: AtomicU32 = AtomicU32::new(0);
        let root = std::env::temp_dir().join(format!(
            "usb-suspend-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = fs::remove_dir_all(&root);
        let file = |path: &str, text: &str| {
            let p = root.join(path);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, text).unwrap();
        };
        let d = "bus/usb/devices/3-1";
        file(&format!("{d}/idVendor"), "1d6b\n");
        file(&format!("{d}/idProduct"), "0104\n");
        file(&format!("{d}/serial"), "walleye-first-boot\n");
        file(&format!("{d}/power/control"), "on\n");
        file(&format!("{d}/power/runtime_status"), "active\n");
        file(
            &format!("{d}/3-1:1.2/net/enp1/address"),
            "02:42:ac:10:2b:02\n",
        );
        file("bus/usb/devices/3-0:1.0/usb3-port1/disable", "0\n");
        file(&format!("{DRIVER}/bind"), "");
        file(&format!("{DRIVER}/unbind"), "");
        symlink("../3-0:1.0/usb3-port1", root.join(d).join("port")).unwrap();
        bind(&root);
        root
    }

    fn bind(root: &Path) {
        let driver = root.join("bus/usb/devices/3-1/3-1:1.2/driver");
        if fs::read_link(&driver).is_err() {
            symlink("../../../../drivers/cdc_ether", driver).unwrap();
        }
    }

    /// What the kernel does on each write, as far as the run reads it.
    fn kernel(root: &Path, path: &Path, value: &str) {
        let device = root.join("bus/usb/devices/3-1");
        let gone = root.join("bus/usb/devices/3-1.gone");
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        match (name.as_str(), value) {
            ("unbind", _) => {
                let _ = fs::remove_file(device.join("3-1:1.2/driver"));
                if fs::read_to_string(device.join("power/control")).unwrap() == "auto" {
                    fs::write(device.join("power/runtime_status"), "suspended\n").unwrap();
                }
            }
            ("bind", _) => {
                bind(root);
                fs::write(device.join("power/runtime_status"), "active\n").unwrap();
            }
            ("disable", "1") => fs::rename(&device, &gone).unwrap(),
            ("disable", "0") => {
                fs::rename(&gone, &device).unwrap();
                fs::write(device.join("power/runtime_status"), "active\n").unwrap();
                bind(root);
            }
            _ => {}
        }
    }

    fn quick() -> Timing {
        let ms = Duration::from_millis;
        Timing {
            poll: ms(1),
            suspend: ms(50),
            off: ms(1),
            back: ms(50),
            autoprobe: ms(5),
            before: ms(20),
            answer: ms(30),
        }
    }

    fn assert_as_before(root: &Path) {
        let device = root.join("bus/usb/devices/3-1");
        assert_eq!(
            fs::read_to_string(device.join("power/control")).unwrap(),
            "on"
        );
        let disable = root.join("bus/usb/devices/3-0:1.0/usb3-port1/disable");
        assert_eq!(fs::read_to_string(disable).unwrap().trim(), "0");
        assert!(
            fs::read_link(device.join("3-1:1.2/driver")).is_ok(),
            "not bound"
        );
    }

    /// One run on a fresh stand-in; `after` sees each write after the kernel played it, `answers` the number of binds so far and the run's cut.
    fn on_stand_in(
        root: &Path,
        answers: impl Fn(u32, &AtomicBool) -> bool,
        after: impl Fn(&str, &str),
    ) -> (Outcome, Vec<(String, String)>) {
        let writes = RefCell::new(Vec::new());
        let binds = Cell::new(0);
        let cut = AtomicBool::new(false);
        let played = |path: &Path, value: &str| {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            kernel(root, path, value);
            if name == "bind" {
                binds.set(binds.get() + 1);
            }
            writes.borrow_mut().push((name.clone(), value.to_string()));
            after(&name, value);
        };
        let sys = Sys {
            root: root.to_path_buf(),
            after_write: &played,
        };
        let walleye = Walleye::declared(DEVICE_TOML).unwrap();
        let outcome = run(&sys, &walleye, "3-1", quick(), &cut, &|| {
            answers(binds.get(), &cut)
        });
        (outcome, writes.into_inner())
    }

    #[test]
    fn anything_but_walleye_on_the_port_is_refused_and_nothing_is_written() {
        for (file, text) in [
            ("serial", "surya\n"),
            ("idProduct", "0105\n"),
            ("3-1:1.2/net/enp1/address", "02:42:ac:10:2a:02\n"),
        ] {
            let root = stand_in();
            fs::write(root.join("bus/usb/devices/3-1").join(file), text).unwrap();
            let (outcome, writes) = on_stand_in(&root, |_, _| true, |_, _| {});
            assert_eq!(outcome.code, 2, "{}", outcome.line);
            assert!(
                outcome.line.contains("REFUSED, nothing touched"),
                "{}",
                outcome.line
            );
            assert_eq!(writes, [], "{}", outcome.line);
            let _ = fs::remove_dir_all(root);
        }
    }

    #[test]
    fn a_link_that_answers_after_the_sequence_is_said_so_and_everything_is_as_before() {
        let root = stand_in();
        let (outcome, writes) = on_stand_in(&root, |_, _| true, |_, _| {});
        assert_eq!(outcome.code, 0, "{}", outcome.line);
        assert!(outcome.line.contains("ANSWERS"), "{}", outcome.line);
        assert!(outcome.line.ends_with("all put back"), "{}", outcome.line);
        let order: Vec<_> = writes.iter().map(|(n, v)| format!("{n}={v}")).collect();
        assert_eq!(
            order,
            [
                "control=auto",
                "unbind=3-1:1.2",
                "disable=1",
                "disable=0",
                "control=on"
            ]
        );
        assert_as_before(&root);
        let _ = fs::remove_dir_all(root);
    }

    fn disabled(replugged: &Cell<bool>) -> impl Fn(&str, &str) + '_ {
        |name, value| {
            if name == "disable" && value == "1" {
                replugged.set(true);
            }
        }
    }

    #[test]
    fn a_silent_link_is_brought_back_by_one_suspend_and_resume() {
        let root = stand_in();
        // silent from the port's disable until cdc_ether is bound by hand, as the unmended gadget is until its resume
        let replugged = Cell::new(false);
        let (outcome, writes) = on_stand_in(
            &root,
            |binds, _| !replugged.get() || binds > 0,
            disabled(&replugged),
        );
        assert_eq!(outcome.code, 1, "{}", outcome.line);
        assert!(outcome.line.contains("SILENT for"), "{}", outcome.line);
        assert!(
            outcome
                .line
                .ends_with("; after one suspend and resume it answers; all put back"),
            "{}",
            outcome.line
        );
        assert!(writes.iter().any(|(n, _)| n == "bind"));
        assert_as_before(&root);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn a_link_that_stays_silent_is_said_to_need_hands() {
        let root = stand_in();
        let replugged = Cell::new(false);
        let (outcome, _) = on_stand_in(&root, |_, _| !replugged.get(), disabled(&replugged));
        assert_eq!(outcome.code, 1, "{}", outcome.line);
        assert!(
            outcome
                .line
                .contains("STILL SILENT after one suspend and resume"),
            "{}",
            outcome.line
        );
        assert_as_before(&root);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn a_run_cut_off_during_the_silent_wait_still_brings_the_link_back() {
        let root = stand_in();
        let replugged = Cell::new(false);
        let (outcome, _) = on_stand_in(
            &root,
            |binds, cut| {
                if replugged.get() && binds == 0 {
                    cut.store(true, Ordering::SeqCst);
                    return false;
                }
                true
            },
            disabled(&replugged),
        );
        assert_eq!(outcome.code, 2, "{}", outcome.line);
        assert!(
            outcome.line.contains(
                "cut off before its end; after one suspend and resume it answers; all put back"
            ),
            "{}",
            outcome.line
        );
        assert_as_before(&root);
        let _ = fs::remove_dir_all(root);
    }

    /// A run whose cut is set by the first write of `at`: the writes it made and its result.
    fn cut_at(root: &Path, at: (&str, Option<&str>)) -> (Outcome, Vec<String>) {
        let writes = RefCell::new(Vec::new());
        let cut = AtomicBool::new(false);
        let played = |path: &Path, value: &str| {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            kernel(root, path, value);
            if name == at.0 && at.1.is_none_or(|v| v == value) {
                cut.store(true, Ordering::SeqCst);
            }
            writes.borrow_mut().push(name);
        };
        let sys = Sys {
            root: root.to_path_buf(),
            after_write: &played,
        };
        let walleye = Walleye::declared(DEVICE_TOML).unwrap();
        let outcome = run(&sys, &walleye, "3-1", quick(), &cut, &|| true);
        (outcome, writes.into_inner())
    }

    #[test]
    fn a_run_cut_off_after_the_unbind_puts_everything_back() {
        let root = stand_in();
        let (outcome, writes) = cut_at(&root, ("unbind", None));
        assert!(
            outcome
                .line
                .contains("cut off before its end; all put back"),
            "{}",
            outcome.line
        );
        assert_eq!(outcome.code, 2);
        assert_eq!(writes, ["control", "unbind", "control", "bind"]);
        assert_as_before(&root);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn a_run_cut_off_with_the_port_disabled_enables_it_again() {
        let root = stand_in();
        let (outcome, _) = cut_at(&root, ("disable", Some("1")));
        assert!(
            outcome
                .line
                .contains("cut off before its end; all put back"),
            "{}",
            outcome.line
        );
        assert_as_before(&root);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn a_device_that_does_not_suspend_is_not_measured_and_is_as_before() {
        let root = stand_in();
        let (outcome, writes) = on_stand_in(
            &root,
            |_, _| true,
            |name, _| {
                if name == "unbind" {
                    fs::write(
                        root.join("bus/usb/devices/3-1/power/runtime_status"),
                        "active\n",
                    )
                    .unwrap();
                }
            },
        );
        assert_eq!(outcome.code, 2, "{}", outcome.line);
        assert!(
            outcome
                .line
                .contains("NOT measured: the device did not suspend"),
            "{}",
            outcome.line
        );
        assert!(!writes.iter().any(|(n, _)| n == "disable"));
        assert_as_before(&root);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn the_declaration_of_this_tree_names_walleye() {
        let text =
            fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../device.toml"))
                .unwrap();
        let w = Walleye::declared(&text).unwrap();
        assert_eq!(
            (w.usb_id.as_str(), w.serial.as_str()),
            ("1d6b:0104", "walleye-first-boot")
        );
        assert_eq!(w.host_mac(), "02:42:ac:10:2b:02");
    }
}
