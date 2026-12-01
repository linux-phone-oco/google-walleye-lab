// SPDX-License-Identifier: MIT OR Apache-2.0
//! The named image boot (item walleye-boot-named-image-procedure; research walleye-board-image-first-boot-boots-shell-and-gadget, which was run by hand for want of it):
//! any test image the lab declares (`[kernels] test`, `[images.NAME]`) is booted ONCE from memory by the library's group `steps::phone_ready(NAME)` (nothing flashed), and the base health
//! is read over its shell: the gadget and shell answer, the kernel log's oops/panic/BUG lines are counted, the power supplies are listed. The reads are kept in the run's folder
//! (read.txt, dmesg.txt, verdict.txt); the way back is the library's `steps::leave_known_good`. The image's name is the one choice of the run: an environment variable, declared once with
//! argenv ([`choice`]), because the runner declares and refuses every flag, so a flag of this procedure's own would be refused before the procedure ran.
//!
//! Where each judged word comes from:
//!  - the oops, panic and BUG words: [`crate::ramroot::trouble`], the lines drivers/ of the kernel print (arm64 `die()` prints `Internal error: Oops`, `panic()` prints `Kernel panic - not syncing`, `BUG:`);
//!  - the power supplies' text: the command [`crate::rootfs_boot::CAPTURE_COMMAND`] and the phone's own answer to it, tests/fixtures/phone-text/power-supply-facts-ufs-root-20261125-043720.cap (research walleye-ufs-root-kernel-text-2026-11-25);
//!  - a kernel log that held none of them: tests/fixtures/phone-text/dmesg-ufs-root-20261125-043720.cap (the same research row).
//!    A board boot with NO power supply (the charger waits on tps61099, research walleye-board-tps61099-vbus-deferral-read) is an answer, said so, never a failure: it is not known yet why.

use crate::host;
use crate::lab::Lab;
use crate::settings::Settings;
use std::rc::Rc;
use std::time::Duration;

type Done = Result<(), String>;

/// The one command that reads what is not the kernel log: the kernel's release, the uptime, then the power supplies as [`crate::rootfs_boot::CAPTURE_COMMAND`] reads them.
pub fn read_command() -> String {
    format!(
        "echo ---kernel; uname -r; echo ---uptime; cat /proc/uptime; {}",
        crate::rootfs_boot::CAPTURE_COMMAND
    )
}

/// The named image's choice, declared once with argenv.
pub mod choice {
    use argenv_resolve::*;

    contract! {
        IMAGE: String = Input {
            key: "image",
            ty: Type::String,
            env: Some(Env::new("WALLEYE_BOOT_IMAGE")),
            summary: "the name of the test image to boot from memory: one of device.toml [kernels] test, declared as [images.NAME] with a path and a sha256.",
            ..Input::EMPTY
        };
    }

    /// The name from the process's environment.
    pub fn from_process_env() -> Result<String, String> {
        from_env(&ProcessEnv)
    }

    /// The name from the process's environment when one is set, none when not: a procedure whose image is declared in device.toml takes this one in its place (item walleye-display-dsi-defer-drm-debug-image).
    pub fn optional_from_process_env() -> Result<Option<String>, String> {
        optional_from_env(&ProcessEnv)
    }

    /// The name from `env` when one is set (blank is none); a misspelled variable is refused by the lint as in [`from_env`].
    pub fn optional_from_env(env: &impl EnvSource) -> Result<Option<String>, String> {
        let model = Contract::records();
        let resolved = Invocation::from_env(env).resolve(&model);
        let refused: Vec<String> = lint(&model, &resolved)
            .iter()
            .filter(|f| f.severity() == Severity::Error || matches!(f, Finding::UnknownEnv { .. }))
            .map(|f| f.to_string())
            .collect();
        if !refused.is_empty() {
            return Err(format!(
                "{} (WALLEYE_BOOT_IMAGE names the image)",
                refused.join("; ")
            ));
        }
        Ok(Contract::IMAGE
            .get_from(&resolved)
            .as_deref()
            .map(str::trim)
            .filter(|n| !n.is_empty())
            .map(str::to_string))
    }

