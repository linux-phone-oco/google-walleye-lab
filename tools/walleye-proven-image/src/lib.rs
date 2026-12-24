//! What a proven-N image that brings one unproven part up must say, read from text: the functional core of
//! walleye-proven-image (the reading of the kernel clone, the built folder and the root is main.rs's).
//!
//! The model (docs decision 2026-12-01-bringup-on-the-composed-base, points 1 and 2): the kernel is the list
//! proven plus the part's topics, tagged int/walleye/proven/v7.3/N (N counts kernels: an image proven-M of a
//! later number whose step changes no kernel stands on the same tag, keeping an earlier image's kernel); the root is the proven parts, each with
//! the run that proved it, plus that ONE part, which its composition calls `unproven` (lab-tools
//! health/suite/checks/base/96-composed-base.sh reads the file and fails two). The lab names the part an
//! image brings up as `unproven_part` in its row of tests/host/proven-images.toml, with the part's kernel `topics`: entries of the list, `trying`
//! until a run proves the kernel half and known-good by that run after, while the root part stays unproven.
//!
//! The UFS part's own facts are the unit [`ufs`]: the purge guard (topic/ufs-match-android) and a root and a
//! first-run plan that write nothing to the card (the author's stage go, item
//! walleye-ufs-on-the-base-stage-go: step 1 reads, never writes).

use toml::{Table, Value};

/// The tag stem of the list proven: `int/walleye/proven/v7.3/N` (kernel/topics.toml's tag template).
pub const TAG_STEM: &str = "int/walleye/proven/v7.3/";

/// One `[images.proven-N]` of device.toml.
#[derive(Debug, PartialEq)]
pub struct Image {
    pub name: String,
    pub kernel_tag: String,
    pub sha256: String,
    /// The N of the tag, which counts kernels and ends the release. The name's N counts compositions: the
    /// same number, or a later one of an image that [`Image::keeps_kernel_of`] an earlier one.
    pub tag_number: u32,
    /// The earlier image of this tag whose kernel this one keeps, when its row of [`TOLD`] names one.
    pub keeps_kernel_of: Option<Kept>,
    /// The root part this image brings up, when it brings one.
    pub unproven_part: Option<String>,
    /// The kernel topics of that part, as its row of [`TOLD`] names them.
    pub part_topics: Vec<String>,
    /// The part's check as this image's root was packed with it, a file of the lab its row of [`TOLD`]
    /// names (`check_as_packed`) once the lab's check has changed since; none while the root holds the lab's.
    pub check_as_packed: Option<String>,
}

fn text_of<'a>(t: &'a Table, key: &str) -> Option<&'a str> {
    t.get(key).and_then(Value::as_str)
}

/// Where the lab says which part an image brings up and the plan of its first run (the device manifest
/// refuses a key it does not know).
pub const TOLD: &str = "tests/host/proven-images.toml";

