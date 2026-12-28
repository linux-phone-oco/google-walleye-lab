//! `walleye-slot-mark mark` (plan S8 b to d): dump, refuse or mark once, settle, dump, judge, one outcome. It runs
//! as its own systemd unit, so a dropped ssh session does not end it half way.

use crate::judge::{judge_mark, preconditions, Written};
use crate::phone;
use crate::report::{Outcome, Report, DIED, TIMER_NOT_SET};
use crate::tables::{read_disks, Tables};
use crate::walleye::{MARKED_DISK, TIMER_UNIT};
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};

pub struct Run {
    /// Where the disks' nodes are: `/dev`.
    pub disks: PathBuf,
    /// The run folder: before.txt, after.txt, report.txt. It must not exist: one run.
    pub folder: PathBuf,
    pub qbootctl: PathBuf,
}

/// The mark's procedure, in order. The answer is the exit status.
pub fn mark(run: &Run) -> i32 {
    let mut report = match claim_the_run_folder(&run.folder) {
        Ok(report) => report,
        Err(why) => return end_refused(&mut Report::printed(), &[why]),
    };
    let before = match check_the_preconditions(run, &mut report) {
        Ok(before) => before,
        Err(reasons) => return end_refused(&mut report, &reasons),
    };
    if let Err(why) = stop_the_way_out_timer(&mut report) {
        report.reasons(&[why]);
        let timer = leave_the_way_out_timer_running(&mut report);
        return end(&mut report, Outcome::Refused, timer);
    }
    let exited_0 = write_the_mark_once(run, &mut report);
    let after = match read_the_tables_again(run, &mut report) {
        Ok(after) => after,
        Err(why) => return end_died(&mut report, &why),
    };
    let outcome = match judge_the_write(run, &mut report, &before, &after, exited_0) {
        Ok(outcome) => outcome,
        Err(why) => return end_died(&mut report, &why),
    };
    let timer = set_the_way_out_timer_again(&mut report, outcome);
    end(&mut report, outcome, timer)
}

fn claim_the_run_folder(folder: &Path) -> Result<Report, String> {
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(folder)
        .map_err(|e| {
            format!(
                "the run folder {} cannot be made new ({e}): one run per folder, and an earlier one's dumps are kept",
                folder.display()
            )
        })?;
    Report::kept_at(&folder.join("report.txt"))
}

/// Everything that must hold, read before anything is touched: the timer is left as it was on any of these.
fn check_the_preconditions(run: &Run, report: &mut Report) -> Result<Tables, Vec<String>> {
    let one = |why: String| vec![why];
    phone::writable(&run.disks.join(format!("sd{MARKED_DISK}"))).map_err(one)?;
    report.say(format!("ok: sd{MARKED_DISK} is writable"));
    phone::named_on_the_marked_disk(&run.disks)?;
    report.say(format!(
        "ok: by-partlabel, which qbootctl writes through, leads to sd{MARKED_DISK} for the 16 pairs"
    ));
    phone::settle(&run.disks).map_err(one)?;
    let (before, blocks) = read_disks(&run.disks).map_err(one)?;
    before.keep(&run.folder.join("before.txt")).map_err(one)?;
    report.say("ok: before.txt holds the six tables");
    let reasons = preconditions(&before, blocks);
    if !reasons.is_empty() {
        return Err(reasons);
    }
    report.say(format!(
        "ok: sd{MARKED_DISK}'s two GPT copies are whole and equal, the backup at the last block, the 16 pairs on it, \
         boot_a bootable, active and not yet successful"
    ));
    let slot = phone::slot_a(&run.qbootctl).map_err(one)?;
    if !(slot.active && !slot.successful && slot.bootable) {
        return Err(one(format!(
            "qbootctl does not read slot a active, not successful and bootable: {slot:?}"
        )));
    }
    report.say("ok: qbootctl reads slot a active, not successful, bootable");
    match phone::timer_state().map_err(one)?.as_str() {
        "active" => report.say(format!("ok: {TIMER_UNIT}.timer is active")),
        state => {
            return Err(one(format!(
                "{TIMER_UNIT}.timer reads {state:?}, not active: the plan sets it when ssh first answers"
            )))
        }
    }
    Ok(before)
}

fn stop_the_way_out_timer(report: &mut Report) -> Result<(), String> {
    phone::stop_timer()?;
    report.say(format!("ran: {TIMER_UNIT}.timer stopped"));
    Ok(())
}

