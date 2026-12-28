//! What the host can say of the packed root: it is its composition (`osfact verify`), and in an arm64 chroot of it
//! the layer's other package installs, every declared package is installed, `sshd -T` offers no password and the
//! timers osfact keeps off are masked. What it cannot say: that the root boots or a service starts (the phone's run).

use crate::facts::Facts;
use crate::hour::Unit;
use crate::inputs::Tools;
use crate::layer::Debs;
use crate::pack::Packed;
use crate::run;
use crate::work::Work;
use serde::Deserialize;
use std::process::Command;

/// What `sshd -T` must say (walleye's Alpine root's 50-key-only.conf, parts/lab/usb-access.toml).
const SSHD_SAYS: [&str; 2] = [
    "passwordauthentication no",
    "kbdinteractiveauthentication no",
];

/// The part of `osfact compose --format json` read here (schema/composition.schema.json).
#[derive(Deserialize)]
struct Composed {
    #[serde(default)]
    services_off: Vec<String>,
    /// the health checks the composed parts declare
    health: Vec<String>,
    files: Vec<Placed>,
}

#[derive(Deserialize)]
struct Placed {
    path: String,
}

/// Folders only OpenRC reads: a part that writes one is not base-neutral (decision
/// 2026-12-02-walleye-debian-beside-alpine-first-on-a-measure). osfact does not say yet which program reads each
/// file (docs item osfact-check-sees-a-distribution-gap), so the two are named here.
const OPENRC_ONLY: [&str; 2] = ["etc/conf.d/", "etc/runlevels/"];

/// What was read, kept beside the images.
pub struct Proof {
    pub text: String,
    /// what the composition keeps off, read again at the hour
    pub off: Vec<Unit>,
}

pub fn of_the_root(
    facts: &Facts,
    packed: &Packed,
    debs: &Debs,
    tools: &Tools,
    work: &Work,
) -> Result<Proof, String> {
    let root = packed.dir.join("root.tar.gz");
    let verify_log = work.path("verify.log");
    run::logged(
        composition_command(facts, tools, "verify")
            .arg("--root")
            .arg(&root),
        &verify_log,
    )?;
    let verified = std::fs::read_to_string(&verify_log).map_err(|e| e.to_string())?;
    let composed =
        run::answer(composition_command(facts, tools, "compose").args(["--format", "json"]))?;
    let off: Composed =
        serde_json::from_str(&composed).map_err(|e| format!("osfact compose: {e}"))?;
    if off.services_off.is_empty() {
        return Err("the composition keeps nothing off: the timers are not masked".into());
    }
    let kept_off = off
        .services_off
        .iter()
        .map(|name| Unit::parse(name))
        .collect::<Result<Vec<_>, _>>()?;
    if let Some(file) = off
        .files
        .iter()
        .find(|f| OPENRC_ONLY.iter().any(|d| f.path.starts_with(d)))
    {
        return Err(format!(
            "a part writes {}, which only OpenRC reads",
            file.path
        ));
    }
    let script = work.dir("chroot-script")?;
    for (name, text) in [
        ("enter.sh", include_str!("enter.sh")),
        ("in-root.sh", include_str!("in-root.sh")),
    ] {
        std::fs::write(script.join(name), text).map_err(|e| e.to_string())?;
    }
    let read = run::answer(
        Command::new("unshare")
            .args([
                "--user",
                "--map-auto",
                "--map-root-user",
                "--mount",
                "--pid",
                "--fork",
                "sh",
            ])
            .arg(script.join("enter.sh"))
            .arg(work.path("chroot"))
            .arg(packed.dir.join("work/emulator/usr/bin/qemu-aarch64"))
            .arg(&root)
            .arg(&debs.bootimg)
            .args(&off.services_off),
    )?;
    let names: Vec<&str> = facts.packages.iter().map(|p| p.name.as_str()).collect();
    let bootimg = facts.bootimg_package();
    let mut installed = names.clone();
    installed.push(&bootimg);
    judged(&read, &installed, &off.services_off)?;
    renews_its_own_lease(&read, &facts.lease)?;
    bounds_its_shutdown(&read, &off.health)?;
    ships_no_board_2(&read, BUILT_FROM_THE_PHONE)?;
    println!(
        "root: its composition by osfact verify; in an arm64 chroot the boot image package installs, {} files' packages installed, sshd -T offers no password, {} timers masked",
        names.len(),
        off.services_off.len()
    );
    Ok(Proof {
        text: format!("== osfact verify\n{verified}{read}"),
        off: kept_off,
    })
}