/// A declared image whose kernel another keeps: its name, and the boot image it declares.
#[derive(Debug, PartialEq)]
pub struct Kept {
    pub name: String,
    pub sha256: String,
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
/// number, and a declared proven image of that same tag and of an earlier number than its own. That the built
/// kernels are the same is the reading of the built folders (read.rs).
fn kept_kernel(
    manifest: &Table,
    name: &str,
    (tag, of_the_tag): (&str, u32),
    kept: &str,
) -> Result<Kept, String> {
    let said = format!("[images.{name}]'s row in {TOLD} says {KEEPS} = \"{kept}\"");
    let number = proven_number(name).filter(|n| *n > of_the_tag).ok_or(format!(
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
    Ok(Kept {
        name: kept.to_string(),
        sha256: sha256.to_string(),
    })
}

/// The image as the manifest declares it: a tag of the list proven whose number is the name's (proven-N, or a
/// variant proven-N-WORD: the same kernel under another ramdisk) - or an earlier tag, where the image's row of
/// [`TOLD`] names the image whose kernel it keeps - and the
/// manifest's `[layer.kernel] tag` (what osfact writes into the root) the same tag; the part it brings up is
/// its row of [`TOLD`], when it has one.
pub fn image(manifest: &Table, told: &Table, name: &str) -> Result<Image, String> {
    let row = declared_row(manifest, name)?;
    let kernel_tag =
        text_of(row, "kernel_tag").ok_or(format!("[images.{name}] has no kernel_tag"))?;
    let sha256 = text_of(row, "sha256").ok_or(format!("[images.{name}] has no sha256"))?;
    let tag_number: u32 = kernel_tag
        .strip_prefix(TAG_STEM)
        .and_then(|n| n.parse().ok())
        .ok_or(format!(
            "[images.{name}] kernel_tag {kernel_tag} is not {TAG_STEM}N"
        ))?;
    let keeps_kernel_of = match told_of(told, name, KEEPS) {
        Some(kept) => Some(kept_kernel(manifest, name, (kernel_tag, tag_number), &kept)?),
        // the tag's own image, or a variant of it: the same kernel under another ramdisk (proven-4-lease)
        None if proven_number(name) == Some(tag_number) => None,
        None => {
            return Err(format!(
                "[images.{name}] names the tag {kernel_tag}: the image of that tag is proven-{tag_number}, or a variant proven-{tag_number}-WORD"
            ))
        }
    };
    let layer = manifest
        .get("layer")
        .and_then(|l| l.get("kernel"))
        .and_then(|k| k.get("tag"))
        .and_then(Value::as_str)
        .unwrap_or("");
    if layer != kernel_tag {
        return Err(format!(
            "[layer.kernel] tag is {layer}, the image's is {kernel_tag}: the root's composition would name another kernel"
        ));
    }
    Ok(Image {
        name: name.to_string(),
        kernel_tag: kernel_tag.to_string(),
        sha256: sha256.to_string(),
        tag_number,
        keeps_kernel_of,
        unproven_part: told_of(told, name, "unproven_part"),
        part_topics: told
            .get(name)
            .and_then(|row| row.get("topics"))
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect(),
        check_as_packed: told_of(told, name, "check_as_packed"),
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

/// The proven parts of the Alpine composition, each with its run: `(name, run)`.
pub fn proven_parts(manifest: &Table) -> Vec<(String, String)> {
    let compositions = manifest.get("composition").and_then(Value::as_array);
    compositions
        .into_iter()
        .flatten()
        .filter_map(Value::as_table)
        .filter(|c| text_of(c, "distribution") == Some("alpine"))
        .filter_map(|c| c.get("part").and_then(Value::as_array))
        .flatten()
        .filter_map(Value::as_table)
        .filter_map(|p| {
            Some((
                text_of(p, "name")?.to_string(),
                text_of(p, "run")?.to_string(),
            ))
        })
        .collect()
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
/// the image's unproven one either way, as its packed composition says. No other entry is trying, and an
/// image that brings no part up names no topics. A named topic that is known-good is only checked to be an
/// entry of the list: which known-good entries are a part's is the row's word, read by no other check.
pub fn part_topics_fit(image: &Image, list: &[Entry]) -> Result<String, String> {
    let stray: Vec<&str> = list
        .iter()
        .filter(|e| matches!(e, Entry::Trying { .. }))
        .map(Entry::branch)
        .filter(|b| !image.part_topics.iter().any(|t| t == b))
        .collect();
    let Some(part) = &image.unproven_part else {
        return if !image.part_topics.is_empty() {
            Err(format!(
                "{}'s row in {TOLD} names topics but no unproven_part",
                image.name
            ))
        } else if !stray.is_empty() {
            Err(format!(
                "[lists.proven] has trying topics ({}), but {} has no unproven_part in {TOLD}",
                stray.join(", "),
                image.name
            ))
        } else {
            Ok("no unproven part and no trying topic".to_string())
        };
    };
    if image.part_topics.is_empty() {
        return Err(format!(
            "{} brings up {part}, but its row in {TOLD} names no topics",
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
                "{topic} is not an entry of [lists.proven], but {}'s row in {TOLD} names it a topic of {part}",
                image.name
            )),
        })
        .collect::<Result<_, _>>()?;
    Ok(format!(
        "the unproven part {part} has the topics {}",
        stands.join(", ")
    ))
}

/// The root's composition file says the image's tag, every proven part with its run, and the unproven part
/// alone as `unproven` - no other line.
pub fn composition_is(
    text: &str,
    image: &Image,
    proven: &[(String, String)],
) -> Result<String, String> {
    let mut want: Vec<String> = proven
        .iter()
        .map(|(name, run)| format!("part {name} {run}"))
        .collect();
    if let Some(part) = &image.unproven_part {
        want.push(format!("part {part} unproven"));
    }
    want.push(format!("kernel {}", image.kernel_tag));
    want.sort();
    let mut have: Vec<String> = text.lines().map(str::to_string).collect();
    have.sort();
    if have == want {
        Ok(format!(
            "kernel {}, {} proven parts with their runs{}",
            image.kernel_tag,
            proven.len(),
            image
                .unproven_part
                .as_ref()
                .map(|p| format!(", {p} the one unproven"))
                .unwrap_or_default()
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
