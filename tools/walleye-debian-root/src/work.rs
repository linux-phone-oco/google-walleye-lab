//! The run's work folder, under the out folder (the same filesystem, so the kept set is moved, not copied), removed
//! at the end. osfact's trees in it are owned by the user namespace's ids, so they are removed inside one.

use crate::facts::Facts;
use crate::run;
use std::path::PathBuf;
use std::process::Command;

pub struct Work(PathBuf);

impl Work {
    pub fn fresh(facts: &Facts) -> Result<Work, String> {
        let path = facts.out.join(format!(".packing-{}", std::process::id()));
        std::fs::create_dir_all(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(Work(path))
    }

    /// A new folder of the work.
    pub fn dir(&self, name: &str) -> Result<PathBuf, String> {
        let path = self.0.join(name);
        std::fs::create_dir_all(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(path)
    }

    /// The work folder itself.
    pub fn folder(&self) -> &std::path::Path {
        &self.0
    }

    /// A path of the work, not made.
    pub fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    pub fn remove(&self) -> Result<(), String> {
        run::ran(
            Command::new("unshare")
                .args(["--user", "--map-auto", "--map-root-user", "rm", "-rf"])
                .arg(&self.0),
        )
    }
}
