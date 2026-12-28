//! A phone's running device tree holds its serial and its MAC addresses, so a repository holds
//! only a cut of it: the nodes a keep list names, each with the properties it names. `print`
//! makes the cut from the phone's blob, `check` fails a committed cut that holds more.

use crate::{Asked, UNREAD};
use fdt::node::FdtNode;
use fdt::Fdt;
use schemars::JsonSchema;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

/// The keep list: what a cut of a phone's tree may hold.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct KeepTable {
    /// A row per kept node.
    pub node: Vec<KeepRow>,
}

/// One kept node.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct KeepRow {
    /// The node's path from the root.
    pub path: String,
    /// The properties kept on it.
    #[serde(default)]
    pub props: Vec<String>,
    /// When given, every direct child is kept, with these properties.
    pub children: Option<Vec<String>>,
}

#[derive(Debug, Default)]
pub struct Keep {
    nodes: BTreeMap<String, Vec<String>>,
    children: BTreeMap<String, Vec<String>>,
}

impl Keep {
    pub fn parse(text: &str) -> Result<Keep, String> {
        let table: KeepTable = toml::from_str(text).map_err(|e| e.to_string())?;
        let mut keep = Keep::default();
        for row in table.node {
            if let Some(children) = row.children {
                keep.children.insert(row.path.clone(), children);
            }
            keep.nodes.insert(row.path, row.props);
        }
        Ok(keep)
    }

    /// The properties kept on the node at `path`, or None when it may not be in the cut at all.
    fn props_of(&self, path: &str) -> Option<&[String]> {
        if let Some(props) = self.nodes.get(path) {
            return Some(props);
        }
        if let Some(props) = self.children.get(parent(path)) {
            return Some(props);
        }
        // a node on the way to a kept one stands with no property
        let way = format!("{}/", path.trim_end_matches('/'));
        self.nodes
            .keys()
            .any(|kept| kept.starts_with(&way))
            .then_some(&[])
    }
}

fn parent(path: &str) -> &str {
    match path.rfind('/') {
        Some(0) | None => "/",
        Some(at) => &path[..at],
    }
}

fn child_path(path: &str, name: &str) -> String {
    format!("{}/{name}", path.trim_end_matches('/'))
}

pub fn print(phone: &Path, keep: &Path) -> i32 {
    match cut_text(phone, keep) {
        Ok(text) => {
            print!("{text}");
            0
        }
        Err(why) => {
            eprintln!("reserved-ranges: {why}");
            UNREAD
        }
    }
}

/// The cut, judged before anyone sees it: a cut that would hold what it must not is not printed.
fn cut_text(phone: &Path, keep: &Path) -> Result<String, String> {
    let keep = read_keep(keep)?;
    let bytes = fs::read(phone).map_err(|e| format!("{}: {e}", phone.display()))?;
    let text = render(&bytes, &keep)?;
    let found = judge(&text, &compiled(&text)?, &keep)?.0;
    if found.is_empty() {
        Ok(text)
    } else {
        Err(format!("the cut is not printed: {}", found.join("; ")))
    }
}

