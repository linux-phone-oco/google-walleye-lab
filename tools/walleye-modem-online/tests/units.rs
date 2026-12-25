//! The bounds the Debian root's units hold (build/lab-debs/): no partition of the phone is read or mounted
//! before its block device is read-only, rmtfs writes nothing, and the boot sets the modem no further than
//! low-power.

use std::fs;
use std::path::Path;

fn unit(package: &str, name: &str) -> String {
    let at = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../build/lab-debs")
        .join(package)
        .join("usr/lib/systemd/system")
        .join(name);
    fs::read_to_string(&at).unwrap_or_else(|e| panic!("{}: {e}", at.display()))
}

fn started(unit: &str) -> Vec<&str> {
    unit.lines()
        .filter_map(|l| l.strip_prefix("ExecStart="))
        .collect()
}

const PARTITION: &str = "/dev/disk/by-partlabel/";

#[test]
fn every_partition_is_made_read_only_before_it_is_mounted_or_read() {
    for name in [
        "walleye-modem-firmware.service",
        "walleye-modem-storage.service",
    ] {
        let text = unit("walleye-modem", name);
        let lines = started(&text);
        let (setro, rest) = lines.split_first().expect("an ExecStart");
        assert!(
            setro.starts_with("/usr/sbin/blockdev --setro "),
            "{name}: {setro}"
        );
        let used: Vec<&str> = rest
            .iter()
            .flat_map(|l| l.split([' ', '=']))
            .filter(|w| w.starts_with(PARTITION))
            .collect();
        assert!(!used.is_empty(), "{name} uses no partition");
        for partition in used {
            assert!(
                setro.split(' ').any(|w| w == partition),
                "{name}: {partition} is used and was not made read-only"
            );
        }
        for line in rest {
            assert!(
                !line.contains(&format!("of={PARTITION}")),
                "{name} writes to a partition: {line}"
            );
            if line.starts_with("/usr/bin/mount ") {
                let options = line.split(' ').nth(2).unwrap_or_default();
                assert!(options.split(',').any(|o| o == "ro"), "{name}: {line}");
            }
        }
    }
}

#[test]
fn rmtfs_writes_nothing_and_the_boot_leaves_the_radio_off() {
    assert_eq!(
        started(&unit("rmtfs", "rmtfs.service")),
        ["/usr/bin/rmtfs -r -s -o /run/walleye-rmtfs"]
    );
    assert_eq!(
        started(&unit("walleye-modem", "walleye-modem-online.service")),
        ["/usr/bin/walleye-modem-online low-power"]
    );
}
