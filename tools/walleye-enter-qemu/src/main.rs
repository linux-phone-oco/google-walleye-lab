//! walleye-enter-qemu: the enter of a root on a partition, proven off the phone. The procedure is [`run`];
//! what is read and judged is lib.rs, the machine is machine.rs.

use argenv_resolve::InputResolveExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use walleye_enter_qemu::cli::{self, Contract as C};
use walleye_enter_qemu::machine::{self, Parts};
use walleye_enter_qemu::start::{self, Case, ItsPlan, CASES};
use walleye_enter_qemu::{judge, Check, Declared, Enter, Image, Seen};

/// Why a run gives no verdict: what it needs is not on this machine, or what it read is wrong.
enum Stop {
    NotKnownYet(String),
    Wrong(String),
}

#[derive(Clone)]
struct Call {
    plan: PathBuf,
    lab: PathBuf,
    qemu: PathBuf,
    slot: String,
    work: Option<PathBuf>,
    capture: Option<PathBuf>,
    overlay_option_added: Option<String>,
    root_init_removed: bool,
}

fn main() {
    let r = C::parse_and_lint(argenv_resolve::OnProblems::FailOnError);
    if C::HELP.get_from(&r).unwrap_or(false) {
        print!("{}", cli::usage());
        return;
    }
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let call = Call {
        plan: C::PLAN.get_from(&r).map_or_else(
            || home.join("Projects/walleye-build/proven-4-lease/pack/install-steps.toml"),
            PathBuf::from,
        ),
        lab: C::LAB
            .get_from(&r)
            .map_or_else(|| PathBuf::from("."), PathBuf::from),
        qemu: C::QEMU
            .get_from(&r)
            .map_or_else(|| PathBuf::from("qemu-system-aarch64"), PathBuf::from),
        slot: C::SLOT.get_from(&r).unwrap_or_else(|| "b".into()),
        work: C::WORK.get_from(&r).map(PathBuf::from),
        capture: C::CAPTURE.get_from(&r).map(PathBuf::from),
        overlay_option_added: C::OVERLAY_OPTION_ADDED.get_from(&r),
        root_init_removed: C::ROOT_INIT_REMOVED.get_from(&r).unwrap_or(false),
    };
    let plan = call.plan.display();
    let from_storage = C::FROM_STORAGE.get_from(&r).unwrap_or(false);
    let (made, shown) = if from_storage {
        let call = Call {
            slot: C::SLOT.get_from(&r).unwrap_or_else(|| "a".into()),
            ..call.clone()
        };
        (
            started_from_storage(&call, C::CASE.get_from(&r).as_deref()),
            "the image starts from storage as each case says",
        )
    } else {
        (run(&call), "the image's ramdisk takes the enter in QEMU")
    };
    match made {
        Err(Stop::NotKnownYet(why)) => {
            println!("skip walleye-enter-qemu host {why}: not known yet");
            std::process::exit(2);
        }
        Err(Stop::Wrong(why)) => {
            println!("fail walleye-enter-qemu host {why}");
            std::process::exit(1);
        }
        Ok(checks) => {
            for (name, found) in &checks {
                match found {
                    Ok(read) => println!("ok {name}: {read}"),
                    Err(why) => println!("FAIL {name}: {why}"),
                }
            }
            let failed = checks.iter().filter(|(_, found)| found.is_err()).count();
            if failed > 0 {
                println!(
                    "fail walleye-enter-qemu host {plan}: {failed} of {} checks failed",
                    checks.len()
                );
                std::process::exit(1);
            }
            println!(
                "pass walleye-enter-qemu host {plan}: {shown}, {} checks pass",
                checks.len()
            );
        }
    }
}

fn run(call: &Call) -> Result<Vec<Check>, Stop> {
    let declared = declared_by_the_plan(call)?;
    let parts = parts_on_this_machine(call, &[&declared.boot, &declared.rootfs])?;
    let enter = enter_image_install_sends(call)?;
    let seen = machine::seen(&parts, &declared, &enter).map_err(Stop::Wrong);
    if call.work.is_none() {
        let _ = std::fs::remove_dir_all(&parts.work);
    }
    let seen = seen?;
    if let Some(folder) = &call.capture {
        captured(folder, &enter.asked(&declared), &seen).map_err(Stop::Wrong)?;
    }
    Ok(judge(&enter, &declared, &seen))
}

/// The image that starts by itself, started once per case side by side and judged by what each start left.
fn started_from_storage(call: &Call, case: Option<&str>) -> Result<Vec<Check>, Stop> {
    let plan = plan_of(call)?;
    let declared = ItsPlan::of(&plan, &call.slot).map_err(|why| wrong_plan(call, why))?;
    let parts = parts_on_this_machine(call, &[&declared.boot, &declared.rootfs])?;
    let cases = match case {
        Some(name) => vec![Case::named(name).map_err(Stop::Wrong)?],
        None => CASES.to_vec(),
    };
    let seen: Vec<_> = std::thread::scope(|s| {
        let running: Vec<_> = cases
            .iter()
            .map(|&case| {
                let (declared, qemu) = (&declared, &parts.qemu);
                let work = parts.work.join(case.name());
                s.spawn(move || (case, start::seen(case, declared, qemu, &work)))
            })
            .collect();
        running
            .into_iter()
            .map(|run| run.join().expect("a start does not panic"))
            .collect()
    });
    if call.work.is_none() {
        let _ = std::fs::remove_dir_all(&parts.work);
    }
    let mut checks = Vec::new();
    for (case, seen) in seen {
        let seen = seen.map_err(Stop::Wrong)?;
        if let Some(folder) = &call.capture {
            captured_start(case, &folder.join(case.name()), &seen).map_err(Stop::Wrong)?;
        }
        println!("case {}:", case.name());
        for (name, found) in start::judge(case, &declared, &seen) {
            match &found {
                Ok(read) => println!("  ok {name}: {read}"),
                Err(why) => println!("  FAIL {name}: {why}"),
            }
            checks.push((name, found));
        }
    }
    Ok(checks)
}

