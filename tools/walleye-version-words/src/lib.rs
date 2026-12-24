//! No live file names a version of a pinned tool: the pin file alone does.
//!
//! Why: rhizoid takes a tag name found in any file that is not a record for a second copy of the pin
//! (git-rhizoid `crates/rhizoid-core/src/pins.rs`, `copies`), and a comment that names the version a thing was
//! made with goes stale at the next bump. The fact belongs to the record of the image or part it is about
//! (item walleye-live-comments-name-no-tool-version).
//!
//! A version word is the tool's name and the first number after it on the line, when that number is a release
//! (`N.N.N`, no more parts) and stands within [`GAP`] characters of the name: `TOOL 1.2.3`, `TOOL-v1.2.3`,
//! `TOOL's 1.2.3`, `` `TOOL pack now` 1.2.3 ``, `TOOL.sh pins 1.2.3 or later`. A release of something else said
//! that close after the name counts too: the line is worded so that it does not.
//!
//! Which files are history is git's answer, not a list here: the attribute rhizoid itself reads
//! (`rhizoid-records` in .gitattributes), asked the way rhizoid asks it (git-rhizoid
//! `crates/rhizoid-cli/src/git_repos.rs`: the repository's own attributes only).

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

/// The attribute that marks a file as a record, as rhizoid reads it (git-rhizoid pins.rs, `RECORDS`).
pub const RECORDS: &str = "rhizoid-records";

/// The file names a `[derived]` row may have: lock files a tool writes from our pins. Any other file is ours to
/// write, so a row cannot excuse the manifest or the pin file itself.
pub const LOCK_FILES: [&str; 1] = ["Cargo.lock"];

/// The most characters between the tool's name and a release for the two to be one version word.
pub const GAP: usize = 24;

/// A version word in a line: the text from the tool's name to the release's end, and the release.
#[derive(Debug, PartialEq, Eq)]
pub struct Word<'a> {
    pub text: &'a str,
    pub release: &'a str,
}

/// The version words of `tool` in one line.
pub fn version_words<'a>(line: &'a str, tool: &str) -> Vec<Word<'a>> {
    line.match_indices(tool)
        .filter_map(|(at, _)| {
            let after = at + tool.len();
            let rest = &line[after..];
            // the first number after the name, unless the name comes again first: that one is then the word's
            let gap = rest.find(|c: char| c.is_ascii_digit())?;
            if rest[..gap].chars().count() > GAP || rest[..gap].contains(tool) {
                return None;
            }
            let release = release_at(&rest[gap..])?;
            let end = after + gap + release;
            Some(Word {
                text: &line[at..end],
                release: &line[after + gap..end],
            })
        })
        .collect()
}

/// The length of a release at the start of `text`: three numbers joined by dots, and no fourth.
fn release_at(text: &str) -> Option<usize> {
    let digits = |t: &str| t.chars().take_while(char::is_ascii_digit).count();
    let mut at = digits(text);
    for _ in 0..2 {
        let part = text[at..].strip_prefix('.')?;
        at += 1 + Some(digits(part)).filter(|n| *n > 0)?;
    }
    let fourth = text[at..]
        .strip_prefix('.')
        .is_some_and(|more| digits(more) > 0);
    (at > 0 && !fourth).then_some(at)
}

/// The table of files that may name a version (tests/host/version-words-allowed.toml).
#[derive(Debug, Default, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AllowedTable {
    /// A row per file, by its path from the root: `[allowed."PATH"]`.
    #[serde(default)]
    pub allowed: BTreeMap<String, AllowedRow>,
    /// A row per derived file, by its path from the root: `[derived."PATH"]`. A derived file is another tool's
    /// output from our pins (a `Cargo.lock`): what it says of a crate's releases is no pin of ours, so its version
    /// words are counted and said, never refused - whichever releases, and also on a day it names none.
    #[serde(default)]
    pub derived: BTreeMap<String, DerivedRow>,
}

/// Why one file's version words are not ours to hold.
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DerivedRow {
    /// Which tool writes the file and from what, in a sentence; an empty one is refused.
    pub why: String,
}

/// Which releases one file may name, and why.
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AllowedRow {
    /// What every release the file names starts with (`9.8.` allows 9.8.7): another release in it is refused.
    pub releases: String,
    /// The reason, in a sentence; an empty one is refused.
    pub why: String,
}

