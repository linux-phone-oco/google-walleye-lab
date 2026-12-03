// SPDX-License-Identifier: MIT OR Apache-2.0
//! The check that every image device.toml declares is complete before a run needs it.
//!
//! Two things a new `[images.NAME]` was landed without, each found only by the keeper at the run:
//!  - its name in `[kernels] test`: run 20 (PR 1701) could not name touch-composed until the keeper added it
//!    (the named image boot takes one of `[kernels] test`, decision
//!    2026-11-30-walleye-named-image-boot-chosen-by-environment);
//!  - its line in the SHA256SUMS beside it: run 31 (PR 1813) found proven-2's missing (the run's step
//!    `image_is_the_built_one` in procedures/steps/src/host.rs refuses a seed image without it).
//!
//! An image is named when it is in `[kernels] test`, when a procedure's own table says `image = "NAME"`, or
//! when another image's recipe says `control = "NAME"` (its parts are read from it; a ring of controls that
//! no run names would pass - none stands in the manifest). An image nothing names stands in the outside
//! table with its reason, or its path starts with NOT-TO-BOOT; a row for an image that is gone or named is
//! refused, so the table cannot outlive what it excuses. A name in `[kernels] test` that no `[images.NAME]`
//! declares is refused too. A recipe image (`[images.NAME.recipe]`) needs no SHA256SUMS line: `image ensure`
//! answers for its bytes by the declared sha256. The images are outside git (`[images] dir`, a link on the
//! lab), so where that folder is absent the lines are not known and the check says so; `make land-check`
//! names the folder on the lab.

use std::fs;
use std::path::{Path, PathBuf};
use toml::{Table, Value};

const NAME: &str = "walleye-images-complete";
const UNBOOTABLE: &str = "NOT-TO-BOOT";

/// What the check is asked: the manifest, the outside table, and where the images and the landed manifest are.
pub struct Asked<'a> {
    pub device: &'a str,
    pub outside: &'a str,
    /// The folder the images' paths are below; none: the manifest's `[images] dir`, beside the manifest.
    pub images_dir: Option<&'a str>,
    /// The manifest as landed: an image declared there in the same words is not read again.
    pub unchanged_in: Option<&'a str>,
    /// Say every pass, not only what failed or is not known.
    pub verbose: bool,
}

/// What one reading found.
enum Found {
    Pass(String),
    Fail(String),
    /// Not known here: what would answer it is absent.
    Skip(String),
}

/// One `[images.NAME]` of the manifest.
struct Image<'a> {
    name: &'a str,
    path: &'a str,
    sha256: &'a str,
    recipe: bool,
}

/// What the manifest and the outside table say of the images' names.
struct Names<'a> {
    /// `[kernels] test`
    test: Vec<&'a str>,
    /// `(image, who names it)`: a procedure's `image`, another image's recipe `control`
    users: Vec<(&'a str, String)>,
    /// the outside table's rows
    excused: Option<&'a Table>,
    /// the outside table's file, for the messages
    outside: &'a str,
}

/// Read the manifest and the outside table, and say what each declared image lacks: `(text, ok)`.
pub fn check(asked: &Asked) -> (String, bool) {
    let tables = (
        read_table(asked.device),
        read_table(asked.outside),
        asked.unchanged_in.map(read_table).transpose(),
    );
    let (manifest, excuses, landed) = match tables {
        (Ok(m), Ok(o), Ok(l)) => (m, o, l),
        (Err(e), _, _) | (_, Err(e), _) | (_, _, Err(e)) => {
            return (format!("fail {NAME} {e}\n"), false)
        }
    };
    let images = declared_images(&manifest);
    let names = Names {
        test: test_list(&manifest),
        users: other_users(&manifest),
        excused: excuses.get("outside").and_then(Value::as_table),
        outside: asked.outside,
    };

    let mut found = Vec::new();
    for image in &images {
        found.push(declared_whole(image));
        found.push(named_or_excused(image, &names));
    }
    found.extend(every_test_name_is_declared(&names.test, &images));
    for (name, row) in names.excused.into_iter().flatten() {
        found.extend(excuse_still_holds(name, row, &images, &names));
    }
    let changed = changed_since(&images, &manifest, landed.as_ref());
    found.extend(sums_lines_agree(
        &changed,
        &images_folder(&manifest, asked.device, asked.images_dir),
    ));
    report(&found, asked.verbose)
}

/// The image says where it is and what its bytes are.
fn declared_whole(image: &Image) -> Found {
    let name = image.name;
    if image.path.is_empty() {
        Found::Fail(format!("{name}: declares no path"))
    } else if image.sha256.is_empty() {
        Found::Fail(format!("{name}: declares no sha256"))
    } else {
        Found::Pass(format!("{name}: declares its path and sha256"))
    }
}