/// `osfact VERB` on this device, distribution and commons.
fn composition_command(facts: &Facts, tools: &Tools, verb: &str) -> Command {
    let mut command = Command::new(&tools.osfact);
    command
        .arg(verb)
        .arg("--device")
        .arg(&facts.device)
        .arg("--distro")
        .arg(tools.distribution())
        .arg("--commons")
        .arg(&tools.lab_tools)
        .args(["--image", &facts.image]);
    command
}

/// The lines under `== name` of what in-root.sh printed.
fn section<'a>(read: &'a str, name: &str) -> Result<Vec<&'a str>, String> {
    let head = format!("== {name}");
    let mut lines = read.lines().skip_while(|l| *l != head);
    lines
        .next()
        .ok_or_else(|| format!("the chroot said no `{head}`"))?;
    Ok(lines.take_while(|l| !l.starts_with("== ")).collect())
}

/// Every package named is installed (the second package's included), dpkg has nothing to say, sshd offers no
/// password, and each unit of `off` is masked.
fn judged(read: &str, names: &[&str], off: &[String]) -> Result<(), String> {
    section(read, "end")?;
    let audit = section(read, "audit")?;
    if !audit.is_empty() {
        return Err(format!("dpkg --audit says: {}", audit.join(" / ")));
    }
    let packages = section(read, "packages")?;
    let installed = |name: &str| {
        packages.iter().any(|line| {
            let mut words = line.split_whitespace();
            words.next() == Some(name) && words.next_back() == Some("installed")
        })
    };
    if let Some(name) = names.iter().find(|n| !installed(n)) {
        return Err(format!("{name} is not installed in the chroot"));
    }
    // the packed root has no host keys (they are random per build) and the unit that makes them at the first start
    let keys = section(read, "host-keys")?;
    if let Some(key) = keys.iter().find(|k| k.starts_with("ssh_host_")) {
        return Err(format!("the packed root has a host key: {key}"));
    }
    let keygen = section(read, "keygen-unit")?;
    let enabled = |line: &&str| {
        let mut words = line.split_whitespace();
        words.next() == Some("sshd-keygen.service") && words.next() == Some("enabled")
    };
    if !keygen.iter().any(enabled) {
        return Err(format!(
            "sshd-keygen.service is not there and enabled: {keygen:?}"
        ));
    }
    let sshd = section(read, "sshd")?;
    if let Some(say) = SSHD_SAYS.iter().find(|say| !sshd.contains(say)) {
        return Err(format!("sshd -T does not say {say}"));
    }
    let units = section(read, "units")?;
    if units.len() != off.len() {
        return Err(format!(
            "systemctl answered {} states for {} units",
            units.len(),
            off.len()
        ));
    }
    if let Some((unit, state)) = off.iter().zip(&units).find(|(_, s)| **s != "masked") {
        return Err(format!("{unit} is {state}, not masked"));
    }
    Ok(())
}

/// The only `board-2.bin` a root may hold: one built from the phone's own `bdwlan.bin`, as (its path from the root,
/// where and how it is built). None is built.
const BUILT_FROM_THE_PHONE: &[(&str, &str)] = &[];

