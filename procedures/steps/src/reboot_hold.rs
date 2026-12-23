//! What device.toml says of an image's own reboot agrees with the init that image runs (item
//! walleye-images-declare-self-reboot-hold): an image whose init restarts the phone by itself declares its
//! `self_reboot_window`, and it declares `self_reboot_hold` exactly when that init keeps petting while the
//! hold file exists. lpoco-attended (0.47.27, lab-tools #737 and #741) sends the declared hold before a person
//! is asked inside the window and refuses the ask where none is declared, so a hold the init does not honour
//! would let the phone restart under the person's answer (run 30: research
//! walleye-touch-guided-run-30-no-answer-glass-not-drawn).

use walleye_petter::cli::Line;

/// What an init of ours does at the end of its window.
#[derive(Debug, Clone, PartialEq)]
pub enum Petter {
    /// Pets 90 times 2 s, then restarts the phone - whatever is on the phone.
    Restarts,
    /// Pets 90 times 2 s and goes on while `/tmp/hold` exists; then restarts the phone.
    Holds,
    /// Runs tools/walleye-petter with this line: the window with no lease, then for as long as the host's lease is
    /// ahead, never past the hard limit (item walleye-ram-boot-held-by-a-host-lease). It has no hold file.
    Leased(Line),
}

/// The file whose presence keeps a holding init petting (init-wdt1, init-late: `[ -e /tmp/hold ]`).
pub const HOLD_FILE: &str = "/tmp/hold";

/// The hold an image with a holding init declares: the script the attended library sends by the phone's shell.
pub fn hold_script() -> String {
    format!("touch {HOLD_FILE}")
}

/// The init each test image with a self-reboot runs, by the image's name in device.toml. Source of each row: the
/// build that packs the image - build/build-pmic-wdt-v1.sh (wdt1-a, wdt1-b: init-wdt1), device.toml's own
/// [images.pon-read] note (wdt1-a's init), build/build-modem-ramdisk.sh (slpi's init with the modem's end line),
/// tests/host/osfact-display-ramdisk.sh and osfact-display-nfc-ramdisk.sh (the composed images' /init is
/// build/initramfs-osfact-display/init).
pub const INITS: &[(&str, &str)] = &[
    ("wdt1-a", "build/initramfs-mainline/init-wdt1"),
    ("wdt1-b", "build/initramfs-mainline/init-wdt1"),
    ("pon-read", "build/initramfs-mainline/init-wdt1"),
    ("touch-composed", "build/initramfs-osfact-display/init"),
    ("proven-1", "build/initramfs-osfact-display/init"),
    ("proven-2", "build/initramfs-osfact-display/init"),
    ("proven-3", "build/initramfs-osfact-display/init"),
    ("proven-4", "build/initramfs-osfact-display/init"),
    ("proven-4-lease", "build/initramfs-osfact-lease/init"),
    ("osfact-display-nfc", "build/initramfs-osfact-display/init"),
    ("modem-defconfig", "build/initramfs-slpi/init"),
    ("modem-radio", "build/initramfs-slpi/init"),
];

/// How an init names the lease's petter on its line (build/initramfs-osfact-lease/init).
const PETTER: &str = "/bin/walleye-petter ";

/// What follows the petter on its line, to the line's end: the restart for a petter that ended without one (it
/// could not start, above all), the restart first and sysrq b behind it, as the block it replaces ended.
const AFTER_THE_PETTER: &str = r#"; echo "walleye-banner: the petter ended ($?): self-reboot now" > /dev/kmsg 2>/dev/null; reboot -f; sleep 5; echo b > /proc/sysrq-trigger ) &"#;

