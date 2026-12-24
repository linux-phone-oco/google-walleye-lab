//! The judgement: a line per sign in lpoco-health's form, `pass|fail|skip TEST COMPONENT detail` (lab-tools
//! health/suite/lib.sh `say`). A number that was not read is `skip` with why, never `fail`.

use crate::phone::{Display, Reading};
use crate::power_mode::{PowerMode, ANDROID_SCREEN_ON, DISPLAY_ON, SLEEP_OUT};
use std::fmt;

/// linux-phone-oco/docs' component id of the display panel.
const COMPONENT: &str = "display-panel";
/// The DSI error worker's line in the kernel log (dsi_host.c:1575).
pub const DSI_ERROR_LINE: &str = "dsi_err_worker: status=";
/// How far from the mode's refresh the rate may be, as a part of it: runs 52 and 53 read 59.2 of 60; the known
/// failure, no tearing-effect pulse at the pingpong, reads about half.
const TOLERANCE: f64 = 0.1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Pass,
    Fail,
    Skip,
}

impl Outcome {
    fn word(self) -> &'static str {
        match self {
            Outcome::Pass => "pass",
            Outcome::Fail => "fail",
            Outcome::Skip => "skip",
        }
    }

    fn of(good: bool) -> Outcome {
        if good {
            Outcome::Pass
        } else {
            Outcome::Fail
        }
    }
}

/// One sign's finding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub outcome: Outcome,
    pub test: &'static str,
    pub detail: String,
}

impl fmt::Display for Line {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let detail = self.detail.replace('\n', " ");
        write!(
            f,
            "{} {} {COMPONENT} {detail}",
            self.outcome.word(),
            self.test
        )
    }
}

/// Good or not with what was counted, or why it was not.
type Judged = Result<(bool, String), String>;

fn line(test: &'static str, judged: Judged) -> Line {
    let (outcome, detail) = match judged {
        Ok((good, detail)) => (Outcome::of(good), detail),
        Err(why) => (Outcome::Skip, format!("not measured: {why}")),
    };
    Line {
        outcome,
        test,
        detail,
    }
}

fn vsync_rate(r: &Reading) -> Judged {
    let refresh = f64::from(*r.refresh.as_ref()?);
    let (before, after) = r.window.as_ref()?;
    let seconds = after.uptime - before.uptime;
    if seconds <= 0.0 {
        return Err("the uptime did not advance between the two counts".into());
    }
    let counted = after.vsync - before.vsync;
    let rate = counted as f64 / seconds;
    Ok((
        (rate - refresh).abs() <= refresh * TOLERANCE,
        format!("{rate:.0} vsync/s ({counted} in {seconds:.2} s), the mode is {refresh:.0} Hz"),
    ))
}

fn underruns(r: &Reading) -> Judged {
    let now = r.now.as_ref()?;
    Ok((
        now.underrun == 0,
        format!(
            "the encoder counts {} underruns since the display driver came up",
            now.underrun
        ),
    ))
}

fn power_mode(r: &Reading) -> Judged {
    match r.power_mode.as_ref()? {
        PowerMode::Read(mode) => {
            let on = |bit: u8| if mode & bit != 0 { "" } else { "NOT " };
            Ok((
                *mode == ANDROID_SCREEN_ON,
                format!(
                    "the panel answers 0x{mode:02x}: display {}on, {}out of sleep (wanted 0x{ANDROID_SCREEN_ON:02x})",
                    on(DISPLAY_ON),
                    on(SLEEP_OUT)
                ),
            ))
        }
        PowerMode::Unprepared => {
            Err("the panel is not prepared: the driver does not ask it".into())
        }
        PowerMode::Unread { rc } => Err(format!("the DSI read returned {rc}")),
    }
}

/// Whether the log still starts at the boot (`[    0.000000] ...`): the ring buffer drops its oldest lines first.
fn from_the_boot(log: &str) -> bool {
    let first_stamp = log
        .lines()
        .next()
        .and_then(|l| l.strip_prefix('[')?.split_once(']'))
        .and_then(|(stamp, _)| stamp.trim().parse::<f64>().ok());
    first_stamp == Some(0.0)
}

/// The DSI errors of this boot's kernel log. An error that is there fails, lit or not: a fault can leave the display dark.
/// None counts as none only while the display is lit and in a log that still starts at the boot.
fn dsi_errors(log: &str, lit: Result<(), &String>) -> Judged {
    let n = log.lines().filter(|l| l.contains(DSI_ERROR_LINE)).count();
    let counted = |good| Ok((good, format!("{n} DSI error lines in the kernel log")));
    if n > 0 {
        return counted(false);
    }
    lit.map_err(Clone::clone)?;
    if log.trim().is_empty() {
        return Err("no kernel log to read".into());
    }
    if !from_the_boot(log) {
        return Err("the kernel log no longer starts at the boot: older lines are gone".into());
    }
    counted(true)
}

/// The four signs' lines. A display that was not read gives four skips, unless the log holds a DSI error.
pub fn judge(display: &Display, log: &str) -> [Line; 4] {
    let lit = |sign: &dyn Fn(&Reading) -> Judged| match display {
        Display::Lit(reading) => sign(reading),
        Display::NotRead(why) => Err(why.clone()),
    };
    let is_lit = match display {
        Display::Lit(_) => Ok(()),
        Display::NotRead(why) => Err(why),
    };
    [
        line("glass-vsync-rate", lit(&vsync_rate)),
        line("glass-underruns", lit(&underruns)),
        line("glass-dsi-errors", dsi_errors(log, is_lit)),
        line("glass-power-mode", lit(&power_mode)),
    ]
}
