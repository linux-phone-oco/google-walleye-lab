//! walleye-modem-online: the modem's net port bound, then the modem set online or left in low-power
//! ([`walleye_modem_online`]); run by the two OpenRC services beside this crate (walleye-modem-ipa.initd,
//! walleye-modem-online.initd) and by the Debian root's units (build/lab-debs/walleye-modem).

mod cli;

use argenv_resolve::InputResolveExt;
use cli::Contract as C;
use std::fs;
use std::io::Read;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};
use walleye_modem_online::{bind_ipa, low_power, online, Ipa, Modem};

/// How long one question to qmicli may take: its own wait for a set's answer is 10 s (libqmi qmicli-dms.c).
const ASK: Duration = Duration::from_secs(15);

/// The IPA's device on the MSM8998 (build/initramfs-modem/modem-up).
const IPA: &str = "1e40000.ipa";

/// qmicli as a program.
struct Qmicli {
    program: String,
    device: String,
    started: Instant,
}

impl Qmicli {
    /// qmicli's output and errors for one option; a question past [`ASK`] is ended and said so.
    fn ask(&self, option: &str) -> Result<String, String> {
        let mut child = Command::new(&self.program)
            .args(["-d", &self.device, option])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("{} cannot be run: {e}", self.program))?;
        let out = child.stdout.take().map(read_all);
        let err = child.stderr.take().map(read_all);
        let asked = Instant::now();
        let mut cut = false;
        while matches!(child.try_wait(), Ok(None)) {
            if asked.elapsed() >= ASK {
                cut = child.kill().is_ok();
                let _ = child.wait();
                break;
            }
            thread::sleep(Duration::from_millis(50));
        }
        let mut said: String = [out, err]
            .into_iter()
            .flatten()
            .filter_map(|reader| reader.join().ok())
            .collect();
        if cut {
            said.push_str(&format!("qmicli gave no answer in {} s\n", ASK.as_secs()));
        }
        Ok(said)
    }
}

/// A pipe read to its end beside the wait, so a long answer never holds the program back.
fn read_all(mut pipe: impl Read + Send + 'static) -> thread::JoinHandle<String> {
    thread::spawn(move || {
        let mut text = Vec::new();
        let _ = pipe.read_to_end(&mut text);
        String::from_utf8_lossy(&text).into_owned()
    })
}

impl Modem for Qmicli {
    fn read_mode(&mut self) -> Result<String, String> {
        self.ask("--dms-get-operating-mode")
    }

    fn set_mode(&mut self, mode: &str) -> Result<String, String> {
        self.ask(&format!("--dms-set-operating-mode={mode}"))
    }

    fn elapsed(&self) -> Duration {
        self.started.elapsed()
    }

    fn pause(&mut self, how_long: Duration) {
        thread::sleep(how_long);
    }
}

/// The ipa driver's sysfs folder.
struct Sysfs(PathBuf);

impl Ipa for Sysfs {
    fn bound(&self) -> bool {
        self.0.join(IPA).exists()
    }

    fn bind(&mut self) -> Result<(), String> {
        let bind = self.0.join("bind");
        if !bind.exists() {
            return Err(format!(
                "no {}: the ipa driver is not loaded",
                bind.display()
            ));
        }
        fs::write(&bind, IPA).map_err(|e| format!("{}: {e}", bind.display()))
    }
}

/// Say a wrong call and end with 64.
fn wrong(why: &str) -> ! {
    eprintln!("walleye-modem-online: {why}\n\n{}", cli::usage());
    std::process::exit(64);
}

fn main() {
    let r = C::parse_and_lint(argenv_resolve::OnProblems::FailOnError);
    if C::HELP.get_from(&r).unwrap_or(false) {
        print!("{}", cli::usage());
        return;
    }
    if r.positionals().len() > 1 {
        wrong("one verb, and nothing after it");
    }
    let done = match C::VERB.get_from(&r).as_deref() {
        Some("bind-ipa") => {
            let driver = C::IPA_DRIVER
                .get_from(&r)
                .unwrap_or_else(|| "/sys/bus/platform/drivers/ipa".into());
            bind_ipa(&mut Sysfs(driver.into()))
        }
        Some(verb @ ("online" | "low-power")) => {
            let wait = match C::WAIT.get_from(&r).map(|w| w.parse::<u64>()) {
                None => cli::WAIT_DEFAULT,
                Some(Ok(seconds)) => seconds,
                Some(Err(_)) => wrong("--wait takes whole seconds"),
            };
            let mut modem = Qmicli {
                program: C::QMICLI.get_from(&r).unwrap_or_else(|| "qmicli".into()),
                device: C::DEVICE.get_from(&r).unwrap_or_else(|| "qrtr://0".into()),
                started: Instant::now(),
            };
            let wait = Duration::from_secs(wait);
            match verb {
                "online" => online(&mut modem, wait),
                _ => low_power(&mut modem, wait),
            }
        }
        _ => wrong("a verb is wanted: online, low-power or bind-ipa"),
    };
    match done {
        Ok(said) => println!("walleye-modem-online: {said}"),
        Err(why) => {
            eprintln!("walleye-modem-online: {why}");
            std::process::exit(1);
        }
    }
}
