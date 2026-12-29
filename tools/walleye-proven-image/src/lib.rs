//! What a proven-N image that brings one unproven part up must say, read from text: the functional core of
//! walleye-proven-image (the reading of the kernel clone, the built folder and the root is main.rs's).
//!
//! The model (docs decision 2026-12-01-bringup-on-the-composed-base, points 1 and 2): the kernel is the list
//! proven plus the part's topics, tagged int/walleye/proven/v7.3/N (N counts kernels, an image's number counts
//! compositions: an image proven-M of a later number whose step changes no kernel stands on the same tag,
//! keeping an earlier image's kernel, and one whose step changes it stands on the next tag after the earlier
//! images'); the root is the proven parts, each with
//! the run that proved it, plus that ONE part, which its composition calls `unproven` (lab-tools
//! health/suite/checks/base/96-composed-base.sh reads the file and fails two). The lab names the part an
//! image brings up as `unproven_part` in its `[images.NAME]` table of device.toml, and the part's kernel
//! `topics` in its row of tests/host/proven-images.toml: entries of the list, `trying` until a run proves the
//! kernel half and known-good by that run after, while the root part stays unproven. A Debian image whose step
//! is a change of the kernel alone has no root part: its row names the topics, and its table no `unproven_part`.
//!
//! An image's pack is found by its content ([`Pack`]): where its table declares the root's sum, in the folder of
//! its built folder that sum names, so that a new pack never lands on one a run may be reading.
//!
//! The UFS part's own facts are the unit [`ufs`]: the purge guard (topic/ufs-match-android) and a root and a
//! first-run plan that write nothing to the card (the author's stage go, item
//! walleye-ufs-on-the-base-stage-go: step 1 reads, never writes).

use std::path::{Path, PathBuf};
use toml::{Table, Value};

mod packs;

/// The tag stem of the list proven: `int/walleye/proven/v7.3/N` (kernel/topics.toml's tag template).
pub const TAG_STEM: &str = "int/walleye/proven/v7.3/";

/// One `[images.proven-N]` of device.toml.
#[derive(Debug, PartialEq)]
pub struct Image {
    pub name: String,
    pub kernel_tag: String,
    pub sha256: String,
    /// The sum of the root packed for this image (`[images.NAME] root_sha256`), when it declares one.
    pub root_sha256: Option<String>,
    /// The N of the tag, which counts kernels and ends the release. The name's N counts compositions: the
    /// same number, or a later one of an image that [`Image::keeps_kernel_of`] an earlier one.
    pub tag_number: u32,
    /// The earlier image of this tag whose kernel this one keeps, when its row of [`TOLD`] names one.
    pub keeps_kernel_of: Option<Kept>,
    /// Where its pack lies in its built folder.
    pub pack: Pack,
    /// The root part this image brings up (`[images.NAME] unproven_part`), when it brings one.
    pub unproven_part: Option<String>,
    /// The parts it brings with it, as its row of [`TOLD`] names them ([`UNPROVEN_WITH`]).
    pub unproven_with: Vec<String>,
    /// The kernel topics of that part, as its row of [`TOLD`] names them.
    pub part_topics: Vec<String>,
    /// The topics the rows of later images name and this one's does not: they stand in the list for those
    /// images, not for this one, whose tag need not hold them.
    pub later_topics: Vec<String>,
    /// The part's check as this image's root was packed with it, a file of the lab its row of [`TOLD`]
    /// names (`check_as_packed`) once the lab's check has changed since; none while the root holds the lab's.
    pub check_as_packed: Option<String>,
    /// A Debian image's composition file as its root was packed, a file of the lab its row names ([`AS_PACKED`]).
    pub composition_as_packed: Option<String>,
    /// A Debian image's built folder for a kernel of its own, as its row names it ([`KERNEL_BUILT`]).
    pub kernel_built: Option<String>,
}

fn text_of<'a>(t: &'a Table, key: &str) -> Option<&'a str> {
    t.get(key).and_then(Value::as_str)
}

/// Where the lab says what an image has beyond its `[images.NAME]` table, which the device manifest has no key
/// for: the kernel topics of the part it brings up, its first run's plan and the declared steps' plan.
pub const TOLD: &str = "tests/host/proven-images.toml";

/// A key a row of [`TOLD`] held until the manifest had one, and the key of `[images.NAME]` it is now.
const MOVED_TO_THE_MANIFEST: [(&str, &str); 2] = [
    ("unproven_part", "unproven_part"),
    ("steps_rootfs_sha256", "root_sha256"),
];

/// The key of a row of [`TOLD`] for an image packed before a pack's folder was named by its root's content:
/// its pack lies in `pack/` though its root is declared.
const PACKED_BESIDE: &str = "pack_beside";

/// The key of a row of [`TOLD`] that makes its image a Debian one: the folder tools/walleye-debian-root kept it in, below the folder the
/// built folders stand in (`debian-root/root/<12 hex>`). That pack holds its images, ramdisk and SHA256SUMS, no `parts/` and no
/// pack.log: its kernel and dtb are those of the image it keeps ([`KEEPS`]), and its root composes the `debian` composition.
const DEBIAN_PACK: &str = "debian_pack";

/// The key of a row of [`TOLD`] that names a file of the lab holding the composition file of a Debian image's root: what that root is
/// held to once the Debian tool packs another image.
const AS_PACKED: &str = "composition_as_packed";

/// The key of a row of [`TOLD`] for an image whose name is not a proven one (a Debian image no run has proved): the
/// proven number it takes once one does, by which its tag and its topics are read.
const COUNTS_AS: &str = "counts_as";

/// The key of a Debian image's row for a kernel of its own: the built folder, below the folder the built folders
/// stand in, whose `parts/` hold its kernel and dtb.
const KERNEL_BUILT: &str = "kernel_built";

