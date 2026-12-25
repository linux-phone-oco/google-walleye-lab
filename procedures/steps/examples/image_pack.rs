//! Places a fresh pack, or a file that goes with it, never over what is there (walleye_tries::pack_place): `image_pack --pack DIR --into DIR` moves a pack to
//! the folder of its own name in `--into` (the name osfact gave it), `image_pack --file FILE --at FILE` puts a file where none is. Either compares what is there already
//! and fails on other bytes. The path of what is there now is the one line on standard output.

use argenv_resolve::*;
use std::path::Path;
use walleye_tries::pack_place::{self, Placed};

contract! {
    PACK: String = Input {
        key: "pack",
        ty: Type::String,
        arg: Some(Arg { value_name: "DIR", ..Arg::long("pack") }),
        summary: "A pack just built, to be moved: the folder `osfact pack now` named.",
        ..Input::EMPTY
    };

    INTO: String = Input {
        key: "into",
        ty: Type::String,
        arg: Some(Arg { value_name: "DIR", ..Arg::long("into") }),
        summary: "The folder of the image's packs (the built folder's root/), with --pack.",
        ..Input::EMPTY
    };

    FILE: String = Input {
        key: "file",
        ty: Type::String,
        arg: Some(Arg { value_name: "FILE", ..Arg::long("file") }),
        summary: "A file to be put.",
        ..Input::EMPTY
    };

    AT: String = Input {
        key: "at",
        ty: Type::String,
        arg: Some(Arg { value_name: "FILE", ..Arg::long("at") }),
        summary: "Where it is put, with --file.",
        ..Input::EMPTY
    };
}

fn main() {
    let r = Contract::parse_and_lint(argenv_resolve::OnProblems::FailOnError);
    let placed = match (
        Contract::PACK.get_from(&r),
        Contract::INTO.get_from(&r),
        Contract::FILE.get_from(&r),
        Contract::AT.get_from(&r),
    ) {
        (Some(pack), Some(into), None, None) => {
            pack_place::pack(Path::new(&pack), Path::new(&into))
        }
        (None, None, Some(file), Some(at)) => pack_place::file(Path::new(&file), Path::new(&at)),
        _ => {
            eprintln!("usage: image_pack --pack DIR --into DIR | --file FILE --at FILE");
            std::process::exit(64);
        }
    };
    match placed {
        Ok(Placed::New(at)) => println!("{}", at.display()),
        Ok(Placed::AlreadyThere(at)) => {
            eprintln!(
                "image_pack: {} is there already with these bytes: nothing changed",
                at.display()
            );
            println!("{}", at.display());
        }
        Err(why) => {
            eprintln!("image_pack: {why}");
            std::process::exit(1);
        }
    }
}
