//! What device.toml says of walleye's Debian root, parsed once. Every value is in the manifest
//! (`[procedures.walleye-debian-root]` and the tables that own the rest); nothing here names the phone.

use crate::own_root::OwnRoot;
use crate::sum::Sum;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The released lease petter and display-load, where the ramdisk holds them.
pub const PETTER: &str = "/bin/lpoco-lease-petter";
pub const DISPLAY_LOAD: &str = "/bin/display-load";

#[derive(Deserialize)]
struct Manifest {
    boot: Boot,
    layer: Layer,
    package_files: PackageFiles,
    procedures: Procedures,
    install: Install,
}

#[derive(Deserialize)]
struct Boot {
    /// the dtb's path under a kernel build's `dtbs/`
    dtb: String,
}

#[derive(Deserialize)]
struct Layer {
    name: String,
}

#[derive(Deserialize)]
struct PackageFiles {
    dir: String,
    debian: BTreeMap<String, PackageFile>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PackageFile {
    pub file: String,
    pub sha256: Sum,
}

#[derive(Deserialize)]
struct Procedures {
    #[serde(rename = "walleye-debian-root")]
    debian_root: Table,
}

/// A procedure's values are flat (lpoco-manifest), so the URL of a package file is the key `url_NAME`; every other
/// key is one of these.
#[derive(Deserialize)]
struct Table {
    out: String,
    image: String,
    parts_dir: String,
    kernel_sha256: Sum,
    dtb_sha256: Sum,
    kernel_release: String,
    proven_ramdisk_sha256: Sum,
    net: u8,
    source_date_epoch: u64,
    package_version: String,
    petter_url: String,
    petter_sha256: Sum,
    petter_window: u64,
    petter_lease_ahead: u64,
    /// the lease file the petter reads, which the root writes itself (parts/up.toml)
    lease: String,
    /// how far ahead of its uptime the root writes that lease (health/up)
    lease_reach: u64,
    /// the word's program: the petter falls back by it
    restart2_url: String,
    restart2_sha256: Sum,
    watchdog: String,
    watchdog_driver: String,
    hour_uptime: u64,
    hour_wait: u64,
    layer_url: String,
    layer_sha256: Sum,
    /// the nix expression that builds the package files with no URL, under the lab's folder
    lab_debs: Option<String>,
    /// the kernel build's modules, the tree for `/usr/lib/modules/RELEASE`
    kernel_modules: Option<String>,
    self_start_partition: String,
    self_start_label: String,
    self_start_listen_wait: u64,
    self_start_port: u64,
    self_start_finder_url: String,
    self_start_finder_sha256: Sum,
    #[serde(flatten)]
    urls: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct Install {
    root: Root,
    /// the images whose lease the host writes
    #[serde(default)]
    lease: BTreeMap<String, toml::Value>,
}

#[derive(Deserialize)]
struct Root {
    path: String,
    command: String,
}

/// The tables image-install makes a plan from, as text. Of [procedures.promote] it reads the kept slot alone (its
/// README).
fn plan_tables(whole: &toml::Table) -> String {
    let kept_slot = whole
        .get("procedures")
        .and_then(|p| p.get("promote")?.get("kept_slot"));
    let floor = whole.get("health").and_then(|h| h.get("battery_floor_mv"));
    ["device", "boot", "install"]
        .iter()
        .map(|key| whole.get(*key))
        .chain([kept_slot, floor])
        .map(|said| said.map(ToString::to_string).unwrap_or_default())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Whether the debian composition's `part` names a run that proved it.
fn has_a_run(whole: &toml::Table, part: &str) -> bool {
    whole
        .get("composition")
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .filter(|c| c.get("distribution").and_then(toml::Value::as_str) == Some("debian"))
        .filter_map(|c| c.get("part")?.as_array())
        .flatten()
        .any(|p| {
            p.get("name").and_then(toml::Value::as_str) == Some(part) && p.get("run").is_some()
        })
}

/// `[images] dir` and the entry of the image the root is taken from; the other entries have other shapes and are not
/// read. An image not yet packed has no entry, so only the image that starts by itself asks for it. Its root is proven
/// once the part it brought (`unproven_part`) names a run.
pub fn proven_image(whole: &toml::Table, image: &str) -> Result<(PathBuf, Sum), String> {
    let images = whole.get("images").and_then(|i| i.as_table());
    let said = |table: Option<&toml::Table>, key: &str| {
        table
            .and_then(|t| t.get(key))
            .and_then(toml::Value::as_str)
            .map(str::to_string)
    };
    let entry = images.and_then(|i| i.get(image)).and_then(|e| e.as_table());
    let (Some(dir), Some(path), Some(sum)) = (
        said(images, "dir"),
        said(entry, "path"),
        said(entry, "root_sha256"),
    ) else {
        return Err(format!(
            "[images] dir and [images.{image}] path and root_sha256: the root to start from is not known"
        ));
    };
    if let Some(part) = said(entry, "unproven_part") {
        if !has_a_run(whole, &part) {
            return Err(format!(
                "[images.{image}] brings {part}, which has no run: its root is not proven and is not the one to start from"
            ));
        }
    }
    Ok((Path::new(&dir).join(path), Sum::try_from(sum)?))
}

/// One package of the root that is a file of the lab, and where it comes from: fetched from a URL, packed here
/// from the device layer (the kernel's), or built from the lab by `lab_debs`.
#[derive(Debug, Clone)]
pub struct Package {
    pub name: String,
    pub file: PackageFile,
    pub url: Option<String>,
}

/// A released program, fetched and held to its sha256.
#[derive(Debug, Clone)]
pub struct Released {
    pub url: String,
    pub sha256: Sum,
}

/// What the released petter's line is made of.
#[derive(Debug, Clone)]
pub struct Petter {
    pub window: u64,
    pub lease_ahead: u64,
    pub watchdog: String,
    pub watchdog_driver: String,
}

/// The hour's plan: the suite is run again at `uptime_s`, and its check is tried for `wait_s`.
#[derive(Debug, Clone, Copy)]
pub struct Hour {
    pub uptime_s: u64,
    pub wait_s: u64,
}

#[derive(Debug, Clone)]
pub struct Facts {
    /// the manifest, absolute
    pub device: PathBuf,
    /// the manifest the root's plans name, which image-install reads again at each run: this one unless another is given
    pub plans_held_to: PathBuf,
    /// the lab's folder: the manifest's
    pub lab: PathBuf,
    /// where the packages and the kept sets go
    pub out: PathBuf,
    pub image: String,
    /// proven-5's parts: kernel, ramdisk and the dtb at `[boot] dtb`
    pub parts_dir: PathBuf,
    /// `[boot] dtb`
    pub dtb: String,
    pub kernel_sha256: Sum,
    pub dtb_sha256: Sum,
    pub kernel_release: String,
    pub proven_ramdisk_sha256: Sum,
    pub net: u8,
    pub source_date_epoch: u64,
    pub package_version: String,
    pub petter_release: Released,
    pub petter: Petter,
    pub restart2_release: Released,
    pub hour: Hour,
    pub layer_release: Released,
    pub lab_debs: Option<PathBuf>,
    pub kernel_modules: Option<PathBuf>,
    /// `[layer] name`
    pub layer: String,
    /// `[package_files] dir`, absolute
    pub packages_dir: PathBuf,
    pub packages: Vec<Package>,
    /// the lease file the petter's line names, which the root writes itself
    pub lease: String,
    /// seconds ahead of its uptime the root writes it
    pub lease_reach: u64,
    /// `[install.root] path`: where the root is mounted before it is entered
    pub root_path: String,
    /// the tables image-install makes a plan from, as text: a change of them is another kept folder
    pub install_tables: String,
    /// our own root where `[procedures.promote] default` says the phone runs it
    pub own_root: Option<OwnRoot>,
    /// what the image that enters the root on a partition by itself is made of
    pub itself: Itself,
}

/// What the image that starts by itself (`[boot.root]`) is made of, beside the proven parts.
#[derive(Debug, Clone)]
pub struct Itself {
    /// the GPT name of the partition its root is on
    pub partition: String,
    /// the root's ext4 label, which the finder asks
    pub label: String,
    /// seconds the finder waits for the lab's word before it enters the root
    pub listen_wait: u64,
    /// the finder's port
    pub port: u64,
    pub finder_release: Released,
    /// `[install.root] command`: what PID 1 becomes
    pub command: String,
    /// the image the root is taken from: `[images.IMAGE]`'s boot file, its root.img beside it, and the root's sum; or
    /// why there is none yet
    pub proven: Result<(PathBuf, Sum), String>,
}

/// `~/x` under the user's home, else as written.
fn at_home(path: &str) -> Result<PathBuf, String> {
    match path.strip_prefix("~/") {
        None => Ok(path.into()),
        Some(rest) => std::env::var_os("HOME")
            .map(|home| Path::new(&home).join(rest))
            .ok_or_else(|| format!("{path}: HOME is not set")),
    }
}

impl Facts {
    pub fn read(device: &Path) -> Result<Facts, String> {
        let device = device
            .canonicalize()
            .map_err(|e| format!("{}: {e}", device.display()))?;
        let text =
            std::fs::read_to_string(&device).map_err(|e| format!("{}: {e}", device.display()))?;
        Facts::of(&device, &text)
    }

    /// The plans name `file` instead of this manifest, refused unless it says what a plan is made from as this one
    /// does: image-install takes those tables from the file the plan names, not from the one packed from.
    pub fn hold_plans_to(&mut self, file: &Path) -> Result<(), String> {
        let why = |e: &dyn std::fmt::Display| format!("{}: {e}", file.display());
        let file_at = file.canonicalize().map_err(|e| why(&e))?;
        let text = std::fs::read_to_string(&file_at).map_err(|e| why(&e))?;
        let held: toml::Table = text.parse().map_err(|e| why(&e))?;
        if plan_tables(&held) != self.install_tables {
            return Err(format!(
                "{} says [device], [boot], [install], [procedures.promote] kept_slot or [health] battery_floor_mv \
                 otherwise than {}: its plans would not be this packing's",
                file_at.display(),
                self.device.display()
            ));
        }
        self.plans_held_to = file_at;
        Ok(())
    }

    pub fn of(device: &Path, text: &str) -> Result<Facts, String> {
        let said: Manifest =
            toml::from_str(text).map_err(|e| format!("{}: {e}", device.display()))?;
        let whole: toml::Table = text
            .parse()
            .map_err(|e| format!("{}: {e}", device.display()))?;
        let lab = device
            .parent()
            .ok_or_else(|| format!("{} has no folder", device.display()))?
            .to_path_buf();
        let table = said.procedures.debian_root;
        if said.install.lease.contains_key(&table.image) {
            return Err(format!(
                "[install.lease.{}]: the root writes its own lease (parts/up.toml), so the host writes none",
                table.image
            ));
        }
        let layer = said.layer.name;
        let kernel_package = format!("linux-{layer}");
        let mut urls = BTreeMap::new();
        for (key, url) in table.urls {
            let name = key.strip_prefix("url_").ok_or_else(|| {
                format!("[procedures.walleye-debian-root] {key} is no key of this procedure")
            })?;
            urls.insert(name.to_string(), url);
        }
        let mut packages = Vec::new();
        for (name, file) in said.package_files.debian {
            let url = urls.remove(&name);
            if url.is_none() && name != kernel_package && table.lab_debs.is_none() {
                return Err(format!(
                    "[package_files.debian.{name}] is not packed here and [procedures.walleye-debian-root] gives no url_{name} and no lab_debs"
                ));
            }
            packages.push(Package { name, file, url });
        }
        if let Some(name) = urls.keys().next() {
            return Err(format!(
                "[procedures.walleye-debian-root] url_{name} has no [package_files.debian.{name}]"
            ));
        }
        if !packages.iter().any(|p| p.name == kernel_package) {
            return Err(format!(
                "[package_files.debian.{kernel_package}] is not declared"
            ));
        }
        let install_tables = plan_tables(&whole);
        let proven = proven_image(&whole, &table.image).map(|(boot, sum)| (lab.join(boot), sum));
        let itself = Itself {
            partition: table.self_start_partition,
            label: table.self_start_label,
            listen_wait: table.self_start_listen_wait,
            port: table.self_start_port,
            finder_release: Released {
                url: table.self_start_finder_url,
                sha256: table.self_start_finder_sha256,
            },
            command: said.install.root.command,
            proven,
        };
        let petter = Petter {
            window: table.petter_window,
            lease_ahead: table.petter_lease_ahead,
            watchdog: table.watchdog,
            watchdog_driver: table.watchdog_driver,
        };
        let own_root = OwnRoot::declared(&whole, &itself.partition)?;
        Ok(Facts {
            own_root,
            out: at_home(&table.out)?,
            image: table.image,
            parts_dir: at_home(&table.parts_dir)?,
            dtb: said.boot.dtb,
            kernel_sha256: table.kernel_sha256,
            dtb_sha256: table.dtb_sha256,
            kernel_release: table.kernel_release,
            proven_ramdisk_sha256: table.proven_ramdisk_sha256,
            net: table.net,
            source_date_epoch: table.source_date_epoch,
            package_version: table.package_version,
            petter_release: Released {
                url: table.petter_url,
                sha256: table.petter_sha256,
            },
            petter,
            restart2_release: Released {
                url: table.restart2_url,
                sha256: table.restart2_sha256,
            },
            hour: Hour {
                uptime_s: table.hour_uptime,
                wait_s: table.hour_wait,
            },
            layer_release: Released {
                url: table.layer_url,
                sha256: table.layer_sha256,
            },
            lab_debs: table.lab_debs.map(|path| lab.join(path)),
            kernel_modules: table.kernel_modules.as_deref().map(at_home).transpose()?,
            layer,
            packages_dir: lab.join(said.package_files.dir),
            packages,
            lease: table.lease,
            lease_reach: table.lease_reach,
            root_path: said.install.root.path,
            install_tables,
            itself,
            device: device.to_path_buf(),
            plans_held_to: device.to_path_buf(),
            lab,
        })
    }

    /// The words of the petter's line, the same in the init that takes the pushed root and in the image that starts
    /// by itself, so that what is shown from memory is what is written. No hard limit: the root stays up as long as
    /// it renews its lease.
    pub fn petter_line(&self) -> Vec<String> {
        let number = |n: u64| n.to_string();
        [
            PETTER.to_string(),
            "--window".into(),
            number(self.petter.window),
            "--hard-limit".into(),
            "none".into(),
            "--lease-ahead".into(),
            number(self.petter.lease_ahead),
            "--lease".into(),
            self.lease.clone(),
            "--watchdog".into(),
            self.petter.watchdog.clone(),
            "--watchdog-driver".into(),
            self.petter.watchdog_driver.clone(),
            "--root".into(),
            self.root_path.clone(),
        ]
        .into()
    }

    /// The package of the kernel, as the declaration gives it.
    pub fn kernel(&self) -> Result<&Package, String> {
        let name = format!("linux-{}", self.layer);
        self.packages
            .iter()
            .find(|p| p.name == name)
            .ok_or_else(|| format!("no package {name}"))
    }

    /// The layer's boot image package, which the root does not take.
    pub fn bootimg_package(&self) -> String {
        format!("{}-bootimg", self.layer)
    }

    /// The package files with no URL, the kernel's aside: the ones `lab_debs` builds.
    pub fn built_here(&self) -> Vec<&Package> {
        let kernel = format!("linux-{}", self.layer);
        self.packages
            .iter()
            .filter(|p| p.url.is_none() && p.name != kernel)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lab's own declaration, the one the tool reads.
    fn declared() -> (PathBuf, String) {
        let at = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../device.toml");
        let text = std::fs::read_to_string(&at).unwrap();
        (at, text)
    }

    #[test]
    fn a_package_without_a_url_is_one_the_lab_builds() {
        let (at, text) = declared();
        let facts = Facts::of(&at, &text).unwrap();
        let mut here: Vec<&str> = facts.built_here().iter().map(|p| p.name.as_str()).collect();
        here.sort_unstable();
        assert_eq!(here, ["diag-router", "rmtfs", "walleye-modem"]);
        assert!(facts
            .lab_debs
            .as_deref()
            .is_some_and(|expression| expression.is_file()));

        let without: String = text
            .lines()
            .filter(|l| !l.starts_with("lab_debs "))
            .map(|l| format!("{l}\n"))
            .collect();
        let why = Facts::of(&at, &without).unwrap_err();
        assert!(why.contains("no url_"), "{why}");
    }

    /// image-install makes a slot plan from `[procedures.promote] kept_slot` too: a change of it is another kept
    /// folder.
    #[test]
    fn the_kept_slot_is_among_what_a_plan_is_made_from() {
        let (at, text) = declared();
        let made_from = |text: &str| Facts::of(&at, text).unwrap().install_tables;
        let moved = text.replace("\nkept_slot = \"b\"", "\nkept_slot = \"a\"");
        assert_ne!(moved, text);
        assert_ne!(made_from(&moved), made_from(&text));
    }

    /// The lab's declaration with proven-9 as the image packed, and `change` made to its debian composition's parts.
    fn packing_proven_9(change: impl Fn(&mut Vec<toml::Value>)) -> (PathBuf, String) {
        let (at, text) = declared();
        let mut said: toml::Table = text.parse().unwrap();
        said["procedures"]["walleye-debian-root"]["image"] = "proven-9".into();
        let debian = said["composition"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|c| c["distribution"].as_str() == Some("debian"))
            .unwrap();
        change(debian["part"].as_array_mut().unwrap());
        (at, toml::to_string(&said).unwrap())
    }

    #[test]
    fn a_root_is_proven_only_when_the_part_its_image_brought_has_a_run() {
        let proven = |change: fn(&mut Vec<toml::Value>)| {
            let (at, text) = packing_proven_9(change);
            Facts::of(&at, &text).unwrap().itself.proven
        };
        assert!(proven(|_| {}).is_ok());
        for change in [
            (|parts| {
                for part in parts
                    .iter_mut()
                    .filter(|p| p["name"].as_str() == Some("up"))
                {
                    part.as_table_mut().unwrap().remove("run");
                }
            }) as fn(&mut Vec<toml::Value>),
            |parts| parts.retain(|p| p["name"].as_str() != Some("up")),
        ] {
            let why = proven(change).unwrap_err();
            assert!(why.contains("brings up, which has no run"), "{why}");
        }
    }

    /// proven/10 is the base of the default in slot a (item walleye-default-enters-system-a) and proven/11 to 14
    /// bases a write there may be made from: the part of each has its run, so `--self-start` takes its root.
    #[test]
    fn a_proven_images_root_is_one_a_self_start_takes() {
        let (at, text) = declared();
        for image in [
            "proven-10",
            "proven-11",
            "proven-12",
            "proven-13",
            "proven-14",
        ] {
            let mut said: toml::Table = text.parse().unwrap();
            said["procedures"]["walleye-debian-root"]["image"] = image.into();
            let root = said["images"][image]["root_sha256"]
                .as_str()
                .unwrap()
                .to_string();
            let text = toml::to_string(&said).unwrap();
            let (_, proven) = Facts::of(&at, &text).unwrap().itself.proven.unwrap();
            assert_eq!(proven.to_string(), root, "{image}");
        }
    }

    /// The plans name another manifest than the one packed from: it says what a plan is made from as that one does.
    #[test]
    fn plans_are_held_only_to_a_manifest_that_makes_the_same_plans() {
        let (at, text) = declared();
        let held = std::env::temp_dir().join(format!("held-to-{}.toml", std::process::id()));
        let mut facts = Facts::of(&at, &text).unwrap();
        std::fs::write(&held, format!("{text}\n[another]\nkey = 1\n")).unwrap();
        facts.hold_plans_to(&held).unwrap();
        assert_eq!(facts.plans_held_to, held.canonicalize().unwrap());

        let moved = text.replace("\nkept_slot = \"b\"", "\nkept_slot = \"a\"");
        assert_ne!(moved, text);
        std::fs::write(&held, moved).unwrap();
        let mut facts = Facts::of(&at, &text).unwrap();
        let why = facts.hold_plans_to(&held).unwrap_err();
        assert!(why.contains("kept_slot"), "{why}");
        assert_eq!(facts.plans_held_to, facts.device);
        std::fs::remove_file(&held).unwrap();
    }
}
