//! Roots made from text the phone printed, so walleye's own health checks (tests/health/base/*.sh) are
//! proven on the host and never on the phone (item walleye-health-selftests-in-rust).
//!
//! A capture is a `power-supply-facts-*.cap` of tests/fixtures/phone-text: comment lines, then per supply
//! a `== NAME` line and `KEY=VALUE` lines, the value what `cat` of that sysfs file printed on the phone.
//! [`Supplies::read`] parses one, [`Supplies::lay`] writes it as `ROOT/sys/class/power_supply`, and
//! [`said`] runs a check on such a root (the check reads `LPOCO_HEALTH_ROOT`).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

/// What busybox `cat` printed where the phone had no such file: the key then gets no file in the root.
const NO_SUCH_FILE: &str = "cat: can't open";

/// The words of the suite's library the checks use (`say`, `check`, `klog`: lab-tools health/suite/lib.sh),
/// a stand-in, since the lab's CI has no lab-tools: a line here reads `RESULT TEST COMPONENT DETAIL`, and
/// the kernel log is the root's `klog` file (empty where the root has none).
const HEALTH_WORDS: &str = r#"say() { printf "%s %s %s %s\n" "$3" "$1" "$2" "$4"; }
check() { if [ "$3" = true ]; then say "$1" "$2" pass "$4"; else say "$1" "$2" fail "$4"; fi; }
klog() { cat "${LPOCO_HEALTH_ROOT:-}/klog" 2>/dev/null; }
"#;

/// One power supply as the phone printed it: its name and the files it could read, in the capture's order.
#[derive(Debug, PartialEq, Eq)]
pub struct Supply {
    pub name: String,
    pub files: Vec<(String, String)>,
}

/// The power supplies of one capture.
#[derive(Debug, PartialEq, Eq)]
pub struct Supplies(pub Vec<Supply>);

impl Supplies {
    /// Parses a capture's text. A `KEY=VALUE` line before any `== NAME` line belongs to no supply, and a
    /// line that is neither is not a capture's: both are refused with the line's number.
    pub fn read(capture: &str) -> Result<Self, String> {
        let mut supplies: Vec<Supply> = Vec::new();
        for (at, line) in capture.lines().enumerate() {
            if line.starts_with('#') || line.trim().is_empty() {
                continue;
            }
            if let Some(name) = line.strip_prefix("== ") {
                supplies.push(Supply {
                    name: name.to_string(),
                    files: Vec::new(),
                });
                continue;
            }
            let (key, value) = line.split_once('=').ok_or(format!(
                "line {}: neither `== NAME` nor KEY=VALUE: {line}",
                at + 1
            ))?;
            let supply = supplies.last_mut().ok_or(format!(
                "line {}: {key} comes before any `== NAME` line",
                at + 1
            ))?;
            if !value.starts_with(NO_SUCH_FILE) {
                supply.files.push((key.to_string(), value.to_string()));
            }
        }
        Ok(Self(supplies))
    }

    /// Writes the supplies under `root` as sysfs shows them: a folder per supply in
    /// `sys/class/power_supply`, a file per key the phone could read, its value and a newline.
    pub fn lay(&self, root: &Path) -> io::Result<()> {
        let class = root.join(POWER_SUPPLY);
        fs::create_dir_all(&class)?;
        for supply in &self.0 {
            let dir = class.join(&supply.name);
            fs::create_dir_all(&dir)?;
            for (key, value) in &supply.files {
                fs::write(dir.join(key), format!("{value}\n"))?;
            }
        }
        Ok(())
    }
}

/// Where sysfs keeps the power supplies, under a root.
pub const POWER_SUPPLY: &str = "sys/class/power_supply";

/// The lab's folder (the repository this crate is a tool of).
pub fn lab() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// An empty folder named `name` under `scratch`.
pub fn empty(scratch: &Path, name: &str) -> PathBuf {
    let dir = scratch.join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    dir
}

/// A root named `name` under `scratch`, holding the supplies of the lab's capture `capture` (a file of
/// tests/fixtures/phone-text).
pub fn root_of(scratch: &Path, name: &str, capture: &str) -> PathBuf {
    let file = lab().join("tests/fixtures/phone-text").join(capture);
    let text = fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
    let supplies = Supplies::read(&text).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
    let root = empty(scratch, name);
    supplies
        .lay(&root)
        .unwrap_or_else(|e| panic!("{}: {e}", root.display()));
    root
}

