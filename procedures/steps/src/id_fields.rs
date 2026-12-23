//! A card's and the network's ids are masked by the field they follow, not by their length: an ICCID (19-20 digits) and an EID (32) are as long as a band
//! mask, which is no id (item walleye-redaction-masks-plain-iccid-and-eid). The forms are read from the two programs whose text the kept reads hold:
//! libqmi 1.38.0 (tag 1.38.0, e3d79ed3; its qmicli is the image's, build/modem-tools.nix) and ModemManager 1.24.2 (tag 1.24.2, f2b9ab1a), paths below from their roots.
//!
//! A field is `LABEL: VALUE` or `LABEL = VALUE`. The label is the words before the separator; the value is what stands between the next pair of single
//! quotes, or with no quote the rest of the line. A libqmi TLV (`type = "NAME"`, `value = BYTES`, `translated = TEXT`; form: tests/fixtures/phone-text/
//! modem-band-preference-20261223-005640.cap) loses its translated text when NAME is an id's, and its bytes whenever its translated text lost anything.

/// What stands where an id stood (the same words [`crate::modem_boot::redact_ids`] writes).
pub const MASKED: &str = "<id masked>";

/// When a label's words are trusted to name an id.
#[derive(PartialEq)]
enum Trusted {
    /// wherever the words stand in the label
    Among,
    /// only as the whole label (a word too common to trust among others)
    Alone,
    /// only before a quoted value, libqmi's own print of a field (the word also names other things where it is not quoted)
    Quoted,
}

/// One id's name as a label carries it: its words in order, lower case.
struct Field {
    words: &'static [&'static str],
    trusted: Trusted,
}

const fn named(words: &'static [&'static str]) -> Field {
    Field {
        words,
        trusted: Trusted::Among,
    }
}

/// The ids' names, each with where its form was read.
const FIELDS: &[Field] = &[
    // the card: libqmi src/qmicli/qmicli-dms.c:1384 `\tICCID: '%s'`, qmicli-uim.c:1194 `ICCID: %s`; ModemManager cli/mmcli-output.c:319 `iccid`, src/mm-iface-modem.c:195 and :211 `ICCID: %s`
    named(&["iccid"]),
    // ModemManager src/mm-base-sim.c:2569 `loaded SIM identifier: %s` (the ICCID)
    named(&["sim", "identifier"]),
    // libqmi qmicli-uim.c:1213 `EID: %s`; ModemManager mmcli-output.c:320 `eid`
    named(&["eid"]),
    // libqmi qmicli-dms.c:1423 `\tIMSI: '%s'`; ModemManager mmcli-output.c:318 `imsi`, mm-iface-modem.c:198 `IMSI: %s -> %s`
    named(&["imsi"]),
    // the phone number: libqmi qmicli-dms.c:880 `\tMSISDN: '%s'`; ModemManager mmcli-output.c:123 `own` (section Numbers)
    named(&["msisdn"]),
    Field {
        words: &["own"],
        trusted: Trusted::Alone,
    },
    // the device: libqmi qmicli-dms.c:643-655 `ESN: '%s'`, `IMEI: '%s'`, `MEID: '%s'`, `IMEI SV: '%s'`; ModemManager mmcli-output.c:116 `equipment id`, :164 `meid`,
    // src/mm-broadband-modem.c:1173 `loaded equipment identifier: %s` (never hidden; a MEID is hex)
    named(&["imei"]),
    named(&["meid"]),
    named(&["esn"]),
    named(&["equipment", "id"]),
    named(&["equipment", "identifier"]),
    // where the phone is: libqmi qmicli-nas.c:1602 `3GPP location area code: '%u'`, :2062 `Location Area Code: '%u'`, :4097 `LAC Range: %u->%u`, data/qmi-service-nas.json
    // "LAC", "LAC 3GPP" (a translated TLV prints `lac = '...'`); ModemManager mmcli-output.c:223 `location area code`, src/mm-iface-modem-location.c:449 `3GPP location area code cleared: '%04lX->%04lX'`
    named(&["location", "area", "code"]),
    named(&["lac"]),
    // libqmi qmicli-nas.c:1718 `LTE tracking area code: '%u'`, :2318 `Tracking Area Code: '%u'`, :2600 `5GNR Tracking Area Code: '%u'`, qmi-service-nas.json "TAC", "LTE TAC";
    // ModemManager mmcli-output.c:224 `tracking area code`, mm-iface-modem-location.c:443 `3GPP tracking area code updated: '%06lX->%06lX'`
    named(&["tracking", "area", "code"]),
    named(&["tac"]),
    // libqmi qmicli-nas.c:1613 `3GPP cell ID: '%u'`, :2064 `Cell ID: '%u'`, :3697 `Global Cell ID: '%u'`, :3894 `UMTS Cell ID: '%u'`, qmi-service-nas.json "CID", "CID 3GPP";
    // ModemManager mmcli-output.c:225 `cell id`, mm-iface-modem-location.c:458 `3GPP cell id updated: '%08lX->%08lX'`
    named(&["cell", "id"]),
    // `cid` is libqmi's field (`cid = '...'`) and TLV name; unquoted it is other things - the kernel command line's androidboot.cid=, a carrier id
    Field {
        words: &["cid"],
        trusted: Trusted::Quoted,
    },
    // the registration's temporary ids: neither program prints one under a name at these versions (no `tmsi` or `guti` in libqmi's src/qmicli and data, nor in
    // ModemManager's src and cli); held by name for the version that does. `p-tmsi` is the words p, tmsi.
    named(&["tmsi"]),
    named(&["guti"]),
];

