//! Proves tests/health/base/haptics-bound.sh on roots made from text our phone printed, never touching the
//! phone.
//!
//! Sources of what is expected:
//!  - tests/fixtures/phone-text/haptics-facts-drv1-2026-11-19.cap: our kernel with the driver built in
//!    (research walleye-drv1-tried-drv2624-probes): the i2c device 0-005a, its name, its driver, its
//!    device-tree node and the input device; that root passes;
//!  - the losses are that root with one thing taken away here, each a cause the check's own text names;
//!    what the driver prints when its probe fails is from its source (topic/walleye-drv2624,
//!    drivers/input/misc/drv2624.c: dev_err_probe of `failed to read chip id`, `unexpected chip id`,
//!    `failed to program actuator`), never from the phone, which has not failed so.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use walleye_health_roots::{empty, lab, reads, said};

const CHECK: &str = "tests/health/base/haptics-bound.sh";
const CAPTURE: &str = "tests/fixtures/phone-text/haptics-facts-drv1-2026-11-19.cap";
const SCRATCH: &str = env!("CARGO_TARGET_TMPDIR");
const DEVICE: &str = "sys/bus/i2c/devices/0-005a";
const DRIVER: &str = "sys/bus/i2c/drivers/drv2624";

/// What the capture says of the vibrator.
struct Captured {
    /// the device-tree node, as a path under /proc/device-tree
    node: String,
    name: String,
    /// the input device's folder under the i2c device, and the name it gave
    input_dir: String,
    input_name: String,
}

impl Captured {
    fn read() -> Self {
        let file = lab().join(CAPTURE);
        let text = fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
        let after = |mark: &str| {
            text.lines()
                .find_map(|line| line.split_once(mark).map(|(_, rest)| rest.to_string()))
                .unwrap_or_else(|| panic!("{}: no {mark:?}", file.display()))
        };
        let name = text
            .lines()
            .skip_while(|line| *line != "~ # cat /sys/bus/i2c/devices/0-005a/name")
            .nth(1)
            .expect("the name after its cat")
            .to_string();
        let input = after("input: ");
        let (input_name, path) = input.split_once(" as ").expect("input: NAME as PATH");
        let (_, input_dir) = path.split_once("/0-005a/").expect("an input under 0-005a");
        Self {
            node: after("-> ../../../../../../firmware/devicetree/base/"),
            name,
            input_dir: input_dir.to_string(),
            input_name: input_name.to_string(),
        }
    }
}

/// A root named `name` holding the vibrator as the phone printed it.
fn drv1_root(name: &str) -> PathBuf {
    let seen = Captured::read();
    let root = empty(&Path::new(SCRATCH).join("haptics-bound"), name);
    let make = |dir: PathBuf| fs::create_dir_all(dir).expect("folder");
    make(root.join(DRIVER));
    make(root.join("proc/device-tree").join(&seen.node));
    let device = root.join(DEVICE);
    make(device.join(&seen.input_dir));
    fs::write(device.join("name"), format!("{}\n", seen.name)).expect("name");
    let input_name = device.join(&seen.input_dir).join("name");
    fs::write(input_name, format!("{}\n", seen.input_name)).expect("input name");
    symlink("../../drivers/drv2624", device.join("driver")).expect("driver link");
    root
}

/// The root without what `lost` names.
fn without(name: &str, lost: &[&str]) -> PathBuf {
    let root = drv1_root(name);
    for path in lost {
        let path = root.join(path);
        let gone = if path.is_symlink() || path.is_file() {
            fs::remove_file(&path)
        } else {
            fs::remove_dir_all(&path)
        };
        gone.unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    }
    root
}

fn fails(root: &Path, then: &[&str]) {
    let line = said(CHECK, root);
    assert!(
        reads(&line, "fail haptics-driver-bound haptics ", then),
        "{line}"
    );
}

