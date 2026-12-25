//! Where a fresh pack of an image lands: the folder osfact named by its content, so that a new pack never lands on an old one - a keeper's go names a pack and
//! the run reads it after the go (research walleye-proven-5-run-56: a pack rebuilt in place was booted for the one its go named). Nothing here writes over, moves
//! or removes what is already there.

use std::fs::{self, File, OpenOptions};
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};

/// What placing did, and where the placed thing is.
#[derive(Debug, PartialEq)]
pub enum Placed {
    /// Nothing was there: it is there now.
    New(PathBuf),
    /// The same bytes were there already: nothing changed.
    AlreadyThere(PathBuf),
}

/// A pack's log: its lines name the folder it was built in, so two builds of one pack differ there alone.
const LOG: &str = "pack.log";

fn open(path: &Path) -> Result<BufReader<File>, String> {
    File::open(path)
        .map(|f| BufReader::with_capacity(1 << 20, f))
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// The next bytes of a file into `into`, whole but at its end; how many they are.
fn fill(from: &mut impl Read, into: &mut [u8], path: &Path) -> Result<usize, String> {
    let mut have = 0;
    while have < into.len() {
        match from.read(&mut into[have..]) {
            Ok(0) => break,
            Ok(n) => have += n,
            Err(e) => return Err(format!("{}: {e}", path.display())),
        }
    }
    Ok(have)
}

/// `there` holds the bytes of `new`, or why it is not so.
fn same_bytes(new: &Path, there: &Path) -> Result<(), String> {
    let other = || {
        format!(
            "{} holds other bytes than {}, under the same name: nothing is written",
            there.display(),
            new.display()
        )
    };
    let (mut a, mut b) = (open(new)?, open(there).map_err(|_| other())?);
    let (mut left, mut right) = (vec![0; 1 << 20], vec![0; 1 << 20]);
    loop {
        let (n, m) = (
            fill(&mut a, &mut left, new)?,
            fill(&mut b, &mut right, there)?,
        );
        if left[..n] != right[..m] {
            return Err(other());
        }
        if n == 0 {
            return Ok(());
        }
    }
}

/// The name osfact gave the folder of the pack `new`: the first 12 hex digits of its image set's sha256.
fn osfact_name(new: &Path) -> Result<&str, String> {
    new.file_name()
        .and_then(|name| name.to_str())
        .filter(|name| {
            name.len() == 12 && name.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        })
        .filter(|_| new.join("image-set.json").is_file())
        .ok_or(format!(
            "{} is not a folder osfact named (the `pack folder:` line of `osfact pack now`): nothing is moved",
            new.display()
        ))
}

/// Moves the fresh pack `new` to the folder of its own name in `into`. Where that folder is there already, every file of the new pack is
/// compared with it byte for byte (pack.log apart, and osfact's working folders): equal, nothing changes; other bytes under the same name are refused.
pub fn pack(new: &Path, into: &Path) -> Result<Placed, String> {
    let at = into.join(osfact_name(new)?);
    if at.symlink_metadata().is_err() {
        fs::create_dir_all(into).map_err(|e| format!("{}: {e}", into.display()))?;
        // one rename: the folder is there whole or not at all
        fs::rename(new, &at).map_err(|e| format!("{} to {}: {e}", new.display(), at.display()))?;
        return Ok(Placed::New(at));
    }
    let entries = fs::read_dir(new).map_err(|e| format!("{}: {e}", new.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("{}: {e}", new.display()))?;
        if entry.path().is_file() && entry.file_name() != LOG {
            same_bytes(&entry.path(), &at.join(entry.file_name()))?;
        }
    }
    Ok(Placed::AlreadyThere(at))
}

/// Puts the file `new` at `at`, where nothing is there; where the same bytes are, nothing changes; other bytes are refused.
pub fn file(new: &Path, at: &Path) -> Result<Placed, String> {
    let mut from = open(new)?;
    // `create_new`: what is there is never opened for writing
    match OpenOptions::new().write(true).create_new(true).open(at) {
        Ok(mut to) => {
            std::io::copy(&mut from, &mut to).map_err(|e| format!("{}: {e}", at.display()))?;
            Ok(Placed::New(at.to_path_buf()))
        }
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            same_bytes(new, at)?;
            Ok(Placed::AlreadyThere(at.to_path_buf()))
        }
        Err(e) => Err(format!("{}: {e}", at.display())),
    }
}
