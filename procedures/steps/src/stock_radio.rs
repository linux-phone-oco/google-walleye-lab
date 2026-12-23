//! Stock Android's radio state, read over adb and set nowhere (item walleye-modem-set-mode-step, decision 2026-12-23-walleye-modem-mode-is-ours-to-set): the telephony
//! registry's dump (its service state: `dumpsys telephony.registry`) and the airplane setting (`settings get global airplane_mode_on`), before the modem image is booted and
//! again after the way back. The answers are kept whole and private (a registry dump can hold the operator and the cell), and nothing in them is judged here:
//! no capture of this phone's dump exists yet, so the first run is that capture.

use crate::slpi_boot::section;

/// The reads, each a part of the kept text and the adb arguments that ask it; none sets. Android's uptime says how long after its boot the radio was looked at.
/// The registry's dump is last: [`says`] takes everything after its mark as the dump's.
pub const ASKS: [(&str, [&str; 2]); 3] = [
    (
        "airplane-mode-on",
        ["shell", "settings get global airplane_mode_on"],
    ),
    ("uptime", ["shell", "cat /proc/uptime"]),
    (
        "telephony-registry",
        ["shell", "dumpsys telephony.registry"],
    ),
];

/// What a part holds, before the reason, when its read failed.
const NOT_READ: &str = "not read: ";

/// Both reads over `adb`, as one text with a part each; a read that fails keeps why in its part.
pub fn read(adb: impl Fn(&[&str]) -> Result<String, String>) -> String {
    ASKS.iter()
        .map(|(part, args)| {
            let answer = adb(args).unwrap_or_else(|why| format!("{NOT_READ}{why}"));
            format!("---{part}\n{}\n", answer.trim_end())
        })
        .collect()
}

/// What the kept text says without the dump: the airplane setting's answer and how many lines the registry gave.
pub fn says(kept: &str) -> String {
    // the dump is the last part and may hold lines of its own that begin `---`: everything after its mark is its
    let (before, dump) = kept
        .split_once("---telephony-registry\n")
        .unwrap_or((kept, ""));
    let first = |part: &str| {
        section(before, part)
            .unwrap_or_default()
            .into_iter()
            .find(|l| !l.trim().is_empty())
    };
    let airplane = match first("airplane-mode-on") {
        Some(l) => l
            .strip_prefix(NOT_READ)
            .map_or_else(|| l.trim().to_string(), |why| format!("not read ({why})")),
        None => "not read (nothing printed)".into(),
    };
    let at = match first("uptime").filter(|l| !l.starts_with(NOT_READ)) {
        Some(l) => format!(
            "at {} s of Android's uptime",
            l.split_whitespace().next().unwrap_or_default()
        ),
        None => "at a time not read".into(),
    };
    let registry = match dump.lines().next() {
        Some(first) if first.starts_with(NOT_READ) => {
            format!("not read ({})", &first[NOT_READ.len()..])
        }
        _ => format!(
            "{} line(s), kept, not shown",
            dump.lines().filter(|l| !l.trim().is_empty()).count()
        ),
    };
    format!("airplane_mode_on: {airplane}, {at}; telephony.registry: {registry}")
}

#[cfg(test)]
mod tests {
    // the adb answers below are stand-ins: only their place in the kept text is tested, nothing of them is judged
    use super::*;
    use std::cell::RefCell;

    /// The run sets nothing on Android: adb is asked these two reads and nothing else, and each answer is kept in its part.
    #[test]
    fn android_is_asked_two_reads_and_nothing_else() {
        let asked = RefCell::new(Vec::new());
        let kept = read(|args| {
            asked.borrow_mut().push(args.join(" "));
            Ok(format!("a stand-in answer to {}\nsecond line", args[1]))
        });
        assert_eq!(
            asked.into_inner(),
            [
                "shell settings get global airplane_mode_on",
                "shell cat /proc/uptime",
                "shell dumpsys telephony.registry"
            ]
        );
        assert!(
            kept.contains(
                "---airplane-mode-on\na stand-in answer to settings get global airplane_mode_on\n"
            ),
            "{kept}"
        );
        assert!(kept.contains("---telephony-registry\na stand-in answer to dumpsys telephony.registry\nsecond line"), "{kept}");
    }

    /// The sentence names the airplane answer and counts the dump's lines; no line of the dump is in it.
    #[test]
    fn the_dump_is_counted_not_shown() {
        let kept = read(|args| {
            Ok(if args[1].starts_with("settings") {
                "0".to_string()
            } else if args[1].starts_with("cat") {
                "41.20 100.00".to_string()
            } else {
                "private line one\nprivate line two".to_string()
            })
        });
        assert_eq!(
            says(&kept),
            "airplane_mode_on: 0, at 41.20 s of Android's uptime; telephony.registry: 2 line(s), kept, not shown"
        );
    }

    #[test]
    fn a_read_that_fails_is_said_not_read() {
        let kept = read(|_| Err("adb shell: device offline".into()));
        assert_eq!(says(&kept), "airplane_mode_on: not read (adb shell: device offline), at a time not read; telephony.registry: not read (adb shell: device offline)");
    }
}
