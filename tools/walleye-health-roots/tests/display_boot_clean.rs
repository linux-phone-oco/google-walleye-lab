//! Proves tests/health/base/display-boot-clean.sh on kernel logs, never touching the phone (the cases the
//! steps crate's proven health tests held until that procedure went, walleye-lab-cleanup).
//!
//! Sources of what is expected:
//!  - tests/fixtures/phone-text/dmesg-ufs-root-20261125-043720.cap: a kernel log of our image with none of
//!    the display's faults;
//!  - the faulty log is that one with one typed line added, holding the words the check counts
//!    (`arm-smmu` ... `Unhandled context fault`);
//!  - an empty log is made here: the check skips it (not known yet).

use std::fs;
use std::path::{Path, PathBuf};

use walleye_health_roots::{empty, lab, said_on_log};

const CHECK: &str = "tests/health/base/display-boot-clean.sh";
const CLEAN_LOG: &str = "tests/fixtures/phone-text/dmesg-ufs-root-20261125-043720.cap";

/// A log file named `name` holding `text`.
fn log(name: &str, text: &str) -> PathBuf {
    let dir = empty(
        &Path::new(env!("CARGO_TARGET_TMPDIR")).join("display-boot-clean"),
        name,
    );
    let path = dir.join("dmesg");
    fs::write(&path, text).expect("write");
    path
}

fn clean() -> String {
    fs::read_to_string(lab().join(CLEAN_LOG)).expect("the captured log")
}

#[test]
fn a_clean_log_passes_with_its_four_counts_at_0() {
    assert_eq!(
        said_on_log(CHECK, &lab().join(CLEAN_LOG)),
        "pass display-boot-clean display smmu faults 0, pixel rcg warnings 0, dsi dma timeouts 0, autorefresh failures 0"
    );
}

#[test]
fn a_context_fault_fails_and_is_counted() {
    let text = format!(
        "{}\n[ 5.0] arm-smmu 5000000.iommu: Unhandled context fault: fsr=0x402\n",
        clean()
    );
    let line = said_on_log(CHECK, &log("fault", &text));
    assert!(
        line.starts_with("fail display-boot-clean display smmu faults 1,"),
        "{line}"
    );
}

#[test]
fn an_empty_log_skips_as_not_known_yet() {
    let line = said_on_log(CHECK, &log("empty", ""));
    assert!(
        line.starts_with("skip display-boot-clean display "),
        "{line}"
    );
    assert!(line.contains("not known yet"), "{line}");
}
