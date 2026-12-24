//! The init an image's ramdisk is packed with, on standard output (walleye_tries::reboot_hold): `image_init --lab DIR --image NAME` reads DIR's device.toml and
//! the source reboot_hold::INITS names for the image. For an image whose petter holds to its own lease's hard limit the text differs from the source in that
//! number; for every other it is the source. It writes nothing else.

use argenv_resolve::*;
use std::path::Path;
use walleye_tries::reboot_hold::{init_of, INITS};

contract! {
    LAB: String = Input {
        key: "lab",
        ty: Type::String,
        arg: Some(Arg { value_name: "DIR", ..Arg::long("lab") }),
        summary: "The lab: its device.toml and the init's source.",
        ..Input::EMPTY
    };

    IMAGE: String = Input {
        key: "image",
        ty: Type::String,
        arg: Some(Arg { value_name: "NAME", ..Arg::long("image") }),
        summary: "The [images.NAME] whose ramdisk is packed.",
        ..Input::EMPTY
    };
}

fn main() {
    let r = Contract::parse_and_lint(argenv_resolve::OnProblems::FailOnError);
    let (Some(lab), Some(image)) = (Contract::LAB.get_from(&r), Contract::IMAGE.get_from(&r))
    else {
        eprintln!("usage: image_init --lab DIR --image NAME");
        std::process::exit(64);
    };
    match text(Path::new(&lab), &image) {
        Ok(init) => print!("{init}"),
        Err(why) => {
            eprintln!("image_init: {why}");
            std::process::exit(1);
        }
    }
}

fn text(lab: &Path, image: &str) -> Result<String, String> {
    let read = |p: &str| {
        let p = lab.join(p);
        std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))
    };
    let manifest: toml::Table = read("device.toml")?.parse().map_err(|e| format!("{e}"))?;
    let install = manifest
        .get("install")
        .and_then(|i| i.as_table())
        .ok_or("device.toml has no [install]")?;
    let (_, source) = INITS
        .iter()
        .find(|(name, _)| *name == image)
        .ok_or(format!("reboot_hold::INITS names no init for {image}"))?;
    init_of(image, &read(source)?, install)
}
