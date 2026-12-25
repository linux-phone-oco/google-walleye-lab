//! The folder of an image's pack among those of `root/`: osfact names each by its image set's content (`osfact pack now`, its `pack folder:`
//! line), which the manifest does not declare, so the set inside is read and its root held to the declared one. Nothing is written.

use image_set::{ImageSet, FILE};
use std::fs;
use std::path::Path;

/// The sum a set gives the file it calls `what`.
fn sum(set: &ImageSet, what: &str) -> Option<String> {
    let file = set.files.iter().find(|f| f.name == what)?;
    Some(file.sha256.as_str().to_string())
}

/// The name of the folder in `packs` whose set names the root of sha256 `root`, none where no folder does. Of several with that root (another
/// ramdisk, the same root) it is the one of the boot image `boot`; several of those, or none, is an error that names them all.
pub fn named(packs: &Path, root: &str, boot: &str) -> Result<Option<String>, String> {
    let Ok(entries) = fs::read_dir(packs) else {
        return Ok(None);
    };
    let mut of_the_root = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("{}: {e}", packs.display()))?;
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        let set = entry.path().join(FILE);
        // a name with a dot is a pack still being built
        if name.starts_with('.') || !set.is_file() {
            continue;
        }
        let text = fs::read_to_string(&set).map_err(|e| format!("{}: {e}", set.display()))?;
        let set = ImageSet::read(&text).map_err(|e| format!("{}: {e}", set.display()))?;
        if sum(&set, "rootfs").as_deref() == Some(root) {
            of_the_root.push((name, sum(&set, "boot")));
        }
    }
    of_the_root.sort();
    if let [(name, _)] = of_the_root.as_slice() {
        return Ok(Some(name.clone()));
    }
    let mut of_the_boot = of_the_root
        .iter()
        .filter(|(_, b)| b.as_deref() == Some(boot));
    match (of_the_boot.next(), of_the_boot.next()) {
        (Some((name, _)), None) => Ok(Some(name.clone())),
        _ if of_the_root.is_empty() => Ok(None),
        _ => Err(format!(
            "{}: the packs {} hold the declared root and not exactly one of them the declared boot image: which is the image's is not known",
            packs.display(),
            of_the_root
                .iter()
                .map(|(name, _)| name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}