    /// The name from `env` (a test gives it a map): a misspelled variable is refused by the lint, and no name given says what to set.
    pub fn from_env(env: &impl EnvSource) -> Result<String, String> {
        optional_from_env(env)?.ok_or_else(|| {
            "no image named: set WALLEYE_BOOT_IMAGE to one of device.toml [kernels] test (WALLEYE_BOOT_IMAGE=board bin/attended run boot-image-on-the-pixel-2)".to_string()
        })
    }
}

/// The image WALLEYE_BOOT_IMAGE names in place of a procedure's declared one, none when unset: it must be a declared test image of this lab (checked before any step), and the run says it was overridden.
pub fn override_from_process_env(declared: &str) -> Result<Option<String>, String> {
    let Some(name) = choice::optional_from_process_env()? else {
        return Ok(None);
    };
    let path = std::env::current_dir()
        .unwrap_or_default()
        .join("device.toml");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    the_name_is_a_declared_test_image(&name, &text)
        .map_err(|e| format!("WALLEYE_BOOT_IMAGE={name}: {e}"))?;
    println!("image: {name} (WALLEYE_BOOT_IMAGE; declared: {declared})");
    Ok(Some(name))
}

/// The name is a test image of the device: in `[kernels] test`, and its `[images.NAME]` has a path and a sha256. `device_toml` is the file's text.
pub fn the_name_is_a_declared_test_image(name: &str, device_toml: &str) -> Done {
    let raw: toml::Value = device_toml
        .parse()
        .map_err(|e| format!("device.toml does not parse: {e}"))?;
    let listed: Vec<&str> = raw
        .get("kernels")
        .and_then(|k| k.get("test"))
        .and_then(|t| t.as_array())
        .map(|a| a.iter().filter_map(|v| v.as_str()).collect())
        .ok_or("device.toml has no [kernels] test list")?;
    if !listed.contains(&name) {
        return Err(format!(
            "{name:?} is not a test image of this lab; [kernels] test lists: {}",
            listed.join(" ")
        ));
    }
    let image = raw.get("images").and_then(|i| i.get(name));
    for key in ["path", "sha256"] {
        if image
            .and_then(|i| i.get(key))
            .and_then(|v| v.as_str())
            .is_none()
        {
            return Err(format!("[images.{name}] declares no {key}"));
        }
    }
    Ok(())
}

/// The image a dry run with no `WALLEYE_BOOT_IMAGE` walks: `dry_run_image` of the procedure's table in device.toml.
pub fn dry_run_image(device_toml: &str) -> Result<String, String> {
    let raw: toml::Value = device_toml
        .parse()
        .map_err(|e| format!("device.toml does not parse: {e}"))?;
    raw.get("procedures")
        .and_then(|p| p.get("boot-image-on-the-pixel-2"))
        .and_then(|t| t.get("dry_run_image"))
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .ok_or_else(|| "no image named and device.toml has no [procedures.boot-image-on-the-pixel-2] dry_run_image".into())
}

/// The kernel log's lines that say an oops, a panic or a BUG.
pub fn oopses(dmesg: &str) -> Vec<String> {
    crate::ramroot::trouble(dmesg)
        .into_iter()
        .filter(|l| !l.contains("purge refused")) // a purge is the root init's word; the boot of a test image has none to say
        .collect()
}

/// One power supply as the phone listed it: its name and its `key=value` lines as read.
#[derive(Debug, PartialEq, Clone)]
pub struct Supply {
    pub name: String,
    pub facts: Vec<(String, String)>,
}

