// SPDX-License-Identifier: MIT OR Apache-2.0
//! What device.toml says of an image's own reboot agrees with the init that image runs (item
//! walleye-images-declare-self-reboot-hold): an image whose init restarts the phone by itself declares its
//! `self_reboot_window`, and it declares `self_reboot_hold` exactly when that init keeps petting while the
//! hold file exists. lpoco-attended (0.47.27, lab-tools #737 and #741) sends the declared hold before a person
//! is asked inside the window and refuses the ask where none is declared, so a hold the init does not honour
//! would let the phone restart under the person's answer (run 30: research
//! walleye-touch-guided-run-30-no-answer-glass-not-drawn).

/// What an init of ours does at the end of its window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Petter {
    /// Pets 90 times 2 s, then restarts the phone - whatever is on the phone.
    Restarts,
    /// Pets 90 times 2 s and goes on while `/tmp/hold` exists; then restarts the phone.
    Holds,
}

/// The file whose presence keeps a holding init petting (init-wdt1, init-late: `[ -e /tmp/hold ]`).
pub const HOLD_FILE: &str = "/tmp/hold";

/// The hold an image with a holding init declares: the script the attended library sends by the phone's shell.
pub fn hold_script() -> String {
    format!("touch {HOLD_FILE}")
}

/// The init each test image with a self-reboot runs, by the image's name in device.toml. Source of each row: the
/// build that packs the image - build/build-pmic-wdt-v1.sh (wdt1-a, wdt1-b: init-wdt1), device.toml's own
/// [images.pon-read] note (wdt1-a's init), build/build-modem-ramdisk.sh (slpi's init with the modem's end line),
/// tests/host/osfact-display-ramdisk.sh and osfact-display-nfc-ramdisk.sh (the composed images' /init is
/// build/initramfs-osfact-display/init).
pub const INITS: &[(&str, &str)] = &[
    ("wdt1-a", "build/initramfs-mainline/init-wdt1"),
    ("wdt1-b", "build/initramfs-mainline/init-wdt1"),
    ("pon-read", "build/initramfs-mainline/init-wdt1"),
    ("touch-composed", "build/initramfs-osfact-display/init"),
    ("proven-1", "build/initramfs-osfact-display/init"),
    ("proven-2", "build/initramfs-osfact-display/init"),
    ("proven-3", "build/initramfs-osfact-display/init"),
    ("proven-4", "build/initramfs-osfact-display/init"),
    ("osfact-display-nfc", "build/initramfs-osfact-display/init"),
    ("modem-defconfig", "build/initramfs-slpi/init"),
];

/// Read the petter's loop out of an init's text: the one line that counts 90 beats of 2 s.
pub fn petter_of(init: &str) -> Result<Petter, String> {
    let loops: Vec<&str> = init
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("while [ $n -lt 90 ]") && l.contains("sleep 2; done"))
        .collect();
    match loops.as_slice() {
        [l] if l.starts_with("while [ $n -lt 90 ]; do") => Ok(Petter::Restarts),
        [l] if l.starts_with(&format!("while [ $n -lt 90 ] || [ -e {HOLD_FILE} ]; do")) => {
            Ok(Petter::Holds)
        }
        [l] => Err(format!("the petter's loop is neither form we know: {l}")),
        other => Err(format!(
            "an init has one petter loop of 90 beats, this one has {}",
            other.len()
        )),
    }
}

/// What the image must declare for its init: the window (90 beats of 2 s) and, for a holding init, the hold.
pub fn declared_for(petter: Petter) -> (u64, Option<String>) {
    (
        90 * 2,
        match petter {
            Petter::Holds => Some(hold_script()),
            Petter::Restarts => None,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo(path: &str) -> String {
        let p = format!("{}/../../{path}", env!("CARGO_MANIFEST_DIR"));
        std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p}: {e}"))
    }

    fn images() -> toml::Table {
        let t: toml::Table = repo("device.toml").parse().expect("device.toml parses");
        t["images"].as_table().expect("[images]").clone()
    }

    /// The two forms, from the inits themselves (build/initramfs-mainline/init-wdt1 line 50, build/initramfs-slpi/init line 32).
    #[test]
    fn the_petter_is_read_from_the_inits_own_loop() {
        assert_eq!(
            petter_of(&repo("build/initramfs-mainline/init-wdt1")),
            Ok(Petter::Holds)
        );
        assert_eq!(
            petter_of(&repo("build/initramfs-slpi/init")),
            Ok(Petter::Restarts)
        );
        assert_eq!(
            petter_of(&repo("build/initramfs-osfact-display/init")),
            Ok(Petter::Restarts)
        );
        assert!(petter_of("while [ $n -lt 90 ] || true; do sleep 2; done").is_err());
        assert!(petter_of("no loop here").is_err());
    }

    #[test]
    fn every_image_declares_the_window_and_the_hold_its_init_has() {
        let images = images();
        for (image, init) in INITS {
            let (window, hold) = declared_for(petter_of(&repo(init)).unwrap());
            let row = images[*image].as_table().unwrap();
            assert_eq!(
                row.get("self_reboot_window").and_then(|v| v.as_integer()),
                Some(window as i64),
                "[images.{image}] self_reboot_window: its init is {init}"
            );
            assert_eq!(
                row.get("self_reboot_hold")
                    .and_then(|v| v.as_str())
                    .map(String::from),
                hold,
                "[images.{image}] self_reboot_hold: its init is {init}"
            );
        }
    }

    /// A window (or a hold) on an image this table does not name is a claim nothing reads from an init.
    #[test]
    fn no_image_declares_a_window_without_naming_its_init_here() {
        for (name, row) in images() {
            let declares =
                row.get("self_reboot_window").is_some() || row.get("self_reboot_hold").is_some();
            assert!(
                !declares || INITS.iter().any(|(i, _)| *i == name),
                "[images.{name}] declares its own reboot: name its init in reboot_hold::INITS"
            );
        }
    }
}
