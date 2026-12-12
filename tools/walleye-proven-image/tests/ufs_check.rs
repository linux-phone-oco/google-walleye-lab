//! The lab's ufs-sustained-read check, run on the host with a made-up `dd` first on its PATH (item
//! walleye-ufs-sustained-read-has-a-deadline). No card is read: what is proven here is the check's own
//! wait - that a read which never returns ends in a fail line at the step's deadline, the reader killed -
//! and that its older outcomes still stand. That the real read passes on the phone is keeper run 35's
//! (research walleye-proven-4-run-35-ufs-reads-on-the-composed-base: three steps, rc=0, 4 s at most).
//! NOT proven here, and by no test on a host: a dd that SIGKILL cannot end. What stands for it is a child
//! of the reader that keeps the check's stdout after the kill; a step ending with 0 after a silence of 3 s
//! or more is not driven either (the check's older line, unchanged).
//! Sources of what is expected: the check's own lines; `rchar` of /proc/PID/io (the kernel's
//! Documentation/filesystems/proc.rst, "3.3 /proc/<pid>/io": bytes the task caused to be read). The two
//! words of the suite's library are a stand-in, as tests/host/power-supply-root.sh's health_words writes
//! them: the line's form here is the stand-in's, not lab-tools' lib.sh's.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use walleye_proven_image::ufs;

const HEALTH_WORDS: &str = r#"say() { printf "%s %s %s %s\n" "$3" "$1" "$2" "$4"; }
check() { if [ "$3" = true ]; then say "$1" "$2" pass "$4"; else say "$1" "$2" fail "$4"; fi; }
"#;

struct Run {
    out: String,
    log: String,
    took: Duration,
}

/// A folder of this test's own under the crate's target, emptied.
fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("bin")).expect("scratch");
    dir
}

/// Runs the lab's check with `dd` standing in for the real one and each step allowed `deadline`.
fn run_with(dir: &Path, dd: &str, deadline: &str) -> Run {
    let fake = dir.join("bin/dd");
    fs::write(&fake, dd).expect("dd");
    fs::set_permissions(&fake, fs::Permissions::from_mode(0o755)).expect("mode");
    fs::write(dir.join("lib.sh"), HEALTH_WORDS).expect("lib");
    fs::write(dir.join("disk"), b"a stand-in, never read").expect("disk");
    let check = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(ufs::CHECK_IN_LAB);
    let path = format!(
        "{}:{}",
        dir.join("bin").display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let started = Instant::now();
    // output() reads to the end of the check's stdout, as the suite's runner does: a child of the check
    // that kept that pipe open would hold it here
    let out = Command::new("sh")
        .arg(&check)
        .env("PATH", path)
        .env("LPOCO_HEALTH_LIB", dir.join("lib.sh"))
        .env("UFS_DISK", dir.join("disk"))
        .env("UFS_LOG", dir.join("ramp.log"))
        .env("UFS_STEP_DEADLINE", deadline)
        .env("BIG", dir.join("big"))
        .env("DDPID", dir.join("dd.pid"))
        .env("CALLS", dir.join("calls"))
        .output()
        .expect("sh");
    Run {
        out: String::from_utf8_lossy(&out.stdout).into_owned(),
        log: fs::read_to_string(dir.join("ramp.log")).unwrap_or_default(),
        took: started.elapsed(),
    }
}

/// The names the check left beside its log, the log aside.
fn left_beside_the_log(dir: &Path) -> Vec<String> {
    fs::read_dir(dir)
        .expect("dir")
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| n.starts_with("ramp") && n != "ramp.log")
        .collect()
}