/// The key of a row of [`TOLD`] for the parts the unproven part brings with it, each `unproven` in the root beside
/// it: those `osfact pack` names in its `brought up:` line. osfact's rule, held when it packs, is that they are one
/// change; here they are only the lines the root is to have.
const UNPROVEN_WITH: &str = "unproven_with";

/// The number of an image: its proven name's, else its row's [`COUNTS_AS`].
fn number_of(told: &Table, name: &str) -> Option<u32> {
    proven_number(name).or_else(|| {
        let said = told.get(name)?.get(COUNTS_AS)?.as_integer()?;
        u32::try_from(said).ok()
    })
}

/// The folder a row names with `key`: a plain path below, no `..` and not absolute.
fn plain_folder(value: &Value, name: &str, key: &str) -> Result<String, String> {
    value
        .as_str()
        .filter(|f| {
            f.split('/')
                .all(|part| !part.is_empty() && part != "." && part != "..")
        })
        .map(str::to_string)
        .ok_or(format!(
            "{name}'s row in {TOLD}: {key} is not a plain folder below the built folders"
        ))
}

/// Where an image's pack lies in its built folder.
#[derive(Debug, PartialEq)]
pub enum Pack {
    /// `pack/`, its sums (SHA256SUMS) and its pack's log beside it in the built folder: an image whose root the
    /// manifest does not declare, or one its row says was packed so.
    Beside,
    /// `root/<12 hex>/`, the folder osfact named by its image set's content whose set names the declared root
    /// ([`packs::named`]), its sums and log inside it: a new pack never lands on an old one, which a run may be
    /// reading.
    ByContent { root: String, boot: String },
    /// A Debian image's folder, as its row names it ([`DEBIAN_PACK`]), beside the built folders; its sums inside it.
    Debian { folder: String },
}

/// The sum of the root packed for a declared image (`[images.NAME] root_sha256`), where it declares one: 64
/// lowercase hex digits.
fn declared_root(row: &Table, name: &str) -> Result<Option<String>, String> {
    let Some(root) = row.get("root_sha256") else {
        return Ok(None);
    };
    let hex = |c: char| c.is_ascii_digit() || ('a'..='f').contains(&c);
    root.as_str()
        .filter(|r| r.len() == 64 && r.chars().all(hex))
        .map(|r| Some(r.to_string()))
        .ok_or(format!(
            "[images.{name}] root_sha256 is not 64 lowercase hex digits"
        ))
}

impl Pack {
    /// The pack of the image `name` of the declared root `root` and boot image `boot`: found by what its set
    /// names, but for an image with no declared root and one whose row of [`TOLD`] says [`PACKED_BESIDE`].
    fn of(root: Option<&str>, boot: &str, told: &Table, name: &str) -> Result<Pack, String> {
        if let Some(value) = told.get(name).and_then(|row| row.get(DEBIAN_PACK)) {
            return Ok(Pack::Debian {
                folder: plain_folder(value, name, DEBIAN_PACK)?,
            });
        }
        let beside = match told.get(name).and_then(|row| row.get(PACKED_BESIDE)) {
            None => false,
            Some(value) => value.as_bool().ok_or(format!(
                "{name}'s row in {TOLD}: {PACKED_BESIDE} is not true or false"
            ))?,
        };
        Ok(match root {
            Some(root) if !beside => Pack::ByContent {
                root: root.to_string(),
                boot: boot.to_string(),
            },
            _ => Pack::Beside,
        })
    }

    /// The folder of the pack's files, as it is named: below the built folder `build`, and a Debian image's below
    /// the folder the built folders stand in. A pack found by its content and not there is said by its root.
    pub fn folder_in(&self, build: &Path) -> String {
        match self {
            Pack::Beside => "pack".to_string(),
            Pack::ByContent { root, boot } => match packs::named(&build.join("root"), root, boot) {
                Ok(Some(name)) => format!("root/{name}"),
                _ => format!("root/<pack of rootfs {}>", root.get(..12).unwrap_or(root)),
            },
            Pack::Debian { folder } => folder.clone(),
        }
    }

    /// Why which folder is the pack of the built folder `build` cannot be told, where it cannot.
    pub fn told_apart_in(&self, build: &Path) -> Result<(), String> {
        match self {
            Pack::ByContent { root, boot } => {
                packs::named(&build.join("root"), root, boot).map(|_| ())
            }
            _ => Ok(()),
        }
    }

    /// The folder of the pack's files for the image whose built folder is `build`.
    pub fn dir_in(&self, build: &Path) -> PathBuf {
        match self {
            Pack::Debian { folder } => build.parent().unwrap_or(build).join(folder),
            _ => build.join(self.folder_in(build)),
        }
    }

    /// The folder that holds its SHA256SUMS (and, of an osfact pack, pack.log): the built folder for `pack/`, the pack's own else.
    pub fn records_in(&self, build: &Path) -> PathBuf {
        match self {
            Pack::Beside => build.to_path_buf(),
            Pack::ByContent { .. } | Pack::Debian { .. } => self.dir_in(build),
        }
    }
}

impl Image {
    /// Whether this is a Debian image ([`DEBIAN_PACK`]).
    pub fn is_debian(&self) -> bool {
        matches!(self.pack, Pack::Debian { .. })
    }
}

/// A declared image whose kernel another keeps: its name, the boot image it declares, where its pack lies and,
/// for a Debian image of a kernel of its own, the built folder its row names for that kernel.
#[derive(Debug, PartialEq)]
pub struct Kept {
    pub name: String,
    pub sha256: String,
    pub pack: Pack,
    pub kernel_built: Option<String>,
}

/// The key of a row of [`TOLD`] that names the image whose kernel this one keeps.
const KEEPS: &str = "keeps_kernel_of";

