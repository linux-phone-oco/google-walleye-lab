//! `make land-check`'s dry runs of the declared way backs (`walleye_tries::way_backs`), run from the lab's folder: no argument, no phone.
//! One line, `pass|fail|skip walleye-way-backs host DETAIL`; exit 0, 1 or 2.

use walleye_tries::way_backs::{the_slot_fall_back, Verdict};

fn main() {
    if std::env::args_os().len() > 1 {
        eprintln!("way-back-dry-runs takes no argument: it reads the device.toml of the folder it runs in");
        std::process::exit(64);
    }
    let lab = std::env::current_dir().expect("the folder it runs in");
    let (word, code, said) = match the_slot_fall_back(&lab, None) {
        Verdict::Pass(said) => ("pass", 0, said),
        Verdict::Skip(said) => ("skip", 2, said),
        Verdict::Fail(said) => ("fail", 1, said),
    };
    println!("{word} walleye-way-backs host the slot fall-back: {said}");
    std::process::exit(code);
}
