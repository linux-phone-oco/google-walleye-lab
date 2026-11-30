// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which nodes the bootloader-merged vendor dtbo overlay patches in a walleye dtb (item walleye-vendor-overlay-targets-stubbed;
//! decision 2026-11-30-walleye-vendor-overlay-targets-resolve-to-stubs).
//!
//! The bootloader merges the phone's dtbo entry 3 into the dtb it starts. Each fragment's target is a label the overlay's
//! `__fixups__` names; the dtb's `__symbols__` says which node that label is. A label on an empty stub under
//! `/vendor-overlay-stubs` makes the merge harmless; a label on a real node pours the vendor's properties into it (run 8:
//! mdss_dsi0 on the real DSI host). The texts read are `dtc -I dtb -O dts -s` output; only the two blocks are looked at.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;

/// The container every stub lives under.
pub const STUB_ROOT: &str = "/vendor-overlay-stubs/";

/// The text of a node's block: the lines after `NAME {` (at one tab) up to its `};`.
fn block<'a>(dts: &'a str, name: &str) -> Vec<&'a str> {
    let open = format!("\t{name} {{");
    let mut lines = dts.lines().skip_while(|l| *l != open);
    lines.next();
    lines.take_while(|l| *l != "\t};").collect()
}

/// The labels some fragment of the overlay patches (a `:target:` entry); the others are only referenced (clocks, pinctrl-0 ...).
pub fn fixup_targets(dts: &str) -> Vec<String> {
    block(dts, "__fixups__")
        .iter()
        .filter(|l| l.contains(":target:"))
        .filter_map(|l| Some(l.trim().split(' ').next()?.to_string()))
        .collect()
}

/// The labels the overlay's `__fixups__` names: one property each.
pub fn fixup_labels(dts: &str) -> Vec<String> {
    block(dts, "__fixups__")
        .iter()
        .filter_map(|l| {
            let t = l.trim();
            let end = t.find([' ', ';'])?;
            Some(t[..end].to_string())
        })
        .collect()
}

/// label -> node path of the dtb's `__symbols__`.
pub fn symbols(dts: &str) -> BTreeMap<String, String> {
    block(dts, "__symbols__")
        .iter()
        .filter_map(|l| {
            let (name, rest) = l.trim().split_once(" = \"")?;
            Some((name.to_string(), rest.strip_suffix("\";")?.to_string()))
        })
        .collect()
}

/// The labels allowed to name a real node: one per line, then a source and a reason (a line with neither is refused).
pub fn parse_allow(text: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        let mut words = t.split_whitespace();
        let label = words.next().unwrap_or_default();
        if words.count() < 2 {
            return Err(format!(
                "allow line {}: {label} names no source and reason",
                n + 1
            ));
        }
        out.push(label.to_string());
    }
    Ok(out)
}

/// What a dtb's targets came to.
#[derive(Debug, PartialEq, Eq)]
pub struct Report {
    /// Targets on a stub.
    pub stubbed: usize,
    /// Labels only referenced by the overlay (a phandle in a property), which need a symbol and no stub.
    pub referenced: usize,
    /// Targets on a real node the allow list names.
    pub allowed: Vec<String>,
    /// label -> path of the targets on a real node nothing allows.
    pub real: Vec<(String, String)>,
    /// Targets the dtb has no symbol for (the bootloader's merge would fail).
    pub missing: Vec<String>,
}

impl Report {
    pub fn passes(&self) -> bool {
        self.real.is_empty() && self.missing.is_empty()
    }
}

/// Every fixup label, resolved through the dtb's symbols.
pub fn check(
    labels: &[String],
    targets: &[String],
    syms: &BTreeMap<String, String>,
    allow: &[String],
) -> Report {
    let mut r = Report {
        stubbed: 0,
        referenced: 0,
        allowed: Vec::new(),
        real: Vec::new(),
        missing: Vec::new(),
    };
    for l in labels {
        match syms.get(l) {
            None => r.missing.push(l.clone()),
            Some(_) if !targets.contains(l) => r.referenced += 1,
            Some(p) if p.starts_with(STUB_ROOT) => r.stubbed += 1,
            Some(_) if allow.contains(l) => r.allowed.push(l.clone()),
            Some(p) => r.real.push((l.clone(), p.clone())),
        }
    }
    r
}

