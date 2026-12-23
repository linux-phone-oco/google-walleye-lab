//! Proves that tests/health/base/kernel-from-proven-list.sh says its line and fails a kernel whose release
//! is not a proven one, never touching the phone (the case the steps crate's proven health tests held
//! until that procedure went, walleye-lab-cleanup). The release read is this host's own: no lab host or CI
//! runner runs a kernel built from int/walleye/proven. A pass on a proven release is read on the phone by
//! the root's suite, not here.

use std::path::Path;

use walleye_health_roots::{reads, said_on_log};

const CHECK: &str = "tests/health/base/kernel-from-proven-list.sh";

#[test]
fn this_hosts_kernel_fails_and_is_named() {
    // the check reads no kernel log
    let line = said_on_log(CHECK, Path::new("/dev/null"));
    assert!(
        reads(
            &line,
            "fail kernel-from-proven-list kernel release ",
            &["(wanted: ...-proven-N, from int/walleye/proven/v7.3/N)"]
        ),
        "{line}"
    );
}
