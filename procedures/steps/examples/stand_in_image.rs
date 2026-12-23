//! A stand-in boot image for a host without the built one (CI's dry run): `stand_in_image DEVICE_TOML LIST OUT [ABSENT...]`, the image of this phone's header whose ramdisk holds LIST as
//! /display-modules.list and an empty file for every module it names but the ABSENT ones (`msm.ko`), so a made mismatch can be shown refused. It boots nothing.

use walleye_tries::image_modules::stand_in_image;

fn main() {
    if let Err(e) = run(std::env::args().skip(1).collect()) {
        eprintln!("stand_in_image: {e}");
        std::process::exit(1);
    }
}

fn run(args: Vec<String>) -> Result<(), String> {
    let [device, list, out, absent @ ..] = args.as_slice() else {
        return Err("usage: stand_in_image DEVICE_TOML LIST OUT [ABSENT...]".into());
    };
    let read = |p: &str| std::fs::read_to_string(p).map_err(|e| format!("{p}: {e}"));
    let absent: Vec<&str> = absent.iter().map(String::as_str).collect();
    let image = stand_in_image(&read(device)?, &read(list)?, &absent)?;
    if let Some(folder) = std::path::Path::new(out).parent() {
        std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    }
    std::fs::write(out, image).map_err(|e| format!("{out}: {e}"))
}
