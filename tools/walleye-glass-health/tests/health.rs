//! Proves the glass health check on the host, on the text our phone printed, never touching the phone.
//!
//! Sources of what is expected:
//!  - research/walleye-display-s6e3fa5/2026-12-23-run-52 and -run-53: the kept readings of the attended glass read,
//!    the display image on the Pixel 2 (research walleye-glass-known-case-run-52, walleye-panel-power-mode-run-53):
//!    lit, 59 vsync/s, 0 underruns, and on run 53's kernel the panel answers 0x9c; run 52's kernel had no
//!    power_mode file; blanked, run 53's CRTC is not active;
//!  - tests/fixtures/phone-text/display-b-r5-clean-dmesg-d5-20261120.cap: a display boot's kernel log with no
//!    `dsi_err_worker` line;
//!  - a failing case is one of those with one number changed here (an underrun, half the rate, another power
//!    mode) or one line added in the kernel's own format (dsi_host.c:1575): no phone printed a fault.

use std::fs;
use std::io::{Seek, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use walleye_glass_health::{health, phone};

const RUN_52_LIT: &str =
    include_str!("../../../research/walleye-display-s6e3fa5/2026-12-23-run-52/reading-1-lit.txt");
const RUN_52_LIT_AGAIN: &str = include_str!(
    "../../../research/walleye-display-s6e3fa5/2026-12-23-run-52/reading-3-lit-again.txt"
);
const RUN_53_LIT: &str =
    include_str!("../../../research/walleye-display-s6e3fa5/2026-12-23-run-53/reading-1-lit.txt");
const RUN_53_BLANKED: &str = include_str!(
    "../../../research/walleye-display-s6e3fa5/2026-12-23-run-53/reading-2-blanked.txt"
);
const RUN_53_LIT_AGAIN: &str = include_str!(
    "../../../research/walleye-display-s6e3fa5/2026-12-23-run-53/reading-3-lit-again.txt"
);
const LOG: &str =
    include_str!("../../../tests/fixtures/phone-text/display-b-r5-clean-dmesg-d5-20261120.cap");

const DRI: &str = "sys/kernel/debug/dri/0";

/// What one kept reading printed, cut into the phone's files.
#[derive(Clone)]
struct Kept {
    state: String,
    /// /proc/uptime and the encoder's status line, before and after the window
    before: (String, String),
    after: (String, String),
    power_mode: Option<String>,
}

/// A reading file is `== COMMAND` heads, each followed by what the phone printed.
fn kept(reading: &str) -> Kept {
    let sections: Vec<(&str, &str)> = reading
        .split("\n== ")
        .map(|s| s.split_once('\n').unwrap_or((s, "")))
        .collect();
    let all = |head: &str| -> Vec<&str> {
        sections
            .iter()
            .filter(|(h, _)| h.starts_with(head))
            .map(|(_, body)| *body)
            .collect()
    };
    let counts = |body: &str| {
        let (uptime, status) = body.split_once('\n').expect("uptime, then the status");
        (format!("{uptime}\n"), format!("{}\n", status.trim_end()))
    };
    let both = all("cat /proc/uptime");
    Kept {
        state: all("/sys/kernel/debug/dri/0/state")[0].to_string(),
        before: counts(both[0]),
        after: counts(both[1]),
        power_mode: all("cat /sys/kernel/debug/dri/0/DSI-*/panel/power_mode")
            .first()
            .map(|said| format!("{}\n", said.trim_end())),
    }
}

fn put(root: &Path, path: &str, text: &str) {
    let file = root.join(path);
    fs::create_dir_all(file.parent().expect("a folder")).expect("mkdir");
    fs::write(file, text).expect("write");
}

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("mkdir");
    dir
}

/// The phone's files as they stood before the window.
fn lay(name: &str, k: &Kept) -> PathBuf {
    let root = scratch(name);
    put(&root, "proc/uptime", &k.before.0);
    put(&root, &format!("{DRI}/state"), &k.state);
    put(&root, &format!("{DRI}/encoder-0/status"), &k.before.1);
    put(&root, &format!("{DRI}/crtc-0/crc/control"), "auto\n");
    put(&root, &format!("{DRI}/crtc-0/crc/data"), "");
    if let Some(said) = &k.power_mode {
        put(&root, &format!("{DRI}/DSI-1/panel/power_mode"), said);
    }
    root
}

/// The check's lines on a root whose counts move from `before` to `after` in the window.
fn judged(root: &Path, k: &Kept, log: &str) -> Vec<String> {
    let display = phone::read(root, |_| {
        put(root, "proc/uptime", &k.after.0);
        put(root, &format!("{DRI}/encoder-0/status"), &k.after.1);
    });
    health::judge(&display, log)
        .iter()
        .map(ToString::to_string)
        .collect()
}

