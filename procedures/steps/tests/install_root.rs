//! device.toml's [install.root] `receive`, run here as the shell line it is, against stand-ins for the programs it
//! runs: it takes the pushed root only when the released petter has said it holds its watchdog, and else drains the
//! push and ends with 3 or 4, the status image-install reads from its status file into install.log. The petter's two
//! words are lab-tools' contract (lease-petter/src/klog.rs, `<4>lpoco-lease-petter: GUARDED: DEVICE DRIVER NODE`
//! and `UNGUARDED: WHY`). What a line does on the phone is the keeper's run.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Command;

const GUARDED: &str =
    "[    2.1] lpoco-lease-petter: GUARDED: /dev/watchdog0 qcom_wdt 17817000.watchdog";
const UNGUARDED: &str = "[    2.1] lpoco-lease-petter: UNGUARDED: not opening the watchdog";

fn receive() -> String {
    let manifest = concat!(env!("CARGO_MANIFEST_DIR"), "/../../device.toml");
    let table: toml::Table = fs::read_to_string(manifest).unwrap().parse().unwrap();
    table["install"]["root"]["receive"]
        .as_str()
        .expect("[install.root] receive")
        .to_string()
}

/// The receiver's status, and whether what was sent reached its standard output (where image-install puts `to`).
fn run(name: &str, petter_in_image: bool, kernel_log: &str) -> (i32, bool) {
    let dir: PathBuf = std::env::temp_dir().join(format!("receive-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("bin")).unwrap();
    let program = |name: &str, body: &str| {
        let path = dir.join("bin").join(name);
        fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    };
    fs::write(dir.join("kmsg"), format!("{kernel_log}\n")).unwrap();
    program("dmesg", &format!("cat {}", dir.join("kmsg").display()));
    program("nc", "echo the-pushed-root");
    if petter_in_image {
        program("lpoco-lease-petter", "exit 0");
    }
    let line = receive()
        .replace(
            "/bin/lpoco-lease-petter",
            &dir.join("bin/lpoco-lease-petter").display().to_string(),
        )
        .replace("sleep 1;", "/bin/sleep 0.01;");
    let out = Command::new("sh")
        .args(["-c", &line])
        .env(
            "PATH",
            format!(
                "{}:{}",
                dir.join("bin").display(),
                std::env::var("PATH").unwrap_or_default()
            ),
        )
        .output()
        .expect("sh runs");
    let _ = fs::remove_dir_all(&dir);
    (
        out.status.code().expect("a status"),
        String::from_utf8_lossy(&out.stdout).contains("the-pushed-root"),
    )
}

#[test]
fn a_guarded_boot_takes_the_root() {
    assert_eq!(run("guarded", true, GUARDED), (0, true));
    // the petter asks every beat: a watchdog taken after a first refusal guards the boot
    assert_eq!(
        run("later", true, &format!("{UNGUARDED}\n{GUARDED}")),
        (0, true)
    );
}

#[test]
fn an_unguarded_boot_drains_the_push_and_says_why_by_its_status() {
    // drained, so the send ends and image-install reads the status; nothing reaches the root's file
    assert_eq!(run("unguarded", true, UNGUARDED), (3, false));
    assert_eq!(run("silent", true, "[    2.1] something else"), (4, false));
}

#[test]
fn an_image_with_no_released_petter_is_received_as_before() {
    assert_eq!(run("hand-written", false, ""), (0, true));
}