fn wrong_plan(call: &Call, why: String) -> Stop {
    Stop::Wrong(format!("{}: {why}", call.plan.display()))
}

fn plan_of(call: &Call) -> Result<toml::Table, Stop> {
    if !call.plan.is_file() {
        return Err(Stop::NotKnownYet(format!(
            "no built plan {}",
            call.plan.display()
        )));
    }
    let text = std::fs::read_to_string(&call.plan).map_err(|e| wrong_plan(call, e.to_string()))?;
    text.parse()
        .map_err(|e: toml::de::Error| wrong_plan(call, e.to_string()))
}

fn declared_by_the_plan(call: &Call) -> Result<Declared, Stop> {
    Declared::of(&plan_of(call)?, &call.slot).map_err(|why| wrong_plan(call, why))
}

fn parts_on_this_machine(call: &Call, images: &[&Image]) -> Result<Parts, Stop> {
    for image in images {
        if !Path::new(&image.file).is_file() {
            return Err(Stop::NotKnownYet(format!("no {}", image.file)));
        }
    }
    for program in [call.qemu.as_os_str(), "sgdisk".as_ref()] {
        let answers = Command::new(program)
            .arg("--version")
            .output()
            .is_ok_and(|said| said.status.success());
        if !answers {
            return Err(Stop::NotKnownYet(format!(
                "no {} on this machine",
                program.to_string_lossy()
            )));
        }
    }
    Ok(Parts {
        qemu: call.qemu.clone(),
        work: call.work.clone().unwrap_or_else(|| {
            std::env::temp_dir().join(format!("walleye-enter-qemu-{}", std::process::id()))
        }),
    })
}

/// The pinned image-install's dry run of the plan (it runs and writes nothing), and the enter's lines in it.
fn enter_image_install_sends(call: &Call) -> Result<Enter, Stop> {
    let said = |program: &str, arguments: &[&str]| -> Result<String, Stop> {
        let out = Command::new(program)
            .args(arguments)
            .current_dir(&call.lab)
            .output()
            .map_err(|e| Stop::Wrong(format!("{program}: {e}")))?;
        if !out.status.success() {
            return Err(Stop::Wrong(format!(
                "`{program} {}` ended {}: {}",
                arguments.join(" "),
                out.status,
                String::from_utf8_lossy(&out.stderr).trim()
            )));
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    };
    if !call.lab.join("bin/install-image-install.sh").is_file() {
        return Err(Stop::Wrong(format!(
            "{} is not the lab: no bin/install-image-install.sh",
            call.lab.display()
        )));
    }
    let image_install = said("sh", &["bin/install-image-install.sh"])?;
    let plan = call.plan.to_string_lossy();
    let dry_run = said(
        image_install.trim(),
        &["run", "now", "--plan", &plan, "--dry-run"],
    )?;
    let mut enter = Enter::of(&dry_run, &call.slot).map_err(Stop::Wrong)?;
    if let Some(word) = &call.overlay_option_added {
        enter = enter.with_overlay_option(word).map_err(Stop::Wrong)?;
    }
    if call.root_init_removed {
        enter = enter.without_the_roots_init().map_err(Stop::Wrong)?;
    }
    Ok(enter)
}

fn captured_start(case: Case, folder: &Path, seen: &start::Seen) -> Result<(), String> {
    let write = |name: &str, text: String| {
        std::fs::write(folder.join(name), text).map_err(|e| format!("{}: {e}", folder.display()))
    };
    std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    write("console.txt", seen.console.clone())?;
    write(
        "partition.txt",
        format!("before {}\nafter {}\n", seen.sum_before, seen.sum_after),
    )?;
    let end = if seen.restarted {
        "restarted"
    } else {
        "still running"
    };
    write("end.txt", format!("{end} after {} s\n", seen.seconds))?;
    if case != Case::Kept {
        return Ok(());
    }
    // written also with no count: an earlier run's file is not left beside this one, and the stray bytes are said
    write("pets.txt", seen.pets.text())
}

fn captured(folder: &Path, sent: &[String], seen: &Seen) -> Result<(), String> {
    let write = |name: &str, text: String| {
        std::fs::write(folder.join(name), text).map_err(|e| format!("{}: {e}", folder.display()))
    };
    std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    write("sent.txt", sent.join("\n") + "\n")?;
    write("telnet.txt", seen.telnet.clone())?;
    write("console.txt", seen.console.clone())?;
    write(
        "partition.txt",
        format!("before {}\nafter {}\n", seen.sum_before, seen.sum_after),
    )
}
