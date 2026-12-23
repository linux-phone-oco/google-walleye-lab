//! The panel's own answer to "do you show?" (item walleye-panel-power-mode-read; decision 2026-12-23-walleye-glass-read-by-the-panel-s-own-answer): the S6E3FA5 driver's debugfs file
//! `power_mode`, which reads DCS 0x0A (get_power_mode) when it is opened and prints one line of three fields in a fixed order,
//!
//!   panel=prepared|unprepared rc=N power_mode=0xNN|unread
//!
//! `rc` is what the DSI read returned (0, or a negative errno with `power_mode=unread`); a panel that is not prepared is not asked. The format is the driver's own print,
//! s6e3fa5_power_mode_show in drivers/gpu/drm/panel/panel-samsung-s6e3fa5.c of linux-phone-oco/linux topic/panel-power-mode-debugfs @ 48fd46906737 (upstream item
//! panel-power-mode-debugfs). The file sits in the connector's debugfs folder, under `panel` (drm_bridge_connector.c:254-266 hands the connector's folder to each bridge,
//! bridge/panel.c:197-206 makes `panel` in it; int/walleye/ufs-off-panel-series/v7.3/5). The bits are MIPI DCS's, as the kernel names them (include/drm/drm_mipi_dsi.h:331-333).
//!
//! NO PHONE HAS PRINTED THIS LINE YET: whether a DSI read returns on our host is settled by the first boot of an image whose kernel has the file. What a phone has printed is
//! stock Android's answer to the same register, 0x9c with the screen on, 5 of 5 (research walleye-glass-android-ref, run 49): the value the fake phone and the tests use.
//!
//! [`held_by_image`] is the host's check before any boot: the panel module in the image's ramdisk holds the read (it imports `mipi_dsi_dcs_get_power_mode`) and the file's line.

use crate::image_modules;
use std::path::Path;

/// The end of every command that prints the file: what a fake phone knows the command by.
pub const FILE: &str = "/panel/power_mode 2>&1";

/// Prints the file of the DSI connector of one DRM device, `dri` its debugfs folder (`/sys/kernel/debug/dri/0`). One folder, never `dri/*`: the kernel lists a device
/// twice, by its name and by its minor's number, a link to it (drm_debugfs.c, drm_debugfs_dev_init and drm_debugfs_register), so a glob over both prints the line
/// twice and asks the panel twice.
pub fn command(dri: &str) -> String {
    format!("cat {dri}/DSI-*{FILE}")
}
/// The driver's two lines in the kernel log after display on (s6e3fa5_check_power_mode): the read failed; the panel answered that it does not show.
pub const READ_FAILED_LINE: &str = "Failed to read the power mode";
pub const NOT_SHOWING_LINE: &str = "Panel does not show after display on";
/// The panel module's file name in an image's module list.
pub const MODULE: &str = "panel-samsung-s6e3fa5.ko";
/// The kernel's function the driver's read calls: an undefined symbol of the module, so its name is in the module's bytes.
pub const READ_SYMBOL: &str = "mipi_dsi_dcs_get_power_mode";
/// The driver's format of the line when the read returned a value.
pub const READ_FORMAT: &str = "panel=prepared rc=0 power_mode=0x%02x";
/// DCS power mode bits: display on, sleep out.
pub const DISPLAY_ON: u8 = 1 << 2;
pub const SLEEP_OUT: u8 = 1 << 4;
/// Stock Android's answer with the screen on (research walleye-glass-android-ref).
pub const ANDROID_SCREEN_ON: u8 = 0x9c;

/// What the file said.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerMode {
    /// The panel is not prepared: the driver did not ask it.
    Unprepared,
    /// The panel is prepared and the DSI read failed with this errno (negative).
    Unread { rc: i32 },
    /// The panel's answer.
    Read(u8),
}

impl PowerMode {
    /// The line the driver prints for this answer.
    pub fn line(&self) -> String {
        match self {
            PowerMode::Unprepared => "panel=unprepared rc=0 power_mode=unread".into(),
            PowerMode::Unread { rc } => format!("panel=prepared rc={rc} power_mode=unread"),
            PowerMode::Read(mode) => format!("panel=prepared rc=0 power_mode=0x{mode:02x}"),
        }
    }
}

/// The answer in what the phone printed for [`command`], or what it said instead (a kernel without the file, two DSI connectors, another text). Only a line the
/// driver itself prints is an answer: what reads back to other text is said, not read.
pub fn read(printed: &str) -> Result<PowerMode, String> {
    let said = || format!("the phone said: {}", printed.trim());
    let [line] = printed.lines().collect::<Vec<_>>()[..] else {
        return Err(said());
    };
    parsed(line)
        .filter(|mode| mode.line() == line)
        .ok_or_else(said)
}