/// Who names the image, when something does: the test list, a procedure, another image's recipe, or its
/// path says it is never booted.
fn named_by(image: &Image, names: &Names) -> Option<String> {
    let name = image.name;
    if names.test.contains(&name) {
        Some("in [kernels] test".to_string())
    } else if let Some((_, user)) = names.users.iter().find(|(n, _)| *n == name) {
        Some(format!("outside [kernels] test, named by {user}"))
    } else if image.path.starts_with(UNBOOTABLE) {
        Some(format!("outside [kernels] test, its path is {UNBOOTABLE}"))
    } else {
        None
    }
}

/// Something names the image, or it is kept unnamed for a reason.
fn named_or_excused(image: &Image, names: &Names) -> Found {
    let (name, outside) = (image.name, names.outside);
    if let Some(by) = named_by(image, names) {
        Found::Pass(format!("{name}: {by}"))
    } else if names.excused.is_some_and(|e| e.contains_key(name)) {
        Found::Pass(format!(
            "{name}: outside [kernels] test, excused by {outside}"
        ))
    } else {
        Found::Fail(format!("{name}: not in [kernels] test and named by no procedure's image or recipe's control, so no run can name it: add it to the list, or to {outside} with why it stays outside"))
    }
}

/// A name the test list holds is a declared image: a run that names it finds it.
fn every_test_name_is_declared(test: &[&str], images: &[Image]) -> Vec<Found> {
    test.iter()
        .filter(|t| !images.iter().any(|i| i.name == **t))
        .map(|t| {
            Found::Fail(format!(
                "{t}: in [kernels] test but no [images.{t}] declares it"
            ))
        })
        .collect()
}

/// An excuse names a declared image that nothing names, and says why.
fn excuse_still_holds(name: &str, row: &Value, images: &[Image], names: &Names) -> Vec<Found> {
    let outside = names.outside;
    let mut found = Vec::new();
    let why = row.get("why").and_then(Value::as_str).unwrap_or("");
    if why.trim().is_empty() {
        found.push(Found::Fail(format!(
            "{name}: the excuse has no why in {outside}"
        )));
    }
    match images.iter().find(|i| i.name == name) {
        None => found.push(Found::Fail(format!(
            "{name}: excused in {outside} but the manifest declares no such image: remove the row"
        ))),
        Some(image) => {
            if let Some(by) = named_by(image, names) {
                found.push(Found::Fail(format!(
                    "{name}: excused in {outside} but {by}: remove the row"
                )));
            }
        }
    }
    found
}

/// Every seed image's SHA256SUMS line is the sha256 the manifest declares for it.
fn sums_lines_agree(images: &[&Image], folder: &Path) -> Vec<Found> {
    if !folder.is_dir() {
        return vec![Found::Skip(format!(
            "the images folder {} is not here: the SHA256SUMS lines are not known (on the lab: --images-dir)",
            folder.display()
        ))];
    }
    images
        .iter()
        .filter(|i| !i.recipe && !i.path.is_empty())
        .map(|i| sums_line_agrees(i, folder))
        .collect()
}

fn sums_line_agrees(image: &Image, folder: &Path) -> Found {
    let name = image.name;
    let file = folder.join(image.path);
    let dir = file.parent().unwrap_or(folder);
    let base = file.file_name().and_then(|n| n.to_str()).unwrap_or("");
    match sums_line(dir, base) {
        Err(e) => Found::Fail(format!(
            "{name}: {e} (SHA256SUMS: a seed image's checksum is the line beside it)"
        )),
        Ok(sum) if sum == image.sha256 => Found::Pass(format!(
            "{name}: its SHA256SUMS line is the declared sha256"
        )),
        Ok(sum) => Found::Fail(format!(
            "{name}: its SHA256SUMS line in {} says {sum}, the manifest declares {}",
            dir.display(),
            image.sha256
        )),
    }
}

/// The sum the SHA256SUMS line for `name` records, from the SHA256SUMS* files in `dir`, read in name order.
/// A file that cannot be read, or two lines for the name that differ, is an error. The one reading of such
/// a line: the run's step (procedures/steps/src/host.rs, `image_is_the_built_one`) asks it here.
pub fn sums_line(dir: &Path, name: &str) -> Result<String, String> {
    let mut files: Vec<PathBuf> = fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy().starts_with("SHA256SUMS"))
        .map(|e| e.path())
        .collect();
    files.sort();
    let mut sums: Vec<String> = Vec::new();
    for file in &files {
        let text = fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
        sums.extend(text.lines().filter_map(|l| sum_for(l, name)));
    }
    sums.dedup();
    match sums.as_slice() {
        [] => Err(format!(
            "no SHA256SUMS line for {name} in {}",
            dir.display()
        )),
        [one] => Ok(one.clone()),
        many => Err(format!(
            "the SHA256SUMS files in {} say {} different sums for {name}",
            dir.display(),
            many.len()
        )),
    }
}

