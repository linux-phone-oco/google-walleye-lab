//! The check proves itself on stand-ins for rmtfs-storage-open that this test writes: one that answers as
//! the patched storage.c does (seen on the lab host, research/modem-calls/2026-12-23-fsg-oem-timed), and
//! one for each way the answer can be wrong. Their words for a refusal are rmtfs 1.3's own (storage.c).

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use walleye_rmtfs_fsg_oem::{check, judge_built, Inputs, Verdict, ASKED};

const FSG: &[u8] = b"the fsg copy\0with a NUL and \xff bytes\n";
/// As the patched table answers: the two names and fsg itself from modem_fsg, anything else refused.
const PATCHED: &str = r#"case $2 in /boot/modem_fsg|/boot/modem_fsg_oem_1|/boot/modem_fsg_oem_2) head -c "$3" "$1/modem_fsg";; *) echo "[RMTFS storage] request for unknown partition '$2', rejecting" >&2; exit 1;; esac"#;
/// As rmtfs 1.3 answers without the patch: the fault of run modem-boot-20261220-160641.
const UNPATCHED: &str = r#"case $2 in /boot/modem_fsg) head -c "$3" "$1/modem_fsg";; *) echo "[RMTFS storage] request for unknown partition '$2', rejecting" >&2; exit 1;; esac"#;
const OPENS_ANYTHING: &str = r#"head -c "$3" "$1/modem_fsg""#;
const OTHER_BYTES: &str = r#"case $2 in /boot/modem_fsg_oem_3) echo "[RMTFS storage] request for unknown partition '$2', rejecting" >&2; exit 1;; *) head -c "$3" /dev/zero;; esac"#;
const WRITES_THE_FILE: &str = r#"case $2 in /boot/modem_fsg_oem_3) echo "[RMTFS storage] request for unknown partition '$2', rejecting" >&2; exit 1;; *) head -c "$3" "$1/modem_fsg"; printf x >> "$1/modem_fsg";; esac"#;

/// A folder of this test's own with the storage, a built rmtfs holding `names`, and the stand-in.
fn inputs(test: &str, names: &[&str], stand_in: &str) -> Inputs {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(test);
    let _ = std::fs::remove_dir_all(&dir);
    let storage = dir.join("storage");
    std::fs::create_dir_all(&storage).expect("the test's folder");
    std::fs::write(storage.join("modem_fsg"), FSG).expect("modem_fsg written");
    let mut built = b"\x7fELF ... /boot/modem_fsg\0".to_vec();
    for name in names {
        built.extend(name.bytes().chain([0]));
    }
    let rmtfs = dir.join("rmtfs");
    std::fs::write(&rmtfs, built).expect("rmtfs written");
    let storage_open = runnable(&dir, &format!("#!/bin/sh\n{stand_in}\n"));
    Inputs {
        rmtfs: Some(rmtfs),
        storage_open: Some(storage_open),
        storage: Some(storage),
        qemu: None,
    }
}

/// The stand-in as a file to run, written by `cp` and never by this process. A file this process holds
/// open for writing is held by every child another test's thread forks at that moment, until that child's
/// exec; run meanwhile, it is refused with 'Text file busy' (ETXTBSY: 13 of 50 runs on the lab host,
/// 2026-12-23, and CI on #2051). No thread here has `cp`'s descriptor, so none can pass it on.
fn runnable(dir: &Path, text: &str) -> PathBuf {
    let source = dir.join("rmtfs-storage-open.text");
    std::fs::write(&source, text).expect("stand-in's text written");
    let storage_open = dir.join("rmtfs-storage-open");
    let copied = Command::new("cp")
        .arg(&source)
        .arg(&storage_open)
        .status()
        .expect("cp ran");
    assert!(copied.success(), "cp wrote the stand-in");
    std::fs::set_permissions(&storage_open, PermissionsExt::from_mode(0o755))
        .expect("made runnable");
    storage_open
}

fn fails_with(test: &str, names: &[&str], stand_in: &str, line: &str) {
    let (text, verdict) = check(&inputs(test, names, stand_in));
    assert_eq!(verdict, Verdict::Fail, "{text}");
    assert!(text.contains(line), "no line `{line}` in:\n{text}");
}

