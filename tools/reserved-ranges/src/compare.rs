//! The judgement, in both directions: every range of ours lies inside a range the phone
//! reserves (or is an exception said why), and every range the phone reserves is reserved by
//! ours.

use crate::data::{self, Row, Rows};
use crate::dtb::{self, Ram, Range};
use crate::{Asked, UNREAD};
use std::fs;
use std::path::{Path, PathBuf};

pub struct Files {
    pub ours: PathBuf,
    pub phone: PathBuf,
    pub exceptions: Option<PathBuf>,
    pub known_gap: Option<PathBuf>,
    pub asked: Asked,
}

#[derive(Debug, Default)]
pub struct Verdict {
    /// What is wrong with a range of ours, or with the inputs.
    pub faults: Vec<String>,
    /// The parts of the phone's ranges that ours leave free, named by the phone's node.
    pub uncovered: Vec<Range>,
    /// Ranges of ours that stand by an exception.
    pub excepted: Vec<String>,
    /// Exception rows no range of ours is.
    pub unused: Vec<String>,
    /// Ranges of ours the kernel maps where the phone marks them `no-map`: said, not judged.
    pub mapped: Vec<String>,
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

fn judge_files(files: &Files) -> Result<i32, String> {
    let ours = read_dtb(&files.ours)?;
    let phone = read_dtb(&files.phone)?;
    let exceptions = read_rows(files.exceptions.as_deref())?;
    let gap = read_rows(files.known_gap.as_deref())?;
    let verdict = judge(&ours, &phone, &exceptions.rows);
    say_context(&files.asked, &verdict, &ours, &phone);
    Ok(if gap.builds.contains(&files.asked.label) {
        say_against_gap(&files.asked, &verdict, &gap.rows)
    } else {
        say_verdict(&files.asked, &verdict, &ours, &phone)
    })
}

fn read_dtb(path: &Path) -> Result<Ram, String> {
    let bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    dtb::read(&bytes).map_err(|e| format!("{}: {e}", path.display()))
}

fn read_rows(path: Option<&Path>) -> Result<Rows, String> {
    let Some(path) = path else {
        return Ok(Rows::default());
    };
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    data::parse(&text).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn judge(ours: &Ram, phone: &Ram, exceptions: &[Row]) -> Verdict {
    let mut out = Verdict::default();
    for (what, empty) in [
        ("our dtb reserves no range", ours.reserved.is_empty()),
        (
            "the phone's dtb reserves no range",
            phone.reserved.is_empty(),
        ),
        (
            "the phone's dtb says no memory bank",
            phone.banks.is_empty(),
        ),
    ] {
        if empty {
            out.faults.push(what.into());
        }
    }
    if !out.faults.is_empty() {
        return out;
    }
    out.faults
        .extend(ours.faults.iter().map(|why| format!("our dtb: {why}")));
    out.faults.extend(
        phone
            .faults
            .iter()
            .map(|why| format!("the phone's dtb: {why}")),
    );
    for range in ours.reserved.iter().filter(|r| r.entry == 1) {
        // drivers/of/of_reserved_mem.c, __reserved_mem_reserve_reg
        out.faults.push(format!(
            "{} has more than one reg entry: the kernel reserves only the first",
            range.node
        ));
    }
    for (number, range) in ours.reserved.iter().enumerate() {
        judge_one_of_ours(range, phone, exceptions, &mut out);
        for other in &ours.reserved[number + 1..] {
            if range.overlaps(other) {
                out.faults
                    .push(format!("{} overlaps {}", said(range), said(other)));
            }
        }
    }
    for reserved in &phone.reserved {
        out.uncovered.extend(free_parts(reserved, &ours.reserved));
    }
    out.uncovered.sort_by_key(|r| r.start);
    out.unused = exceptions
        .iter()
        .filter(|row| !ours.reserved.iter().any(|r| same(r, &row.range)))
        .map(|row| said(&row.range))
        .collect();
    out
}

fn judge_one_of_ours(range: &Range, phone: &Ram, exceptions: &[Row], out: &mut Verdict) {
    if !phone.banks.iter().any(|bank| bank.contains(range)) {
        out.faults
            .push(format!("{} is outside the phone's memory", said(range)));
    }
    let touched: Vec<&Range> = phone
        .reserved
        .iter()
        .filter(|p| p.overlaps(range))
        .collect();
    for held in &touched {
        if range.reusable && !held.reusable {
            out.faults.push(format!(
                "{} is reusable, ordinary memory until a driver claims it, and the phone's {} is not",
                said(range),
                said(held)
            ));
        }
        if held.no_map && !range.no_map {
            out.mapped
                .push(format!("{} over the phone's {}", said(range), said(held)));
        }
    }
    match exceptions.iter().find(|row| same(range, &row.range)) {
        // another processor writes it: the kernel must neither map it nor hand it out
        Some(_) if touched.is_empty() && (!range.no_map || range.reusable) => out.faults.push(
            format!(
                "{} stands by an exception and must be no-map and not reusable, kept from the kernel",
                said(range)
            ),
        ),
        Some(row) if touched.is_empty() => out.excepted.push(format!(
            "{}: {} ({})",
            said(range),
            row.reason,
            row.source
        )),
        Some(_) => out.faults.push(format!(
            "{} stands by an exception, which is for ranges the phone does not reserve, and it covers {}",
            said(range),
            said(touched[0])
        )),
        None if touched.iter().any(|p| p.contains(range)) => {}
        None if touched.is_empty() => out.faults.push(format!(
            "{} is no range the phone reserves",
            said(range)
        )),
        None => out.faults.push(format!(
            "{} straddles the phone's {}",
            said(range),
            said(touched[0])
        )),
    }
}

/// The parts of `reserved` no range of `ours` takes.
fn free_parts(reserved: &Range, ours: &[Range]) -> Vec<Range> {
    let mut taken: Vec<&Range> = ours.iter().filter(|r| r.overlaps(reserved)).collect();
    taken.sort_by_key(|r| r.start);
    let free = |start: u64, end: u64| Range {
        start,
        size: end - start,
        ..reserved.clone()
    };
    let mut parts = Vec::new();
    let mut from = reserved.start;
    for range in taken {
        if range.start > from {
            parts.push(free(from, range.start));
        }
        from = from.max(range.end());
    }
    if from < reserved.end() {
        parts.push(free(from, reserved.end()));
    }
    parts
}

fn same(a: &Range, b: &Range) -> bool {
    a.start == b.start && a.size == b.size
}

pub fn said(range: &Range) -> String {
    format!("{} {:#x}+{:#x}", range.node, range.start, range.size)
}

fn say_context(asked: &Asked, verdict: &Verdict, ours: &Ram, phone: &Ram) {
    for row in &verdict.excepted {
        asked.say("pass", &format!("by exception, {row}"));
    }
    for row in &verdict.unused {
        asked.say("skip", &format!("exception {row} is no range of this dtb"));
    }
    for line in &verdict.mapped {
        asked.say(
            "skip",
            &format!("not judged: ours is mapped where the phone says no-map, {line}"),
        );
    }
    for (whose, unplaced) in [("our", &ours.unplaced), ("the phone's", &phone.unplaced)] {
        if !unplaced.is_empty() {
            asked.say(
                "skip",
                &format!(
                    "{whose} reservations without an address are not compared: {}",
                    unplaced.join(", ")
                ),
            );
        }
    }
}

fn say_verdict(asked: &Asked, verdict: &Verdict, ours: &Ram, phone: &Ram) -> i32 {
    for fault in &verdict.faults {
        asked.say("fail", fault);
    }
    for part in &verdict.uncovered {
        asked.say("fail", &free_said(part));
    }
    if verdict.faults.is_empty() && verdict.uncovered.is_empty() {
        asked.say(
            "pass",
            &format!(
                "our {} ranges are the phone's {} or excepted, and none of the phone's is free in ours",
                ours.reserved.len(),
                phone.reserved.len()
            ),
        );
        0
    } else {
        asked.say(
            "fail",
            &format!(
                "{} ranges of the phone free in ours, {} other faults",
                verdict.uncovered.len(),
                verdict.faults.len()
            ),
        );
        1
    }
}

/// A build the known gap lists: exactly the gap's ranges free and nothing else wrong is a known
/// failure; anything else is a failure, a gap that closed or grew included.
fn say_against_gap(asked: &Asked, verdict: &Verdict, gap: &[Row]) -> i32 {
    let new: Vec<String> = verdict
        .faults
        .iter()
        .cloned()
        .chain(
            verdict
                .uncovered
                .iter()
                .filter(|part| !gap.iter().any(|row| same(part, &row.range)))
                .map(free_said),
        )
        .collect();
    let closed: Vec<String> = gap
        .iter()
        .filter(|row| !verdict.uncovered.iter().any(|part| same(part, &row.range)))
        .map(|row| {
            format!(
                "the known gap names {}, which is not free here: take the row out",
                said(&row.range)
            )
        })
        .collect();
    for part in &verdict.uncovered {
        if let Some(row) = gap.iter().find(|row| same(part, &row.range)) {
            asked.say(
                "known-fail",
                &format!("{} - {} ({})", free_said(part), row.reason, row.source),
            );
        }
    }
    for line in new.iter().chain(&closed) {
        asked.say("fail", line);
    }
    if new.is_empty() && closed.is_empty() {
        asked.say(
            "known-fail",
            &format!(
                "{} ranges of the phone free in ours, exactly those the known gap names",
                gap.len()
            ),
        );
        0
    } else {
        1
    }
}

fn free_said(part: &Range) -> String {
    format!(
        "{:#x}+{:#x} of the phone's {} is free RAM in ours",
        part.start, part.size, part.node
    )
}
