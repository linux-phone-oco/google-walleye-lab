//! The imperative shell: each check reads the lab's files, the kernel clone, the built folder or the packed
//! root, and hands the text to the core (lib.rs). What a check would read and is not on this machine is a
//! skip - not known yet, never a pass.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use toml::{Table, Value};
use walleye_proven_image::{
    apk_version, backport_base, composes, image, part_topics_fit, proven_list, release_in, steps,
    told_number, told_of, ufs, Entry, Image, Kept, Pack, TOLD,
};

/// What one check found.
pub enum Found {
    Ok(String),
    Fail(String),
    /// Not known here: what would answer it is absent.
    Skip(String),
}

impl Found {
    pub fn line(&self, name: &str) -> String {
        match self {
            Found::Ok(said) => format!("ok   {name}: {said}"),
            Found::Fail(said) => format!("FAIL {name}: {said}"),
            Found::Skip(said) => format!("skip {name}: {said}"),
        }
    }

    pub fn of(r: Result<String, String>) -> Found {
        match r {
            Ok(said) => Found::Ok(said),
            Err(said) => Found::Fail(said),
        }
    }
}

/// The lab's words about one image, and where the clone, the built folder and this run's scratch are.
pub struct Lab {
    dir: PathBuf,
    repo: PathBuf,
    build: PathBuf,
    scratch: PathBuf,
    manifest: Table,
    told: Table,
    list: Result<Vec<Entry>, String>,
    image: Result<Image, String>,
}

/// The nodes a proven part put in the dtb, read back from the image's: `(node, compatible)`.
/// Sources: tests/host/proven-3-image.sh 3 (the panel under the DSI host, the touchscreen on the renamed QUP).
const PROVEN_NODES: [(&str, &str); 2] = [
    (
        "/soc@0/display-subsystem@c900000/dsi@c994000/panel@0",
        "samsung,s6e3fa5",
    ),
    ("/soc@0/qup@c179000/touchscreen@20", "syna,rmi4-i2c"),
];

/// The folders of the tag's tree tests/host/ufs-match-android.sh and its selftest read.
const UFS_TREE: [&str; 4] = [
    "drivers/ufs",
    "drivers/phy/qualcomm",
    "drivers/pinctrl/qcom",
    "include/ufs",
];

const DTB: &str = "parts/qcom/msm8998-google-walleye.dtb";

pub fn table(path: &Path) -> Result<Table, String> {
    fs::read_to_string(path)
        .map_err(|e| format!("{}: {e}", path.display()))?
        .parse()
        .map_err(|e| format!("{}: {e}", path.display()))
}

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_default())
}

/// A command's standard output when it ended well.
fn said(program: &str, args: &[&str], dir: &Path) -> Result<Vec<u8>, String> {
    let out = Command::new(program)
        .args(args)
        .current_dir(dir)
        .output()
        .map_err(|e| format!("{program} cannot be run: {e}"))?;
    if out.status.success() {
        Ok(out.stdout)
    } else {
        // the program's own last word is why: image-install names a refusal there
        let why = String::from_utf8_lossy(&out.stderr);
        Err(format!(
            "`{program} {}` ended {}: {}",
            args.join(" "),
            out.status,
            why.lines().rfind(|l| !l.trim().is_empty()).unwrap_or("")
        ))
    }
}

fn text(program: &str, args: &[&str], dir: &Path) -> Result<String, String> {
    said(program, args, dir).map(|b| String::from_utf8_lossy(&b).trim().to_string())
}

/// A file's sha256.
pub fn sum_of(file: &Path) -> Result<String, String> {
    let said = text("sha256sum", &[&file.to_string_lossy()], Path::new("."))?;
    said.split_whitespace()
        .next()
        .map(str::to_string)
        .ok_or(format!("sha256sum said nothing of {}", file.display()))
}

/// Whether an image's pack is in its built folder.
fn is_built(build: &Path, pack: &Pack) -> Result<(), Found> {
    pack.told_apart_in(build).map_err(Found::Fail)?;
    if pack.dir_in(build).join("boot.img").is_file() {
        Ok(())
    } else {
        Err(Found::Skip(format!(
            "no built image in {}",
            pack.records_in(build).display()
        )))
    }
}

impl Lab {
    pub fn open(
        name: &str,
        dir: Option<String>,
        repo: Option<String>,
        build: Option<String>,
    ) -> Result<Lab, String> {
        let dir = PathBuf::from(dir.unwrap_or_else(|| ".".into()));
        let manifest = table(&dir.join("device.toml"))?;
        let told = table(&dir.join(TOLD))?;
        let list = table(&dir.join("kernel/topics.toml")).and_then(|t| proven_list(&t));
        let image = image(&manifest, &told, name);
        let scratch =
            std::env::temp_dir().join(format!("walleye-proven-image-{}", std::process::id()));
        fs::create_dir_all(&scratch).map_err(|e| format!("{}: {e}", scratch.display()))?;
        Ok(Lab {
            repo: repo
                .map(PathBuf::from)
                .unwrap_or_else(|| home().join("Projects/linux-phone-oco/linux")),
            build: build
                .map(PathBuf::from)
                .unwrap_or_else(|| home().join("Projects/walleye-build").join(name)),
            dir,
            scratch,
            manifest,
            told,
            list,
            image,
        })
    }

