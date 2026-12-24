//! The gate on small git trees made here (a made-up tool, `frob`, so this file names no real version), then on
//! the lab itself. Which files are history is asked of git in each tree, by the attribute rhizoid reads.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const TABLE: &str = "allowed.toml";

fn lab() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn run(root: &Path, tool: &str, allowed: &str) -> (i32, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_walleye-version-words"))
        .args(["--root", root.to_str().unwrap()])
        .args(["--tool", tool, "--allowed", allowed])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&o.stdout).to_string() + &String::from_utf8_lossy(&o.stderr);
    (o.status.code().unwrap_or(-1), text)
}

/// A git tree in a folder of its own, removed when the test ends.
struct Tree(PathBuf);

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

impl Tree {
    /// The tree with `files` tracked.
    fn of(name: &str, files: &[(&str, &str)]) -> Tree {
        let d = std::env::temp_dir().join(format!("wvw-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        for (path, text) in files {
            let p = d.join(path);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, text).unwrap();
        }
        for args in [["init", "-q"], ["add", "-A"]] {
            let s = Command::new("git")
                .arg("-C")
                .arg(&d)
                .args(args)
                .status()
                .unwrap();
            assert!(s.success(), "git {args:?}");
        }
        Tree(d)
    }

    fn says(&self) -> (i32, String) {
        run(&self.0, "frob", TABLE)
    }
}

const NO_ROWS: (&str, &str) = (TABLE, "");
const TEST_ROW: (&str, &str) = (
    TABLE,
    "[allowed.\"tests/install frob.sh\"]\nreleases = \"9.8.\"\nwhy = \"made-up releases\"\n",
);
const INSTALLER_TEST: (&str, &str) = ("tests/install frob.sh", "serve frob-v9.8.7\n");

#[test]
fn a_tree_whose_allowed_file_alone_names_a_version_passes() {
    let t = Tree::of(
        "clean",
        &[
            TEST_ROW,
            INSTALLER_TEST,
            ("device.toml", "# frob reads this\n"),
        ],
    );
    let (code, out) = t.says();
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains(
            "tests/install frob.sh: names releases 9.8.* of frob, allowed: made-up releases"
        ),
        "{out}"
    );
}

#[test]
fn a_comment_naming_a_version_is_refused_with_its_place() {
    let t = Tree::of(
        "comment",
        &[
            NO_ROWS,
            ("device.toml", "a = 1\n# packed by `frob pack now` 1.2.3\n"),
            ("tests/host/x.sh", "# LAB at tag frob-v1.0.0\n"),
        ],
    );
    let (code, out) = t.says();
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("device.toml:2: names `frob pack now` 1.2.3`"),
        "{out}"
    );
    assert!(
        out.contains("tests/host/x.sh:1: names `frob-v1.0.0`"),
        "{out}"
    );
}

#[test]
fn a_file_git_marks_as_a_record_may_name_versions_and_a_mark_taken_back_is_none() {
    let notes = ("research/run-1/notes.md", "packed by frob 1.2.3\n");
    let marked = Tree::of(
        "records",
        &[
            NO_ROWS,
            (".gitattributes", "research/** rhizoid-records\n"),
            notes,
        ],
    );
    let (code, out) = marked.says();
    assert_eq!(code, 0, "{out}");
    // without the mark, or with it taken back either way, the same file is refused: the mark is what excuses it
    for (name, attributes) in [
        ("no-mark", ""),
        (
            "unset",
            "research/** rhizoid-records\nresearch/run-1/* -rhizoid-records\n",
        ),
        ("false", "research/** rhizoid-records=false\n"),
    ] {
        let t = Tree::of(name, &[NO_ROWS, (".gitattributes", attributes), notes]);
        let (code, out) = t.says();
        assert_eq!(code, 1, "{name}: {out}");
        assert!(out.contains("research/run-1/notes.md:1"), "{name}: {out}");
    }
}

#[test]
fn an_allowed_file_naming_another_release_is_refused() {
    let t = Tree::of(
        "other-release",
        &[
            TEST_ROW,
            (INSTALLER_TEST.0, "serve frob-v9.8.7\nwant frob 1.2.3\n"),
        ],
    );
    let (code, out) = t.says();
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("tests/install frob.sh:2: names `frob 1.2.3`"),
        "{out}"
    );
    assert!(!out.contains("frob.sh:1:"), "{out}");
}

#[test]
fn an_allowed_row_that_allows_nothing_is_refused() {
    let t = Tree::of(
        "stale",
        &[TEST_ROW, (INSTALLER_TEST.0, "serve a release\n")],
    );
    let (code, out) = t.says();
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("tests/install frob.sh: allowed in allowed.toml but it names no frob version"),
        "{out}"
    );
}