fn run(name: &str, k: &Kept, log: &str) -> Vec<String> {
    judged(&lay(name, k), k, log)
}

const NO_UNDERRUNS: &str =
    "pass glass-underruns display-panel the encoder counts 0 underruns since the display driver came up";
const NO_DSI_ERRORS: &str =
    "pass glass-dsi-errors display-panel 0 DSI error lines in the kernel log";
const ON: &str = "pass glass-power-mode display-panel the panel answers 0x9c: display on, out of sleep (wanted 0x9c)";

#[test]
fn run_53_lit_passes_all_four() {
    assert_eq!(
        run("run-53-lit", &kept(RUN_53_LIT), LOG),
        [
            "pass glass-vsync-rate display-panel 59 vsync/s (299 in 5.05 s), the mode is 60 Hz",
            NO_UNDERRUNS,
            NO_DSI_ERRORS,
            ON,
        ]
    );
}

#[test]
fn run_53_lit_again_passes_all_four() {
    let said = run("run-53-again", &kept(RUN_53_LIT_AGAIN), LOG);
    assert!(said.iter().all(|l| l.starts_with("pass ")), "{said:?}");
}

#[test]
fn run_52_passes_and_its_kernel_s_power_mode_is_not_measured() {
    for (name, reading, counted) in [
        ("run-52-lit", RUN_52_LIT, "300 in 5.06 s"),
        ("run-52-again", RUN_52_LIT_AGAIN, "301 in 5.06 s"),
    ] {
        let said = run(name, &kept(reading), LOG);
        assert_eq!(
            said[0],
            format!(
                "pass glass-vsync-rate display-panel 59 vsync/s ({counted}), the mode is 60 Hz"
            )
        );
        assert_eq!(said[1..3], [NO_UNDERRUNS, NO_DSI_ERRORS]);
        assert!(
            said[3].starts_with("skip glass-power-mode display-panel not measured: ")
                && said[3].contains("DSI-1/panel/power_mode: No such file"),
            "{}",
            said[3]
        );
    }
}

#[test]
fn run_53_blanked_measures_nothing() {
    let k = kept(RUN_53_BLANKED);
    let why = "display-panel not measured: the display is not lit: its CRTC is off";
    assert_eq!(
        run("blanked", &k, LOG),
        [
            "glass-vsync-rate",
            "glass-underruns",
            "glass-dsi-errors",
            "glass-power-mode"
        ]
        .map(|test| format!("skip {test} {why}"))
    );
}

#[test]
fn an_underrun_fails() {
    let mut k = kept(RUN_53_LIT);
    k.after.1 = k.after.1.replace("underrun:       0", "underrun:       3");
    assert_eq!(
        run("underrun", &k, LOG)[1],
        "fail glass-underruns display-panel the encoder counts 3 underruns since the display driver came up"
    );
}

/// The counter stood at 163 at the start; the count 5.05 s later is changed here.
#[test]
fn a_rate_far_from_the_mode_s_fails() {
    for (name, after, said) in [
        ("half", 315, "30 vsync/s (152 in 5.05 s)"),
        ("slow", 416, "50 vsync/s (253 in 5.05 s)"),
        ("double", 769, "120 vsync/s (606 in 5.05 s)"),
    ] {
        let mut k = kept(RUN_53_LIT);
        k.after.1 = k
            .after
            .1
            .replace("vsync:     462", &format!("vsync:     {after}"));
        assert_eq!(
            run(name, &k, LOG)[0],
            format!("fail glass-vsync-rate display-panel {said}, the mode is 60 Hz")
        );
    }
}

#[test]
fn a_dsi_error_line_in_the_log_fails() {
    let log = format!("{LOG}[   12.1] dsi_err_worker: status=4\n");
    assert_eq!(
        run("dsi-error", &kept(RUN_53_LIT), &log)[2],
        "fail glass-dsi-errors display-panel 1 DSI error lines in the kernel log"
    );
}

#[test]
fn an_empty_log_counts_no_dsi_errors() {
    assert_eq!(
        run("no-log", &kept(RUN_53_LIT), "")[2],
        "skip glass-dsi-errors display-panel not measured: no kernel log to read"
    );
}