fn read_keep(path: &Path) -> Result<Keep, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Keep::parse(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// The cut of the blob, as dts text.
pub fn render(dtb: &[u8], keep: &Keep) -> Result<String, String> {
    let tree = Fdt::new(dtb).map_err(|e| format!("not a device tree blob: {e:?}"))?;
    let root = tree.find_node("/").ok_or("no root node")?;
    let mut out = String::from("/dts-v1/;\n\n");
    for entry in tree.memory_reservations() {
        let _ = writeln!(
            out,
            "/memreserve/ {:#x} {:#x};",
            entry.address() as u64,
            entry.size()
        );
    }
    render_node(root, "/", "/", keep, 0, &mut out);
    Ok(out)
}

fn render_node(node: FdtNode, name: &str, path: &str, keep: &Keep, depth: usize, out: &mut String) {
    let Some(props) = keep.props_of(path) else {
        return;
    };
    let indent = "\t".repeat(depth);
    let _ = writeln!(out, "{indent}{name} {{");
    for property in node
        .properties()
        .filter(|p| props.iter().any(|kept| kept == p.name))
    {
        let value = rendered(property.value);
        let equals = if value.is_empty() { "" } else { " = " };
        let _ = writeln!(out, "{indent}\t{}{equals}{value};", property.name);
    }
    for child in node.children() {
        render_node(
            child,
            child.name,
            &child_path(path, child.name),
            keep,
            depth + 1,
            out,
        );
    }
    let _ = writeln!(out, "{indent}}};");
}

/// A property's bytes as dts: strings, cells or bytes. Each compiles back to the same bytes.
fn rendered(value: &[u8]) -> String {
    if value.is_empty() {
        return String::new();
    }
    let strings = value.strip_suffix(&[0]).filter(|body| {
        body.split(|b| *b == 0)
            .all(|s| !s.is_empty() && s.iter().all(|b| (0x20..0x7f).contains(b)))
    });
    if let Some(body) = strings {
        return body
            .split(|b| *b == 0)
            .map(|s| {
                let text = String::from_utf8_lossy(s)
                    .replace('\\', "\\\\")
                    .replace('"', "\\\"");
                format!("\"{text}\"")
            })
            .collect::<Vec<_>>()
            .join(", ");
    }
    if value.len().is_multiple_of(4) {
        let cells: Vec<String> = value
            .chunks(4)
            .map(|c| format!("0x{:08x}", u32::from_be_bytes([c[0], c[1], c[2], c[3]])))
            .collect();
        return format!("<{}>", cells.join(" "));
    }
    let bytes: Vec<String> = value.iter().map(|b| format!("{b:02x}")).collect();
    format!("[{}]", bytes.join(" "))
}

pub fn check(cut: &Path, keep: &Path, asked: &Asked) -> i32 {
    match read_cut(cut, keep) {
        Ok((found, _)) if !found.is_empty() => {
            for finding in &found {
                asked.say("fail", finding);
            }
            1
        }
        Ok((_, counted)) => {
            asked.say(
                "pass",
                &format!("{counted}, all kept by name; no MAC, serial or IMEI shape"),
            );
            0
        }
        Err(why) => {
            asked.say("skip", &format!("not read: {why}"));
            UNREAD
        }
    }
}

fn read_cut(cut: &Path, keep: &Path) -> Result<(Vec<String>, String), String> {
    let keep = read_keep(keep)?;
    let text = fs::read_to_string(cut).map_err(|e| format!("{}: {e}", cut.display()))?;
    let dtb = compiled(&text)?;
    let (mut found, counted) = judge(&text, &dtb, &keep)?;
    found.extend(missing(&dtb, &keep)?);
    Ok((found, counted))
}

/// The blob dtc makes of the text.
fn compiled(dts: &str) -> Result<Vec<u8>, String> {
    let said = |e: std::io::Error| format!("dtc: {e}");
    let mut child = Command::new("dtc")
        .args(["-q", "-I", "dts", "-O", "dtb", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(said)?;
    let mut input = child.stdin.take().ok_or("dtc: no input")?;
    let text = dts.to_string();
    let writing = std::thread::spawn(move || input.write_all(text.as_bytes()));
    let out = child.wait_with_output().map_err(said)?;
    if !out.status.success() {
        return Err(format!(
            "dtc refuses the text: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    writing
        .join()
        .map_err(|_| "dtc: its input was not written")?
        .map_err(said)?;
    Ok(out.stdout)
}

/// The kept nodes the cut lacks: a node gone from the phone's tree, or a path mistyped.
fn missing(dtb: &[u8], keep: &Keep) -> Result<Vec<String>, String> {
    let tree = Fdt::new(dtb).map_err(|e| format!("not a device tree blob: {e:?}"))?;
    Ok(keep
        .nodes
        .keys()
        .filter(|kept| tree.find_node(kept).is_none())
        .map(|kept| format!("{kept} is in the keep list and missing from the cut"))
        .collect())
}

/// What the cut holds beyond the keep list or shaped like an identifier, and what was read.
pub fn judge(text: &str, dtb: &[u8], keep: &Keep) -> Result<(Vec<String>, String), String> {
    let tree = Fdt::new(dtb).map_err(|e| format!("not a device tree blob: {e:?}"))?;
    let root = tree.find_node("/").ok_or("no root node")?;
    let mut seen = Seen::default();
    seen.walk(root, "/", keep);
    for (number, line) in text.lines().enumerate() {
        for shape in shapes(line) {
            seen.found
                .push(format!("line {}: shaped like {shape}", number + 1));
        }
    }
    let counted = format!("{} nodes, {} properties", seen.nodes, seen.properties);
    Ok((seen.found, counted))
}

#[derive(Default)]
struct Seen {
    nodes: usize,
    properties: usize,
    found: Vec<String>,
}

impl Seen {
    fn walk(&mut self, node: FdtNode, path: &str, keep: &Keep) {
        let Some(props) = keep.props_of(path) else {
            self.found
                .push(format!("{path} is a node the keep list does not name"));
            return;
        };
        self.nodes += 1;
        for property in node.properties() {
            self.properties += 1;
            if !props.iter().any(|kept| kept == property.name) {
                self.found
                    .push(format!("{path}: property {} is not kept", property.name));
            }
            if property.value.len() == 6 {
                self.found.push(format!(
                    "{path}: property {} is six bytes, shaped like a MAC",
                    property.name
                ));
            }
        }
        for child in node.children() {
            self.walk(child, &child_path(path, child.name), keep);
        }
    }
}

/// The identifiers a line of text looks as if it holds.
fn shapes(line: &str) -> Vec<&'static str> {
    let mut found = Vec::new();
    let chars: Vec<char> = line.chars().collect();
    let mac = chars.windows(17).any(|w| {
        w.iter().enumerate().all(|(i, c)| {
            if i % 3 == 2 {
                *c == ':' || *c == '-'
            } else {
                c.is_ascii_hexdigit()
            }
        })
    });
    if mac {
        found.push("a MAC");
    }
    for word in line.split(|c: char| !c.is_ascii_alphanumeric()) {
        let digits = word.chars().filter(char::is_ascii_digit).count();
        let capitals = word.chars().filter(char::is_ascii_uppercase).count();
        if word.len() == 12 && word.chars().all(|c| c.is_ascii_hexdigit()) {
            found.push("a MAC");
        }
        if digits == word.len() && (14..=17).contains(&digits) {
            found.push("an IMEI");
        }
        if (8..=20).contains(&word.len())
            && digits + capitals == word.len()
            && digits >= 3
            && capitals >= 2
        {
            found.push("a serial");
        }
    }
    found
}
