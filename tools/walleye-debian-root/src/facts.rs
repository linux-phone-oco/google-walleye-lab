//! What device.toml says of walleye's Debian root, parsed once. Every value is in the manifest
//! (`[procedures.walleye-debian-root]` and the tables that own the rest); nothing here names the phone.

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
    watchdog: String,
    watchdog_driver: String,
    hour_uptime: u64,
    hour_wait: u64,
    layer_url: String,
    layer_sha256: Sum,
    #[serde(flatten)]
    urls: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct Install {
    root: Root,
    lease: BTreeMap<String, Lease>,
}

#[derive(Deserialize)]
struct Root {
    path: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Lease {
    pub path: String,
    pub hard_limit: u64,
    pub reach: u64,
}

/// One package of the root that is a file of the lab, and where it comes from: fetched from a URL, or (the
/// kernel's) packed here from the device layer.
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

/// What the released petter's line is made of, beside the lease's table.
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
    pub hour: Hour,
    pub layer_release: Released,
    /// `[layer] name`
    pub layer: String,
    /// `[package_files] dir`, absolute
    pub packages_dir: PathBuf,
    pub packages: Vec<Package>,
    pub lease: Lease,
    /// `[install.root] path`: where the root is mounted before it is entered
    pub root_path: String,
    /// the tables image-install makes a plan from, as text: a change of them is another kept folder
    pub install_tables: String,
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
            if url.is_none() && name != kernel_package {
                return Err(format!(
                    "[package_files.debian.{name}] is not packed here and [procedures.walleye-debian-root] gives no url_{name}"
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
        let lease = said
            .install
            .lease
            .get(&table.image)
            .cloned()
            .ok_or_else(|| format!("[install.lease.{}] is not declared", table.image))?;
        let install_tables = ["device", "boot", "install"]
            .iter()
            .map(|key| whole.get(*key).map(ToString::to_string).unwrap_or_default())
            .collect::<Vec<_>>()
            .join("\n");
        Ok(Facts {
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
            petter: Petter {
                window: table.petter_window,
                lease_ahead: table.petter_lease_ahead,
                watchdog: table.watchdog,
                watchdog_driver: table.watchdog_driver,
            },
            hour: Hour {
                uptime_s: table.hour_uptime,
                wait_s: table.hour_wait,
            },
            layer_release: Released {
                url: table.layer_url,
                sha256: table.layer_sha256,
            },
            layer,
            packages_dir: lab.join(said.package_files.dir),
            packages,
            lease,
            root_path: said.install.root.path,
            install_tables,
            device: device.to_path_buf(),
            lab,
        })
    }

    /// The words of the petter's line the init runs: the lease's file and hard limit, the root's path, and the rest
    /// of the procedure's values.
    pub fn petter_line(&self) -> Vec<String> {
        let number = |n: u64| n.to_string();
        [
            PETTER.to_string(),
            "--window".into(),
            number(self.petter.window),
            "--hard-limit".into(),
            number(self.lease.hard_limit),
            "--lease-ahead".into(),
            number(self.petter.lease_ahead),
            "--lease".into(),
            self.lease.path.clone(),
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
}
