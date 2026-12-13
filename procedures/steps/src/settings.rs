//! What a try reads about its phone: every fact is a key of this lab's `device.toml`, in the table that owns it
//! (decisions 2026-11-19-attended-keys-in-the-manifest, 2026-11-19-procedure-values-from-the-named-device).
//! The entry file reads them once, at the top of `main`, through the runner's named-key reads (`dev`, `proc`), so
//! `--dry-run` fails on a missing key before any act. No device fact is read from an environment variable.
//!
//! | what | key |
//! |---|---|
//! | the phone's address and shell port | `[connection] shell_address`, `shell_port` |
//! | the host programs | `[tools] adb`, `fastboot` |
//! | waits for the phone | `[boot] device_wait`, `back_wait` |
//! | the battery floor | `[health] battery_floor_mv` (tests/host/battery-ok.sh reads it too) |
//! | the images | `[images] dir`, `[images.z21]`, `[images.wdt1-a]` (`path`, `sha256`) |
//! | the touch try's values | `[procedures.touch-events-on-z21] window`, `min_window` |
//! | the guided touch test's values | `[procedures.touch-guided-on-the-pixel-2]` `image`, `window`, `min_window`, `start_timeout`, `step_timeout`, `panel_max_x`, `panel_max_y` |
//! | the PMIC try's values | `[procedures.pmic-watchdog-v1-on-the-pixel-2] stay`, `bite_wait` |
//! | the PON control read's values | `[procedures.pon-control-read-on-the-pixel-2] off_wait`, `hold_wait` (image `[images.pon-read]`) |
//! | the named image boot's values | `[procedures.boot-image-on-the-pixel-2] read_wait`; the image is the environment variable `WALLEYE_BOOT_IMAGE`, one of `[kernels] test`, its `[images.NAME]` `path` and `sha256` |
//! | the proven health run's values | `[procedures.proven-1-health-on-the-pixel-2]` `image` (its `[images.NAME]`: `path`, `sha256`, `self_reboot_window`), `read_wait`, `root_poll`, `root_slack` |
//! | the slot fall-back's values | `[procedures.slot-fallback-on-the-pixel-2]` `image` (its `[images.NAME]`: `self_reboot_window`), `plan`, `tries`, `start_wait`, `fallback_wait` |
//! | the display try's values | `[images.l7]`, `[procedures.display-stripes-on-the-pixel-2] hold`, `module_pause` |
//! | the UFS try's values | `[images.ufs-match]` (`path`, `sha256`), `[procedures.ufs-matched-image-on-the-pixel-2]` `dtb`, `kernel_tree`, `go_item`, `lun`, `load_mb`, `load_limit`, `luns`, `ramp_mb`, `devfreq` |
//! | the install write's values | `[images.alpine-rootfs]` (`path`, `sha256`), `[procedures.install-rootfs-on-the-pixel-2]` `backup`, `stage_dir`, `by_name` |
//! | the root boot's values | `[images.ufs-root]` (`path`, `sha256`), `[procedures.rootfs-boots-on-the-pixel-2]` `go_item`, `identity`, `ssh_user`, `ssh_port`, `bootchain`, `by_name`, `luns`, `fixtures` |
//! | the rw write's values | `[images.ufs-root-booted-slot-production-rw]` (`path`, `sha256`; named by `image`), `[procedures.rw-write-on-the-pixel-2]` `image`, `go_item`, `identity`, `ssh_user`, `ssh_port`, `bootchain`, `by_name`, `luns`, `write_mib` |
//! | the display-at-boot try's values | `[images.b2]` (`path`, `sha256`), `[procedures.display-at-boot-on-the-pixel-2] modules, hold` |
//! | the Alpine-in-RAM login try's values | `[procedures.alpine-login-on-the-glass-on-the-pixel-2]` `image` (the name of its `[images.NAME]`: `path`, `sha256`), `delay`, `modules`, `identity`, `ssh_user`, `ssh_port` |
//! | the display delay bisect's values | `[images.b-d5]` ... `[images.b-d50]` (or the images `image_prefix` names: `b-s` and delays 5 give `[images.b-s5]`) (`path`, `sha256`), `[procedures.display-delay-bisect-on-the-pixel-2] delays`, `image_prefix`, `modules` |

use lpoco_attended::prelude::{dev, proc};
use std::path::{Path, PathBuf};
use std::process::Command;

/// The procedure names of the tries: the entry files and the `[procedures.NAME]` tables agree on them.
pub const TOUCH_PROCEDURE: &str = "touch events on z21";
pub const TOUCH_GUIDED_PROCEDURE: &str = "touch guided on the Pixel 2";
pub const PMIC_PROCEDURE: &str = "PMIC watchdog v1 on the Pixel 2";
pub const DISPLAY_PROCEDURE: &str = "display stripes on the Pixel 2";
pub const DISPLAY_BOOT_PROCEDURE: &str = "display at boot on the Pixel 2";
pub const UFS_PROCEDURE: &str = "UFS matched image on the Pixel 2";
pub const DISPLAY_DELAY_PROCEDURE: &str = "display delay bisect on the Pixel 2";
pub const DISPLAY_SMMU_PROCEDURE: &str = "display smmu on on the Pixel 2";
pub const OSFACT_DISPLAY_NFC_PROCEDURE: &str = "osfact display nfc on the Pixel 2";
/// The osfact image's init restarts the phone by itself about 180 s after it booted (build/initramfs-osfact-display/init: 90 pets of 2 s, then reboot -f).
pub const OSFACT_INIT_WINDOW_S: u64 = 180;
/// The bounds the procedure declares (`check_from_within`) on the steps after the display read, each what the step usually takes at most. They are DECLARED for the dry run's window count, not enforced: each shell call keeps its own larger timeout (nfc_boot's 60 s), so a hung step can still pass the window.
/// The NFC read.
pub const OSFACT_NFC_READ_S: u64 = 10;
/// The pins and interrupt count before the open.
pub const OSFACT_STATE_BEFORE_S: u64 = 10;
/// The nfc0 open (its own timeout is 30 s).
pub const OSFACT_OPEN_S: u64 = 40;
/// The pins and interrupt count right after the open.
pub const OSFACT_STATE_AFTER_S: u64 = 10;
/// The i2cdetect read.
pub const OSFACT_I2CDETECT_S: u64 = 10;
/// The clk_summary read.
pub const OSFACT_CLK_SUMMARY_S: u64 = 10;
/// All the steps after the display read: 10 + 10 + 40 + 10 + 10 + 10 s.
pub const OSFACT_AFTER_DISPLAY_S: u64 = OSFACT_NFC_READ_S
    + OSFACT_STATE_BEFORE_S
    + OSFACT_OPEN_S
    + OSFACT_STATE_AFTER_S
    + OSFACT_I2CDETECT_S
    + OSFACT_CLK_SUMMARY_S;
/// The image's own boot wait (device.toml [images.osfact-display-nfc] boot_wait, a test holds the two equal): the first of the run's bounds inside the window. The gadget answered at uptime 5 s in ONE run (research/osfact/2026-11-28-stack-whole/run3-uptimes.txt).
pub const OSFACT_BOOT_WAIT_S: u64 = 10;
/// Margin: the init's petter counts from its own start, the phone's uptime from the kernel's.
pub const OSFACT_SLACK_S: u64 = 10;
/// The longest the shell may take to answer (typical 5 s).
pub const OSFACT_SHELL_S: u64 = 10;
/// The longest one dmesg read (20 s) that may run past the display read's deadline.
pub const OSFACT_DMESG_READ_S: u64 = 20;
/// The display read's wait (`device_wait`) on the osfact image: what is left of the init's window once the rest is counted. The done line ends it much sooner.
pub const OSFACT_DISPLAY_WAIT_S: u64 = OSFACT_INIT_WINDOW_S
    - OSFACT_BOOT_WAIT_S
    - OSFACT_SHELL_S
    - OSFACT_DMESG_READ_S
    - OSFACT_AFTER_DISPLAY_S
    - OSFACT_SLACK_S;
