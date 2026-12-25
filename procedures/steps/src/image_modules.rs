//! The modules an image's init loads: its own list, `/display-modules.list` in the image's ramdisk, which the init reads line by line (build/initramfs-mainline/init-display-delay,
//! build/initramfs-osfact-display/display-load). That list IS what a run expects, so no count is kept beside it (item walleye-module-count-from-the-image: two keeper runs stopped on a count in a
//! table that was not the image's; run 51 counted the defconfig image's 15 against 12). It is read from the image file on the host, so a dry run knows what the run will judge and refuses,
//! before any boot, an image whose ramdisk does not hold what its list names.
//!
//! The boot image is read by osfact's reader of its format; the ramdisk is the xz newc archive these images carry. A file counts as held only when every folder above it was made by an earlier
//! entry: the kernel makes no parents and drops the rest without a word (crate::ramdisk_spec; research walleye-nfc-defconfig-image-run-insmod-fails).
//! [`stand_in_image`] makes an image of a list for the host's tests and CI's dry run, which have no built image (examples/stand_in_image.rs).

use crate::display::{module_file, module_lines};
use cpio::newc::{Builder, Reader};
use lpoco_attended::osfact::{android_bootimg, boot::Boot};
use std::collections::BTreeSet;
use std::io::{Read, Write};
use std::path::Path;

/// The list's name in the ramdisk.
pub const LIST: &str = "display-modules.list";

/// The file type bits of a cpio mode, and the two types read here.
const TYPE: u32 = 0o170000;
const FOLDER: u32 = 0o040000;
const FILE: u32 = 0o100000;

/// The `insmod` lines of an image's own list, in the order the init runs them. Empty only for a try that judges no module.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModuleList(Vec<String>);

impl ModuleList {
    /// The list of the boot image at `path`, or why it cannot be expected: the file is not there, is not a boot image with an xz ramdisk, has no list, or its list names what the ramdisk does not hold.
    pub fn of_image(path: &Path) -> Result<ModuleList, String> {
        let bytes = std::fs::read(path).map_err(|e| {
            format!(
                "{}: {e}: its module list cannot be read, so what the run must see is not known",
                path.display()
            )
        })?;
        ModuleList::of_bytes(&bytes).map_err(|e| format!("{}: {e}", path.display()))
    }

    fn of_bytes(image: &[u8]) -> Result<ModuleList, String> {
        let archive = archive_of(image)?;
        let (files, list) = held(&archive).map_err(|e| format!("the ramdisk: {e}"))?;
        let list = list.ok_or_else(|| format!("the ramdisk has no /{LIST}"))?;
        ModuleList::of_list(&list, &files)
    }

    /// The list's lines, each an `insmod` of a file the ramdisk holds, as the init's `while IFS= read -r line` runs them: a last line with no newline is never run, and a carriage
    /// return reaches `insmod` as part of the path.
    fn of_list(list: &str, files: &BTreeSet<String>) -> Result<ModuleList, String> {
        if list.contains('\r') || !list.ends_with('\n') {
            return Err(format!(
                "/{LIST} is not the `insmod` lines the init reads: it must end in a newline and hold no carriage return"
            ));
        }
        let said: Vec<&str> = list
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .collect();
        let lines = module_lines(list);
        if lines.is_empty() || lines.len() != said.len() {
            return Err(format!(
                "/{LIST} is not a list of `insmod /PATH` lines: {said:?}"
            ));
        }
        let missing: Vec<&str> = lines
            .iter()
            .filter_map(|l| l.split_whitespace().nth(1))
            .filter(|p| !files.contains(p.trim_start_matches('/')))
            .collect();
        if !missing.is_empty() {
            return Err(format!(
                "mismatch: /{LIST} names {} of its {} modules that the ramdisk does not hold (the kernel would not have them): {}",
                missing.len(),
                lines.len(),
                missing.join(", ")
            ));
        }
        Ok(ModuleList(lines))
    }

    /// How many modules the init loads.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The module files, in the list's order (`msm.ko`).
    pub fn names(&self) -> Vec<String> {
        self.0.iter().map(|l| module_file(l).to_string()).collect()
    }

    /// A list of `count` made-up modules, for the tests of the tries that no procedure runs.
    #[cfg(test)]
    pub(crate) fn stand_in(count: usize) -> ModuleList {
        ModuleList(
            (1..=count)
                .map(|n| format!("insmod /lib/modules/m{n}.ko"))
                .collect(),
        )
    }
}