/// The N of a proven image's name: proven-N, or a variant proven-N-WORD of it.
fn proven_number(name: &str) -> Option<u32> {
    let rest = name.strip_prefix("proven-")?;
    let number: u32 = rest.split('-').next()?.parse().ok()?;
    // written as the number is: no sign, no leading zero
    let after = rest.strip_prefix(&number.to_string())?;
    let word = |word: &str| {
        word.starts_with(|c: char| c.is_ascii_lowercase())
            && word
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
    };
    (after.is_empty() || after.strip_prefix('-').is_some_and(word)).then_some(number)
}

/// A declared image's table.
fn declared_row<'a>(manifest: &'a Table, name: &str) -> Result<&'a Table, String> {
    manifest
        .get("images")
        .and_then(|i| i.get(name))
        .and_then(Value::as_table)
        .ok_or(format!("device.toml declares no [images.{name}]"))
}

/// The image `name`, on `tag` of the number `of_the_tag`, keeps the kernel of `kept`: an image past its tag's
/// number (a proven-N name's, or a try's `counts_as`), and a declared proven image of that same tag and of an
/// earlier number than its own. That the built
/// kernels are the same is the reading of the built folders (read.rs).
fn kept_kernel(
    manifest: &Table,
    told: &Table,
    name: &str,
    (tag, of_the_tag): (&str, u32),
    kept: &str,
) -> Result<Kept, String> {
    let said = format!("[images.{name}]'s row in {TOLD} says {KEEPS} = \"{kept}\"");
    let number = number_of(told, name).filter(|n| *n > of_the_tag).ok_or(format!(
        "{said}: the key is for an image whose number is past its tag's, and {name} on {tag} is not one"
    ))?;
    let row = declared_row(manifest, kept).map_err(|why| format!("{said}: {why}"))?;
    if !proven_number(kept).is_some_and(|n| n < number) {
        return Err(format!(
            "{said}: {kept} is not a proven image of an earlier number than {name}"
        ));
    }
    let kept_tag = text_of(row, "kernel_tag").unwrap_or("");
    if kept_tag != tag {
        return Err(format!(
            "{said}: [images.{kept}] is on {kept_tag}, not on {tag}"
        ));
    }
    let sha256 = text_of(row, "sha256").ok_or(format!("[images.{kept}] has no sha256"))?;
    let kernel_built = told
        .get(kept)
        .and_then(|row| row.get(KERNEL_BUILT))
        .map(|folder| plain_folder(folder, kept, KERNEL_BUILT))
        .transpose()?;
    Ok(Kept {
        name: kept.to_string(),
        sha256: sha256.to_string(),
        pack: Pack::of(declared_root(row, kept)?.as_deref(), sha256, told, kept)?,
        kernel_built,
    })
}

/// The tag number of each declared proven image of a proven-N name, with that N: `(N, tag number)`.
fn declared_proven(manifest: &Table) -> Vec<(u32, u32)> {
    manifest
        .get("images")
        .and_then(Value::as_table)
        .into_iter()
        .flatten()
        .filter_map(|(name, row)| {
            let tag = row.as_table().and_then(|row| text_of(row, "kernel_tag"))?;
            Some((proven_number(name)?, tag_number(tag)?))
        })
        .collect()
}

/// The number N of a tag of the list proven ([`TAG_STEM`] and N).
fn tag_number(tag: &str) -> Option<u32> {
    tag.strip_prefix(TAG_STEM)?.parse().ok()
}

/// The declared tries: the images whose row of [`TOLD`] says which number they count as ([`COUNTS_AS`]), with
/// that N and their tag's number: `(N, tag number)`.
fn declared_tries(manifest: &Table, told: &Table) -> Vec<(u32, u32)> {
    told.keys()
        .filter(|name| proven_number(name).is_none())
        .filter_map(|name| Some((number_of(told, name)?, declared_tag(manifest, name)?)))
        .collect()
}

/// The number of the tag a declared image is on; none for an image device.toml does not declare.
fn declared_tag(manifest: &Table, name: &str) -> Option<u32> {
    tag_number(text_of(declared_row(manifest, name).ok()?, "kernel_tag")?)
}

/// The next tag for an image of the number `number` declared on `tag`: after the highest tag of the images of an
/// earlier number, and after the declared tries of this number that follow it one by one below `tag` (a try that
/// was not proven holds its tag: it is not used again for another kernel; a try that skipped a tag holds none);
/// none when no earlier proven image is declared.
fn next_tag(manifest: &Table, told: &Table, number: u32, tag: u32) -> Option<u32> {
    let earlier = declared_proven(manifest).into_iter();
    let proven = earlier
        .filter(|(n, _)| *n < number)
        .map(|(_, tag)| tag)
        .max()?;
    let mut tries: Vec<u32> = declared_tries(manifest, told)
        .into_iter()
        .filter(|(n, tried)| *n == number && *tried < tag)
        .map(|(_, tried)| tried)
        .collect();
    tries.sort_unstable();
    let held = tries.into_iter().fold(proven, |held, tried| {
        if held.checked_add(1) == Some(tried) {
            tried
        } else {
            held
        }
    });
    held.checked_add(1)
}

/// The image `name`, of the number `number`, stands on the tag `tag` with a kernel of its own: the next tag
/// after the earlier images' (with no earlier one declared, the tag of its number), never past its number; a
/// variant stands on its proven-N's tag where that image is declared, and a try of that number on that tag or
/// one below it (it was made before).
fn on_its_tag(manifest: &Table, told: &Table, name: &str, number: u32, tag: u32) -> bool {
    let base = format!("proven-{number}");
    let base_tag = declared_row(manifest, &base)
        .ok()
        .and_then(|row| text_of(row, "kernel_tag"));
    let tried_before = proven_number(name).is_none()
        && base_tag.and_then(tag_number).is_some_and(|base| tag < base);
    if name != base && !tried_before && base_tag.is_some_and(|t| t != format!("{TAG_STEM}{tag}")) {
        return false;
    }
    tag <= number && next_tag(manifest, told, number, tag).map_or(tag == number, |next| tag == next)
}

