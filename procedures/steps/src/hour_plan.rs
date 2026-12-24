//! The hour's plan of an image (research/walleye-bootimage/2026-12-24-proven-5/install-hour.toml), made from the pack's own plan (install.toml: one start from
//! memory, the report, the way back) and the hour's own text (hour-check.toml.txt: wait for the hour, run the health suite again, say what it said). What
//! judges a verdict is not the hour's: its check is the hour's text and then the pack's own check, so that text is written once, in device.toml's
//! [install.root] check, which image-install writes into the pack's plan.

use toml::{Table, Value};

/// The check a line of a plan, or of the hour's text, declares: read as TOML reads it, whichever way it is quoted.
fn check_in(line: &str) -> Option<String> {
    if !line.starts_with("check = ") {
        return None;
    }
    let table: Table = line.parse().ok()?;
    table.get("check")?.as_str().map(str::to_string)
}

/// The pack's plan with two lines changed: its check is the hour's text and then its own, and that check's wait is `wait_s`. A text that does not hold
/// exactly one of each line is refused.
pub fn of(pack_plan: &str, hour: &str, wait_s: u32) -> Result<String, String> {
    fn only<T>(mut found: impl Iterator<Item = T>, what: &str) -> Result<T, String> {
        match (found.next(), found.next()) {
            (Some(one), None) => Ok(one),
            _ => Err(format!("not exactly one line of {what}")),
        }
    }
    let waits = |line: &&str| line.starts_with("check_wait = ");
    let own = only(
        hour.lines().filter_map(check_in),
        "`check` in the hour's text",
    )?;
    let packs = only(
        pack_plan.lines().filter_map(check_in),
        "`check` in the pack's plan",
    )?;
    only(
        pack_plan.lines().filter(waits),
        "`check_wait` in the pack's plan",
    )?;
    let check = format!("check = {}", Value::String(format!("{own} && {packs}")));
    let lines: Vec<String> = pack_plan
        .split('\n')
        .map(|line| {
            if check_in(line).is_some() {
                check.clone()
            } else if waits(&line) {
                format!("check_wait = {wait_s}")
            } else {
                line.to_string()
            }
        })
        .collect();
    Ok(lines.join("\n"))
}
