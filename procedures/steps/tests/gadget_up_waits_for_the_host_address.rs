//! tests/host/gadget-up.sh asks the phone only once the host's own side of the gadget link is settled
//! (item walleye-gadget-up-waits-for-the-host-address).
//!
//! Source: research modem-run-43-stock-radio - run 43 stopped at check 13 because the script pinged as the
//! gadget enumerated, and the host's DHCP lease came 2.2 s later. The link the stand-in host shows is the one
//! the lab host's journal printed in that run (fixtures/gadget-link-run43-host-journal.txt, lines of
//! ~/lab-material/walleye/modem-boot-20261223-022428/host-journal.txt): the USB device, its network interface
//! and the leased address are read from those lines, none typed here. What `ip -4 -o route get` says is what
//! the lab host printed on 2026-12-23 (fixtures/host-ip-route-get-20261223.txt): its first line for the
//! phone's address with no link to it (the default gateway's interface), its second for an address on a link
//! of its own, given here the gadget link's names.
//!
//! The stand-in host is a directory given as GADGET_SYS (the script's sysfs root) and three commands put
//! first on PATH. `ip` counts how often the route is asked: the first ask renames usb0 as udev did, and from
//! the ask the test names on, the route goes through the gadget's interface. `ping` answers only from that
//! ask on (no route before the address, as in run 43); `nc` is the phone's shell answering the script's
//! echo. No clock is read: the script's rounds are counted.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const JOURNAL: &str = include_str!("../fixtures/gadget-link-run43-host-journal.txt");
const ROUTES: &str = include_str!("../fixtures/host-ip-route-get-20261223.txt");

/// The gadget link as the host's journal named it in run 43.
struct Link {
    /// The USB device, `3-1`.
    device: String,
    /// The serial our init sets.
    serial: String,
    /// The USB interface carrying the network, `3-1:1.2`.
    usb_interface: String,
    /// The host's name for the network interface after udev renamed it.
    net: String,
    /// The address the phone leased to the host.
    leased: String,
}

fn after<'a>(text: &'a str, mark: &str) -> &'a str {
    let at = text
        .find(mark)
        .unwrap_or_else(|| panic!("the text has no {mark:?}"));
    text[at + mark.len()..]
        .split(|c: char| c.is_whitespace() || c == ',')
        .next()
        .unwrap()
}

fn link_of(journal: &str) -> Link {
    let renamed = journal
        .lines()
        .find(|l| l.contains("renamed from usb0"))
        .expect("the journal has the interface's rename");
    let usb_interface = after(renamed, "cdc_ether ").to_string();
    let net = after(renamed, &format!("{usb_interface} "))
        .trim_end_matches(':')
        .to_string();
    Link {
        device: after(journal, "kernel: usb ")
            .trim_end_matches(':')
            .to_string(),
        serial: after(journal, "SerialNumber: ").to_string(),
        usb_interface,
        net,
        leased: after(journal, "new lease, address=").to_string(),
    }
}

/// The host's two answers to `ip -4 -o route get`: with no link to the phone, as printed; and through the
/// gadget's interface - the host's line for a link of its own, with this link's interface and leased address,
/// and PHONE where the asked address stands.
fn routes_of(printed: &str, link: &Link) -> (String, String) {
    let mut lines = printed.lines();
    let off_link = lines.next().expect("the route with no link").to_string();
    let own = lines.next().expect("the route on a link of its own");
    let (asked, interface, source) = (after(own, ""), after(own, " dev "), after(own, " src "));
    let on_link = own
        .replacen(asked, "PHONE", 1)
        .replacen(interface, &link.net, 1)
        .replacen(source, &link.leased, 1);
    (off_link, on_link)
}

/// A stand-in host: its sysfs tree with the gadget enumerated as usb0, and `ip`, `ping` and `nc`.
struct Host {
    dir: PathBuf,
    link: Link,
}