/// The arguments of an init's one petter line, asked of the petter's own declaration (walleye_petter::cli::line):
/// none when the init has no such line. The line is the whole of one form - `( /bin/walleye-petter ARGS` and
/// [`AFTER_THE_PETTER`], ARGS plain words - so nothing the shell would read differently is passed over.
fn lease_line(init: &str) -> Result<Option<Line>, String> {
    let lines: Vec<&str> = init
        .lines()
        .filter(|l| !l.trim_start().starts_with('#') && l.contains(PETTER))
        .collect();
    match lines.as_slice() {
        [] => Ok(None),
        [l] => {
            let args = l
                .strip_prefix("( ")
                .and_then(|rest| rest.strip_prefix(PETTER))
                .and_then(|rest| rest.strip_suffix(AFTER_THE_PETTER))
                .filter(|args| {
                    args.chars()
                        .all(|c| c.is_ascii_alphanumeric() || " -/".contains(c))
                })
                .ok_or(format!(
                    "the petter's line is not `( {PETTER}ARGS{AFTER_THE_PETTER}` with plain arguments: {l}"
                ))?;
            let args: Vec<String> = args.split_whitespace().map(String::from).collect();
            walleye_petter::cli::line(&args)
                .map(Some)
                .map_err(|e| format!("the petter refuses its line: {e}"))
        }
        more => Err(format!(
            "an init has one petter line, this one has {}",
            more.len()
        )),
    }
}

/// Read the petter out of an init's text: the lease's petter line, or the one line that counts 90 beats of 2 s.
pub fn petter_of(init: &str) -> Result<Petter, String> {
    let loops: Vec<&str> = init
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("while [ $n -lt 90 ]") && l.contains("sleep 2; done"))
        .collect();
    match (lease_line(init)?, loops.as_slice()) {
        (Some(line), []) => return Ok(Petter::Leased(line)),
        (Some(_), _) => {
            return Err("an init has one petter, this one has the lease's and a loop".into())
        }
        (None, _) => {}
    }
    match loops.as_slice() {
        [l] if l.starts_with("while [ $n -lt 90 ]; do") => Ok(Petter::Restarts),
        [l] if l.starts_with(&format!("while [ $n -lt 90 ] || [ -e {HOLD_FILE} ]; do")) => {
            Ok(Petter::Holds)
        }
        [l] => Err(format!("the petter's loop is neither form we know: {l}")),
        other => Err(format!(
            "an init has one petter loop of 90 beats, this one has {}",
            other.len()
        )),
    }
}

/// What the image must declare for its init: the window (90 beats of 2 s, or the petter line's own) and, for a
/// holding init, the hold.
pub fn declared_for(petter: &Petter) -> (u64, Option<String>) {
    (
        match petter {
            Petter::Leased(line) => line.limits.window_s(),
            Petter::Restarts | Petter::Holds => 90 * 2,
        },
        match petter {
            Petter::Holds => Some(hold_script()),
            Petter::Restarts | Petter::Leased(_) => None,
        },
    )
}