fn parsed(line: &str) -> Option<PowerMode> {
    let fields: Vec<&str> = line.split(' ').collect();
    let [panel, rc, mode] = fields[..] else {
        return None;
    };
    let rc: i32 = rc.strip_prefix("rc=")?.parse().ok()?;
    match (panel, rc, mode.strip_prefix("power_mode=")?) {
        ("panel=unprepared", 0, "unread") => Some(PowerMode::Unprepared),
        ("panel=prepared", rc, "unread") if rc < 0 => Some(PowerMode::Unread { rc }),
        ("panel=prepared", 0, hex) => u8::from_str_radix(hex.strip_prefix("0x")?, 16)
            .ok()
            .map(PowerMode::Read),
        _ => None,
    }
}

/// The boot image at `path` carries a panel module that holds the read and the file's line, or why that is not so.
pub fn held_by_image(path: &Path) -> Result<(), String> {
    let module = image_modules::module_of_image(path, MODULE)?;
    holds_the_read(&module).map_err(|e| format!("{}: {MODULE}: {e}", path.display()))
}

fn holds_the_read(module: &[u8]) -> Result<(), String> {
    let holds = |text: &str| module.windows(text.len()).any(|w| w == text.as_bytes());
    let missing: Vec<&str> = [READ_SYMBOL, READ_FORMAT]
        .into_iter()
        .filter(|t| !holds(t))
        .collect();
    if missing.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "the module does not hold the power mode read: no {}",
            missing.join(", no ")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The strings of the panel module built from int/walleye/ufs-off-panel-series/v7.3/5 (`strings -n 8` of the installed, stripped module), and of the module of
    /// tag /4, which has no read: captured text, kept in tests/fixtures/image-text/.
    const WITH_READ: &str =
        include_str!("../../../tests/fixtures/image-text/panel-samsung-s6e3fa5-v7.3-5.strings");
    const WITHOUT_READ: &str =
        include_str!("../../../tests/fixtures/image-text/panel-samsung-s6e3fa5-v7.3-4.strings");

    #[test]
    fn the_module_of_the_tag_with_the_read_holds_it_and_the_one_before_does_not() {
        assert_eq!(holds_the_read(WITH_READ.as_bytes()), Ok(()));
        let why = holds_the_read(WITHOUT_READ.as_bytes()).unwrap_err();
        assert!(
            why.contains(READ_SYMBOL) && why.contains(READ_FORMAT),
            "{why}"
        );
    }

    /// The format the tests and the fake phone write is the one the built module holds.
    #[test]
    fn the_line_written_here_is_the_built_driver_s_format() {
        assert!(WITH_READ.contains(READ_FORMAT));
        assert_eq!(
            PowerMode::Read(ANDROID_SCREEN_ON).line(),
            READ_FORMAT.replace("%02x", "9c")
        );
        for other in [PowerMode::Unprepared, PowerMode::Unread { rc: -110 }] {
            let line = other.line();
            let format = line.replace("-110", "%d");
            assert!(WITH_READ.contains(&format), "{format}");
        }
    }

    #[test]
    fn each_line_the_driver_prints_is_read_back() {
        for mode in [
            PowerMode::Unprepared,
            PowerMode::Unread { rc: -110 },
            PowerMode::Read(ANDROID_SCREEN_ON),
            PowerMode::Read(0x08),
        ] {
            assert_eq!(read(&format!("{}\n", mode.line())), Ok(mode));
        }
    }

    /// The kernel lists a DRM device by its name and by a link of its minor's number: a command over `dri/*` would print the file twice.
    #[test]
    fn the_command_names_one_drm_folder() {
        let c = command("/sys/kernel/debug/dri/0");
        assert_eq!(c, "cat /sys/kernel/debug/dri/0/DSI-*/panel/power_mode 2>&1");
        assert!(c.ends_with(FILE) && !c.contains("dri/*"));
    }

    /// The two lines counted in the kernel log are in the built module.
    #[test]
    fn the_log_lines_counted_are_the_built_driver_s() {
        for line in [READ_FAILED_LINE, NOT_SHOWING_LINE] {
            assert!(WITH_READ.contains(line), "{line}");
        }
    }

    #[test]
    fn stock_android_s_screen_on_answer_has_display_on_and_sleep_out() {
        assert_eq!(ANDROID_SCREEN_ON & (DISPLAY_ON | SLEEP_OUT), 0x14);
    }

    #[test]
    fn what_is_not_the_line_is_said_not_read() {
        for printed in [
            "cat: can't open '/sys/kernel/debug/dri/0/DSI-*/panel/power_mode': No such file or directory",
            "",
            "panel=prepared rc=0 power_mode=0x9c\npanel=prepared rc=0 power_mode=0x9c",
            "panel=prepared rc=0 power_mode=0x9",
            "panel=prepared rc=0 power_mode=unread",
            "panel=unprepared rc=0 power_mode=0x9c",
            "panel=prepared rc=-110 power_mode=0x9c",
            "panel=prepared rc=0 power_mode=0x9C",
            "panel=prepared rc=0 power_mode=0x+f",
            "panel=prepared rc=+0 power_mode=0x9c",
            "panel=prepared rc=-0110 power_mode=unread",
        ] {
            let why = read(printed).unwrap_err();
            assert!(why.starts_with("the phone said: "), "{why}");
        }
    }
}