/// The ring buffer drops its oldest lines first: none counted in what is left is not none this boot.
#[test]
fn a_log_that_lost_its_start_counts_no_dsi_errors_but_fails_on_one_it_holds() {
    let (_, rest) = LOG.split_once('\n').expect("lines");
    let tail = rest.split_once('\n').expect("lines").1;
    let tail = tail.replacen("[    0.000000]", "[   99.000000]", usize::MAX);
    assert_eq!(
        run("rotated", &kept(RUN_53_LIT), &tail)[2],
        "skip glass-dsi-errors display-panel not measured: the kernel log no longer starts at the boot: older lines are gone"
    );
    let faulty = format!("{tail}[  100.0] dsi_err_worker: status=4\n");
    assert!(run("rotated-fault", &kept(RUN_53_LIT), &faulty)[2].starts_with("fail "));
}

#[test]
fn a_dsi_error_fails_even_with_the_display_dark() {
    let log = format!("{LOG}[   12.1] dsi_err_worker: status=4\n");
    let said = run("dark-fault", &kept(RUN_53_BLANKED), &log);
    assert_eq!(
        said[2],
        "fail glass-dsi-errors display-panel 1 DSI error lines in the kernel log"
    );
    assert!(said[0].starts_with("skip "), "{}", said[0]);
}

#[test]
fn another_power_mode_fails_and_an_unread_one_is_not_measured() {
    let with = |name: &str, line: &str| {
        let mut k = kept(RUN_53_LIT);
        k.power_mode = Some(format!("{line}\n"));
        run(name, &k, LOG)[3].clone()
    };
    assert_eq!(
        with("mode-08", "panel=prepared rc=0 power_mode=0x08"),
        "fail glass-power-mode display-panel the panel answers 0x08: display NOT on, NOT out of sleep (wanted 0x9c)"
    );
    assert_eq!(
        with("mode-rc", "panel=prepared rc=-110 power_mode=unread"),
        "skip glass-power-mode display-panel not measured: the DSI read returned -110"
    );
    assert_eq!(
        with("mode-unprepared", "panel=unprepared rc=0 power_mode=unread"),
        "skip glass-power-mode display-panel not measured: the panel is not prepared: the driver does not ask it"
    );
}

#[test]
fn a_crc_file_that_does_not_open_leaves_the_rate_unmeasured() {
    let k = kept(RUN_53_LIT);
    let root = lay("no-crc", &k);
    fs::remove_file(root.join(DRI).join("crtc-0/crc/data")).expect("remove");
    let said = judged(&root, &k, LOG);
    assert!(
        said[0].starts_with("skip glass-vsync-rate display-panel not measured: ")
            && said[0].contains("crtc-0/crc/data was not opened"),
        "{}",
        said[0]
    );
    assert_eq!(said[1..], [NO_UNDERRUNS, NO_DSI_ERRORS, ON]);
}

#[test]
fn a_display_that_goes_dark_during_the_read_leaves_the_rate_and_power_mode_unmeasured() {
    let k = kept(RUN_53_LIT);
    let root = lay("dark", &k);
    let dark = kept(RUN_53_BLANKED).state;
    let display = phone::read(&root, |_| put(&root, &format!("{DRI}/state"), &dark));
    let said = health::judge(&display, LOG).map(|l| l.to_string());
    for (line, test) in [
        (&said[0], "glass-vsync-rate"),
        (&said[3], "glass-power-mode"),
    ] {
        assert!(
            line.starts_with(&format!("skip {test} display-panel not measured: "))
                && line.contains("went dark during the read"),
            "{line}"
        );
    }
}

#[test]
fn the_crc_source_is_set_to_auto_before_the_counts() {
    let k = kept(RUN_53_LIT);
    let root = lay("source", &k);
    let control = format!("{DRI}/crtc-0/crc/control");
    put(&root, &control, "none\n");
    judged(&root, &k, LOG);
    assert_eq!(
        fs::read_to_string(root.join(control)).expect("read"),
        "auto\n"
    );
}

#[test]
fn a_phone_without_debugfs_measures_nothing() {
    let display = phone::read(&scratch("none"), |_| panic!("nothing to wait for"));
    for line in health::judge(&display, LOG) {
        let line = line.to_string();
        assert!(
            line.starts_with("skip ") && line.contains("no debugfs to read"),
            "{line}"
        );
    }
}

/// The suite's words the check uses (lab-tools health/suite/lib.sh `say`, `klog`): a stand-in, since the lab's
/// CI has no lab-tools.
const WORDS: &str = r#"say() { printf "%s %s %s %s\n" "$3" "$1" "$2" "$4"; }
klog() { cat "$KLOG"; }
"#;

fn program(dir: &Path, name: &str, script: &str) {
    use std::os::unix::fs::PermissionsExt;
    let file = dir.join(name);
    fs::write(&file, script).expect("write");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).expect("chmod");
}

