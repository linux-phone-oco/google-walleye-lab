//! A host command, run as argv (never through a shell): it ends the step when it fails.

use std::fs::File;
use std::path::Path;
use std::process::{Command, Stdio};

fn said(command: &Command) -> String {
    let mut words = vec![command.get_program().to_string_lossy().into_owned()];
    words.extend(command.get_args().map(|a| a.to_string_lossy().into_owned()));
    words.join(" ")
}

/// Run it; its output goes where this program's goes.
pub fn ran(command: &mut Command) -> Result<(), String> {
    let status = command
        .status()
        .map_err(|e| format!("{}: {e}", said(command)))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{}: {status}", said(command)))
    }
}

/// Run it with both streams kept in `log`; a failure names the log.
pub fn logged(command: &mut Command, log: &Path) -> Result<(), String> {
    let file = File::create(log).map_err(|e| format!("{}: {e}", log.display()))?;
    let err = file
        .try_clone()
        .map_err(|e| format!("{}: {e}", log.display()))?;
    ran(command
        .stdin(Stdio::null())
        .stdout(Stdio::from(file))
        .stderr(Stdio::from(err)))
    .map_err(|why| format!("{why}: see {}", log.display()))
}

/// Run it and give back its standard output.
pub fn answer(command: &mut Command) -> Result<String, String> {
    let out = command
        .stderr(Stdio::inherit())
        .output()
        .map_err(|e| format!("{}: {e}", said(command)))?;
    if !out.status.success() {
        return Err(format!("{}: {}", said(command), out.status));
    }
    String::from_utf8(out.stdout).map_err(|e| format!("{}: {e}", said(command)))
}
