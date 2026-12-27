//! The image's ramdisk: lpoco-bringup's generated init with the hand-over (`[boot] hand_over`) and the
//! `[[boot.start]]` programs, the released petter, and what the display needs from proven-5's ramdisk (busybox,
//! display-load, its list, its delay and the modules of the same kernel). Built twice, the same bytes.

use crate::facts::{Facts, DISPLAY_LOAD, PETTER};
use crate::itself;
use crate::run;
use crate::sum::Sum;
use crate::work::Work;
use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct Ramdisk {
    pub path: PathBuf,
    pub sum: Sum,
}

/// The files of the proven ramdisk the new one takes, beside everything under `lib/modules/`.
const TAKEN: [&str; 4] = [
    "bin/busybox",
    "bin/display-load",
    "display-delay",
    "display-modules.list",
];
const MODULES: &str = "lib/modules/";

/// What the init of one image is made from: the declaration it is generated of and the released programs it starts
/// or calls, each by its path in the ramdisk.
pub struct Init {
    pub declaration: String,
    pub programs: Vec<(PathBuf, &'static str)>,
}

impl Init {
    /// The init that hands over to the root the host pushes (`image`'s). The root writes its own lease, and
    /// the petter falls back by the word `bootloader`, as in the image that starts by itself.
    pub fn handing_over(facts: &Facts, petter: &Path, restart2: &Path) -> Result<Init, String> {
        let text = std::fs::read_to_string(&facts.device)
            .map_err(|e| format!("{}: {e}", facts.device.display()))?;
        Ok(Init {
            declaration: init_declaration(&text, &facts.petter_line())?,
            programs: vec![
                (petter.to_path_buf(), "bin/lpoco-lease-petter"),
                (restart2.to_path_buf(), itself::RESTART2),
            ],
        })
    }
}

pub fn built_twice(
    facts: &Facts,
    bringup: &Path,
    init: &Init,
    work: &Work,
) -> Result<Ramdisk, String> {
    let root = work.dir("ramdisk-files")?;
    let mut files = taken_from(&facts.parts_dir.join("ramdisk"), &root)?;

    let declaration = work.path("init-device.toml");
    write(&declaration, &init.declaration)?;
    run::ran(
        Command::new(bringup)
            .args(["initramfs", "init", "--device"])
            .arg(&declaration)
            .args(["--net", &facts.net.to_string(), "--out"])
            .arg(root.join("init")),
    )?;
    let generated = work.dir("generated")?;
    run::ran(
        Command::new(bringup)
            .args(["initramfs", "files", "--out"])
            .arg(&generated),
    )?;
    copy(
        &generated.join("udhcpd.conf"),
        &root.join("etc/udhcpd.conf"),
    )?;
    files.insert("init".into(), 0o755);
    files.insert("etc/udhcpd.conf".into(), 0o644);
    for (program, at) in &init.programs {
        copy(program, &root.join(at))?;
        files.insert((*at).into(), 0o755);
    }

    let spec = work.path("ramdisk.spec");
    write(&spec, &spec_of(&files))?;
    let mut built = Vec::new();
    for name in ["ramdisk", "ramdisk.2"] {
        let out = work.path(name);
        run::ran(
            Command::new(bringup)
                .args(["initramfs", "build", "--spec"])
                .arg(&spec)
                .arg("--root")
                .arg(&root)
                .args(["--codec", "xz", "--net", &facts.net.to_string(), "--out"])
                .arg(&out),
        )?;
        built.push((Sum::of_file(&out)?, out));
    }
    match &built[..] {
        [(first, path), (second, _)] if first == second => {
            println!("ramdisk: {first}, built twice equal");
            Ok(Ramdisk {
                path: path.clone(),
                sum: first.clone(),
            })
        }
        _ => Err("the two ramdisks differ".into()),
    }
}

/// The declaration the init is made from: device.toml with `[boot] hand_over = true` and the programs that init
/// starts, the petter first (it guards the boot before the display's modules load). Written nowhere else: a
/// `[[boot.start]]` of the manifest would start them in every init made from it, and the lab's pinned readers
/// refuse `hand_over` (lpoco-manifest 0.70.1).
pub fn init_declaration(manifest: &str, petter: &[String]) -> Result<String, String> {
    let mut table: toml::Table = manifest.parse().map_err(|e| format!("device.toml: {e}"))?;
    let boot = table
        .get_mut("boot")
        .and_then(toml::Value::as_table_mut)
        .ok_or("device.toml has no [boot]")?;
    boot.insert("hand_over".into(), true.into());
    falls_back_to_the_bootloader(&mut table)?;
    with_programs(&mut table, petter, DISPLAY_LOAD, PETTER)?;
    toml::to_string(&table).map_err(|e| format!("device.toml: {e}"))
}

/// `[boot] fall_back = "bootloader"`: every end of the petter's goes to the bootloader by restart2's word, which
/// lpoco-bringup's init gives it (`--fall-back`, bringup/src/petter.rs).
pub fn falls_back_to_the_bootloader(table: &mut toml::Table) -> Result<(), String> {
    table
        .get_mut("boot")
        .and_then(toml::Value::as_table_mut)
        .ok_or("device.toml has no [boot]")?
        .insert("fall_back".into(), "bootloader".into());
    Ok(())
}

/// The `[[boot.start]]` programs of an init of ours: the petter first (it guards the boot before the display's
/// modules load), then the display's load. `petter_path` is where `petter`'s line must start.
pub fn with_programs(
    table: &mut toml::Table,
    petter: &[String],
    display_load: &str,
    petter_path: &str,
) -> Result<(), String> {
    let boot = table
        .get_mut("boot")
        .and_then(toml::Value::as_table_mut)
        .ok_or("device.toml has no [boot]")?;
    if boot.contains_key("start") {
        return Err("device.toml has a [[boot.start]] of its own: this tool writes them".into());
    }
    if petter.first().is_none_or(|first| first != petter_path) {
        return Err(format!("the petter's line starts with {petter_path}"));
    }
    let start = |run: &[String], on_exit: &str| {
        let mut entry = toml::Table::new();
        entry.insert("run".into(), run.to_vec().into());
        entry.insert("on_exit".into(), on_exit.into());
        toml::Value::Table(entry)
    };
    let programs = vec![
        start(petter, "restart"),
        start(&[display_load.to_string()], "nothing"),
    ];
    boot.insert("start".into(), programs.into());
    Ok(())
}

/// The gen_init_cpio spec of `files` (path in the archive and in the folder, mode): each folder before what is in it
/// (the kernel makes no parents), the two device nodes the kernel opens, and `/bin/sh`.
pub fn spec_of(files: &BTreeMap<String, u32>) -> String {
    let mut folders: BTreeSet<&str> = [
        "bin", "dev", "etc", "lib", "proc", "run", "sbin", "sys", "tmp",
    ]
    .into_iter()
    .collect();
    for path in files.keys() {
        folders.extend(path.match_indices('/').map(|(at, _)| &path[..at]));
    }
    let mut spec: String = folders
        .iter()
        .map(|folder| format!("dir /{folder} 755 0 0\n"))
        .collect();
    spec.push_str("slink /bin/sh busybox 777 0 0\n");
    spec.push_str("nod /dev/console 600 0 0 c 5 1\n");
    spec.push_str("nod /dev/null 666 0 0 c 1 3\n");
    for (path, mode) in files {
        spec.push_str(&format!("file /{path} {path} {mode:o} 0 0\n"));
    }
    spec
}

/// Unpack the files the new ramdisk takes from the proven one into `root`.
fn taken_from(ramdisk: &Path, root: &Path) -> Result<BTreeMap<String, u32>, String> {
    let said = |e: std::io::Error| format!("{}: {e}", ramdisk.display());
    let mut archive = Vec::new();
    xz2::read::XzDecoder::new(std::fs::File::open(ramdisk).map_err(said)?)
        .read_to_end(&mut archive)
        .map_err(said)?;
    let mut files = BTreeMap::new();
    let mut rest = archive.as_slice();
    loop {
        let mut entry = cpio::newc::Reader::new(rest).map_err(said)?;
        if entry.entry().is_trailer() {
            break;
        }
        let name = entry.entry().name().to_string();
        let mode = entry.entry().mode();
        let is_file = mode & 0o170000 == 0o100000;
        let wanted = is_file && (TAKEN.contains(&name.as_str()) || name.starts_with(MODULES));
        if wanted {
            let mut bytes = Vec::new();
            entry.read_to_end(&mut bytes).map_err(said)?;
            let to = root.join(&name);
            make_parent(&to)?;
            std::fs::write(&to, bytes).map_err(|e| format!("{}: {e}", to.display()))?;
            files.insert(name, mode & 0o777);
        }
        rest = entry.finish().map_err(said)?;
    }
    match TAKEN.iter().find(|t| !files.contains_key(**t)) {
        Some(missing) => Err(format!("{} holds no {missing}", ramdisk.display())),
        None => Ok(files),
    }
}

fn make_parent(path: &Path) -> Result<(), String> {
    match path.parent() {
        Some(folder) => {
            std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))
        }
        None => Ok(()),
    }
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