/// The layer's tag (what osfact writes into the root it packs) fits the image of `number` on `tag`: it is that
/// tag, or the tag of a declared proven image of a later number - that image's root is the one packed now, and
/// this one's stands built (its composition file is read against its own tag).
fn layer_fits(manifest: &Table, layer: &str, number: u32, tag: &str) -> bool {
    layer == tag
        || declared_proven(manifest)
            .into_iter()
            .any(|(n, t)| n > number && layer == format!("{TAG_STEM}{t}"))
}

/// The topics the rows of [`TOLD`] name for later images: those of a later number than `number`, and the later
/// tries of this number, on a tag above `tag`.
fn topics_after(manifest: &Table, told: &Table, number: u32, tag: u32) -> Vec<String> {
    // the pair orders them: a later number whatever its tag (declared or not), this number only on a higher tag
    let later = told.iter().filter(|(name, _)| {
        number_of(told, name)
            .is_some_and(|n| (n, declared_tag(manifest, name)) > (number, Some(tag)))
    });
    let mut topics: Vec<String> = Vec::new();
    for topic in later.flat_map(|(name, _)| topics_of(told, name)) {
        if !topics.contains(&topic) {
            topics.push(topic);
        }
    }
    topics
}

/// The topics an image's row of [`TOLD`] names.
fn topics_of(told: &Table, name: &str) -> Vec<String> {
    names_of(told, name, "topics")
}

/// The names a row of [`TOLD`] lists under `key`; none where it has no such key.
fn names_of(told: &Table, name: &str, key: &str) -> Vec<String> {
    told.get(name)
        .and_then(|row| row.get(key))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect()
}

/// The image as the manifest declares it: a tag of the list proven that is the next after the earlier images'
/// (proven-N, or a variant proven-N-WORD on proven-N's tag: the same kernel under another ramdisk; never past N),
/// or, for an image past its tag's number whose row of [`TOLD`] names the image whose kernel it keeps, that
/// image's tag. The manifest's `[layer.kernel] tag` is the same tag, or a later image's. The part it brings up
/// and the sum of its root are its table's `unproven_part` and `root_sha256`; a row of [`TOLD`] that still says
/// either is refused, so each is said once.
pub fn image(manifest: &Table, told: &Table, name: &str) -> Result<Image, String> {
    let row = declared_row(manifest, name)?;
    for (key, is) in MOVED_TO_THE_MANIFEST {
        if told.get(name).is_some_and(|row| row.get(key).is_some()) {
            return Err(format!(
                "{name}'s row in {TOLD} says {key}: it is said once, as [images.{name}] {is} in device.toml"
            ));
        }
    }
    let kernel_tag =
        text_of(row, "kernel_tag").ok_or(format!("[images.{name}] has no kernel_tag"))?;
    let sha256 = text_of(row, "sha256").ok_or(format!("[images.{name}] has no sha256"))?;
    let tag_number: u32 = kernel_tag
        .strip_prefix(TAG_STEM)
        .and_then(|n| n.parse().ok())
        .ok_or(format!(
            "[images.{name}] kernel_tag {kernel_tag} is not {TAG_STEM}N"
        ))?;
    let number = number_of(told, name);
    let kernel_built = told
        .get(name)
        .and_then(|row| row.get(KERNEL_BUILT))
        .map(|folder| plain_folder(folder, name, KERNEL_BUILT))
        .transpose()?;
    let keeps_kernel_of = match told_of(told, name, KEEPS) {
        Some(kept) => Some(kept_kernel(
            manifest,
            told,
            name,
            (kernel_tag, tag_number),
            &kept,
        )?),
        // a kernel of its own, on the next tag after the earlier images' (a variant of the tag's image,
        // proven-4-lease, is the same kernel under another ramdisk)
        None if number.is_some_and(|n| on_its_tag(manifest, told, name, n, tag_number)) => None,
        None => {
            return Err(format!(
                "[images.{name}] names the tag {kernel_tag}: the image of that tag is proven-{tag_number}, or a variant proven-{tag_number}-WORD; a later image stands on it only by keeping an earlier image's kernel ({KEEPS}), or, with a kernel of its own, on the next tag after the earlier images'"
            ))
        }
    };
    // an accepted image has a number: each way above asked for it
    let number = number.ok_or(format!("{name} is not a proven image's name"))?;
    let layer = manifest
        .get("layer")
        .and_then(|l| l.get("kernel"))
        .and_then(|k| k.get("tag"))
        .and_then(Value::as_str)
        .unwrap_or("");
    let root_sha256 = declared_root(row, name)?;
    let pack = Pack::of(root_sha256.as_deref(), sha256, told, name)?;
    if matches!(pack, Pack::Debian { .. }) && keeps_kernel_of.is_none() && kernel_built.is_none() {
        return Err(format!(
            "{name}'s row in {TOLD} says {DEBIAN_PACK} and neither {KEEPS} nor {KERNEL_BUILT}: a Debian pack has no kernel parts of its own"
        ));
    }
    let says = |key| told.get(name).is_some_and(|row| row.get(key).is_some());
    if !matches!(pack, Pack::Debian { .. }) && (says(COUNTS_AS) || says(KERNEL_BUILT)) {
        return Err(format!(
            "{name}'s row in {TOLD} says {COUNTS_AS} or {KERNEL_BUILT}: they are a Debian image's ({DEBIAN_PACK})"
        ));
    }
    if says(KEEPS) && says(KERNEL_BUILT) {
        return Err(format!(
            "{name}'s row in {TOLD} says {KEEPS} and {KERNEL_BUILT}: an image has one kernel"
        ));
    }
    // a root packed for a Debian image's own kernel names that image's tag, not the layer's (osfact pack --image)
    if kernel_built.is_none() && !layer_fits(manifest, layer, number, kernel_tag) {
        return Err(format!(
            "[layer.kernel] tag is {layer}, the image's is {kernel_tag}: the root's composition would name another kernel"
        ));
    }
    Ok(Image {
        kernel_built,
        name: name.to_string(),
        kernel_tag: kernel_tag.to_string(),
        sha256: sha256.to_string(),
        root_sha256,
        tag_number,
        keeps_kernel_of,
        pack,
        unproven_part: text_of(row, "unproven_part").map(str::to_string),
        unproven_with: names_of(told, name, UNPROVEN_WITH),
        part_topics: topics_of(told, name),
        later_topics: topics_after(manifest, told, number, tag_number)
            .into_iter()
            .filter(|t| !topics_of(told, name).contains(t))
            .collect(),
        check_as_packed: told_of(told, name, "check_as_packed"),
        composition_as_packed: told_of(told, name, AS_PACKED),
    })
}