/// The unpacked ramdisk of a boot image: the newc archive inside its xz stream.
fn archive_of(image: &[u8]) -> Result<Vec<u8>, String> {
    let ramdisk = android_bootimg::read(image)?.ramdisk;
    let mut archive = Vec::new();
    xz2::read::XzDecoder::new(ramdisk)
        .read_to_end(&mut archive)
        .map_err(|e| format!("the ramdisk is not an xz archive: {e}"))?;
    Ok(archive)
}

/// The bytes of the module file `name` (`msm.ko`) that the list of the boot image at `path` loads, or why they cannot be read: no such image, no such line in its list.
pub fn module_of_image(path: &Path, name: &str) -> Result<Vec<u8>, String> {
    let list = ModuleList::of_image(path)?;
    let at = |e: String| format!("{}: {e}", path.display());
    let line = list
        .0
        .iter()
        .find(|l| module_file(l) == name)
        .ok_or_else(|| at(format!("/{LIST} loads no {name}")))?;
    let file = line.split_whitespace().nth(1).unwrap_or_default();
    let image = std::fs::read(path).map_err(|e| at(e.to_string()))?;
    file_of(
        &archive_of(&image).map_err(at)?,
        file.trim_start_matches('/'),
    )
    .map_err(|e| at(format!("the ramdisk: {e}")))
}

/// The bytes of the archive's entry called `wanted` (no leading `/`).
fn file_of(archive: &[u8], wanted: &str) -> Result<Vec<u8>, String> {
    let mut rest = archive;
    loop {
        let mut entry = Reader::new(rest).map_err(|e| format!("not a newc archive: {e}"))?;
        if entry.entry().is_trailer() {
            return Err(format!("no {wanted}"));
        }
        let name = entry.entry().name().to_string();
        if name.trim_start_matches("./").trim_start_matches('/') == wanted {
            let mut bytes = Vec::new();
            entry
                .read_to_end(&mut bytes)
                .map_err(|e| format!("{wanted}: {e}"))?;
            return Ok(bytes);
        }
        rest = entry.finish().map_err(|e| format!("cut short: {e}"))?;
    }
}

/// The regular files an unpacked archive holds (paths with no leading `/`), and the list's text when it is one of them.
fn held(archive: &[u8]) -> Result<(BTreeSet<String>, Option<String>), String> {
    let mut folders: BTreeSet<String> = BTreeSet::new();
    let mut files = BTreeSet::new();
    let mut list = None;
    let mut rest = archive;
    loop {
        let mut entry = Reader::new(rest).map_err(|e| format!("not a newc archive: {e}"))?;
        if entry.entry().is_trailer() {
            return Ok((files, list));
        }
        let name = entry
            .entry()
            .name()
            .trim_start_matches("./")
            .trim_start_matches('/')
            .to_string();
        let kind = entry.entry().mode() & TYPE;
        let parent_made = name
            .rsplit_once('/')
            .is_none_or(|(parent, _)| folders.contains(parent));
        if parent_made && kind == FOLDER {
            folders.insert(name);
        } else if parent_made && kind == FILE {
            if name == LIST {
                let mut text = String::new();
                entry
                    .read_to_string(&mut text)
                    .map_err(|e| format!("/{LIST}: {e}"))?;
                list = Some(text);
            }
            files.insert(name);
        }
        rest = entry.finish().map_err(|e| format!("cut short: {e}"))?;
    }
}

