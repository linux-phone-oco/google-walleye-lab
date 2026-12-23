//! The modem boot (item walleye-modem-firmware-push-procedure, for the try walleye-try-modem-mss; decision 2026-11-27-walleye-modem-firmware-is-pushed-not-packed): the modem image
//! ([images.modem-defconfig]: UFS off by the gate, the modem drivers as modules, the static rmtfs, qrtr-ns, diag-router and tqftpserv, copies of the modem's storage, NO firmware) is booted ONCE from fastboot, from memory (nothing
//! flashed, no slot touched). Over the image's USB network (172.16.43.1) the lab then
//!   1. starts `firmware-recv` on the phone's telnet and pushes the firmware tar to its port ([`PUSH_PORT`]) - in Rust, with no `nc` on the host: the tar is 61 MB, it does not fit the boot image;
//!   2. waits for `firmware-recv: done` (the phone unpacked it), then runs `modem-up` (which checks the tar's own SHA256SUMS before it starts qrtr-ns, diag-router, tqftpserv and rmtfs);
//!      Then (item walleye-modem-mm-push-in-procedure) it pushes the ModemManager rootfs tar to port 9001 (`rootfs-recv`, sha256 checked first), then `mm-up` runs dbus and ModemManager chrooted; its log is in the read of step 3;
//!   3. reads twice (modem_reads.rs; decision 2026-12-22-walleye-modem-fsg-oem-and-timed-logs) - right after `modem-up`, inside 12 s of the modem's first up, and again once the phone's uptime is 120 s -
//!      diag-router's own state, the remoteproc states, the kernel's modem lines, the daemons' logs (each line with the kernel's time) and `qrtr-lookup`, and keeps them in the run's folder.
//!      Between ModemManager's list and the second read (item walleye-modem-mode-reads-built, decision 2026-12-23-walleye-modem-read-mode-and-chosen-radio) the modem's state is read, nothing set:
//!      its operating mode (asked again in the second read, where tests/health/base/modem-up.sh's modem-operating-mode judges it), bands, capabilities, SIM slots, system info, and /chosen/radio as hex.
//!   4. asks `qmicli -d qrtr://0 --dms-get-ids` (read only), and keeps the answer, which holds the IMEI, only in the run's folder under ~/lab-material (item walleye-modem-qmicli-in-image).
//!
//! One thing is written to the modem (item walleye-modem-set-mode-step, decision 2026-12-23-walleye-modem-mode-is-ours-to-set): after the state read and before the second read, its operating
//! mode is set once to low-power and once to online (modem_set.rs; kept in set-mode.txt, the outcome (a) to (e) in set-mode-outcome.txt and verdict.txt). It is NOT set back: the restart of the
//! way back resets it ([`crate::modem_set::NOT_SET_BACK`]). Stock Android's radio state is read over adb before the boot and after the way back, nothing set there (stock_radio.rs).
//!
//! Whatever the modem did is the answer. The whole must end inside the init's self-reboot window ([`INIT_WINDOW_S`]); each step says before it starts whether the time left covers it.
//!
//! Where each judged word comes from (no text of the modem running was captured yet: the first real run is the capture):
//!  - the remoteproc's name is the device's name, `4080000.remoteproc`: qcom_q6v5_mss.c line 2091 `devm_rproc_alloc(&pdev->dev, pdev->name, ...)` and msm8998.dtsi `remoteproc_mss: remoteproc@4080000` (Linux 7.2.2 tree of ~/Projects/walleye-build/porthole);
//!  - `auto_boot = false` (qcom_q6v5_mss.c line 2098): nothing starts at boot, so state `offline` before `modem-up` is the expected one;
//!  - `powering up NAME` and `remote processor NAME is now up`: remoteproc_core.c lines 1935 and 1308;
//!  - the words `firmware-recv: done` and `modem-up: qrtr-ns, diag-router, tqftpserv and rmtfs run`: the scripts build/initramfs-modem/firmware-recv and modem-up, whose text the image's ramdisk holds;
//!  - the port 9000 and the folder: the same firmware-recv script.

use crate::android::Android;
use crate::host;
use crate::lab::Lab;
use crate::modem_card::{self, Card};
use crate::modem_reads::{
    check_line, chosen_radio_command, chosen_radio_says, first_read_commands, first_read_says,
    mode_command, second_read_at, second_read_commands, second_read_says, state_command,
    state_says, FIRST_READ_S, FIRST_READ_USUAL_S, QMI_ASK_S, STATE_ASKS,
};
use crate::modem_set::set_the_mode;
use crate::rootfs_boot::RootfsBoot;
use crate::settings::Settings;
use crate::slpi_boot::{log_says_for, remoteprocs_in, section, services_in, Log, SlpiBoot, State};
use crate::{modem_set, sim_tray, stock_radio};
use std::cell::Cell;
use std::io::Write;
use std::net::{Shutdown, TcpStream, ToSocketAddrs};
use std::rc::Rc;
use std::time::{Duration, Instant};

type Done = Result<(), String>;

/// The files of the run's folder; an earlier run of the day's are forgotten at the start (a stale answer is never this run's).
pub const STALE: [&str; 28] = [
    "card-status.txt",
    "card-status-later.txt",
    "card-outcome.txt",
    "network-first.txt",
    "network-later.txt",
    "read-first.txt",
    "daemon-logs-first.txt",
    "verdict-first.txt",
    "read.txt",
    "dmesg.txt",
    "daemon-logs.txt",
    "push.txt",
    "modem-up.txt",
    "modem-up-check.txt",
    "verdict.txt",
    "qmi-ids.txt",
    "rootfs-push.txt",
    "mm-up.txt",
    "mmcli.txt",
    "mmcli-check.txt",
    "operating-mode-first.txt",
    "operating-mode-first-check.txt",
    "qmi-state.txt",
    "chosen-radio.txt",
    "set-mode.txt",
    "set-mode-outcome.txt",
    "android-radio-before.txt",
    "android-radio-after.txt",
];
/// The modem's remoteproc: its device's name (see the sources above).
pub const MSS_NAME: &str = "4080000.remoteproc";
/// The port `firmware-recv` listens on (build/initramfs-modem/firmware-recv: `nc -l -p 9000`).
pub const PUSH_PORT: u16 = 9000;
/// The receivers' logs on the phone, written once: the commands below, the pushes and the read all name these.
pub const FIRMWARE_LOG: &str = "/tmp/firmware-recv.log";
pub const ROOTFS_LOG: &str = "/tmp/rootfs-recv.log";
/// The command that starts a receiver on the phone, its words and its log kept in the log named.
pub fn recv_command(receiver: &str, log: &str) -> String {
    format!("{receiver} > {log} 2>&1")
}
/// What the receiver prints when the set is unpacked, and what `modem-up` prints when the daemons run.
pub const RECV_DONE: &str = "firmware-recv: done";
pub const UP_DONE: &str = "modem-up: qrtr-ns, diag-router, tqftpserv and rmtfs run";
/// The daemons `modem-up` starts, in its order: the name service, the DIAG server the modem's firmware waits for (decision 2026-12-20-walleye-modem-diag-router-first), the file server, and rmtfs, which starts the remoteproc.
pub const DAEMONS: [&str; 4] = ["qrtr-ns", "diag-router", "tqftpserv", "rmtfs"];
/// The port `rootfs-recv` listens on (build/initramfs-modem/rootfs-recv: `MM_PORT` defaults to 9001), the command that starts it, and the words it and `mm-up` end on (the scripts' own).
pub const ROOTFS_PORT: u16 = 9001;
pub const ROOTFS_DONE: &str = "rootfs-recv: done";
pub const MM_DONE: &str = "mm-up: dbus and ModemManager run";
/// The init's self-reboot, in seconds from the watchdog's open (build/initramfs-slpi/init: 90 beats of 2 s). Every step must end before it.
pub const INIT_WINDOW_S: u64 = 180;
/// Seconds each phase may need from its start (its own bounds are longer; these are the usual costs), so a step can say whether it and all after it fit.
/// `modem-up` is given 20; no settle follows it any more: the first read waits for the kernel's up line itself (modem_reads.rs).
pub const UP_S: u64 = 20;
pub const READ_S: u64 = 30;
/// Seconds `push_file` waits for the receiver's port to answer: the phone starts the receiver in the background just before, and `nc -l` listens within a second or two; 20 s is ten times that and well inside the init's 180 s.
pub const CONNECT_WAIT_S: u64 = 20;
/// Seconds after the last byte that the receiver may take to unpack and say its done words: the firmware set (61 MB, 31 files) said it inside this on the last real run, and the rootfs tar is only unpacked the same way; the rootfs's own time is the next try's to read.
pub const RECEIVER_SAYS_S: u64 = 60;
/// The USB network's throughput, an ASSUMPTION the next try checks: the last real run pushed the firmware tar (61501440 bytes) in under 25 s (research walleye-modem-mm-scripts-fit-the-image), so over 2.4 MB/s; the rootfs push has not been measured.
pub const PUSH_BYTES_PER_S: u64 = 2_400_000;
/// `mm-up` (build/initramfs-modem/mm-up): its bus wait is 10 s, then 1 s; the step is given 20.
pub const MM_UP_S: u64 = 20;
/// The usual costs the FIRMWARE step's guard counts (the bounds above sum past the window and would refuse every boot): from the last real run (modem-boot-20261127-124252, files in ~/lab-material), the firmware's done words to the read took 17 s (push.txt 12:43:48, read.txt 12:44:05) and the ids read under 1 s; `mm-up` 11 s from its script (bus wait 10 s, then 1 s).
/// Of those 17 s, 8 were the settle after `modem-up`, which the first read replaces with its own usual cost (modem_reads.rs: the up line, the samples, the read).
pub const AFTER_FIRMWARE_USUAL_S: u64 = 9 + FIRST_READ_USUAL_S;
pub const MM_UP_USUAL_S: u64 = 11;
pub const ROOTFS_READ_USUAL_S: u64 = 2;
/// What `mmcli -L` takes when ModemManager answers at once (the tries below are only for a modem it has not probed yet).
pub const MMCLI_USUAL_S: u64 = 3;

/// Seconds the ids read may need (it is cut at `IDS_TIMEOUT_S` by the phone's own `timeout`).
pub const IDS_S: u64 = 20;
pub const IDS_TIMEOUT_S: u64 = 15;
/// Seconds after the TERM that busybox `timeout -k` waits before it KILLs qmicli, so the shell always answers inside `IDS_S`.
pub const IDS_KILL_S: u64 = 2;
/// The read-only DMS question over QRTR (libqmi src/qmicli/qmicli.c: `-d, --device` takes "device path or QRTR URI (e.g. qrtr://0)", `-p` is the proxy flag; qmicli-dms.c `dms-get-ids`:
/// prints "Device IDs retrieved:" then ESN, IMEI and MEID lines). Its output holds the phone's IMEI: it is kept ONLY in the run's folder under ~/lab-material (qmi-ids.txt), never printed, logged or committed.
pub const IDS_COMMAND: &str = "timeout -k 2 15 qmicli -d qrtr://0 --dms-get-ids 2>&1";

/// The test of tests/health/base/modem-up.sh that judges the modem's operating mode (item walleye-modem-mode-reads-built): its line is printed with each ask's answer.
pub const MODE_TEST: &str = "modem-operating-mode";
/// Seconds the read of /chosen/radio may need: a handful of small files of the device tree.
pub const CHOSEN_RADIO_S: u64 = 4;
/// Seconds the state read may need at most, taken in the idle time before the last read waits for the phone's 120 s: the mode and every question of [`STATE_ASKS`], each cut by the phone's `timeout`
/// at [`QMI_ASK_S`] s with its KILL a second later, and /chosen/radio, each of the three lines given [`STATE_ANSWER_S`] more on the host. Usual: under a second a question (the ids read of run 42).
pub const STATE_S: u64 =
    (1 + STATE_ASKS.len() as u64) * (QMI_ASK_S + 1) + CHOSEN_RADIO_S + 3 * STATE_ANSWER_S;
/// Seconds the host gives a line of the state read beyond its phone-side bound, for the telnet's answer to arrive.
pub const STATE_ANSWER_S: u64 = 2;

/// Where `mm-up` puts the rootfs (build/initramfs-modem/mm-up: `MM_ROOT` defaults to /mm), and the bounds of the mmcli ask: tries of `mmcli -L` (`MMCLI_TRY_S` s each, 1 s between) until a modem is listed or `MMCLI_ASK_COVERS_S` s of the phone's uptime have passed (ModemManager probes the modem over qrtr after it starts),
/// then three asks (`-L`, the `-L` that finds the path, `-m`) for the kept text, each bounded by `MMCLI_TRY_S`; `MMCLI_S` is what the step may take.
pub const MM_ROOT: &str = "/mm";
pub const MMCLI_TRY_S: u64 = 3;
/// How long the ask must keep asking: modem0's init waits 5 s for the PDC carrier config and the modem's DOG_HB crash comes at 39-43 s (research walleye-modem-mm-primary-port-read-why-no-modem-listed), so the loop covers 45 s; each try's answer is kept with the phone's uptime (---mmcli-tries) and the crash's dmesg line (---mmcli-crash), so 'listed', 'never listed' and 'lost in the crash' read apart.
pub const MMCLI_ASK_COVERS_S: u64 = 45;
pub const MMCLI_S: u64 = 63; // the loop: MMCLI_ASK_COVERS_S 45 + its last try 3 + 1, the three asks after it 3 x 3, the dmesg line, and 5 s of slack for the phone and the telnet
/// What ModemManager lists, asked in the chroot by mmcli (ModemManager 1.24.2 cli/mmcli-manager.c: `-L, --list-modems`, `-m, --modem` takes an index or path; research walleye-mmcli-list-words). The `-m 0` text holds the equipment id (an IMEI): the kept file is redacted.
/// The sections are the ones tests/health/base/modem-mm-starts.sh reads.
pub const MMCLI_TEMPLATE: &str = "t=$(cut -d. -f1 UPTIME_FILE); echo ---mmcli-tries; while :; do o=$(timeout 3 chroot /mm /env/bin/mmcli -L 2>&1); echo \"up $(cut -d' ' -f1 UPTIME_FILE) s, asked for COVER_S s from $t: $(echo \"$o\" | head -n 1)\"; echo \"$o\" | grep -q /Modem/ && break; [ $(cut -d. -f1 UPTIME_FILE) -ge $((t+COVER_S)) ] && break; sleep 1; done; echo ---mmcli-L; timeout 3 chroot /mm /env/bin/mmcli -L 2>&1; echo ---mmcli-m0; P=$(timeout 3 chroot /mm /env/bin/mmcli -L 2>&1 | grep -o '/org/freedesktop/ModemManager1/Modem/[0-9]*' | head -n 1); timeout 3 chroot /mm /env/bin/mmcli -m \"${P:-0}\" 2>&1; echo ---mmcli-crash; dmesg | grep DOG_HB | tail -n 5; echo ---end";
/// The command for an ask that keeps asking `cover_s` s of the phone's uptime (the step uses `MMCLI_ASK_COVERS_S`; a test uses a few seconds).
pub fn mmcli_command(cover_s: u64) -> String {
    mmcli_command_on(cover_s, "/proc/uptime")
}