/// Whether the process whose pid `file` holds is gone within a second.
fn is_gone(file: &Path) -> bool {
    let pid = fs::read_to_string(file).expect("the made-up dd wrote no pid");
    let proc = PathBuf::from("/proc").join(pid.trim());
    for _ in 0..20 {
        if !proc.exists() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    false
}

/// The end of a made-up dd that never returns: the host's real dd (this folder taken off the PATH) reads
/// $BIG whole in one read(2) and then waits for ever, writing into a pipe nobody drains (the pipe's only
/// reader is its own descriptor). The read is dd's own, so rchar counts it on any host: cat and tail do
/// not do - where they splice or copy_file_range to /dev/null rchar stays 0 (seen on the CI runner).
const READS_THEN_STAYS: &str = "PATH=${PATH#*:}\n[ -p \"$BIG.never\" ] || mkfifo \"$BIG.never\"\nexec 3<> \"$BIG.never\"\nexec dd if=\"$BIG\" of=/dev/fd/3 bs=3M 2> /dev/null\n";

/// A dd that never returns, a child of it keeping the check's stdout for a while.
fn never_returns() -> String {
    format!("#!/bin/sh\necho $$ > \"$DDPID\"\nsleep 20 &\n{READS_THEN_STAYS}")
}

#[test]
fn a_read_that_never_returns_ends_at_the_deadline_killed_naming_what_was_read() {
    let dir = scratch("never-returns");
    fs::write(dir.join("big"), vec![0u8; 3 << 20]).expect("big");
    let run = run_with(&dir, &never_returns(), "2");
    assert!(
        run.took < Duration::from_secs(10),
        "the check took {:?} with a 2 s deadline: it waited on its dd",
        run.took
    );
    // the longest gap is the host's own (1 s, more under load): not asserted
    assert!(
        run.out.starts_with(
            "fail ufs-sustained-read storage-ufs first silent step 64 MiB (dd timeout after 2 s, 3 MiB read, longest gap "
        ),
        "{}",
        run.out
    );
    assert!(
        run.out
            .trim()
            .ends_with(&format!(" s); steps in {}", dir.join("ramp.log").display())),
        "{}",
        run.out
    );
    assert!(
        run.log
            .contains("step 64 MiB end rc=timeout after 2 s, 3 MiB read"),
        "{}",
        run.log
    );
    assert!(
        !run.log.contains("step 256 MiB"),
        "a step ran after the one that timed out: {}",
        run.log
    );
    assert!(
        is_gone(&dir.join("dd.pid")),
        "the reader still runs: not killed"
    );
    assert_eq!(left_beside_the_log(&dir), Vec::<String>::new());
}

#[test]
fn a_later_step_that_never_returns_is_the_one_named() {
    let dir = scratch("second-never-returns");
    fs::write(dir.join("big"), vec![0u8; 1 << 20]).expect("big");
    // the first call ends at once, every later one never returns
    let dd = format!(
        "#!/bin/sh\necho x >> \"$CALLS\"\n[ \"$(wc -l < \"$CALLS\")\" -gt 1 ] || exit 0\n{READS_THEN_STAYS}"
    );
    let run = run_with(&dir, &dd, "1");
    assert!(
        run.out.starts_with(
            "fail ufs-sustained-read storage-ufs first silent step 256 MiB (dd timeout after 1 s, 1 MiB read, "
        ),
        "{}",
        run.out
    );
    assert!(run.log.contains("step 64 MiB end rc=0 "), "{}", run.log);
    assert!(!run.log.contains("step 1024 MiB"), "{}", run.log);
}

#[test]
fn three_reads_that_end_pass_and_leave_only_the_log() {
    let dir = scratch("ends");
    let run = run_with(&dir, "#!/bin/sh\nexit 0\n", "5");
    assert_eq!(
        run.out.trim(),
        format!(
            "pass ufs-sustained-read storage-ufs steps in {}",
            dir.join("ramp.log").display()
        )
    );
    for mb in [64, 256, 1024] {
        assert!(
            run.log.contains(&format!("step {mb} MiB end rc=0 ")),
            "{}",
            run.log
        );
    }
    assert_eq!(left_beside_the_log(&dir), Vec::<String>::new());
}

#[test]
fn a_read_that_ended_is_not_a_timeout_however_short_the_deadline() {
    // deadline 0: every step is past it at the loop's first look, and each has ended by then
    let dir = scratch("ended-at-the-deadline");
    let run = run_with(&dir, "#!/bin/sh\nexit 0\n", "0");
    assert!(
        run.out.starts_with("pass ufs-sustained-read storage-ufs "),
        "{}{}",
        run.out,
        run.log
    );
}

#[test]
fn a_read_that_fails_names_its_step_and_status() {
    let dir = scratch("fails");
    let run = run_with(&dir, "#!/bin/sh\nexit 1\n", "5");
    assert!(
        run.out.starts_with(
            "fail ufs-sustained-read storage-ufs first silent step 64 MiB (dd rc=1, longest gap "
        ),
        "{}",
        run.out
    );
}

#[test]
fn a_deadline_that_is_no_number_fails_at_once_and_reads_nothing() {
    let dir = scratch("no-number");
    fs::write(dir.join("big"), vec![0u8; 1 << 20]).expect("big");
    let run = run_with(&dir, &never_returns(), "abc");
    assert!(run.took < Duration::from_secs(5), "{:?}", run.took);
    assert_eq!(
        run.out.trim(),
        "fail ufs-sustained-read storage-ufs UFS_STEP_DEADLINE is 'abc', not a number of seconds: nothing read"
    );
    assert!(
        !dir.join("dd.pid").exists(),
        "the reader ran without a deadline"
    );
}
