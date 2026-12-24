//! The petter's line made from the declaration is one the released petter takes, and the lease the host keeps fits
//! it. The line is read by the petter's own declaration.

use crate::facts::Facts;
use lpoco_lease_petter::cli::line;

pub fn agrees(facts: &Facts) -> Result<(), String> {
    let words = facts.petter_line();
    let line = line(&words[1..]).map_err(|e| format!("the petter's line {words:?}: {e}"))?;
    let table = format!("[install.lease.{}]", facts.image);
    if facts.lease.reach >= line.limits.lease_ahead_s() {
        return Err(format!(
            "{table} reach {} s is not short of the {} s the petter takes",
            facts.lease.reach,
            line.limits.lease_ahead_s()
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// The lab's own manifest.
    fn facts() -> Facts {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../device.toml");
        let text = std::fs::read_to_string(path).unwrap();
        Facts::of(Path::new("/lab/device.toml"), &text).unwrap()
    }

    #[test]
    fn the_labs_petter_line_and_lease_agree() {
        agrees(&facts()).unwrap();
    }

    #[test]
    fn a_lease_the_petter_would_refuse_and_bounds_that_cannot_fall_back_are_refused() {
        let good = facts();
        let other = |change: fn(&mut Facts)| {
            let mut f = good.clone();
            change(&mut f);
            agrees(&f).unwrap_err()
        };
        assert!(other(|f| f.lease.reach = 120).contains("reach"));
        // a hard limit inside the window is one the petter itself refuses
        assert!(other(|f| f.lease.hard_limit = 100).contains("the petter's line"));
    }
}