    /// Remove this run's scratch folder.
    pub fn close(&self) {
        let _ = fs::remove_dir_all(&self.scratch);
    }

    fn image(&self) -> Result<&Image, Found> {
        self.image
            .as_ref()
            .map_err(|e| Found::Fail(format!("the image is not declared: {e}")))
    }

    fn list(&self) -> Result<&[Entry], Found> {
        self.list.as_deref().map_err(|e| Found::Fail(e.clone()))
    }

    /// The image and the clone that holds its tag; a clone or a tag that is not here is not known yet.
    fn tagged(&self) -> Result<&Image, Found> {
        let image = self.image()?;
        let tag = format!("refs/tags/{}^{{commit}}", image.kernel_tag);
        if !self.repo.is_dir() {
            return Err(Found::Skip(format!(
                "no kernel clone {}",
                self.repo.display()
            )));
        }
        match text("git", &["rev-parse", "-q", "--verify", &tag], &self.repo) {
            Ok(_) => Ok(image),
            Err(_) => Err(Found::Skip(format!(
                "the tag {} is not in {}",
                image.kernel_tag,
                self.repo.display()
            ))),
        }
    }

    /// The image and its built folder; a folder that is not here is not known yet.
    fn built(&self) -> Result<&Image, Found> {
        let image = self.image()?;
        is_built(&self.build, &image.pack)?;
        Ok(image)
    }

    /// Another image's built folder: the one of its name beside this image's; its pack not there is not known
    /// yet.
    fn built_beside(&self, other: &Kept) -> Result<PathBuf, Found> {
        let build = self.build.with_file_name(&other.name);
        is_built(&build, &other.pack)?;
        Ok(build)
    }

    /// The folder whose `parts/` hold the image's kernel and dtb: its own built folder, and for a Debian image the built folder of
    /// the image whose kernel it keeps (or the one that image's row names for its kernel), or the one its own row names for a
    /// kernel of its own (that its boot.img holds them is the check of the parts).
    fn kernel_dir(&self, image: &Image) -> Result<PathBuf, Found> {
        if let Some(folder) = &image.kernel_built {
            return self.kernel_folder(folder);
        }
        match &image.keeps_kernel_of {
            Some(kept) if image.is_debian() => match &kept.kernel_built {
                Some(folder) => self.kernel_folder(folder),
                None => self.built_beside(kept),
            },
            _ => Ok(self.build.clone()),
        }
    }

    /// A folder a row names for a kernel, below the folder the built folders stand in; its `parts/kernel` not
    /// there is not known yet.
    fn kernel_folder(&self, folder: &str) -> Result<PathBuf, Found> {
        let dir = self.build.parent().unwrap_or(&self.build).join(folder);
        if !dir.join("parts/kernel").is_file() {
            return Err(Found::Skip(format!("no built kernel in {}", dir.display())));
        }
        Ok(dir)
    }

    /// The image's ramdisk as built: parts/ramdisk, and a Debian pack's own.
    fn ramdisk(&self, image: &Image) -> PathBuf {
        if image.is_debian() {
            image.pack.dir_in(&self.build).join("ramdisk")
        } else {
            self.build.join("parts/ramdisk")
        }
    }

    /// The UFS checks are owed when the image brings the UFS part up or the list names the driver topic:
    /// either alone is enough, so renaming one does not quiet them.
    fn brings_ufs(&self) -> bool {
        let part = self
            .image
            .as_ref()
            .is_ok_and(|i| i.unproven_part.as_deref() == Some(ufs::PART));
        let topic = self
            .list
            .as_ref()
            .is_ok_and(|l| l.iter().any(|e| e.branch() == "topic/ufs-match-android"));
        part || topic
    }

    /// Files of the packed root, unpacked into the scratch folder once per name.
    fn root_file(&self, path: &str) -> Result<String, String> {
        let root = self.scratch.join("root");
        fs::create_dir_all(&root).map_err(|e| e.to_string())?;
        let pack = &self.image.as_ref().map_err(String::clone)?.pack;
        let folder = pack.dir_in(&self.build);
        said(
            "tar",
            &[
                "-xzf",
                "root.tar.gz",
                "-C",
                &root.to_string_lossy(),
                &format!("./{path}"),
            ],
            &folder,
        )
        .map_err(|_| format!("the root has no /{path}"))?;
        fs::read_to_string(root.join(path)).map_err(|e| format!("the root's /{path}: {e}"))
    }
}

macro_rules! need {
    ($e:expr) => {
        match $e {
            Ok(v) => v,
            Err(found) => return found,
        }
    };
}

