// SPDX-License-Identifier: MIT OR Apache-2.0
//! walleye-images-complete: every declared image is complete before a run needs it.

mod cli;

use argenv_resolve::InputResolveExt;
use cli::Contract as C;
use walleye_images_complete::{check, Asked};

fn main() {
    let r = C::parse_and_lint(argenv_resolve::OnProblems::FailOnError);
    if C::HELP.get_from(&r).unwrap_or(false) {
        print!("{}", cli::usage());
        return;
    }
    let device = C::DEVICE
        .get_from(&r)
        .unwrap_or_else(|| "device.toml".into());
    let outside = C::OUTSIDE
        .get_from(&r)
        .unwrap_or_else(|| "tests/host/images-outside-test.toml".into());
    let images_dir = C::IMAGES_DIR.get_from(&r);
    let unchanged_in = C::UNCHANGED_IN.get_from(&r);
    let (text, ok) = check(&Asked {
        device: &device,
        outside: &outside,
        images_dir: images_dir.as_deref(),
        unchanged_in: unchanged_in.as_deref(),
        verbose: C::VERBOSE.get_from(&r).unwrap_or(false),
    });
    print!("{text}");
    if !ok {
        std::process::exit(1);
    }
}
