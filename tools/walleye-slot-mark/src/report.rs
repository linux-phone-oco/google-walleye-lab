//! The run's report: every line in the run folder and on stdout (the unit's journal), as it happens, so a run that
//! died leaves what it had done. Its last line is `OUTCOME NAME`, with `, TIMER NOT SET` where the way-out timer
//! should run and does not; a report without one died.

use std::fs::File;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

/// The one outcome a run of the mark ends in (plan S8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// qbootctl exited 0, both copies hold the mark and nothing else changed, and qbootctl reads it.
    Marked,
    /// The dumped bytes are as before the mark.
    NotWritten,
    /// A precondition failed: nothing was run that writes, and the timer is as it was.
    Refused,
    /// The mark was asked and is not whole, or what happened is not confirmed: the timer stays stopped.
    Partly,
    /// A byte changed that the mark may not change: the timer stays stopped.
    OtherBytesChanged,
}

/// The exit status of a run that could not finish after the mark was asked: the outcome is not known.
pub const DIED: i32 = 70;
/// The exit status where the way-out timer should run and could not be set: the last line says so beside the outcome.
pub const TIMER_NOT_SET: i32 = 5;
/// The exit status of a refusal, and of a judge that says stop.
pub const STOP: i32 = 6;

impl Outcome {
    pub fn words(self) -> &'static str {
        match self {
            Outcome::Marked => "MARKED",
            Outcome::NotWritten => "NOT WRITTEN",
            Outcome::Refused => "REFUSED",
            Outcome::Partly => "PARTLY",
            Outcome::OtherBytesChanged => "OTHER BYTES CHANGED",
        }
    }

    /// Status 1 is left to a command line that was not understood.
    pub fn code(self) -> i32 {
        match self {
            Outcome::Marked => 0,
            Outcome::NotWritten => 2,
            Outcome::Partly => 3,
            Outcome::OtherBytesChanged => 4,
            Outcome::Refused => STOP,
        }
    }

    /// The way-out timer is set again only where nothing is half done (plan S8).
    pub fn sets_the_timer_again(self) -> bool {
        matches!(self, Outcome::Marked | Outcome::NotWritten)
    }
}

pub struct Report(Option<File>);

impl Report {
    /// On stdout alone.
    pub fn printed() -> Report {
        Report(None)
    }

    /// Also kept in a new file only its owner reads.
    pub fn kept_at(path: &Path) -> Result<Report, String> {
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(path)
            .map(|f| Report(Some(f)))
            .map_err(|e| format!("{}: {e}", path.display()))
    }

    /// The file first: a closed stdout must not cost the report its line, nor stop the run.
    pub fn say(&mut self, line: impl AsRef<str>) {
        let line = line.as_ref();
        if let Some(file) = &mut self.0 {
            if let Err(e) = writeln!(file, "{line}").and_then(|()| file.sync_data()) {
                let _ = writeln!(
                    std::io::stderr(),
                    "walleye-slot-mark: the report cannot be written: {e}"
                );
            }
        }
        let _ = writeln!(std::io::stdout(), "{line}");
    }

    pub fn reasons(&mut self, reasons: &[String]) {
        for reason in reasons {
            self.say(format!("why: {reason}"));
        }
    }
}
