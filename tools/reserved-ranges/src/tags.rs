//! The kernel tags a lab's manifest names, so each one's dtb is compared: `[layer.kernel] tag`
//! and the kernel of the image a packing procedure names.

use crate::UNREAD;
use std::path::Path;
use toml::{Table, Value};

/// `[layer.kernel] tag`, then the `kernel_tag` of `[images.NAME]` where NAME is
/// `[procedures.PROCEDURE] image`; a tag both name is said once.
pub fn named(manifest: &str, procedure: &str) -> Result<Vec<String>, String> {
    let manifest: Table = manifest.parse().map_err(|e| format!("not toml: {e}"))?;
    let layer = text_at(&manifest, &["layer", "kernel"], "tag")?;
    let image = text_at(&manifest, &["procedures", procedure], "image")?;
    let packed = text_at(&manifest, &["images", image], "kernel_tag")?;
    let mut tags = vec![layer.to_string()];
    if packed != layer {
        tags.push(packed.to_string());
    }
    Ok(tags)
}

/// The text of `key` in the table at `table`; a missing or empty one is an error naming it.
fn text_at<'a>(manifest: &'a Table, table: &[&str], key: &str) -> Result<&'a str, String> {
    table
        .iter()
        .try_fold(manifest, |here, name| here.get(*name)?.as_table())
        .and_then(|found| found.get(key))
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
        .ok_or_else(|| format!("no [{}] {key}", table.join(".")))
}

/// Prints the tags, one a line; exit 0, or [`UNREAD`] where one cannot be read.
pub fn print(device: &Path, procedure: &str) -> i32 {
    let tags = std::fs::read_to_string(device)
        .map_err(|e| e.to_string())
        .and_then(|manifest| named(&manifest, procedure));
    match tags {
        Ok(tags) => {
            println!("{}", tags.join("\n"));
            0
        }
        Err(why) => {
            eprintln!("reserved-ranges: {}: {why}", device.display());
            UNREAD
        }
    }
}