/// ath10k takes a `board-2.bin` before the `board.bin` beside it, and Debian's firmware-atheros ships a generic one
/// for the Pixel 2's Wi-Fi chip: it would stand in place of the phone's own calibration.
fn ships_no_board_2(read: &str, built: &[(&str, &str)]) -> Result<(), String> {
    section(read, "end")?;
    let is_built = |path: &str| {
        built
            .iter()
            .any(|(file, source)| *file == path && !source.is_empty())
    };
    let others: Vec<&str> = section(read, "wcn3990-board")?
        .into_iter()
        .filter(|path| !is_built(path))
        .collect();
    if others.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "the root holds board data ath10k would take instead of the phone's, not built from its bdwlan.bin: {}",
            others.join(" ")
        ))
    }
}

/// The health check of a part that bounds a hung shutdown (lab-tools shutdown-ends/sysrq).
const SHUTDOWN_BOUND: &str = "shutdown-bound";

/// Where the composition declares that check, the root's own run of it, in the chroot, says it passes.
fn bounds_its_shutdown(read: &str, declared: &[String]) -> Result<(), String> {
    if !declared.iter().any(|name| name == SHUTDOWN_BOUND) {
        return Ok(());
    }
    let said = section(read, SHUTDOWN_BOUND)?;
    let says = |word: &str| {
        let line = format!("{word} {SHUTDOWN_BOUND} ");
        said.iter().any(|said| said.starts_with(&line))
    };
    if says("pass") && !says("fail") {
        Ok(())
    } else {
        Err(format!(
            "the root's check {SHUTDOWN_BOUND} does not pass: {said:?}"
        ))
    }
}