/// The display read's bound in the procedure: its wait and the dmesg read that may run past it.
pub const OSFACT_DISPLAY_READ_S: u64 = OSFACT_DISPLAY_WAIT_S + OSFACT_DMESG_READ_S;
pub const INSTALL_PROCEDURE: &str = "install rootfs on the Pixel 2";
pub const REHEARSE_INSTALL_PROCEDURE: &str = "rehearse install rootfs on the Pixel 2";
pub const ROOTFS_BOOT_PROCEDURE: &str = "rootfs boots on the Pixel 2";
pub const REHEARSE_ROOTFS_BOOT_PROCEDURE: &str = "rehearse rootfs boots on the Pixel 2";
pub const RW_WRITE_PROCEDURE: &str = "rw write on the Pixel 2";
pub const REHEARSE_RW_WRITE_PROCEDURE: &str = "rehearse rw write on the Pixel 2";
pub const WDT0_PROCEDURE: &str = "wdt0 state on the Pixel 2";
pub const REHEARSE_WDT0_PROCEDURE: &str = "rehearse wdt0 state on the Pixel 2";
pub const CMDLINE_CUT_PROCEDURE: &str = "cmdline cut c1 on the Pixel 2";
pub const REHEARSE_CMDLINE_CUT_PROCEDURE: &str = "rehearse cmdline cut c1 on the Pixel 2";
pub const REBOOT_TWICE_PROCEDURE: &str = "fastboot reboot twice on the Pixel 2";
pub const REHEARSE_REBOOT_TWICE_PROCEDURE: &str = "rehearse fastboot reboot twice on the Pixel 2";
pub const NFC_BOOT_PROCEDURE: &str = "nfc boot on the Pixel 2";
pub const SLPI_BOOT_PROCEDURE: &str = "slpi boot on the Pixel 2";
pub const REHEARSE_SLPI_BOOT_PROCEDURE: &str = "rehearse slpi boot on the Pixel 2";
pub const MODEM_BOOT_PROCEDURE: &str = "modem boot on the Pixel 2";
pub const REHEARSE_MODEM_BOOT_PROCEDURE: &str = "rehearse modem boot on the Pixel 2";
pub const RAMROOT_PROCEDURE: &str = "alpine login on the glass on the Pixel 2";
pub const FLASH_BOOT_PROCEDURE: &str = "install boot on the Pixel 2";
pub const REHEARSE_FLASH_BOOT_PROCEDURE: &str = "rehearse install boot on the Pixel 2";
pub const TRANSPORT_PROCEDURE: &str = "transport on the Pixel 2";
pub const REHEARSE_TRANSPORT_PROCEDURE: &str = "rehearse transport on the Pixel 2";
pub const WAY_BACK_PROCEDURE: &str = "way back on the Pixel 2";
pub const PON_CONTROL_PROCEDURE: &str = "PON control read on the Pixel 2";
pub const BOOT_IMAGE_PROCEDURE: &str = "boot image on the Pixel 2";
pub const PROVEN_HEALTH_PROCEDURE: &str = "proven 1 health on the Pixel 2";
pub const SLOT_FALLBACK_PROCEDURE: &str = "slot fallback on the Pixel 2";

/// The image of the root boot: the name of its `[images.NAME]` table.
pub const ROOT_IMAGE: &str = "ufs-root";
/// The `[images.NAME]` row of the static reboot tool the way back pushes to the phone (path under the images folder, sha256).
pub const REBOOT_TOOL: &str = "walleye-reboot";

/// Which try the settings are read for: each reads only its own procedure's values and images.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Try {
    Touch,
    TouchGuided,
    Pmic,
    Display,
    DisplayBoot,
    DisplayDelay,
    DisplaySmmu,
    OsfactDisplayNfc,
    Ufs,
    Install,
    RootfsBoot,
    RwWrite,
    Wdt0,
    CmdlineCut,
    RebootTwice,
    SlpiBoot,
    ModemBoot,
    NfcBoot,
    Ramroot,
    FlashBoot,
    Transport,
    WayBack,
    PonControl,
    BootImage,
    ProvenHealth,
    SlotFallback,
}

/// One image of the delay bisect: the seconds of uptime its init waits, its file and the sha256 `device.toml` records.
#[derive(Clone, Debug, PartialEq)]
pub struct DelayImage {
    /// the image's name in `[images.NAME]`: the procedure's `image_prefix` and the delay (b-d5, b-s5)
    pub name: String,
    pub delay: u64,
    pub path: PathBuf,
    pub sha256: String,
}

/// The settings of one try. The fields of the other try stay empty (zero, no path).
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub lab: PathBuf,
    pub image: PathBuf,
    /// the `[images.NAME]` this try boots, when `image ensure` may replace a stale build file (empty: no ensure)
    pub image_name: String,
    pub out: PathBuf,
    pub window: u64,
    pub min_window: u64,
    /// the guided touch test: seconds the author has to touch to start and then for each ask, and the largest x and y the touch reports (the glass)
    pub start_timeout: u64,
    pub step_timeout: u64,
    pub panel_max_x: i32,
    pub panel_max_y: i32,
    pub device_wait: u64,
    pub back_wait: u64,
    /// how long stage 2 waits, sending the phone nothing, for Android to answer adb after the new slot gave no ssh: `fallback_wait` of the stage 2 procedure's table
    pub fallback_wait: u64,
    /// the rw write: how many MiB of zeros the one bounded write puts in its test file (`write_mib` of the rw write procedure's table; 1 to `rw_write::MAX_WRITE_MIB`)
    pub write_mib: u64,
    /// the words that pick the phone's lines out of the lab host's kernel log (`3-2`: the port, which also picks the driver-bind lines (cdc_ether 3-2:1.0) the phone is cabled to): `usb_log_match` of the stage 2 procedure's table
    pub usb_log_match: String,
    /// the lowest battery voltage (mV) a try may start at: `[health] battery_floor_mv`
    pub battery_floor_mv: u64,
    pub address: String,
    pub port: u16,
    pub lpoco: String,
    /// the boot-image tool (`lpoco-bringup image swap` makes the run image: the declared one with only its command line changed)
    pub bringup: String,
    pub adb: String,
    pub fastboot: String,
    /// the PMIC watchdog try: how long Android stays up, how long the bite may take (its image is `image`, `[images.wdt1-a]`)
    pub stay: u64,
    pub bite_wait: u64,
    /// the PON control read: seconds the phone may take to power off after `reboot -p`, seconds the author's hold may take to show the bootloader (its image is `image`, `[images.pon-read]`)
    pub off_wait: u64,
    pub hold_wait: u64,
    /// the named image boot: seconds each read of the image's shell may take (its image is `image`, the `[images.NAME]` its environment variable names)
    pub read_wait: u64,
    /// the proven health run: seconds the image restarts itself after (`[images.NAME] self_reboot_window`), how often the root's own suite is read (`root_poll`) and how many seconds before the window's end the last read is made (`root_slack`)
    pub self_reboot_window: u64,
    /// the proven health run: seconds each of the checks' commands may take (`check_wait`), each sent alone
    pub check_wait: u64,
    pub root_poll: u64,
    pub root_slack: u64,
    /// the display try: seconds the drawer holds the stripes, seconds between two module loads
    pub hold: u64,
    pub module_pause: u64,
    /// the display-at-boot try: how many display modules the init must say ok for, and the sha256 its image must have
    pub modules: u64,
    pub image_sha256: String,
    /// the display delay bisect: the delays (seconds of uptime) in the order they are tried, each with its image and the sha256 device.toml records
    pub delays: Vec<u64>,
    pub delay_images: Vec<DelayImage>,
    /// the UFS try: the dtb the matched image was built with, the kernel tree it was built from, the item the author's go is recorded on
    pub dtb: PathBuf,
    pub kernel_tree: PathBuf,
    pub go_item: String,
    /// where the spent gos are kept: a go a run used is refused to the next (`ufs::go_gate`); a test points it at its own folder
    pub go_state: PathBuf,
    /// the UFS try's read of the card: the disk it reads (`lun`, one lower-case letter after `sd`), how many MiB at most (`load_mb`), the most seconds it may take (`load_limit`), the disks the card has (`luns`)
    pub lun: String,
    pub load_mb: u64,
    pub load_limit: u64,
    /// the most seconds one gear read may take (`gear_wait`): a sysfs read can wait on the link's power management as the load ends
    pub gear_wait: u64,
    pub luns: u64,
    /// the ramped read (`ramp_mb`, "64,256,1024"): the MiB of each step, rising, the last is `load_mb`; the devfreq node of the UFS host (`devfreq`) is held at 50 MHz first
    pub ramp_mb: Vec<u64>,
    pub devfreq: String,
    /// the install write: the folder of the slots' read-back (the way back), the folder on the phone the image is staged in,
    /// the folder of the phone's partition names
    pub backup: PathBuf,
    pub stage_dir: String,
    pub by_name: String,
    /// the root's boot try: the key the lab logs in with, the user and port of the phone's sshd, the stored boot chain it is compared with
    pub identity: PathBuf,
    pub ssh_user: String,
    pub ssh_port: u16,
    pub bootchain: PathBuf,
    /// the root boot only: the folder the capture step writes our kernel's text into as fixtures with provenance (item walleye-kernel-text-capture-procedure)
    pub fixtures: PathBuf,
    /// the way back's tool: the static walleye-reboot the lab pushes to the phone's tmpfs, and the sha256 it must have
    pub reboot_tool: PathBuf,
    pub reboot_tool_sha256: String,
    /// the modem boot: the firmware tar pushed over the USB network (`images.NAME.firmware`, under the images folder) and the sha256 it must have
    pub firmware: PathBuf,
    pub firmware_sha256: String,
    /// the modem boot's second push: the ModemManager rootfs tar (build/modem-mm-rootfs.nix) and the sha256 it must have (build/modem-mm-rootfs.sha256)
    pub rootfs: PathBuf,
    pub rootfs_sha256: String,
    /// stage 2: the partitions the flash may name (`boot_a boot_b`; the run picks the one that is not Android's) and the command that takes our slot's root to the bootloader
    pub flash_allow: String,
    pub to_bootloader: String,
    /// the slot fall-back: step 2's packed plan (osfact pack's install-steps.toml), the tries the bootloader gives a slot it is told to start from, and the seconds a restart takes until our image answers
    pub steps_plan: PathBuf,
    pub tries: u64,
    pub start_wait: u64,
    /// where a try saves what it reads when a test named one, by the try's name
    pub out_given: Option<PathBuf>,
    pub day: String,
}

