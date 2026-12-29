//! The plans for a phone that runs our own root. Where `[procedures.promote] default` names it, Android's adb neither
//! takes the phone to the bootloader nor answers after the way back, so image-install's two commands and the way
//! back's confirmation go through the root's door instead. Without `default` the phone is Android's and the plans are
//! image-install's alone.

use std::path::Path;
use toml_edit::{Array, DocumentMut};

/// The device's commands (`$1`) told to the root's door: `lpoco lab phone --connection $2 --device $3 --within $4 root`.
/// Its exit status is the commands' own.
const DOOR: &str = r#"PATH="$HOME/.local/bin:$PATH"; printf '%s\n' "$1" | lpoco lab phone --connection "$2" --device "$3" --within "$4" root"#;

/// Seconds the door's whole verb may take. The reboot and each try of the way back's confirmation stay under the 10 s
/// image-install gives them. The probe covers the door's first answer after 20 s or more of quiet: 7.3 s (4 of 4;
/// research walleye-door-answer-read), then 11.3 to 11.7 s in run 87 (4 of 4): the root user's systemd manager,
/// stopped after the last session, starts anew at the next login, about 9.9 s (research walleye-debian-10-run-87,
/// R2; item walleye-door-answer-time); a call right after another about 1 s. 30 s is what lab-tools' owner asks
/// until that is remedied. The plan declares the same time as `[install.from_android] probe_wait` (image-install 0.7.0, 1 to 120 s), which ends a probe at 5 s
/// unless told.
const PROBE_S: u32 = 30;
const COMMAND_S: u32 = 8;

#[derive(Debug, Clone)]
pub struct OwnRoot {
    /// `[procedures.promote] root`: the `[connections.NAME]` the door reaches it by
    connection: String,
    /// `[install] target_slot`, the slot our root starts from
    slot: String,
    /// `[procedures.walleye-debian-root] self_start_partition`, the partition it is on
    partition: String,
    /// `[procedures.promote] to_bootloader`, the root's line that restarts it into its bootloader
    to_bootloader: String,
}

impl OwnRoot {
    /// The root the manifest says the phone runs, or none where it declares no default.
    pub fn declared(whole: &toml::Table, partition: &str) -> Result<Option<OwnRoot>, String> {
        let Some(promote) = whole.get("procedures").and_then(|p| p.get("promote")) else {
            return Ok(None);
        };
        if promote.get("default").is_none() {
            return Ok(None);
        }
        let said = |table: Option<&toml::Value>, key: &str, name: &str| {
            table
                .and_then(|t| t.get(key)?.as_str())
                .map(str::to_string)
                .ok_or_else(|| {
                    format!("{name} is not declared, and [procedures.promote] declares a default")
                })
        };
        let root = OwnRoot {
            connection: said(Some(promote), "root", "[procedures.promote] root")?,
            slot: said(whole.get("install"), "target_slot", "[install] target_slot")?,
            partition: partition.to_string(),
            to_bootloader: said(
                Some(promote),
                "to_bootloader",
                "[procedures.promote] to_bootloader",
            )?,
        };
        if !root.partition.ends_with(&format!("_{}", root.slot)) {
            return Err(format!(
                "[procedures.walleye-debian-root] self_start_partition {} is not of [install] target_slot {}: the default is our root there, and its start would not be known",
                root.partition, root.slot
            ));
        }
        Ok(Some(root))
    }

    /// `plan` with image-install's way in and its way back's confirmation made through the door of `device`.
    pub fn planned(&self, plan: &str, device: &Path) -> Result<String, String> {
        let mut plan: DocumentMut = plan.parse().map_err(|e| format!("the plan: {e}"))?;
        for (table, key, argv) in [
            ("from_android", "probe", self.probe(device)),
            ("from_android", "reboot", self.reboot(device)),
            ("way_back", "back_on", self.back_on(device)),
        ] {
            // read as tables: an index would make the value where the plan has none
            let said = plan
                .get_mut("install")
                .and_then(|i| {
                    i.as_table_like_mut()?
                        .get_mut(table)?
                        .as_table_like_mut()?
                        .get_mut(key)
                })
                .ok_or_else(|| format!("the plan has no [install.{table}] {key}"))?;
            *said = toml_edit::value(argv.into_iter().collect::<Array>());
        }
        // the loop above found the table
        plan["install"]["from_android"]["probe_wait"] = toml_edit::value(i64::from(PROBE_S));
        Ok(plan.to_string())
    }