#[test]
fn an_allowed_row_with_no_why_is_refused() {
    let t = Tree::of(
        "no-why",
        &[
            (
                TABLE,
                "[allowed.\"tests/install frob.sh\"]\nreleases = \"9.8.\"\nwhy = \" \"\n",
            ),
            INSTALLER_TEST,
        ],
    );
    let (code, out) = t.says();
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("with no why"), "{out}");
}

/// A lock file as cargo writes it when two releases of one crate are locked: each dependent names its own (`"NAME VERSION",`).
const LOCK: (&str, &str) = (
    "steps/Cargo.lock",
    "[[package]]\nname = \"a\"\ndependencies = [\n \"frob 1.2.3\",\n]\n\n[[package]]\nname = \"b\"\ndependencies = [\n \"frob 1.0.0\",\n]\n",
);
const DERIVED_ROW: (&str, &str) = (
    TABLE,
    "[derived.\"steps/Cargo.lock\"]\nwhy = \"cargo writes it\"\n",
);

#[test]
fn a_derived_file_may_name_any_release_and_is_said() {
    let t = Tree::of("derived", &[DERIVED_ROW, LOCK]);
    let (code, out) = t.says();
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains(
            "steps/Cargo.lock: derived, its 2 frob versions are not a pin: cargo writes it"
        ),
        "{out}"
    );
    // without the row the same file is refused: the row is what excuses it
    let (code, out) = Tree::of("derived-no-row", &[NO_ROWS, LOCK]).says();
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("steps/Cargo.lock:4: names `frob 1.2.3`"),
        "{out}"
    );
}

#[test]
fn a_derived_file_that_names_no_version_today_still_passes() {
    // a lock names the release beside the crate only while two are locked: the row outlives the bump that ends that
    let t = Tree::of(
        "derived-quiet",
        &[DERIVED_ROW, (LOCK.0, "[[package]]\nname = \"frob\"\n")],
    );
    let (code, out) = t.says();
    assert_eq!(code, 0, "{out}");
}

#[test]
fn a_pin_outside_the_table_is_refused_beside_a_derived_file() {
    let t = Tree::of(
        "derived-and-pin",
        &[
            DERIVED_ROW,
            LOCK,
            ("steps/Cargo.toml", "# built against frob 1.2.3\n"),
            ("other/Cargo.lock", LOCK.1),
        ],
    );
    let (code, out) = t.says();
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("steps/Cargo.toml:1: names `frob 1.2.3`"),
        "{out}"
    );
    // the row is one file's, by its path: another lock is not excused by it
    assert!(
        out.contains("other/Cargo.lock:4: names `frob 1.2.3`"),
        "{out}"
    );
    assert!(!out.contains("FAIL  steps/Cargo.lock"), "{out}");
}

#[test]
fn a_derived_row_with_no_why_or_no_file_or_an_allowed_row_too_is_refused() {
    for (name, table, says) in [
        (
            "derived-no-why",
            "[derived.\"steps/Cargo.lock\"]\nwhy = \" \"\n",
            "with no why",
        ),
        (
            "derived-no-file",
            "[derived.\"steps/Cargo.lock\"]\nwhy = \"cargo writes it\"\n[derived.\"gone/Cargo.lock\"]\nwhy = \"cargo writes it\"\n",
            "gone/Cargo.lock: derived in allowed.toml but no such live file: remove the row",
        ),
        (
            "derived-and-allowed",
            "[derived.\"steps/Cargo.lock\"]\nwhy = \"cargo writes it\"\n[allowed.\"steps/Cargo.lock\"]\nreleases = \"1.\"\nwhy = \"both\"\n",
            "steps/Cargo.lock: both allowed and derived in allowed.toml",
        ),
    ] {
        let (code, out) = Tree::of(name, &[(TABLE, table), LOCK]).says();
        assert_eq!(code, 1, "{name}: {out}");
        assert!(out.contains(says), "{name}: {out}");
    }
}

/// A derived row cannot excuse a file we write ourselves - the manifest, a script - whatever its why: only a lock file's name is taken.
#[test]
fn a_derived_row_for_a_file_that_is_no_lock_file_is_refused() {
    let t = Tree::of(
        "derived-not-a-lock",
        &[
            (
                TABLE,
                "[derived.\"device.toml\"]\nwhy = \"it is written by a tool, honest\"\n",
            ),
            ("device.toml", "# packed by frob 1.2.3\n"),
        ],
    );
    let (code, out) = t.says();
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("device.toml: derived in allowed.toml, but only a lock file a tool writes is (Cargo.lock)"),
        "{out}"
    );
}

#[test]
fn a_missing_table_is_an_error_not_a_pass() {
    let t = Tree::of("no-table", &[INSTALLER_TEST]);
    let (code, out) = t.says();
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("cannot read"), "{out}");
}

#[test]
fn the_lab_names_no_osfact_version_but_where_its_table_allows() {
    let (code, out) = run(&lab(), "osfact", "tests/host/version-words-allowed.toml");
    assert_eq!(code, 0, "{out}");
}