impl Settings {
    /// The touch try's settings, read from the device's `device.toml` (call after `procedure(...)`).
    pub fn for_touch(image: Option<String>) -> Settings {
        Settings::read_linked(
            Try::Touch,
            &|k| dev(k).to_string(),
            &|k| match (k, &image) {
                ("image", Some(name)) => name.clone(), // the choice the entry resolved (WALLEYE_BOOT_IMAGE), in place of the declared z21
                _ => proc(k).to_string(),
            },
        )
    }

    /// The guided touch test's settings: the touch try's, and the time for each ask and the glass (call after `procedure(...)`).
    pub fn for_touch_guided(image: Option<String>) -> Settings {
        Settings::read_linked(
            Try::TouchGuided,
            &|k| dev(k).to_string(),
            &|k| match (k, &image) {
                ("image", Some(name)) => name.clone(),
                _ => proc(k).to_string(),
            },
        )
    }

    /// The display try's settings, read from the device's `device.toml` (call after `procedure(...)`).
    pub fn for_display() -> Settings {
        Settings::read_linked(Try::Display, &|k| dev(k).to_string(), &|k| {
            proc(k).to_string()
        })
    }

    /// The display-at-boot try's settings, read from the device's `device.toml` (call after `procedure(...)`).
    pub fn for_display_boot() -> Settings {
        Settings::read_linked(Try::DisplayBoot, &|k| dev(k).to_string(), &|k| {
            proc(k).to_string()
        })
    }

    /// The display delay bisect's settings, read from the device's `device.toml` (call after `procedure(...)`).
    pub fn for_display_delay() -> Settings {
        Settings::read_linked(Try::DisplayDelay, &|k| dev(k).to_string(), &|k| {
            proc(k).to_string()
        })
    }

    /// The SMMU-on display try's settings, read from the device's `device.toml` (call after `procedure(...)`).
    pub fn for_display_smmu(image: Option<String>) -> Settings {
        let mut s = Settings::read_linked(Try::DisplaySmmu, &|k| dev(k).to_string(), &|k| match (
            k, &image,
        ) {
            ("image", Some(name)) => name.clone(), // the choice the entry resolved (WALLEYE_BOOT_IMAGE), in place of the declared image
            _ => proc(k).to_string(),
        });
        // an image whose init loads another number of display modules says so itself (`modules_of_IMAGE` in the procedure's table); the procedure's `modules` is the default
        let path = s.lab.join("device.toml");
        let text =
            std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        s.modules = modules_for(&text, &s.image_name, s.modules);
        s
    }

    /// The osfact display-and-NFC boot's settings (one image, both parts read in one boot): the keys of the SMMU-on display try (image, delay, modules) from its own procedure table; the NFC half
    /// reads the same Settings (call after `procedure(...)`).
    pub fn for_osfact_display_nfc() -> Settings {
        Settings::read_linked(Try::OsfactDisplayNfc, &|k| dev(k).to_string(), &|k| {
            proc(k).to_string()
        })
    }

    /// The UFS try's settings, read from the device's `device.toml` (call after `procedure(...)`).
    pub fn for_ufs() -> Settings {
        Settings::read_linked(Try::Ufs, &|k| dev(k).to_string(), &|k| proc(k).to_string())
    }

    /// The install write's settings, read from the device's `device.toml` (call after `procedure(...)`).
    pub fn for_install() -> Settings {
        Settings::read_linked(Try::Install, &|k| dev(k).to_string(), &|k| {
            proc(k).to_string()
        })
    }

    /// The root boot's rehearsal reads the boot's own keys, from its own table (call after `procedure(...)`).
    pub fn for_rehearse_rootfs_boot() -> Settings {
        let mut s = Settings::for_rootfs_boot();
        s.out = s.out_dir("rootfs-boots-rehearsal"); // never the real boot's folder: its boot chain read-back refuses a folder with files
        s
    }

    /// The root's boot try's settings, read from the device's `device.toml` (call after `procedure(...)`).
    pub fn for_rootfs_boot() -> Settings {
        Settings::read_linked(Try::RootfsBoot, &|k| dev(k).to_string(), &|k| {
            proc(k).to_string()
        })
    }

    /// The WDT0 try's settings (item walleye-wdt0-try-procedure), read from the device's `device.toml` (call after `procedure(...)`).
    pub fn for_wdt0() -> Settings {
        Settings::read_linked(Try::Wdt0, &|k| dev(k).to_string(), &|k| proc(k).to_string())
    }

    /// The WDT0 try's rehearsal reads the try's own keys, from its own table, and keeps its own folder (the real run's refuses a folder with files).
    pub fn for_rehearse_wdt0() -> Settings {
        let mut s = Settings::for_wdt0();
        s.out = s.out_dir("wdt0-state-rehearsal");
        s
    }

    /// Check C1's settings (item walleye-cmdline-cut-check-slot-a-procedure), read from the device's `device.toml` (call after `procedure(...)`).
    pub fn for_cmdline_cut() -> Settings {
        Settings::read_linked(Try::CmdlineCut, &|k| dev(k).to_string(), &|k| {
            proc(k).to_string()
        })
    }

    /// Check C1's rehearsal reads the check's own keys, from its own table, and keeps its own folder (the real run's refuses a folder with files).
    pub fn for_rehearse_cmdline_cut() -> Settings {
        let mut s = Settings::for_cmdline_cut();
        s.out = s.out_dir("cmdline-cut-c1-rehearsal");
        s
    }

    /// The timed fastboot excursion's settings (item walleye-fastboot-reboot-twice-procedure), read from the device's `device.toml` (call after `procedure(...)`).
    pub fn for_reboot_twice() -> Settings {
        Settings::read_linked(Try::RebootTwice, &|k| dev(k).to_string(), &|k| {
            proc(k).to_string()
        })
    }

    /// The excursion's rehearsal reads the excursion's own keys, from its own table, and keeps its own folder (the real run's refuses a folder with files).
    pub fn for_rehearse_reboot_twice() -> Settings {
        let mut s = Settings::for_reboot_twice();
        s.out = s.out_dir("fastboot-reboot-twice-rehearsal");
        s
    }

    /// The transport run's settings (item walleye-transport-procedure), read from the device's `device.toml` (call after `procedure(...)`).
    pub fn for_transport() -> Settings {
        Settings::read_linked(Try::Transport, &|k| dev(k).to_string(), &|k| {
            proc(k).to_string()
        })
    }

    /// The way back's settings (the command `[kernels] way_back` names), read from the device's `device.toml` (call after `procedure(...)`).
    pub fn for_way_back() -> Settings {
        Settings::read_linked(Try::WayBack, &|k| dev(k).to_string(), &|k| {
            proc(k).to_string()
        })
    }

    /// The transport rehearsal keeps its own folder (the real run's refuses a folder with files).
    pub fn for_rehearse_transport() -> Settings {
        let mut s = Settings::for_transport();
        s.out = s.out_dir("transport-rehearsal");
        s
    }

    /// The SLPI boot's settings (item walleye-slpi-boot-procedure), read from the device's `device.toml` (call after `procedure(...)`).
    pub fn for_slpi_boot() -> Settings {
        Settings::read_linked(Try::SlpiBoot, &|k| dev(k).to_string(), &|k| {
            proc(k).to_string()
        })
    }

    /// The NFC boot's settings (item walleye-nfc-boot-procedure), read from the device's `device.toml` (call after `procedure(...)`).
    pub fn for_nfc_boot(image: Option<String>) -> Settings {
        Settings::read_linked(
            Try::NfcBoot,
            &|k| dev(k).to_string(),
            &|k| match (k, &image) {
                ("image", Some(name)) => name.clone(), // the choice the entry resolved (WALLEYE_BOOT_IMAGE), in place of the declared image
                _ => proc(k).to_string(),
            },
        )
    }

    /// The SLPI boot's rehearsal reads the boot's own keys, from its own table, and keeps its own folder (the real run's refuses a folder with files).
    pub fn for_rehearse_slpi_boot() -> Settings {
        let mut s = Settings::for_slpi_boot();
        s.out = s.out_dir("slpi-boot-rehearsal");
        s
    }

    /// The modem boot's settings (item walleye-modem-firmware-push-procedure), read from the device's `device.toml` (call after `procedure(...)`); `image` is the choice the entry resolved (WALLEYE_BOOT_IMAGE).
    pub fn for_modem_boot(image: Option<String>) -> Settings {
        Settings::read_linked(
            Try::ModemBoot,
            &|k| dev(k).to_string(),
            &|k| match (k, &image) {
                ("image", Some(name)) => name.clone(), // in place of the declared image
                _ => proc(k).to_string(),
            },
        )
    }

    /// The modem boot's rehearsal reads the boot's own keys and keeps its own folder (the real run's refuses a folder with files).
    pub fn for_rehearse_modem_boot(image: Option<String>) -> Settings {
        let mut s = Settings::for_modem_boot(image);
        s.out = s.out_dir("modem-boot-rehearsal");
        s
    }

    /// The rw write's settings, read from the device's `device.toml` (call after `procedure(...)`).
    pub fn for_rw_write() -> Settings {
        Settings::read_linked(Try::RwWrite, &|k| dev(k).to_string(), &|k| {
            proc(k).to_string()
        })
    }

