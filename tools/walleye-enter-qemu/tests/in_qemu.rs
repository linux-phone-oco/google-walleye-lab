//! The tool itself on the lab host, where the built pack and an aarch64 QEMU are: the enter as osfact sends
//! it passes, and with a made-up overlay option it fails at that line. Elsewhere (CI has neither) it says
//! what is not there and is not known yet - WALLEYE_ENTER_QEMU=required makes that a failure.
//! QEMU: WALLEYE_QEMU_AARCH64, or qemu-system-aarch64 on PATH (the lab's: build/qemu.nix).

use std::process::Command;

fn tool(arguments: &[&str]) -> (Option<i32>, String) {
    let lab = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let work = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "in-qemu-{}-{}",
        std::process::id(),
        arguments.len()
    ));
    let out = Command::new(env!("CARGO_BIN_EXE_walleye-enter-qemu"))
        .args(["--lab", lab, "--work"])
        .arg(&work)
        .args(arguments)
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&work);
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

#[test]
fn the_enter_passes_as_sent_and_fails_with_a_made_up_overlay_option_or_a_root_without_its_init() {
    let (as_sent, made_up, no_init) = std::thread::scope(|s| {
        let as_sent = s.spawn(|| tool(&[]));
        let made_up = s.spawn(|| tool(&["--overlay-option-added", "walleye-made-up"]));
        // three arguments, so its work folder is its own (the folder is named by their number)
        let no_init = s.spawn(|| tool(&["--root-init-removed", "--slot", "b"]));
        (
            as_sent.join().unwrap(),
            made_up.join().unwrap(),
            no_init.join().unwrap(),
        )
    });
    if as_sent.0 == Some(2) {
        assert!(
            std::env::var("WALLEYE_ENTER_QEMU").as_deref() != Ok("required"),
            "{}",
            as_sent.1
        );
        eprint!("{}", as_sent.1);
        return;
    }
    assert_eq!(as_sent.0, Some(0), "{}", as_sent.1);
    assert!(
        as_sent.1.contains("\npass walleye-enter-qemu host "),
        "{}",
        as_sent.1
    );
    assert_eq!(made_up.0, Some(1), "{}", made_up.1);
    assert!(
        made_up.1.contains("FAIL every line osfact sends for the enter ends 0 in the ramdisk's shell: ended 255: `mount -t overlay ")
            && made_up.1.contains("ok the partition is not written up to the root's init"),
        "{}",
        made_up.1
    );
    assert_eq!(no_init.0, Some(1), "{}", no_init.1);
    assert!(
        no_init.1.contains("FAIL the hand-over line ends 0 in the ramdisk's shell, or is never answered: ended 2: `switch_root /mm /sbin/init`: walleye-switch-root: /mm/sbin/init is not an executable of the root")
            && no_init.1.contains("ok the partition is not written up to the root's init"),
        "{}",
        no_init.1
    );
}
