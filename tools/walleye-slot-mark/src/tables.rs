//! The six disks' GPT dumps: read from the disks, kept in a file (one line per disk, `sdX HEX`, the form the
//! stage 2 captures are in), and read back entry by entry. A dump carries the phone's own ids: its file is 600.

use crate::walleye::{DISKS, SLOT_BYTE};
use std::collections::BTreeMap;
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use walleye_gpt::{
    dump_bytes, entry_name, gpt_layout, le64, Layout, B_HDR, DUMP_LEN, ENTRY, GB, HEAD_BLOCKS,
    P_ENT, P_HDR, TAIL_BLOCKS,
};

/// The two copies of a disk's GPT.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableCopy {
    Primary,
    Backup,
}

impl TableCopy {
    pub const BOTH: [TableCopy; 2] = [TableCopy::Primary, TableCopy::Backup];
    pub fn word(self) -> &'static str {
        match self {
            TableCopy::Primary => "primary",
            TableCopy::Backup => "backup",
        }
    }
    /// Where this copy's header lies in a dump.
    pub fn header(self) -> usize {
        match self {
            TableCopy::Primary => P_HDR,
            TableCopy::Backup => B_HDR,
        }
    }
    /// Where this copy's entries start in a dump.
    pub fn entries(self, layout: Layout) -> usize {
        match self {
            TableCopy::Primary => P_ENT,
            TableCopy::Backup => layout.b_ent,
        }
    }
}

/// One partition entry of one copy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    /// where the entry starts in the dump
    pub at: usize,
    pub type_guid: [u8; 16],
    pub unique_guid: [u8; 16],
    pub first_lba: u64,
    pub last_lba: u64,
    /// byte 6 of the attributes: the slot bits
    pub slot_byte: u8,
}

/// The entries of one copy of a whole dump.
pub fn entries(dump: &[u8], layout: Layout, copy: TableCopy) -> Vec<Entry> {
    (0..layout.count)
        .map(|i| {
            let at = copy.entries(layout) + i * ENTRY;
            let mut type_guid = [0u8; 16];
            type_guid.copy_from_slice(&dump[at..at + 16]);
            let mut unique_guid = [0u8; 16];
            unique_guid.copy_from_slice(&dump[at + 16..at + 32]);
            Entry {
                name: entry_name(dump, at),
                at,
                type_guid,
                unique_guid,
                first_lba: le64(dump, at + 32),
                last_lba: le64(dump, at + 40),
                slot_byte: dump[at + SLOT_BYTE],
            }
        })
        .collect()
}

/// A disk's GPT as `gpt_layout` takes it, and its headers naming each other: the primary's other header is where
/// the backup says it is, and the backup's other is at LBA 1.
pub fn whole(dump: &[u8]) -> Result<Layout, String> {
    let layout = gpt_layout(dump)?;
    let (other_of_primary, backup_at, other_of_backup) = (
        le64(dump, P_HDR + 32),
        le64(dump, B_HDR + 24),
        le64(dump, B_HDR + 32),
    );
    if other_of_primary != backup_at || other_of_backup != 1 {
        return Err(format!(
            "the GPT headers do not name each other: the primary says its backup is at LBA {other_of_primary}, the \
             backup is at LBA {backup_at} and says the primary is at LBA {other_of_backup}"
        ));
    }
    Ok(layout)
}

/// The six disks' dumps.
#[derive(Clone, PartialEq, Eq)]
pub struct Tables(BTreeMap<char, Vec<u8>>);

impl Tables {
    pub fn of(&self, disk: char) -> &[u8] {
        &self.0[&disk]
    }

    pub fn new(dumps: BTreeMap<char, Vec<u8>>) -> Result<Tables, String> {
        for disk in DISKS {
            match dumps.get(&disk) {
                None => return Err(format!("no dump of sd{disk}")),
                Some(d) if d.len() != DUMP_LEN => {
                    return Err(format!(
                        "the dump of sd{disk} is {} bytes, not {DUMP_LEN}",
                        d.len()
                    ))
                }
                Some(_) => {}
            }
        }
        if dumps.len() != DISKS.len() {
            return Err("a dump of a disk this phone does not have".into());
        }
        Ok(Tables(dumps))
    }

    /// The file's lines, `sdX HEX`, one per disk.
    pub fn parse(text: &str) -> Result<Tables, String> {
        let mut dumps = BTreeMap::new();
        for line in text.lines().filter(|l| !l.trim().is_empty()) {
            let (name, hex) = line.split_once(' ').ok_or("a dump line is not `sdX HEX`")?;
            let disk = match name
                .strip_prefix("sd")
                .map(|r| r.chars().collect::<Vec<_>>())
            {
                Some(c) if c.len() == 1 => c[0],
                _ => return Err(format!("a dump line names {name:?}, not a disk sdX")),
            };
            let bytes = dump_bytes(hex).map_err(|e| format!("{name}: {e}"))?;
            if dumps.insert(disk, bytes).is_some() {
                return Err(format!("two dumps of {name}"));
            }
        }
        Tables::new(dumps)
    }

    pub fn load(path: &Path) -> Result<Tables, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Tables::parse(&text).map_err(|e| format!("{}: {e}", path.display()))
    }

    pub fn text(&self) -> String {
        let mut out = String::with_capacity(self.0.len() * (2 * DUMP_LEN + 8));
        for (disk, bytes) in &self.0 {
            out.push_str("sd");
            out.push(*disk);
            out.push(' ');
            for b in bytes {
                out.push_str(&format!("{b:02x}"));
            }
            out.push('\n');
        }
        out
    }

    /// Kept in a new file only its owner reads: an earlier run's dumps are never written over.
    pub fn keep(&self, path: &Path) -> Result<(), String> {
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(path)
            .and_then(|mut f| {
                f.write_all(self.text().as_bytes())?;
                f.sync_all()
            })
            .map_err(|e| format!("{}: {e}", path.display()))
    }
}

/// One disk read from its node: the first six blocks and the last five. The size in blocks is answered too.
pub fn read_disk(path: &Path) -> Result<(Vec<u8>, u64), String> {
    let said = |e: std::io::Error| format!("{}: {e}", path.display());
    let mut f = std::fs::File::open(path).map_err(said)?;
    let size = f.seek(SeekFrom::End(0)).map_err(said)?;
    if size % GB as u64 != 0 || size < DUMP_LEN as u64 {
        return Err(format!(
            "{} is {size} bytes, not whole {GB}-byte blocks enough for a GPT",
            path.display()
        ));
    }
    let mut dump = vec![0u8; DUMP_LEN];
    f.seek(SeekFrom::Start(0)).map_err(said)?;
    f.read_exact(&mut dump[..HEAD_BLOCKS * GB]).map_err(said)?;
    f.seek(SeekFrom::Start(size - (TAIL_BLOCKS * GB) as u64))
        .map_err(said)?;
    f.read_exact(&mut dump[HEAD_BLOCKS * GB..]).map_err(said)?;
    Ok((dump, size / GB as u64))
}

/// The six disks under `dir` (`/dev`, or Android's `/dev/block`), and the marked disk's size in blocks.
pub fn read_disks(dir: &Path) -> Result<(Tables, u64), String> {
    let mut dumps = BTreeMap::new();
    let mut marked_blocks = 0;
    for disk in DISKS {
        let (dump, blocks) = read_disk(&dir.join(format!("sd{disk}")))?;
        if disk == crate::walleye::MARKED_DISK {
            marked_blocks = blocks;
        }
        dumps.insert(disk, dump);
    }
    Ok((Tables::new(dumps)?, marked_blocks))
}