pub fn declared(lab: &Lab) -> Found {
    let image = need!(lab.image());
    let list = need!(lab.list());
    let fits = part_topics_fit(image, list)
        .map(|said| format!("{} on {}; {said}", image.name, image.kernel_tag));
    let (Ok(said), Some(kept)) = (&fits, &image.keeps_kernel_of) else {
        return Found::of(fits);
    };
    // it stands on an earlier image's tag: only the built folders can show the kernel did not change
    need!(lab.built());
    let kept_build = need!(lab.built_beside(kept));
    if image.is_debian() {
        // its kernel parts are the kept image's own, so what remains here is that they are that image's build
        return Found::of(kept_is_built(&kept_build, kept).map(|()| {
            format!(
                "{said}; {}'s built folder holds its declared boot.img, and the check of the parts holds this boot.img to its kernel and dtb",
                kept.name
            )
        }));
    }
    Found::of(
        kernel_is_kept(&lab.build, &kept_build, kept).map(|kernel| format!("{said}; {kernel}")),
    )
}

/// The built parts a kernel is: the compressed kernel and the dtb appended to it.
const KERNEL_PARTS: [&str; 2] = ["parts/kernel", DTB];

/// The kept image's built folder is that of its declared boot image, its sums holding.
fn kept_is_built(kept_build: &Path, kept: &Kept) -> Result<(), String> {
    let boot_img = kept.pack.dir_in(kept_build).join("boot.img");
    if sum_of(&boot_img)? != kept.sha256 {
        return Err(format!(
            "{} is not the sha256 [images.{}] declares: what that image's kernel is, is not read here",
            boot_img.display(),
            kept.name
        ));
    }
    let records = kept.pack.records_in(kept_build);
    said("sha256sum", &["--quiet", "-c", "SHA256SUMS"], &records)
        .map_err(|_| format!("SHA256SUMS of {} does not hold", records.display()))?;
    Ok(())
}

/// The kept image is built ([`kept_is_built`]), and the image's kernel and dtb are its, byte for byte.
fn kernel_is_kept(build: &Path, kept_build: &Path, kept: &Kept) -> Result<String, String> {
    kept_is_built(kept_build, kept)?;
    for part in KERNEL_PARTS {
        let (own, theirs) = (sum_of(&build.join(part))?, sum_of(&kept_build.join(part))?);
        if own != theirs {
            return Err(format!(
                "{part} is not {}'s ({} here, {} there): the step changes the kernel, so its tag must move",
                kept.name,
                &own[..8],
                &theirs[..8]
            ));
        }
    }
    Ok(format!(
        "it keeps {}'s kernel: {} are that image's byte for byte",
        kept.name,
        KERNEL_PARTS.join(" and ")
    ))
}

pub fn tag_holds_every_topic(lab: &Lab) -> Found {
    let image = need!(lab.tagged());
    let list = need!(lab.list());
    // a later image's topic is not in this image's tag
    let held: Vec<&Entry> = list
        .iter()
        .filter(|e| !image.later_topics.iter().any(|t| t == e.branch()))
        .collect();
    let mut merge_clean: Vec<&str> = Vec::new();
    for entry in &held {
        let (branch, commit) = match entry {
            Entry::Proven { branch, commit, .. } => (branch, commit),
            Entry::Trying { branch } => (branch, branch),
        };
        match held_how(&lab.repo, &image.kernel_tag, branch, commit) {
            Ok(Held::Ancestor) => {}
            Ok(Held::MergeClean) => merge_clean.push(branch),
            Err(why) => return Found::Fail(why),
        }
    }
    let how = match merge_clean.as_slice() {
        [] => "all as ancestors".to_string(),
        clean => format!(
            "as ancestors: {}, merge-clean: {}",
            held.len() - clean.len(),
            clean.join(", ")
        ),
    };
    let proven = held
        .iter()
        .filter(|e| matches!(e, Entry::Proven { .. }))
        .count();
    let not_asked: Vec<&str> = list
        .iter()
        .map(Entry::branch)
        .filter(|b| image.later_topics.iter().any(|t| t == b))
        .collect();
    let later = match not_asked.as_slice() {
        [] => String::new(),
        topics => format!("; not asked of it, a later image's: {}", topics.join(", ")),
    };
    Found::Ok(format!(
        "{} entries: {proven} proven commits and {} trying topics' tips, each held by {} ({how}){later}",
        held.len(),
        held.len() - proven,
        image.kernel_tag
    ))
}

/// How a tag holds a commit of the list.
enum Held {
    /// The commit is in the tag's history.
    Ancestor,
    /// A backport's: merging it into the tag is clean and gives the tag's own tree.
    MergeClean,
}

