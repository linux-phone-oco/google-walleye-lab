//! The hour's own check of the Debian root's hour plan (item walleye-debian-root-boots-and-reports), proven-5's hour in shape: the first try says the
//! petter's lines; past six minutes the units kept off are read once; at the hour the health suite is run again, what the root says of itself is read, one
//! line each (the DHCP server's answer to the host's renewal among them, read only then), and judged. What judges health is not here: the pack's own check (device.toml's [install.root] check) comes after this text
//! (walleye_tries::hour_plan joins them), and reads HEALTH_SAID, which names this run's verdict - followed, where a reading is not as expected, by a
//! line of the same shape that is not healthy. So the pack's check says the report and the login reading either way, and fails the hour.
//! (Judging on the phone is shell here; its home is a check of the health suite, lpoco-health, which would be a new root.)

/// A unit the composition keeps off (`osfact compose`'s `services_off`), safe to stand in a shell line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unit(String);

impl Unit {
    /// A name with no suffix is a service's.
    pub fn parse(name: &str) -> Result<Unit, String> {
        let safe = |c: char| c.is_ascii_alphanumeric() || "@._-".contains(c);
        if name.is_empty() || !name.chars().all(safe) {
            return Err(format!("{name:?} is not a unit's name"));
        }
        Ok(Unit(if name.contains('.') {
            name.to_string()
        } else {
            format!("{name}.service")
        }))
    }
}

/// Past six minutes, where Debian's apt timers showed on surya (apt-daily-upgrade started at 361 s: the item's note).
const PAST_SIX_MINUTES_S: u64 = 420;

/// When the host renews the cable's lease, in seconds of the phone's uptime: the lease is the ramdisk's udhcpd's, 3600 s (its udhcpd.conf, `option lease
/// 3600`), taken at the boot; a client renews at half of it (RFC 2131 4.4.5), 1800 s, and has lost it at 3600. 1500 leaves room for a client's jitter.
const RENEWAL_DUE_S: (u64, u64) = (1500, 3600);

/// The host keys `ssh-keygen -A` makes: rsa, ecdsa and ed25519 (ssh-keygen(1)), the three sshd-keygen's drop-in names.
const HOST_KEYS: usize = 3;

/// The messages systemd (PID 1) logs for a start of a unit: starting, started (a oneshot's "Finished") and failed (sd-messages.h's
/// SD_MESSAGE_UNIT_STARTING, _STARTED, _FAILED). The journal is asked, not ExecMainStartTimestampMonotonic: systemd drops an inactive unit nothing
/// refers to, and a run that had finished then reads 0.
const START_MESSAGES: [&str; 3] = [
    "7d4958e842da4a758f6c1cdc7b36dcc5",
    "39f53479d3a045ac8e11786248231fbf",
    "be02cf6855d2428ba40df7e9d022f03d",
];

/// The check as the hour's text holds it: one line `check = "..."`, run after an uptime of `hour_s` seconds.
pub fn check_line(hour_s: u64, off: &[Unit]) -> String {
    let script = [
        "up=$(cut -d. -f1 /proc/uptime); PATH=/sbin:/usr/sbin:$PATH; r=/var/lib/lpoco-health/latest.jsonl;".to_string(),
        readings(off),
        renewal(),
        first_try(),
        waiting(hour_s),
        the_suite_again(),
        what_the_run_left(),
        judged(),
    ]
    .join(" ");
    let check = format!("sh -c '{script}' && export HEALTH_SAID=/tmp/hour.said");
    format!("check = {}\n", toml::Value::String(check))
}