/// One value of an image's row in [`TOLD`].
pub fn told_of(told: &Table, name: &str, key: &str) -> Option<String> {
    told.get(name)
        .and_then(Value::as_table)
        .and_then(|row| text_of(row, key))
        .map(str::to_string)
}

/// One whole number of an image's row in [`TOLD`]; a value that is there and is none is refused.
pub fn told_number(told: &Table, name: &str, key: &str) -> Result<Option<i64>, String> {
    let row = told.get(name).and_then(Value::as_table);
    row.and_then(|row| row.get(key))
        .map(|value| {
            value.as_integer().ok_or(format!(
                "{name}'s row in {TOLD}: {key} is not a whole number"
            ))
        })
        .transpose()
}

/// The parts of the composition of one distribution, as the manifest's [[composition]] has them.
fn parts_of<'a>(manifest: &'a Table, distribution: &'a str) -> impl Iterator<Item = &'a Table> {
    let compositions = manifest.get("composition").and_then(Value::as_array);
    compositions
        .into_iter()
        .flatten()
        .filter_map(Value::as_table)
        .filter(move |c| text_of(c, "distribution") == Some(distribution))
        .filter_map(|c| c.get("part").and_then(Value::as_array))
        .flatten()
        .filter_map(Value::as_table)
}

/// The parts of a distribution's composition that have their run: `(name, run)`.
fn parts_with_runs(manifest: &Table, distribution: &str) -> Vec<(String, String)> {
    parts_of(manifest, distribution)
        .filter_map(|p| {
            Some((
                text_of(p, "name")?.to_string(),
                text_of(p, "run")?.to_string(),
            ))
        })
        .collect()
}

/// The proven parts of the Alpine composition, each with its run: `(name, run)`.
pub fn proven_parts(manifest: &Table) -> Vec<(String, String)> {
    parts_with_runs(manifest, "alpine")
}

/// Whether the image's packed root composes what it is to. An Alpine image: the Alpine composition's proven parts and its one unproven
/// part ([`composition_is`]). A Debian image the Debian tool packs now (`[procedures.walleye-debian-root] image`): the `debian`
/// composition's proven parts, its unproven part not among them though a run has proved it since. A Debian image built before the
/// tool moved to the next one, when the manifest's composition is that next image's: `as_packed`, the composition file its row keeps
/// ([`Image::composition_as_packed`]), byte for byte.
pub fn composes(
    manifest: &Table,
    text: &str,
    image: &Image,
    as_packed: Option<&str>,
) -> Result<String, String> {
    if !image.is_debian() {
        return composition_is(text, image, &proven_parts(manifest));
    }
    let packed_now = manifest
        .get("procedures")
        .and_then(|p| p.get("walleye-debian-root"))
        .and_then(|t| t.get("image"))
        .and_then(Value::as_str)
        .ok_or("device.toml has no [procedures.walleye-debian-root] image")?;
    if packed_now == image.name {
        let mut proven = parts_with_runs(manifest, "debian");
        proven.retain(|(name, _)| Some(name) != image.unproven_part.as_ref());
        return composition_is(text, image, &proven);
    }
    let kept = as_packed.ok_or(format!(
        "the tool packs {packed_now} now and {}'s row in {TOLD} names no {AS_PACKED}: nothing says what its root composed",
        image.name
    ))?;
    if text == kept {
        Ok(format!(
            "kernel {}, the composition is its kept file's byte for byte: it stands as it was packed (the tool packs {packed_now} now)",
            image.kernel_tag
        ))
    } else {
        Err(format!(
            "the root's composition is not its kept file's ({AS_PACKED})"
        ))
    }
}

/// One entry of `[lists.proven]`.
#[derive(Debug, PartialEq)]
pub enum Entry {
    /// Known-good: the commit a run proved, and that run (a research row's id, or several).
    Proven {
        branch: String,
        commit: String,
        run: String,
    },
    /// Still trying: a topic of the part being brought up, at its branch's tip.
    Trying { branch: String },
}

impl Entry {
    pub fn branch(&self) -> &str {
        match self {
            Entry::Proven { branch, .. } | Entry::Trying { branch } => branch,
        }
    }
}

/// The base a `backport/ITEM/BASE` branch's name gives. A topic/ or archive/ branch has none: a tag holds it
/// by its history alone.
pub fn backport_base(branch: &str) -> Option<&str> {
    branch
        .strip_prefix("backport/")?
        .rsplit_once('/')
        .map(|(_, base)| base)
}