/// How `tag` holds `commit` of `branch`, or why it does not. A backport/ branch's change may be in the tag as
/// a commit of its own, so it is also read by content: what the tag holds now, never a patch that once went by
/// (a revert after it would pass that). Every other branch is held by history alone.
fn held_how(repo: &Path, tag: &str, branch: &str, commit: &str) -> Result<Held, String> {
    let in_history = || said("git", &["merge-base", "--is-ancestor", commit, tag], repo).is_ok();
    let absent = || format!("{branch} ({commit}) is not in the history of {tag}");
    let Some(base) = backport_base(branch) else {
        return in_history().then_some(Held::Ancestor).ok_or_else(absent);
    };
    // what the branch adds to its base: with nothing there, any tag would hold it
    let range = format!("{base}...{commit}");
    let added = text("git", &["diff", "--name-only", &range], repo).map_err(|_| {
        format!(
            "{branch} ({commit}): what it adds to its base {base} cannot be read in {}",
            repo.display()
        )
    })?;
    if added.is_empty() {
        return Err(format!(
            "{branch} ({commit}) has nothing over its base {base}: it names no change"
        ));
    }
    if in_history() {
        return Ok(Held::Ancestor);
    }
    // a merge reads a branch from the last commit the tag's history already has: a part merged and then
    // reverted would go unread, so the content is read only where the tag's history has none of the branch
    let count = |but: &[&str]| {
        let mut args = vec!["rev-list", "--count", commit, "--not", base];
        args.extend(but);
        text("git", &args, repo)
    };
    if count(&[])? != count(&[tag])? {
        return Err(format!(
            "{}, and part of it is in the tag's history and part is not: a merge would not read all of it",
            absent()
        ));
    }
    let merged = text("git", &["merge-tree", "--write-tree", tag, commit], repo)
        .map_err(|_| format!("{}, and merging it into the tag is not clean", absent()))?;
    if merged != text("git", &["rev-parse", &format!("{tag}^{{tree}}")], repo)? {
        return Err(format!(
            "{}, and the tag does not hold its change: merging it into the tag changes the tag's tree",
            absent()
        ));
    }
    Ok(Held::MergeClean)
}

pub fn guard_in_the_tags_source(lab: &Lab) -> Found {
    let image = need!(lab.tagged());
    if !lab.brings_ufs() {
        return Found::Ok("neither the image nor the list names UFS: nothing to read".to_string());
    }
    let file = format!("{}:drivers/ufs/core/ufshcd.c", image.kernel_tag);
    Found::of(text("git", &["show", &file], &lab.repo).and_then(|source| ufs::purge_guard(&source)))
}

pub fn ufs_match_on_the_tags_tree(lab: &Lab) -> Found {
    let image = need!(lab.tagged());
    need!(lab.built());

    if !lab.brings_ufs() {
        return Found::Ok("neither the image nor the list names UFS: nothing to read".to_string());
    }
    let tree = lab.scratch.join("tree");
    let dtb = need!(lab.kernel_dir(image)).join(DTB);
    Found::of(tree_of(&lab.repo, &image.kernel_tag, &tree).and_then(|()| {
        let tree = tree.to_string_lossy();

        let checks = text("sh", &["tests/host/ufs-match-android.sh", &tree, &dtb.to_string_lossy()], &lab.dir)?;
        let last = checks.lines().last().unwrap_or("");
        if last != "ufs-match-android: all checks ok" {
            return Err(format!("tests/host/ufs-match-android.sh ended with `{last}`"));
        }
        text("sh", &["tests/host/ufs-match-android-selftest.sh", &tree], &lab.dir)?;
        Ok(format!(
            "{} checks ok on the tag's tree and the dtb, and every mutant of the selftest fails them",
            checks.lines().filter(|l| l.starts_with("ok ")).count()
        ))
    }))
}

/// The folders [`UFS_TREE`] of a tag, written under `tree` (git archive into tar).
fn tree_of(repo: &Path, tag: &str, tree: &Path) -> Result<(), String> {
    fs::create_dir_all(tree).map_err(|e| e.to_string())?;
    let mut archive = Command::new("git")
        .arg("archive")
        .arg(tag)
        .args(UFS_TREE)
        .current_dir(repo)
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("git archive: {e}"))?;
    let unpacked = Command::new("tar")
        .args(["-x", "-C"])
        .arg(tree)
        .stdin(archive.stdout.take().ok_or("git archive gave no output")?)
        .status()
        .map_err(|e| format!("tar: {e}"))?;
    let archived = archive.wait().map_err(|e| e.to_string())?;
    if archived.success() && unpacked.success() {
        Ok(())
    } else {
        Err(format!(
            "the tree of {tag} could not be read out of the clone"
        ))
    }
}

pub fn guard_in_the_built_kernel(lab: &Lab) -> Found {
    let image = need!(lab.built());
    if !lab.brings_ufs() {
        return Found::Ok("neither the image nor the list names UFS: nothing to read".to_string());
    }
    // the helper's own words, in the bytes that boot: a helper that never refuses leaves the compiler nothing to keep
    let parts = need!(lab.kernel_dir(image));
    let kernel = parts.join("parts/kernel");
    Found::of(
        said("gzip", &["-dc", &kernel.to_string_lossy()], &parts).and_then(|bytes| {
            let words = ufs::REFUSAL.as_bytes();
            if bytes.windows(words.len()).any(|w| w == words) {
                Ok(format!(
                    "parts/kernel holds the helper's warning `{}`",
                    ufs::REFUSAL
                ))
            } else {
                Err(format!(
                    "parts/kernel does not hold `{}`: the kernel was built without the guard",
                    ufs::REFUSAL
                ))
            }
        }),
    )
}