    /// The rw write's rehearsal reads the write's own keys, from its own table, and keeps its own folder (the real run's refuses a folder with files).
    pub fn for_rehearse_rw_write() -> Settings {
        let mut s = Settings::for_rw_write();
        s.out = s.out_dir("rw-write-rehearsal");
        s
    }

    /// Install stage 2's settings (flash the boot partition of the slot Android is not on, set_active it, the way back), read from the device's `device.toml`.
    pub fn for_flash_boot() -> Settings {
        Settings::read_linked(Try::FlashBoot, &|k| dev(k).to_string(), &|k| {
            proc(k).to_string()
        })
    }

    /// The rehearsal of stage 2 reads the command's own keys, from its own table, and keeps its own folder.
    pub fn for_rehearse_flash_boot() -> Settings {
        let mut s = Settings::for_flash_boot();
        s.out = s.out_dir("install-boot-rehearsal");
        s
    }

    /// The Alpine-in-RAM login try's settings, read from the device's `device.toml` (call after `procedure(...)`).
    pub fn for_ramroot() -> Settings {
        Settings::read_linked(Try::Ramroot, &|k| dev(k).to_string(), &|k| {
            proc(k).to_string()
        })
    }

    /// The PON control read's settings, read from the device's `device.toml` (call after `procedure(...)`).
    pub fn for_pon_control() -> Settings {
        Settings::read_linked(Try::PonControl, &|k| dev(k).to_string(), &|k| {
            proc(k).to_string()
        })
    }

    /// The proven health run's settings (item walleye-proven-list), read from the device's `device.toml` (call after `procedure(...)`); `image` is the choice the entry resolved (WALLEYE_BOOT_IMAGE) in place of the declared one.
    pub fn for_proven_health(image: Option<String>) -> Settings {
        Settings::read_linked(
            Try::ProvenHealth,
            &|k| dev(k).to_string(),
            &|k| match (k, &image) {
                ("image", Some(name)) => name.clone(),
                _ => proc(k).to_string(),
            },
        )
    }

    /// The slot fall-back's settings (item walleye-step-2-fallback-by-retry-count), read from the device's `device.toml` (call after `procedure(...)`).
    pub fn for_slot_fallback() -> Settings {
        Settings::read_linked(Try::SlotFallback, &|k| dev(k).to_string(), &|k| {
            proc(k).to_string()
        })
    }

    /// The named image boot's settings (item walleye-boot-named-image-procedure), read from the device's `device.toml` (call after `procedure(...)`): the image is `[images.NAME]`, its path and sha256 declared there.
    pub fn for_boot_image(name: &str) -> Settings {
        let mut s = Settings::read_linked(Try::BootImage, &|k| dev(k).to_string(), &|k| {
            proc(k).to_string()
        });
        s.image = s
            .lab
            .join(dev("images.dir").to_string())
            .join(dev(&format!("images.{name}.path")).to_string());
        s.image_sha256 = dev(&format!("images.{name}.sha256")).to_string();
        s.out = s.out_dir(&format!("boot-{name}"));
        s
    }

    /// The PMIC try's settings, read from the device's `device.toml` (call after `procedure(...)`).
    pub fn for_pmic() -> Settings {
        Settings::read_linked(Try::Pmic, &|k| dev(k).to_string(), &|k| proc(k).to_string())
    }

    /// Read every key through `dev` (a dotted key of a table) and `proc` (a key of the try's own table); a value
    /// of the wrong kind stops the program naming the key.
    /// `read`, then the images folder linked as AGENTS.md says a fresh worktree needs (see `link_images`): what the `for_*` constructors call.
    fn read_linked(
        which: Try,
        dev: &dyn Fn(&str) -> String,
        proc: &dyn Fn(&str) -> String,
    ) -> Settings {
        let s = Settings::read(which, dev, proc);
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_default();
        if let Err(e) = link_images(&s.lab, &dev("images.dir"), &home) {
            panic!("{e}");
        }
        s
    }