impl Supply {
    /// The value of `key` when the phone read it; `cat: can't open` answers (a file the supply does not have) are no value.
    pub fn fact(&self, key: &str) -> Option<&str> {
        self.facts
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
            .filter(|v| !v.starts_with("cat: "))
    }

    fn says(&self) -> String {
        let mut said = vec![];
        for key in ["type", "online", "status"] {
            if let Some(v) = self.fact(key) {
                said.push(format!("{key} {v}"));
            }
        }
        format!("{} ({})", self.name, said.join(", "))
    }
}

/// The supplies in what the phone printed: the lines after `---power-supply` and before `---end`, a supply starting at each `== NAME` line. A text with no `---power-supply` mark is an error (nothing was measured);
/// a mark with no supply under it is an empty list (the phone has none yet).
pub fn supplies(text: &str) -> Result<Vec<Supply>, String> {
    let mut lines = text.lines().map(str::trim_end);
    lines.find(|l| *l == "---power-supply").ok_or_else(|| {
        format!(
            "the phone printed no ---power-supply mark; it said: {:?}",
            text.lines().next().unwrap_or("nothing")
        )
    })?;
    let mut out: Vec<Supply> = vec![];
    for l in lines.take_while(|l| !l.starts_with("---")) {
        if let Some(name) = l.strip_prefix("== ") {
            out.push(Supply {
                name: name.trim().into(),
                facts: vec![],
            });
        } else if let (Some(s), Some((k, v))) = (out.last_mut(), l.split_once('=')) {
            s.facts.push((k.trim().into(), v.trim().into()));
        }
    }
    Ok(out)
}

/// What a line of a mark's section says, `---NAME` then its lines until the next mark.
fn section<'a>(text: &'a str, name: &str) -> Option<Vec<&'a str>> {
    let mark = format!("---{name}");
    let mut lines = text.lines().map(str::trim_end);
    lines.find(|l| *l == mark)?;
    Some(lines.take_while(|l| !l.starts_with("---")).collect())
}

/// The uptime in seconds the phone said (the first number of /proc/uptime).
pub fn uptime_of(text: &str) -> Option<f64> {
    section(text, "uptime")?
        .first()?
        .split_whitespace()
        .next()?
        .parse()
        .ok()
}

/// What the boot read, whole.
#[derive(Debug, PartialEq)]
pub struct Answer {
    pub kernel: String,
    pub uptime: f64,
    pub oopses: Vec<String>,
    pub supplies: Vec<Supply>,
}

/// The reads judged: the kernel's release and the uptime must have been printed (else nothing was measured: an error, never a pass).
pub fn answer_of(read: &str, dmesg: &str) -> Result<Answer, String> {
    let kernel = section(read, "kernel")
        .and_then(|l| l.first().map(|s| s.trim().to_string()))
        .filter(|k| !k.is_empty())
        .ok_or_else(|| "the read printed no kernel release".to_string())?;
    let uptime = uptime_of(read).ok_or("the read printed no uptime")?;
    Ok(Answer {
        kernel,
        uptime,
        oopses: oopses(dmesg),
        supplies: supplies(read)?,
    })
}

impl Answer {
    /// The verdict file's text: the kernel, the uptime, the count of oops lines, the supplies (or that none is listed, which is an answer and not a fault).
    pub fn verdict(&self, name: &str) -> String {
        let supplies = if self.supplies.is_empty() {
            "none listed (NOT KNOWN YET why; the board's charger waits on tps61099 in the one boot read so far)".to_string()
        } else {
            self.supplies
                .iter()
                .map(Supply::says)
                .collect::<Vec<_>>()
                .join("; ")
        };
        format!(
            "image {name}: Linux {} up {:.0} s; oops/panic/BUG lines {}; power supplies: {}",
            self.kernel,
            self.uptime,
            self.oopses.len(),
            supplies
        )
    }
}

/// The boot: its settings, its image name.
#[derive(Clone)]
pub struct BootImage {
    s: Rc<Settings>,
    lab: Lab,
    name: String,
}

