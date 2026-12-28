//! The commands that write nothing on the phone: the restart judge (plan S9), a dump of the six tables, and the
//! judges on dumps kept in files (plan S2 b, S4, and S8 read again).

use crate::judge::{
    judge_flash, judge_mark, judge_restart, layout_check, slot_differences, Written,
};
use crate::phone;
use crate::report::{Outcome, Report, STOP};
use crate::tables::{read_disks, Tables};
use std::path::Path;

/// The exit status of a judge that could not read what it judges.
pub const UNREAD: i32 = 64;

/// `JUDGE PASS` (exit 0) or the reasons and `JUDGE STOP` (exit 6).
fn verdict(report: &mut Report, reasons: &[String]) -> i32 {
    report.reasons(reasons);
    if reasons.is_empty() {
        report.say("JUDGE PASS");
        0
    } else {
        report.say("JUDGE STOP");
        STOP
    }
}

fn unread(why: String) -> i32 {
    eprintln!("walleye-slot-mark: {why}");
    UNREAD
}

fn read_and_keep(disks: &Path, out: &Path) -> Result<Tables, String> {
    phone::settle(disks)?;
    let (tables, _) = read_disks(disks)?;
    tables.keep(out)?;
    Ok(tables)
}

/// The six tables, read from the flash into `out`.
pub fn dump(disks: &Path, out: &Path) -> i32 {
    match read_and_keep(disks, out) {
        Ok(_) => {
            println!("ok: {} holds the six tables", out.display());
            0
        }
        Err(why) => unread(why),
    }
}

/// Plan S9: the tables as they are now, kept in `out`, against S8's after-dumps.
pub fn restart(disks: &Path, against: &Path, out: &Path) -> i32 {
    let read = Tables::load(against).and_then(|before| Ok((before, read_and_keep(disks, out)?)));
    match read {
        Ok((before, now)) => verdict(&mut Report::printed(), &judge_restart(&before, &now)),
        Err(why) => unread(why),
    }
}

/// Plan S2 b. The slot bits the two copies differ in are said before the verdict, and do not stop it.
pub fn check(dumps: &Path) -> i32 {
    match Tables::load(dumps) {
        Ok(tables) => {
            let mut report = Report::printed();
            for line in slot_differences(&tables) {
                report.say(line);
            }
            verdict(&mut report, &layout_check(&tables))
        }
        Err(why) => unread(why),
    }
}

/// Which judge `judge KIND` asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Judge {
    Flash,
    Mark,
    Restart,
}

impl Judge {
    pub const WORDS: &'static [&'static str] = &["flash", "mark", "restart"];
    pub fn of(word: &str) -> Option<Judge> {
        match word {
            "flash" => Some(Judge::Flash),
            "mark" => Some(Judge::Mark),
            "restart" => Some(Judge::Restart),
            _ => None,
        }
    }
}

/// Two kept dumps, judged.
pub fn judge(kind: Judge, before: &Path, after: &Path) -> i32 {
    let (before, after) = match Tables::load(before).and_then(|b| Ok((b, Tables::load(after)?))) {
        Ok(both) => both,
        Err(why) => return unread(why),
    };
    let mut report = Report::printed();
    match kind {
        Judge::Flash => verdict(&mut report, &judge_flash(&before, &after)),
        Judge::Restart => verdict(&mut report, &judge_restart(&before, &after)),
        Judge::Mark => {
            let outcome = match judge_mark(&before, &after) {
                Err(why) => return unread(why),
                Ok(Written::Marked) => Outcome::Marked,
                Ok(Written::Nothing) => Outcome::NotWritten,
                Ok(Written::Partly(reasons)) => {
                    report.reasons(&reasons);
                    Outcome::Partly
                }
                Ok(Written::Other(reasons)) => {
                    report.reasons(&reasons);
                    Outcome::OtherBytesChanged
                }
            };
            report.say(format!("BYTES {}", outcome.words()));
            outcome.code()
        }
    }
}