/// Whether device.toml's `[install]` keeps, for the image named, the lease its petter line reads
/// (`[install.lease.IMAGE]`): the same file, the same hard limit, each write short of the furthest deadline the
/// petter takes, and the root mounted where the petter enters it. What the plan itself must hold (reach past two
/// periods, the waits within the hard limit) is osfact's own check of the lease (lab-tools osfact/src/lease.rs),
/// and that IMAGE is an `[images.NAME]` is lpoco-lab's (`manifest check`): neither is repeated here.
pub fn lease_agrees(line: &Line, image: &str, install: &toml::Table) -> Result<(), String> {
    let table = format!("[install.lease.{image}]");
    let leases = install.get("lease");
    if leases
        .and_then(|l| l.get("path"))
        .is_some_and(|p| p.is_str())
    {
        return Err(format!(
            "[install.lease] holds a lease's own keys: since lpoco-lab 0.60.0 it is keyed by image, {table}"
        ));
    }
    let lease = leases
        .and_then(|l| l.get(image))
        .and_then(|l| l.as_table())
        .ok_or(format!(
            "{table} is not declared: nothing renews the lease this init reads"
        ))?;
    let text = |key: &str| lease.get(key).and_then(|v| v.as_str());
    let seconds = |key: &str| {
        lease
            .get(key)
            .and_then(|v| v.as_integer())
            .and_then(|n| u64::try_from(n).ok())
            .ok_or(format!("{table} {key} is not a count of seconds"))
    };
    if text("path") != Some(line.lease.as_str()) {
        return Err(format!(
            "{table} path is {:?}, the petter reads {}",
            text("path"),
            line.lease
        ));
    }
    let (hard, reach) = (seconds("hard_limit")?, seconds("reach")?);
    if hard != line.limits.hard_s() {
        return Err(format!(
            "{table} hard_limit is {hard} s, the petter's is {} s",
            line.limits.hard_s()
        ));
    }
    if reach >= line.limits.lease_ahead_s() {
        return Err(format!(
            "[install.lease] reach {reach} s is not short of the {} s the petter takes: every write would be refused",
            line.limits.lease_ahead_s()
        ));
    }
    if line.watchdog != walleye_petter::cli::WATCHDOG || line.beat_s != 2 {
        return Err(format!(
            "the petter's line names a watchdog ({}) or a beat ({} s) of its own: the image's is the SoC watchdog, petted every 2 s",
            line.watchdog, line.beat_s
        ));
    }
    let root = install
        .get("root")
        .and_then(|r| r.get("path"))
        .and_then(|p| p.as_str());
    if root != line.root.as_deref() {
        return Err(format!(
            "[install.root] path is {root:?}, the petter enters {:?}",
            line.root
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo(path: &str) -> String {
        let p = format!("{}/../../{path}", env!("CARGO_MANIFEST_DIR"));
        std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p}: {e}"))
    }

    fn images() -> toml::Table {
        let t: toml::Table = repo("device.toml").parse().expect("device.toml parses");
        t["images"].as_table().expect("[images]").clone()
    }

    /// The two forms, from the inits themselves (build/initramfs-mainline/init-wdt1 line 50, build/initramfs-slpi/init line 32).
    #[test]
    fn the_petter_is_read_from_the_inits_own_loop() {
        assert_eq!(
            petter_of(&repo("build/initramfs-mainline/init-wdt1")),
            Ok(Petter::Holds)
        );
        assert_eq!(
            petter_of(&repo("build/initramfs-slpi/init")),
            Ok(Petter::Restarts)
        );
        assert_eq!(
            petter_of(&repo("build/initramfs-osfact-display/init")),
            Ok(Petter::Restarts)
        );
        assert!(petter_of("while [ $n -lt 90 ] || true; do sleep 2; done").is_err());
        assert!(petter_of("no loop here").is_err());
    }

    #[test]
    fn every_image_declares_the_window_and_the_hold_its_init_has() {
        let images = images();
        for (image, init) in INITS {
            let (window, hold) = declared_for(&petter_of(&repo(init)).unwrap());
            let row = images[*image].as_table().unwrap();
            assert_eq!(
                row.get("self_reboot_window").and_then(|v| v.as_integer()),
                Some(window as i64),
                "[images.{image}] self_reboot_window: its init is {init}"
            );
            assert_eq!(
                row.get("self_reboot_hold")
                    .and_then(|v| v.as_str())
                    .map(String::from),
                hold,
                "[images.{image}] self_reboot_hold: its init is {init}"
            );
        }
    }

    /// A window (or a hold) on an image this table does not name is a claim nothing reads from an init.
    #[test]
    fn no_image_declares_a_window_without_naming_its_init_here() {
        for (name, row) in images() {
            let declares =
                row.get("self_reboot_window").is_some() || row.get("self_reboot_hold").is_some();
            assert!(
                !declares || INITS.iter().any(|(i, _)| *i == name),
                "[images.{name}] declares its own reboot: name its init in reboot_hold::INITS"
            );
        }
    }

    const LEASE_INIT: &str = "build/initramfs-osfact-lease/init";
    /// The image the lease's plan was packed for (research/walleye-bootimage/2026-12-04-proven-4-lease).
    const LEASE_IMAGE: &str = "proven-4-lease";

    fn install() -> toml::Table {
        let t: toml::Table = repo("device.toml").parse().expect("device.toml parses");
        t["install"].as_table().expect("[install]").clone()
    }

    fn lease_line_of_the_image() -> Line {
        match petter_of(&repo(LEASE_INIT)) {
            Ok(Petter::Leased(line)) => line,
            other => panic!("{LEASE_INIT}: {other:?}"),
        }
    }

    /// The lease init's petter is its one petter line, with the bounds the image was built with (the line itself,
    /// build/initramfs-osfact-lease/init; device.toml [images.proven-4-lease] says the same in words).
    #[test]
    fn the_lease_inits_petter_is_asked_of_the_petter() {
        let line = lease_line_of_the_image();
        assert_eq!(
            (
                line.limits.window_s(),
                line.limits.hard_s(),
                line.limits.lease_ahead_s()
            ),
            (180, 900, 120)
        );
        assert_eq!(declared_for(&Petter::Leased(line)), (180, None));
        // a line the petter would refuse, a second petter line, and a line beside the old loop are refused
        let init = repo(LEASE_INIT);
        assert!(petter_of(&init.replace("--lease-ahead 120", "")).is_err());
        assert!(petter_of(&init.replace("--root /mm", "--rot /mm")).is_err());
        assert!(petter_of(&format!("{init}\n/bin/walleye-petter --window 1 &\n")).is_err());
        assert!(petter_of(&format!(
            "{init}\nwhile [ $n -lt 90 ]; do echo; sleep 2; done\n"
        ))
        .is_err());
    }

    /// The lease init is the composed images' init with its petter changed and nothing else: the two comment lines
    /// that describe the petter and its block (decision
    /// 2026-12-04-walleye-the-lease-is-an-uptime-deadline-read-by-a-petter-that-enters-the-root: the next composed
    /// image's init starts the petter in place of the subshell).
    #[test]
    fn the_lease_init_is_the_composed_init_but_for_its_petter() {
        let composed = repo("build/initramfs-osfact-display/init");
        let composed: Vec<&str> = composed.lines().collect();
        let lease = repo(LEASE_INIT);
        let lease: Vec<&str> = lease.lines().collect();
        let header = composed
            .iter()
            .position(|l| l.starts_with("# The SoC watchdog is opened"))
            .expect("the composed init's header line on the petter");
        let block = composed
            .iter()
            .position(|l| l.starts_with("# the petter"))
            .expect("the composed init's petter block");
        let block_end = block
            + composed[block..]
                .iter()
                .position(|l| *l == ") &")
                .expect("the block's end")
            + 1;
        // line for line: the same header line reworded, the block's place taken by a comment and the petter's line
        assert_eq!(lease[..header], composed[..header]);
        assert!(lease[header].starts_with("# The SoC watchdog is opened"));
        assert_eq!(lease[header + 1..block], composed[header + 1..block]);
        assert!(lease[block].starts_with("# the petter"));
        assert!(lease[block + 1].starts_with(&format!("( {PETTER}")));
        assert_eq!(lease[block + 2..], composed[block_end..]);
    }

    /// The reviewer's cases (programmer review of builder/lease-image, 2026-12-04): a petter line that is not the
    /// one form, or that moved, is refused - each passed the first cut of these tests.
    #[test]
    fn a_petter_line_of_another_form_or_place_is_refused() {
        let init = repo(LEASE_INIT);
        let line = init
            .lines()
            .find(|l| l.starts_with(&format!("( {PETTER}")))
            .unwrap();
        for other in [
            line.trim_end_matches(" &").to_string(), // not in the background: PID 1 would wait on it
            line.replace("reboot -f; ", ""),
            line.replace("--root /mm", "--root /mm extra 2>/dev/null"),
            line.replace("--root /mm", "--root \"/mm\""),
            line.replace("( /bin", "true # ( /bin"),
        ] {
            assert!(
                petter_of(&init.replace(line, &other)).is_err(),
                "passed: {other}"
            );
        }
        for own in ["--beat 600", "--watchdog /dev/null"] {
            let with = init.replace("--root /mm", &format!("--root /mm {own}"));
            let Ok(Petter::Leased(l)) = petter_of(&with) else {
                panic!("{own}: not read")
            };
            let refused = lease_agrees(&l, LEASE_IMAGE, &install()).expect_err(own);
            assert!(refused.contains("a watchdog"), "{own}: {refused}");
        }
    }

    /// The plan of the lease's run carries its image's declared lease, key for key
    /// (research/walleye-bootimage/2026-12-04-proven-4-lease/install-lease.toml is the pack's plan, edited; a
    /// plan is one image's, so its table stays `[install.lease]`: `image-install schema --kind install`).
    #[test]
    fn the_runs_plan_carries_the_declared_lease() {
        let plan: toml::Table =
            repo("research/walleye-bootimage/2026-12-04-proven-4-lease/install-lease.toml")
                .parse()
                .expect("the plan parses");
        assert_eq!(plan["install"]["lease"], install()["lease"][LEASE_IMAGE]);
    }

    /// A lease is declared for exactly the images whose init has the petter line (INITS above), and each agrees
    /// with its own init's line: an image whose init reads no lease has no table, so its plan carries none
    /// (decision 2026-12-04-a-boot-lease-is-one-image-s-install-lease-image, docs).
    #[test]
    fn a_lease_is_declared_for_each_image_whose_init_reads_one_and_no_other() {
        let install = install();
        let declared: std::collections::BTreeSet<&str> = install
            .get("lease")
            .and_then(|l| l.as_table())
            .expect("[install.lease] is a table of images")
            .keys()
            .map(String::as_str)
            .collect();
        let mut reading = std::collections::BTreeSet::new();
        for (image, init) in INITS {
            match petter_of(&repo(init)) {
                Ok(Petter::Leased(line)) => {
                    assert_eq!(lease_agrees(&line, image, &install), Ok(()), "{image}");
                    reading.insert(*image);
                }
                Ok(Petter::Restarts | Petter::Holds) => {}
                Err(e) => panic!("{image}: {init}: {e}"),
            }
        }
        assert_eq!(declared, reading);
        assert!(reading.contains(LEASE_IMAGE));
        assert!(INITS.contains(&(LEASE_IMAGE, LEASE_INIT)));
    }

    /// device.toml's [install] keeps the lease this image's petter reads, and each way it could stop doing so is
    /// refused (the keys are InstallLease's, asked of the pinned image-install: `schema --kind install`).
    #[test]
    fn the_declared_lease_is_the_one_the_image_reads() {
        let line = lease_line_of_the_image();
        let install = install();
        assert_eq!(lease_agrees(&line, LEASE_IMAGE, &install), Ok(()));
        let with = |table: &[&str], key: &str, value: toml::Value| {
            let mut i = install.clone();
            let mut t = &mut i;
            for name in table {
                t = t[*name].as_table_mut().unwrap();
            }
            t.insert(key.into(), value);
            lease_agrees(&line, LEASE_IMAGE, &i).unwrap_err()
        };
        let lease = ["lease", LEASE_IMAGE];
        assert!(with(&lease, "path", "/tmp/lease".into()).contains("the petter reads"));
        assert!(with(&lease, "hard_limit", 1800.into()).contains("the petter's is 900"));
        assert!(with(&lease, "reach", 120.into()).contains("not short of the 120 s"));
        assert!(with(&["root"], "path", "/root".into()).contains("the petter enters"));
        let mut none = install.clone();
        none["lease"].as_table_mut().unwrap().remove(LEASE_IMAGE);
        assert!(lease_agrees(&line, LEASE_IMAGE, &none)
            .unwrap_err()
            .contains("[install.lease.proven-4-lease] is not declared"));
        // the form before lpoco-lab 0.60.0 (this file at d1f5fc95: [install.lease] with the lease's own keys)
        let mut flat = install.clone();
        let own = install["lease"][LEASE_IMAGE].clone();
        flat.insert("lease".into(), own);
        assert!(lease_agrees(&line, LEASE_IMAGE, &flat)
            .unwrap_err()
            .contains("keyed by image"));
    }
}
