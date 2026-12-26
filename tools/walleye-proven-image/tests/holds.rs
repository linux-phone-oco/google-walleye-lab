//! What "the tag holds every topic of the list proven" takes for held, run as the program on a made-up
//! kernel repository and lab. A topic/ branch: its commit is in the tag's history, nothing else. A
//! backport/ITEM/BASE branch: that, or merging it into the tag is clean and gives the tag's own tree (the tag
//! has its change as a commit of its own) - what the tag holds now, not a patch that once went by. A backport
//! branch with nothing over its base names no change and is refused.
//! The measure is the Top's (2026-12-26, item walleye-proven-8-two-starts); the case it was made for is
//! proven/8's backport/qrtr-announce-again/v7.3 beside int/walleye/proven/v7.3/6, a tag made by one
//! cherry-pick on /5.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

const CHECK: &str = "the tag holds every topic of the list proven";
const TAG: &str = "int/walleye/proven/v7.3/1";
const BACKPORT: &str = "backport/fix/v7.3";

/// A temporary folder with a kernel repository (`kernel/`), a lab (`lab/`) whose one image stands on [`TAG`],
/// and no built image.
struct Made {
    dir: PathBuf,
}

impl Made {
    /// The repository: the base `v7.3` with a file of three lines, [`BACKPORT`] that fixes its second line,
    /// topic/board that adds a file, and the branch `int` (checked out) holding the base and the topic.
    fn new(name: &str) -> Made {
        let dir = std::env::temp_dir().join(format!("holds-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("kernel")).unwrap();
        let made = Made { dir };
        made.git(&["init", "-q", "-b", "base"]);
        made.commit("net.c", "one\ntwo\nthree\n", "the base");
        made.git(&["tag", "v7.3"]);
        made.git(&["switch", "-q", "-c", BACKPORT]);
        made.commit("net.c", "one\ntwo, fixed\nthree\n", "the fix");
        made.git(&["switch", "-q", "-c", "topic/board", "v7.3"]);
        made.commit("board.dts", "the board\n", "the board");
        made.git(&["switch", "-q", "-c", "int"]);
        made
    }

    fn git(&self, args: &[&str]) -> String {
        let out = Command::new("git")
            .args([
                "-c",
                "user.name=made up",
                "-c",
                "user.email=made-up@example.invalid",
                "-c",
                "commit.gpgsign=false",
                "-c",
                "tag.gpgsign=false",
                "-c",
                "core.hooksPath=/dev/null",
            ])
            .args(args)
            .current_dir(self.dir.join("kernel"))
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    fn commit(&self, file: &str, holds: &str, subject: &str) {
        fs::write(self.dir.join("kernel").join(file), holds).unwrap();
        self.git(&["add", file]);
        self.git(&["commit", "-q", "-m", subject]);
    }

    /// Tag what is checked out as [`TAG`], annotated as rhizoid's tags are.
    fn tag(&self) {
        self.git(&["tag", "-a", "-m", "the list", TAG]);
    }

    /// The check's line where [lists.proven] holds these entries, each a branch still being tried.
    fn line(&self, branches: &[&str]) -> String {
        let entries: String = branches
            .iter()
            .map(|b| format!("\n[[lists.proven.entries]]\nbranch = \"{b}\"\nstate = \"trying\"\n"))
            .collect();
        self.line_of(&entries)
    }

    fn line_of(&self, entries: &str) -> String {
        let lab = self.dir.join("lab");
        fs::create_dir_all(lab.join("kernel")).unwrap();
        fs::create_dir_all(lab.join("tests/host")).unwrap();
        fs::write(lab.join("tests/host/proven-images.toml"), "").unwrap();
        fs::write(
            lab.join("device.toml"),
            format!(
                "[images.proven-1]\nsha256 = \"{}\"\nkernel_tag = \"{TAG}\"\n\n[layer.kernel]\ntag = \"{TAG}\"\n",
                "0".repeat(64)
            ),
        )
        .unwrap();
        fs::write(
            lab.join("kernel/topics.toml"),
            format!("[lists.proven]\nbase = \"v7.3\"\n{entries}"),
        )
        .unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_walleye-proven-image"))
            .args(["--image", "proven-1", "--lab"])
            .arg(&lab)
            .arg("--kernel-repo")
            .arg(self.dir.join("kernel"))
            .arg("--build")
            .arg(self.dir.join("build"))
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout).to_string();
        text.lines()
            .find(|l| l.contains(CHECK))
            .unwrap_or_else(|| panic!("no line of the check in:\n{text}"))
            .to_string()
    }
}

impl Drop for Made {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn ok(line: &str) {
    assert!(line.starts_with(&format!("ok   {CHECK}")), "{line}");
}

fn refused(line: &str, says: &str) {
    assert!(line.starts_with(&format!("FAIL {CHECK}")), "{line}");
    assert!(line.contains(says), "{line}");
}

#[test]
fn a_backport_whose_change_the_tag_has_as_a_commit_of_its_own_is_held_merge_clean() {
    let made = Made::new("merge-clean");
    made.git(&["cherry-pick", BACKPORT]);
    made.tag();
    let line = made.line(&["topic/board", BACKPORT]);
    ok(&line);
    assert!(
        line.contains(&format!("as ancestors: 1, merge-clean: {BACKPORT}")),
        "{line}"
    );
}

#[test]
fn a_known_good_backport_is_held_by_the_commit_its_entry_names() {
    let made = Made::new("known-good");
    made.git(&["cherry-pick", BACKPORT]);
    made.tag();
    let tested = made.git(&["rev-parse", BACKPORT]);
    // the branch moved on after the run: the tag lacks the new commit, and the entry does not name it
    made.git(&["switch", "-q", BACKPORT]);
    made.commit("later.c", "not proven\n", "after the run");
    let line = made.line_of(&format!(
        "\n[[lists.proven.entries]]\nbranch = \"{BACKPORT}\"\nstate = \"known-good\"\ntest_run = \"run-1\"\ntested_commit = \"{tested}\"\n"
    ));
    ok(&line);
    assert!(line.contains(&format!("merge-clean: {BACKPORT}")), "{line}");
}

/// A second commit on [`BACKPORT`]: the fix in two parts.
fn second_part(made: &Made) -> String {
    made.git(&["switch", "-q", BACKPORT]);
    made.commit("other.c", "the other half\n", "the fix, part 2");
    let part = made.git(&["rev-parse", "HEAD"]);
    made.git(&["switch", "-q", "int"]);
    part
}

#[test]
fn a_tag_with_only_the_last_commit_of_a_backport_is_refused() {
    let made = Made::new("last-only");
    let part = second_part(&made);
    made.git(&["cherry-pick", &part]);
    made.tag();
    refused(&made.line(&[BACKPORT]), "the tag does not hold its change");
}

#[test]
fn a_part_merged_then_reverted_is_refused_though_the_rest_is_in_the_tag() {
    let made = Made::new("part-reverted");
    made.git(&["merge", "-q", "--no-ff", "-m", "part 1 merged", BACKPORT]);
    made.git(&["revert", "--no-edit", "-m", "1", "HEAD"]);
    let part = second_part(&made);
    made.git(&["cherry-pick", &part]);
    made.tag();
    refused(
        &made.line(&[BACKPORT]),
        "part of it is in the tag's history and part is not",
    );
}

#[test]
fn a_fix_merged_then_reverted_is_refused_though_the_branch_moved_on_by_an_empty_commit() {
    let made = Made::new("empty-tip");
    made.git(&["merge", "-q", "--no-ff", "-m", "the fix merged", BACKPORT]);
    made.git(&["revert", "--no-edit", "-m", "1", "HEAD"]);
    made.git(&["switch", "-q", BACKPORT]);
    made.git(&["commit", "-q", "--allow-empty", "-m", "a cover letter"]);
    made.git(&["switch", "-q", "int"]);
    made.tag();
    refused(
        &made.line(&[BACKPORT]),
        "part of it is in the tag's history and part is not",
    );
}

#[test]
fn a_backport_in_the_tags_history_is_held_as_an_ancestor() {
    let made = Made::new("ancestor");
    made.git(&["merge", "-q", "--no-ff", "-m", "the fix merged", BACKPORT]);
    made.tag();
    let line = made.line(&["topic/board", BACKPORT]);
    ok(&line);
    assert!(
        line.contains("all as ancestors") && !line.contains("merge-clean"),
        "{line}"
    );
}

#[test]
fn a_tag_without_the_fix_is_refused() {
    let made = Made::new("without");
    made.tag();
    refused(
        &made.line(&["topic/board", BACKPORT]),
        "the tag does not hold its change",
    );
}

#[test]
fn a_tag_where_the_fix_was_reverted_is_refused() {
    let made = Made::new("reverted");
    made.git(&["cherry-pick", BACKPORT]);
    made.git(&["revert", "--no-edit", "HEAD"]);
    made.tag();
    refused(
        &made.line(&["topic/board", BACKPORT]),
        "the tag does not hold its change",
    );
}

#[test]
fn a_tag_that_changed_the_same_lines_otherwise_is_refused() {
    let made = Made::new("conflict");
    made.commit("net.c", "one\ntwo, otherwise\nthree\n", "another change");
    made.tag();
    refused(
        &made.line(&["topic/board", BACKPORT]),
        "merging it into the tag is not clean",
    );
}

#[test]
fn a_backport_with_nothing_over_its_base_is_refused_never_passed_empty() {
    let made = Made::new("nothing");
    made.tag();
    made.git(&["branch", "backport/at-the-base/v7.3", "v7.3"]);
    made.git(&["switch", "-q", BACKPORT]);
    made.git(&["revert", "--no-edit", "HEAD"]);
    for branch in ["backport/at-the-base/v7.3", BACKPORT] {
        refused(&made.line(&[branch]), "nothing over its base v7.3");
    }
}

#[test]
fn a_backport_whose_base_is_not_in_the_clone_is_refused() {
    let made = Made::new("no-base");
    made.git(&["cherry-pick", BACKPORT]);
    made.tag();
    made.git(&["branch", "backport/fix/v9.9", BACKPORT]);
    refused(&made.line(&["backport/fix/v9.9"]), "its base v9.9");
}

#[test]
fn a_topic_with_the_same_change_but_not_in_the_history_is_refused() {
    let made = Made::new("topic");
    made.git(&["cherry-pick", BACKPORT]);
    made.tag();
    made.git(&["branch", "topic/fix", BACKPORT]);
    for branch in ["topic/fix", "archive/fix"] {
        made.git(&["branch", "-f", branch, BACKPORT]);
        refused(
            &made.line(&["topic/board", branch]),
            &format!("{branch} ({branch}) is not in the history of {TAG}"),
        );
    }
}