pub fn release_is_exact(lab: &Lab) -> Found {
    let image = need!(lab.built());
    let mark = lab
        .manifest
        .get("health")
        .and_then(|h| h.get("composed_kernel_mark"))
        .and_then(Value::as_str)
        .unwrap_or("");
    let parts = need!(lab.kernel_dir(image));
    let kernel = parts.join("parts/kernel");
    Found::of(said("gzip", &["-dc", &kernel.to_string_lossy()], &parts).and_then(|bytes| {

        let release = release_in(&bytes).ok_or("parts/kernel says no `Linux version`")?;
        let want = format!("{mark}{}", image.tag_number);
        // the release is a version of digits and dots, the mark and the number: nothing between, nothing after
        let version = release.strip_suffix(&want).unwrap_or("");
        if !mark.is_empty() && !version.is_empty() && version.chars().all(|c| c.is_ascii_digit() || c == '.') {
            Ok(format!("{release} ends in {want}"))
        } else {
            Err(format!("parts/kernel says release {release}, which does not end in {want} ([health] composed_kernel_mark and the tag's number)"))
        }
    }))
}

pub fn image_holds_the_parts(lab: &Lab) -> Found {
    let image = need!(lab.built());
    let parts = need!(lab.kernel_dir(image));
    let unpacked = lab.scratch.join("unpacked");

    let same = |a: PathBuf, b: PathBuf, prefix: bool| -> Result<(), String> {
        let (a_bytes, b_bytes) = (
            fs::read(&a).map_err(|e| e.to_string())?,
            fs::read(&b).map_err(|e| e.to_string())?,
        );
        let equal = if prefix {
            a_bytes.starts_with(&b_bytes)
        } else {
            a_bytes == b_bytes
        };
        if equal {
            Ok(())
        } else {
            Err(format!(
                "the image's {} is not {}",
                a.file_name().unwrap_or_default().to_string_lossy(),
                b.display()
            ))
        }
    };
    let (pack, folder) = (
        image.pack.dir_in(&lab.build),
        image.pack.folder_in(&lab.build),
    );
    let records = image.pack.records_in(&lab.build);
    let boot_img = pack.join("boot.img");
    Found::of((|| {
        // where the manifest declares the root, the pack's folder holds that root, or it is not its pack
        if let Some(root_sha256) = &image.root_sha256 {
            if sum_of(&pack.join("rootfs.img"))? != *root_sha256 {
                return Err(format!(
                    "{folder}/rootfs.img is not the sha256 [images.{}] declares as root_sha256",
                    image.name
                ));
            }
        }
        if sum_of(&boot_img)? != image.sha256 {
            return Err(format!(
                "{folder}/boot.img is not the sha256 [images.{}] declares",
                image.name
            ));
        }
        said("sha256sum", &["--quiet", "-c", "SHA256SUMS"], &records)
            .map_err(|_| format!("SHA256SUMS of {} does not hold", records.display()))?;
        // an osfact pack says so in its log; the Debian tool keeps no log, it keeps a set only of a root osfact built twice equal
        if !image.is_debian() {
            let log = fs::read_to_string(records.join("pack.log"))
                .map_err(|e| format!("pack.log: {e}"))?;
            if !log.lines().any(|l| l == "built twice: equal") {
                return Err("pack.log does not say the root was built twice equal".to_string());
            }
        }

        let device = lab.dir.join("device.toml");
        said(
            "lpoco-bringup",
            &[
                "image",
                "unpack",
                &boot_img.to_string_lossy(),
                "--device",
                &device.to_string_lossy(),
                "--out",
                &unpacked.to_string_lossy(),
            ],
            &pack,
        )?;
        same(unpacked.join("ramdisk"), lab.ramdisk(image), false)?;
        same(unpacked.join("appended.dtb"), parts.join(DTB), false)?;
        same(unpacked.join("kernel"), parts.join("parts/kernel"), true)?;
        let where_read = match &image.root_sha256 {
            None => String::new(),
            Some(_) => format!("; in {folder}, whose rootfs.img is the declared root"),
        };
        let kernel_of = match (&image.kernel_built, &image.keeps_kernel_of) {
            (Some(folder), _) => Some(folder.clone()),
            (None, Some(kept)) if image.is_debian() => {
                Some(kept.kernel_built.clone().unwrap_or(kept.name.clone()))
            }
            _ => None,
        };
        let holds = match kernel_of {
            Some(of) => {
                format!("{of}'s parts/kernel and dtb and the pack's ramdisk; SHA256SUMS holds")
            }
            _ => "parts/kernel, ramdisk and dtb; SHA256SUMS holds; the root was built twice equal"
                .to_string(),
        };
        Ok(format!(
            "boot.img {} holds {holds}{where_read}",
            &image.sha256[..8]
        ))
    })())
}