/// The entries of `[lists.proven]` in kernel/topics.toml; a known-good entry without its commit or without
/// the run that proved it is refused.
pub fn proven_list(lists: &Table) -> Result<Vec<Entry>, String> {
    let entries = lists
        .get("lists")
        .and_then(|l| l.get("proven"))
        .and_then(|p| p.get("entries"))
        .and_then(Value::as_array)
        .ok_or("kernel/topics.toml has no [[lists.proven.entries]]")?;
    // a value that is there and empty says nothing: it is read as absent
    fn said<'a>(e: &'a Table, key: &str) -> Option<&'a str> {
        text_of(e, key).filter(|v| !v.trim().is_empty())
    }
    let list: Vec<Entry> = entries
        .iter()
        .filter_map(Value::as_table)
        .map(|e| {
            let branch = said(e, "branch")
                .ok_or("an entry of [lists.proven] has no branch")?
                .to_string();
            let (state, commit, run) = (
                said(e, "state"),
                text_of(e, "tested_commit"),
                text_of(e, "test_run"),
            );
            if commit.is_some_and(|c| c.trim().is_empty()) || run.is_some_and(|r| r.trim().is_empty()) {
                return Err(format!(
                    "{branch}: an empty tested_commit or test_run names no commit and no run"
                ));
            }
            match (state, commit, run) {
                (Some("known-good"), Some(c), Some(r)) => Ok(Entry::Proven {
                    branch,
                    commit: c.to_string(),
                    run: r.to_string(),
                }),
                (Some("trying"), None, None) => Ok(Entry::Trying { branch }),
                _ => Err(format!(
                    "{branch}: state {state:?} with tested_commit {commit:?} and test_run {run:?} is neither known-good with its commit and its run nor trying"
                )),
            }
        })
        .collect::<Result<_, String>>()?;
    match twice(list.iter().map(Entry::branch)) {
        Some(branch) => Err(format!("{branch} is an entry of [lists.proven] twice")),
        None => Ok(list),
    }
}

/// The first name that comes a second time.
fn twice<'a>(names: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let mut seen = Vec::new();
    names.into_iter().find(|n| {
        let again = seen.contains(n);
        seen.push(*n);
        again
    })
}

/// The kernel topics of the image's unproven part are the ones its row of [`TOLD`] names: each is an entry
/// of the list, trying until a run proves the kernel half or known-good by that run - the root part stays
/// the image's unproven one either way, as its packed composition says. No other entry is trying but the ones a
/// later image's row names, and an image that brings no part up names no topics - but for a Debian image with a
/// kernel of its own ([`Image::kernel_built`]): a change of the kernel alone brings no root part, so its topics
/// stand without one. (Which entries a later image
/// names are also not asked of this one's tag: read.rs tag_holds_every_topic, which says their names.) A named topic that is known-good is only checked to be an
/// entry of the list: which known-good entries are a part's is the row's word, read by no other check.
pub fn part_topics_fit(image: &Image, list: &[Entry]) -> Result<String, String> {
    let stray: Vec<&str> = list
        .iter()
        .filter(|e| matches!(e, Entry::Trying { .. }))
        .map(Entry::branch)
        .filter(|b| {
            !image
                .part_topics
                .iter()
                .chain(&image.later_topics)
                .any(|t| t == b)
        })
        .collect();
    // what the topics are of: the root part, or the image's own kernel when a change of the kernel alone brings none
    let what = match &image.unproven_part {
        Some(part) => format!("the unproven part {part}"),
        None if image.is_debian()
            && image.kernel_built.is_some()
            && !image.part_topics.is_empty()
            && image.unproven_with.is_empty() =>
        {
            "its own kernel, unproven,".to_string()
        }
        None => return no_part_fits(image, &stray),
    };
    // a Debian image keeps an earlier image's kernel (image()), so a part it brings up with no topics has no kernel half
    if image.part_topics.is_empty() && image.is_debian() && stray.is_empty() {
        return Ok(format!("{what} is the root's alone: no kernel topic"));
    }
    if image.part_topics.is_empty() {
        return Err(format!(
            "{} brings up {what}, but its row in {TOLD} names no topics",
            image.name
        ));
    }
    if let Some(topic) = twice(image.part_topics.iter().map(String::as_str)) {
        return Err(format!(
            "{}'s row in {TOLD} names the topic {topic} twice",
            image.name
        ));
    }
    if !stray.is_empty() {
        return Err(format!(
            "[lists.proven] has trying topics ({}) that {}'s row in {TOLD} does not name as its part's",
            stray.join(", "),
            image.name
        ));
    }
    let stands: Vec<String> = image
        .part_topics
        .iter()
        .map(|topic| match list.iter().find(|e| e.branch() == topic) {
            Some(Entry::Proven { run, .. }) => Ok(format!("{topic} (known-good by {run})")),
            Some(Entry::Trying { .. }) => Ok(format!("{topic} (trying)")),
            None => Err(format!(
                "{topic} is not an entry of [lists.proven], but {}'s row in {TOLD} names it a topic of {what}",
                image.name
            )),
        })
        .collect::<Result<_, _>>()?;
    Ok(format!("{what} has the topics {}", stands.join(", ")))
}

/// An image with no root part to bring up names no topics and has no trying one.
fn no_part_fits(image: &Image, stray: &[&str]) -> Result<String, String> {
    if !image.part_topics.is_empty() {
        Err(format!(
            "{0}'s row in {TOLD} names topics but [images.{0}] declares no unproven_part",
            image.name
        ))
    } else if !stray.is_empty() {
        Err(format!(
            "[lists.proven] has trying topics ({}), but [images.{}] declares no unproven_part",
            stray.join(", "),
            image.name
        ))
    } else {
        Ok("no unproven part and no trying topic".to_string())
    }
}