/// The table: `[allowed."PATH"]` with `releases` and `why`, `[derived."PATH"]` with `why`.
pub fn read_allowed(path: &str) -> Result<AllowedTable, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))?;
    toml::from_str(&text).map_err(|e| format!("cannot parse {path}: {e}"))
}

fn git(root: &str, args: &[&str], input: &[u8]) -> Result<Vec<u8>, String> {
    let said = |e: std::io::Error| format!("git {} in {root}: {e}", args.join(" "));
    let mut child = Command::new("git")
        .arg("-C")
        .arg(root)
        // the repository's own attributes only: a person's global attributes file marks nothing here
        .args(["-c", "core.attributesFile=/dev/null"])
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(said)?;
    let mut stdin = child.stdin.take().expect("stdin was piped");
    let fed = input.to_vec();
    // written beside the read: git answers as it reads, and a full pipe each way would wait
    let feeder = std::thread::spawn(move || stdin.write_all(&fed));
    let out = child.wait_with_output().map_err(said)?;
    let _ = feeder.join();
    if !out.status.success() {
        return Err(format!(
            "git {} in {root} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(out.stdout)
}

fn nul_fields(bytes: &[u8]) -> Vec<String> {
    bytes
        .split(|b| *b == 0)
        .filter(|f| !f.is_empty())
        .map(|f| String::from_utf8_lossy(f).into_owned())
        .collect()
}

/// The tracked files of `root` git does not mark as records: the live ones.
pub fn live_files(root: &str) -> Result<Vec<String>, String> {
    let listed = git(root, &["ls-files", "-z"], b"")?;
    let marks = git(root, &["check-attr", "-z", "--stdin", RECORDS], &listed)?;
    // check-attr -z answers path, attribute, value for each path; a mark taken back (`-ATTR`, `ATTR=false`) is none
    let records: BTreeSet<String> = nul_fields(&marks)
        .chunks(3)
        .filter(|c| c.len() == 3 && !["unspecified", "unset", "false"].contains(&c[2].as_str()))
        .map(|c| c[0].clone())
        .collect();
    Ok(nul_fields(&listed)
        .into_iter()
        .filter(|f| !records.contains(f))
        .collect())
}

/// What the check says, a line per finding, and whether it passed.
pub fn check(root: &str, tool: &str, allowed_file: &str) -> (String, bool) {
    let mut said: Vec<(bool, String)> = Vec::new();
    let allowed_path = Path::new(root).join(allowed_file);
    let (table, files) = match (
        read_allowed(&allowed_path.to_string_lossy()),
        live_files(root),
    ) {
        (Ok(a), Ok(f)) => (a, f),
        (a, f) => {
            said.extend([a.err(), f.err()].into_iter().flatten().map(|e| (false, e)));
            return report(&said);
        }
    };
    let (allowed, derived) = (table.allowed, table.derived);
    let mut naming = BTreeSet::new();
    let mut derived_words: BTreeMap<&str, usize> = BTreeMap::new();
    for file in &files {
        // a file that is gone from the tree, or a link to nowhere, names nothing
        let Ok(bytes) = std::fs::read(Path::new(root).join(file)) else {
            continue;
        };
        let text = String::from_utf8_lossy(&bytes);
        if let Some((path, _)) = derived.get_key_value(file) {
            // counted, never judged: the releases in it are its writer's answer to our pins
            let words = text.lines().map(|l| version_words(l, tool).len()).sum();
            derived_words.insert(path, words);
            continue;
        }
        for (n, line) in text.lines().enumerate() {
            for word in version_words(line, tool) {
                naming.insert(file.clone());
                let at = format!("{file}:{}: names `{}`", n + 1, word.text);
                match allowed.get(file) {
                    Some(row) if word.release.starts_with(&row.releases) => {}
                    Some(row) => said.push((
                        false,
                        format!(
                            "{at} - {allowed_file} allows this file only releases starting with {:?}",
                            row.releases
                        ),
                    )),
                    None => said.push((
                        false,
                        format!("{at} - the version belongs to the record of what it is about, not to a live file"),
                    )),
                }
            }
        }
    }
    for (file, row) in &allowed {
        let why = row.why.trim();
        if why.is_empty() || row.releases.is_empty() {
            said.push((
                false,
                format!("{file}: allowed in {allowed_file} with no why or no releases"),
            ));
        } else if naming.contains(file) {
            said.push((
                true,
                format!(
                    "{file}: names releases {}* of {tool}, allowed: {why}",
                    row.releases
                ),
            ));
        } else {
            said.push((
                false,
                format!("{file}: allowed in {allowed_file} but it names no {tool} version: remove the row"),
            ));
        }
    }
    for (file, row) in &derived {
        let why = row.why.trim();
        if allowed.contains_key(file) {
            said.push((
                false,
                format!(
                    "{file}: both allowed and derived in {allowed_file}: one row says what it is"
                ),
            ));
        } else if !LOCK_FILES.contains(&file.rsplit('/').next().unwrap_or(file)) {
            said.push((
                false,
                format!(
                    "{file}: derived in {allowed_file}, but only a lock file a tool writes is ({}): a file we write holds its versions itself",
                    LOCK_FILES.join(", ")
                ),
            ));
        } else if why.is_empty() {
            said.push((
                false,
                format!("{file}: derived in {allowed_file} with no why"),
            ));
        } else if let Some(words) = derived_words.get(file.as_str()) {
            said.push((
                true,
                format!("{file}: derived, its {words} {tool} versions are not a pin: {why}"),
            ));
        } else {
            said.push((
                false,
                format!("{file}: derived in {allowed_file} but no such live file: remove the row"),
            ));
        }
    }
    if said.iter().all(|(good, _)| *good) {
        said.push((
            true,
            format!(
                "{} live files name no {tool} version outside {allowed_file}",
                files.len()
            ),
        ));
    }
    report(&said)
}

/// The findings as printed, a line each, and whether all were good.
fn report(said: &[(bool, String)]) -> (String, bool) {
    let text = said
        .iter()
        .map(|(good, line)| format!("{}{line}\n", if *good { "ok    " } else { "FAIL  " }))
        .collect();
    (text, said.iter().all(|(good, _)| *good))
}

#[cfg(test)]
mod tests {
    use super::version_words;

    fn texts(line: &str) -> Vec<&str> {
        version_words(line, "frob")
            .into_iter()
            .map(|w| w.text)
            .collect()
    }

    #[test]
    fn each_written_form_is_a_version_word() {
        for (line, word, release) in [
            ("# since frob 1.2.3 it is so", "frob 1.2.3", "1.2.3"),
            ("at tag frob-v10.20.30)", "frob-v10.20.30", "10.20.30"),
            ("frob's 0.9.0 schema", "frob's 0.9.0", "0.9.0"),
            ("$w/bin/frob-9.8.7\"", "frob-9.8.7", "9.8.7"),
            (
                "root: `frob pack now` 1.2.3 of",
                "frob pack now` 1.2.3",
                "1.2.3",
            ),
            (
                "`frob pack now` (0.26.4 gives",
                "frob pack now` (0.26.4",
                "0.26.4",
            ),
            (
                "install-frob.sh pins 0.26.4 or later",
                "frob.sh pins 0.26.4",
                "0.26.4",
            ),
            ("naïve frob 1.2.3 – so", "frob 1.2.3", "1.2.3"),
            ("frob 1.2.3", "frob 1.2.3", "1.2.3"),
        ] {
            let found = version_words(line, "frob");
            assert_eq!(texts(line), [word], "{line}");
            assert_eq!(found[0].release, release, "{line}");
        }
    }

    #[test]
    fn a_line_without_a_release_close_after_the_name_has_none() {
        for line in [
            "frob reads it",
            "frob",
            "frob 1.2 is no release",
            "frob-vVERSION",
            "other 1.2.3",
            "frob 172.x",
            "frob answers on 172.16.43.1 port 23",
            "frob 1.2.3.4",
            "frob, which the lab's other tools have long since left behind, 1.2.3",
            "frob was 2 years old at 1.2.3",
        ] {
            assert!(texts(line).is_empty(), "{line}");
        }
    }

    #[test]
    fn two_words_in_one_line_are_both_found_and_a_name_said_twice_gives_one() {
        assert_eq!(
            texts("frob 1.2.3 kept what frob 1.0.0 said"),
            ["frob 1.2.3", "frob 1.0.0"]
        );
        assert_eq!(texts("frob reads frob 1.0.0"), ["frob 1.0.0"]);
    }
}