/// The function `readings`: each thing the root says of itself on a line of its own, `bad` naming the ones that are not as expected.
/// A unit kept off is masked, inactive, and no start of its job (a timer's service, a service itself) is in this boot's journal.
fn readings(off: &[Unit]) -> String {
    let units: Vec<&str> = off.iter().map(|u| u.0.as_str()).collect();
    let starts: Vec<String> = START_MESSAGES
        .iter()
        .map(|id| format!("MESSAGE_ID={id}"))
        .collect();
    format!(
        "readings() {{ bad=; m=\"{}\"; \
         s=$(systemctl is-active sshd-keygen.service); k=$(ls /etc/ssh/ssh_host_*_key 2>/dev/null | wc -l); \
         echo \"reading host-keys: sshd-keygen.service $s, $((k)) private keys in /etc/ssh\"; \
         [ \"$s\" = active ] && [ $((k)) -eq {HOST_KEYS} ] || bad=\"$bad host-keys\"; \
         f=$(systemctl --failed --no-legend --plain | cut -d\" \" -f1 | tr \"\\n\" \" \"); \
         echo \"reading failed-units: ${{f:-none}}\"; [ -z \"$f\" ] || bad=\"$bad failed-units\"; \
         for u in {}; do j=$u; case $u in *.timer) j=${{u%.timer}}.service;; esac; \
         a=$(systemctl is-active $u); e=$(systemctl is-enabled $u 2>/dev/null); n=$(journalctl -b -q -o cat _PID=1 UNIT=$j $m) || n=unread; \
         echo \"reading off $u: $e, $a; starts of $j this boot: \"$(printf %s \"${{n:-none}}\" | tr \"\\n\" \";\"); \
         [ \"$e\" = masked ] && [ \"$a\" = inactive ] && [ -z \"$n\" ] || bad=\"$bad $u\"; done; \
         echo \"reading timers-active: $(systemctl list-units --type=timer --state=active --no-legend --plain | cut -d\" \" -f1 | tr \"\\n\" \" \")\"; \
         echo \"reading boot-time: $(systemd-analyze time | head -n 1)\"; }};",
        starts.join(" "),
        units.join(" ")
    )
}

/// The function `renewal`: what the root's DHCP server (dnsmasq, its lines in the journal as `dnsmasq-dhcp`) did this boot with the cable's one client (item
/// walleye-cable-lease-outlives-the-hour). Answered is a first DHCPACK while the host's lease runs and is due for renewal ([`RENEWAL_DUE_S`]), with no DHCPNAK
/// (refused) and no DHCPDISCOVER (the host started over). An earlier answer would be one at the hand-over, after which no renewal comes due in the hour.
/// The client's address and name are not said.
fn renewal() -> String {
    let (from, to) = RENEWAL_DUE_S;
    format!(
        "renewal() {{ l=$(journalctl -b -q -o short-monotonic -t dnsmasq-dhcp | sed -n -E \"s/^\\[ *([0-9]+)\\.[0-9]+\\].*: (DHCP[A-Z]+)\\(usb0\\).*/at \\1 s: \\2/p\"); \
         echo ---dhcp-server; echo \"$l\"; \
         a=$(echo \"$l\" | grep -c DHCPACK); d=$(echo \"$l\" | grep -c DHCPDISCOVER); n=$(echo \"$l\" | grep -c DHCPNAK); \
         f=$(echo \"$l\" | sed -n -E \"s/^at ([0-9]+) s: DHCPACK/\\1/p\" | head -n 1); \
         echo \"reading renewal: $a DHCPACK (the first at ${{f:-none}} s), $d DHCPDISCOVER, $n DHCPNAK on usb0 this boot\"; \
         [ $((f)) -ge {from} ] && [ $((f)) -lt {to} ] && [ $((d + n)) -eq 0 ] || bad=\"$bad renewal\"; }};"
    )
}

/// A death in the hour leaves the petter's lines of the boot.
fn first_try() -> String {
    "[ -e /tmp/hour.first ] || { : >/tmp/hour.first; echo ---uptime $up s: the first try; dmesg | grep lpoco-lease-petter; exit 1; };".to_string()
}

fn waiting(hour_s: u64) -> String {
    format!(
        "[ $up -ge {hour_s} ] || {{ [ $up -lt {PAST_SIX_MINUTES_S} ] || [ -e /tmp/hour.six ] || \
         {{ : >/tmp/hour.six; echo ---past six minutes, uptime $up s; readings; }}; \
         echo ---uptime $up s: waiting for {hour_s}; sleep 30; exit 1; }};"
    )
}

/// The suite once more, started once and waited for by as many tries as it takes (one try is cut at 60 s).
fn the_suite_again() -> String {
    "[ -e /tmp/hour.started ] || { echo $up > /tmp/hour.started; readlink $r > /tmp/hour.boot; \
     (lpoco-health run > /tmp/hour.out 2>&1; echo $? > /tmp/hour.rc) < /dev/null > /dev/null 2>&1 & }; \
     n=0; while [ $n -lt 40 ] && ! test -s /tmp/hour.rc; do sleep 1; n=$((n+1)); done; \
     test -s /tmp/hour.rc || { echo ---uptime $up s: the suite started at $(cat /tmp/hour.started) s still runs; exit 1; };"
        .to_string()
}

