//! walleye-proven-image: the host checks of a proven-N image that brings one unproven part up.
//! The checks, in order, are [`CHECKS`]; how each reads the clone, the built folder and the root is read.rs.

mod cli;
mod read;

use argenv_resolve::InputResolveExt;
use cli::Contract as C;
use read::{Found, Lab};

/// One check: what it shows, and its reading.
type Check = (&'static str, fn(&Lab) -> Found);

/// The image's checks, in the order they are said. Each stands alone: one that fails does not stop the next.
const CHECKS: [Check; 12] = [
    (
        "the image is declared on its tag of the list proven",
        read::declared,
    ),
    (
        "the tag holds every topic of the list proven",
        read::tag_holds_every_topic,
    ),
    (
        "the purge guard is in the tag's source",
        read::guard_in_the_tags_source,
    ),
    (
        "the UFS match checks and their mutants hold on the tag's tree and the image's dtb",
        read::ufs_match_on_the_tags_tree,
    ),
    (
        "the built kernel carries the purge guard",
        read::guard_in_the_built_kernel,
    ),
    (
        "the release is the tag's number and nothing after it",
        read::release_is_exact,
    ),
    (
        "the image holds the built parts and is the declared one",
        read::image_holds_the_parts,
    ),
    (
        "the dtb keeps the proven parts' nodes",
        read::dtb_keeps_the_proven_nodes,
    ),
    (
        "the root composes the proven parts and the one unproven part",
        read::root_composition,
    ),
    (
        "the root reads the card and never writes it",
        read::root_reads_never_writes,
    ),
    (
        "the first run's plan boots from memory and writes nothing",
        read::plan_writes_nothing,
    ),
    (
        "the plan of the declared steps writes the spare slot's system and boot and nothing else",
        read::steps_plan_writes_the_spare_slot_only,
    ),
];

fn main() {
    let r = C::parse_and_lint(argenv_resolve::OnProblems::FailOnError);
    if C::HELP.get_from(&r).unwrap_or(false) {
        print!("{}", cli::usage());
        return;
    }
    let Some(image) = C::IMAGE.get_from(&r) else {
        eprintln!(
            "walleye-proven-image: --image NAME is required\n\n{}",
            cli::usage()
        );
        std::process::exit(64);
    };
    let strict = C::STRICT.get_from(&r).unwrap_or(false);
    let lab = match Lab::open(
        &image,
        C::LAB.get_from(&r),
        C::KERNEL_REPO.get_from(&r),
        C::BUILD.get_from(&r),
    ) {
        Ok(lab) => lab,
        Err(e) => {
            println!("fail walleye-proven-image host {e}");
            std::process::exit(1);
        }
    };
    let found: Vec<Found> = CHECKS
        .iter()
        .map(|(name, check)| {
            let f = check(&lab);
            println!("{}", f.line(name));
            f
        })
        .collect();
    lab.close();
    let count = |want: fn(&Found) -> bool| found.iter().filter(|f| want(f)).count();
    let (failed, skipped) = (
        count(|f| matches!(f, Found::Fail(_))),
        count(|f| matches!(f, Found::Skip(_))),
    );
    let total = found.len();
    if failed > 0 {
        println!("fail walleye-proven-image host {image}: {failed} of {total} checks failed");
        std::process::exit(1);
    } else if skipped > 0 && strict {
        println!("fail walleye-proven-image host {image}: {skipped} of {total} checks could not be read on this machine, and --strict takes that for a failure");
        std::process::exit(1);
    } else if skipped > 0 {
        println!("skip walleye-proven-image host {image}: {skipped} of {total} checks not known yet (what they read is not on this machine)");
        std::process::exit(2);
    }
    println!("pass walleye-proven-image host {image}: {total} checks pass");
}
