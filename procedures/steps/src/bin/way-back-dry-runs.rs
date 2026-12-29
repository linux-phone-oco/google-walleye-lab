//! `make land-check`'s dry runs of the declared way backs (`walleye_tries::way_backs`), run from the lab's folder: no argument, no phone.
//! One line a way back, `pass|fail|skip walleye-way-backs host DETAIL`; exit 1 when one fails, else 2 when one is skipped, else 0.

use walleye_tries::way_backs::{the_promotes_put_back, the_slot_fall_back, Verdict};

fn main() {
    if std::env::args_os().len() > 1 {
        eprintln!("way-back-dry-runs takes no argument: it reads the device.toml of the folder it runs in");
        std::process::exit(64);
    }
    let lab = std::env::current_dir().expect("the folder it runs in");
    let codes = [
        said("the slot fall-back", the_slot_fall_back(&lab, None)),
        said("the promote's put-back", the_promotes_put_back(&lab, None)),
    ];
    // a failure before a skip
    let code = [1, 2].into_iter().find(|c| codes.contains(c)).unwrap_or(0);
    std::process::exit(code);
}

fn said(way_back: &str, verdict: Verdict) -> i32 {
    let (word, code, detail) = match verdict {
        Verdict::Pass(detail) => ("pass", 0, detail),
        Verdict::Skip(detail) => ("skip", 2, detail),
        Verdict::Fail(detail) => ("fail", 1, detail),
    };
    println!("{word} walleye-way-backs host {way_back}: {detail}");
    code
}