    /// The host command that restarts the phone, one of our roots, into its bootloader.
    fn reboot(&self, device: &Path) -> Vec<String> {
        // `exit`, not `&&`: nothing of a line of several commands is run on another phone
        let script = format!("{} || exit 1; {}", this_phone(), self.to_bootloader);
        self.door(device, COMMAND_S, script)
    }

    /// The host command that ends with status 0 once one of our roots answers as this phone.
    fn probe(&self, device: &Path) -> Vec<String> {
        self.door(device, PROBE_S, this_phone())
    }

    /// The host command that ends with status 0 once the phone runs its own start from the slot: a start from memory
    /// says the slot too (run 84), so `/` is asked to be the init's overlay over its lower (`/run/root/lower`,
    /// lab-tools bringup/src/handover/root.sh), not a tmpfs, and the slot's partition mounted (run 83, S5 to S9).
    fn back_on(&self, device: &Path) -> Vec<String> {
        let script = [
            this_phone(),
            format!(
                "grep -qwF 'androidboot.slot_suffix=_{}' /proc/cmdline",
                self.slot
            ),
            "grep -qE '^overlay / overlay ([^ ]*,)?lowerdir=/run/root/lower[, ]' /proc/mounts"
                .into(),
            // -e: a name that leads nowhere ends here, not in a test of /proc/fs/ext4/ itself
            format!(
                r#"node=$(readlink -e /dev/disk/by-partlabel/{}) && test -d "/proc/fs/ext4/${{node##*/}}""#,
                self.partition
            ),
        ]
        .join(" && ");
        self.door(device, COMMAND_S, script)
    }

    fn door(&self, device: &Path, within: u32, script: String) -> Vec<String> {
        vec![
            "sh".into(),
            "-c".into(),
            DOOR.into(),
            "sh".into(),
            script,
            self.connection.clone(),
            device.display().to_string(),
            within.to_string(),
        ]
    }
}