/// The overlay entry `idx` of a dtbo image: the table's entries are big-endian (size, offset) pairs, 32 bytes each,
/// from the offset the header gives at byte 20.
pub fn dtbo_entry(img: &[u8], idx: usize) -> Result<&[u8], String> {
    let be = |at: usize| -> Result<usize, String> {
        let w = img.get(at..at + 4).ok_or("the dtbo image is cut short")?;
        Ok(u32::from_be_bytes([w[0], w[1], w[2], w[3]]) as usize)
    };
    let at = be(20)? + 32 * idx;
    let (size, off) = (be(at)?, be(at + 4)?);
    if size == 0 {
        return Err(format!("dtbo entry {idx} is empty"));
    }
    img.get(off..off + size)
        .ok_or_else(|| format!("dtbo entry {idx} lies outside the image"))
}

/// `dtc -I dtb -O dts -s` of a dtb file or bytes written to a file.
pub fn decompile(dtc: &str, dtb: &Path) -> Result<String, String> {
    let out = Command::new(dtc)
        .args(["-I", "dtb", "-O", "dts", "-s"])
        .arg(dtb)
        .output()
        .map_err(|e| format!("cannot run {dtc}: {e}"))?;
    if !out.status.success() || out.stdout.is_empty() {
        return Err(format!(
            "{dtc} could not read {}: {}",
            dtb.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    String::from_utf8(out.stdout).map_err(|e| e.to_string())
}

/// Read a whole file as text.
pub fn read_text(p: &str) -> Result<String, String> {
    fs::read_to_string(p).map_err(|e| format!("cannot read {p}: {e}"))
}

/// One dtb against the overlay: the report line and whether it passes.
pub fn run(
    dtb: &str,
    dtbo: &str,
    allow: &str,
    idx: usize,
    dtc: &str,
) -> Result<(String, bool), String> {
    let img = fs::read(dtbo).map_err(|e| format!("cannot read {dtbo}: {e}"))?;
    let entry = dtbo_entry(&img, idx)?;
    let tmp = std::env::temp_dir().join(format!(
        "walleye-overlay-targets-{}.dtb",
        std::process::id()
    ));
    fs::write(&tmp, entry).map_err(|e| e.to_string())?;
    let overlay = decompile(dtc, &tmp);
    let _ = fs::remove_file(&tmp);
    let overlay = overlay?;
    let labels = fixup_labels(&overlay);
    let targets = fixup_targets(&overlay);
    if labels.is_empty() {
        return Err(format!("dtbo entry {idx} names no __fixups__ label"));
    }
    let syms = symbols(&decompile(dtc, Path::new(dtb))?);
    if syms.is_empty() {
        return Err(format!("{dtb} has no __symbols__ (built without -@)"));
    }
    let allow = parse_allow(&read_text(allow)?)?;
    let r = check(&labels, &targets, &syms, &allow);
    let name = Path::new(dtb)
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    let list = |v: &[String]| v.join(",");
    let real: Vec<String> = r.real.iter().map(|(l, p)| format!("{l}->{p}")).collect();
    let (verdict, detail) = if r.passes() {
        ("pass", format!("{name}: {} of {} targets of dtbo entry {idx} name an empty stub, {} name a real node the allow list names ({})", r.stubbed + r.allowed.len(), targets.len(), r.allowed.len(), list(&r.allowed)))
    } else {
        ("fail", format!("{name}: targets of dtbo entry {idx} on a real node nothing allows: {}; without a symbol: {}", real.join(" "), list(&r.missing)))
    };
    Ok((
        format!("{verdict} walleye-dtb-overlay-targets-stubbed {detail}"),
        r.passes(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Captured text: tests/fixtures/dtb-text (decompiled from the lab's dtbo.img entry 3 and from the unpacked images, SOURCES.toml).
    const FIXUPS: &str = include_str!("../../../tests/fixtures/dtb-text/stock-dtbo3-fixups.txt");
    const PANEL_SERIES: &str =
        include_str!("../../../tests/fixtures/dtb-text/symbols-display-panel-series.txt");
    const XSTUB: &str =
        include_str!("../../../tests/fixtures/dtb-text/symbols-display-panel-series-xstub.txt");
    const KNOWN_GOOD: &str =
        include_str!("../../../tests/fixtures/dtb-text/symbols-b-r5-smmu-id.txt");
    const ALLOW: &str = include_str!("../../../tests/host/dtb-overlay-targets-stubbed.allow");

    fn run(symbols_text: &str) -> Report {
        check(
            &fixup_labels(FIXUPS),
            &fixup_targets(FIXUPS),
            &symbols(symbols_text),
            &parse_allow(ALLOW).unwrap(),
        )
    }

    #[test]
    fn only_64_fragments_patch_a_label_the_rest_are_phandle_references() {
        let t = fixup_targets(FIXUPS);
        assert!(t.contains(&"mdss_dsi0".to_string()));
        assert!(!t.contains(&"clock_gcc".to_string()));
    }

    #[test]
    fn the_overlay_names_137_labels() {
        assert_eq!(fixup_labels(FIXUPS).len(), 137);
    }

    #[test]
    fn the_panel_series_dtb_fails_on_the_real_dsi_host_alone() {
        let r = run(PANEL_SERIES);
        assert_eq!(
            r.real,
            vec![(
                "mdss_dsi0".to_string(),
                "/soc@0/display-subsystem@c900000/dsi@c994000".to_string()
            )]
        );
        assert!(!r.passes());
    }

    #[test]
    fn the_symbol_image_and_the_known_good_dtb_pass() {
        for t in [XSTUB, KNOWN_GOOD] {
            let r = run(t);
            assert!(r.passes(), "{r:?}");
            assert!(r.stubbed > 40);
        }
    }

    #[test]
    fn a_stand_in_target_on_a_real_node_fails_and_one_on_a_stub_passes() {
        let labels = vec!["a".to_string(), "b".to_string()];
        let mut syms = BTreeMap::new();
        syms.insert("a".to_string(), "/vendor-overlay-stubs/a".to_string());
        syms.insert("b".to_string(), "/soc@0/b".to_string());
        assert_eq!(check(&labels, &labels, &syms, &[]).real.len(), 1);
        assert!(check(&labels, &labels, &syms, &["b".to_string()]).passes());
    }

    #[test]
    fn a_target_without_a_symbol_fails() {
        let r = check(
            &["x".to_string()],
            &["x".to_string()],
            &BTreeMap::new(),
            &[],
        );
        assert_eq!(r.missing, vec!["x".to_string()]);
        assert!(!r.passes());
    }

    #[test]
    fn an_allow_line_needs_a_source_and_a_reason() {
        assert!(parse_allow("tlmm file:x\n").is_err());
        assert_eq!(
            parse_allow("# c\n\ntlmm file:x why\n").unwrap(),
            vec!["tlmm"]
        );
    }

    #[test]
    fn a_dtbo_entry_is_cut_by_its_table() {
        let mut img = vec![0u8; 0x20 + 32];
        img[20..24].copy_from_slice(&0x20u32.to_be_bytes());
        img[0x20..0x24].copy_from_slice(&3u32.to_be_bytes());
        img[0x24..0x28].copy_from_slice(&0x40u32.to_be_bytes());
        img.extend_from_slice(b"abc");
        assert_eq!(dtbo_entry(&img, 0).unwrap(), b"abc");
        assert!(dtbo_entry(&img, 1).is_err());
    }
}