impl BootImage {
    /// The image named by the environment (see [`choice`]), a declared test image of this lab, with its settings read from device.toml (call after `procedure(...)`).
    pub fn from_env(dry_run: bool) -> Result<BootImage, String> {
        let path = std::env::current_dir()
            .unwrap_or_default()
            .join("device.toml");
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let name = match choice::from_process_env() {
            Ok(n) => n,
            // the attended check walks every procedure in a dry run with no environment: the lab declares which image that walk names
            Err(_) if dry_run => dry_run_image(&text)?,
            Err(e) => return Err(e),
        };
        the_name_is_a_declared_test_image(&name, &text)?;
        Ok(BootImage::new(Settings::for_boot_image(&name), name))
    }

    pub fn new(s: Settings, name: String) -> BootImage {
        let s = Rc::new(s);
        BootImage {
            lab: Lab::new(s.clone()),
            s,
            name,
        }
    }

    /// The `[images.NAME]` name, as `steps::phone_ready` takes it.
    pub fn kernel(&self) -> &str {
        &self.name
    }

    pub fn battery_is_good(&self) -> impl FnOnce() -> Done + 'static {
        let lab = self.lab.clone();
        move || lab.battery_is_good()
    }

    /// The image is the declared one (a recipe image is ensured by its sha256 from device.toml; a seed also has its SHA256SUMS line) and UFS is off in it.
    pub fn the_image_is_the_declared_ufs_off_image(&self) -> impl FnOnce() -> Done + 'static {
        let b = self.clone();
        move || {
            println!(
                "  {}",
                host::the_image_is_declared(
                    &b.s.bringup,
                    &b.name,
                    &b.s.device_toml(),
                    &b.s.image,
                    &b.s.image_sha256
                )?
            );
            b.lab.ufs_is_off(&b.s.image)
        }
    }

    pub fn author_is_told(&self) -> impl FnOnce() -> Done + 'static {
        let text = format!(
            "The image {} is booted once from memory (nothing is written to the phone), its shell, kernel log and power supplies are read and kept, and the phone is taken back to Android. About 4 minutes; no act of yours.",
            self.name
        );
        move || {
            println!("  {text}");
            Ok(())
        }
    }

    /// The phone is in fastboot (the shared step); nothing is written to it.
    pub fn phone_is_in_fastboot(&self) -> impl FnOnce() -> Done + 'static {
        let lab = self.lab.clone();
        move || lab.phone_is_in_fastboot()
    }

    /// The gadget is up on USB under the image's serial and the shell answers at walleye's own address (the lab's gadget-up check).
    pub fn the_gadget_is_up(&self) -> impl FnOnce() -> Done + 'static {
        let b = self.clone();
        move || {
            let toml = b.s.device_toml();
            b.lab.script(
                "gadget-up.sh",
                &[&toml.to_string_lossy()],
                &[("GADGET_WAIT", "60")],
            )?;
            b.lab.shell_when_up().map(|_| ())
        }
    }

    /// The base health is read and kept (read.txt, dmesg.txt, verdict.txt, the serial redacted), then judged: an oops, a panic or a BUG line in the kernel log stops the run, saying how many and the first.
    /// No power supply is said in the verdict and is not a stop.
    pub fn the_base_is_read(&self) -> impl FnOnce() -> Done + 'static {
        let b = self.clone();
        move || {
            let wait = Duration::from_secs(b.s.read_wait);
            let mut sh = b.lab.shell_when_up()?;
            let read = sh.run(&read_command(), wait)?;
            let dmesg = b.lab.read_dmesg(&mut sh, wait)?;
            b.lab.save("read.txt", &crate::touch::redact(&read))?;
            if dmesg.trim().is_empty() {
                return Err("the shell answered, but dmesg is empty".into());
            }
            b.lab.save("dmesg.txt", &crate::touch::redact(&dmesg))?;
            let answer = answer_of(&read, &dmesg)?;
            let verdict = answer.verdict(&b.name);
            b.lab.save("verdict.txt", &verdict)?;
            println!("  {verdict}");
            match answer.oopses.first() {
                None => Ok(()),
                Some(first) => Err(format!(
                    "the kernel log has {} oops/panic/BUG line(s), the first: {first}",
                    answer.oopses.len()
                )),
            }
        }
    }

    /// The watching parent's way back (the Ctrl-C safety): the phone ends on Android whatever stopped the run (the shared step).
    pub fn way_back(&self) -> impl FnOnce() -> Done + 'static {
        let lab = self.lab.clone();
        move || lab.way_back()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    /// What the phone printed for [`crate::rootfs_boot::CAPTURE_COMMAND`] (ufs-root, 2026-11-25), header lines `#` of the capture's own provenance.
    const POWER_SUPPLY: &str = include_str!(
        "../../../tests/fixtures/phone-text/power-supply-facts-ufs-root-20261125-043720.cap"
    );
    /// The kernel log of the same boot.
    const DMESG: &str =
        include_str!("../../../tests/fixtures/phone-text/dmesg-ufs-root-20261125-043720.cap");

    /// The phone's answer to [`read_command`] as it would print: the kernel and uptime marks first, then the captured power supplies (`#` provenance lines left out).
    fn read_of(kernel_and_uptime: &str) -> String {
        let supplies: Vec<&str> = POWER_SUPPLY
            .lines()
            .filter(|l| !l.starts_with('#'))
            .collect();
        format!(
            "{kernel_and_uptime}\n---power-supply\n{}\n---end\n",
            supplies.join("\n")
        )
    }

    /// Typed, not printed by a phone: the kernel and uptime marks (the shape of `uname -r` and /proc/uptime); the oops, panic and BUG lines added to the captured log are the kernel's own formats, typed.
    const MARKS: &str = "---kernel\n7.3.0\n---uptime\n41.52 160.10";

    fn env(v: Option<&str>) -> BTreeMap<String, String> {
        v.map(|v| ("WALLEYE_BOOT_IMAGE".to_string(), v.to_string()))
            .into_iter()
            .collect()
    }

    #[test]
    fn the_declaration_holds() {
        assert!(
            choice::Contract::problems().is_empty(),
            "{:#?}",
            choice::Contract::problems()
        );
    }

    #[test]
    fn the_name_comes_from_the_environment_and_none_says_what_to_set() {
        assert_eq!(choice::from_env(&env(Some(" board\n"))), Ok("board".into()));
        let e = choice::from_env(&env(None)).unwrap_err();
        assert!(
            e.contains("WALLEYE_BOOT_IMAGE") && e.contains("[kernels] test"),
            "{e}"
        );
        let typo: BTreeMap<String, String> =
            [("WALLEYE_BOOT_IMG".to_string(), "board".to_string())].into();
        assert!(choice::from_env(&typo).is_err());
    }

    #[test]
    fn the_optional_name_is_none_when_unset_or_blank_and_a_typo_is_refused() {
        assert_eq!(choice::optional_from_env(&env(None)), Ok(None));
        assert_eq!(choice::optional_from_env(&env(Some("  "))), Ok(None));
        assert_eq!(
            choice::optional_from_env(&env(Some(" display-panel-series-drmdebug\n"))),
            Ok(Some("display-panel-series-drmdebug".into()))
        );
        let typo: BTreeMap<String, String> =
            [("WALLEYE_BOOT_IMG".to_string(), "board".to_string())].into();
        assert!(choice::optional_from_env(&typo).is_err());
    }

    /// The lab's own device.toml is the source: `board` and `board-gpio` are declared there, `walleye-reboot` (a tool, not a boot image) and a misspelling are not test images.
    #[test]
    fn a_name_is_a_test_image_of_the_labs_own_device_toml() {
        let toml =
            std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../device.toml"))
                .unwrap();
        the_name_is_a_declared_test_image("board", &toml).unwrap();
        the_name_is_a_declared_test_image("board-gpio", &toml).unwrap();
        the_name_is_a_declared_test_image("display-panel-series-drmdebug", &toml).unwrap();
        let e = the_name_is_a_declared_test_image("walleye-reboot", &toml).unwrap_err();
        assert!(e.contains("not a test image") && e.contains("board"), "{e}");
        assert!(the_name_is_a_declared_test_image("bord", &toml).is_err());
    }

    #[test]
    fn a_listed_image_with_no_sha256_is_refused() {
        let e = the_name_is_a_declared_test_image(
            "x",
            "[kernels]\ntest = [\"x\"]\n[images.x]\npath = \"p\"\n",
        )
        .unwrap_err();
        assert!(e.contains("[images.x] declares no sha256"), "{e}");
    }

    #[test]
    fn the_captured_power_supply_text_lists_the_charger() {
        let s = supplies(&read_of(MARKS)).unwrap();
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].name, "pmi8998-charger");
        assert_eq!(s[0].fact("type"), Some("USB"));
        assert_eq!(s[0].fact("online"), Some("1"));
        // the phone's `cat: can't open` is no value
        assert_eq!(s[0].fact("capacity"), None);
        assert_eq!(
            s[0].says(),
            "pmi8998-charger (type USB, online 1, status Full)"
        );
    }

    /// The known case first: the captured kernel log of a boot that was clean has none of the words, and the same log with one of the kernel's own oops lines added has one.
    #[test]
    fn the_captured_clean_log_has_no_oops_and_one_with_an_oops_line_has_it_counted() {
        assert!(oopses(DMESG).is_empty());
        let bad = format!("{DMESG}[   12.3] Internal error: Oops: 96000005 [#1] SMP\n");
        assert_eq!(
            oopses(&bad),
            vec!["[   12.3] Internal error: Oops: 96000005 [#1] SMP".to_string()]
        );
        let panic = format!("{DMESG}[   12.3] Kernel panic - not syncing: x\n[   12.4] BUG: y\n");
        assert_eq!(oopses(&panic).len(), 2);
    }

    #[test]
    fn the_answer_says_kernel_uptime_oops_and_supplies() {
        let a = answer_of(&read_of(MARKS), DMESG).unwrap();
        assert_eq!(a.kernel, "7.3.0");
        assert!((a.uptime - 41.52).abs() < 1e-9);
        assert!(a.oopses.is_empty());
        assert_eq!(
            a.verdict("board"),
            "image board: Linux 7.3.0 up 42 s; oops/panic/BUG lines 0; power supplies: pmi8998-charger (type USB, online 1, status Full)"
        );
    }

    /// The board's one boot had no power supply (research walleye-board-tps61099-vbus-deferral-read): an empty list is an answer, said, and not an error.
    #[test]
    fn no_power_supply_is_an_answer_not_a_fault() {
        let read = format!("{MARKS}\n---power-supply\n---end\n");
        let a = answer_of(&read, DMESG).unwrap();
        assert!(a.supplies.is_empty());
        assert!(
            a.verdict("board")
                .contains("none listed (NOT KNOWN YET why"),
            "{}",
            a.verdict("board")
        );
    }

    #[test]
    fn a_read_that_printed_nothing_measured_is_an_error_never_a_pass() {
        assert!(answer_of("sh: not found", DMESG)
            .unwrap_err()
            .contains("no kernel release"));
        assert!(answer_of("---kernel\n7.3.0\n---uptime\n", DMESG)
            .unwrap_err()
            .contains("no uptime"));
        assert!(answer_of(MARKS, DMESG)
            .unwrap_err()
            .contains("no ---power-supply mark"));
    }

    #[test]
    fn the_command_reads_the_kernel_the_uptime_and_the_supplies_in_that_order() {
        let c = read_command();
        let at = |w: &str| c.find(w).unwrap_or_else(|| panic!("{w} not in {c}"));
        assert!(
            at("---kernel") < at("---uptime")
                && at("---uptime") < at("---power-supply")
                && at("---power-supply") < at("---end")
        );
    }
}