fn what_the_run_left() -> String {
    "echo ---uptime $up s: the suite started at $(cat /tmp/hour.started) s ended with status $(cat /tmp/hour.rc); \
     echo ---lease; cat /run/walleye/lease; echo ---boot-report $(cat /tmp/hour.boot); echo ---hour-report $(readlink $r); \
     echo ---dmesg-tail; dmesg | tail -n 40; echo ---readings; readings; renewal; echo ---verdict; cat /tmp/hour.out;"
        .to_string()
}

/// The verdict the pack's check judges: the run's, and after it, where a reading is not as expected, one of its shape that is not healthy.
fn judged() -> String {
    "cp /tmp/hour.out /tmp/hour.said; [ -z \"$bad\" ] || { echo ---a reading is not as expected:$bad; \
     { echo; echo \"lpoco-health readings: not as expected:$bad\"; } >> /tmp/hour.said; }"
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;
    use std::process::Command;

    /// Run 59's verdict line and `systemd-analyze time` (research walleye-debian-1-run-59).
    const HEALTHY: &str = "healthy: 23 pass, 9 in known gaps, 11 not measured, 0 fail";
    const BOOT_TIME: &str =
        "Startup finished in 54.589s (kernel) + 24.439s (userspace) = 1min 19.029s";
    /// What `journalctl -t dnsmasq-dhcp -o short-monotonic` held after the root's own dnsmasq 2.91 was asked, in network
    /// namespaces on the lab host, to renew a lease it never gave: with `dhcp-authoritative` and without it (research
    /// cable-lease-nak; the host's name and the client's address are stand-ins).
    const ANSWERED: &str = include_str!("../tests/fixtures/dnsmasq-renewal-answered.journal");
    const REFUSED: &str = include_str!("../tests/fixtures/dnsmasq-renewal-refused.journal");
    /// The second of the lab host's uptime the captured renewal was answered at.
    const CAPTURED_AT: u64 = 157327;

    /// The captured lines `keep` takes, their stamps moved so that the renewal stands at `at` seconds of the phone's uptime,
    /// padded as journalctl pads them (systemd 257 src/shared/logs-show.c: `[%5llu.%06llu`, so `[ 1827.311823]`).
    fn moved(captured: &str, at: u64, keep: impl Fn(&str) -> bool) -> String {
        captured
            .lines()
            .filter(|line| keep(line))
            .map(|line| {
                let (stamp, rest) = line[1..].split_once('.').unwrap();
                let second = stamp.parse::<u64>().unwrap() + at - CAPTURED_AT;
                format!("[{second:>5}.{rest}\n")
            })
            .collect()
    }

    /// The composition's `services_off`, as `osfact verify` named them on the packed root (proof.txt).
    fn off() -> Vec<Unit> {
        [
            "apt-daily.timer",
            "apt-daily-upgrade.timer",
            "fstrim.timer",
            "e2scrub_all.timer",
            "dpkg-db-backup.timer",
            "systemd-networkd-wait-online",
        ]
        .iter()
        .map(|u| Unit::parse(u).unwrap())
        .collect()
    }

    /// The check inside the line, as image-install's plan reader takes it.
    fn hours_own() -> String {
        let t: toml::Table = check_line(3600, &off()).parse().unwrap();
        t["check"].as_str().unwrap().to_string()
    }

    /// The hour plan's check: the hour's own text and then the pack's (walleye_tries::hour_plan joins them), the pack's
    /// read from the lab's manifest.
    fn check() -> String {
        let manifest = concat!(env!("CARGO_MANIFEST_DIR"), "/../../device.toml");
        let manifest: toml::Table = fs::read_to_string(manifest).unwrap().parse().unwrap();
        let packs = manifest["install"]["root"]["check"].as_str().unwrap();
        format!("{} && {packs}", hours_own())
    }

    /// What `journalctl` says: the root's health service's journal (the boot's verdict) and, for a unit, the start
    /// messages of it in this boot; it ends with 0 where there are none, as the lab host's systemd does.
    const JOURNALCTL: &str = r#"case "$*" in
  "-b -o cat -u lpoco-health.service") cat $D/boot.said ;;
  "-b -q -o cat _PID=1 UNIT="*MESSAGE_ID=7d4958e842da4a758f6c1cdc7b36dcc5*) [ ! -e $D/nojournal ] || exit 1; u=${6#UNIT=}; cat "$D/journal.$u" 2>/dev/null; : ;;
  "-b -q -o short-monotonic -t dnsmasq-dhcp") [ ! -e $D/nojournal ] || exit 1; cat $D/dhcp.journal ;;
  *) echo "journalctl stand-in: $*" >&2; exit 9 ;;
