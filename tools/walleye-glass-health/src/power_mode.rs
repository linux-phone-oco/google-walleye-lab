//! The line of the S6E3FA5 driver's debugfs file `power_mode` (DCS 0x0A, read when the file is opened):
//!
//!   panel=prepared|unprepared rc=N power_mode=0xNN|unread
//!
//! `rc` is what the DSI read returned (0, or a negative errno with `power_mode=unread`); a panel that is not prepared is
//! not asked. The format is the driver's own print, s6e3fa5_power_mode_show in panel-samsung-s6e3fa5.c of
//! linux-phone-oco/linux topic/panel-power-mode-debugfs @ 48fd46906737, and a phone printed it in run 53. The bits are
//! MIPI DCS's, as the kernel names them (include/drm/drm_mipi_dsi.h:331-333).

/// DCS power mode bits: display on, sleep out.
pub const DISPLAY_ON: u8 = 1 << 2;
pub const SLEEP_OUT: u8 = 1 << 4;
/// Stock Android's answer with the screen on (research walleye-glass-android-ref), and ours in run 53.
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

/// The answer in what reading the file printed, or what was said instead (a kernel without the file, two DSI
/// connectors, another text). Only a line the driver itself prints is an answer: what reads back to other text is
/// said, not read.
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

#[cfg(test)]
mod tests {
    use super::*;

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