/// What a field holds when it holds no id: libqmi's VALIDATE_UNKNOWN (qmicli-uim.c:83 "unknown"), qmicli-nas.c:3495 "unavailable", a `_valid` flag's yes and no,
/// glib's "(null)" for a TLV with no translation (the fixture's neighbours in its run's read.txt), and a mask already made.
const NO_ID: &[&str] = &["unknown", "unavailable", "yes", "no", "(null)", MASKED];

/// A value is kept when it names no id: one of [`NO_ID`], or text with no letter and no digit (libqmi's and ModemManager's hidden '###', an empty slot's '{}').
fn holds_no_id(value: &str) -> bool {
    let value = value.trim();
    NO_ID.contains(&value) || !value.chars().any(|c| c.is_ascii_alphanumeric())
}

fn words_of(label: &str) -> Vec<String> {
    label
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_ascii_lowercase)
        .collect()
}

/// Whether a label names an id; `quoted`: its value stands in single quotes, or the label is a TLV's own name.
fn names_an_id(label: &str, quoted: bool) -> bool {
    let words = words_of(label);
    FIELDS.iter().any(|field| {
        let among = || {
            words
                .windows(field.words.len())
                .any(|run| run == field.words)
        };
        match field.trusted {
            Trusted::Among => among(),
            Trusted::Alone => words == field.words,
            Trusted::Quoted => quoted && among(),
        }
    })
}

/// The TLVs whose `cid` is a QMI client's id, which a reader follows a request by, and no cell's: libqmi data/qmi-service-ctl.json "Allocation Info", "Release Info"
/// (`[ service = 'nas' cid = '1' ]`).
const CLIENT_TLVS: &[&str] = &["\"Allocation Info\"", "\"Release Info\""];

/// The label that ends where `before` ends: its last run of letters, digits, spaces, `_` and `-`.
fn label_at_the_end_of(before: &str) -> &str {
    let start = before
        .char_indices()
        .rev()
        .take_while(|(_, c)| c.is_ascii_alphanumeric() || matches!(c, ' ' | '_' | '-'))
        .last()
        .map_or(before.len(), |(at, _)| at);
    &before[start..]
}

/// The value after a separator, in `after` (the line past the separator).
struct Value {
    at: std::ops::Range<usize>,
    quoted: bool,
}

/// Where the value stands: between the first pair of single quotes when it opens with one - through its closing `}'` when it is an array (libqmi prints
/// `'{ [0] = '1' [1] = '2' }'`, build-aux/qmi-codegen/VariableArray.py), to the line's end when it is never closed. With no quote: after a colon the rest of
/// the line (qmicli's and mmcli's lines hold one field), after `=` one word (a kernel command line holds many `name=value`).
fn value_in(separator: char, after: &str) -> Value {
    let lead = after.len() - after.trim_start_matches(' ').len();
    let end = after.trim_end().len().max(lead);
    let Some(quoted) = after[lead..].strip_prefix('\'') else {
        let word = after[lead..]
            .find(char::is_whitespace)
            .map_or(end, |space| lead + space);
        return Value {
            at: lead..if separator == '=' { word } else { end },
            quoted: false,
        };
    };
    let start = lead + 1;
    let close = if quoted.starts_with('{') {
        quoted.find("}'").map(|brace| brace + 1)
    } else {
        quoted.find('\'')
    };
    Value {
        at: start..close.map_or(end.max(start), |close| start + close),
        quoted: true,
    }
}