/// The root's composition file says the image's tag, every proven part with its run, the unproven part and each part
/// its row says it brings ([`Image::unproven_with`]) `unproven` - no other line.
pub fn composition_is(
    text: &str,
    image: &Image,
    proven: &[(String, String)],
) -> Result<String, String> {
    let mut want: Vec<String> = proven
        .iter()
        .map(|(name, run)| format!("part {name} {run}"))
        .collect();
    let mut brought = String::new();
    if let Some(part) = &image.unproven_part {
        let with = &image.unproven_with;
        want.extend(
            std::iter::once(part)
                .chain(with)
                .map(|p| format!("part {p} unproven")),
        );
        brought = match with.as_slice() {
            [] => format!(", {part} the one unproven"),
            with => format!(", {part} (with {}) the one unproven", with.join(", ")),
        };
    }
    want.push(format!("kernel {}", image.kernel_tag));
    want.sort();
    let mut have: Vec<String> = text.lines().map(str::to_string).collect();
    have.sort();
    if have == want {
        Ok(format!(
            "kernel {}, {} proven parts with their runs{brought}",
            image.kernel_tag,
            proven.len()
        ))
    } else {
        let lacking: Vec<&String> = want.iter().filter(|l| !have.contains(l)).collect();
        let extra: Vec<&String> = have.iter().filter(|l| !want.contains(l)).collect();
        Err(format!(
            "the root's composition lacks {lacking:?} and has {extra:?} beside what device.toml declares"
        ))
    }
}

/// The release a decompressed kernel says of itself: the word after `Linux version `.
pub fn release_in(kernel: &[u8]) -> Option<String> {
    const MARK: &[u8] = b"Linux version ";
    let at = kernel.windows(MARK.len()).position(|w| w == MARK)? + MARK.len();
    let end = kernel[at..].iter().position(|b| *b == b' ')?;
    String::from_utf8(kernel[at..at + end].to_vec()).ok()
}

/// A package's version in Alpine's installed database (`P:NAME` then `V:VERSION`), as its numbers.
pub fn apk_version(installed: &str, package: &str) -> Option<Vec<u32>> {
    let mut lines = installed
        .lines()
        .skip_while(|l| *l != format!("P:{package}"));
    lines.next()?;
    let version = lines.find_map(|l| l.strip_prefix("V:"))?;
    version
        .split('-')
        .next()?
        .split('.')
        .map(|n| n.parse().ok())
        .collect()
}

/// The UFS part's own facts.
pub mod ufs {
    use toml::{Table, Value};

    /// The part's name in parts/ and in the root's composition.
    pub const PART: &str = "ufs";
    /// The file the part places in the root and the lab's check it must equal.
    pub const CHECK_IN_ROOT: &str = "usr/lib/lpoco-health/device/base/ufs-sustained-read.sh";
    pub const CHECK_IN_LAB: &str = "tests/health/base/ufs-sustained-read.sh";

    /// The lab's file an image's root must hold as its check, byte for byte: the lab's check, or - for a
    /// root packed before that check changed - the copy kept as it was packed. A root already run on the
    /// phone is not repacked for a later change of the check; the next root carries it.
    pub fn check_of(image: &super::Image) -> &str {
        image.check_as_packed.as_deref().unwrap_or(CHECK_IN_LAB)
    }
    /// The first lpoco-health whose rc-status read is right for a oneshot (lab-tools #763): step 1 reads it.
    pub const HEALTH_AT_LEAST: [u32; 3] = [0, 59, 40];
    /// The warning ufshcd_purge_refused prints when it refuses (its format string, after `%s: `).
    pub const REFUSAL: &str = "purge refused on this device";

    /// The purge guard in drivers/ufs/core/ufshcd.c: the helper refuses set, clear and toggle of the purge
    /// flag, and both senders ask it - the flag path (ufshcd_query_flag) and the raw query UPIU - each
    /// answering -EPERM. What tests/host/ufs-match-android.sh counts, read here with the refusal itself.
    pub fn purge_guard(source: &str) -> Result<String, String> {
        let helper: Vec<&str> = source
            .lines()
            .skip_while(|l| !l.starts_with("static bool ufshcd_purge_refused("))
            .take_while(|l| *l != "}")
            .collect();
        if helper.is_empty() {
            return Err(
                "no ufshcd_purge_refused in the source: the tag is without topic/ufs-match-android"
                    .to_string(),
            );
        }
        for opcode in ["SET_FLAG", "CLEAR_FLAG", "TOGGLE_FLAG"] {
            let case = format!("case UPIU_QUERY_OPCODE_{opcode}:");
            if !helper.iter().any(|l| l.trim() == case) {
                return Err(format!("ufshcd_purge_refused does not refuse {opcode}"));
            }
        }
        // the two lines that say when the helper does NOT refuse, and the answer right after them, as the topic has them
        const UNLESS: [&str; 3] = [
            "if (idn != QUERY_FLAG_IDN_PURGE_ENABLE ||",
            "!(hba->dev_quirks & UFS_DEVICE_QUIRK_NO_PURGE))",
            "return false;",
        ];
        if !helper
            .windows(3)
            .any(|w| w.iter().map(|l| l.trim()).eq(UNLESS))
        {
            return Err("ufshcd_purge_refused does not start by letting through only another flag or a card without the NO_PURGE quirk".to_string());
        }
        if !helper.iter().any(|l| l.trim() == "return true;") {
            return Err("ufshcd_purge_refused never returns true".to_string());
        }
        let lines: Vec<&str> = source.lines().collect();
        let refusals = lines
            .windows(2)
            .filter(|w| w[0].contains("ufshcd_purge_refused(hba, ") && w[1].contains("-EPERM"))
            .count();
        if refusals != 2 {
            return Err(format!(
                "{refusals} senders ask ufshcd_purge_refused and answer -EPERM, want 2 (the flag path and the raw query UPIU)"
            ));
        }
        Ok("ufshcd_purge_refused refuses set, clear and toggle; the flag path and the raw query UPIU answer -EPERM".to_string())
    }