/// Ends with status 0 on the phone whose serial image-install puts in (`{serial}`): a second device is never touched.
fn this_phone() -> String {
    "grep -qwF 'androidboot.serialno={serial}' /proc/cmdline".into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::facts::Facts;
    use std::path::PathBuf;
    use std::process::Command;

    /// Run 83's S9, read in the slot's own start: the line of its `/` and the slot word of its command line.
    const OWN_START: &str = include_str!(
        "../../../research/walleye-bootimage/2026-12-28-first-write-run-83/S9-out.txt"
    );
    /// Run 84, read in debian-8 started from memory with slot a left current: it says `_a` too.
    const FROM_MEMORY: &str =
        include_str!("../../../research/walleye-bootimage/2026-12-28-debian-8-run-84/3-gauge.txt");
    /// The `/` line of /proc/mounts in a start from memory of this phone (read 2026-11-23): run 84 kept no mounts.
    const MEMORY_MOUNTS: &str = include_str!(
        "../../../research/walleye-display-s6e3fa5/2026-11-28-smmu-on-captures/b-a5-alpine-login-read-2026-11-23.txt"
    );
    /// image-install 0.1.0's plan of a start from memory (the kept set of debian-5).
    const START: &str =
        include_str!("../../../research/walleye-bootimage/2026-12-26-debian-5/install.toml");

    const SERIAL: &str = "FAKE0001";

    fn line<'a>(of: &'a str, starts: &str) -> &'a str {
        of.lines()
            .find(|l| l.starts_with(starts))
            .unwrap_or_else(|| panic!("no line starting `{starts}`"))
    }

    fn slot_word(of: &str) -> &str {
        of.split([' ', ';', '\n'])
            .find(|w| w.starts_with("androidboot.slot_suffix="))
            .expect("a slot word")
    }

    fn lab() -> (String, Facts) {
        let at = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../device.toml");
        let text = std::fs::read_to_string(at).unwrap();
        let facts = Facts::of(Path::new("/lab/device.toml"), &text).unwrap();
        (text, facts)
    }

    fn own_root() -> OwnRoot {
        lab().1.own_root.expect("walleye declares its default")
    }

    /// GO 19's timed calls of the door on proven/10 (research walleye-door-answer-read).
    const GO_19: &str =
        include_str!("../../../research/walleye-bootimage/2026-12-28-door-answer-time/probes.txt");

    /// Seconds of the slowest call GO 19 saw answered: the first after a pause of 20 s or more.
    fn slowest_answer_s() -> f64 {
        GO_19
            .lines()
            .filter(|l| l.contains(" status 0 "))
            .filter_map(|l| l.split(" wall ").nth(1)?.split(' ').next()?.parse().ok())
            .fold(0.0, f64::max)
    }

    /// Seconds of the slowest first answer of run 87 (four of four, 11.3 to 11.7 s), as the walleye coordinator
    /// read it on 2026-12-29 (research walleye-debian-10-run-87).
    const RUN_87_SLOWEST_S: f64 = 11.7;

    #[test]
    fn the_probe_waits_out_the_door_s_slow_first_answer_twice_over() {
        let slowest = slowest_answer_s();
        assert!(slowest > 7.0, "GO 19 read otherwise: {slowest}");
        let probe = own_root().probe(device());
        let within: f64 = probe.last().unwrap().parse().unwrap();
        for slowest in [slowest, RUN_87_SLOWEST_S] {
            assert!(
                within >= 2.0 * slowest,
                "{within} s for a first answer of {slowest} s"
            );
        }
    }

    /// What the phone answers: its command line's serial and slot, its `/` and whether system_a's ext4 is mounted.
    struct Answers<'a> {
        serial: &'a str,
        slot: &'a str,
        root: &'a str,
        system_mounted: bool,
    }

    fn own_start() -> Answers<'static> {
        Answers {
            serial: SERIAL,
            slot: slot_word(OWN_START),
            root: line(OWN_START, "overlay / overlay "),
            system_mounted: true,
        }
    }

    fn from_memory() -> Answers<'static> {
        Answers {
            serial: SERIAL,
            slot: slot_word(FROM_MEMORY),
            root: line(MEMORY_MOUNTS, "tmpfs / tmpfs "),
            system_mounted: false,
        }
    }

    /// The phone's folder, with the fake door on its PATH.
    struct Phone(PathBuf);

    impl Phone {
        fn answering(name: &str, a: &Answers) -> Phone {
            let at = std::env::temp_dir().join(format!("own-root-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&at);
            for dir in ["proc/fs/ext4", "dev/disk/by-partlabel", ".local"] {
                std::fs::create_dir_all(at.join(dir)).unwrap();
            }
            let cmdline = format!("androidboot.serialno={} {} rootwait\n", a.serial, a.slot);
            std::fs::write(at.join("proc/cmdline"), cmdline).unwrap();
            std::fs::write(at.join("proc/mounts"), format!("{}\n", a.root)).unwrap();
            std::fs::write(at.join("dev/sda22"), "").unwrap();
            let link = at.join("dev/disk/by-partlabel/system_a");
            std::os::unix::fs::symlink("../../sda22", link).unwrap();
            if a.system_mounted {
                std::fs::create_dir(at.join("proc/fs/ext4/sda22")).unwrap();
            }
            let bin = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/door-bin");
            std::os::unix::fs::symlink(bin, at.join(".local/bin")).unwrap();
            Phone(at)
        }

        /// `argv` run as image-install runs it: `{serial}` put in, the exit status alone read.
        fn ends_well(&self, argv: &[String]) -> bool {
            let argv: Vec<String> = argv.iter().map(|w| w.replace("{serial}", SERIAL)).collect();
            Command::new(&argv[0])
                .args(&argv[1..])
                .env("HOME", &self.0)
                .status()
                .unwrap()
                .success()
        }

        fn sent(&self) -> String {
            std::fs::read_to_string(self.0.join("sent")).unwrap_or_default()
        }
    }

    impl Drop for Phone {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn device() -> &'static Path {
        Path::new("/lab/device.toml")
    }

    #[test]
    fn the_slot_s_own_start_is_the_way_back() {
        let phone = Phone::answering("own", &own_start());
        assert!(phone.ends_well(&own_root().back_on(device())));
    }

    #[test]
    fn a_start_from_memory_is_not_the_way_back() {
        let back_on = own_root().back_on(device());
        let ram = from_memory();
        assert_eq!(ram.slot, "androidboot.slot_suffix=_a");
        assert!(!Phone::answering("ram", &ram).ends_well(&back_on));
        let ram_with_system = Answers {
            system_mounted: true,
            ..from_memory()
        };
        assert!(!Phone::answering("ram-system", &ram_with_system).ends_well(&back_on));
    }

    #[test]
    fn each_word_of_the_signature_is_needed() {
        let back_on = own_root().back_on(device());
        let other_lower = own_start().root.replace("/run/root/lower", "/other/lower");
        let wrong = [
            (
                "serial",
                Answers {
                    serial: "OTHER0001",
                    ..own_start()
                },
            ),
            (
                "slot",
                Answers {
                    slot: "androidboot.slot_suffix=_b",
                    ..own_start()
                },
            ),
            (
                "lower",
                Answers {
                    root: &other_lower,
                    ..own_start()
                },
            ),
            (
                "system",
                Answers {
                    system_mounted: false,
                    ..own_start()
                },
            ),
        ];
        for (name, answers) in wrong {
            assert!(
                !Phone::answering(name, &answers).ends_well(&back_on),
                "{name}"
            );
        }
    }

    #[test]
    fn a_phone_with_no_system_a_by_name_is_not_back() {
        let phone = Phone::answering("unnamed", &own_start());
        std::fs::remove_file(phone.0.join("dev/disk/by-partlabel/system_a")).unwrap();
        assert!(!phone.ends_well(&own_root().back_on(device())));
    }

    #[test]
    fn a_restart_line_of_several_commands_sends_none_to_another_phone() {
        let root = OwnRoot {
            to_bootloader: "true; systemctl --no-block reboot --reboot-argument=bootloader".into(),
            ..own_root()
        };
        let other = Phone::answering(
            "compound",
            &Answers {
                serial: "OTHER0001",
                ..own_start()
            },
        );
        assert!(!other.ends_well(&root.reboot(device())));
        assert_eq!(other.sent(), "");
    }

    #[test]
    fn the_way_in_takes_any_of_our_roots_as_this_phone_and_restarts_it_alone() {
        let root = own_root();
        let (probe, reboot) = (root.probe(device()), root.reboot(device()));
        for (name, answers) in [("in-own", own_start()), ("in-ram", from_memory())] {
            let phone = Phone::answering(name, &answers);
            assert!(phone.ends_well(&probe), "{name}");
            assert!(phone.ends_well(&reboot), "{name}");
            assert_eq!(
                phone.sent(),
                "systemctl --no-block reboot --reboot-argument=bootloader\n"
            );
        }
        let other = Phone::answering(
            "in-other",
            &Answers {
                serial: "OTHER0001",
                ..own_start()
            },
        );
        assert!(!other.ends_well(&probe));
        assert!(!other.ends_well(&reboot));
        assert_eq!(other.sent(), "");
    }

    #[test]
    fn a_plan_differs_in_its_way_in_and_its_confirmation_alone() {
        let root = own_root();
        let made = root.planned(START, device()).unwrap();
        let mut start: toml::Table = START.parse().unwrap();
        let mut after: toml::Table = made.parse().unwrap();
        for (table, key, argv) in [
            ("from_android", "probe", root.probe(device())),
            ("from_android", "reboot", root.reboot(device())),
            ("way_back", "back_on", root.back_on(device())),
        ] {
            // image-install refuses a control character in an argument, and a way in that does not name the serial
            assert!(
                argv.iter().all(|w| !w.chars().any(char::is_control)),
                "{key}"
            );
            assert!(
                table != "from_android" || argv.iter().any(|w| w.contains("{serial}")),
                "{key}"
            );
            let took = |plan: &mut toml::Table| {
                plan["install"][table]
                    .as_table_mut()
                    .unwrap()
                    .remove(key)
                    .unwrap()
            };
            let said = took(&mut after);
            took(&mut start);
            let said: Vec<&str> = said
                .as_array()
                .unwrap()
                .iter()
                .filter_map(|w| w.as_str())
                .collect();
            assert_eq!(said, argv);
        }
        // and the probe's time, which is the door's own: image-install ends it at 5 s unless told
        let waits = after["install"]["from_android"]
            .as_table_mut()
            .unwrap()
            .remove("probe_wait")
            .and_then(|w| w.as_integer());
        assert_eq!(waits, root.probe(device()).last().unwrap().parse().ok());
        assert_eq!(after, start);
        assert_eq!(made.lines().next(), START.lines().next());
    }

    #[test]
    fn a_plan_with_no_way_in_to_replace_is_refused() {
        let without = START.replace("[install.from_android]", "[install.other]");
        let why = own_root().planned(&without, device()).unwrap_err();
        assert!(why.contains("from_android"), "{why}");
    }

    #[test]
    fn a_phone_with_no_default_is_android_s_and_one_in_the_other_slot_is_refused() {
        let (text, facts) = lab();
        let whole: toml::Table = text.parse().unwrap();
        assert!(OwnRoot::declared(&whole, &facts.itself.partition)
            .unwrap()
            .is_some());
        let mut android = whole.clone();
        android["procedures"]["promote"]
            .as_table_mut()
            .unwrap()
            .remove("default")
            .unwrap();
        assert!(OwnRoot::declared(&android, &facts.itself.partition)
            .unwrap()
            .is_none());
        let why = OwnRoot::declared(&whole, "system_b").unwrap_err();
        assert!(why.contains("system_b"), "{why}");
    }
}
