//! The petter's line made from the declaration is one the released petter takes, and the lease the root writes itself
//! fits it. The line is read by the petter's own declaration.

use crate::facts::Facts;
use lpoco_lease_petter::cli::line;

pub fn agrees(facts: &Facts) -> Result<(), String> {
    let words = facts.petter_line();
    let line = line(&words[1..]).map_err(|e| format!("the petter's line {words:?}: {e}"))?;
    let takes = line.limits.lease_ahead_s();
    if facts.lease_reach >= takes {
        return Err(format!(
            "[procedures.walleye-debian-root] lease_reach {} s is not short of the {takes} s the petter takes",
            facts.lease_reach
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// The facts of the lab's own manifest.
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
    fn a_lease_of_the_hosts_for_the_image_whose_root_writes_its_own_is_refused() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../device.toml");
        let mut text = std::fs::read_to_string(path).unwrap();
        text.push_str(&format!(
            "\n[install.lease.{}]\nreach = 90\n",
            facts().image
        ));
        let said = Facts::of(Path::new("/lab/device.toml"), &text)
            .err()
            .unwrap();
        assert!(said.contains("the host writes none"), "{said}");
    }

    #[test]
    fn a_lease_the_petter_would_refuse_and_bounds_that_cannot_fall_back_are_refused() {
        let other = |change: fn(&mut Facts)| {
            let mut f = facts();
            change(&mut f);
            agrees(&f).unwrap_err()
        };
        assert!(other(|f| f.lease_reach = f.petter.lease_ahead).contains("lease_reach"));
        // a lease-ahead past the petter's bound is one the petter itself refuses
        assert!(other(|f| f.petter.lease_ahead = 4000).contains("the petter's line"));
    }
}
