//! The Pixel 2 lab's attended tries. An entry file (procedures/*.rs, run by rust-script) reads like a
//! checklist: `use lpoco_attended::prelude::*;` for the runner, `use walleye_tries::touch::Touch;` for
//! this phone's steps. What a step does, parses and retries lives here, tested without a phone.

/// The runner every attended procedure shares, re-exported so its tag is pinned once, in this crate's Cargo.toml.
pub use lpoco_attended;

pub mod android;
pub mod boot_image;
pub mod display;
pub mod display_boot;
pub mod display_delay;
pub mod display_smmu;
#[cfg(test)]
mod fixture;
pub mod flash_boot;
pub mod glass_fake;
pub mod glass_read;
pub mod host;
pub mod hour_plan;
pub mod id_fields;
pub mod image_modules;
pub mod install;
pub mod lab;
pub mod login_time;
pub mod modem_boot;
pub mod modem_card;
pub mod modem_reads;
pub mod modem_set;
pub mod nfc_boot;
pub mod pack_place;
pub mod panel_power_mode;
pub mod phone;
pub mod pmic;
pub mod pon_control;
pub mod ramdisk_spec;
pub mod ramroot;
pub mod reader;
pub mod reboot_hold;
pub mod reboot_tool;
pub mod reboot_twice;
pub mod rootfs_boot;
pub mod rw_write;
pub mod settings;
pub mod sim_tray;
pub mod slot_fallback;
pub mod slpi_boot;
pub mod stock_radio;
pub mod touch;
pub mod touch_glass;
pub mod touch_guided;
pub mod touch_words;
pub mod transport;
pub mod ufs;
pub mod uptime;
pub mod usb_suspend;
pub mod watch;
pub mod way_backs;
pub mod wdt0;

#[cfg(test)]
mod tests_never_notify {
    /// `.cargo/config.toml` pins the notify file to nowhere for every `cargo test` here (item walleye-tests-never-reach-the-authors-notify).
    #[test]
    fn the_notify_file_a_test_sees_is_nowhere() {
        let p = std::env::var("LPOCO_ATTENDED_NOTIFY")
            .expect("cargo's [env] pins LPOCO_ATTENDED_NOTIFY");
        assert!(!std::path::Path::new(&p).exists(), "{p} exists");
    }
}
