//! The image that enters its root on a partition by itself (lpoco-bringup `[boot.root]`): the proven kernel, dtb
//! and root, the ramdisk's init made from the manifest with `[boot.root]` and the programs it starts, and the plan
//! that writes that image and the root and nothing else. Its values are [procedures.walleye-debian-root]
//! `self_start_*`; no other phone's are read here.

use crate::facts::{Facts, DISPLAY_LOAD, PETTER};
use crate::inputs::ItsTools;
use crate::ramdisk::{falls_back_to_the_bootloader, with_programs, Init};
use crate::sum::Sum;
use serde_json::{json, Value};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

/// The finder and the word's program, where `lpoco-bringup`'s init calls them (bringup root.rs, start.rs).
const FINDER: &str = "bin/lpoco-root-finder";
pub const RESTART2: &str = "bin/restart2";

/// The declaration and the programs the init that starts by itself is made of.
pub fn init(facts: &Facts, tools: &ItsTools) -> Result<Init, String> {
    let text = std::fs::read_to_string(&facts.device)
        .map_err(|e| format!("{}: {e}", facts.device.display()))?;
    Ok(Init {
        declaration: declaration(&text, facts)?,
        programs: vec![
            (tools.petter.clone(), "bin/lpoco-lease-petter"),
            (tools.finder.clone(), FINDER),
            (tools.restart2.clone(), RESTART2),
        ],
    })
}

/// device.toml with `[boot.root]`, the gadget's shell closed, the fall-back the word `bootloader` and the two
/// programs started. Written nowhere else: every other init made from the manifest keeps its own.
pub fn declaration(manifest: &str, facts: &Facts) -> Result<String, String> {
    let itself = &facts.itself;
    let mut table: toml::Table = manifest.parse().map_err(|e| format!("device.toml: {e}"))?;
    falls_back_to_the_bootloader(&mut table)?;
    let boot = table
        .get_mut("boot")
        .and_then(toml::Value::as_table_mut)
        .ok_or("device.toml has no [boot]")?;
    let mut root = toml::Table::new();
    for (key, value) in [
        ("partlabel", &itself.partition),
        ("ext4_label", &itself.label),
        ("path", &facts.root_path),
        ("command", &itself.command),
    ] {
        root.insert(key.into(), value.clone().into());
    }
    for (key, value) in [("listen_wait", itself.listen_wait), ("port", itself.port)] {
        let value = i64::try_from(value).map_err(|_| format!("self_start_{key}: too large"))?;
        root.insert(key.into(), value.into());
    }
    boot.insert("root".into(), root.into());
    boot.get_mut("gadget")
        .and_then(toml::Value::as_table_mut)
        .ok_or("device.toml has no [boot.gadget]")?
        .insert("shell".into(), false.into());
    with_programs(&mut table, &facts.petter_line(), DISPLAY_LOAD, PETTER)?;
    toml::to_string(&table).map_err(|e| format!("device.toml: {e}"))
}

/// The init inside a kept pack's boot.img is made of the `[boot]` of the pack's device.toml: it is what this lab's
/// device.toml declares for the image that starts by itself now, so what goes to the slot enters what the lab
/// declares.
pub fn starts_as_declared(pack: &Path, manifest: &str, facts: &Facts) -> Result<(), String> {
    let own = pack.join("device.toml");
    let table = |text: &str, what: &dyn std::fmt::Display| {
        text.parse::<toml::Table>()
            .map_err(|e| format!("{what}: {e}"))
    };
    let kept = std::fs::read_to_string(&own).map_err(|e| format!("{}: {e}", own.display()))?;
    let kept = table(&kept, &own.display())?;
    let made = table(
        &declaration(manifest, facts)?,
        &"the declaration of this lab's device.toml",
    )?;
    if kept.get("boot") != made.get("boot") {
        return Err(format!(
            "{}'s [boot], of which its boot.img was made, is not what this lab's device.toml declares: make the pack again",
            own.display()
        ));
    }
    Ok(())
}