    /// Where a plan's command may send its output: nowhere, the RAM root's /tmp, and the way back's sysrq.
    const MAY_WRITE: [&str; 3] = ["/dev/null", "/tmp/", "/proc/sysrq-trigger"];
    /// The one reading that names the word purge: the kernel log searched for it.
    const READS_PURGE: &str = "grep -i -e ufs -e purge";
    /// Programs and words that change a disk, a mount or the phone's stored state.
    const WRITERS: [&str; 22] = [
        "flash",
        "erase",
        "format",
        "set_active",
        "mkfs",
        "mke2fs",
        "parted",
        "sgdisk",
        "gdisk",
        "fdisk",
        "blkdiscard",
        "fstrim",
        "wipefs",
        "purge",
        "mount ",
        "umount",
        "swapon",
        "losetup",
        "tee ",
        "dd ",
        "hdparm",
        "sg_",
    ];

    /// Why a command of a plan may write the card, when it may: it names a device file other than
    /// /dev/null, redirects to a place outside [`MAY_WRITE`], or names one of [`WRITERS`].
    pub fn command_writes(command: &str) -> Option<String> {
        let c = command.to_lowercase().replace(READS_PURGE, "grep");
        if let Some((at, _)) = c
            .match_indices("/dev/")
            .find(|(at, _)| !c[*at..].starts_with("/dev/null"))
        {
            let device: String = c[at..]
                .chars()
                .take_while(|ch| !ch.is_whitespace() && *ch != ';')
                .collect();
            return Some(format!("it names the device {device}"));
        }
        for (at, _) in c.match_indices('>') {
            let target = c[at + 1..].trim_start_matches('>').trim_start();
            if !target.starts_with('&') && !MAY_WRITE.iter().any(|ok| target.starts_with(ok)) {
                let to: String = target
                    .chars()
                    .take_while(|ch| !ch.is_whitespace() && *ch != ';')
                    .collect();
                return Some(format!("it redirects to `{to}`"));
            }
        }
        WRITERS
            .iter()
            .find(|w| c.contains(*w))
            .map(|w| format!("it names `{}`", w.trim()))
    }

    /// Every text a table holds, at any depth.
    fn texts(value: &Value, into: &mut Vec<String>) {
        match value {
            Value::String(s) => into.push(s.clone()),
            Value::Array(a) => a.iter().for_each(|v| texts(v, into)),
            Value::Table(t) => t.values().for_each(|v| texts(v, into)),
            _ => {}
        }
    }

    /// An image-install plan that only boots from memory: its steps are boot-from-ram, a push into /tmp and
    /// an enter by switch-root (into a tmpfs), and no text of it may write the card ([`command_writes`]).
    pub fn plan_writes_nothing(plan: &Table) -> Result<String, String> {
        let install = plan
            .get("install")
            .and_then(Value::as_table)
            .ok_or("the plan has no [install]")?;
        let steps = install
            .get("step")
            .and_then(Value::as_array)
            .ok_or("the plan has no [[install.step]]")?;
        let mut kinds = Vec::new();
        for step in steps.iter().filter_map(Value::as_table) {
            let of = |key: &str| step.get(key).and_then(Value::as_str).unwrap_or("");
            match of("do") {
                "boot-from-ram" => {}
                "push" if of("to").starts_with("/tmp/") => {}
                "push" => return Err(format!("the plan pushes to `{}`, not into /tmp", of("to"))),
                "enter" if of("how") == "switch-root" => {}
                "enter" => return Err("the plan enters its root otherwise than by switch-root into a tmpfs".to_string()),
                kind => return Err(format!("the plan's step `{kind}` is not boot-from-ram, push or enter: it may write the phone")),
            }
            kinds.push(of("do"));
        }
        if kinds.first() != Some(&"boot-from-ram") {
            return Err("the plan's first step is not boot-from-ram".to_string());
        }
        let mut all = Vec::new();
        texts(&Value::Table(install.clone()), &mut all);
        if let Some((text, why)) = all.iter().find_map(|t| Some((t, command_writes(t)?))) {
            let start: String = text.chars().take(60).collect();
            return Err(format!("the plan's `{start}` may write the card: {why}"));
        }
        Ok(format!(
            "the plan's steps are {} and no text of it names a device, a redirect outside /tmp or a writing program",
            kinds.join(", ")
        ))
    }

    /// The sha256 the plan declares for its image `name` (boot, root).
    pub fn plan_image(plan: &Table, name: &str) -> Option<String> {
        plan.get("install")?
            .get("image")?
            .as_array()?
            .iter()
            .filter_map(Value::as_table)
            .find(|i| i.get("name").and_then(Value::as_str) == Some(name))?
            .get("sha256")?
            .as_str()
            .map(str::to_string)
    }

    /// The root's fstab mounts nothing of the card: a line's device is Alpine's own cdrom or usbdisk (noauto),
    /// or a file system with no device (no `/` and no `=` in its first field).
    pub fn fstab_names_no_card(fstab: &str) -> Result<String, String> {
        let named = fstab.lines().map(str::trim).find(|l| {
            let device = l.split_whitespace().next().unwrap_or("");
            let alpines = ["/dev/cdrom", "/dev/usbdisk"].contains(&device) && l.contains("noauto");
            !l.is_empty()
                && !l.starts_with('#')
                && !alpines
                && (device.contains('/') || device.contains('='))
        });
        match named {
            Some(line) => Err(format!("the root's fstab names a device: {line}")),
            None => Ok("the root's fstab names no disk of the card".to_string()),
        }
    }
}

pub mod steps;
