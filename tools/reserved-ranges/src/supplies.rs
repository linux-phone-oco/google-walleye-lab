//! The voltages a node of ours asks for, held to the ones the phone's node asks for: on each
//! side every `*-supply` is followed to its regulator, whose `regulator-min-microvolt` and
//! `regulator-max-microvolt` are read. Both directions: a supply only one side names fails.
//! Voltages alone are judged, not which rail is wired: another rail of the same voltage passes.

use crate::dtb::is_available;
use crate::{Asked, UNREAD};
use fdt::node::FdtNode;
use fdt::Fdt;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub struct Files {
    pub ours: PathBuf,
    pub ours_node: String,
    pub phone: PathBuf,
    pub phone_node: String,
    pub asked: Asked,
}

/// The lowest and highest microvolts a supply's regulator may give, or why they are not read.
pub type Volts = Result<(usize, usize), String>;

#[derive(Debug, PartialEq, Eq)]
pub enum Node {
    Disabled,
    Enabled(BTreeMap<String, Volts>),
}

/// The supplies of the node at `path`.
pub fn read(dtb: &[u8], path: &str) -> Result<Node, String> {
    let tree = Fdt::new(dtb).map_err(|e| format!("not a device tree blob: {e:?}"))?;
    let node = tree
        .find_node(path)
        .ok_or_else(|| format!("no node {path}"))?;
    if !is_available(&node) {
        return Ok(Node::Disabled);
    }
    Ok(Node::Enabled(
        node.properties()
            .filter(|p| p.name.ends_with("-supply"))
            .map(|p| (p.name.to_string(), volts(&tree, p.as_usize())))
            .collect(),
    ))
}

fn volts(tree: &Fdt, phandle: Option<usize>) -> Volts {
    let regulator = phandle
        .and_then(|p| u32::try_from(p).ok())
        .and_then(|p| tree.find_phandle(p))
        .ok_or("names no node")?;
    Ok((
        microvolts(regulator, "regulator-min-microvolt")?,
        microvolts(regulator, "regulator-max-microvolt")?,
    ))
}

fn microvolts(regulator: FdtNode, property: &str) -> Result<usize, String> {
    regulator
        .property(property)
        .and_then(|p| p.as_usize())
        .ok_or_else(|| format!("{} says no {property}", regulator.name))
}

/// Every supply either side names, with whether ours is the phone's and what was read.
pub fn judge(
    ours: &BTreeMap<String, Volts>,
    phone: &BTreeMap<String, Volts>,
) -> Vec<(bool, String)> {
    let mut names: Vec<&String> = ours.keys().chain(phone.keys()).collect();
    names.sort();
    names.dedup();
    names
        .into_iter()
        .map(|name| match (ours.get(name), phone.get(name)) {
            (Some(Ok(a)), Some(Ok(b))) if a == b => {
                (true, format!("{name}: {} uV, as the phone's", span(*a)))
            }
            (Some(a), Some(b)) => (
                false,
                format!("{name}: ours {}, the phone's {}", said(a), said(b)),
            ),
            (Some(_), None) => (
                false,
                format!("{name}: the phone's node names no such supply"),
            ),
            (None, _) => (
                false,
                format!("{name}: the phone's node names it, ours does not"),
            ),
        })
        .collect()
}

fn span((low, high): (usize, usize)) -> String {
    format!("{low}..{high}")
}

fn said(volts: &Volts) -> String {
    match volts {
        Ok(read) => format!("{} uV", span(*read)),
        Err(why) => format!("not read ({why})"),
    }
}

pub fn run(files: &Files) -> i32 {
    match judge_files(files) {
        Ok(code) => code,
        Err(why) => {
            files.asked.say("skip", &format!("not read: {why}"));
            UNREAD
        }
    }
}

fn read_file(dtb: &Path, node: &str) -> Result<Node, String> {
    let bytes = fs::read(dtb).map_err(|e| format!("{}: {e}", dtb.display()))?;
    read(&bytes, node).map_err(|e| format!("{}: {e}", dtb.display()))
}

fn judge_files(files: &Files) -> Result<i32, String> {
    let ours = read_file(&files.ours, &files.ours_node)?;
    let phone = read_file(&files.phone, &files.phone_node)?;
    let say = |word: &str, detail: &str| files.asked.say(word, detail);
    let Node::Enabled(ours) = ours else {
        say(
            "skip",
            &format!("our {} is not enabled: it sets no voltage", files.ours_node),
        );
        return Ok(0);
    };
    let Node::Enabled(phone) = phone else {
        say(
            "fail",
            &format!("the phone's {} is not enabled", files.phone_node),
        );
        return Ok(1);
    };
    let judged = judge(&ours, &phone);
    for (right, detail) in &judged {
        say(if *right { "pass" } else { "fail" }, detail);
    }
    let wrong = judged.iter().filter(|(right, _)| !right).count();
    Ok(if judged.is_empty() {
        say("fail", "neither node names a supply");
        1
    } else if wrong > 0 {
        say(
            "fail",
            &format!("{wrong} of {} supplies are not the phone's", judged.len()),
        );
        1
    } else {
        say(
            "pass",
            &format!("all {} supplies are the phone's", judged.len()),
        );
        0
    })
}