/// The declaration image-install plans the write from: the manifest's write steps alone - no activation, no
/// start - with the slot they mean to write and the one never written, the way Android is reached and the fastboot
/// reboot that ends a run that failed.
pub fn plan_declaration(manifest: &str) -> Result<String, String> {
    let whole: toml::Table = manifest.parse().map_err(|e| format!("device.toml: {e}"))?;
    let part = |path: &[&str]| -> Result<toml::Value, String> {
        let mut at = whole.get(path[0]);
        for key in &path[1..] {
            at = at.and_then(|v| v.get(key));
        }
        at.cloned()
            .ok_or_else(|| format!("device.toml has no [{}]", path.join(".")))
    };
    let writes: Vec<toml::Value> = part(&["install", "step"])?
        .as_array()
        .ok_or("[[install.step]] is no list")?
        .iter()
        .filter(|step| step.get("write").is_some())
        .cloned()
        .collect();
    let mut install = toml::Table::new();
    install.insert("after".into(), "stay".into());
    install.insert("target_slot".into(), part(&["install", "target_slot"])?);
    install.insert("step".into(), writes.into());
    install.insert("android".into(), part(&["install", "android"])?);
    install.insert("from_android".into(), part(&["install", "from_android"])?);
    let mut back = toml::Table::new();
    back.insert("back_on".into(), part(&["install", "way_back", "back_on"])?);
    install.insert("way_back".into(), back.into());
    // the writes ask the bootloader the battery first, and hold the device's floor to its answer
    install.insert("battery".into(), part(&["install", "battery"])?);
    let mut health = toml::Table::new();
    health.insert(
        "battery_floor_mv".into(),
        part(&["health", "battery_floor_mv"])?,
    );
    let mut boot = toml::Table::new();
    boot.insert("back_wait".into(), part(&["boot", "back_wait"])?);
    let mut plan = toml::Table::new();
    plan.insert("device".into(), part(&["device"])?);
    plan.insert("boot".into(), boot.into());
    plan.insert("install".into(), install.into());
    plan.insert("health".into(), health.into());
    let one = |key: &str, value| toml::Value::from(toml::Table::from_iter([(key.into(), value)]));
    let kept = part(&["procedures", "promote", "kept_slot"])?;
    plan.insert("procedures".into(), one("promote", one("kept_slot", kept)));
    toml::to_string(&plan).map_err(|e| format!("the plan's declaration: {e}"))
}

/// The files of the proven image's folder the write takes unchanged.
pub struct ProvenRoot {
    pub folder: PathBuf,
}

/// The root beside `[images.IMAGE]`'s boot file, held to its declared sum and to the label the finder asks.
pub fn proven_root(facts: &Facts) -> Result<ProvenRoot, String> {
    let (boot, sum) = facts.itself.proven.as_ref().map_err(Clone::clone)?;
    let folder = boot
        .parent()
        .ok_or_else(|| format!("{} has no folder", boot.display()))?;
    let rootfs = folder.join("rootfs.img");
    sum.holds(&rootfs)?;
    let label = ext4_label(&rootfs)?;
    if label != facts.itself.label {
        return Err(format!(
            "{} is labelled {label:?}, not self_start_label {:?}: the finder would enter nothing",
            rootfs.display(),
            facts.itself.label
        ));
    }
    Ok(ProvenRoot {
        folder: folder.to_path_buf(),
    })
}

/// The volume label of the ext file system at the start of `image`. The superblock starts at byte 1024, its magic
/// 0xEF53 at 0x38 and the 16-byte volume name at 0x78 (Linux Documentation/filesystems/ext4/globals.rst, super.rst).
pub fn ext4_label(image: &Path) -> Result<String, String> {
    let said = |e: std::io::Error| format!("{}: {e}", image.display());
    let mut file = std::fs::File::open(image).map_err(said)?;
    file.seek(SeekFrom::Start(1024)).map_err(said)?;
    let mut superblock = [0u8; 1024];
    file.read_exact(&mut superblock).map_err(said)?;
    if superblock[0x38..0x3a] != 0xEF53u16.to_le_bytes() {
        return Err(format!("{} holds no ext file system", image.display()));
    }
    let name = &superblock[0x78..0x88];
    let end = name.iter().position(|b| *b == 0).unwrap_or(name.len());
    String::from_utf8(name[..end].to_vec())
        .map_err(|e| format!("{}: the label: {e}", image.display()))
}