pub fn dtb_keeps_the_proven_nodes(lab: &Lab) -> Found {
    let image = need!(lab.built());
    let dtb = need!(lab.kernel_dir(image))
        .join(DTB)
        .to_string_lossy()
        .to_string();

    for (node, compatible) in PROVEN_NODES {
        match text("fdtget", &[&dtb, node, "compatible"], &lab.dir) {
            Ok(have) if have == compatible => {}
            Ok(have) => return Found::Fail(format!("{node} is `{have}`, want {compatible}")),
            Err(_) => return Found::Fail(format!("the dtb has no {node} ({compatible})")),
        }
        if text("fdtget", &[&dtb, node, "status"], &lab.dir).is_ok_and(|s| s == "disabled") {
            return Found::Fail(format!("{node} is disabled"));
        }
    }
    Found::Ok("the panel and the touchscreen are where proven/3's dtb has them".to_string())
}

pub fn root_composition(lab: &Lab) -> Found {
    let image = need!(lab.built());
    Found::of((|| {
        let as_packed = match &image.composition_as_packed {
            None => None,
            Some(file) => {
                Some(fs::read_to_string(lab.dir.join(file)).map_err(|e| format!("{file}: {e}"))?)
            }
        };
        let text = lab.root_file("usr/share/osfact/composition")?;
        composes(&lab.manifest, &text, image, as_packed.as_deref())
    })())
}

pub fn root_reads_never_writes(lab: &Lab) -> Found {
    let image = need!(lab.built());
    if image.unproven_part.as_deref() != Some(ufs::PART) {
        return Found::Ok("the image does not bring the UFS part up: nothing to read".to_string());
    }
    Found::of((|| {
        let held = ufs::check_of(image);
        let check = fs::read_to_string(lab.dir.join(held)).map_err(|e| format!("{held}: {e}"))?;
        if lab.root_file(ufs::CHECK_IN_ROOT)? != check {
            return Err(format!(
                "the root's /{} is not {held} byte for byte",
                ufs::CHECK_IN_ROOT
            ));
        }
        let part = table(&lab.dir.join("parts/ufs.toml"))?;
        let files: Vec<&Table> = part
            .get("file")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_table)
            .collect();
        let only_the_check = files.len() == 1
            && files[0].get("path").and_then(Value::as_str) == Some(ufs::CHECK_IN_ROOT)
            && part.keys().all(|k| k == "for" || k == "file");
        if !only_the_check {
            return Err("parts/ufs.toml holds more than its reason and the one check: a package, a service, a health id or another file".to_string());
        }
        let fstab = ufs::fstab_names_no_card(&lab.root_file("etc/fstab")?)?;
        let health = apk_version(&lab.root_file("lib/apk/db/installed")?, "lpoco-health")
            .ok_or("the root has no lpoco-health package")?;
        if health < ufs::HEALTH_AT_LEAST.to_vec() {
            return Err(format!("the root's lpoco-health is {health:?}, older than {:?} (lab-tools #763: rc-status read right for a oneshot)", ufs::HEALTH_AT_LEAST));
        }
        Ok(format!(
            "the part places only the lab's read-only check; {fstab}; lpoco-health {health:?}"
        ))
    })())
}

/// The plan of the device's declared steps, where the image's row names one (`steps_plan`, with image-install's
/// dry run of it beside it as dry-run.txt; the root it writes is `[images.NAME] root_sha256`; a plan that differs
/// from another image's only in its images and its lease's limit says the limit, `steps_hard_limit`, and whose
/// dry run stands for it, `steps_dry_run_of`, instead of keeping one): it writes the
/// spare slot's system and boot and nothing else, and the built pack's own plan - the one a run takes - is
/// that plan, over the pack's own files. An image not built here is not known yet, never a pass.
pub fn steps_plan_writes_the_spare_slot_only(lab: &Lab) -> Found {
    let image = need!(lab.image());
    let packed = match built_steps_plan(lab, image) {
        Ok(packed) => packed,
        Err(why) => return Found::Fail(why),
    };
    let Some(plan) = told_of(&lab.told, &image.name, "steps_plan") else {
        // A pack that made a steps plan nobody named is a plan a run could take unread.
        return if packed.is_file() {
            Found::Fail(format!(
                "{} is packed and {TOLD} names no steps_plan for {}",
                packed.display(),
                image.name
            ))
        } else {
            Found::Ok(format!(
                "{TOLD} names no plan of the declared steps for {} and its pack made none: nothing of it is written to a slot",
                image.name
            ))
        };
    };
    let reviewed = match named_plan_is_the_reviewed(lab, image, &plan) {
        Ok(said) => said,
        Err(why) => return Found::Fail(why),
    };
    need!(lab.built());
    Found::of(
        built_pack_is_the_plan(lab, &image.pack, &plan, &packed)
            .map(|built| format!("{plan}: {reviewed}; {built}")),
    )
}

/// The built pack's own steps plan, the one a run takes: in the pack's folder, or, where the row says `plans_folder`,
/// in that folder of the pack's own, where `walleye-debian-root --plans-again` keeps the plans of a kept pack made
/// again.
fn built_steps_plan(lab: &Lab, image: &Image) -> Result<PathBuf, String> {
    let mut folder = image.pack.dir_in(&lab.build);
    if let Some(plans) = told_of(&lab.told, &image.name, "plans_folder") {
        let named_by_content = plans.strip_prefix("plans-").is_some_and(|sum| {
            sum.len() == 12 && sum.chars().all(|c| "0123456789abcdef".contains(c))
        });
        if !named_by_content {
            return Err(format!(
                "{TOLD} [{}] plans_folder = \"{plans}\": not a folder `walleye-debian-root --plans-again` names, plans- and 12 hex digits",
                image.name
            ));
        }
        folder.push(plans);
    }
    Ok(folder.join("install-steps.toml"))
}