impl Host {
    /// A host whose route to the phone goes through the gadget's interface from the `comes_at`-th ask on.
    fn new(what: &str, comes_at: u32) -> Host {
        let link = link_of(JOURNAL);
        let dir = std::env::temp_dir().join(format!("gadget-up-{what}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let usb = dir.join("sys/bus/usb/devices");
        fs::create_dir_all(usb.join(&link.device)).unwrap();
        fs::write(
            usb.join(&link.device).join("serial"),
            format!("{}\n", link.serial),
        )
        .unwrap();
        let net = usb.join(&link.usb_interface).join("net");
        fs::create_dir_all(net.join("usb0")).unwrap();
        let (off_link, on_link) = routes_of(ROUTES, &link);
        fs::write(dir.join("route-off"), format!("{off_link}\n")).unwrap();
        fs::write(dir.join("route-on"), format!("{on_link}\n")).unwrap();
        fs::write(dir.join("comes-at"), format!("{comes_at}\n")).unwrap();
        let host = Host { dir, link };
        let d = host.dir.display();
        host.command(
            "ip",
            &format!(
                "[ \"$1 $2 $3 $4\" = \"-4 -o route get\" ] || exit 1\n\
                 n=$(($(cat '{d}/asked' 2>/dev/null || echo 0) + 1)); echo \"$n\" > '{d}/asked'\n\
                 [ -d '{usb0}' ] && mv '{usb0}' '{renamed}'\n\
                 if [ \"$n\" -ge \"$(cat '{d}/comes-at')\" ]; then sed \"s/PHONE/$5/\" '{d}/route-on'; else cat '{d}/route-off'; fi",
                usb0 = net.join("usb0").display(),
                renamed = net.join(&host.link.net).display(),
            ),
        );
        host.command(
            "ping",
            &format!(
                "[ \"$(cat '{d}/asked' 2>/dev/null || echo 0)\" -ge \"$(cat '{d}/comes-at')\" ]"
            ),
        );
        host.command("nc", "cat >/dev/null; echo gadget-up-42");
        host
    }

    fn command(&self, name: &str, body: &str) {
        let bin = self.dir.join("bin");
        fs::create_dir_all(&bin).unwrap();
        let file = bin.join(name);
        fs::write(&file, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
    }

    /// How often the script asked the host for its route to the phone.
    fn asked(&self) -> u32 {
        fs::read_to_string(self.dir.join("asked")).map_or(0, |n| n.trim().parse().unwrap())
    }

    /// The script run on this host: whether it passed, and its verdict line.
    fn gadget_up(&self, address_wait: &str) -> (bool, String) {
        let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/host/gadget-up.sh");
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../device.toml");
        let path = format!(
            "{}:{}",
            self.dir.join("bin").display(),
            std::env::var("PATH").unwrap()
        );
        let out = Command::new("sh")
            .arg(script)
            .arg(manifest)
            .env("PATH", path)
            .env("GADGET_SYS", self.dir.join("sys"))
            .env("GADGET_ADDR_WAIT", address_wait)
            .output()
            .unwrap();
        (
            out.status.success(),
            String::from_utf8_lossy(&out.stdout).trim().to_string(),
        )
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn the_link_is_read_from_the_journal_of_run_43() {
    let link = link_of(JOURNAL);
    assert_eq!(
        (
            link.device.as_str(),
            link.usb_interface.as_str(),
            link.net.as_str()
        ),
        ("3-1", "3-1:1.2", "enp10s0f3u1i2")
    );
    assert_eq!(
        (link.serial.as_str(), link.leased.as_str()),
        ("walleye-first-boot", "172.16.43.2")
    );
}

#[test]
fn the_routes_are_the_hosts_lines_with_the_links_names() {
    let (off_link, on_link) = routes_of(ROUTES, &link_of(JOURNAL));
    assert!(off_link.starts_with("172.16.43.1 via "), "{off_link}");
    assert!(
        on_link.starts_with("PHONE dev enp10s0f3u1i2 src 172.16.43.2 "),
        "{on_link}"
    );
}

#[test]
fn a_host_route_that_comes_two_rounds_after_the_gadget_is_waited_for() {
    let host = Host::new("late", 3);
    let (passed, said) = host.gadget_up("20");
    assert!(passed, "{said}");
    assert!(said.starts_with("pass walleye-gadget-up kernel "), "{said}");
    assert_eq!(
        host.asked(),
        3,
        "the phone was asked as soon as the route came"
    );
}

#[test]
fn a_host_route_that_never_comes_stops_at_the_bound_naming_the_host_address() {
    let host = Host::new("never", 1000);
    let (passed, said) = host.gadget_up("2");
    assert!(!passed, "{said}");
    assert!(said.starts_with("fail walleye-gadget-up kernel "), "{said}");
    assert!(
        said.contains(
            "the host has no IPv4 address with a route to 172.16.43.1 on enp10s0f3u1i2 after 2 s"
        ),
        "{said}"
    );
    assert!(!said.contains("ping"), "the stop names the ping: {said}");
    assert_eq!(
        host.asked(),
        3,
        "one ask per round of a 2 s bound, and its last look"
    );
}

#[test]
fn a_gadget_with_no_network_interface_is_named_so() {
    let host = Host::new("no-net", 1);
    fs::remove_dir_all(
        host.dir
            .join("sys/bus/usb/devices")
            .join(&host.link.usb_interface),
    )
    .unwrap();
    let (passed, said) = host.gadget_up("1");
    assert!(!passed, "{said}");
    assert!(
        said.contains("shows no network interface on this host after 1 s"),
        "{said}"
    );
    assert_eq!(host.asked(), 0);
}
