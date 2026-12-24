//! walleye's Debian root and its RAM-boot image, packed on the lab machine (items walleye-debian-root-deb-parts,
//! walleye-debian-root-boots-and-reports). No phone is asked anything.

mod cli;

use argenv_resolve::InputResolveExt;
use cli::Contract as C;
use walleye_debian_root::facts::Facts;
use walleye_debian_root::work::Work;
use walleye_debian_root::{inputs, keep, layer, lease, pack, plan, proof, ramdisk};

fn main() {
    let r = C::parse_and_lint(argenv_resolve::OnProblems::FailOnError);
    if C::HELP.get_from(&r).unwrap_or(false) {
        print!("{}", cli::usage());
        return;
    }
    let device = C::DEVICE
        .get_from(&r)
        .unwrap_or_else(|| "device.toml".into());
    if let Err(why) = pack_the_debian_root(&device) {
        eprintln!("walleye-debian-root: {why}");
        std::process::exit(1);
    }
}

fn pack_the_debian_root(device: &str) -> Result<(), String> {
    let facts = Facts::read(device.as_ref())?;
    lease::agrees(&facts)?;
    let work = Work::fresh(&facts)?;
    packed_in(&facts, &work).map_err(|why| {
        format!(
            "{why}\nthe work folder is left for its logs: {}",
            work.folder().display()
        )
    })
}

fn packed_in(facts: &Facts, work: &Work) -> Result<(), String> {
    let tools = inputs::fetched_and_checked(facts, work)?;
    let ramdisk = ramdisk::built_twice(facts, &tools, work)?;
    let debs = layer::packed_twice(facts, &ramdisk, &tools, work)?;
    let packed = pack::packed_twice(facts, &ramdisk, &tools, work)?;
    let proof = proof::of_the_root(facts, &packed, &debs, &tools, work)?;
    let kept = keep::in_a_folder_named_by_content(facts, &packed, &ramdisk, &debs, &proof, work)?;
    plan::planned_and_dry_run(facts, &kept, &tools, &proof.off)?;
    work.remove()?;
    println!("kept: {}", kept.folder.display());
    Ok(())
}
