//! Boot-to-login as a run's install.log holds it, read the same way for either root (item walleye-debian-root-boots-and-reports): the host's clock from
//! `switch_root` to the first ssh answer, which every run's log has (image-install tries ssh every few seconds, so it is coarse: a bound), and, where the
//! root's check said its `reading login` line, the start of the sshd listener after `switch_root`, on the kernel's clock. The line holds the kernel's time it
//! was read at and the log the run's time it was said at, so the one gives where the kernel's clock stands against the run's. A log stamps a try's lines
//! when the try ends, so each line places `switch_root` too early by the time from its read to its try's end: the latest place any line gives is taken,
//! and `after_switch_root_s` is an upper bound, by under a second where one try answered at once, by up to the try's waits where each one waited.

/// The sshd listener as the `reading login` line that places `switch_root` latest said it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sshd {
    /// seconds of kernel time the listener started at
    pub started_s: f64,
    /// seconds of kernel time `switch_root` was sent at
    pub switch_root_s: f64,
}

impl Sshd {
    pub fn after_switch_root_s(&self) -> f64 {
        self.started_s - self.switch_root_s
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LoginTime {
    /// seconds of the run from `switch_root` sent to the first ssh answer of the root
    pub first_answer_s: f64,
    /// `None` where no line said the listener's start
    pub sshd: Option<Sshd>,
}

/// The run's time and the words of one line of the log's main thread (`[  63.9 s] > switch_root ...`); the second thread's lines are not read.
fn line(text: &str) -> Option<(f64, &str)> {
    let (at, said) = text.strip_prefix('[')?.split_once(" s] ")?;
    Some((at.trim().parse().ok()?, said))
}

/// The seconds of the kernel's clock in `reading login: sshd listener started at S s of kernel time, read at U s`.
fn reading(said: &str) -> Option<(f64, f64)> {
    let rest = said.strip_prefix("< reading login: sshd listener started at ")?;
    let (started, rest) = rest.split_once(" s of kernel time, read at ")?;
    Some((
        started.parse().ok()?,
        rest.strip_suffix(" s")?.parse().ok()?,
    ))
}

pub fn of(log: &str) -> Result<LoginTime, String> {
    let lines = || log.lines().filter_map(line);
    let mut sent = lines().filter(|(_, said)| said.starts_with("> switch_root "));
    let (at, _) = sent.next().ok_or("no switch_root line in the log")?;
    if sent.next().is_some() {
        return Err("more than one switch_root line: give one run's part of the log".into());
    }
    let (answered, _) = lines()
        .find(|(t, said)| *t >= at && *said == "< connect root answered")
        .ok_or("the root's ssh never answered in this log")?;
    let sshd = lines()
        .filter_map(|(t, said)| Some((t, reading(said)?)))
        .map(|(t, (started_s, read_s))| Sshd {
            started_s,
            switch_root_s: at - (t - read_s),
        })
        .max_by(|a, b| a.switch_root_s.total_cmp(&b.switch_root_s));
    Ok(LoginTime {
        first_answer_s: answered - at,
        sshd,
    })
}