/// The proven image set with its boot file replaced by `boot`'s and named as the image that starts by itself.
pub fn image_set(proven: &str, image: &str, boot: &Path, sum: &Sum) -> Result<String, String> {
    let size = std::fs::metadata(boot)
        .map_err(|e| format!("{}: {e}", boot.display()))?
        .len();
    let mut set: Value =
        serde_json::from_str(proven).map_err(|e| format!("image-set.json: {e}"))?;
    set["image"] = json!(format!("{image}-self-start"));
    let files = set["files"]
        .as_array_mut()
        .ok_or("image-set.json lists no files")?;
    let entry = files
        .iter_mut()
        .find(|f| f["name"] == "boot")
        .ok_or("image-set.json lists no boot")?;
    entry["size"] = json!(size);
    entry["sha256"] = json!(sum.to_string());
    serde_json::to_string_pretty(&set)
        .map(|text| text + "\n")
        .map_err(|e| format!("image-set.json: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lab's own manifest and the facts read of it.
    fn declared() -> (String, Facts) {
        let at = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../device.toml");
        let text = std::fs::read_to_string(at).unwrap();
        let facts = Facts::of(Path::new("/lab/device.toml"), &text).unwrap();
        (text, facts)
    }

    #[test]
    fn the_plan_writes_the_root_and_the_boot_of_the_other_slot_and_nothing_else() {
        let (text, _) = declared();
        let plan: toml::Table = plan_declaration(&text).unwrap().parse().unwrap();
        let steps = plan["install"]["step"].as_array().unwrap();
        let writes: Vec<(&str, &str)> = steps
            .iter()
            .map(|s| (s["write"].as_str().unwrap(), s["to"].as_str().unwrap()))
            .collect();
        assert_eq!(
            writes,
            [("rootfs", "system_{other}"), ("boot", "boot_{other}")]
        );
        assert!(steps
            .iter()
            .all(|s| s.get("activate").is_none() && s.get("start").is_none()));
        assert_eq!(plan["install"]["after"].as_str(), Some("stay"));
        // the writes ask the battery, and the floor they are held to is the device's one
        let manifest: toml::Table = text.parse().unwrap();
        assert_eq!(plan["install"]["battery"], manifest["install"]["battery"]);
        assert_eq!(
            plan["health"]["battery_floor_mv"],
            manifest["health"]["battery_floor_mv"]
        );
    }

    /// image-install holds the slot rules where the plan names them, and `only_the_two_writes` takes no plan without
    /// both: the plan's declaration says them.
    #[test]
    fn the_plan_is_told_the_slot_it_means_to_write_and_the_one_never_written() {
        let (text, facts) = declared();
        let plan: toml::Table = plan_declaration(&text).unwrap().parse().unwrap();
        let target = plan["install"]["target_slot"].as_str().unwrap();
        let kept = plan["procedures"]["promote"]["kept_slot"].as_str().unwrap();
        assert_eq!((target, kept), ("a", "b"));
        // the slot written is the one the image enters by itself
        assert!(facts.itself.partition.ends_with(&format!("_{target}")));
        for key in ["target_slot", "kept_slot"] {
            let without: String = text
                .lines()
                .filter(|l| !l.starts_with(&format!("{key} = ")))
                .map(|l| format!("{l}\n"))
                .collect();
            let why = plan_declaration(&without).unwrap_err();
            assert!(why.contains(key), "{why}");
        }
    }

    #[test]
    fn the_init_that_starts_by_itself_enters_system_a_and_closes_the_shell() {
        let (text, facts) = declared();
        let out: toml::Table = declaration(&text, &facts).unwrap().parse().unwrap();
        let boot = &out["boot"];
        assert_eq!(boot["fall_back"].as_str(), Some("bootloader"));
        assert_eq!(boot["gadget"]["shell"].as_bool(), Some(false));
        assert_eq!(boot["root"]["partlabel"].as_str(), Some("system_a"));
        assert_eq!(boot["root"]["command"].as_str(), Some("/sbin/init"));
        let run = boot["start"][0]["run"].as_array().unwrap();
        let line: Vec<&str> = run.iter().map(|w| w.as_str().unwrap()).collect();
        let after = |flag: &str| line[line.iter().position(|w| *w == flag).unwrap() + 1];
        assert_eq!(after("--hard-limit"), "none");
        assert_eq!(boot["start"][0]["on_exit"].as_str(), Some("restart"));
        // health/up renews 600 s ahead: the petter refuses a lease past its --lease-ahead
        assert!(after("--lease-ahead").parse::<u64>().unwrap() > 600);
    }

    /// The first 2 KiB of proven/8's rootfs.img (tests/fixtures/SOURCES.md).
    #[test]
    fn the_label_is_read_off_a_captured_superblock() {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/rootfs-head.bin");
        assert_eq!(ext4_label(&fixture).unwrap(), "debian");
    }
}