/// A boot image of this phone's header (`device_toml`'s `[boot]`) whose ramdisk holds `list` and an empty file for every module it names but those in `absent`: what the host's tests and CI's
/// dry run stand in for a built image. It boots nothing.
pub fn stand_in_image(device_toml: &str, list: &str, absent: &[&str]) -> Result<Vec<u8>, String> {
    let boot = Boot::from_declaration(device_toml)?;
    let mut entries: Vec<(String, u32, &[u8])> = vec![(LIST.into(), FILE | 0o644, list.as_bytes())];
    let mut made = BTreeSet::new();
    for line in module_lines(list) {
        let Some(path) = line.split_whitespace().nth(1) else {
            continue;
        };
        let path = path.trim_start_matches('/');
        for (at, _) in path.match_indices('/') {
            if made.insert(path[..at].to_string()) {
                entries.push((path[..at].to_string(), FOLDER | 0o755, &[]));
            }
        }
        if !absent.iter().any(|a| module_file(&line) == *a) {
            entries.push((path.to_string(), FILE | 0o644, &[]));
        }
    }
    let io = |e: std::io::Error| format!("cannot write the archive: {e}");
    let mut archive = Vec::new();
    for (name, mode, data) in entries {
        let mut w = Builder::new(&name)
            .mode(mode)
            .write(&mut archive, data.len() as u32);
        w.write_all(data).map_err(io)?;
        w.finish().map_err(io)?;
    }
    cpio::newc::trailer(&mut archive).map_err(io)?;
    let check = xz2::stream::Stream::new_easy_encoder(1, xz2::stream::Check::Crc32)
        .map_err(|e| e.to_string())?;
    let mut ramdisk = xz2::write::XzEncoder::new_stream(Vec::new(), check);
    ramdisk.write_all(&archive).map_err(io)?;
    android_bootimg::pack(
        &boot,
        b"stand-in: no kernel",
        &ramdisk.finish().map_err(io)?,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEVICE_TOML: &str = include_str!("../../../device.toml");
    /// Each the `/display-modules.list` cut from the ramdisk of the image whose sha256 starts so (`lpoco-bringup image unpack`, then `xz -dc ramdisk | cpio -i display-modules.list`, 2026-12-23):
    /// display-panel-series-defconfig, display-panel-series, osfact-display-nfc.
    const DEFCONFIG: &str =
        include_str!("../../../tests/fixtures/image-text/display-modules-f954ffb3.list");
    const PANEL_SERIES: &str =
        include_str!("../../../tests/fixtures/image-text/display-modules-3abf8a3c.list");
    const OSFACT: &str =
        include_str!("../../../tests/fixtures/image-text/display-modules-c96d34bb.list");

    fn read(list: &str, absent: &[&str]) -> Result<ModuleList, String> {
        ModuleList::of_bytes(&stand_in_image(DEVICE_TOML, list, absent).unwrap())
    }

    #[test]
    fn an_image_whose_ramdisk_lists_15_modules_expects_15() {
        let list = read(DEFCONFIG, &[]).unwrap();
        assert_eq!(list.len(), 15);
        assert_eq!(list.names()[0], "backlight.ko");
        assert_eq!(list.names()[14], "panel-samsung-s6e3fa5.ko");
        assert_eq!(read(PANEL_SERIES, &[]).unwrap().len(), 12);
        assert_eq!(read(OSFACT, &[]).unwrap().len(), 13);
    }

    #[test]
    fn a_list_naming_a_module_the_ramdisk_does_not_hold_is_refused() {
        let why = read(DEFCONFIG, &["msm.ko"]).unwrap_err();
        assert!(
            why.contains("mismatch") && why.contains("1 of its 15") && why.contains("msm.ko"),
            "{why}"
        );
    }

    #[test]
    fn a_module_whose_folder_comes_after_it_is_not_held() {
        let mut archive = Vec::new();
        for (name, mode) in [("lib/x.ko", FILE | 0o644), ("lib", FOLDER | 0o755)] {
            Builder::new(name)
                .mode(mode)
                .write(&mut archive, 0)
                .finish()
                .unwrap();
        }
        cpio::newc::trailer(&mut archive).unwrap();
        assert!(held(&archive).unwrap().0.is_empty());
    }

    /// The init's loop (`while IFS= read -r line`) drops a last line with no newline, and hands a carriage return to insmod.
    #[test]
    fn a_list_the_init_would_not_load_whole_is_refused() {
        for list in [DEFCONFIG.trim_end(), &DEFCONFIG.replace('\n', "\r\n")] {
            let why = read(list, &[]).unwrap_err();
            assert!(why.contains("newline"), "{why}");
        }
    }

    #[test]
    fn a_line_that_is_no_insmod_is_refused() {
        let why = read("modprobe msm\n", &[]).unwrap_err();
        assert!(why.contains("insmod"), "{why}");
        assert!(read("", &[]).is_err());
    }

    #[test]
    fn a_missing_or_foreign_file_says_what_is_not_known() {
        let why = ModuleList::of_image(Path::new("/nonexistent/boot.img")).unwrap_err();
        assert!(why.contains("not known"), "{why}");
        assert!(ModuleList::of_bytes(b"not an image").is_err());
    }
}