#[test]
fn the_drv1_read_passes_with_the_input_and_the_device() {
    let line = said(CHECK, &drv1_root("drv1"));
    assert!(
        reads(
            &line,
            "pass haptics-driver-bound haptics ",
            &["drv2624:haptics", "0-005a"]
        ),
        "{line}"
    );
}

#[test]
fn a_root_without_sys_bus_i2c_skips_as_not_known_yet() {
    let line = said(CHECK, &empty(Path::new(SCRATCH), "haptics-none"));
    assert!(
        reads(
            &line,
            "skip haptics-driver-bound haptics ",
            &["not known yet"]
        ),
        "{line}"
    );
}

#[test]
fn a_dtb_without_the_node_says_the_dtb_is_not_this_kernels() {
    let node = format!("proc/device-tree/{}", Captured::read().node);
    fails(
        &without("no-node", &[DEVICE, &node]),
        &["no vibrator node", "soc@0/i2c@c17a000/vibrator@5a"],
    );
}

#[test]
fn a_node_with_no_i2c_device_says_the_bus_did_not_come_up() {
    fails(
        &without("no-bus", &[DEVICE]),
        &["node is there", "no i2c device at 0x5a", "devices_deferred"],
    );
}

#[test]
fn a_kernel_without_the_driver_says_so() {
    let lost = [format!("{DEVICE}/driver"), DRIVER.to_string()];
    fails(
        &without("no-driver", &[&lost[0], &lost[1]]),
        &["no drv2624 driver", "CONFIG_INPUT_DRV2624_HAPTICS"],
    );
}

#[test]
fn a_failed_probe_shows_the_drivers_last_message() {
    let driver_link = format!("{DEVICE}/driver");
    for (name, message) in [
        ("no-read", "error -6: failed to read chip id"),
        ("wrong-id", "error -19: unexpected chip id 0xff"),
        ("no-program", "error -5: failed to program actuator"),
    ] {
        let root = without(name, &[&driver_link]);
        // the driver core says its own line after the driver's (drivers/base/dd.c, "probe with driver")
        let log = format!(
            "[    1.000000] drv2624 0-005a: an earlier line\n[    1.100000] drv2624 0-005a: {message}\n[    1.100100] drv2624 0-005a: probe with driver drv2624 failed with error -5\n"
        );
        fs::write(root.join("klog"), log).expect("klog");
        fails(&root, &["probe failed", message]);
    }
}

#[test]
fn a_probe_that_left_only_the_driver_cores_line_shows_it() {
    let root = without("core-only", &[&format!("{DEVICE}/driver")]);
    let log = "[    1.100100] drv2624 0-005a: probe with driver drv2624 failed with error -12\n";
    fs::write(root.join("klog"), log).expect("klog");
    fails(&root, &["probe failed", "failed with error -12"]);
}

#[test]
fn a_device_left_unbound_without_a_message_points_at_the_deferred_list() {
    let driver_link = format!("{DEVICE}/driver");
    fails(
        &without("silent", &[&driver_link]),
        &["probe failed", "no drv2624 line", "devices_deferred"],
    );
}

#[test]
fn a_bound_device_without_an_input_fails() {
    let input = format!("{DEVICE}/input");
    fails(
        &without("no-input", &[&input]),
        &["bound", "no input device"],
    );
}

/// The root carries the check through parts/lab/haptics.toml, a copy (osfact has no way yet to take a lab's
/// check folder), with the haptics kernel and not with lab/health: its `[[file]]` holds the lab's file byte
/// for byte.
#[test]
fn the_haptics_part_carries_the_check_as_the_lab_has_it() {
    let part = fs::read_to_string(lab().join("parts/lab/haptics.toml")).expect("the part");
    let check = fs::read_to_string(lab().join(CHECK)).expect("the check");
    let path = "usr/lib/lpoco-health/device/base/haptics-bound.sh";
    let file = format!("path = \"{path}\"\ncontent = '''\n{check}'''\n");
    assert!(
        part.contains(&file),
        "parts/lab/haptics.toml's {path} is not {CHECK}"
    );
}