/// The same command reading its clock from `uptime_file` (the phone's is /proc/uptime; a test hands it a fake clock it moves itself).
pub fn mmcli_command_on(cover_s: u64, uptime_file: &str) -> String {
    MMCLI_TEMPLATE
        .replace("COVER_S", &cover_s.to_string())
        .replace("UPTIME_FILE", uptime_file)
}

/// The files one read leaves in the run's folder: the read, the daemons' logs out of it and, for the last read, its health check and the whole kernel log.
struct Kept {
    read: &'static str,
    logs: &'static str,
    check_and_dmesg: Option<(&'static str, &'static str)>,
}
/// The first read is taken inside 12 s of the modem's up: nothing is asked of the phone beside it.
const FIRST_READ: Kept = Kept {
    read: "read-first.txt",
    logs: "daemon-logs-first.txt",
    check_and_dmesg: None,
};
const LAST_READ: Kept = Kept {
    read: "read.txt",
    logs: "daemon-logs.txt",
    check_and_dmesg: Some(("modem-up-check.txt", "dmesg.txt")),
};

/// The daemons of `modem-up` that the read found gone (its `---daemons` part: `NAME runs` or `NAME gone`, one line each). `modem-up` looks only a second after each start, before the modem is up;
/// a daemon that ended later - diag-router once the modem talks to it - is seen here. A read without the part is an error: nothing is concluded.
pub fn daemons_gone_in(text: &str) -> Result<Vec<String>, String> {
    let lines = section(text, "daemons").ok_or("the read has no daemons part")?;
    Ok(lines
        .into_iter()
        .filter_map(|l| l.trim().strip_suffix(" gone"))
        .map(str::to_string)
        .collect())
}

/// The sentence of the verdict about the daemons at the read.
pub fn daemons_say(text: &str) -> String {
    match daemons_gone_in(text) {
        Ok(gone) if gone.is_empty() => "every daemon of modem-up still runs".to_string(),
        Ok(gone) => format!(
            "no longer running at the read: {} (its log is in daemon-logs.txt)",
            gone.join(", ")
        ),
        Err(e) => format!("not known yet whether the daemons still run: {e}"),
    }
}

/// What a modem boot read, whole.
#[derive(Debug, PartialEq)]
pub struct Answer {
    /// the modem's remoteproc state, or none when no remoteproc has its name
    pub mss: Option<State>,
    pub others: Vec<(String, State)>,
    pub log: Log,
    pub services: Result<usize, String>,
}

/// The answer of a telnet read. Only a read that has not got its parts is an error.
pub fn judge(text: &str) -> Result<Answer, String> {
    let all = remoteprocs_in(text)?;
    let log = log_says_for(
        MSS_NAME,
        &section(text, "dmesg")
            .ok_or("the read has no dmesg part")?
            .join("\n"),
    );
    let services = services_in(text);
    let (mss, others): (Vec<_>, Vec<_>) = all.into_iter().partition(|(n, _)| n == MSS_NAME);
    Ok(Answer {
        mss: mss.into_iter().next().map(|(_, s)| s),
        others,
        log,
        services,
    })
}

impl Answer {
    /// The line the research row records: what was counted, not why.
    pub fn said(&self) -> String {
        let state = match &self.mss {
            Some(State::Running) => "remoteproc modem is running".to_string(),
            Some(State::Offline) => "remoteproc modem is offline".to_string(),
            Some(State::Crashed) => "remoteproc modem CRASHED".to_string(),
            Some(State::Other(w)) => format!("remoteproc modem is {w}"),
            None => format!(
                "no remoteproc is named {MSS_NAME} (the ones listed: {})",
                self.others
                    .iter()
                    .map(|(n, _)| n.as_str())
                    .collect::<Vec<_>>()
                    .join(" ")
            ),
        };
        let log = match (self.log.started, self.log.up) {
            (_, true) => "the kernel says the modem processor is now up".to_string(),
            (true, false) => {
                "the kernel says it powered the modem up and never that it is up".to_string()
            }
            (false, false) => "the kernel does not say it started the modem".to_string(),
        };
        let failures = if self.log.failures.is_empty() {
            "no failure line".to_string()
        } else {
            format!(
                "{} failure line(s), the first: {}",
                self.log.failures.len(),
                self.log.failures[0]
            )
        };
        let services = match &self.services {
            Ok(0) => "qrtr-lookup lists no service".to_string(),
            Ok(n) => format!("qrtr-lookup lists {n} service(s)"),
            Err(e) => format!("not known yet: {e}"),
        };
        format!("{state}; {log}; {failures}; {services}")
    }
}

/// How libqmi starts a card's ICCID in a translated slot status (`iccid = '{ [0] = ...}'`; an empty slot's is `iccid = '{}'`, which this does not match).
/// Source: run modem-boot-20261223-005640's daemon-logs.txt (research modem-iccid-arrays-read).
const ICCID_ARRAY_START: &str = "iccid = '{ ";

/// Each ICCID array is replaced whole, indexes and bytes, through its closing brace; one with no closing brace on its line is masked to the line's end.
fn mask_iccid_arrays(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(ICCID_ARRAY_START) {
        let array = &rest[at + ICCID_ARRAY_START.len()..];
        let line = array.find('\n').unwrap_or(array.len());
        out.push_str(&rest[..at]);
        out.push_str("iccid = '<id masked>");
        rest = match array[..line].find('}') {
            Some(end) => &array[end + 1..],
            None => &array[line..],
        };
    }
    out.push_str(rest);
    out
}

/// The kept reads hold no device, card or network id: touch::redact's serial, a card's ICCID where ModemManager's debug log prints it as an array of bytes, every id that
/// follows its field's name in qmicli's and ModemManager's forms ([`crate::id_fields`]: ICCID, EID, IMSI, phone number, area codes, cell id), and every run of 14 to 16 digits
/// (an IMEI, which that log may print with no name before it) is masked.
pub fn redact_ids(text: &str) -> String {
    let text = crate::id_fields::mask_id_fields(&mask_iccid_arrays(&crate::touch::redact(text)));
    let mut out = String::with_capacity(text.len());
    let mut run = String::new();
    let flush = |run: &mut String, out: &mut String| {
        out.push_str(if (14..=16).contains(&run.len()) {
            crate::id_fields::MASKED
        } else {
            run
        });
        run.clear();
    };
    for c in text.chars() {
        if c.is_ascii_digit() {
            run.push(c);
        } else {
            flush(&mut run, &mut out);
            out.push(c);
        }
    }
    flush(&mut run, &mut out);
    out
}

/// What the ids read says WITHOUT the ids: whether qmicli answered, never a value (the IMEI stays in the kept file). Source of the words: qmicli-dms.c prints
/// "Device IDs retrieved:" on an answer; every error of qmicli starts `error:`.
pub fn ids_say(text: &str) -> String {
    let lines = text.lines().filter(|l| !l.trim().is_empty()).count();
    if text.contains("Device IDs retrieved:") {
        format!("qmicli answered the DMS get-ids ({lines} lines, kept in qmi-ids.txt, not shown)")
    } else if text.lines().any(|l| l.trim_start().starts_with("error:")) {
        format!("qmicli said an error ({lines} lines, kept in qmi-ids.txt, not shown)")
    } else {
        format!("qmicli did not answer ({lines} lines, kept in qmi-ids.txt, not shown)")
    }
}

/// The ids answer is written to `qmi-ids.txt` in the run's folder (mode 700, under ~/lab-material), the file itself mode 600, and the sentence that is printed says its shape only.
/// This is the one place the answer is written: nothing else prints or saves it.
pub fn keep_the_ids(out: &std::path::Path, text: &str) -> Result<String, String> {
    keep_private(out, "qmi-ids.txt", text)?;
    Ok(ids_say(text))
}

/// The modem's state beside its mode - bands, capabilities, the SIM slots (their answer holds the ICCID), the system info - is written to `qmi-state.txt` the same way, and the sentence says each answer's shape only.
pub fn keep_the_state(out: &std::path::Path, text: &str) -> Result<String, String> {
    keep_private(out, "qmi-state.txt", text)?;
    Ok(format!(
        "{} (kept in qmi-state.txt, not shown)",
        state_says(text)
    ))
}

/// An answer that holds an id of the phone or its SIM: written to `name` in the run's folder (mode 700, under ~/lab-material), the file itself mode 600. Nothing else prints or saves it.
fn keep_private(out: &std::path::Path, name: &str, text: &str) -> Done {
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let _ = std::fs::set_permissions(out, std::fs::Permissions::from_mode(0o700));
    let file = out.join(name);
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(&file)
        .map_err(|e| format!("{}: {e}", file.display()))?;
    std::io::Write::write_all(&mut f, format!("{text}\n").as_bytes())
        .map_err(|e| format!("{}: {e}", file.display()))
}

/// The receiver's log says the set is unpacked, or says why it is not (its own `failed` lines); nothing yet is `None`: keep waiting.
pub fn push_says(log: &str) -> Option<Result<(), String>> {
    if log.lines().any(|l| l.trim_start().starts_with(RECV_DONE)) {
        return Some(Ok(()));
    }
    log.lines()
        .find(|l| l.contains("firmware-recv:") && l.contains("failed"))
        .map(|l| Err(l.trim().to_string()))
}

/// `rootfs-recv`'s log: done, or the first line of its own that is not done (every other line it prints ends it: build/initramfs-modem/rootfs-recv); nothing yet is `None`: keep waiting.
pub fn rootfs_says(log: &str) -> Option<Result<(), String>> {
    log.lines()
        .map(str::trim)
        .find(|l| l.starts_with("rootfs-recv:"))
        .map(|l| {
            if l.starts_with(ROOTFS_DONE) {
                Ok(())
            } else {
                Err(l.to_string())
            }
        })
}

/// `mm-up`'s answer: dbus and ModemManager run, or the line that says why not (its text is the whole answer).
pub fn mm_says(text: &str) -> Done {
    if text.lines().any(|l| l.trim_start().starts_with(MM_DONE)) {
        Ok(())
    } else {
        Err(format!("mm-up did not start ModemManager: {}", text.trim()))
    }
}

/// What the kept mmcli text says WITHOUT a path's index or an id: how many modems ModemManager listed, or its own words for none or an error (research walleye-mmcli-list-words).
pub fn mmcli_says(text: &str) -> String {
    let listing = section(text, "mmcli-L").unwrap_or_default();
    let modems = listing.iter().filter(|l| l.contains("/Modem/")).count();
    if modems > 0 {
        format!(
            "ModemManager lists {modems} modem{} (kept in mmcli.txt)",
            if modems == 1 { "" } else { "s" }
        )
    } else if listing
        .iter()
        .any(|l| l.starts_with("No modems were found"))
    {
        "ModemManager answered: No modems were found (kept in mmcli.txt)".to_string()
    } else if listing.iter().any(|l| l.starts_with("error:")) {
        format!(
            "mmcli said an error ({} lines, kept in mmcli.txt)",
            listing.len()
        )
    } else {
        "not known yet: mmcli -L printed nothing (kept in mmcli.txt)".to_string()
    }
}

/// `modem-up`'s answer: the daemons run, or the line that says why not (its text is the whole answer).
pub fn up_says(text: &str) -> Done {
    if text.lines().any(|l| l.trim_start().starts_with(UP_DONE)) {
        Ok(())
    } else {
        Err(format!(
            "modem-up did not start the daemons: {}",
            text.trim()
        ))
    }
}

/// The daemons a `modem-up` script starts, in its order: each is one `setsid NAME ...` line of its own session (build/initramfs-modem/modem-up).
pub fn daemons_started_by(script: &str) -> Vec<&str> {
    script
        .lines()
        .filter_map(|l| l.strip_prefix("setsid "))
        .filter_map(|l| l.split_whitespace().next())
        .collect()
}

/// Seconds a push of `bytes` takes at `PUSH_BYTES_PER_S` (rounded up).
pub fn push_s(bytes: u64) -> u64 {
    bytes.div_ceil(PUSH_BYTES_PER_S)
}

/// Seconds the firmware step and all after it need when the rootfs follows, at the usual costs: the firmware push, the daemons up and read, the rootfs push (from its size), `mm-up`, the final read.
pub fn firmware_to_end_usual_s(firmware_bytes: u64, rootfs_bytes: u64) -> u64 {
    push_s(firmware_bytes) + AFTER_FIRMWARE_USUAL_S + rootfs_tail_s(rootfs_bytes)
}