#[test]
fn a_patched_rmtfs_passes_every_reading() {
    let (text, verdict) = check(&inputs("patched", &ASKED, PATCHED));
    assert_eq!(verdict, Verdict::Pass, "{text}");
    assert_eq!(
        text.lines().filter(|l| l.starts_with("ok  ")).count(),
        6,
        "{text}"
    );
    assert!(
        text.contains(&format!(
            "ok   storage.c asked /boot/modem_fsg_oem_1: opened, its {} bytes are modem_fsg's",
            FSG.len()
        )),
        "{text}"
    );
    assert!(text.ends_with("pass walleye-rmtfs-fsg-oem host the built rmtfs holds both names, its storage table opens each as modem_fsg, refuses a name it lacks, and left modem_fsg as it was\n"), "{text}");
}

#[test]
fn the_rmtfs_of_run_41_fails_with_its_own_refusal() {
    fails_with(
        "unpatched",
        &[],
        UNPATCHED,
        "FAIL storage.c asked /boot/modem_fsg_oem_2: refused; it said: [RMTFS storage] request for unknown partition '/boot/modem_fsg_oem_2', rejecting",
    );
    let (text, _) = check(&inputs("unpatched-built", &[], UNPATCHED));
    assert!(
        text.contains("FAIL the built rmtfs, /boot/modem_fsg_oem_1: the name is not in the file"),
        "{text}"
    );
}

#[test]
fn a_built_file_with_one_name_only_fails_though_the_table_answers() {
    fails_with(
        "one-name",
        &ASKED[..1],
        PATCHED,
        "FAIL the built rmtfs, /boot/modem_fsg_oem_2: the name is not in the file",
    );
}

#[test]
fn a_longer_name_is_not_the_name() {
    assert!(!judge_built(b"/boot/modem_fsg_oem_10\0", "/boot/modem_fsg_oem_1").0);
    assert!(judge_built(b"x\0/boot/modem_fsg_oem_1\0", "/boot/modem_fsg_oem_1").0);
}

#[test]
fn a_path_that_opens_anything_proves_nothing_and_fails() {
    fails_with(
        "opens-anything",
        &ASKED,
        OPENS_ANYTHING,
        "FAIL storage.c asked /boot/modem_fsg_oem_3: opened: the table is not what answers, so the opens above prove nothing",
    );
}

#[test]
fn bytes_that_are_not_the_fsg_copys_fail() {
    fails_with(
        "other-bytes",
        &ASKED,
        OTHER_BYTES,
        &format!("FAIL storage.c asked /boot/modem_fsg_oem_1: opened, but its {0} bytes are not modem_fsg's {0}", FSG.len()),
    );
}

#[test]
fn a_write_that_reaches_the_file_fails() {
    fails_with(
        "writes",
        &ASKED,
        WRITES_THE_FILE,
        "FAIL modem_fsg after the opens: its bytes changed: a write reached the file",
    );
}

#[test]
fn what_is_not_there_is_a_skip_and_nothing_is_run() {
    let mut i = inputs("no-storage", &ASKED, PATCHED);
    std::fs::remove_file(i.storage.as_ref().unwrap().join("modem_fsg")).unwrap();
    let (text, verdict) = check(&i);
    assert_eq!(verdict, Verdict::Skip);
    assert!(
        text.starts_with("skip walleye-rmtfs-fsg-oem host ")
            && text.ends_with("modem_fsg is not a file: not known yet\n"),
        "{text}"
    );
    i.qemu = Some(PathBuf::from("/nonexistent/qemu"));
    assert_eq!(check(&i).0, "skip walleye-rmtfs-fsg-oem host the emulator /nonexistent/qemu is not a file: not known yet\n");
}

#[test]
fn the_program_says_how_to_ask_it_and_skips_when_given_nothing() {
    let program = env!("CARGO_BIN_EXE_walleye-rmtfs-fsg-oem");
    let help = Command::new(program)
        .arg("--help")
        .output()
        .expect("--help ran");
    assert!(help.status.success());
    let text = String::from_utf8_lossy(&help.stdout);
    for word in [
        "--rmtfs FILE",
        "--storage-open FILE",
        "--storage DIR",
        "--qemu FILE",
    ] {
        assert!(text.contains(word), "--help lacks {word}: {text}");
    }
    let bare = Command::new(program)
        .env_remove("RMTFS")
        .env_remove("RMTFS_STORAGE_OPEN")
        .output()
        .expect("the bare run ran");
    assert_eq!(bare.status.code(), Some(2));
    assert_eq!(
        String::from_utf8_lossy(&bare.stdout),
        "skip walleye-rmtfs-fsg-oem host no file given for rmtfs: not known yet\n"
    );
}