/// The sum of a `SUM  NAME` (or `SUM *NAME`) line, when the line is about `name`.
fn sum_for(line: &str, name: &str) -> Option<String> {
    let mut fields = line.split_whitespace();
    let sum = fields.next()?;
    (fields.last()?.trim_start_matches('*') == name).then(|| sum.to_string())
}

fn tables_of<'a>(manifest: &'a Table, key: &str) -> impl Iterator<Item = (&'a String, &'a Value)> {
    manifest
        .get(key)
        .and_then(Value::as_table)
        .into_iter()
        .flatten()
}

fn declared_images(manifest: &Table) -> Vec<Image<'_>> {
    tables_of(manifest, "images")
        .filter(|(_, image)| image.is_table())
        .map(|(name, image)| Image {
            name,
            path: text_of(image, "path"),
            sha256: text_of(image, "sha256"),
            recipe: image.get("recipe").is_some(),
        })
        .collect()
}

fn text_of<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

fn test_list(manifest: &Table) -> Vec<&str> {
    manifest
        .get("kernels")
        .and_then(|k| k.get("test"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect()
}

/// Who else names an image, as `(image, user)`: a `[procedures.NAME]`'s `image`, or another image's recipe
/// `control` - the two keys of the manifest that hold an image's name.
fn other_users(manifest: &Table) -> Vec<(&str, String)> {
    let by_procedures = tables_of(manifest, "procedures")
        .map(|(procedure, table)| (text_of(table, "image"), format!("[procedures.{procedure}]")));
    let by_recipes = tables_of(manifest, "images")
        .filter_map(|(image, table)| Some((image, table.get("recipe")?)))
        .map(|(image, recipe)| (image, text_of(recipe, "control")))
        .filter(|(image, control)| image.as_str() != *control)
        .map(|(image, control)| (control, format!("[images.{image}.recipe]")));
    by_procedures
        .chain(by_recipes)
        .filter(|(named, _)| !named.is_empty())
        .collect()
}

/// The folder the images' paths are below: the one named, else the manifest's `[images] dir` beside it.
fn images_folder(manifest: &Table, device: &str, named: Option<&str>) -> PathBuf {
    if let Some(dir) = named {
        return PathBuf::from(dir);
    }
    let dir = manifest
        .get("images")
        .map(|i| text_of(i, "dir"))
        .unwrap_or("");
    Path::new(device)
        .parent()
        .unwrap_or(Path::new(""))
        .join(dir)
}

/// The images whose `[images.NAME]` differs from the landed manifest's, or all of them when none is named:
/// the images are outside git, so a landing answers for the lines of what it declares, not for another
/// session's rebuild that has not landed yet.
fn changed_since<'a, 'b>(
    images: &'b [Image<'a>],
    manifest: &Table,
    landed: Option<&Table>,
) -> Vec<&'b Image<'a>> {
    let table_of = |m: &Table, name: &str| m.get("images").and_then(|i| i.get(name)).cloned();
    images
        .iter()
        .filter(|i| landed.is_none_or(|l| table_of(l, i.name) != table_of(manifest, i.name)))
        .collect()
}

fn report(found: &[Found], verbose: bool) -> (String, bool) {
    let count = |f: fn(&Found) -> bool| found.iter().filter(|x| f(x)).count();
    let passed = count(|f| matches!(f, Found::Pass(_)));
    let failed = count(|f| matches!(f, Found::Fail(_)));
    let mut out = String::new();
    for f in found {
        let (word, text) = match f {
            Found::Pass(_) if !verbose => continue,
            Found::Pass(t) => ("pass", t),
            Found::Fail(t) => ("fail", t),
            Found::Skip(t) => ("skip", t),
        };
        out.push_str(&format!("{word} {NAME} {text}\n"));
    }
    let word = if failed == 0 { "pass" } else { "fail" };
    out.push_str(&format!(
        "{word} {NAME} {passed} readings pass, {failed} fail\n"
    ));
    (out, failed == 0)
}

fn read_table(path: &str) -> Result<Table, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))?;
    text.parse::<Table>()
        .map_err(|e| format!("cannot parse {path}: {e}"))
}