    pub fn read(
        which: Try,
        dev: &dyn Fn(&str) -> String,
        proc: &dyn Fn(&str) -> String,
    ) -> Settings {
        let number = |key: &str, text: String| -> u64 {
            text.trim()
                .parse()
                .unwrap_or_else(|_| panic!("{key} in device.toml is not a whole number: {text:?}"))
        };
        let lab: PathBuf = std::env::current_dir().unwrap_or_else(|_| ".".into());
        let image_dir = dev("images.dir");
        let image = |name: &str| {
            lab.join(&image_dir)
                .join(dev(&format!("images.{name}.path")))
        };
        let mut s = Settings {
            lab: lab.clone(),
            image: PathBuf::new(),
            out: PathBuf::new(),
            window: 0,
            min_window: 0,
            start_timeout: 0,
            step_timeout: 0,
            panel_max_x: 0,
            panel_max_y: 0,
            device_wait: number("boot.device_wait", dev("boot.device_wait")),
            back_wait: number("boot.back_wait", dev("boot.back_wait")),
            battery_floor_mv: number("health.battery_floor_mv", dev("health.battery_floor_mv")),
            address: dev("connection.shell_address"),
            port: u16::try_from(number(
                "connection.shell_port",
                dev("connection.shell_port"),
            ))
            .expect("connection.shell_port in device.toml is a port number"),
            lpoco: "lpoco".into(),
            bringup: "lpoco-bringup".into(),
            adb: dev("tools.adb"),
            fastboot: dev("tools.fastboot"),
            stay: 0,
            bite_wait: 0,
            off_wait: 0,
            hold_wait: 0,
            read_wait: 0,
            self_reboot_window: 0,
            check_wait: 0,
            root_poll: 0,
            root_slack: 0,
            hold: 0,
            module_pause: 0,
            modules: 0,
            image_sha256: String::new(),
            image_name: String::new(),
            delays: Vec::new(),
            delay_images: Vec::new(),
            dtb: PathBuf::new(),
            kernel_tree: PathBuf::new(),
            go_item: String::new(),
            go_state: crate::ufs::go_state_dir(),
            lun: String::new(),
            load_mb: 0,
            load_limit: 0,
            gear_wait: 0,
            fallback_wait: 0,
            write_mib: 0,
            usb_log_match: String::new(),
            luns: 0,
            ramp_mb: Vec::new(),
            devfreq: String::new(),
            backup: PathBuf::new(),
            stage_dir: String::new(),
            by_name: String::new(),
            identity: PathBuf::new(),
            ssh_user: String::new(),
            ssh_port: 0,
            bootchain: PathBuf::new(),
            fixtures: PathBuf::new(),
            reboot_tool: PathBuf::new(),
            reboot_tool_sha256: String::new(),
            firmware: PathBuf::new(),
            firmware_sha256: String::new(),
            rootfs: PathBuf::new(),
            rootfs_sha256: String::new(),
            flash_allow: String::new(),
            to_bootloader: String::new(),
            steps_plan: PathBuf::new(),
            tries: 0,
            start_wait: 0,
            out_given: None,
            day: today(),
        };
        match which {
            Try::Touch | Try::TouchGuided => {
                let name = proc("image"); // z21 unless the entry resolved another declared test image
                s.image = image(&name);
                s.image_name = name.clone();
                s.image_sha256 = dev(&format!("images.{name}.sha256"));
                s.window = number("window", proc("window"));
                s.min_window = number("min_window", proc("min_window"));
                s.out = s.out_dir(if which == Try::Touch {
                    "touch"
                } else {
                    "touch-guided"
                });
                if which == Try::TouchGuided {
                    s.start_timeout = number("start_timeout", proc("start_timeout"));
                    s.step_timeout = number("step_timeout", proc("step_timeout"));
                    s.panel_max_x = number("panel_max_x", proc("panel_max_x")) as i32;
                    s.panel_max_y = number("panel_max_y", proc("panel_max_y")) as i32;
                }
            }
            Try::BootImage => {
                s.read_wait = number("read_wait", proc("read_wait"));
            }
            Try::ProvenHealth => {
                // the proven health run: the image named by its [images.NAME], booted from RAM by steps::phone_ready; no ssh, no go (nothing is flashed, the image is UFS-off by the gate)
                let name = proc("image");
                s.image = image(&name);
                s.image_name = name.clone();
                s.image_sha256 = dev(&format!("images.{name}.sha256"));
                s.self_reboot_window = number(
                    "self_reboot_window",
                    dev(&format!("images.{name}.self_reboot_window")),
                );
                s.read_wait = number("read_wait", proc("read_wait"));
                s.check_wait = number("check_wait", proc("check_wait"));
                s.root_poll = number("root_poll", proc("root_poll"));
                s.root_slack = number("root_slack", proc("root_slack"));
                s.out = s.out_dir("proven-health");
            }
            Try::SlotFallback => {
                // the slot fall-back: step 2's own packed plan, started without its hand-over; the image is named for its window and its sha256 (the plan names the files)
                let name = proc("image");
                s.image_name = name.clone();
                s.image_sha256 = dev(&format!("images.{name}.sha256"));
                s.self_reboot_window = number(
                    "self_reboot_window",
                    dev(&format!("images.{name}.self_reboot_window")),
                );
                s.steps_plan = home_path(&proc("plan"));
                s.tries = number("tries", proc("tries"));
                s.start_wait = number("start_wait", proc("start_wait"));
                s.fallback_wait = number("fallback_wait", proc("fallback_wait"));
                assert!(
                    (1..=7).contains(&s.tries) && s.self_reboot_window > 0,
                    "tries in device.toml is 1 to 7 (the bootloader's count) and the image declares its self_reboot_window"
                );
                s.out = s.out_dir("slot-fallback");
            }
            Try::PonControl => {
                s.image = image(crate::pon_control::KERNEL);
                s.off_wait = number("off_wait", proc("off_wait"));
                s.hold_wait = number("hold_wait", proc("hold_wait"));
            }
            Try::Pmic => {
                s.image = image(crate::pmic::KERNEL);
                s.stay = number("stay", proc("stay"));
                s.bite_wait = number("bite_wait", proc("bite_wait"));
            }
            Try::Display => {
                s.image = image(crate::display::KERNEL);
                s.hold = number("hold", proc("hold"));
                s.module_pause = number("module_pause", proc("module_pause"));
                s.out = s.out_dir("display");
            }
            Try::Ufs => {
                s.image = image("ufs-match");
                s.image_sha256 = dev("images.ufs-match.sha256");
                s.dtb = lab.join(&image_dir).join(proc("dtb"));
                s.kernel_tree = home_path(&proc("kernel_tree"));
                s.go_item = proc("go_item");
                s.lun = proc("lun");
                assert!(
                    crate::ufs::load::lun_is_a_disk(&s.lun),
                    "lun in device.toml is not a disk name like sda: {:?}",
                    s.lun
                );
                s.load_mb = number("load_mb", proc("load_mb"));
                s.load_limit = number("load_limit", proc("load_limit"));
                s.gear_wait = number("gear_wait", proc("gear_wait"));
                s.luns = number("luns", proc("luns"));
                s.ramp_mb = proc("ramp_mb")
                    .split(',')
                    .map(|n| number("ramp_mb", n.trim().to_string()))
                    .collect();
                s.devfreq = proc("devfreq");
                assert!(
                    crate::ufs::load::is_a_node_name(&s.devfreq),
                    "devfreq in device.toml is not a node name like 1da4000.ufshc: {:?}",
                    s.devfreq
                );
                assert!(
                    s.ramp_mb.windows(2).all(|w| w[0] < w[1])
                        && s.ramp_mb.last() == Some(&s.load_mb),
                    "ramp_mb in device.toml rises and ends at load_mb: {:?}",
                    s.ramp_mb
                );
                assert!(
                    s.load_mb >= 1 && s.load_limit >= 1 && s.gear_wait >= 1 && s.luns >= 1,
                    "load_mb, load_limit, gear_wait and luns in device.toml are at least 1"
                );
                s.out = s.out_dir("ufs");
            }
            Try::Install => {
                s.image = image("alpine-rootfs");
                s.image_sha256 = dev("images.alpine-rootfs.sha256");
                s.backup = home_path(&proc("backup"));
                s.stage_dir = proc("stage_dir");
                s.by_name = proc("by_name");
                assert!(
                    s.stage_dir.starts_with('/') && s.by_name.starts_with('/'),
                    "stage_dir and by_name in device.toml are absolute paths on the phone"
                );
                s.out = s.out_dir("install");
            }
            Try::RootfsBoot => {
                s.image = image(ROOT_IMAGE);
                s.image_name = ROOT_IMAGE.into();
                s.image_sha256 = dev(&format!("images.{ROOT_IMAGE}.sha256"));
                s.go_item = proc("go_item");
                s.identity = home_path(&proc("identity"));
                s.ssh_user = proc("ssh_user");
                s.ssh_port = u16::try_from(number("ssh_port", proc("ssh_port")))
                    .expect("ssh_port in device.toml is a port number");
                s.bootchain = home_path(&proc("bootchain"));
                s.by_name = proc("by_name");
                s.luns = number("luns", proc("luns"));
                s.reboot_tool = image(REBOOT_TOOL);
                s.reboot_tool_sha256 = dev(&format!("images.{REBOOT_TOOL}.sha256"));
                assert!(
                    s.by_name.starts_with('/') && (1..=26).contains(&s.luns),
                    "by_name in device.toml is an absolute path on the phone, luns is 1 to 26"
                );
                s.fixtures = lab.join(proc("fixtures"));
                s.out = s.out_dir("rootfs-boots");
            }
            Try::RwWrite => {
                // the rw write: the image is named by its [images.NAME] row (the sha256 the go names), the root is the system partition of the slot Android is not on
                let name = proc("image");
                s.image = image(&name);
                s.image_name = name.clone();
                s.image_sha256 = dev(&format!("images.{name}.sha256"));
                s.go_item = proc("go_item");
                s.identity = home_path(&proc("identity"));
                s.ssh_user = proc("ssh_user");
                s.ssh_port = u16::try_from(number("ssh_port", proc("ssh_port")))
                    .expect("ssh_port in device.toml is a port number");
                s.bootchain = home_path(&proc("bootchain"));
                s.by_name = proc("by_name");
                s.luns = number("luns", proc("luns"));
                s.write_mib = number("write_mib", proc("write_mib"));
                s.reboot_tool = image(REBOOT_TOOL);
                s.reboot_tool_sha256 = dev(&format!("images.{REBOOT_TOOL}.sha256"));
                assert!(
                    s.by_name.starts_with('/') && (1..=26).contains(&s.luns),
                    "by_name in device.toml is an absolute path on the phone, luns is 1 to 26"
                );
                assert!(
                    (1..=crate::rw_write::MAX_WRITE_MIB).contains(&s.write_mib),
                    "write_mib in device.toml is 1 to {} (the bound of the one write)",
                    crate::rw_write::MAX_WRITE_MIB
                );
                s.out = s.out_dir("rw-write");
            }
            Try::Wdt0 => {
                // the WDT0 try: the root boot's keys, the image named by its [images.NAME] row (the sha256 the go names)
                let name = proc("image");
                s.image = image(&name);
                s.image_name = name.clone();
                s.image_sha256 = dev(&format!("images.{name}.sha256"));
                s.go_item = proc("go_item");
                s.identity = home_path(&proc("identity"));
                s.ssh_user = proc("ssh_user");
                s.ssh_port = u16::try_from(number("ssh_port", proc("ssh_port")))
                    .expect("ssh_port in device.toml is a port number");
                s.bootchain = home_path(&proc("bootchain"));
                s.by_name = proc("by_name");
                s.luns = number("luns", proc("luns"));
                s.reboot_tool = image(REBOOT_TOOL);
                s.reboot_tool_sha256 = dev(&format!("images.{REBOOT_TOOL}.sha256"));
                assert!(
                    s.by_name.starts_with('/') && (1..=26).contains(&s.luns),
                    "by_name in device.toml is an absolute path on the phone, luns is 1 to 26"
                );
                s.out = s.out_dir("wdt0-state");
            }
            Try::CmdlineCut => {
                // check C1: the debug image named by its [images.NAME] row (the sha256 the go names); no ssh - the image's telnet is read - and the way back's reboot tool
                let name = proc("image");
                s.image = image(&name);
                s.image_sha256 = dev(&format!("images.{name}.sha256"));
                s.go_item = proc("go_item");
                s.bootchain = home_path(&proc("bootchain"));
                s.by_name = proc("by_name");
                s.luns = number("luns", proc("luns"));
                s.reboot_tool = image(REBOOT_TOOL);
                s.reboot_tool_sha256 = dev(&format!("images.{REBOOT_TOOL}.sha256"));
                assert!(
                    s.by_name.starts_with('/') && (1..=26).contains(&s.luns),
                    "by_name in device.toml is an absolute path on the phone, luns is 1 to 26"
                );
                s.out = s.out_dir("cmdline-cut-c1");
            }
            Try::WayBack => {
                // the lab's way back as a command of its own (`[kernels] way_back` names it): no image, no go, no card read - only the shared keys (adb, fastboot, shell address, device_wait, back_wait)
                s.out = s.out_dir("way-back");
            }
            Try::Transport => {
                // the transport run: read only, no image, no go, no ssh, no card read - only the shared keys (adb, fastboot, back_wait, the serial)
                s.out = s.out_dir("transport");
            }
            Try::RebootTwice => {
                // the timed fastboot excursion: no image, no go, no ssh - reboots out of the bootloader, the card and the boot chain read before and after
                s.bootchain = home_path(&proc("bootchain"));
                s.by_name = proc("by_name");
                s.luns = number("luns", proc("luns"));
                assert!(
                    s.by_name.starts_with('/') && (1..=26).contains(&s.luns),
                    "by_name in device.toml is an absolute path on the phone, luns is 1 to 26"
                );
                s.out = s.out_dir("fastboot-reboot-twice");
            }
            Try::NfcBoot => {
                // the NFC boot: the image named by its [images.NAME], booted from RAM by steps::phone_ready; no ssh, no go (nothing is flashed, the image is UFS-off by the gate)
                let name = proc("image");
                s.image = image(&name);
                s.image_name = name.clone();
                s.image_sha256 = dev(&format!("images.{name}.sha256"));
                s.out = s.out_dir("nfc-boot");
            }
            Try::SlpiBoot => {
                // the SLPI boot: the image named by its [images.NAME] row, booted from RAM; no ssh, no go (nothing is flashed, the image is UFS-off by the gate)
                let name = proc("image");
                s.image = image(&name);
                s.image_name = name.clone();
                s.image_sha256 = dev(&format!("images.{name}.sha256"));
                s.bootchain = home_path(&proc("bootchain"));
                s.by_name = proc("by_name");
                s.luns = number("luns", proc("luns"));
                assert!(
                    s.by_name.starts_with('/') && (1..=26).contains(&s.luns),
                    "by_name in device.toml is an absolute path on the phone, luns is 1 to 26"
                );
                s.out = s.out_dir("slpi-boot");
            }
            Try::ModemBoot => {
                // the modem boot: the SLPI boot's keys, and the firmware tar of the image's row, pushed over the USB network (never packed in the image)
                let name = proc("image");
                s.image = image(&name);
                s.image_name = name.clone();
                s.image_sha256 = dev(&format!("images.{name}.sha256"));
                s.firmware = lab.join(&image_dir).join(proc("firmware"));
                s.firmware_sha256 = proc("firmware_sha256");
                s.rootfs = lab.join(&image_dir).join(proc("rootfs"));
                s.rootfs_sha256 = proc("rootfs_sha256");
                s.bootchain = home_path(&proc("bootchain"));
                s.by_name = proc("by_name");
                s.luns = number("luns", proc("luns"));
                assert!(
                    s.by_name.starts_with('/') && (1..=26).contains(&s.luns),
                    "by_name in device.toml is an absolute path on the phone, luns is 1 to 26"
                );
                s.out = s.out_dir("modem-boot");
            }
            Try::Ramroot => {
                let name = proc("image");
                s.image = image(&name);
                s.image_sha256 = dev(&format!("images.{name}.sha256"));
                s.delays = vec![number("delay", proc("delay"))];
                s.modules = number("modules", proc("modules"));
                s.identity = home_path(&proc("identity"));
                s.ssh_user = proc("ssh_user");
                s.ssh_port = u16::try_from(number("ssh_port", proc("ssh_port")))
                    .expect("ssh_port in device.toml is a port number");
                s.out = s.out_dir("alpine-login");
            }
            Try::FlashBoot => {
                // stage 2: the boot image is named by its [images.NAME] row, never typed here (the ufs-root image is rebuilt with a new sha256 by other items)
                let name = proc("image");
                s.image = image(&name);
                s.image_sha256 = dev(&format!("images.{name}.sha256"));
                s.go_item = proc("go_item");
                s.identity = home_path(&proc("identity"));
                s.ssh_user = proc("ssh_user");
                s.ssh_port = u16::try_from(number("ssh_port", proc("ssh_port")))
                    .expect("ssh_port in device.toml is a port number");
                s.bootchain = home_path(&proc("bootchain"));
                s.backup = home_path(&proc("backup"));
                s.by_name = proc("by_name");
                s.luns = number("luns", proc("luns"));
                s.flash_allow = proc("flash_allow");
                s.to_bootloader = proc("to_bootloader");
                s.fallback_wait = number("fallback_wait", proc("fallback_wait"));
                s.usb_log_match = proc("usb_log_match");
                assert!(
                    !s.usb_log_match.trim().is_empty(),
                    "usb_log_match in device.toml names the host port of the phone"
                );
                s.reboot_tool = image(REBOOT_TOOL);
                s.reboot_tool_sha256 = dev(&format!("images.{REBOOT_TOOL}.sha256"));
                assert!(
                    s.by_name.starts_with('/') && (1..=26).contains(&s.luns),
                    "by_name in device.toml is an absolute path on the phone, luns is 1 to 26"
                );
                assert!(
                    !s.flash_allow.trim().is_empty() && !s.to_bootloader.trim().is_empty(),
                    "flash_allow and to_bootloader in device.toml are not empty"
                );
                assert!(
                    s.to_bootloader == crate::reboot_tool::BOOTLOADER_COMMAND,
                    "to_bootloader in device.toml is the reboot tool's command (busybox reboot drops the bootloader argument)"
                );
                s.out = s.out_dir("install-boot");
            }
            Try::DisplayBoot => {
                s.image = image(crate::display_boot::KERNEL);
                s.image_sha256 = dev(&format!("images.{}.sha256", crate::display_boot::KERNEL));
                s.hold = number("hold", proc("hold"));
                s.modules = number("modules", proc("modules"));
                s.out = s.out_dir("display-boot");
            }
            Try::DisplaySmmu => {
                let name = proc("image");
                s.image_name = name.clone();
                s.image = image(&name);
                s.image_sha256 = dev(&format!("images.{name}.sha256"));
                s.delays = vec![number("delay", proc("delay"))];
                s.modules = number("modules", proc("modules"));
                s.out = s.out_dir("display-smmu-on");
            }
            Try::OsfactDisplayNfc => {
                // the osfact display-and-NFC boot: the image named by its [images.NAME] (any name: the display half and the NFC half both read it), booted from RAM by steps::phone_ready
                let name = proc("image");
                s.image_name = name.clone();
                s.image = image(&name);
                s.image_sha256 = dev(&format!("images.{name}.sha256"));
                s.delays = vec![number("delay", proc("delay"))];
                s.modules = number("modules", proc("modules"));
                s.device_wait = s.device_wait.min(OSFACT_DISPLAY_WAIT_S);
                s.out = s.out_dir("osfact-display-nfc");
            }
            Try::DisplayDelay => {
                s.delays = proc("delays")
                    .split_whitespace()
                    .map(|n| {
                        n.parse().unwrap_or_else(|_| {
                            panic!("delays in device.toml is a list of whole seconds: {n:?}")
                        })
                    })
                    .collect();
                assert!(!s.delays.is_empty(), "delays in device.toml names no delay");
                let prefix = proc("image_prefix");
                s.delay_images = s
                    .delays
                    .iter()
                    .map(|&n| DelayImage {
                        name: format!("{prefix}{n}"),
                        delay: n,
                        path: image(&format!("{prefix}{n}")),
                        sha256: dev(&format!("images.{prefix}{n}.sha256")),
                    })
                    .collect();
                s.modules = number("modules", proc("modules"));
                s.out = s.out_dir(&format!("display-delay-{prefix}"));
            }
        }
        s
    }