/// Runs tests/health/base/glass-health.sh on `root` as lpoco-health runs it (`sh FILE`), with `log` as the kernel
/// log, a `mount` that only notes what it was asked, and the built program on PATH when `built`. Returns what the
/// check printed and what `mount` was asked.
fn check(name: &str, root: &Path, built: bool) -> (Vec<String>, String) {
    let tools = scratch(&format!("{name}-tools"));
    put(&tools, "lib.sh", WORDS);
    put(&tools, "klog", LOG);
    let asked = tools.join("mounted");
    program(
        &tools,
        "mount",
        &format!("#!/bin/sh\necho \"$*\" >>{}\n", asked.display()),
    );
    let mut path = tools.display().to_string();
    if built {
        let bin = Path::new(env!("CARGO_BIN_EXE_walleye-glass-health"));
        path += &format!(":{}", bin.parent().expect("a folder").display());
    }
    let out = Command::new("/bin/sh")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/health/base/glass-health.sh"))
        .env("PATH", format!("{path}:/usr/bin:/bin"))
        .env("LPOCO_HEALTH_LIB", tools.join("lib.sh"))
        .env("LPOCO_HEALTH_ROOT", root)
        .env("KLOG", tools.join("klog"))
        .env("WALLEYE_GLASS_HEALTH_WINDOW", "0")
        .stdin(Stdio::null())
        .output()
        .expect("sh");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    (
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(str::to_string)
            .collect(),
        fs::read_to_string(asked).unwrap_or_default(),
    )
}

/// The files stand still under the program, so its two counts are of one moment: the rate is not measured there,
/// and the other three signs come through the shell and the program whole.
#[test]
fn the_check_runs_the_program_with_the_kernel_log_and_mounts_nothing_when_debugfs_is_there() {
    let root = lay("check", &kept(RUN_53_LIT));
    let (said, mounted) = check("check", &root, true);
    assert_eq!(
        said,
        [
            "skip glass-vsync-rate display-panel not measured: the uptime did not advance between the two counts",
            NO_UNDERRUNS,
            NO_DSI_ERRORS,
            ON,
        ]
    );
    assert_eq!(mounted, "");
}

#[test]
fn the_check_mounts_debugfs_where_it_is_not_and_skips_when_it_stays_away() {
    let root = scratch("unmounted");
    let (said, mounted) = check("unmounted", &root, true);
    assert_eq!(
        mounted,
        format!("-t debugfs none {}/sys/kernel/debug\n", root.display())
    );
    assert_eq!(said.len(), 4);
    assert!(said.iter().all(|l| l.starts_with("skip ")), "{said:?}");
}

#[test]
fn a_root_without_the_program_skips() {
    let (said, mounted) = check("no-program", &scratch("no-program-root"), false);
    assert_eq!(
        said,
        ["skip glass-health display-panel not measured: no walleye-glass-health in this root"]
    );
    assert_eq!(mounted, "");
}

/// The program's lines are lpoco-health's form (an outcome word, the test, the component, then words), and it holds
/// the CRC file for the window it was given.
#[test]
fn the_program_says_one_line_a_sign_after_its_window() {
    let root = lay("program", &kept(RUN_53_LIT));
    let started = Instant::now();
    let mut child = Command::new(env!("CARGO_BIN_EXE_walleye-glass-health"))
        .args(["--window", "1", "--root"])
        .arg(&root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("the program");
    child
        .stdin
        .take()
        .expect("its input")
        .write_all(LOG.as_bytes())
        .expect("the log");
    let out = child.wait_with_output().expect("its end");
    assert!(started.elapsed() >= Duration::from_secs(1));
    assert!(out.status.success());
    let said = String::from_utf8(out.stdout).expect("text");
    let tests: Vec<&str> = said
        .lines()
        .map(|l| l.split(' ').nth(1).expect("a test"))
        .collect();
    assert_eq!(
        tests,
        [
            "glass-vsync-rate",
            "glass-underruns",
            "glass-dsi-errors",
            "glass-power-mode"
        ]
    );
}

/// The CRC lines are all taken (an undrained buffer logs a DRM error) and the file is held for the whole window.
#[test]
fn the_crc_file_is_read_to_its_end_and_held_for_the_window() {
    let root = scratch("drain");
    let lines = "0x00000170 0xea931f84\n".repeat(1000);
    put(&root, "data", &lines);
    let mut crc = fs::File::open(root.join("data")).expect("open");
    let started = Instant::now();
    phone::drain(&mut crc, Duration::from_millis(200));
    assert!(started.elapsed() >= Duration::from_millis(200));
    assert_eq!(
        crc.stream_position().expect("its place"),
        lines.len() as u64
    );
}