/// The size of a file to be pushed, read from the file.
fn size_of(path: &std::path::Path) -> Result<u64, String> {
    std::fs::metadata(path)
        .map(|m| m.len())
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// The rootfs step and all after it, at the usual costs (the same set as the firmware step's guard, so a boot the firmware guard accepts the rootfs guard accepts after it): its push (from its size), `mm-up`, the read and the ids.
pub fn rootfs_tail_s(rootfs_bytes: u64) -> u64 {
    push_s(rootfs_bytes) + MM_UP_USUAL_S + MMCLI_USUAL_S + ROOTFS_READ_USUAL_S
}

/// Whether a step of at most `need` seconds still fits the init's window, `elapsed` seconds in.
pub fn time_left_covers(elapsed: Duration, need_s: u64) -> Done {
    let left = INIT_WINDOW_S.saturating_sub(elapsed.as_secs());
    if left >= need_s {
        Ok(())
    } else {
        Err(format!(
            "{} s of the init's {INIT_WINDOW_S} s are gone and the step needs {need_s} s: the phone would restart under it",
            elapsed.as_secs()
        ))
    }
}

/// What the author is told before the run.
pub fn expect(luns: u64) -> String {
    format!("The modem boot, about 8 minutes: the modem image is booted once from memory (UFS off by the gate, nothing flashed, no slot changed); over its USB network the lab pushes the 61 MB firmware tar (no nc: a Rust copy to port {PUSH_PORT}), runs modem-up (it checks the tar's own SHA256SUMS first), reads the modem and diag-router's state inside 12 s of the modem's first up, pushes the ModemManager rootfs tar (about 185 MiB, to port {ROOTFS_PORT}; its sha256 checked first) and runs mm-up (dbus and ModemManager in a chroot), asks the modem read-only for its operating mode, bands, capabilities, SIM slots and system info and reads the device tree's /chosen/radio (the slots' answer is kept private), then sets the modem's operating mode once to low-power and once to online and reads each back (no SIM needed: online, the modem searches; no slot is switched; the mode is not set back, the restart at the end resets it), then reads the SIM card's status - with a card in the tray: its state, whether it asks for its PIN and the tries left; NO PIN IS ENTERED, a PIN asked stops the card's and the network's reads and you are asked; with a card that asks for none the network is read right then and again at 140 s (registered or searching, band, signal), and no call, SMS or data is made - and, once the phone has been up 120 s, asks the mode again and reads again every remoteproc's state, the kernel's modem lines, the daemons' logs and qrtr-lookup, then asks the modem its device ids over QRTR (qmicli, read only; the answer holds the IMEI, so it is kept in ~/lab-material and never shown). All of it ends inside the image's {INIT_WINDOW_S} s before it restarts the phone by itself; whatever the modem did is the answer. Android is checked back with the card's {luns} disks, the boot chain and the slots' flags read as before; its radio state is read before and after, nothing set on it.")
}

/// What the author is told before the rehearsal.
pub fn expect_rehearsal(luns: u64) -> String {
    format!("The rehearsal of the modem boot, about 5 minutes: every step but the SIM tray's read, the boot, the push and the read -the image's, the firmware tar's and the rootfs tar's sha256, the UFS-off gate, the stored boot chain, the card read from Android ({luns} disks and the root hashed), Android's radio state read (nothing set), the trips to the bootloader and back, the slots' flags. Nothing is booted or written; the phone ends on Android. No go is needed or read.")
}

/// The firmware tar is sent to the phone's receiver: connected within `wait` (the listener starts a moment after `firmware-recv`), the file copied, the write side closed so `nc -l` on the phone ends.
pub fn push_file(
    address: &str,
    port: u16,
    file: &std::path::Path,
    wait: Duration,
) -> Result<u64, String> {
    let until = Instant::now() + wait;
    let target = (address, port)
        .to_socket_addrs()
        .map_err(|e| format!("{address}:{port}: {e}"))?
        .next()
        .ok_or_else(|| format!("{address}:{port} names no address"))?;
    let mut stream = loop {
        match TcpStream::connect_timeout(&target, Duration::from_secs(3)) {
            Ok(s) => break s,
            Err(e) if Instant::now() >= until => {
                return Err(format!(
                    "the receiver on {address}:{port} did not answer within {} s: {e}",
                    wait.as_secs()
                ))
            }
            Err(_) => std::thread::sleep(Duration::from_millis(500)),
        }
    };
    stream
        .set_write_timeout(Some(Duration::from_secs(10)))
        .map_err(|e| format!("the push: {e}"))?;
    let mut f = std::fs::File::open(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let n = std::io::copy(&mut f, &mut stream)
        .map_err(|e| format!("pushing {}: {e}", file.display()))?;
    stream
        .flush()
        .map_err(|e| format!("pushing {}: {e}", file.display()))?;
    stream
        .shutdown(Shutdown::Write)
        .map_err(|e| format!("closing the push: {e}"))?;
    Ok(n)
}

/// One push to a receiver on the phone: what is sent, where, how the receiver is started, whose log says it is done, and what is kept.
struct Push<'a> {
    file: &'a std::path::Path,
    port: u16,
    receiver: &'a str,
    log: &'a str,
    done: &'a str,
    says: fn(&str) -> Option<Result<(), String>>,
    kept: &'a str,
}

/// The boot: the shared steps of the SLPI boot (they hold for any UFS-off image booted once from memory) and the steps of its own.
#[derive(Clone)]
pub struct ModemBoot {
    s: Rc<Settings>,
    lab: Lab,
    base: SlpiBoot,
    /// when the image was booted: the init's window counts from here
    booted: Rc<Cell<Option<Instant>>>,
    /// what the run expects of the SIM tray: not said until the entry gives its word ([`ModemBoot::expecting`])
    card: sim_tray::Expect,
}

impl ModemBoot {
    pub fn new(s: Settings) -> ModemBoot {
        let base = SlpiBoot::new(s.clone());
        let s = Rc::new(s);
        ModemBoot {
            lab: Lab::new(s.clone()),
            s,
            base,
            booted: Rc::new(Cell::new(None)),
            card: sim_tray::Expect::NotSaid,
        }
    }

    /// The run with its word on the card ([`sim_tray::choice`]): with none expected an empty tray does not stop it and its card reads are skipped.
    pub fn expecting(mut self, card: sim_tray::Expect) -> ModemBoot {
        self.card = card;
        self
    }

    /// The test image the run boots (its `[images.NAME]`): the procedure table's, or the one WALLEYE_BOOT_IMAGE names.
    pub fn kernel(&self) -> String {
        self.s.image_name.clone()
    }

    pub fn shared(&self) -> &RootfsBoot {
        self.base.shared()
    }

    fn elapsed(&self) -> Result<Duration, String> {
        self.booted
            .get()
            .map(|t| t.elapsed())
            .ok_or_else(|| "the image was not booted by this run".to_string())
    }

    /// adb reads the slot (the shared step) after the files of an earlier run of the day are forgotten.
    pub fn the_slot_is_read_by_adb(&self) -> impl FnOnce() -> Done + 'static {
        let u = self.clone();
        let shared = self.shared().the_slot_is_read_by_adb();
        move || {
            for name in STALE {
                let _ = std::fs::remove_file(u.s.out.join(name));
            }
            shared()
        }
    }

    pub fn author_is_told(&self) -> impl FnOnce() -> Done + 'static {
        let text = expect(self.s.luns);
        let card = self.card;
        move || {
            println!("  {text}");
            if card == sim_tray::Expect::NoCard {
                println!(
                    "  This run expects no SIM card ({}=none): the card's status and the network are NOT read.",
                    sim_tray::choice::VARIABLE
                );
            }
            Ok(())
        }
    }

    pub fn rehearsal_is_told(&self) -> impl FnOnce() -> Done + 'static {
        let text = expect_rehearsal(self.s.luns);
        move || {
            println!("  {text}");
            Ok(())
        }
    }

    pub fn the_image_is_the_declared_ufs_off_image(&self) -> impl FnOnce() -> Done + 'static {
        self.base.the_image_is_the_declared_ufs_off_image()
    }

    /// The firmware tar is the declared one (its sha256 is the manifest's): what is pushed is what was packed and recorded.
    pub fn the_firmware_is_the_declared_tar(&self) -> impl FnOnce() -> Done + 'static {
        let u = self.clone();
        move || host::image_has_sha256(&u.s.firmware, &u.s.firmware_sha256)
    }

    pub fn the_stored_set_is_good(&self) -> impl FnOnce() -> Done + 'static {
        self.base.the_stored_set_is_good()
    }

    /// The boot itself, from memory; the init's window starts counting when it has been sent.
    pub fn boot_the_image(&self) -> impl FnOnce() -> Done + 'static {
        let u = self.clone();
        let boot = self.base.boot_the_image();
        move || {
            boot()?;
            u.booted.set(Some(Instant::now()));
            Ok(())
        }
    }

    pub fn the_gadget_is_up(&self) -> impl FnOnce() -> Done + 'static {
        self.base.the_gadget_is_up()
    }

    /// The rootfs tar is the declared one (its sha256 is the one `build/modem-mm-rootfs.sha256` recorded and device.toml names).
    pub fn the_rootfs_is_the_declared_tar(&self) -> impl FnOnce() -> Done + 'static {
        let u = self.clone();
        move || host::image_has_sha256(&u.s.rootfs, &u.s.rootfs_sha256)
    }

    /// The receiver is started on the phone, the tar is pushed to it, and the phone says it unpacked it; the receiver's log is kept (push.txt).
    pub fn the_firmware_is_pushed(&self) -> impl FnOnce() -> Done + 'static {
        let u = self.clone();
        move || {
            let mut sh = u.lab.shell_when_up()?;
            time_left_covers(
                u.elapsed()?,
                firmware_to_end_usual_s(size_of(&u.s.firmware)?, size_of(&u.s.rootfs)?),
            )?;
            host::image_has_sha256(&u.s.firmware, &u.s.firmware_sha256)?;
            u.push(
                &mut sh,
                &Push {
                    file: &u.s.firmware,
                    port: PUSH_PORT,
                    receiver: "firmware-recv",
                    log: FIRMWARE_LOG,
                    done: RECV_DONE,
                    says: push_says,
                    kept: "push.txt",
                },
            )
        }
    }

    /// The rootfs tar goes to `rootfs-recv` (port 9001) after `modem-up`, the same way; the step counts its own push and all after it (the rootfs, `mm-up`, the read, the ids). Kept as rootfs-push.txt.
    pub fn the_rootfs_is_pushed(&self) -> impl FnOnce() -> Done + 'static {
        let u = self.clone();
        move || {
            let mut sh = u.lab.shell_when_up()?;
            if let Err(late) = time_left_covers(u.elapsed()?, rootfs_tail_s(size_of(&u.s.rootfs)?))
            {
                return u.stops_with_the_last_read(&mut sh, late);
            }
            host::image_has_sha256(&u.s.rootfs, &u.s.rootfs_sha256)?;
            u.push(
                &mut sh,
                &Push {
                    file: &u.s.rootfs,
                    port: ROOTFS_PORT,
                    receiver: "rootfs-recv",
                    log: ROOTFS_LOG,
                    done: ROOTFS_DONE,
                    says: rootfs_says,
                    kept: "rootfs-push.txt",
                },
            )
        }
    }

    /// One push: the receiver is started on the phone, the file is sent to its port, the receiver's log is read until it says done or why not (within `RECEIVER_SAYS_S` of the push); the log is kept.
    fn push(&self, sh: &mut crate::phone::Shell, p: &Push) -> Done {
        sh.run(&format!("rm -f {}", p.log), Duration::from_secs(5))?;
        sh.background(&recv_command(p.receiver, p.log))?;
        let sent = push_file(
            &self.s.address,
            p.port,
            p.file,
            Duration::from_secs(CONNECT_WAIT_S),
        )?;
        let until = Instant::now() + Duration::from_secs(RECEIVER_SAYS_S);
        loop {
            let log = sh.run(&format!("cat {}", p.log), Duration::from_secs(10))?;
            let kept = format!("sent {sent} bytes\n{log}");
            match (p.says)(&log) {
                Some(Ok(())) => return self.lab.save(p.kept, &kept),
                Some(Err(e)) => {
                    self.lab.save(p.kept, &kept)?;
                    return Err(e);
                }
                None if Instant::now() >= until => {
                    self.lab.save(p.kept, &kept)?;
                    return Err(format!(
                        "the phone did not say `{}` within {RECEIVER_SAYS_S} s of the push; its log: {}",
                        p.done,
                        log.trim()
                    ));
                }
                None => std::thread::sleep(Duration::from_secs(2)),
            }
        }
    }

    /// `mm-up` runs once, after the rootfs is unpacked and `modem-up` has the modem running, and says dbus and ModemManager run; its words are kept (mm-up.txt). After a stop its output holds the daemons' logs and the last read is still taken (read.txt, daemon-logs.txt, verdict.txt); otherwise ModemManager's log is in the read that follows.
    pub fn the_modemmanager_is_started(&self) -> impl FnOnce() -> Done + 'static {
        let u = self.clone();
        move || {
            let mut sh = u.lab.shell_when_up()?;
            if let Err(late) = time_left_covers(u.elapsed()?, MM_UP_S + MMCLI_S + READ_S + IDS_S) {
                return u.stops_with_the_last_read(&mut sh, late);
            }
            let said = redact_ids(&sh.run("mm-up", Duration::from_secs(MM_UP_S))?); // its stop prints daemon logs, which may hold an IMEI
            u.lab.save("mm-up.txt", &said)?;
            match mm_says(&said) {
                Ok(()) => Ok(()),
                Err(stop) => u.stops_with_the_last_read(&mut sh, stop), // a timeout of mm-up itself keeps none
            }
        }
    }

    /// A step after the first read that cannot go on - the init's window no longer covers it, or its program said why not - still owes the run its last read:
    /// the modem is the run's question, ModemManager only its second half, and the logs would die with the way back. The read is taken as the last step would take it
    /// (waiting for the phone's 120 s when the window covers that); its own failure is said and never hides the stop, which is what comes back.
    fn stops_with_the_last_read(&self, sh: &mut crate::phone::Shell, stop: String) -> Done {
        if let Err(e) = self.keep_the_last_read(sh, 0) {
            println!("  the read after the stop was not kept: {e}");
        }
        Err(stop)
    }

    /// The last read: once the phone's uptime is 120 s, or at once when the init's window would not cover the wait, the read and the `after_s` seconds of the steps still to come
    /// (the sentence then says so). The read, the kernel log, the daemons' logs and the answer are kept (read.txt, modem-up-check.txt, dmesg.txt, daemon-logs.txt, verdict.txt).
    fn keep_the_last_read(&self, sh: &mut crate::phone::Shell, after_s: u64) -> Done {
        time_left_covers(self.elapsed()?, READ_S + after_s)?;
        let uptime = sh.run("cut -d' ' -f1 /proc/uptime", Duration::from_secs(5))?;
        let uptime: f64 = uptime
            .trim()
            .parse()
            .map_err(|_| format!("the phone's uptime is not a number: {}", uptime.trim()))?;
        let at = second_read_at(uptime, self.elapsed()?.as_secs(), READ_S + after_s);
        let wait = at.saturating_sub(uptime as u64);
        let (text, checked) = self.keep_the_read(
            sh,
            &second_read_commands(at),
            wait + READ_S + 10,
            &LAST_READ,
        )?;
        let mut said = format!(
            "{}; {}; {}; the mode check: {}",
            judge(&text)?.said(),
            daemons_say(&text),
            second_read_says(&text),
            check_line(&checked.unwrap_or_default(), MODE_TEST)
        );
        // the outcome of the sets, judged again with this read: a DOG_HB may come after them (the file is this run's: STALE)
        if let Ok(set) = std::fs::read_to_string(self.s.out.join("set-mode.txt")) {
            let outcome = modem_set::said(&set, Some(&text));
            self.lab.save("set-mode-outcome.txt", &outcome)?;
            said = format!("{said}; the set: {outcome}");
        }
        self.lab.save(
            "verdict.txt",
            &format!(
                "{said}; read at {} s of the init's {INIT_WINDOW_S} s",
                self.elapsed()?.as_secs()
            ),
        )?;
        println!("  {said}");
        Ok(())
    }

    /// ModemManager is asked what it lists (mmcli -L, and -m 0 for the modem it lists) in the chroot, after `mm-up` and before the read, so the read's daemon logs hold what ModemManager did about it. Kept as mmcli.txt, ids masked.
    /// Whatever it says, the step passes: what ModemManager lists is the finding (tests/health/base/modem-mm-starts.sh judges it).
    pub fn modemmanager_lists_the_modem(&self) -> impl FnOnce() -> Done + 'static {
        let u = self.clone();
        move || {
            let mut sh = u.lab.shell_when_up()?;
            if let Err(late) = time_left_covers(u.elapsed()?, MMCLI_S + READ_S + IDS_S) {
                return u.stops_with_the_last_read(&mut sh, late);
            }
            let text = redact_ids(&sh.run(
                &mmcli_command(MMCLI_ASK_COVERS_S),
                Duration::from_secs(MMCLI_S),
            )?);
            u.lab.save("mmcli.txt", &text)?;
            u.lab.save(
                "mmcli-check.txt",
                &u.health_check_of("modem-mm-starts.sh", "LPOCO_MM_READ", "mmcli.txt"),
            )?;
            println!("  {}", mmcli_says(&text));
            Ok(())
        }
    }

    /// The modem's state, read only, in the idle time before the last read waits for the phone's 120 s (decision 2026-12-23-walleye-modem-read-mode-and-chosen-radio; no mode set, no slot switch):
    /// its operating mode a first time (operating-mode-first.txt, judged by modem-up.sh's own test: operating-mode-first-check.txt), its bands, capabilities, SIM slots and system info
    /// (qmi-state.txt, private: the slots' answer holds the ICCID), and every file under the device tree's /chosen/radio as hex (chosen-radio.txt).
    /// Whatever they say, the step passes: the answers are the finding. When the init's window no longer covers it with the last read and the ids, nothing is asked and the step says so:
    /// the last read asks the mode itself.
    pub fn the_modem_state_is_read_and_kept(&self) -> impl FnOnce() -> Done + 'static {
        let u = self.clone();
        move || {
            let mut sh = u.lab.shell_when_up()?;
            if let Err(late) = time_left_covers(u.elapsed()?, STATE_S + READ_S + IDS_S) {
                println!("  not read: {late}; the last read still asks the mode");
                return Ok(());
            }
            // a question the phone never answers must not cost the run its last read and its ids: what was read is kept, the rest is said not read
            if let Err(stop) = u.keep_the_state_reads(&mut sh) {
                println!("  not read further: {stop}; the last read still asks the mode");
            }
            Ok(())
        }
    }

    /// The one write of the run (decision 2026-12-23-walleye-modem-mode-is-ours-to-set), after the state read and before the last read, in the same idle time: the operating mode set once to
    /// low-power and read, then once to online and read with the serving system and the signal. Each set is sent only when it, the last read and the ids still fit the init's window.
    /// The answers are kept whole and private (set-mode.txt: the serving system can hold the cell), the outcome (a) to (e) in set-mode-outcome.txt; the last read judges it again.
    /// Whatever the modem answers, the step passes: the answer is the finding. Nothing is set back: the way back's restart resets it.
    pub fn the_operating_mode_is_set_low_power_then_online(
        &self,
    ) -> impl FnOnce() -> Done + 'static {
        let u = self.clone();
        move || {
            let mut sh = u.lab.shell_when_up()?;
            let answers = set_the_mode(
                |line, bound_s| {
                    // what a line cut short had printed is kept: it may hold the modem's answer
                    let (lines, finished) = sh.run_partial(line, Duration::from_secs(bound_s))?;
                    Ok((lines.join("\n"), finished))
                },
                |needs_s| time_left_covers(u.elapsed()?, needs_s + READ_S + IDS_S),
            );
            let answers = redact_ids(&answers);
            keep_private(&u.s.out, "set-mode.txt", &answers)?;
            let outcome = modem_set::said(&answers, None);
            u.lab.save("set-mode-outcome.txt", &outcome)?;
            println!("  {outcome}");
            Ok(())
        }
    }

    /// After the sets, the SIM card is read, nothing written (item walleye-modem-card-reads-step; modem_card.rs): UIM Get Card Status - a card in or not, its application's state,
    /// whether PIN1 is asked and the tries left - kept private (card-status.txt, ids masked) with its named outcome (card-outcome.txt). With a card in that asks for no code the
    /// network is read a first time (network-first.txt, private: the serving system, the signal, the band, ModemManager's page). A PIN or PUK asked ends the reads here: nothing is
    /// entered, the outcome says the author is asked. Whatever the card says, the step passes: the answer is the finding. When the init's window no longer covers the read with
    /// the last read and the ids, nothing is asked and the step says so.
    pub fn the_card_is_read_and_the_network_when_one_is_in(
        &self,
    ) -> impl FnOnce() -> Done + 'static {
        let u = self.clone();
        move || {
            if u.card == sim_tray::Expect::NoCard {
                println!(
                    "  the card is not read: {}=none, the run expects no card",
                    sim_tray::choice::VARIABLE
                );
                return Ok(());
            }
            let mut sh = u.lab.shell_when_up()?;
            let bound_s = modem_card::CARD_S + STATE_ANSWER_S;
            if let Err(late) = time_left_covers(u.elapsed()?, bound_s + READ_S + IDS_S) {
                println!("  not known yet: the card is not read ({late})");
                return Ok(());
            }
            let text = redact_ids(&sh.run(
                &modem_card::card_command_on("/proc/uptime"),
                Duration::from_secs(bound_s),
            )?);
            keep_private(&u.s.out, "card-status.txt", &text)?;
            let card = Card::in_read(&text);
            u.lab.save("card-outcome.txt", &card.says())?;
            println!("  {} (kept in card-status.txt)", card.says());
            if card.network_is_read() {
                let elapsed_s = u.elapsed()?.as_secs();
                u.keep_a_network_read(
                    &mut sh,
                    "network-first.txt",
                    (0, 0),
                    (elapsed_s, READ_S + IDS_S),
                )?;
            }
            Ok(())
        }
    }

    /// After the last read, the network is read once more when the kept card status (this run's: STALE) says a card is in and asks for no code: a card that has just gone
    /// online needs time to find its network. The read waits for the phone's [`modem_card::LATER_READ_AT_S`] when the init's window covers the wait, the read and the ids,
    /// else it asks at once and says its own time (network-later.txt, private). With no such card nothing is asked.
    pub fn the_network_is_read_again_when_a_card_is_in(&self) -> impl FnOnce() -> Done + 'static {
        let u = self.clone();
        move || {
            let card = match std::fs::read_to_string(u.s.out.join("card-status.txt")) {
                Ok(kept) => Card::in_read(&kept),
                Err(_) => {
                    println!("  the network is not read again: this run kept no card status");
                    return Ok(());
                }
            };
            if !card.network_is_read() {
                println!("  the network is not read again: {}", card.says());
                return Ok(());
            }
            let mut sh = u.lab.shell_when_up()?;
            let uptime = sh.run("cut -d' ' -f1 /proc/uptime", Duration::from_secs(5))?;
            let uptime: f64 = uptime
                .trim()
                .parse()
                .map_err(|_| format!("the phone's uptime is not a number: {}", uptime.trim()))?;
            // the later of the two clocks, read once: the host's count started seconds after the phone's (run 46: 115 s against 120.7 s), and the init restarts by the phone's
            let mut elapsed_s = u.elapsed()?.as_secs().max(uptime.ceil() as u64);
            // a card whose application was not ready is asked again first: it may ask for its PIN by now, and nothing goes on past that
            let card_s = modem_card::CARD_S + STATE_ANSWER_S;
            if card.is_asked_again()
                && time_left_covers(Duration::from_secs(elapsed_s), card_s + IDS_S).is_ok()
            {
                let text = redact_ids(&sh.run(
                    &modem_card::card_command_on("/proc/uptime"),
                    Duration::from_secs(card_s),
                )?);
                keep_private(&u.s.out, "card-status-later.txt", &text)?;
                let again = Card::in_read(&text);
                u.lab.save(
                    "card-outcome.txt",
                    &format!("{}; asked again: {}", card.says(), again.says()),
                )?;
                println!(
                    "  the card asked again: {} (kept in card-status-later.txt)",
                    again.says()
                );
                if !again.network_is_read() {
                    return Ok(());
                }
                elapsed_s += card_s;
            }
            let needs_s = modem_card::NETWORK_S + STATE_ANSWER_S + IDS_S;
            let at_s = modem_card::later_read_at(uptime, elapsed_s, needs_s, INIT_WINDOW_S);
            let wait_s = at_s.saturating_sub(uptime as u64);
            u.keep_a_network_read(
                &mut sh,
                "network-later.txt",
                (at_s, wait_s),
                (elapsed_s, IDS_S),
            )
        }
    }

    /// One network read kept private as `kept`, ids masked: it waits on the phone for uptime `at_s` (0: none), which is `wait_s` seconds away, and is not asked - and says
    /// so - when the init's window, `elapsed_s` seconds in (the caller's one reading of the clock), does not cover the wait, the read and the `after_s` seconds of the steps still to come.
    fn keep_a_network_read(
        &self,
        sh: &mut crate::phone::Shell,
        kept: &str,
        (at_s, wait_s): (u64, u64),
        (elapsed_s, after_s): (u64, u64),
    ) -> Done {
        let bound_s = wait_s + modem_card::NETWORK_S + STATE_ANSWER_S;
        if let Err(late) = time_left_covers(Duration::from_secs(elapsed_s), bound_s + after_s) {
            println!("  not known yet: the network is not read ({late})");
            return Ok(());
        }
        let text = redact_ids(&sh.run(
            &modem_card::network_command_on("/proc/uptime", at_s),
            Duration::from_secs(bound_s),
        )?);
        keep_private(&self.s.out, kept, &text)?;
        println!("  {} (kept in {kept})", modem_card::network_says(&text));
        Ok(())
    }

    /// The run's first step: the SIM tray, read on stock Android over adb, nothing set (sim_tray.rs). An empty tray, or a read Android did not answer, stops the run here.
    pub fn the_sim_tray_holds_a_card(&self) -> impl FnOnce() -> Done + 'static {
        let u = self.clone();
        move || {
            let android = Android::new(u.s.clone(), u.lab.clone());
            if u.card == sim_tray::Expect::NotSaid {
                return Err(sim_tray::not_said()); // before the read: a run without the word asks the phone nothing
            }
            let read = android.adb(&sim_tray::ASK);
            let answer = sim_tray::goes_on_expecting(u.card, read);
            // kept whichever way it went; written anew by every run's first check, so it is not one of STALE (those are forgotten later, at the slot read)
            let line = answer.as_ref().unwrap_or_else(|why| why);
            u.lab.save(sim_tray::KEPT, &redact_ids(line))?;
            println!("  {} (kept in {})", answer?, sim_tray::KEPT);
            Ok(())
        }
    }

    /// Stock Android's radio state before the boot, read over adb, nothing set (stock_radio.rs); kept private as android-radio-before.txt.
    pub fn androids_radio_is_read_before(&self) -> impl FnOnce() -> Done + 'static {
        self.androids_radio_is_read("android-radio-before.txt")
    }

    /// The same read after the way back (android-radio-after.txt): what the restart left of the run's sets, seen from Android.
    pub fn androids_radio_is_read_again(&self) -> impl FnOnce() -> Done + 'static {
        self.androids_radio_is_read("android-radio-after.txt")
    }

    /// A read that fails is kept as its reason and the step passes: it is a reference, not the run's question.
    fn androids_radio_is_read(&self, kept: &'static str) -> impl FnOnce() -> Done + 'static {
        let u = self.clone();
        move || {
            let android = Android::new(u.s.clone(), u.lab.clone());
            let text = redact_ids(&stock_radio::read(|args| android.adb(args)));
            keep_private(&u.s.out, kept, &text)?;
            println!("  {} (kept in {kept})", stock_radio::says(&text));
            Ok(())
        }
    }

    /// The three reads of the state step, each bounded on the host by its phone-side bound and [`STATE_ANSWER_S`]; together at most [`STATE_S`]. The first that is not answered ends them.
    fn keep_the_state_reads(&self, sh: &mut crate::phone::Shell) -> Done {
        let within = |s: u64| Duration::from_secs(s + STATE_ANSWER_S);
        let mode = sh.run(&mode_command(), within(QMI_ASK_S + 1))?;
        self.lab
            .save("operating-mode-first.txt", &redact_ids(&mode))?;
        let checked = check_line(
            &self.health_check_of(
                "modem-up.sh",
                "LPOCO_MODEM_READ",
                "operating-mode-first.txt",
            ),
            MODE_TEST,
        );
        self.lab.save("operating-mode-first-check.txt", &checked)?;
        println!("  {checked}");
        let state = sh.run(
            &state_command(),
            within(STATE_ASKS.len() as u64 * (QMI_ASK_S + 1)),
        )?;
        println!("  {}", keep_the_state(&self.s.out, &state)?);
        let radio = sh.run(&chosen_radio_command(), within(CHOSEN_RADIO_S))?;
        self.lab.save("chosen-radio.txt", &radio)?;
        println!("  {}", chosen_radio_says(&radio));
        Ok(())
    }

    /// One read - its lines sent one after the other, each given `bound_s` seconds, their answers in order - kept in the run's folder under `kept`'s names:
    /// the read, the daemons' logs out of it and, for the last read, its check and the whole kernel log; the read's text comes back, with the check's text when one was run.
    fn keep_the_read(
        &self,
        sh: &mut crate::phone::Shell,
        commands: &[String],
        bound_s: u64,
        kept: &Kept,
    ) -> Result<(String, Option<String>), String> {
        let mut answers = Vec::new();
        for command in commands {
            answers.push(sh.run(command, Duration::from_secs(bound_s))?);
        }
        let text = answers.join("\n");
        self.lab.save(kept.read, &redact_ids(&text))?;
        let mut checked = None;
        if let Some((check, dmesg)) = kept.check_and_dmesg {
            let said = self.health_check();
            self.lab.save(check, &said)?;
            checked = Some(said);
            let log = sh.run("dmesg", Duration::from_secs(20))?;
            self.lab.save(dmesg, &redact_ids(&log))?;
        }
        let logs = section(&text, "logs")
            .map(|l| l.join("\n"))
            .unwrap_or_default();
        self.lab.save(kept.logs, &redact_ids(&logs))?;
        Ok((text, checked))
    }

    /// `modem-up` runs once and says the daemons run; its words are kept (modem-up.txt). The first read follows at once: it waits for the modem's up line itself.
    pub fn the_modem_is_started(&self) -> impl FnOnce() -> Done + 'static {
        let u = self.clone();
        move || {
            let mut sh = u.lab.shell_when_up()?;
            time_left_covers(u.elapsed()?, UP_S + FIRST_READ_S + READ_S + IDS_S)?;
            let said = sh.run("modem-up", Duration::from_secs(UP_S))?;
            u.lab.save("modem-up.txt", &said)?;
            up_says(&said)
        }
    }

    /// The first read (decision 2026-12-22-walleye-modem-fsg-oem-and-timed-logs): the phone waits for the kernel's up line, samples diag-router's state a second apart and reads inside 12 s of the up -
    /// before the dog of run 41 (16.04 s after it). Kept as read-first.txt, daemon-logs-first.txt and the sentence verdict-first.txt. Whatever it holds, the step passes: a late read is said in the sentence.
    pub fn the_modem_is_read_at_its_first_up(&self) -> impl FnOnce() -> Done + 'static {
        let u = self.clone();
        move || {
            let mut sh = u.lab.shell_when_up()?;
            time_left_covers(u.elapsed()?, FIRST_READ_S + READ_S + IDS_S)?;
            let (text, _) =
                u.keep_the_read(&mut sh, &first_read_commands(), FIRST_READ_S, &FIRST_READ)?;
            let said = first_read_says(&text);
            u.lab.save("verdict-first.txt", &said)?;
            println!("  {said}");
            Ok(())
        }
    }

    /// The second read, once the phone's uptime is 120 s (or at once, when the init's window would not cover the wait: the sentence then says so): the phone is read over telnet and judged;
    /// the read, the kernel log and the daemons' logs are kept, the answer too. Whatever the answer is, the step passes.
    pub fn the_modem_is_read(&self) -> impl FnOnce() -> Done + 'static {
        let u = self.clone();
        move || u.keep_the_last_read(&mut u.lab.shell_when_up()?, IDS_S)
    }

    /// The modem's DMS get-ids is asked over QRTR, read only; the answer holds the IMEI, so it is kept in qmi-ids.txt of the run's folder (~/lab-material, mode 700) and only its shape is printed.
    /// Whatever qmicli says, the step passes: the modem's answer is the finding (not known yet when the modem is down).
    pub fn the_ids_are_read_and_kept_private(&self) -> impl FnOnce() -> Done + 'static {
        let u = self.clone();
        move || {
            let mut sh = u.lab.shell_when_up()?;
            time_left_covers(u.elapsed()?, IDS_S)?;
            let text = sh.run(IDS_COMMAND, Duration::from_secs(IDS_S))?;
            println!("  {}", keep_the_ids(&u.s.out, &text)?);
            Ok(())
        }
    }

    /// tests/health/base/modem-up.sh run on the read just kept (read.txt), as the phone's suite would run it. Evidence only: its `fail` lines are kept
    /// in modem-up-check.txt and never end the run (the verdict and dmesg are still kept); a lib or a shell that is not there is said, never guessed.
    /// The suite's words (lab-tools health/suite/lib.sh) come from `LPOCO_HEALTH_LIB`, else the lab-tools clone's file.
    fn health_check(&self) -> String {
        self.health_check_of("modem-up.sh", "LPOCO_MODEM_READ", "read.txt")
    }

    /// The same for any check of tests/health/base: `check` run with the kept file `kept` in the environment variable `read_env`.
    fn health_check_of(&self, check: &str, read_env: &str, kept: &str) -> String {
        let lib = std::env::var("LPOCO_HEALTH_LIB").unwrap_or_else(|_| {
            format!(
                "{}/Projects/linux-phone-oco/lab-tools/health/suite/lib.sh",
                std::env::var("HOME").unwrap_or_default()
            )
        });
        health_text(
            &lib,
            &self.s.lab.join("tests/health/base").join(check),
            read_env,
            &self.s.out.join(kept),
        )
    }

    /// The way back, the last step of the run: the shared one, then the card, boot chain and flags a stop skipped are read and compared with before (run 3 stopped at mm-up and lost them; item walleye-modem-mm-up-no-system-flag). Only the watching parent runs it on a failure.
    pub fn way_back(&self) -> impl FnOnce() -> Done + 'static {
        self.base.shared().way_back_measured()
    }
}