    /// Where the try called `name` saves what it reads: a folder of the lab's material (mode 700, never in git),
    /// unless a test named one.
    pub fn out_dir(&self, name: &str) -> PathBuf {
        self.out_given
            .clone()
            .unwrap_or_else(|| home().join(format!("lab-material/walleye/{name}-{}", self.day)))
    }

    pub fn device_toml(&self) -> PathBuf {
        self.lab.join("device.toml")
    }

    pub fn host_script(&self, name: &str) -> PathBuf {
        self.lab.join("tests/host").join(name)
    }

    /// Settings for the stand-in tests: the same keys, read by the same code, from a map of values.
    #[cfg(test)]
    pub fn stand_in(which: Try) -> Settings {
        Settings::stand_in_with(which, &[])
    }

    /// The stand-in keys with some values replaced.
    #[cfg(test)]
    pub fn stand_in_with(which: Try, over: &[(&'static str, &'static str)]) -> Settings {
        let mut keys: std::collections::BTreeMap<&str, &str> = [
            ("images.dir", "images"),
            ("images.z21.path", "boot-z21.img"),
            ("images.z21.sha256", "bdc0"),
            ("images.wdt1-a.path", "boot-wdt1-a.img"),
            ("boot.device_wait", "170"),
            ("boot.back_wait", "240"),
            ("health.battery_floor_mv", "3700"),
            ("connection.shell_address", "127.0.0.1"),
            ("connection.shell_port", "23"),
            ("tools.adb", "adb"),
            ("tools.fastboot", "fastboot"),
            ("window", "120"),
            ("min_window", "40"),
            ("start_timeout", "45"),
            ("step_timeout", "25"),
            ("panel_max_x", "1079"),
            ("panel_max_y", "1919"),
            ("stay", "180"),
            ("bite_wait", "150"),
            ("off_wait", "60"),
            ("hold_wait", "120"),
            ("read_wait", "30"),
            ("check_wait", "20"),
            ("root_poll", "10"),
            ("root_slack", "30"),
            ("images.b-a5.self_reboot_window", "180"),
            ("images.board.path", "images-board/boot-board.img"),
            ("images.board.sha256", "8668"),
            ("images.pon-read.path", "boot-pon-read.img"),
            ("images.l7.path", "boot-l7.img"),
            ("hold", "60"),
            ("module_pause", "5"),
            ("images.b2.path", "boot-b2.img"),
            ("images.b2.sha256", "e4c8"),
            ("modules", "13"),
            ("delays", "5 15 25 35 50"),
            ("image_prefix", "b-d"),
            ("images.b-d5.path", "boot-b-d5.img"),
            ("images.b-d5.sha256", "d5d5"),
            ("images.b-d15.path", "boot-b-d15.img"),
            ("images.b-d15.sha256", "d15d"),
            ("images.b-d25.path", "boot-b-d25.img"),
            ("images.b-d25.sha256", "d25d"),
            ("images.b-d35.path", "boot-b-d35.img"),
            ("images.b-d35.sha256", "d35d"),
            ("images.b-d50.path", "boot-b-d50.img"),
            ("images.b-d50.sha256", "d50d"),
            ("images.ufs-match.path", "NOT-TO-BOOT-x/NOT-TO-BOOT-ufs.img"),
            ("images.ufs-match.sha256", "4610"),
            ("dtb", "NOT-TO-BOOT-x/ufs-match.dtb"),
            ("kernel_tree", "~/tree"),
            ("go_item", "walleye-try-ufs-match"),
            ("lun", "sda"),
            ("load_mb", "4"),
            ("load_limit", "20"),
            ("gear_wait", "1"),
            ("luns", "6"),
            ("ramp_mb", "1, 2, 4"),
            ("devfreq", "1da4000.ufshc"),
            ("images.ufs-root.path", "NOT-TO-BOOT-x/NOT-TO-BOOT-root.img"),
            ("images.ufs-root.sha256", "35b6"),
            (
                "images.walleye-reboot.path",
                "walleye-reboot/walleye-reboot",
            ),
            ("images.walleye-reboot.sha256", "r3b0"),
            ("identity", "~/key"),
            ("ssh_user", "root"),
            ("ssh_port", "22"),
            ("bootchain", "~/bootchain"),
            ("fixtures", "tests/fixtures/phone-text"),
            ("image", "b-a5"),
            ("delay", "5"),
            ("images.b-a5.path", "images-display-ramroot/boot-b-a5.img"),
            ("images.b-a5.sha256", "a5a5"),
            ("images.alpine-rootfs.path", "images-rootfs/rootfs.ext4"),
            ("images.alpine-rootfs.sha256", "a1b2"),
            ("firmware", "images-modem/modem-firmware.tar"),
            ("firmware_sha256", "f1f1"),
            ("rootfs", "images-modem/modem-mm-rootfs.tar"),
            ("rootfs_sha256", "e5e5"),
            ("backup", "~/backup"),
            ("stage_dir", "/data/local/tmp"),
            ("by_name", "/dev/block/by-name"),
            ("flash_allow", "boot_a boot_b"),
            ("to_bootloader", "/tmp/walleye-reboot --command bootloader"),
            ("fallback_wait", "420"),
            ("write_mib", "16"),
            ("usb_log_match", "3-2"),
            ("plan", "~/pack/install-steps.toml"),
            ("tries", "1"),
            ("start_wait", "60"),
        ]
        .into_iter()
        .collect();
        keys.extend(over.iter().copied());
        let get = |k: &str| keys[k].to_string();
        let mut s = Settings::read(which, &get, &get);
        // a test never spends a go of the lab machine: each stand-in has its own folder of spent gos
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        s.go_state = std::env::temp_dir().join(format!("wt-spent-gos-{}-{n}", std::process::id()));
        s
    }
}