/// `qbootctl -m a`, once; whether it exited 0. What it came to is read from the flash, not from this.
fn write_the_mark_once(run: &Run, report: &mut Report) -> bool {
    report.say("ran: qbootctl -m a");
    match phone::mark_a(&run.qbootctl) {
        Err(why) => {
            report.say(format!("qbootctl: {why}"));
            false
        }
        Ok(ran) => {
            for line in ran.out.lines().chain(ran.err.lines()) {
                report.say(format!("qbootctl: {line}"));
            }
            report.say(format!("qbootctl: {}", ran.ended()));
            ran.ok()
        }
    }
}

fn read_the_tables_again(run: &Run, report: &mut Report) -> Result<Tables, String> {
    phone::settle(&run.disks)?;
    let (after, _) = read_disks(&run.disks)?;
    after.keep(&run.folder.join("after.txt"))?;
    report.say("ok: after.txt holds the six tables, read from the flash");
    Ok(after)
}

/// The bytes first; a whole mark is MARKED only where qbootctl also succeeded and reads it.
fn judge_the_write(
    run: &Run,
    report: &mut Report,
    before: &Tables,
    after: &Tables,
    exited_0: bool,
) -> Result<Outcome, String> {
    Ok(match judge_mark(before, after)? {
        Written::Other(reasons) => {
            report.reasons(&reasons);
            Outcome::OtherBytesChanged
        }
        // the plan's NOT WRITTEN is a write that failed; a write said done with nothing changed is not understood
        Written::Nothing if exited_0 => {
            report.reasons(&["qbootctl exited 0 and no dumped byte changed".into()]);
            Outcome::Partly
        }
        Written::Nothing => Outcome::NotWritten,
        Written::Partly(reasons) => {
            report.reasons(&reasons);
            Outcome::Partly
        }
        Written::Marked => {
            let read = phone::slot_a(&run.qbootctl);
            match read {
                Ok(slot) if exited_0 && slot.successful => {
                    report
                        .say("ok: both copies hold the mark, and qbootctl reads slot a successful");
                    Outcome::Marked
                }
                other => {
                    report.reasons(&[format!(
                        "both copies hold the mark, but qbootctl's write exited {} and its read says {other:?}",
                        if exited_0 { "0" } else { "not 0" }
                    )]);
                    Outcome::Partly
                }
            }
        }
    })
}

/// After a refusal that may have touched the timer: it runs as before, or it is set again. Whether it does.
fn leave_the_way_out_timer_running(report: &mut Report) -> bool {
    if phone::timer_state().is_ok_and(|state| state == "active") {
        report.say(format!("timer: {TIMER_UNIT}.timer is still active"));
        return true;
    }
    set_the_way_out_timer(report)
}

/// Whether the timer is as the plan wants it for this outcome.
fn set_the_way_out_timer_again(report: &mut Report, outcome: Outcome) -> bool {
    if !outcome.sets_the_timer_again() {
        report.say(format!(
            "timer: {TIMER_UNIT}.timer stays stopped. Do not run again, do not restart; keep the dumps; lc-w-o and the Top"
        ));
        return true;
    }
    set_the_way_out_timer(report)
}

fn set_the_way_out_timer(report: &mut Report) -> bool {
    match phone::set_timer() {
        Ok(()) => {
            report.say(format!("timer: {TIMER_UNIT}.timer is set again"));
            true
        }
        Err(why) => {
            report.say(format!(
                "timer: NOT SET AGAIN, set it by hand or restart by hand: {why}"
            ));
            false
        }
    }
}

fn end(report: &mut Report, outcome: Outcome, timer_as_planned: bool) -> i32 {
    if timer_as_planned {
        report.say(format!("OUTCOME {}", outcome.words()));
        outcome.code()
    } else {
        report.say(format!("OUTCOME {}, TIMER NOT SET", outcome.words()));
        TIMER_NOT_SET
    }
}

/// A refusal before the timer was touched.
fn end_refused(report: &mut Report, reasons: &[String]) -> i32 {
    report.reasons(reasons);
    end(report, Outcome::Refused, true)
}

fn end_died(report: &mut Report, why: &str) -> i32 {
    report.say(format!("why: {why}"));
    report.say(format!(
        "DIED after the mark was asked: the outcome is not known. {TIMER_UNIT}.timer stays stopped. Do not run again, \
         do not restart; keep the dumps; lc-w-o and the Top"
    ));
    DIED
}