/// A line with its ids masked, and whether its last id's value ran to the line's end with no quote: mmcli goes on with such a value on the next line.
struct Masked {
    line: String,
    open_ended: bool,
}

/// One line with the value of every id's field masked. A qmicli error (`error: couldn't get ICCID: REASON`, qmicli-dms.c:1375; every error of qmicli starts
/// `error:`) names a field and holds a reason, not an id: it is kept.
fn mask_fields_of(line: &str) -> Masked {
    let mut out = String::with_capacity(line.len());
    let mut open_ended = false;
    let mut done = 0;
    if !line.trim_start().starts_with("error:") {
        while let Some(found) = line[done..].find([':', '=']) {
            let separator = done + found;
            let after = separator + 1;
            let value = value_in(line.as_bytes()[separator] as char, &line[after..]);
            let at = after + value.at.start..after + value.at.end;
            if names_an_id(label_at_the_end_of(&line[done..separator]), value.quoted)
                && !holds_no_id(&line[at.clone()])
            {
                out.push_str(&line[done..at.start]);
                out.push_str(MASKED);
                done = at.end;
                open_ended = !value.quoted && done >= line.trim_end().len();
            } else {
                out.push_str(&line[done..after]);
                done = after;
            }
        }
    }
    out.push_str(&line[done..]);
    Masked {
        line: out,
        open_ended,
    }
}

/// mmcli's next line of a value too long for one (cli/mmcli-output.c:1222-1228: a newline, the section's and the field's widths in spaces around a bar, then
/// the next values - a list of own numbers past 60 characters): after a line whose id ran to its end, what follows the bar is masked too.
fn mask_a_value_gone_on(line: &str) -> Option<String> {
    let (lead, rest) = line.split_once('|')?;
    if !lead.trim().is_empty() || rest.contains([':', '=']) || holds_no_id(rest) {
        return None;
    }
    let value = rest.trim();
    let at = rest.find(value)?;
    Some(format!(
        "{lead}|{}{MASKED}{}",
        &rest[..at],
        &rest[at + value.len()..]
    ))
}

/// A line of a libqmi TLV as its debug print lays it (`<<<<<<   type       = "NAME" (0x23)`, `>>>>>>` for a request): what `key` holds, if this is that line.
fn tlv_line<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let rest = line
        .strip_prefix("<<<<<<")
        .or_else(|| line.strip_prefix(">>>>>>"))?;
    rest.trim_start()
        .strip_prefix(key)?
        .trim_start()
        .strip_prefix('=')
}

/// A TLV's line with all it holds masked, unless that names no id.
fn mask_whole(line: &str, key: &str) -> String {
    match tlv_line(line, key) {
        Some(held) if !holds_no_id(held) => {
            let kept = &line[..line.len() - held.len()];
            let end = &held[held.trim_end().len()..];
            format!("{kept} {MASKED}{end}")
        }
        _ => line.to_string(),
    }
}

/// What a TLV's name says of what it holds.
#[derive(Clone, Copy, PartialEq)]
enum Tlv {
    /// named for an id: its bytes and its text are the id
    AnIds,
    /// a client's allocation ([`CLIENT_TLVS`]): kept as it is
    AClients,
    /// libqmi has no name for it and prints only `type = 0x11` and its bytes, whatever is hidden (src/libqmi-glib/qmi-message.c:1664-1687; the modem's
    /// card status answers carry such TLVs in the kept logs): what the bytes are is not known, so they go
    Unnamed,
    /// any other: masked field by field
    Other,
}

fn tlv_named(name: &str) -> Tlv {
    let name = name.trim();
    if name.starts_with("0x") {
        Tlv::Unnamed
    } else if CLIENT_TLVS.iter().any(|client| name.starts_with(client)) {
        Tlv::AClients
    } else if names_an_id(name, true) {
        Tlv::AnIds
    } else {
        Tlv::Other
    }
}