/// The number of display modules an image's init loads when the procedure's table has `modules_of_IMAGE`, none when it does not (the procedure's `modules` then stands).
/// `device_toml` is the file's text, `procedure` the procedure's name as `procedure(...)` takes it; a value that is not a whole number is an error, never a silent default.
pub fn image_modules(
    device_toml: &str,
    procedure: &str,
    name: &str,
) -> Result<Option<u64>, String> {
    let raw: toml::Value = device_toml
        .parse()
        .map_err(|e| format!("device.toml does not parse: {e}"))?;
    let table: Vec<String> = procedure
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_ascii_lowercase)
        .collect();
    let Some(v) = raw
        .get("procedures")
        .and_then(|p| p.get(table.join("-")))
        .and_then(|p| p.get(format!("modules_of_{name}")))
    else {
        return Ok(None);
    };
    v.as_integer()
        .and_then(|n| u64::try_from(n).ok())
        .map(Some)
        .ok_or(format!(
            "[procedures.{}] modules_of_{name} in device.toml is not a whole number: {v}",
            table.join("-")
        ))
}

/// The module count the SMMU-on display try checks for an image: its `modules_of_IMAGE`, else the procedure's `default`; a bad value ends the run naming it.
pub fn modules_for(device_toml: &str, image: &str, default: u64) -> u64 {
    image_modules(device_toml, DISPLAY_SMMU_PROCEDURE, image)
        .unwrap_or_else(|e| panic!("{e}"))
        .unwrap_or(default)
}

/// A path with a leading `~/` taken from the home folder.
fn home_path(text: &str) -> PathBuf {
    match text.strip_prefix("~/") {
        Some(rest) => home().join(rest),
        None => PathBuf::from(text),
    }
}

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into()))
}