/// What `sh CHECK` prints on the kept read, with the suite's words at `lib`; the reasons it could not run are the text, not an error.
fn health_text(
    lib: &str,
    check: &std::path::Path,
    read_env: &str,
    read: &std::path::Path,
) -> String {
    if !std::path::Path::new(lib).is_file() {
        return format!("not run: the suite's lib.sh is not at {lib} (set LPOCO_HEALTH_LIB)");
    }
    let mut c = std::process::Command::new("sh");
    c.arg(check)
        .env("LPOCO_HEALTH_LIB", lib)
        .env(read_env, read);
    match host::run(c) {
        Ok(said) if said.ok => said.text,
        Ok(said) => format!(
            "not run: {} exited with an error: {}",
            check.display(),
            said.text
        ),
        Err(e) => format!("not run: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modem_reads::read_command;
    use std::io::Read;
    use std::net::TcpListener;

    fn read(rproc: &str, dmesg: &str, qrtr: &str) -> String {
        format!("---remoteproc\n{rproc}\n---dmesg\n{dmesg}\n---logs\n== /tmp/rmtfs.log\n---qrtr\n{qrtr}\n---end")
    }

    /// kernel format strings (remoteproc_core.c 1935, 1308) filled with the device's name (qcom_q6v5_mss.c 2091); NOT captured from a phone.
    const SOURCE_UP: &str = "remoteproc remoteproc1: powering up 4080000.remoteproc\nremoteproc remoteproc1: remote processor 4080000.remoteproc is now up";

    #[test]
    fn the_modem_is_found_by_its_device_name_and_a_running_one_with_services_is_said_up() {
        let a = judge(&read(
            "4080000.remoteproc running\n5c00000.remoteproc offline",
            SOURCE_UP,
            "  Service Version Instance Node  Port\n       15       1        0    0     2",
        ))
        .unwrap();
        assert_eq!(a.mss, Some(State::Running));
        assert_eq!(
            a.others,
            [("5c00000.remoteproc".to_string(), State::Offline)]
        );
        assert_eq!(a.services, Ok(1));
        assert_eq!(
            a.said(),
            "remoteproc modem is running; the kernel says the modem processor is now up; no failure line; qrtr-lookup lists 1 service(s)"
        );
    }

    #[test]
    fn an_offline_modem_before_modem_up_is_an_answer_and_a_missing_one_names_the_ones_listed() {
        let a = judge(&read(
            "4080000.remoteproc offline",
            "",
            "qrtr-lookup: not found",
        ))
        .unwrap();
        assert_eq!(a.mss, Some(State::Offline));
        assert!(
            a.said().contains("does not say it started the modem"),
            "{}",
            a.said()
        );
        let a = judge(&read("slpi running", "", "")).unwrap();
        assert!(
            a.said()
                .starts_with("no remoteproc is named 4080000.remoteproc (the ones listed: slpi)"),
            "{}",
            a.said()
        );
    }

    #[test]
    fn a_modem_failure_line_is_kept() {
        let a = judge(&read(
            "4080000.remoteproc crashed",
            "remoteproc remoteproc1: powering up 4080000.remoteproc\nqcom-q6v5-mss 4080000.remoteproc: fatal error received: x",
            "",
        ))
        .unwrap();
        assert_eq!(a.mss, Some(State::Crashed));
        assert_eq!(a.log.failures.len(), 1);
        assert!(a.said().starts_with("remoteproc modem CRASHED; the kernel says it powered the modem up and never that it is up; 1 failure line(s)"));
    }

    #[test]
    fn the_slpi_judgement_is_unchanged_by_the_name_it_is_given() {
        assert_eq!(crate::slpi_boot::log_says(SOURCE_UP), Log::default());
        assert!(log_says_for(MSS_NAME, SOURCE_UP).up);
    }

    #[test]
    fn the_receiver_is_done_failed_or_not_yet() {
        // the scripts' own words: build/initramfs-modem/firmware-recv
        assert_eq!(
            push_says("firmware-recv: done, 31 files in /lib/firmware/qcom/msm8998/google/walleye"),
            Some(Ok(()))
        );
        assert_eq!(
            push_says("firmware-recv: tar failed"),
            Some(Err("firmware-recv: tar failed".into()))
        );
        assert_eq!(
            push_says("firmware-recv: nc failed"),
            Some(Err("firmware-recv: nc failed".into()))
        );
        assert_eq!(push_says(""), None);
    }

    #[test]
    fn modem_up_is_said_by_its_own_last_line_and_stops_say_why() {
        assert!(up_says(
            "modem-up: qrtr-ns, diag-router, tqftpserv and rmtfs run (logs in /tmp/*.log)"
        )
        .is_ok());
        let e = up_says(
            "modem-up: the pushed set does not match its SHA256SUMS (see /tmp/firmware-sums.log)",
        )
        .unwrap_err();
        assert!(e.contains("does not match its SHA256SUMS"), "{e}");
        assert!(up_says("").is_err());
    }

    /// The image's own script (build/initramfs-modem/modem-up, packed into the ramdisk as /bin/modem-up): the text every expectation below is read from.
    const MODEM_UP: &str = include_str!("../../../build/initramfs-modem/modem-up");
    /// The last line `modem-up` printed before diag-router was started (the script on main 231a6a5a; the kept runs' modem-up.txt hold the same words): a modem with no DIAG server on the AP.
    const UP_DONE_WITHOUT_DIAG: &str =
        "modem-up: qrtr-ns, tqftpserv and rmtfs run (logs in /tmp/*.log)";

    /// Item walleye-modem-diag-router-in-image: an image whose modem-up starts no diag-router is not taken as up (decision 2026-12-20-walleye-modem-diag-router-first).
    #[test]
    fn modem_up_without_diag_router_among_the_daemons_is_refused() {
        let e = up_says(UP_DONE_WITHOUT_DIAG).unwrap_err();
        assert!(e.contains("did not start the daemons"), "{e}");
    }

    /// The read asks after every daemon modem-up starts, and a daemon that ended after modem-up's own look is named.
    #[test]
    fn the_read_names_a_daemon_that_ended_after_modem_up() {
        assert!(
            read_command().contains(&format!("for p in {}; do if pidof $p", DAEMONS.join(" "))),
            "the read's daemons part goes over DAEMONS"
        );
        let read = "---logs\n== /tmp/diag-router.log\n---daemons\nqrtr-ns runs\ndiag-router gone\ntqftpserv runs\nrmtfs runs\n---qrtr\n---end";
        assert_eq!(daemons_gone_in(read).unwrap(), ["diag-router"]);
        assert!(daemons_say(read).contains("no longer running at the read: diag-router"));
        assert!(daemons_gone_in("---qrtr\n---end").is_err());
        assert!(daemons_say("---qrtr\n---end").starts_with("not known yet"));
    }

    /// The script says the words the step waits for, as its last line, and checks the daemons it names there.
    #[test]
    fn the_scripts_last_line_is_the_done_words_and_names_every_daemon_it_starts() {
        let last = MODEM_UP.lines().last().unwrap();
        assert!(last.starts_with(&format!("echo \"{UP_DONE}")), "{last}");
        assert_eq!(daemons_started_by(MODEM_UP), DAEMONS);
        for d in DAEMONS {
            assert!(UP_DONE.contains(d), "{UP_DONE} does not name {d}");
        }
        let lists = format!("for p in {}; do", DAEMONS.join(" "));
        assert_eq!(
            MODEM_UP.lines().filter(|l| *l == lists).count(),
            2,
            "the already-runs guard and the runs check both go over {DAEMONS:?}"
        );
    }

    /// diag-router publishes QRTR service 4097 (linux-msm/diag router/peripheral-qrtr.c at 29277ef: qrtr_publish on DIAG_SERVICE_ID), so it comes after the name service; and before rmtfs, whose -s starts the remoteproc (research modem-dog-hb-needs-diag).
    /// tqftpserv serves /readwrite from /tmp/tqftpserv (research walleye-modem-tqftpserv-serves), so the empty ota_firewall/ruleset is made before it starts.
    #[test]
    fn the_script_starts_diag_router_after_the_name_service_and_before_the_remoteproc() {
        let started = daemons_started_by(MODEM_UP);
        let at = |name: &str| {
            started
                .iter()
                .position(|d| *d == name)
                .unwrap_or_else(|| panic!("modem-up does not start {name}"))
        };
        assert!(at("qrtr-ns") < at("diag-router"));
        assert!(at("diag-router") < at("rmtfs"));
        let line = |starts: &str| {
            MODEM_UP
                .lines()
                .position(|l| l.starts_with(starts))
                .unwrap_or_else(|| panic!("no line starts with {starts}"))
        };
        assert!(
            MODEM_UP
                .lines()
                .any(|l| l == "setsid diag-router 2>&1 | setsid awk -f /bin/log-timed.awk > /tmp/diag-router.log &"),
            "diag-router's words go to /tmp/diag-router.log, which the read's ---logs part prints"
        );
        // every daemon's words pass the timer on their way to its log (decision 2026-12-22-walleye-modem-fsg-oem-and-timed-logs)
        for d in DAEMONS {
            assert!(
                MODEM_UP
                    .lines()
                    .any(|l| l.starts_with(&format!("setsid {d}"))
                        && l.ends_with(&format!(
                            " 2>&1 | setsid awk -f /bin/log-timed.awk > /tmp/{d}.log &"
                        ))),
                "{d}'s lines are not timed"
            );
        }
        // rmtfs is started read-only on the ramdisk's copies: tools/walleye-rmtfs-fsg-oem reads that a write stays in memory with that flag, not that modem-up passes it
        assert!(
            MODEM_UP
                .lines()
                .any(|l| l.starts_with("setsid rmtfs -r -s -v -o /rmtfs ")),
            "rmtfs is not started with -r on /rmtfs"
        );
        let ruleset = line(
            "{ mkdir -p /tmp/tqftpserv/ota_firewall && : > /tmp/tqftpserv/ota_firewall/ruleset; } || {",
        );
        assert!(ruleset < line("setsid tqftpserv"));
    }

    #[test]
    fn a_script_with_a_daemon_left_out_is_seen() {
        let without: String = MODEM_UP
            .lines()
            .filter(|l| !l.starts_with("setsid diag-router"))
            .map(|l| format!("{l}\n"))
            .collect();
        assert_eq!(
            daemons_started_by(&without),
            ["qrtr-ns", "tqftpserv", "rmtfs"]
        );
    }

    #[test]
    fn the_health_check_text_says_what_it_could_not_run_and_keeps_fail_lines() {
        let d = std::env::temp_dir().join(format!("wt-modem-hc-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let (lib, check, read) = (d.join("lib.sh"), d.join("check.sh"), d.join("read.txt"));
        std::fs::write(
            &check,
            "echo \"fail modem-remoteproc-running modem-data via $LPOCO_MODEM_READ\"\n",
        )
        .unwrap();
        let missing = health_text("/nonexistent/lib.sh", &check, "LPOCO_MODEM_READ", &read);
        assert!(
            missing.starts_with("not run: the suite's lib.sh is not at /nonexistent/lib.sh"),
            "{missing}"
        );
        std::fs::write(&lib, "").unwrap();
        let said = health_text(lib.to_str().unwrap(), &check, "LPOCO_MODEM_READ", &read);
        assert_eq!(
            said,
            format!(
                "fail modem-remoteproc-running modem-data via {}",
                read.display()
            )
        );
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// The ids read's words are libqmi's own (qmicli-dms.c line 643 `Device IDs retrieved:`; qmicli prints `error: ...` on a failure) - NOT captured from a phone yet: the first real run is the capture.
    /// Whatever the text, the sentence says no value from it.
    #[test]
    fn the_ids_read_is_said_without_its_values() {
        let up = "[qrtr://0] Device IDs retrieved:\n\t      ESN: 'unknown'\n\t     IMEI: '000000000000000'\n\t     MEID: 'unknown'";
        let said = ids_say(up);
        assert!(
            said.starts_with("qmicli answered the DMS get-ids (4 lines"),
            "{said}"
        );
        assert!(!said.contains("000000000000000"));
        assert!(ids_say(
            "error: couldn't create client for the 'dms' service: Timeout was reached"
        )
        .starts_with("qmicli said an error"));
        assert!(ids_say("").starts_with("qmicli did not answer (0 lines"));
        assert!(ids_say("timeout: killed").starts_with("qmicli did not answer"));
    }

    /// The answer reaches one file only (mode 600 in a folder of mode 700), the printed sentence holds no value, and a second run replaces it.
    #[test]
    fn the_ids_are_kept_in_one_private_file_and_never_in_the_sentence() {
        use std::os::unix::fs::PermissionsExt;
        let d = std::env::temp_dir().join(format!("wt-ids-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let imei = "[qrtr://0] Device IDs retrieved:\n\t     IMEI: '000000000000000'";
        let said = keep_the_ids(&d, imei).unwrap();
        assert!(!said.contains("000000000000000"), "{said}");
        let file = d.join("qmi-ids.txt");
        assert_eq!(std::fs::read_to_string(&file).unwrap(), format!("{imei}\n"));
        assert_eq!(
            std::fs::metadata(&file).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(
            std::fs::metadata(&d).unwrap().permissions().mode() & 0o777,
            0o700
        );
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 1);
        keep_the_ids(&d, "error: x").unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "error: x\n");
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// The state's answer (the slots' holds an ICCID: a made-up one of 19 nines here, no card's) reaches one private file only, and the sentence says shapes, never a value.
    #[test]
    fn the_state_is_kept_in_one_private_file_and_said_by_its_shape() {
        use std::os::unix::fs::PermissionsExt;
        let d = std::env::temp_dir().join(format!("wt-state-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let state = "---band-capabilities\n---capabilities\nKilled\n---slot-status\n\tICCID: 9999999999999999999\n---system-info\nerror: x\n---end";
        let said = keep_the_state(&d, state).unwrap();
        assert_eq!(
            said,
            "band-capabilities: printed nothing; capabilities: cut at 3 s, no answer; slot-status: answered, 1 line(s); system-info: qmicli said an error (kept in qmi-state.txt, not shown)"
        );
        let file = d.join("qmi-state.txt");
        assert_eq!(
            std::fs::read_to_string(&file).unwrap(),
            format!("{state}\n")
        );
        assert_eq!(
            std::fs::metadata(&file).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 1);
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// The state read's bound follows its questions, and it fits where run 42 stood when ModemManager had listed the modem: the last read still waits for the phone's 120 s after it.
    #[test]
    fn the_state_read_fits_before_the_last_read() {
        assert_eq!(STATE_S, 5 * 4 + 4 + 3 * 2);
        // the latest start the step's own guard accepts leaves the last read and the ids their bounds
        let latest = INIT_WINDOW_S - (STATE_S + READ_S + IDS_S);
        assert!(time_left_covers(Duration::from_secs(latest), STATE_S + READ_S + IDS_S).is_ok());
        assert!(
            time_left_covers(Duration::from_secs(latest + 1), STATE_S + READ_S + IDS_S).is_err()
        );
        // started at that latest moment and taking every second of its bound, the step ends with the last read (taken at once) and the ids still inside the window
        assert!(time_left_covers(Duration::from_secs(latest + STATE_S), READ_S + IDS_S).is_ok());
        // run 42 (verdict.txt: the last read at 116 s of the init's 180 s began at 121.00 s of uptime, so the host's count runs 5 s behind the phone's; its mmcli ask began at 49 s of uptime, mmcli.txt):
        // a state read that starts when the mmcli ask's 45 s are over (94 s of uptime, 89 s on the host's count) and takes its whole bound still leaves the wait for 120 s inside the window
        let (host_s, behind_s) = (89 + STATE_S, 5);
        assert_eq!(
            second_read_at((host_s + behind_s) as f64, host_s, READ_S + IDS_S),
            crate::modem_reads::SECOND_READ_AT_S
        );
    }

    /// Run 45 (the files' own times in modem-boot-20261223-072408: chosen-radio.txt 07:26:16, read.txt 07:26:52, the last read "at 115 s of the init's 180 s"): the state read ended 79 s in.
    /// Sets that take every second of their bound from there still leave the last read and the ids inside the window.
    #[test]
    fn both_sets_fit_after_the_state_read_of_run_45() {
        use crate::modem_set::{LOW_POWER_S, ONLINE_S};
        let start = 79;
        let after = READ_S + IDS_S;
        assert!(time_left_covers(Duration::from_secs(start), LOW_POWER_S + after).is_ok());
        assert!(
            time_left_covers(Duration::from_secs(start + LOW_POWER_S), ONLINE_S + after).is_ok()
        );
        assert!(
            time_left_covers(Duration::from_secs(start + LOW_POWER_S + ONLINE_S), after).is_ok()
        );
    }

    /// Run 3 stopped at mm-up and the card, boot chain and flags were not read after: the modem boot's way back is the measuring one, read from its source.
    #[test]
    fn the_modem_boot_ends_in_the_way_back_that_measures() {
        let src =
            std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/modem_boot.rs"))
                .unwrap();
        let way_back = src
            .split("pub fn way_back(&self)")
            .nth(1)
            .unwrap()
            .split("\n    }\n")
            .next()
            .unwrap();
        assert!(way_back.contains("way_back_measured()"), "{way_back}");
        assert!(!way_back.contains("rehearsal_way_back"), "{way_back}");
    }

    /// `-d` takes the QRTR URI and `-p` is the proxy flag (libqmi qmicli.c lines 79-104): the command must name the device with -d, and ask nothing but get-ids.
    /// A stop of mm-up prints daemon logs; an IMEI in them is masked before the answer and the kept file are made.
    #[test]
    fn a_stop_with_an_imei_in_a_log_says_it_masked() {
        let text = "mm-up: ModemManager is not running (see /tmp/ModemManager.log)\n== ModemManager.log\nimei 356938035643809";
        let e = mm_says(&redact_ids(text)).unwrap_err();
        assert!(
            e.contains("ModemManager is not running") && !e.contains("356938035643809"),
            "{e}"
        );
    }

    #[test]
    fn the_ids_command_names_the_qrtr_node_with_d_and_asks_only_get_ids() {
        assert!(IDS_COMMAND.contains(" -d qrtr://0 ") && !IDS_COMMAND.contains(" -p "));
        assert_eq!(IDS_COMMAND.matches("--dms-").count(), 1);
        assert!(
            IDS_COMMAND.contains("--dms-get-ids")
                && !IDS_COMMAND.contains("--nas-")
                && !IDS_COMMAND.contains("--wds-")
        );
        assert!(IDS_COMMAND.starts_with(&format!("timeout -k {IDS_KILL_S} {IDS_TIMEOUT_S} ")));
        const { assert!(IDS_S > IDS_TIMEOUT_S + IDS_KILL_S) };
    }

    /// A 15-digit IMEI in a daemon log is masked, shorter and longer numbers (a timestamp, a byte count) are kept.
    #[test]
    fn the_kept_reads_mask_an_imei_and_keep_other_numbers() {
        let said = redact_ids("IMEI: '000000000000000' at 1795785213 in 61501440 bytes");
        assert_eq!(said, "IMEI: '<id masked>' at 1795785213 in 61501440 bytes");
    }

    /// The real entry runs the steps in the order the phone needs: the firmware, modem-up, the rootfs, mm-up (which needs qrtr-ns from modem-up and the rootfs), then the read and the ids.
    #[test]
    fn the_entry_runs_the_pushes_and_starts_in_order() {
        let real = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../procedures/modem-boot-on-the-pixel-2.rs"
        ))
        .unwrap();
        let at = |s: &str| real.find(s).unwrap_or_else(|| panic!("{s}"));
        // the tray is read before any other step: an empty one stops the run with nothing asked of the phone but that read
        let first = real
            .lines()
            .find(|l| {
                let l = l.trim_start();
                l.starts_with("check_from(") || l.starts_with("step(")
            })
            .expect("the entry has steps");
        assert!(first.contains("b.the_sim_tray_holds_a_card()"), "{first}");
        // the run's word on the card is resolved before that first step and given to the steps
        assert!(
            at("sim_tray::choice::from_process_env()") < at(".expecting(card)")
                && at(".expecting(card)") < at(first),
            "the entry resolves WALLEYE_MODEM_CARD before its first step"
        );
        let order = [
            "b.the_sim_tray_holds_a_card",
            "root.battery_is_good",
            "b.the_slot_is_read_by_adb",
            "b.androids_radio_is_read_before",
            "root.phone_is_in_fastboot",
            "b.boot_the_image",
            "b.the_firmware_is_pushed",
            "b.the_modem_is_started",
            "b.the_modem_is_read_at_its_first_up",
            "b.the_rootfs_is_pushed",
            "b.the_modemmanager_is_started",
            "b.modemmanager_lists_the_modem",
            "b.the_modem_state_is_read_and_kept",
            "b.the_operating_mode_is_set_low_power_then_online",
            "b.the_card_is_read_and_the_network_when_one_is_in",
            "b.the_modem_is_read()",
            "b.the_network_is_read_again_when_a_card_is_in",
            "b.the_ids_are_read_and_kept_private",
            "root.android_is_back",
            "b.androids_radio_is_read_again",
        ];
        // nothing stands between modem-up and the first read: its 12 s count from the modem's up, which follows modem-up by seconds
        let between =
            &real[at("b.the_modem_is_started")..at("b.the_modem_is_read_at_its_first_up")];
        assert_eq!(between.lines().count(), 2, "{between}");
        for w in order.windows(2) {
            assert!(at(w[0]) < at(w[1]), "{} before {}", w[0], w[1]);
        }
    }

    /// Every file a step saves is in STALE (read from this file's own text), so a run never keeps an earlier run's answer.
    #[test]
    fn every_file_the_steps_save_is_forgotten_at_the_start() {
        let text =
            std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/modem_boot.rs"))
                .unwrap();
        for name in [
            "read-first.txt",
            "daemon-logs-first.txt",
            "verdict-first.txt",
            "push.txt",
            "modem-up.txt",
            "modem-up-check.txt",
            "read.txt",
            "dmesg.txt",
            "daemon-logs.txt",
            "verdict.txt",
            "rootfs-push.txt",
            "mm-up.txt",
            "qmi-ids.txt",
            "mmcli.txt",
            "mmcli-check.txt",
            "operating-mode-first.txt",
            "operating-mode-first-check.txt",
            "qmi-state.txt",
            "chosen-radio.txt",
            "set-mode.txt",
            "set-mode-outcome.txt",
            "card-status.txt",
            "card-status-later.txt",
            "card-outcome.txt",
            "network-first.txt",
            "network-later.txt",
            "android-radio-before.txt",
            "android-radio-after.txt",
        ] {
            assert!(
                text.matches(&format!("\"{name}\"")).count() >= 3,
                "{name} is not named in STALE, a step and this test"
            );
            assert!(STALE.contains(&name), "{name}");
        }
    }

    /// A push into a listener that never reads ends by its write timeout instead of hanging the run.
    #[test]
    fn a_stalled_receiver_ends_the_push() {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let dir = std::env::temp_dir().join(format!("wt-stall-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("big");
        std::fs::File::create(&file)
            .unwrap()
            .set_len(128 << 20)
            .unwrap(); // sparse: no RAM
        let t = std::time::Instant::now();
        let e = push_file("127.0.0.1", port, &file, Duration::from_secs(2)).unwrap_err();
        assert!(e.contains("pushing"), "{e}");
        assert!(t.elapsed() < Duration::from_secs(40));
        drop(l);
    }

    #[test]
    fn the_guards_never_ask_more_after_than_before() {}

    /// A run told `none` reads no card: its card step passes with no phone to ask, where a run told `required` fails for want of one.
    #[test]
    fn a_run_told_none_reads_no_card() {
        let mut s = Settings::stand_in(crate::settings::Try::ModemBoot);
        s.address = "127.0.0.1".into();
        s.port = crate::phone::fake::closed();
        s.device_wait = 0;
        s.out = std::env::temp_dir().join(format!("wt-nocard-{}", std::process::id()));
        let of = |card| ModemBoot::new(s.clone()).expecting(card);
        assert_eq!(
            of(sim_tray::Expect::NoCard).the_card_is_read_and_the_network_when_one_is_in()(),
            Ok(())
        );
        assert!(
            of(sim_tray::Expect::Card).the_card_is_read_and_the_network_when_one_is_in()().is_err()
        );
    }

    /// The tray step against a stand-in adb that prints the phone's own ABSENT (the sim_tray fixture) and counts its calls: told `none` it goes on, told `required` it
    /// stops, and both keep their line in sim-tray.txt; told nothing it stops without asking adb.
    #[test]
    fn the_tray_step_keeps_its_line_and_a_run_without_the_word_asks_nothing() {
        let d = std::env::temp_dir().join(format!("wt-tray-step-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("device.toml"), "[connection]\nserial = \"SER1\"\n").unwrap();
        let adb = d.join("adb");
        crate::fixture::executable(
            &adb,
            &format!(
                "#!/bin/sh\necho x >> {d}/asked\ncat {fixtures}/stock-getprop-gsm-sim-state-20261223.txt\n",
                d = d.display(),
                fixtures = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures")
            ),
        );
        let mut s = Settings::stand_in(crate::settings::Try::ModemBoot);
        s.lab = d.clone();
        s.adb = adb.to_string_lossy().into_owned();
        s.out = d.join("out");
        let of = |card| ModemBoot::new(s.clone()).expecting(card);
        let kept = || std::fs::read_to_string(s.out.join(sim_tray::KEPT)).unwrap_or_default();
        let asked = || {
            std::fs::read_to_string(d.join("asked"))
                .unwrap_or_default()
                .lines()
                .count()
        };

        let why = of(sim_tray::Expect::NotSaid).the_sim_tray_holds_a_card()().unwrap_err();
        assert!(why.contains("WALLEYE_MODEM_CARD=none"), "{why}");
        assert_eq!(asked(), 0, "a run without the word asks the phone nothing");

        assert_eq!(
            of(sim_tray::Expect::NoCard).the_sim_tray_holds_a_card()(),
            Ok(())
        );
        assert!(
            kept().contains("ABSENT") && kept().contains("no card is expected"),
            "{}",
            kept()
        );

        let why = of(sim_tray::Expect::Card).the_sim_tray_holds_a_card()().unwrap_err();
        assert!(why.contains("the SIM tray is empty"), "{why}");
        assert!(kept().contains("the SIM tray is empty"), "{}", kept());
        assert_eq!(asked(), 2);
        std::fs::remove_dir_all(d).ok();
    }

    #[test]
    fn the_init_window_refuses_a_step_that_would_not_fit() {
        assert!(time_left_covers(Duration::from_secs(60), 100).is_ok());
        let e = time_left_covers(Duration::from_secs(100), 100).unwrap_err();
        assert!(e.contains("100 s of the init's 180 s are gone"), "{e}");
        assert!(time_left_covers(Duration::from_secs(500), 1).is_err());
    }

    #[test]
    fn the_read_command_has_the_marks_the_judge_reads() {
        let read = read_command();
        for part in ["diag-router", "remoteproc", "dmesg", "logs", "qrtr", "end"] {
            assert!(read.contains(&format!("echo ---{part}")), "{part}");
        }
        assert!(read.contains("[ -e $d/name ] || continue"));
        assert!(read.contains("qrtr-lookup") && read.contains("/tmp/*.log"));
    }

    /// The receiver the push talks to is the one the image holds: port and words are the script's.
    #[test]
    fn the_push_names_what_the_images_receiver_script_says() {
        let script = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../build/initramfs-modem/firmware-recv"
        ))
        .unwrap();
        assert!(script.contains(&format!("nc -l -p {PUSH_PORT}")));
        assert!(script.contains(RECV_DONE));
        let up = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../build/initramfs-modem/modem-up"
        ))
        .unwrap();
        assert!(up.contains(UP_DONE));
        assert!(up.contains("sha256sum -c SHA256SUMS"));
    }

    /// The lines a script of the image prints: every `echo "PREFIX: ..."` of its text, quotes and trailing `; exit` cut (the script's own words, never typed here).
    fn script_says(script: &str, prefix: &str) -> Vec<String> {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../build/initramfs-modem/");
        std::fs::read_to_string(format!("{dir}{script}"))
            .unwrap()
            .split("echo \"")
            .skip(1)
            .filter_map(|rest| rest.split('"').next())
            .filter(|w| w.starts_with(prefix))
            .map(|w| w.to_string())
            .collect()
    }

    /// Every word `rootfs-recv` can print (build/initramfs-modem/rootfs-recv): only its `done` is an answer of success, every other line of it ends the push with that line.
    #[test]
    fn rootfs_says_what_the_receivers_own_words_say() {
        let words = script_says("rootfs-recv", "rootfs-recv:");
        assert!(words.len() >= 6, "{words:?}");
        for w in &words {
            let said = rootfs_says(w);
            if w.starts_with(ROOTFS_DONE) {
                assert_eq!(said, Some(Ok(())), "{w}");
            } else {
                assert_eq!(said, Some(Err(w.clone())), "{w}");
            }
        }
        assert_eq!(rootfs_says(""), None);
        assert_eq!(rootfs_says("some other noise"), None);
    }

    /// Every word `mm-up` can print (build/initramfs-modem/mm-up): only its `dbus and ModemManager run` ends well; the others are why it stopped.
    #[test]
    fn mm_says_what_mm_ups_own_words_say() {
        let words = script_says("mm-up", "mm-up:");
        assert!(words.len() >= 6, "{words:?}");
        for w in &words {
            let said = mm_says(w);
            if w.starts_with(MM_DONE) {
                assert!(said.is_ok(), "{w}");
            } else {
                let e = said.unwrap_err();
                assert!(e.contains(w.as_str()), "{e}");
            }
        }
        assert!(mm_says("").is_err());
    }

    /// The port, the done words and the command the lab uses are the receiver's and mm-up's own.
    #[test]
    fn the_rootfs_push_names_what_the_images_scripts_say() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../build/initramfs-modem/");
        let recv = std::fs::read_to_string(format!("{dir}rootfs-recv")).unwrap();
        assert!(recv.contains(&format!("MM_PORT:-{ROOTFS_PORT}")));
        assert!(recv.contains(ROOTFS_DONE));
        assert_eq!(
            recv_command("rootfs-recv", ROOTFS_LOG),
            "rootfs-recv > /tmp/rootfs-recv.log 2>&1"
        );
        let up = std::fs::read_to_string(format!("{dir}mm-up")).unwrap();
        assert!(up.contains(MM_DONE));
        assert!(up.contains("run modem-up first"));
    }

    /// The rootfs tar's sha256 in device.toml (both tables) is the one `build/modem-mm-rootfs.sha256` recorded when the tar was built.
    #[test]
    fn the_declared_rootfs_sha256_is_the_one_the_build_recorded() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../");
        let built = std::fs::read_to_string(format!("{root}build/modem-mm-rootfs.sha256")).unwrap();
        let (sha, name) = built.split_once("  ").unwrap();
        assert_eq!(name.trim(), "modem-mm-rootfs.tar");
        let toml = std::fs::read_to_string(format!("{root}device.toml")).unwrap();
        for table in [
            "[procedures.modem-boot-on-the-pixel-2]",
            "[procedures.rehearse-modem-boot-on-the-pixel-2]",
        ] {
            let body = toml
                .split(table)
                .nth(1)
                .unwrap()
                .split("\n[")
                .next()
                .unwrap();
            assert!(
                body.contains(&format!("rootfs_sha256 = \"{sha}\"")),
                "{table}"
            );
            assert!(
                body.contains("rootfs = \"images-modem/modem-mm-rootfs.tar\""),
                "{table}"
            );
        }
    }

    /// The sizes the guards count: the firmware tar's (device.toml, [procedures.modem-boot-on-the-pixel-2] comment) and the rootfs tar's as nix built it (`stat` of the tar whose sha256 is build/modem-mm-rootfs.sha256).
    const FIRMWARE_BYTES: u64 = 61_501_440;
    const ROOTFS_BYTES: u64 = 194_375_680;

    /// The rootfs step counts its own push (from its size) and all after it, and fits the window after the firmware and modem-up (about 25 s counted by the last real run); a later boot is refused.
    #[test]
    fn the_rootfs_guards_count_the_push_and_everything_after_it() {
        assert_eq!(push_s(ROOTFS_BYTES), 81);
        let tail = rootfs_tail_s(ROOTFS_BYTES);
        assert_eq!(
            tail,
            81 + MM_UP_USUAL_S + MMCLI_USUAL_S + ROOTFS_READ_USUAL_S
        );
        assert!(time_left_covers(Duration::from_secs(25), tail).is_ok());
        assert!(time_left_covers(Duration::from_secs(90), tail).is_err());
    }

    /// The firmware step refuses a boot too late for the firmware push plus the rootfs push (the rootfs counted from its size and the stated throughput), and passes one in time.
    #[test]
    fn the_firmware_guard_counts_the_rootfs_push_too() {
        let need = firmware_to_end_usual_s(FIRMWARE_BYTES, ROOTFS_BYTES);
        assert_eq!(
            need,
            26 + AFTER_FIRMWARE_USUAL_S + 81 + MM_UP_USUAL_S + MMCLI_USUAL_S + ROOTFS_READ_USUAL_S
        );
        assert!(need < INIT_WINDOW_S, "{need} s must fit the window");
        let late = Duration::from_secs(INIT_WINDOW_S - need + 1);
        let e = time_left_covers(late, need).unwrap_err();
        assert!(e.contains("the step needs"), "{e}");
        assert!(time_left_covers(Duration::from_secs(INIT_WINDOW_S - need), need).is_ok());
        // the rootfs counted: without it the same boot would pass the firmware-only need
        let late_for_rootfs = Duration::from_secs(INIT_WINDOW_S - need + 1);
        assert!(time_left_covers(
            late_for_rootfs,
            push_s(FIRMWARE_BYTES) + AFTER_FIRMWARE_USUAL_S
        )
        .is_ok());
    }

    /// The two guards agree: the latest boot the firmware guard accepts, after the firmware push and the daemons' read, is still accepted by the rootfs guard.
    #[test]
    fn a_boot_the_firmware_guard_accepts_the_rootfs_guard_accepts_after_it() {
        let need = firmware_to_end_usual_s(FIRMWARE_BYTES, ROOTFS_BYTES);
        let latest = INIT_WINDOW_S - need;
        assert!(time_left_covers(Duration::from_secs(latest), need).is_ok());
        let at_rootfs = latest + push_s(FIRMWARE_BYTES) + AFTER_FIRMWARE_USUAL_S;
        assert!(
            time_left_covers(Duration::from_secs(at_rootfs), rootfs_tail_s(ROOTFS_BYTES)).is_ok()
        );
    }

    /// A rootfs twice the size needs more time: the guard follows the file, not a constant.
    #[test]
    fn the_guard_follows_the_rootfs_size() {
        assert!(rootfs_tail_s(2 * ROOTFS_BYTES) > rootfs_tail_s(ROOTFS_BYTES) + 80);
        assert!(
            firmware_to_end_usual_s(FIRMWARE_BYTES, 2 * ROOTFS_BYTES) >= INIT_WINDOW_S,
            "twice the rootfs no longer fits the window: the guard refuses it"
        );
    }

    /// The push sends every byte and closes the write side (the phone's `nc -l` ends on that), tried against a listener of our own on the loopback.
    #[test]
    fn the_push_sends_every_byte_and_ends_the_stream() {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let dir = std::env::temp_dir().join(format!("wt-push-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("fw.tar");
        let bytes: Vec<u8> = (0..200_000u32).map(|i| (i % 251) as u8).collect();
        std::fs::write(&file, &bytes).unwrap();
        let t = std::thread::spawn(move || {
            let (mut c, _) = l.accept().unwrap();
            let mut got = Vec::new();
            c.read_to_end(&mut got).unwrap(); // returns only if the sender closed its side
            got
        });
        let n = push_file("127.0.0.1", port, &file, Duration::from_secs(5)).unwrap();
        assert_eq!(n, bytes.len() as u64);
        assert_eq!(t.join().unwrap(), bytes);
    }

    #[test]
    fn a_receiver_that_never_listens_is_named_after_the_wait() {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        drop(l);
        let e = push_file(
            "127.0.0.1",
            port,
            std::path::Path::new("/nonexistent"),
            Duration::from_millis(600),
        )
        .unwrap_err();
        assert!(e.contains("did not answer within"), "{e}");
    }

    /// Read from the entry files themselves: the real run boots, pushes and reads; the rehearsal does none of them; neither reads a go; both end in the shared way back.
    #[test]
    fn the_entries_boot_push_and_read_only_in_the_real_run() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../procedures/");
        let real = std::fs::read_to_string(format!("{dir}modem-boot-on-the-pixel-2.rs")).unwrap();
        let rehearsal =
            std::fs::read_to_string(format!("{dir}rehearse-modem-boot-on-the-pixel-2.rs")).unwrap();
        for step in [
            "boot_the_image",
            "the_firmware_is_pushed",
            "the_modem_is_started",
            "the_modem_is_read_at_its_first_up",
            "the_rootfs_is_pushed",
            "the_modemmanager_is_started",
            "the_modem_state_is_read_and_kept",
            "the_operating_mode_is_set_low_power_then_online",
            "the_card_is_read_and_the_network_when_one_is_in",
            "the_network_is_read_again_when_a_card_is_in",
            "the_modem_is_read()",
            "the_ids_are_read_and_kept_private",
        ] {
            assert!(real.contains(step), "{step}");
            assert!(!rehearsal.contains(step), "{step}");
        }
        for text in [&real, &rehearsal] {
            for banned in ["author_has_said_go", "set_active", "the_guard_holds"] {
                assert!(!text.contains(banned), "{banned}");
            }
            assert!(text.contains("b.way_back()"));
            assert!(text.contains("the_image_is_the_declared_ufs_off_image"));
            assert!(text.contains("the_firmware_is_the_declared_tar"));
            assert!(text.contains("the_rootfs_is_the_declared_tar"));
        }
        assert!(real.contains("boot_image::override_from_process_env(\"modem-defconfig\")"));
        assert!(rehearsal.contains("boot_image::override_from_process_env(\"modem-defconfig\")"));
        assert!(real.contains("Settings::for_modem_boot(image)"));
        assert!(rehearsal.contains("Settings::for_rehearse_modem_boot(image)"));
    }
}

#[cfg(test)]
mod mmcli_tests {
    use super::*;

    /// mmcli's words are ModemManager 1.24.2's (research walleye-mmcli-list-words): -L prints "    PATH [MANUFACTURER] MODEL" and "No modems were found" with none.
    const LISTED: &str =
        "    /org/freedesktop/ModemManager1/Modem/0 [QUALCOMM INCORPORATED] MSM8998";

    /// The kept file's sections are the ones tests/health/base/modem-mm-starts.sh reads, and the commands ask inside the chroot, with the bounds the guard counts.
    #[test]
    fn the_command_asks_mmcli_in_the_chroot_and_names_the_sections_the_health_check_reads() {
        let check = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/health/base/modem-mm-starts.sh"
        ))
        .unwrap();
        let command = mmcli_command(MMCLI_ASK_COVERS_S);
        for section in ["---mmcli-L", "---mmcli-m0"] {
            assert!(command.contains(section), "{section}");
        }
        assert!(check.contains("section mmcli-L"), "the check reads mmcli-L");
        assert!(
            command.contains("chroot /mm /env/bin/mmcli -L"),
            "{command}"
        );
        assert!(
            command.contains("chroot /mm /env/bin/mmcli -m \"${P:-0}\""),
            "{command}"
        );
        assert!(command.ends_with("echo ---end"), "{command}");
        assert!(
            command.contains(&format!("timeout {MMCLI_TRY_S} "))
                && command.contains(&format!("+{MMCLI_ASK_COVERS_S}")),
            "the literals are the constants"
        );
        // the loop's last try, its sleep and the three asks after it
        const { assert!(MMCLI_S > MMCLI_ASK_COVERS_S + (MMCLI_TRY_S + 1) + 3 * MMCLI_TRY_S) };
        const { assert!(MMCLI_S + READ_S + IDS_S < INIT_WINDOW_S) };
    }

    /// The sections that keep each try with its uptime and the crash's dmesg line sit around the ones the health check reads, before ---end.
    #[test]
    fn the_tries_and_the_crash_are_kept_beside_the_sections_the_check_reads() {
        let command = mmcli_command(MMCLI_ASK_COVERS_S);
        for kept in ["---mmcli-tries", "---mmcli-crash", "/proc/uptime", "DOG_HB"] {
            assert!(command.contains(kept), "{kept}");
        }
        assert!(command.find("---mmcli-tries") < command.find("---mmcli-L"));
        assert!(command.find("---mmcli-crash") < command.find("---end"));
    }

    /// Run on the host against a fake clock: `chroot` answers at once with none listed (the case that ended the old ask after 11 s), and the only thing that moves the clock is the loop's `sleep 1` (a fake `sleep` adds its seconds to the uptime file), so no wall time or CPU load enters the count. The ask lasts the asked uptime seconds, and keeps each try with its time.
    #[test]
    fn the_ask_keeps_asking_for_its_seconds_when_mmcli_answers_at_once() {
        let dir = std::env::temp_dir().join(format!("wt-mmcli-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let clock = dir.join("uptime");
        std::fs::write(&clock, "100.00 50.00\n").unwrap();
        let tool = |name: &str, body: &str| {
            let file = dir.join(name);
            std::fs::write(&file, format!("#!/bin/sh\n{body}\n")).unwrap();
            std::fs::set_permissions(&file, std::os::unix::fs::PermissionsExt::from_mode(0o755))
                .unwrap();
        };
        tool("chroot", "echo 'No modems were found'");
        // `timeout N CMD` runs CMD with no deadline: a loaded host cannot end a try early
        tool("timeout", "shift; exec \"$@\"");
        tool(
            "sleep",
            &format!(
                "n=$(cut -d. -f1 {c}); echo \"$((n + $1)).00 0.00\" > {c}",
                c = clock.display()
            ),
        );
        let path = format!("{}:{}", dir.display(), std::env::var("PATH").unwrap());
        let out = std::process::Command::new("sh")
            .args(["-c", &mmcli_command_on(4, &clock.display().to_string())])
            .env("PATH", path)
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        let ended_at = std::fs::read_to_string(&clock).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        // started at 100 s, asked for 4 s: the loop sleeps from 100 to 104 and stops there
        assert_eq!(ended_at.trim(), "104.00 0.00", "\n{text}");
        let tries = section(&text, "mmcli-tries").unwrap().join("\n");
        assert_eq!(tries.lines().count(), 5, "{tries}");
        assert!(
            tries.contains("up 100.00 s, asked for 4 s from 100"),
            "{tries}"
        );
        assert!(tries.contains("No modems were found"), "{tries}");
        assert_eq!(
            mmcli_says(&text),
            "ModemManager answered: No modems were found (kept in mmcli.txt)"
        );
    }
    /// The step's words say how many modems ModemManager listed, never a path's number or an id.
    #[test]
    fn the_words_count_the_modems_listed_and_name_no_id() {
        let one = format!(
            "---mmcli-L\n{LISTED}\n---mmcli-m0\n  Hardware | equipment id: 000000000000000\n---end"
        );
        assert_eq!(
            mmcli_says(&one),
            "ModemManager lists 1 modem (kept in mmcli.txt)"
        );
        let none =
            "---mmcli-L\nNo modems were found\n---mmcli-m0\nerror: couldn't find modem\n---end";
        assert_eq!(
            mmcli_says(none),
            "ModemManager answered: No modems were found (kept in mmcli.txt)"
        );
        let err = "---mmcli-L\nerror: couldn't find the ModemManager process in the bus\n---mmcli-m0\n---end";
        assert!(
            mmcli_says(err).starts_with("mmcli said an error"),
            "{}",
            mmcli_says(err)
        );
        assert!(mmcli_says("---mmcli-L\n---mmcli-m0\n---end").starts_with("not known yet"));
    }

    /// `mmcli -m 0` prints the modem's equipment id (an IMEI): the kept file has it masked.
    #[test]
    fn the_kept_mmcli_text_masks_the_imei() {
        let kept = redact_ids(
            "  Hardware | equipment id: 356938035643809\n  System | device id: 0123abcd",
        );
        assert!(
            !kept.contains("356938035643809") && kept.contains("<id masked>"),
            "{kept}"
        );
    }

    /// The slot status answer as ModemManager's debug log printed it on our phone (run modem-boot-20261223-005640, daemon-logs.txt, research modem-iccid-arrays-read): a card's ICCID is an
    /// array of ten bytes, each printed by libqmi as '###' (it hides personal fields unless told to show them). SHOWN is that same line with each '###' replaced by a made-up byte
    /// (90 to 99, no card's): the form no phone of ours has printed, and the one a libqmi told to show them would. Both lose the whole array; the empty slot's '{}' is kept.
    /// Only this translated array is masked: the same answer's `value` and RAW `data` hex lines rely on libqmi's hiding ('###...', the data cut after its headers in that run).
    const SLOT_STATUS_HIDDEN: &str = "<<<<<<   translated = { [0] = '[ physical_card_status = 'absent' physical_slot_status = 'active' logical_slot = '1' iccid = '{}' ]' [1] = '[ physical_card_status = 'present' physical_slot_status = 'inactive' logical_slot = '1' iccid = '{ [0] = ''###'' [1] = ''###'' [2] = ''###'' [3] = ''###'' [4] = ''###'' [5] = ''###'' [6] = ''###'' [7] = ''###'' [8] = ''###'' [9] = ''###''}' ]'}";
    const SLOT_STATUS_MASKED: &str = "<<<<<<   translated = { [0] = '[ physical_card_status = 'absent' physical_slot_status = 'active' logical_slot = '1' iccid = '{}' ]' [1] = '[ physical_card_status = 'present' physical_slot_status = 'inactive' logical_slot = '1' iccid = '<id masked>' ]'}";

    fn slot_status_shown() -> String {
        (0..10).fold(SLOT_STATUS_HIDDEN.to_string(), |line, i| {
            line.replacen("###", &format!("9{i}"), 1)
        })
    }

    #[test]
    fn an_iccid_printed_as_an_array_of_bytes_is_masked_whole() {
        let shown = slot_status_shown();
        assert!(
            shown.contains("[9] = ''99''}") && !shown.contains("###"),
            "{shown}"
        );
        assert_eq!(redact_ids(&shown), SLOT_STATUS_MASKED);
        assert_eq!(redact_ids(SLOT_STATUS_HIDDEN), SLOT_STATUS_MASKED);
        // the run's files hold the line twice: the second array goes as the first does
        assert_eq!(
            redact_ids(&format!("{shown}\n{shown}")),
            format!("{SLOT_STATUS_MASKED}\n{SLOT_STATUS_MASKED}")
        );
    }

    /// A line cut inside the array (a log's last line) loses everything after `iccid = '`: no byte of it is kept for want of the closing brace.
    #[test]
    fn an_iccid_array_cut_before_its_end_is_masked_to_the_end_of_its_line() {
        let shown = slot_status_shown();
        let cut = &shown[..shown.find("[4] = ").unwrap()];
        let kept = redact_ids(&format!("{cut}\nthe next line 12"));
        assert!(
            kept.ends_with("iccid = '<id masked>\nthe next line 12") && !kept.contains("''9"),
            "{kept}"
        );
    }

    /// No fixture cut from the phone's text holds an ICCID array, hidden or shown (item walleye-modem-redacts-iccid-digit-arrays): a new one is cut without those lines.
    #[test]
    fn no_phone_text_fixture_holds_an_iccid_array() {
        let folder = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/phone-text"
        );
        let mut read = 0;
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            let text = String::from_utf8_lossy(&std::fs::read(&path).unwrap()).into_owned();
            assert!(!text.contains(ICCID_ARRAY_START), "{}", path.display());
            read += 1;
        }
        assert!(read > 0, "no fixture read in {folder}");
    }
}

#[cfg(test)]
mod image_key_tests {
    use crate::boot_image::the_name_is_a_declared_test_image;

    fn device_toml() -> String {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../device.toml");
        std::fs::read_to_string(path).unwrap()
    }

    /// The names the entry accepts from WALLEYE_BOOT_IMAGE are read from the lab's own device.toml: the modem-defconfig image; the retired `modem` image (item walleye-parts-into-topics) and a misspelling are refused.
    #[test]
    fn the_modem_boot_accepts_the_declared_modem_image_and_refuses_the_retired_one_and_a_typo() {
        let toml = device_toml();
        assert_eq!(
            the_name_is_a_declared_test_image("modem-defconfig", &toml),
            Ok(())
        );
        for name in ["modem", "modem-defconfg"] {
            let refused = the_name_is_a_declared_test_image(name, &toml).unwrap_err();
            assert!(
                refused.contains("is not a test image of this lab"),
                "{name}: {refused}"
            );
        }
    }

    /// The tables' declared image is the one run 22 booted, so an unset WALLEYE_BOOT_IMAGE walks `modem-defconfig`.
    #[test]
    fn both_procedure_tables_declare_the_modem_defconfig_image() {
        let raw: toml::Value = device_toml().parse().unwrap();
        for table in [
            "modem-boot-on-the-pixel-2",
            "rehearse-modem-boot-on-the-pixel-2",
        ] {
            let image = raw["procedures"][table]["image"].as_str();
            assert_eq!(image, Some("modem-defconfig"), "{table}");
        }
    }
}