/// A named plan read and held to the reviewed one, with the hard limit its image's row says, or, where the row says
/// the root writes its own lease (`steps_lease = "root"`), without the host's lease.
fn reviewed_plan(lab: &Lab, image: &str, plan: &Path) -> Result<(Table, String), String> {
    let t = table(plan)?;
    let composition = told_of(&lab.told, image, "composition_as_packed")
        .map(|file| {
            let file = lab.dir.join(file);
            fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))
        })
        .transpose()?;
    let reviewed = steps::plan_is_the_reviewed_one_for(
        &t,
        told_of(&lab.told, image, "steps_lease").as_deref(),
        told_number(&lab.told, image, "steps_hard_limit")?,
        composition.as_deref(),
    )
    .map_err(|why| format!("{TOLD} [{image}]: {why}"))?;
    Ok((t, reviewed))
}

/// The dry run kept for an image's plan is that plan's: the one beside it (dry-run.txt), or, where the row
/// says `steps_dry_run_of`, the one beside that image's plan, held to that plan - itself the reviewed one, so
/// the two differ only in their images and their lease's limit.
fn kept_dry_run(lab: &Lab, image: &str, named: &Path, plan: &Table) -> Result<String, String> {
    let of = told_of(&lab.told, image, "steps_dry_run_of");
    let (named, plan) = match &of {
        None => (named.to_path_buf(), plan.clone()),
        Some(of) => {
            if told_of(&lab.told, of, "steps_lease") != told_of(&lab.told, image, "steps_lease") {
                return Err(format!(
                    "{TOLD} [{image}] steps_dry_run_of = \"{of}\": the two keep their lease differently (steps_lease), so one dry run does not stand for the other"
                ));
            }
            let others = told_of(&lab.told, of, "steps_plan").ok_or(format!(
                "{TOLD} names no steps_plan for {of}, whose dry run is to stand for {image}'s"
            ))?;
            let others = lab.dir.join(others);
            let (plan, _) = reviewed_plan(lab, of, &others)?;
            (others, plan)
        }
    };
    let dry_run = named.with_file_name("dry-run.txt");
    let said = fs::read_to_string(&dry_run)
        .map_err(|e| format!("{}: {e}", dry_run.display()))
        .and_then(|text| steps::dry_run_is_the_plans(&plan, &text))?;
    Ok(match of {
        None => said,
        Some(of) => format!("as {of}'s kept dry run shows, {said}"),
    })
}

/// The plan a row names is the reviewed one, device.toml's for the image, and writes the declared boot
/// image and the root `[images.NAME] root_sha256` declares; the dry run kept for it is that plan's.
fn named_plan_is_the_reviewed(lab: &Lab, image: &Image, plan: &str) -> Result<String, String> {
    let named = lab.dir.join(plan);
    let (t, reviewed) = reviewed_plan(lab, &image.name, &named)?;
    let declared = steps::plan_is_the_declarations(&t, &lab.manifest, &image.name)?;
    let tool = steps::way_back_tool_is_the_declared(&t, &lab.manifest)?;
    let [rootfs, boot] = steps::images(&t)?;
    if boot.sha256 != image.sha256 {
        return Err(format!(
            "{plan} writes another boot image than [images.{}] declares",
            image.name
        ));
    }
    let declared_root = image.root_sha256.as_deref().ok_or(format!(
        "[images.{}] declares no root_sha256: the root the plan writes is tied to nothing",
        image.name
    ))?;
    if rootfs.sha256 != declared_root {
        return Err(format!(
            "{plan} writes the root {}, not the root_sha256 [images.{}] declares",
            rootfs.sha256, image.name
        ));
    }
    let kept = kept_dry_run(lab, &image.name, &named, &t)?;
    Ok(format!(
        "{declared}; {reviewed}; {tool}; its boot is the declared image and its root the named one; {kept}"
    ))
}

/// The plan is held to `want`: image-install reads the file the plan names at each run and dry run, and refuses one
/// whose values differ from the plan's sum of them. So a plan held to another file than the one read here is held to
/// values this check never saw - and one held to a file that is not there is run unchecked.
pub fn held_to(plan: &Table, want: &Path) -> Result<(), String> {
    let name = want.file_name().unwrap_or_default().to_string_lossy();
    let named = steps::declaration_path(plan, &name)?;
    let want = fs::canonicalize(want).map_err(|e| format!("{}: {e}", want.display()))?;
    // by name, not by where it leads today: a link that is gone at the run is a file that is not there
    if Path::new(named) != want {
        return Err(format!(
            "the plan is held to {named}, not to {}: what is read here is not what holds it at a run",
            want.display()
        ));
    }
    Ok(())
}

