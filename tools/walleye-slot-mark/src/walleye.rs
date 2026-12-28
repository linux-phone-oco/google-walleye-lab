//! What this phone is, as the program needs it: its disks, the partitions the mark writes, the slot bits, and the
//! way-out timer. Each value names where it came from.

/// The UFS LUNs, /dev/sda to /dev/sdf (research walleye-ufs-card-identity; plan S8 b).
pub const DISKS: [char; 6] = ['a', 'b', 'c', 'd', 'e', 'f'];
/// The LUN that holds every partition the mark writes (plan S8 b).
pub const MARKED_DISK: char = 'a';
/// The partitions with an `_a` and a `_b` that `qbootctl -m` writes on this phone (plan S8 b; qbootctl 0.2.2
/// gpt-utils.h `g_all_ptns`, updated only where both names exist: bootctrl_impl.c `update_slot_attribute`).
pub const MARKED: [&str; 16] = [
    "abl",
    "apdp",
    "cmnlib",
    "cmnlib64",
    "devcfg",
    "dtbo",
    "hyp",
    "keymaster",
    "msadp",
    "storsec",
    "tz",
    "vbmeta",
    "boot",
    "system",
    "vendor",
    "modem",
];
/// The other names of qbootctl 0.2.2's `g_all_ptns`: a pair of one of these anywhere would be written too, and is
/// not in the plan.
pub const NOT_PLANNED: [&str; 5] = ["aop", "qupfw", "vbmeta_system", "system_ext", "product"];

/// Byte 6 of an entry's 64 attribute bits (bits 48 to 55): entry byte 54 (qbootctl 0.2.2 gpt-utils.h:65-69
/// `AB_FLAG_OFFSET`; the published CAF bootloader, PartitionTableUpdate.h:91-101).
pub const SLOT_BYTE: usize = 54;
pub const PRIORITY: u8 = 0x03;
pub const ACTIVE: u8 = 0x04;
pub const TRIES: u8 = 0x38;
pub const SUCCESSFUL: u8 = 0x40;
pub const UNBOOTABLE: u8 = 0x80;

/// The keeper's way-out timer, as the plan sets it (plan E):
/// `systemd-run --on-active=2400 --unit=walleye-keeper-way-out systemctl reboot`.
pub const TIMER_UNIT: &str = "walleye-keeper-way-out";
pub const TIMER_SECONDS: u32 = 2400;