/// How [`crate::modem_boot::redact_ids`] leaves a card's ICCID array before this runs: the TLV that held it loses its bytes as well.
const ICCID_ARRAY_MASKED: &str = "iccid = '<id masked>";

/// Every id that follows its field's name is masked, through the whole text: each line by its fields, each libqmi TLV by its name and its bytes.
pub fn mask_id_fields(text: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut tlv = Tlv::Other;
    let mut bytes_at = None;
    let mut value_goes_on = false;
    for line in text.split_inclusive('\n') {
        let gone_on = value_goes_on.then(|| mask_a_value_gone_on(line)).flatten();
        value_goes_on = gone_on.is_some();
        if let Some(masked) = gone_on {
            lines.push(masked);
        } else if let Some(name) = tlv_line(line, "type") {
            tlv = tlv_named(name);
            bytes_at = None;
            lines.push(line.to_string());
        } else if tlv_line(line, "value").is_some() {
            bytes_at = Some(lines.len());
            lines.push(if tlv == Tlv::Unnamed {
                mask_whole(line, "value")
            } else {
                line.to_string()
            });
        } else if tlv_line(line, "translated").is_some() {
            let masked = match tlv {
                Tlv::AnIds => mask_whole(line, "translated"),
                Tlv::AClients => line.to_string(),
                Tlv::Unnamed | Tlv::Other => mask_fields_of(line).line,
            };
            let held_an_id =
                tlv == Tlv::AnIds || masked != line || masked.contains(ICCID_ARRAY_MASKED);
            if let Some(at) = bytes_at.take().filter(|_| held_an_id) {
                lines[at] = mask_whole(&lines[at], "value");
            }
            tlv = Tlv::Other;
            lines.push(masked);
        } else {
            let masked = mask_fields_of(line);
            value_goes_on = masked.open_ended;
            lines.push(masked.line);
        }
    }
    lines.concat()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Every id below is made up (digits in order, no card's and no network's); every form is its program's own format string, named beside it.

    const ICCID: &str = "8900112233445566778";
    const EID: &str = "89001122334455667788990011223344";
    const IMSI: &str = "001010123456789";

    fn masks(line: &str, id: &str, wanted: &str) {
        let said = mask_id_fields(line);
        assert!(!said.contains(id), "{said}");
        assert_eq!(said, wanted);
    }

    /// qmicli's own lines (libqmi 1.38.0 src/qmicli): qmicli-dms.c:1384, :1423, :880; qmicli-uim.c:1194 and :1213 (no quotes there).
    #[test]
    fn qmiclis_card_lines_lose_the_id_after_the_name() {
        masks(
            &format!("[qrtr://0] UIM ICCID retrieved:\n\tICCID: '{ICCID}'\n"),
            ICCID,
            "[qrtr://0] UIM ICCID retrieved:\n\tICCID: '<id masked>'\n",
        );
        masks(
            &format!("\tIMSI: '{IMSI}'\n"),
            IMSI,
            "\tIMSI: '<id masked>'\n",
        );
        masks(
            "\tMSISDN: '4915112345678'\n",
            "4915112345678",
            "\tMSISDN: '<id masked>'\n",
        );
        masks(
            &format!("           ICCID: {ICCID}\n        Protocol: uicc\n             EID: {EID}\n"),
            ICCID,
            "           ICCID: <id masked>\n        Protocol: uicc\n             EID: <id masked>\n",
        );
    }

    /// qmicli-dms.c:643-655: the device's ids; a MEID is 14 hex digits, which the 14-to-16-digit rule does not see.
    #[test]
    fn qmiclis_device_ids_lose_their_values_hex_ones_too() {
        masks(
            "\t    ESN: 'unknown'\n\t   IMEI: '001122334455667'\n\t   MEID: 'A0000011223344'\n\tIMEI SV: '12'\n",
            "A0000011223344",
            "\t    ESN: 'unknown'\n\t   IMEI: '<id masked>'\n\t   MEID: '<id masked>'\n\tIMEI SV: '<id masked>'\n",
        );
    }

    /// qmicli-nas.c:1602, :1613, :1718 (get-serving-system), :3697 (get-cell-location-info), :3495 (a cell id that is not there).
    #[test]
    fn qmiclis_network_lines_lose_the_area_and_the_cell() {
        masks(
            "\t3GPP location area code: '4660'\n\t3GPP cell ID: '19088743'\n\tLTE tracking area code: '4661'\n",
            "19088743",
            "\t3GPP location area code: '<id masked>'\n\t3GPP cell ID: '<id masked>'\n\tLTE tracking area code: '<id masked>'\n",
        );
        masks(
            "\tGlobal Cell ID: '19088743'\n\tServing Cell ID: '291'\n",
            "291",
            "\tGlobal Cell ID: '<id masked>'\n\tServing Cell ID: '<id masked>'\n",
        );
        let none = "\tCell ID: 'unavailable'\n";
        assert_eq!(mask_id_fields(none), none);
    }

    /// mmcli's lines (ModemManager 1.24.2 cli/mmcli-output.c:116, :123, :318-320, :223-225): a section, a bar, the field, a colon, the value to the line's end.
    #[test]
    fn mmclis_lines_lose_the_id_after_the_name() {
        masks(
            &format!("  SIM      |             imsi: {IMSI}\n           |            iccid: {ICCID}\n           |              eid: {EID}\n           |     operator name: none\n"),
            EID,
            "  SIM      |             imsi: <id masked>\n           |            iccid: <id masked>\n           |              eid: <id masked>\n           |     operator name: none\n",
        );
        masks(
            "  Numbers  |              own: +4915112345678, +4915187654321\n",
            "4915187654321",
            "  Numbers  |              own: <id masked>\n",
        );
        masks(
            "  3GPP     |  location area code: 1234\n           |  tracking area code: 001235\n           |             cell id: 0123ABCD\n",
            "0123ABCD",
            "  3GPP     |  location area code: <id masked>\n           |  tracking area code: <id masked>\n           |             cell id: <id masked>\n",
        );
    }

    /// ModemManager's log (src/mm-iface-modem.c:195-211, src/mm-iface-modem-location.c:443-458): shown, the ids go; hidden ('###', libmm-glib/mm-common-helpers.c:2224) the line is kept as it is.
    #[test]
    fn modemmanagers_log_lines_lose_the_ids_and_keep_the_hidden_form() {
        masks(
            &format!("ModemManager[487]: <inf> [000000061.1] [modem0] SIM not changed. ICCID: {ICCID}, IMSI: {IMSI}\n"),
            IMSI,
            "ModemManager[487]: <inf> [000000061.1] [modem0] SIM not changed. ICCID: <id masked>\n",
        );
        masks(
            "ModemManager[487]: <dbg> [000000062.2] [modem0] 3GPP cell id updated: '00000000->0123ABCD'\n",
            "0123ABCD",
            "ModemManager[487]: <dbg> [000000062.2] [modem0] 3GPP cell id updated: '<id masked>'\n",
        );
        let hidden = "ModemManager[487]: <inf> [000000061.1] [modem0] ICCID: ### -> ###\n";
        assert_eq!(mask_id_fields(hidden), hidden);
    }

    /// The TLV's form is the phone's (the fixture); the names are libqmi's (data/qmi-service-dms.json "ICCID", qmi-service-nas.json "LAC 3GPP"). A TLV named for an id
    /// loses its bytes and its text; no phone of ours has printed one shown (ModemManager hides them), so the values here are made up on the captured form.
    #[test]
    fn a_tlv_named_for_an_id_loses_its_bytes_and_its_text() {
        let shown = "<<<<<< TLV:\n<<<<<<   type       = \"ICCID\" (0x01)\n<<<<<<   length     = 19\n<<<<<<   value      = 38:39:30:30:31:31\n<<<<<<   translated = 8900112233445566778\n";
        masks(
            shown,
            "8900112233445566778",
            "<<<<<< TLV:\n<<<<<<   type       = \"ICCID\" (0x01)\n<<<<<<   length     = 19\n<<<<<<   value      = <id masked>\n<<<<<<   translated = <id masked>\n",
        );
        let hidden = "<<<<<< TLV:\n<<<<<<   type       = \"ICCID\" (0x01)\n<<<<<<   length     = 19\n<<<<<<   value      = ###...\n<<<<<<   translated = ###\n";
        assert_eq!(mask_id_fields(hidden), hidden);
        masks(
            "<<<<<<   type       = \"LAC 3GPP\" (0x1D)\n<<<<<<   length     = 2\n<<<<<<   value      = 34:12\n<<<<<<   translated = 4660\n",
            "34:12",
            "<<<<<<   type       = \"LAC 3GPP\" (0x1D)\n<<<<<<   length     = 2\n<<<<<<   value      = <id masked>\n<<<<<<   translated = <id masked>\n",
        );
    }

    /// A TLV of several fields (qmi-service-nas.json "LTE System Info": "LAC Valid", "LAC", "CID Valid", "CID", "TAC Valid", "TAC") is not named for an id: its
    /// text loses each id by its field, and its bytes, which hold the same ids, go whole. The TLV after it is not touched.
    #[test]
    fn a_tlv_whose_text_held_an_id_loses_its_bytes_too() {
        let said = mask_id_fields(
            "<<<<<<   type       = \"LTE System Info\" (0x19)\n<<<<<<   value      = 01:34:12:01:67:45:23:01\n<<<<<<   translated = [ lac_valid = 'yes' lac = '4660' cid_valid = 'yes' cid = '19088743' tac_valid = 'no' tac = '0' ]\n<<<<<<   type       = \"Voice Domain Preference\" (0x20)\n<<<<<<   value      = 03:00:00:00\n<<<<<<   translated = ps-preferred\n",
        );
        assert_eq!(
            said,
            "<<<<<<   type       = \"LTE System Info\" (0x19)\n<<<<<<   value      = <id masked>\n<<<<<<   translated = [ lac_valid = 'yes' lac = '<id masked>' cid_valid = 'yes' cid = '<id masked>' tac_valid = 'no' tac = '<id masked>' ]\n<<<<<<   type       = \"Voice Domain Preference\" (0x20)\n<<<<<<   value      = 03:00:00:00\n<<<<<<   translated = ps-preferred\n"
        );
    }

    /// The phone's own band mask (run modem-boot-20261223-005640): 19 digits after `mask_high`, the length of an ICCID, and no id - the whole capture stays as it is.
    #[test]
    fn a_band_mask_as_long_as_an_iccid_is_kept() {
        let captured = include_str!(
            "../../../tests/fixtures/phone-text/modem-band-preference-20261223-005640.cap"
        );
        assert!(captured.contains("mask_high = '5332261958806667264'"));
        assert_eq!(mask_id_fields(captured), captured);
        // the whole redaction too (touch::redact ends the text without its last newline)
        assert_eq!(crate::modem_boot::redact_ids(captured), captured.trim_end());
    }

    /// The other capture of ModemManager's log (run 42's operating mode exchange) holds no id's field: nothing of it changes.
    #[test]
    fn a_capture_with_no_id_is_kept_whole() {
        let captured = include_str!(
            "../../../tests/fixtures/phone-text/modem-operating-mode-20261223-005640.cap"
        );
        assert_eq!(mask_id_fields(captured), captured);
    }

    /// qmicli-dms.c:1375: the error names the field and holds libqmi's reason.
    #[test]
    fn qmiclis_error_about_an_id_keeps_its_reason() {
        let error = "error: couldn't get ICCID: QMI protocol error (82): 'UimUninitialized'\n";
        assert_eq!(mask_id_fields(error), error);
    }

    /// No program of ours prints these yet (see FIELDS): the form here is the plain `name: value` of the others, not a captured or a read one.
    #[test]
    fn a_temporary_id_after_its_name_is_masked() {
        masks("tmsi: 0xC0FFEE01\n", "C0FFEE01", "tmsi: <id masked>\n");
        masks(
            "p-tmsi = '0xC0FFEE02' guti = '00101-0001-01-C0FFEE03'\n",
            "C0FFEE03",
            "p-tmsi = '<id masked>' guti = '<id masked>'\n",
        );
    }

    /// libqmi src/libqmi-glib/qmi-message.c:1664-1687: a TLV libqmi cannot name is its type's number and its bytes, printed whatever is hidden (here an IMSI's
    /// ASCII, made up). The bytes go; the named TLV after it is kept.
    #[test]
    fn a_tlv_with_no_name_loses_its_bytes() {
        masks(
            "<<<<<< TLV:\n<<<<<<   type   = 0x11\n<<<<<<   length = 15\n<<<<<<   value  = 30:30:31:30:31:30:31:32:33:34:35:36:37:38:39\n<<<<<< TLV:\n<<<<<<   type       = \"Voice Domain Preference\" (0x20)\n<<<<<<   value      = 03:00:00:00\n<<<<<<   translated = ps-preferred\n",
            "30:30:31",
            "<<<<<< TLV:\n<<<<<<   type   = 0x11\n<<<<<<   length = 15\n<<<<<<   value  = <id masked>\n<<<<<< TLV:\n<<<<<<   type       = \"Voice Domain Preference\" (0x20)\n<<<<<<   value      = 03:00:00:00\n<<<<<<   translated = ps-preferred\n",
        );
    }

    /// The slot status TLV whose ICCID array redact_ids masked before this runs (its translated line: modem_boot's captured SLOT_STATUS form) loses its bytes,
    /// which hold the same ICCID when libqmi shows it.
    #[test]
    fn a_tlv_whose_iccid_array_was_masked_loses_its_bytes() {
        masks(
            "<<<<<<   type       = \"Slot Status\" (0x10)\n<<<<<<   value      = 02:00:98:00:11:22\n<<<<<<   translated = { [0] = '[ logical_slot = '1' iccid = '<id masked>' ]'}\n",
            "98:00:11",
            "<<<<<<   type       = \"Slot Status\" (0x10)\n<<<<<<   value      = <id masked>\n<<<<<<   translated = { [0] = '[ logical_slot = '1' iccid = '<id masked>' ]'}\n",
        );
    }

    /// libqmi build-aux/qmi-codegen/VariableArray.py: an array field is `'{ [0] = '..' [1] = '..' }'`; all of it goes, not its first element alone.
    #[test]
    fn an_id_printed_as_an_array_is_masked_through_its_closing_brace() {
        masks(
            "<<<<<<   translated = [ tracking_area_code = '{ [0] = '0' [1] = '18' [2] = '52' }' band = '3' ]\n",
            "'18'",
            "<<<<<<   translated = [ tracking_area_code = '<id masked>' band = '3' ]\n",
        );
    }

    /// ModemManager cli/mmcli-output.c:1222-1228: a list past 60 characters goes on under the bar; the line after the numbers is a field again.
    #[test]
    fn mmclis_own_numbers_gone_on_to_the_next_line_are_masked() {
        masks(
            "  Numbers  |              own: +4915100000000, +4915100000001, +4915100000002, \n           |                   +4915100000003\n  Status   |            state: enabled\n",
            "4915100000003",
            "  Numbers  |              own: <id masked> \n           |                   <id masked>\n  Status   |            state: enabled\n",
        );
    }

    /// ModemManager src/mm-base-sim.c:2569 and src/mm-broadband-modem.c:1173 (the second is never hidden, and a MEID is hex).
    #[test]
    fn modemmanagers_loaded_identifier_lines_lose_the_id() {
        masks(
            &format!("[modem0/sim0] loaded SIM identifier: {ICCID}\n"),
            ICCID,
            "[modem0/sim0] loaded SIM identifier: <id masked>\n",
        );
        masks(
            "[modem0] loaded equipment identifier: A0000011223344\n",
            "A0000011223344",
            "[modem0] loaded equipment identifier: <id masked>\n",
        );
    }

    /// A QMI client's id is no cell's (libqmi data/qmi-service-ctl.json "Allocation Info"), and the kernel command line's androidboot.cid is the carrier's:
    /// both stay, and the command line is not cut after it.
    #[test]
    fn a_clients_id_and_the_command_lines_cid_are_kept() {
        let client = "<<<<<<   type       = \"Allocation Info\" (0x01)\n<<<<<<   length     = 2\n<<<<<<   value      = 03:01\n<<<<<<   translated = [ service = 'nas' cid = '1' ]\n";
        assert_eq!(mask_id_fields(client), client);
        let cmdline = "Kernel command line: androidboot.cid=00000000 androidboot.hardware.color=BLK00 console=ttyMSM0\n";
        assert_eq!(mask_id_fields(cmdline), cmdline);
    }

    /// `own` is trusted only as mmcli's whole field name; prose that ends in the word is not a phone number.
    #[test]
    fn a_sentence_ending_in_own_is_kept() {
        let prose = "a storage of its own: 3 files\n";
        assert_eq!(mask_id_fields(prose), prose);
    }
}