/// The one line the lab's check `check` (a path in the lab) says on `root`.
pub fn said(check: &str, root: &Path) -> String {
    // beside the root, never in it: the root holds only what the phone printed
    let mut words = root.as_os_str().to_owned();
    words.push(".health-words.sh");
    let words = PathBuf::from(words);
    fs::write(&words, HEALTH_WORDS).unwrap_or_else(|e| panic!("{}: {e}", words.display()));
    let out = Command::new("timeout")
        .args(["20", "sh"])
        .arg(lab().join(check))
        .env("LPOCO_HEALTH_ROOT", root)
        .env("LPOCO_HEALTH_LIB", &words)
        .output()
        .expect("timeout sh");
    assert!(
        out.status.success(),
        "{check} ended {}: {}",
        out.status,
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim_end().to_string()
}

/// The line a check without `LPOCO_HEALTH_LIB` sources the suite's library by, at its path on the phone.
const LIB_LINE: &str = ". /usr/lib/devlab/health/lib.sh\n";

/// The one line the lab's check `check` says when the kernel log is the file `log`. For a check that sources
/// the library by its fixed path: that line is cut out, the two words stand in its place and `klog` prints
/// `log`. A check without the line is refused: nothing would have been replaced.
pub fn said_on_log(check: &str, log: &Path) -> String {
    let path = lab().join(check);
    let script = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    assert!(
        script.contains(LIB_LINE),
        "{check} has no line {LIB_LINE:?}"
    );
    let words = format!("{HEALTH_WORDS}klog() {{ cat \"$KLOG\"; }}\n");
    let out = Command::new("timeout")
        .args(["20", "sh", "-c"])
        .arg(script.replacen(LIB_LINE, &words, 1))
        .env("KLOG", log)
        .output()
        .expect("timeout sh");
    assert!(
        out.status.success(),
        "{check} ended {}: {}",
        out.status,
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim_end().to_string()
}

/// Whether `line` starts with `starts` and then holds each of `then`, in that order.
pub fn reads(line: &str, starts: &str, then: &[&str]) -> bool {
    let Some(mut rest) = line.strip_prefix(starts) else {
        return false;
    };
    for piece in then {
        match rest.find(piece) {
            Some(at) => rest = &rest[at + piece.len()..],
            None => return false,
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The first lines of tests/fixtures/phone-text/power-supply-facts-fg1-2026-11-19.cap, as captured.
    const FG1_HEAD: &str = "# kept from run fg1-try1\n== pmi8998-charger\ntype=USB\nusb_type=Unknown [SDP] DCP CDP\ncapacity=cat: can't open '/sys/class/power_supply/pmi8998-charger/capacity': No such file or directory\n== qcom-battery\ncapacity=99\n";

    #[test]
    fn a_capture_is_its_supplies_and_the_files_the_phone_could_read() {
        let got = Supplies::read(FG1_HEAD).unwrap();
        let file = |k: &str, v: &str| (k.to_string(), v.to_string());
        assert_eq!(
            got,
            Supplies(vec![
                Supply {
                    name: "pmi8998-charger".into(),
                    files: vec![
                        file("type", "USB"),
                        file("usb_type", "Unknown [SDP] DCP CDP")
                    ],
                },
                Supply {
                    name: "qcom-battery".into(),
                    files: vec![file("capacity", "99")],
                },
            ])
        );
    }

    #[test]
    fn a_value_before_any_supply_is_refused_with_its_line() {
        let e = Supplies::read("# a comment\ntype=USB\n").unwrap_err();
        assert!(e.starts_with("line 2: type comes before any"), "{e}");
    }

    #[test]
    fn a_line_that_is_no_capture_line_is_refused() {
        let e = Supplies::read("== a\nnot a value\n").unwrap_err();
        assert!(e.starts_with("line 2: neither"), "{e}");
    }

    #[test]
    fn a_line_reads_by_its_start_and_its_pieces_in_order() {
        assert!(reads("pass a b: x then y", "pass a b", &["x", "y"]));
        assert!(!reads("pass a b: y then x", "pass a b", &["x", "y"]));
        assert!(!reads("fail a b: x then y", "pass a b", &["x", "y"]));
    }
}