/// The files the plan writes are the pack's own rootfs.img and boot.img, each of the sum the plan names; `folder` is
/// the pack's, as the system names it.
pub fn writes_the_packs_own_files(plan: &Table, folder: &Path) -> Result<(), String> {
    let [rootfs, boot] = steps::images(plan)?;
    for (image, name) in [(&rootfs, "rootfs.img"), (&boot, "boot.img")] {
        let own = folder.join(name);
        if Path::new(&image.file) != own {
            return Err(format!(
                "the plan writes {}, which is not the built pack's own {}",
                image.file,
                own.display()
            ));
        }
        if sum_of(&own)? != image.sha256 {
            return Err(format!("{} is not the sha256 the plan names", image.file));
        }
    }
    Ok(())
}

/// What the pinned image-install, the lab's (bin/install-image-install.sh), prints of `plan` when asked for its dry
/// run, which runs and writes nothing.
pub fn pinned_dry_run(lab: &Path, plan: &Path) -> Result<String, String> {
    pinned(
        lab,
        &["run", "now", "--plan", &plan.to_string_lossy(), "--dry-run"],
    )
}

/// What the lab's pinned image-install (bin/install-image-install.sh) prints of `args`, run in the lab.
pub fn pinned(lab: &Path, args: &[&str]) -> Result<String, String> {
    // the script takes another number from the environment; here the pin is meant
    let install = [
        "-u",
        "IMAGE_INSTALL_VERSION",
        "sh",
        "bin/install-image-install.sh",
    ];
    let image_install = text("env", &install, lab)?;
    let printed = said(&image_install, args, lab)?;
    Ok(String::from_utf8_lossy(&printed).into_owned())
}

/// The built pack's own plan is the named plan, held to this lab's device.toml; the files it writes are the pack's own
/// rootfs.img and boot.img, each of the sum the plan names, as is the way back's tool; and the pinned image-install,
/// asked for its dry run of that plan, prints the reviewed one.
fn built_pack_is_the_plan(
    lab: &Lab,
    pack: &Pack,
    plan: &str,
    packed: &Path,
) -> Result<String, String> {
    let t = table(&lab.dir.join(plan))?;
    if !packed.is_file() {
        return Err(format!(
            "the image is built and {} is not there: a run has no plan of this pack to take",
            packed.display()
        ));
    }
    if table(packed)? != t {
        return Err(format!(
            "{} is not {plan}: the plan a run takes is not the one read here",
            packed.display()
        ));
    }
    held_to(&t, &lab.dir.join("device.toml"))?;
    let folder = pack.dir_in(&lab.build);
    let folder = fs::canonicalize(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    writes_the_packs_own_files(&t, &folder)?;
    let tool = steps::way_back_tool(&t).ok_or("the plan names no way back tool")?;
    if sum_of(Path::new(&tool.file))? != tool.sha256 {
        return Err(format!("{} is not the sha256 the plan names", tool.file));
    }
    steps::dry_run_is_the_plans(&t, &pinned_dry_run(&lab.dir, packed)?)
        .map_err(|why| format!("the pinned image-install's dry run of the built plan: {why}"))?;
    Ok("the built pack's own plan is this plan, held to this lab's device.toml, over the pack's own rootfs.img and boot.img, each of its sum, as is the way back's tool; the pinned image-install's dry run of it is the reviewed one".to_string())
}

pub fn plan_writes_nothing(lab: &Lab) -> Found {
    let image = need!(lab.image());
    let Some(plan) = told_of(&lab.told, &image.name, "plan") else {
        let steps_plan = told_of(&lab.told, &image.name, "steps_plan");
        return match (&image.unproven_part, steps_plan) {
            (Some(_), Some(steps_plan)) => Found::Ok(format!(
                "{} names no plan from memory: its run is the declared steps' plan {steps_plan}, which is not read here but by the check of the declared steps, below",
                image.name
            )),
            (Some(part), None) => Found::Fail(format!(
                "{} brings up {part} and {TOLD} names no plan for its first run",
                image.name
            )),
            (None, _) => Found::Ok(format!(
                "{} brings no part up: no first run to plan",
                image.name
            )),
        };
    };
    Found::of(table(&lab.dir.join(&plan)).and_then(|t| {
        let said = ufs::plan_writes_nothing(&t)?;
        if ufs::plan_image(&t, "boot").as_deref() != Some(image.sha256.as_str()) {
            return Err(format!(
                "{plan} boots another image than [images.{}] declares",
                image.name
            ));
        }
        let root = image.pack.dir_in(&lab.build).join("root.tar.gz");
        let root_is = if root.is_file() {
            let sum = text("sha256sum", &[&root.to_string_lossy()], &lab.dir)?;
            if ufs::plan_image(&t, "root").as_deref() != sum.split_whitespace().next() {
                return Err(format!(
                    "{plan} pushes another root than the built {}/root.tar.gz",
                    image.pack.folder_in(&lab.build)
                ));
            }
            "and the built root"
        } else {
            "(the built root is not here to compare)"
        };
        Ok(format!(
            "{plan}: {said}; it boots the declared image {root_is}"
        ))
    }))
}