fn today() -> String {
    Command::new("date")
        .arg("+%Y%m%d-%H%M%S")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The osfact display+nfc procedure ends before its init restarts the phone (research walleye-osfact-check-13-is-the-harness-own-deadman):
    /// the window is the init's own 90 pets of 2 s (read from its source), the display read's wait is what is left after the shell and the steps that follow,
    /// and the settings arm applies it (as modem_boot's window tests count its steps against INIT_WINDOW_S).
    #[test]
    fn the_osfact_procedure_ends_inside_the_inits_self_reboot_window() {
        let init = include_str!("../../../build/initramfs-osfact-display/init");
        assert!(
            init.contains("-lt 90 ]") && init.contains("sleep 2; done"),
            "the init's petter changed"
        );
        assert_eq!(OSFACT_INIT_WINDOW_S, 90 * 2);
        let worst = OSFACT_SLACK_S
            + OSFACT_BOOT_WAIT_S
            + OSFACT_SHELL_S
            + OSFACT_DMESG_READ_S
            + OSFACT_DISPLAY_WAIT_S
            + OSFACT_AFTER_DISPLAY_S;
        assert!(
            worst <= OSFACT_INIT_WINDOW_S,
            "{worst} s must fit the window"
        );
        // the image declares the same boot wait and window (the runner counts them first among the run's bounds)
        let manifest: toml::Value =
            std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../device.toml"))
                .unwrap()
                .parse()
                .unwrap();
        let image = &manifest["images"]["osfact-display-nfc"];
        assert_eq!(
            image["boot_wait"].as_integer(),
            Some(OSFACT_BOOT_WAIT_S as i64),
            "device.toml's boot_wait"
        );
        assert_eq!(
            image["self_reboot_window"].as_integer(),
            Some(OSFACT_INIT_WINDOW_S as i64),
            "device.toml's self_reboot_window"
        );
        let s = Settings::stand_in(Try::OsfactDisplayNfc);
        assert_eq!(
            s.device_wait, OSFACT_DISPLAY_WAIT_S,
            "the settings arm caps the manifest's 170 s"
        );
    }

    /// The touch try's image is the named one (its path, its sha256, its name for steps::phone_ready), z21 when none is named: the stand-in's `image` key is what the entry resolves.
    #[test]
    fn the_touch_try_takes_the_image_it_is_given() {
        let named = Settings::stand_in_with(Try::Touch, &[("image", "b-a5")]);
        assert_eq!(named.image_name, "b-a5");
        assert_eq!(
            named.image,
            named
                .lab
                .join("images/images-display-ramroot/boot-b-a5.img")
        );
        assert_eq!(named.image_sha256, "a5a5");
        let declared = Settings::stand_in_with(Try::Touch, &[("image", "z21")]);
        assert_eq!(declared.image_name, "z21");
        assert_eq!(declared.image_sha256, "bdc0");
    }

    #[test]
    fn each_try_reads_its_own_values_and_images() {
        let t = Settings::stand_in_with(Try::Touch, &[("image", "z21")]);
        assert_eq!((t.window, t.min_window, t.port), (120, 40, 23));
        assert_eq!(t.image, t.lab.join("images/boot-z21.img"));
        assert_eq!(t.stay, 0);
        let p = Settings::stand_in(Try::Pmic);
        assert_eq!((p.stay, p.bite_wait, p.back_wait), (180, 150, 240));
        assert_eq!(p.image, p.lab.join("images/boot-wdt1-a.img"));
        assert_eq!(p.window, 0);
        assert_eq!((p.address.as_str(), p.adb.as_str()), ("127.0.0.1", "adb"));
    }

    #[test]
    fn the_display_at_boot_try_reads_its_image_its_sha256_and_its_module_count() {
        let b = Settings::stand_in(Try::DisplayBoot);
        assert_eq!(b.image, b.lab.join("images/boot-b2.img"));
        assert_eq!((b.modules, b.image_sha256.as_str()), (13, "e4c8"));
        assert!(b.out.ends_with(format!("display-boot-{}", b.day)));
        assert_eq!((b.hold, b.module_pause), (60, 0));
    }

    /// The defconfig image's init loads 15 display modules (its ramdisk's list; run 1 said "15 modules ok" and check 10 stopped against 12): the procedure's table says 15 for it,
    /// says nothing for the panel-series image, which keeps the procedure's 12.
    #[test]
    fn an_image_may_say_its_own_module_count_and_the_procedures_stays_the_default() {
        let text =
            std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../device.toml"))
                .unwrap();
        let of = |image: &str| image_modules(&text, DISPLAY_SMMU_PROCEDURE, image);
        assert_eq!(of("display-panel-series-defconfig"), Ok(Some(15)));
        assert_eq!(of("display-panel-series"), Ok(None));
        let raw: toml::Value = text.parse().unwrap();
        let own = &raw["procedures"]["display-smmu-on-on-the-pixel-2"];
        assert_eq!(own["modules"].as_integer(), Some(12));
        assert_eq!(own["image"].as_str(), Some("display-panel-series"));
    }

    /// The wiring: the count the try checks is the image's own when it has one (also for an image WALLEYE_BOOT_IMAGE names), else the procedure's; and every `modules_of_*` key names a declared image (a typo would leave 12).
    #[test]
    fn the_try_checks_the_images_count_and_every_modules_of_key_names_an_image() {
        let text =
            std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../device.toml"))
                .unwrap();
        assert_eq!(modules_for(&text, "display-panel-series-defconfig", 12), 15);
        assert_eq!(modules_for(&text, "display-panel-series", 12), 12);
        let raw: toml::Value = text.parse().unwrap();
        for key in raw["procedures"]["display-smmu-on-on-the-pixel-2"]
            .as_table()
            .unwrap()
            .keys()
        {
            if let Some(image) = key.strip_prefix("modules_of_") {
                assert!(
                    raw["images"].get(image).is_some(),
                    "{key} names no [images.{image}]"
                );
            }
        }
    }

    #[test]
    fn a_module_count_that_is_no_whole_number_is_named() {
        let of = |text: &str| image_modules(text, DISPLAY_SMMU_PROCEDURE, "x");
        let head = "[procedures.display-smmu-on-on-the-pixel-2]\n";
        assert!(of(&format!("{head}modules_of_x = \"fifteen\"\n"))
            .unwrap_err()
            .contains("modules_of_x"));
        assert!(of(&format!("{head}modules_of_x = -1\n")).is_err());
        assert_eq!(of(&format!("{head}modules_of_y = 15\n")), Ok(None));
        assert_eq!(of("[images.x]\npath = \"p\"\n"), Ok(None));
        assert_eq!(of(&format!("{head}modules_of_x = 15\n")), Ok(Some(15)));
    }

    /// Every key the program reads is in this lab's real device.toml (a renamed key fails here, not at the author's dry run).
    #[test]
    fn this_labs_device_toml_has_every_key() {
        let raw: toml::Value = toml::from_str(
            &std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../device.toml"))
                .unwrap(),
        )
        .unwrap();
        let at = |path: &str| -> String {
            let v = path
                .split('.')
                .try_fold(&raw, |v, p| v.get(p))
                .unwrap_or_else(|| panic!("device.toml has no {path}"));
            v.as_str()
                .map(str::to_string)
                .unwrap_or_else(|| v.to_string())
        };
        for (which, table) in [
            (Try::Touch, TOUCH_PROCEDURE),
            (Try::TouchGuided, TOUCH_GUIDED_PROCEDURE),
            (Try::Pmic, PMIC_PROCEDURE),
            (Try::PonControl, PON_CONTROL_PROCEDURE),
            (Try::BootImage, BOOT_IMAGE_PROCEDURE),
            (Try::ProvenHealth, PROVEN_HEALTH_PROCEDURE),
            (Try::SlotFallback, SLOT_FALLBACK_PROCEDURE),
            (Try::Display, DISPLAY_PROCEDURE),
            (Try::DisplayBoot, DISPLAY_BOOT_PROCEDURE),
            (Try::Ufs, UFS_PROCEDURE),
            (Try::DisplayDelay, DISPLAY_DELAY_PROCEDURE),
            (Try::DisplaySmmu, DISPLAY_SMMU_PROCEDURE),
            (Try::OsfactDisplayNfc, OSFACT_DISPLAY_NFC_PROCEDURE),
            (Try::Install, INSTALL_PROCEDURE),
            (Try::Install, REHEARSE_INSTALL_PROCEDURE),
            (Try::RootfsBoot, ROOTFS_BOOT_PROCEDURE),
            (Try::RootfsBoot, REHEARSE_ROOTFS_BOOT_PROCEDURE),
            (Try::RwWrite, RW_WRITE_PROCEDURE),
            (Try::RwWrite, REHEARSE_RW_WRITE_PROCEDURE),
            (Try::Wdt0, WDT0_PROCEDURE),
            (Try::Wdt0, REHEARSE_WDT0_PROCEDURE),
            (Try::CmdlineCut, CMDLINE_CUT_PROCEDURE),
            (Try::CmdlineCut, REHEARSE_CMDLINE_CUT_PROCEDURE),
            (Try::RebootTwice, REBOOT_TWICE_PROCEDURE),
            (Try::RebootTwice, REHEARSE_REBOOT_TWICE_PROCEDURE),
            (Try::NfcBoot, NFC_BOOT_PROCEDURE),
            (Try::SlpiBoot, SLPI_BOOT_PROCEDURE),
            (Try::SlpiBoot, REHEARSE_SLPI_BOOT_PROCEDURE),
            (Try::ModemBoot, MODEM_BOOT_PROCEDURE),
            (Try::ModemBoot, REHEARSE_MODEM_BOOT_PROCEDURE),
            (Try::Ramroot, RAMROOT_PROCEDURE),
            (Try::FlashBoot, FLASH_BOOT_PROCEDURE),
            (Try::FlashBoot, REHEARSE_FLASH_BOOT_PROCEDURE),
            (Try::Transport, TRANSPORT_PROCEDURE),
            (Try::Transport, REHEARSE_TRANSPORT_PROCEDURE),
            (Try::WayBack, WAY_BACK_PROCEDURE),
        ] {
            let name: Vec<String> = table
                .split(|c: char| !c.is_ascii_alphanumeric())
                .filter(|w| !w.is_empty())
                .map(str::to_ascii_lowercase)
                .collect();
            let own = format!("procedures.{}.", name.join("-"));
            let s = Settings::read(which, &at, &|k| at(&format!("{own}{k}")));
            assert_eq!(s.port, 23);
        }
    }

    #[test]
    #[should_panic(expected = "boot.back_wait in device.toml is not a whole number")]
    fn a_value_of_the_wrong_kind_is_named() {
        let get = |k: &str| {
            match k {
                "boot.back_wait" => "soon",
                "connection.shell_port" | "boot.device_wait" => "5",
                _ => "x",
            }
            .to_string()
        };
        Settings::read(Try::Pmic, &get, &|_| "5".into());
    }
}

/// A fresh worktree has no `build/images` (it is ignored, outside git): the lab's images live in `~/Projects/walleye-build`, which
/// `images.dir` of device.toml names relative to the worktree. When the folder is absent and `HOME/Projects/walleye-build` is there,
/// `images.dir` becomes a symlink to it (inside the worktree, nothing written outside it). Present (a folder or a link that
/// resolves): left as it is. Where the target is absent (a CI runner), nothing is done: the image checks say what they miss.
/// A link in the way that points nowhere, or a file, is refused with the command that fixes it.
pub fn link_images(lab: &Path, dir: &str, home: &Path) -> Result<(), String> {
    let at = lab.join(dir);
    let target = home.join("Projects/walleye-build");
    if at.exists() {
        return Ok(());
    }
    if at.symlink_metadata().is_ok() {
        return Err(format!(
            "{} is a link that points nowhere (or a file): fix it with `ln -sfn {} {}`",
            at.display(),
            target.display(),
            at.display()
        ));
    }
    if !target.is_dir() {
        return Ok(());
    }
    if let Some(parent) = at.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("cannot make {}: {e}", parent.display()))?;
    }
    std::os::unix::fs::symlink(&target, &at).map_err(|e| {
        format!(
            "cannot link {} to {}: {e}; fix it with `ln -sfn {} {}`",
            at.display(),
            target.display(),
            target.display(),
            at.display()
        )
    })
}

#[cfg(test)]
mod link_tests {
    use super::link_images;
    use std::fs;

    fn scratch(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("walleye-link-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    /// AGENTS.md and the session log of 2026-11-24 (run 6, keeper PR 964): a fresh worktree needs build/images linked to ~/Projects/walleye-build.
    #[test]
    fn a_fresh_worktree_gets_the_link_to_walleye_build_itself() {
        let (lab, home) = (scratch("lab"), scratch("home"));
        fs::create_dir_all(home.join("Projects/walleye-build/images-z21")).unwrap();
        link_images(&lab, "build/images", &home).unwrap();
        let at = lab.join("build/images");
        assert_eq!(
            fs::read_link(&at).unwrap(),
            home.join("Projects/walleye-build")
        );
        assert!(at.join("images-z21").is_dir());
        // present: left alone
        link_images(&lab, "build/images", &home).unwrap();
        assert_eq!(
            fs::read_link(&at).unwrap(),
            home.join("Projects/walleye-build")
        );
    }

    #[test]
    fn a_folder_already_there_is_left_and_a_dead_link_is_refused_with_the_fix() {
        let (lab, home) = (scratch("lab2"), scratch("home2"));
        fs::create_dir_all(home.join("Projects/walleye-build")).unwrap();
        fs::create_dir_all(lab.join("build/images")).unwrap();
        link_images(&lab, "build/images", &home).unwrap();
        assert!(!lab.join("build/images").is_symlink());
        let (lab, home) = (scratch("lab3"), scratch("home3"));
        fs::create_dir_all(home.join("Projects/walleye-build")).unwrap();
        fs::create_dir_all(lab.join("build")).unwrap();
        std::os::unix::fs::symlink("/nowhere/at/all", lab.join("build/images")).unwrap();
        let e = link_images(&lab, "build/images", &home).unwrap_err();
        assert!(e.contains("ln -sfn") && e.contains("walleye-build"), "{e}");
    }

    #[test]
    fn without_walleye_build_nothing_is_made() {
        let (lab, home) = (scratch("lab4"), scratch("home4"));
        link_images(&lab, "build/images", &home).unwrap();
        assert!(!lab.join("build").exists());
    }
}