esac"#;

    /// What `systemctl` says on a root as expected: the words are those the lab host's systemd printed for a unit that is
    /// inactive; `masked` is what the chroot of the packed root said of these units.
    const SYSTEMCTL: &str = r#"case "$*" in
  "is-active sshd-keygen.service") cat $D/keygen 2>/dev/null || echo active ;;
  "is-active "*) cat "$D/active.$2" 2>/dev/null || { echo inactive; exit 3; } ;;
  "is-enabled "*) cat "$D/enabled.$2" 2>/dev/null || { echo masked; exit 1; } ;;
  "--failed --no-legend --plain") cat $D/failed 2>/dev/null ;;
  "list-units "*) echo "lpoco-health.timer loaded active elapsed The phone's health" ;;
  *) echo "systemctl stand-in: $*" >&2; exit 9 ;;
esac"#;

    struct Root {
        dir: PathBuf,
    }

    struct Try {
        ok: bool,
        said: String,
    }

    impl Root {
        fn new(name: &str) -> Root {
            let dir =
                std::env::temp_dir().join(format!("debian-hour-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            for folder in ["bin", "reports", "ssh"] {
                fs::create_dir_all(dir.join(folder)).unwrap();
            }
            let root = Root { dir };
            root.write("lease", "3900\n");
            // the renewal due at half the ramdisk's 3600 s lease
            root.write("dhcp.journal", &moved(ANSWERED, 1827, |_| true));
            root.write("reports/boot.jsonl", "{\"run\":\"boot\"}\n");
            std::os::unix::fs::symlink("boot.jsonl", root.dir.join("reports/latest.jsonl"))
                .unwrap();
            for kind in ["rsa", "ecdsa", "ed25519"] {
                root.write(&format!("ssh/ssh_host_{kind}_key"), "a private key\n");
                root.write(&format!("ssh/ssh_host_{kind}_key.pub"), "a public key\n");
            }
            root.program("dmesg", "echo '[    2.0] lpoco-lease-petter: GUARDED'");
            root.write("init", "");
            // the boot's own verdict is an unhealthy one: what the hour's plan judges is the hour's
            root.write(
                "boot.said",
                "lpoco-health boot: UNHEALTHY: 1 failing of 42\n",
            );
            root.program("systemctl", SYSTEMCTL);
            root.program("journalctl", JOURNALCTL);
            root.program("systemd-analyze", &format!("echo '{BOOT_TIME}'; echo more"));
            root.program(
                "lpoco-health",
                &format!("echo \"$1\" >> $D/suite\necho 'lpoco-health hour: {HEALTHY}' >&2"),
            );
            root
        }

        fn write(&self, name: &str, text: &str) {
            fs::write(self.dir.join(name), text).unwrap();
        }

        fn program(&self, name: &str, body: &str) {
            let p = self.dir.join("bin").join(name);
            fs::write(&p, format!("#!/bin/sh\nD={}\n{body}\n", self.dir.display())).unwrap();
            fs::set_permissions(&p, fs::Permissions::from_mode(0o755)).unwrap();
        }

        /// One try of the plan's check at `uptime` seconds, the root's paths moved here.
        fn try_at(&self, uptime: u64) -> Try {
            self.write("uptime", &format!("{uptime}.42 1.00\n"));
            let here = |name: &str| self.dir.join(name).display().to_string();
            let mut check = check();
            for (there, moved) in [
                ("/tmp/hour", here("hour")),
                ("/proc/uptime", here("uptime")),
                ("/run/walleye/lease", here("lease")),
                ("/var/lib/lpoco-health", here("reports")),
                ("/etc/ssh/", here("ssh/")),
                ("/sbin/init", here("init")),
                ("/tmp/lpoco-health-boot.log", here("journal.log")),
                ("/tmp/walleye-petter-said", here("petter-said")),
                ("/run/sshd.pid 2>", format!("{} 2>", here("sshd.pid"))),
                ("/sbin:/usr/sbin:", String::new()),
                ("sleep 30;", "/bin/sleep 0.05;".into()),
                ("sleep 1;", "/bin/sleep 0.05;".into()),
            ] {
                check = check.replace(there, &moved);
            }
            let path = std::env::var("PATH").unwrap_or_default();
            let out = Command::new("sh")
                .args(["-c", &check])
                .env("PATH", format!("{}:{path}", here("bin")))
                .env_remove("HEALTH_SAID")
                .output()
                .expect("sh runs");
            Try {
                ok: out.status.success(),
                said: format!(
                    "{}{}",
                    String::from_utf8_lossy(&out.stdout),
                    String::from_utf8_lossy(&out.stderr)
                ),
            }
        }

        /// The tries up to the hour: the first one, then one at the hour.
        fn at_the_hour(&self) -> Try {
            assert!(!self.try_at(90).ok);
            self.try_at(3600)
        }

        fn suite_starts(&self) -> usize {
            fs::read_to_string(self.dir.join("suite")).map_or(0, |s| s.lines().count())
        }
    }

    impl Drop for Root {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }

    fn says(t: &Try, lines: &[&str]) {
        for line in lines {
            assert!(t.said.contains(line), "not said: {line}\n{}", t.said);
        }
    }

    #[test]
    fn a_unit_of_the_composition_is_a_name_a_shell_line_can_hold() {
        assert_eq!(
            Unit::parse("systemd-networkd-wait-online").unwrap().0,
            "systemd-networkd-wait-online.service"
        );
        assert_eq!(Unit::parse("fstrim.timer").unwrap().0, "fstrim.timer");
        for bad in ["", "a b", "a;b", "$(x)", "it's"] {
            assert!(Unit::parse(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn the_line_is_one_line_the_root_takes_in_one_pair_of_single_quotes() {
        let line = check_line(3600, &off());
        assert_eq!(line.lines().count(), 1);
        assert_eq!(hours_own().matches('\'').count(), 2);
    }

    #[test]
    fn the_first_try_says_the_petters_lines_and_ends_at_once() {
        let root = Root::new("first");
        let t = root.try_at(90);
        assert!(!t.ok);
        says(&t, &["the first try", "lpoco-lease-petter: GUARDED"]);
        assert!(!t.said.contains("reading "), "{}", t.said);
        assert_eq!(root.suite_starts(), 0);
    }

    #[test]
    fn past_six_minutes_the_units_kept_off_are_read_once_and_the_hour_is_waited_for() {
        let root = Root::new("six");
        root.try_at(90);
        let early = root.try_at(300);
        assert!(!early.ok);
        says(&early, &["waiting for 3600"]);
        assert!(!early.said.contains("reading "), "{}", early.said);
        let six = root.try_at(430);
        assert!(!six.ok);
        says(
            &six,
            &[
                "past six minutes",
                "reading off apt-daily-upgrade.timer: masked, inactive",
            ],
        );
        let again = root.try_at(470);
        assert!(!again.said.contains("reading "), "{}", again.said);
        assert_eq!(root.suite_starts(), 0);
    }

    #[test]
    fn at_the_hour_the_suite_runs_again_and_each_reading_is_a_line_of_its_own() {
        let root = Root::new("well");
        let t = root.at_the_hour();
        assert!(t.ok, "{}", t.said);
        says(
            &t,
            &[
                "reading host-keys: sshd-keygen.service active, 3 private keys in /etc/ssh\n",
                "reading failed-units: none\n",
                "reading off apt-daily.timer: masked, inactive; starts of apt-daily.service this boot: none\n",
                "reading off systemd-networkd-wait-online.service: masked, inactive; starts of systemd-networkd-wait-online.service this boot: none\n",
                "reading timers-active: lpoco-health.timer",
                &format!("reading boot-time: {BOOT_TIME}\n"),
                HEALTHY,
                "ended with status 0",
                "reading login: ",
            ],
        );
        assert_eq!(root.suite_starts(), 1);
    }

    #[test]
    fn at_the_hour_the_dhcp_servers_answer_to_the_renewal_is_read_without_the_clients_address() {
        let root = Root::new("renewed");
        let t = root.at_the_hour();
        assert!(t.ok, "{}", t.said);
        says(
            &t,
            &[
                "---dhcp-server\nat 1827 s: DHCPREQUEST\nat 1827 s: DHCPACK\n",
                "reading renewal: 1 DHCPACK (the first at 1827 s), 0 DHCPDISCOVER, 0 DHCPNAK on usb0 this boot\n",
            ],
        );
        assert!(!t.said.contains("00:00:5e"), "{}", t.said);
    }

    #[test]
    fn a_renewal_refused_never_answered_or_not_when_it_is_due_fails_the_hour() {
        let all = |_: &str| true;
        let and = |line: &str| {
            moved(ANSWERED, 1827, |_| true) + &moved(REFUSED, 1827, |l| l.contains(line))
        };
        for (name, journal, read) in [
            // the server NAKed and the client started over
            (
                "refused",
                moved(REFUSED, 1827, all),
                "1 DHCPACK (the first at 1833 s), 1 DHCPDISCOVER, 1 DHCPNAK",
            ),
            (
                "nak",
                and("DHCPNAK"),
                "1 DHCPACK (the first at 1827 s), 0 DHCPDISCOVER, 1 DHCPNAK",
            ),
            (
                "discover",
                and("DHCPDISCOVER"),
                "1 DHCPACK (the first at 1827 s), 1 DHCPDISCOVER, 0 DHCPNAK",
            ),
            // the server said nothing of a renewal: only its own start
            (
                "silent",
                moved(ANSWERED, 1827, |l| !l.contains("(usb0)")),
                "0 DHCPACK (the first at none s), 0 DHCPDISCOVER, 0 DHCPNAK",
            ),
            // an answer at the hand-over is no renewal of the host's lease: the hour would then prove nothing
            (
                "early",
                moved(ANSWERED, 80, all),
                "1 DHCPACK (the first at 80 s), 0 DHCPDISCOVER, 0 DHCPNAK",
            ),
            // the lease had ended: the address was lost first
            (
                "late",
                moved(ANSWERED, 3700, all),
                "1 DHCPACK (the first at 3700 s), 0 DHCPDISCOVER, 0 DHCPNAK",
            ),
        ] {
            let root = Root::new(name);
            root.write("dhcp.journal", &journal);
            let t = root.at_the_hour();
            assert!(!t.ok, "{name}: {}", t.said);
            says(
                &t,
                &[
                    &format!("reading renewal: {read} on usb0 this boot\n"),
                    "---a reading is not as expected: renewal\n",
                ],
            );
        }
    }

    #[test]
    fn a_reading_that_is_not_as_expected_fails_the_hour_and_is_named() {
        for (name, file, text, bad) in [
            (
                "failed",
                "failed",
                "apt-daily.service loaded failed failed Daily apt\n",
                "failed-units",
            ),
            ("keygen", "keygen", "failed\n", "host-keys"),
            ("running", "active.fstrim.timer", "active\n", "fstrim.timer"),
            (
                "unmasked",
                "enabled.e2scrub_all.timer",
                "enabled\n",
                "e2scrub_all.timer",
            ),
            // ran and ended: systemd may have dropped the unit since, the journal still holds it
            (
                "ran",
                "journal.apt-daily-upgrade.service",
                "Starting apt-daily-upgrade.service - Daily apt upgrade and clean activities...\nFinished apt-daily-upgrade.service - Daily apt upgrade and clean activities.\n",
                "apt-daily-upgrade.timer",
            ),
        ] {
            let root = Root::new(name);
            root.write(file, text);
            let t = root.at_the_hour();
            assert!(!t.ok, "{name}: {}", t.said);
            // the pack's check still says the report and the login reading, and judges the line the hour added
            says(
                &t,
                &[
                    &format!("---a reading is not as expected: {bad}\n"),
                    "{\"run\":\"boot\"}",
                    "reading login: ",
                    "---the verdict is not healthy with 0 fail",
                ],
            );
        }
        let root = Root::new("two-keys");
        fs::remove_file(root.dir.join("ssh/ssh_host_rsa_key")).unwrap();
        let t = root.at_the_hour();
        assert!(!t.ok, "{}", t.said);
        says(&t, &["2 private keys", "not as expected: host-keys"]);
        let root = Root::new("unread");
        root.write("nojournal", "");
        let t = root.at_the_hour();
        assert!(!t.ok, "{}", t.said);
        says(
            &t,
            &["this boot: unread", "not as expected: apt-daily.timer"],
        );
    }
}
