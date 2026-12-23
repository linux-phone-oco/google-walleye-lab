//! walleye-enter-qemu: the enter of a root on a partition, proven off the phone. The procedure is [`run`];
//! what is read and judged is lib.rs, the machine is machine.rs.

use argenv_resolve::InputResolveExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use walleye_enter_qemu::cli::{self, Contract as C};
use walleye_enter_qemu::machine::{self, Parts};
use walleye_enter_qemu::{judge, Check, Declared, Enter, Seen};

/// Why a run gives no verdict: what it needs is not on this machine, or what it read is wrong.
enum Stop {
    NotKnownYet(String),
    Wrong(String),
}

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
    match run(&call) {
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
                "pass walleye-enter-qemu host {plan}: the image's ramdisk takes the enter in QEMU, {} checks pass",
                checks.len()
            );
        }
    }
}

fn run(call: &Call) -> Result<Vec<Check>, Stop> {
    let declared = declared_by_the_plan(call)?;
    let parts = parts_on_this_machine(call, &declared)?;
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

fn declared_by_the_plan(call: &Call) -> Result<Declared, Stop> {
    if !call.plan.is_file() {
        return Err(Stop::NotKnownYet(format!(
            "no built plan {}",
            call.plan.display()
        )));
    }
    let wrong = |why: String| Stop::Wrong(format!("{}: {why}", call.plan.display()));
    let text = std::fs::read_to_string(&call.plan).map_err(|e| wrong(e.to_string()))?;
    let plan: toml::Table = text
        .parse()
        .map_err(|e: toml::de::Error| wrong(e.to_string()))?;
    Declared::of(&plan, &call.slot).map_err(wrong)
}

fn parts_on_this_machine(call: &Call, declared: &Declared) -> Result<Parts, Stop> {
    for image in [&declared.boot, &declared.rootfs] {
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
