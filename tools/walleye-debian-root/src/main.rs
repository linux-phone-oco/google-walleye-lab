//! walleye's Debian root and its RAM-boot image, packed on the lab machine (items walleye-debian-root-deb-parts,
//! walleye-debian-root-boots-and-reports). No phone is asked anything.

mod cli;

use argenv_resolve::InputResolveExt;
use cli::Contract as C;
use walleye_debian_root::facts::Facts;
use walleye_debian_root::work::Work;
use walleye_debian_root::{inputs, itself, keep, layer, lease, pack, plan, proof, ramdisk};

fn main() {
    let r = C::parse_and_lint(argenv_resolve::OnProblems::FailOnError);
    if C::HELP.get_from(&r).unwrap_or(false) {
        print!("{}", cli::usage());
        return;
    }
    let device = C::DEVICE
        .get_from(&r)
        .unwrap_or_else(|| "device.toml".into());
    let made = match (
        C::SELF_START.get_from(&r).unwrap_or(false),
        C::PLANS_AGAIN.get_from(&r),
        C::PLANS_HELD_TO.get_from(&r),
    ) {
        (true, None, None) => make_the_image_that_starts_by_itself(&device),
        (true, Some(_), _) => Err("--plans-again is not for --self-start".to_string()),
        (true, None, Some(_)) => Err(
            "--plans-held-to is not for --self-start: its plan is held to the declaration kept in its pack"
                .to_string(),
        ),
        (false, Some(_), Some(_)) => Err(
            "--plans-held-to is not for --plans-again: the pack's plans name the manifest".to_string(),
        ),
        (false, Some(pack), None) => plans_again(&device, &pack),
        (false, None, held_to) => pack_the_debian_root(&device, held_to),
    };
    if let Err(why) = made {
        eprintln!("walleye-debian-root: {why}");
        std::process::exit(1);
    }
}

fn plans_again(device: &str, pack: &str) -> Result<(), String> {
    let mut facts = Facts::read(device.as_ref())?;
    let image_install = inputs::image_install(&facts)?;
    // image-install reads each plan's files by their whole paths, so the pack's is one too
    let pack = std::fs::canonicalize(pack).map_err(|e| format!("{pack}: {e}"))?;
    let work = Work::fresh(&facts)?;
    if keep::is_a_write_pack(&pack) {
        return write_pack_again(&facts, &pack, &image_install, work);
    }
    let set = work.dir("set")?;
    let folder = plan::plans_again(&pack, &set, &mut facts, &image_install, |facts, start| {
        plan::the_packs_hour(facts, &pack, start)
    })
    .map_err(|why| {
        format!(
            "{why}\nthe work folder is left for its logs: {}",
            work.folder().display()
        )
    })?;
    work.remove()?;
    println!("kept: {}", folder.display());
    Ok(())
}

/// A kept write pack made again: the same images, a new write declaration of this lab's device.toml and its plans.
fn write_pack_again(
    facts: &Facts,
    pack: &std::path::Path,
    image_install: &std::path::Path,
    work: Work,
) -> Result<(), String> {
    let manifest = std::fs::read_to_string(&facts.device)
        .map_err(|e| format!("{}: {e}", facts.device.display()))?;
    itself::starts_as_declared(pack, &manifest, facts)?;
    let declaration = itself::plan_declaration(&manifest)?;
    let planning = keep::Planning {
        declaration: &declaration,
        image_install,
    };
    let kept = keep::the_write_pack_again(facts, pack, &planning, &work)?;
    plan::writes_only(&kept, image_install)?;
    work.remove()?;
    println!("kept: {}", kept.folder.display());
    Ok(())
}

fn make_the_image_that_starts_by_itself(device: &str) -> Result<(), String> {
    let facts = Facts::read(device.as_ref())?;
    let work = Work::fresh(&facts)?;
    made_in(&facts, &work).map_err(|why| {
        format!(
            "{why}\nthe work folder is left for its logs: {}",
            work.folder().display()
        )
    })
}

fn made_in(facts: &Facts, work: &Work) -> Result<(), String> {
    lease::agrees(facts)?;
    let tools = inputs::fetched_for_itself(facts)?;
    let proven = itself::proven_root(facts)?;
    let init = itself::init(facts, &tools)?;
    let ramdisk = ramdisk::built_twice(facts, &tools.bringup, &init, work)?;
    let boot = pack::boot_twice(facts, &tools.osfact, &init.declaration, &ramdisk, work)?;
    let manifest = std::fs::read_to_string(&facts.device)
        .map_err(|e| format!("{}: {e}", facts.device.display()))?;
    let plan_declaration = itself::plan_declaration(&manifest)?;
    let kept = keep::the_image_that_starts_by_itself(
        facts,
        &proven,
        &ramdisk,
        &boot,
        &init.declaration,
        &keep::Planning {
            declaration: &plan_declaration,
            image_install: &tools.image_install,
        },
        work,
    )?;
    plan::writes_only(&kept, &tools.image_install)?;
    work.remove()?;
    println!("kept: {}", kept.folder.display());
    Ok(())
}

fn pack_the_debian_root(device: &str, plans_held_to: Option<String>) -> Result<(), String> {
    let mut facts = Facts::read(device.as_ref())?;
    if let Some(file) = plans_held_to {
        facts.hold_plans_to(file.as_ref())?;
    }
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
    let init = ramdisk::Init::handing_over(facts, &tools.petter, &tools.restart2)?;
    let ramdisk = ramdisk::built_twice(facts, &tools.bringup, &init, work)?;
    let debs = layer::packed_twice(facts, &ramdisk, &tools, work)?;
    let packed = pack::packed_twice(facts, &ramdisk, &tools, work)?;
    let proof = proof::of_the_root(facts, &packed, &debs, &tools, work)?;
    let kept = keep::in_a_folder_named_by_content(facts, &packed, &ramdisk, &debs, &proof, work)?;
    plan::planned_and_dry_run(facts, &kept, &tools, &proof.off)?;
    work.remove()?;
    println!("kept: {}", kept.folder.display());
    Ok(())
}
