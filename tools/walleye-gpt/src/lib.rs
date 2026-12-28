//! One disk's GPT as a dump: its first six 4096-byte blocks, then its last five - the same blocks the Pixel 2
//! lab's dumps have held since stage 2 (procedures/steps, `gpt_dump_command`), so a dump kept then is read today.
//! What a dump is checked for here: both headers' signatures and CRCs, the entries' CRCs and where the headers put
//! the entries. What may differ between two dumps is each reader's own rule.

/// The disks' logical block.
pub const GB: usize = 4096;
/// The blocks of entries each copy has room for in the dump.
pub const ENTRY_BLOCKS: usize = 4;
pub const HEAD_BLOCKS: usize = 2 + ENTRY_BLOCKS;
pub const TAIL_BLOCKS: usize = ENTRY_BLOCKS + 1;
/// The bytes of one disk's dump: its first six blocks (the protective MBR, the header, room for 128 entries), then its last five (room for 128 entries, the backup header). A table of fewer entries fills fewer blocks of that room: the backup copy lies just before the backup header.
pub const DUMP_LEN: usize = (HEAD_BLOCKS + TAIL_BLOCKS) * GB;
pub const ENTRY: usize = 128;
/// The most entries a table can have and be read whole.
pub const ENTRIES: usize = ENTRY_BLOCKS * GB / ENTRY;
/// Where the primary header lies in a dump.
pub const P_HDR: usize = GB;
/// Where the primary entries start in a dump.
pub const P_ENT: usize = 2 * GB;
/// Where the backup header lies in a dump: the disk's last block.
pub const B_HDR: usize = (HEAD_BLOCKS + 4) * GB;

/// The bytes of a hex dump; a dump that is not hex or not a whole dump is an error (an empty read is never "unchanged").
pub fn dump_bytes(hex: &str) -> Result<Vec<u8>, String> {
    let hex: String = hex.split_whitespace().collect();
    if !hex.len().is_multiple_of(2) || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("the GPT dump is not hex".into());
    }
    let bytes: Vec<u8> = (0..hex.len() / 2)
        .map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap_or(0))
        .collect();
    if bytes.len() != DUMP_LEN {
        return Err(format!(
            "the GPT dump is {} bytes, a whole one is {DUMP_LEN}",
            bytes.len()
        ));
    }
    Ok(bytes)
}

/// CRC-32 (IEEE, as the GPT uses it).
pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &b in data {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

/// The little-endian u32 at `at`.
pub fn le32(d: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([d[at], d[at + 1], d[at + 2], d[at + 3]])
}

/// The little-endian u64 at `at`.
pub fn le64(d: &[u8], at: usize) -> u64 {
    let mut b = [0u8; 8];
    b.copy_from_slice(&d[at..at + 8]);
    u64::from_le_bytes(b)
}

/// How many entries a disk's GPT has and where its two copies lie in the dump: what the headers say, parsed once, then carried (the bootloader sizes the table to the disk: the phone's six
/// LUNs have 48, 4, 4, 20, 8 and 8 entries, not the 128 of a generic table).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    /// entries in the table, 1 to `ENTRIES` (the most the dump's four blocks of entries hold), each `ENTRY` bytes
    pub count: usize,
    /// where the backup copy of the entries starts: in the blocks just before the backup header, as many as the table fills
    pub b_ent: usize,
}

impl Layout {
    pub fn primary(&self) -> std::ops::Range<usize> {
        P_ENT..P_ENT + self.count * ENTRY
    }
    pub fn backup(&self) -> std::ops::Range<usize> {
        self.b_ent..self.b_ent + self.count * ENTRY
    }
}

/// The layout of a dump that is a GPT as the bootloader writes it: both headers say "EFI PART", the same count of 1 to 128 entries of exactly 128 bytes, the entries lie where the headers' LBAs put them
/// (the primary's at LBA 2, the backup's in the one to four blocks before the backup header, enough for the table), and the header and entries CRCs are right.
pub fn gpt_layout(d: &[u8]) -> Result<Layout, String> {
    if d.len() != DUMP_LEN {
        return Err(format!(
            "the GPT dump is {} bytes, a whole one is {DUMP_LEN}",
            d.len()
        ));
    }
    let mut seen: Vec<(usize, usize)> = vec![];
    for (which, hdr) in [("primary", P_HDR), ("backup", B_HDR)] {
        if &d[hdr..hdr + 8] != b"EFI PART" {
            return Err(format!("the {which} GPT header has no EFI PART signature"));
        }
        let (count, size) = (le32(d, hdr + 80) as usize, le32(d, hdr + 84) as usize);
        if !(1..=ENTRIES).contains(&count) || size != ENTRY {
            return Err(format!(
                "the {which} GPT header says {count} entries of {size} bytes, not 1 to {ENTRIES} entries of {ENTRY} bytes"
            ));
        }
        let hsize = le32(d, hdr + 12) as usize;
        if !(92..=GB).contains(&hsize) {
            return Err(format!(
                "the {which} GPT header size {hsize} is not 92 to {GB}"
            ));
        }
        let mut h = d[hdr..hdr + hsize].to_vec();
        h[16..20].fill(0);
        if crc32(&h) != le32(d, hdr + 16) {
            return Err(format!("the {which} GPT header CRC is wrong"));
        }
        let (here, entries_at) = (le64(d, hdr + 24), le64(d, hdr + 72));
        let ent = if hdr == P_HDR {
            if (here, entries_at) != (1, 2) {
                return Err(format!(
                    "the primary GPT header is at LBA {here} and its entries at LBA {entries_at}, not 1 and 2"
                ));
            }
            P_ENT
        } else {
            let blocks = here.saturating_sub(entries_at) as usize;
            if !(1..=ENTRY_BLOCKS).contains(&blocks) || blocks * GB < count * ENTRY {
                return Err(format!(
                    "the backup GPT header at LBA {here} puts its {count} entries at LBA {entries_at}: not within the {} blocks before it that the dump holds, nor enough for them",
                    ENTRY_BLOCKS
                ));
            }
            B_HDR - blocks * GB
        };
        if crc32(&d[ent..ent + count * ENTRY]) != le32(d, hdr + 88) {
            return Err(format!("the {which} GPT entries CRC is wrong"));
        }
        seen.push((count, ent));
    }
    if seen[0].0 != seen[1].0 {
        return Err(format!(
            "the primary GPT header says {} entries and the backup {}: the copies disagree",
            seen[0].0, seen[1].0
        ));
    }
    Ok(Layout {
        count: seen[0].0,
        b_ent: seen[1].1,
    })
}

/// The dump is a whole GPT as the bootloader writes it (see `gpt_layout`).
pub fn gpt_is_whole(d: &[u8]) -> Result<(), String> {
    gpt_layout(d).map(|_| ())
}

/// The name of the entry at `at`: its UTF-16 units up to the first zero.
pub fn entry_name(d: &[u8], at: usize) -> String {
    let units: Vec<u16> = d[at + 56..at + ENTRY]
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .take_while(|u| *u != 0)
        .collect();
    String::from_utf16_lossy(&units)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc32_is_the_ieee_one() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(crc32(b""), 0);
    }

    #[test]
    fn a_short_or_unhexed_dump_is_an_error() {
        assert!(dump_bytes("").is_err());
        assert!(dump_bytes("zz").is_err());
        assert!(dump_bytes("00").is_err());
        assert!(gpt_is_whole(&[0u8; 10]).is_err());
    }
}