/// A root that writes its own lease names the file the petter's line reads, and the writer's timer is on.
fn renews_its_own_lease(read: &str, lease: &str) -> Result<(), String> {
    let said = section(read, "own-lease")?;
    let line = format!("LEASE={lease}");
    if !said.contains(&line.as_str()) {
        return Err(format!(
            "the root's up.env does not say {line}, the file the petter's line reads: {said:?}"
        ));
    }
    // up.env without a WELL= line writes no lease (lab-tools health/src/up.rs)
    if !said.iter().any(|l| l.starts_with("WELL=")) {
        return Err(format!("the root's up.env names no WELL=: {said:?}"));
    }
    match said.last() {
        Some(&"enabled") => Ok(()),
        other => Err(format!("lpoco-up.timer is not enabled: {other:?}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What in-root.sh printed in an arm64 chroot of the packed root on the lab host, 2026-12-24 (the packages and
    /// sshd's lines cut to the ones judged, nothing else changed).
    const READ: &str = include_str!("../tests/fixtures/chroot-read.txt");

    const NAMES: [&str; 3] = ["linux-google-walleye", "neard", "google-walleye-bootimg"];

    fn off() -> Vec<String> {
        [
            "apt-daily.timer",
            "apt-daily-upgrade.timer",
            "fstrim.timer",
            "e2scrub_all.timer",
            "dpkg-db-backup.timer",
            "systemd-networkd-wait-online.service",
        ]
        .map(String::from)
        .into()
    }

    #[test]
    fn the_captured_root_passes() {
        judged(READ, &NAMES, &off()).unwrap();
    }

    #[test]
    fn each_claim_fails_when_the_root_says_otherwise() {
        let refused = |from: &str, to: &str| {
            assert!(READ.contains(from), "{from:?} is not in the capture");
            judged(&READ.replacen(from, to, 1), &NAMES, &off()).unwrap_err()
        };
        assert!(
            refused("passwordauthentication no", "passwordauthentication yes")
                .contains("passwordauthentication")
        );
        assert!(refused("masked\n", "enabled\n").contains("apt-daily.timer is enabled"));
        assert!(
            refused("neard 0.20-3 installed", "neard 0.20-3 half-configured").contains("neard")
        );
        assert!(refused("== audit\n", "== audit\nneard is broken\n").contains("audit"));
        assert!(refused("moduli\n", "ssh_host_rsa_key\n").contains("host key"));
        assert!(
            refused("sshd-keygen.service enabled", "sshd-keygen.service masked")
                .contains("sshd-keygen")
        );
        assert!(refused("== end", "").contains("end"));
        assert!(judged(READ, &NAMES, &off()[..2])
            .unwrap_err()
            .contains("states"));
    }

    /// The `own-lease` part of what in-root.sh printed of debian-6's root (tests/fixtures/SOURCES.md).
    const OWN_LEASE: &str = include_str!("../tests/fixtures/own-lease-read.txt");

    #[test]
    fn the_captured_root_writes_the_petters_lease() {
        renews_its_own_lease(OWN_LEASE, "/run/walleye/lease").unwrap();
    }

    /// The `shutdown-bound` part of what in-root.sh printed of debian-7's root (tests/fixtures/SOURCES.md).
    const BOUND: &str = include_str!("../tests/fixtures/shutdown-bound-read.txt");

    #[test]
    fn a_composition_that_bounds_its_shutdown_wants_the_roots_own_pass() {
        let declared = ["shutdown-bound".to_string()];
        bounds_its_shutdown(BOUND, &declared).unwrap();
        let fails = BOUND.replacen("pass shutdown-bound ", "fail shutdown-bound ", 1);
        assert!(bounds_its_shutdown(&fails, &declared)
            .unwrap_err()
            .contains("fail shutdown-bound"));
        // a check that exits non-zero after its pass says both
        let both = BOUND.replacen(
            "pass shutdown-bound ",
            "fail shutdown-bound x\npass shutdown-bound ",
            1,
        );
        assert!(bounds_its_shutdown(&both, &declared).is_err());
        assert!(bounds_its_shutdown("== shutdown-bound\n== end\n", &declared).is_err());
        assert!(bounds_its_shutdown("== end\n", &declared).is_err());
        bounds_its_shutdown("== shutdown-bound\n== end\n", &[]).unwrap();
    }

    /// The `wcn3990-board` part of in-root.sh on a root with Debian's firmware-atheros (tests/fixtures/SOURCES.md).
    const BOARD: &str = include_str!("../tests/fixtures/wcn3990-board-read.txt");

    #[test]
    fn a_root_with_a_board_2_not_built_from_the_phone_is_refused() {
        let debians = "usr/lib/firmware/ath10k/WCN3990/hw1.0/board-2.bin";
        let ours = "usr/lib/firmware/updates/ath10k/WCN3990/hw1.0/board-2.bin";
        let refused = ships_no_board_2(BOARD, &[]).unwrap_err();
        assert!(
            refused.contains(debians) && refused.contains(ours),
            "{refused}"
        );
        let refused = ships_no_board_2(BOARD, &[(ours, "a test's builder")]).unwrap_err();
        assert!(
            refused.contains(debians) && !refused.contains(ours),
            "{refused}"
        );
        // a row that writes no source allows nothing
        assert!(ships_no_board_2(BOARD, &[(debians, ""), (ours, "a test's builder")]).is_err());
        ships_no_board_2(
            BOARD,
            &[(debians, "a test's builder"), (ours, "a test's builder")],
        )
        .unwrap();
        ships_no_board_2("== wcn3990-board\n== end\n", &[]).unwrap();
        // a root read that said nothing of it is not a pass
        assert!(ships_no_board_2("== end\n", &[]).is_err());
        assert!(ships_no_board_2("== wcn3990-board\n", &[]).is_err());
    }

    #[test]
    fn a_root_writing_another_file_or_with_its_timer_off_is_refused() {
        assert!(renews_its_own_lease(OWN_LEASE, "/run/lpoco/lease")
            .unwrap_err()
            .contains("up.env"));
        let unsaid = OWN_LEASE.replacen("\nWELL=", "\n# WELL=", 1);
        assert!(renews_its_own_lease(&unsaid, "/run/walleye/lease")
            .unwrap_err()
            .contains("WELL="));
        let off = OWN_LEASE.replacen("\nenabled\n", "\ndisabled\n", 1);
        assert!(renews_its_own_lease(&off, "/run/walleye/lease")
            .unwrap_err()
            .contains("not enabled"));
    }
}