fn copy(from: &Path, to: &Path) -> Result<(), String> {
    make_parent(to)?;
    std::fs::copy(from, to)
        .map(drop)
        .map_err(|e| format!("{} to {}: {e}", from.display(), to.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_stands_before_what_is_in_it() {
        let files = BTreeMap::from([
            ("lib/modules/7.3.0/kernel/a.ko".to_string(), 0o644),
            ("init".to_string(), 0o755),
        ]);
        let spec = spec_of(&files);
        let at = |line: &str| spec.lines().position(|l| l == line).unwrap();
        assert!(at("dir /lib 755 0 0") < at("dir /lib/modules 755 0 0"));
        assert!(at("dir /lib/modules/7.3.0/kernel 755 0 0") > at("dir /lib/modules/7.3.0 755 0 0"));
        assert!(
            at("file /lib/modules/7.3.0/kernel/a.ko lib/modules/7.3.0/kernel/a.ko 644 0 0")
                > at("dir /lib/modules/7.3.0/kernel 755 0 0")
        );
        assert!(at("file /init init 755 0 0") > 0);
    }

    #[test]
    fn the_inits_declaration_adds_the_hand_over_and_the_two_programs_and_changes_nothing_else() {
        let petter = vec!["/bin/lpoco-lease-petter".to_string(), "--window".into()];
        let manifest = "[boot]\ncmdline = \"a\"\n[install]\nafter = \"stay\"\n";
        let out: toml::Table = init_declaration(manifest, &petter)
            .unwrap()
            .parse()
            .unwrap();
        assert_eq!(out["boot"]["fall_back"].as_str(), Some("bootloader"));
        assert_eq!(out["boot"]["hand_over"].as_bool(), Some(true));
        assert_eq!(out["boot"]["cmdline"].as_str(), Some("a"));
        assert_eq!(out["install"]["after"].as_str(), Some("stay"));
        let start = out["boot"]["start"].as_array().unwrap();
        assert_eq!(start[0]["run"][0].as_str(), Some("/bin/lpoco-lease-petter"));
        assert_eq!(start[0]["on_exit"].as_str(), Some("restart"));
        assert_eq!(start[1]["run"][0].as_str(), Some("/bin/display-load"));
        assert_eq!(start[1]["on_exit"].as_str(), Some("nothing"));
        assert!(init_declaration("[install]\n", &petter).is_err());
        let declared = "[[boot.start]]\nrun = [\"/bin/a\"]\non_exit = \"nothing\"\n";
        assert!(init_declaration(declared, &petter).is_err());
    }
}
