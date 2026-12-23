//! The host's check of a built display image, before any boot (item walleye-panel-power-mode-read): `panel_holds_power_mode_read IMAGE` passes when the panel module the
//! image's own list loads holds the DCS power mode read and the debugfs file's line (walleye_tries::panel_power_mode), and says why when it does not. It reads the file only.

use walleye_tries::panel_power_mode::{held_by_image, MODULE};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [image] = args.as_slice() else {
        eprintln!("usage: panel_holds_power_mode_read IMAGE");
        std::process::exit(2);
    };
    match held_by_image(std::path::Path::new(image)) {
        Ok(()) => println!("pass: {image}: {MODULE} holds the power mode read"),
        Err(why) => {
            eprintln!("fail: {why}");
            std::process::exit(1);
        }
    }
}