#[cfg(test)]
mod walkthrough {
    //! The steps in the entry file's order against a stand-in phone shell: the shell answers the read with the captured power supplies and the captured clean kernel log.
    use super::*;
    use crate::phone::fake;
    use std::path::PathBuf;

    const POWER_SUPPLY: &str = include_str!(
        "../../../tests/fixtures/phone-text/power-supply-facts-ufs-root-20261125-043720.cap"
    );
    const DMESG: &str =
        include_str!("../../../tests/fixtures/phone-text/dmesg-ufs-root-20261125-043720.cap");

    fn boot(name: &str, out: PathBuf, port: u16) -> BootImage {
        let mut s = Settings::stand_in(crate::settings::Try::BootImage);
        s.address = "127.0.0.1".into();
        s.port = port;
        s.out_given = Some(out.clone());
        s.out = out;
        s.read_wait = 5;
        s.device_wait = 3;
        BootImage::new(s, name.into())
    }

    fn tmp(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("wt-bootimg-{name}-{}", std::process::id()))
    }

    fn phone(dmesg: &str) -> u16 {
        let supplies: Vec<&str> = POWER_SUPPLY
            .lines()
            .filter(|l| !l.starts_with('#'))
            .collect();
        let read = format!(
            "---kernel\n7.3.0\n---uptime\n41.52 160.10\n---power-supply\n{}\n---end",
            supplies.join("\n")
        );
        fake::phone(
            vec![
                ("echo ---kernel", Box::leak(read.into_boxed_str()) as &str),
                (
                    "dmesg",
                    Box::leak(dmesg.to_string().into_boxed_str()) as &str,
                ),
                ("echo up-", "up-42"),
            ],
            vec![],
        )
    }

    #[test]
    fn the_base_is_read_kept_and_passes_on_a_clean_log() {
        let out = tmp("pass");
        let b = boot("board", out.clone(), phone(DMESG));
        b.the_base_is_read()().unwrap();
        let verdict = std::fs::read_to_string(out.join("verdict.txt")).unwrap();
        assert!(verdict.starts_with("image board: Linux 7.3.0"), "{verdict}");
        assert!(out.join("read.txt").exists() && out.join("dmesg.txt").exists());
    }

    #[test]
    fn an_oops_in_the_log_stops_the_run_after_the_answer_is_kept() {
        let out = tmp("oops");
        let bad = format!("{DMESG}[   12.3] Internal error: Oops: 96000005 [#1] SMP\n");
        let b = boot("board", out.clone(), phone(&bad));
        let e = b.the_base_is_read()().unwrap_err();
        assert!(
            e.contains("1 oops/panic/BUG line(s)") && e.contains("Oops: 96000005"),
            "{e}"
        );
        assert!(std::fs::read_to_string(out.join("verdict.txt"))
            .unwrap()
            .contains("oops/panic/BUG lines 1"));
    }

    #[test]
    fn the_image_is_named_to_phone_ready_as_declared() {
        let b = boot("board-gpio", tmp("name"), fake::closed());
        assert_eq!(b.kernel(), "board-gpio");
    }
}

#[cfg(test)]
mod dry_run_tests {
    use super::*;

    /// The lab's own device.toml names the image a dry run walks, and it is a test image of the lab.
    #[test]
    fn the_dry_run_image_is_declared_and_is_a_test_image() {
        let toml =
            std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../device.toml"))
                .unwrap();
        let name = dry_run_image(&toml).unwrap();
        the_name_is_a_declared_test_image(&name, &toml).unwrap();
        assert!(dry_run_image("[procedures]\n").is_err());
    }
}
