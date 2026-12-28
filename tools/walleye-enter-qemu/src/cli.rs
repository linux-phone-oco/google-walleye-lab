//! walleye-enter-qemu's invocation surface, declared once with argenv.
//!   walleye-enter-qemu [--plan FILE] [--lab DIR] [--qemu FILE] [--slot a|b] [--work DIR] [--capture DIR] [--overlay-option-added WORD] [--root-init-removed] [--from-storage [--case NAME]]

use argenv_resolve::*;

contract! {
    PLAN: String = Input {
        key: "plan",
        ty: Type::String,
        arg: Some(Arg { value_name: "FILE", ..Arg::long("plan") }),
        env: Some(Env::new("WALLEYE_ENTER_QEMU_PLAN")),
        summary: "The built pack's own install-steps.toml: it names boot.img, rootfs.img and [install.partition_root] (default: ~/Projects/walleye-build/proven-4-lease/pack/install-steps.toml). Absent: not known yet.",
        ..Input::EMPTY
    };

    LAB: String = Input {
        key: "lab",
        ty: Type::String,
        arg: Some(Arg { value_name: "DIR", ..Arg::long("lab") }),
        env: Some(Env::new("WALLEYE_ENTER_QEMU_LAB")),
        summary: "The lab: its bin/install-image-install.sh gives the pinned image-install, asked for the plan's dry run (default: the current folder).",
        ..Input::EMPTY
    };

    QEMU: String = Input {
        key: "qemu",
        ty: Type::String,
        arg: Some(Arg { value_name: "FILE", ..Arg::long("qemu") }),
        env: Some(Env::new("WALLEYE_QEMU_AARCH64")),
        summary: "qemu-system-aarch64 (default: the one on PATH; the lab's is `$(nix-build --no-out-link build/qemu.nix)/bin/qemu-system-aarch64`). Absent: not known yet.",
        ..Input::EMPTY
    };

    SLOT: String = Input {
        key: "slot",
        ty: Type::String,
        arg: Some(Arg { value_name: "a|b", ..Arg::long("slot") }),
        env: Some(Env::new("WALLEYE_ENTER_QEMU_SLOT")),
        summary: "The slot that stands for the plan's {other}, which image-install reads from the phone at a run (default: b, either shows the same for the enter; with --from-storage a, the partition the image's init looks for).",
        ..Input::EMPTY
    };

    WORK: String = Input {
        key: "work",
        ty: Type::String,
        arg: Some(Arg { value_name: "DIR", ..Arg::long("work") }),
        env: Some(Env::new("WALLEYE_ENTER_QEMU_WORK")),
        summary: "Where the kernel, the ramdisk and the disk (the rootfs's size and a little) are made (default: a folder of this run's own under the temporary folder, removed at the end; one given here is kept).",
        ..Input::EMPTY
    };

    CAPTURE: String = Input {
        key: "capture",
        ty: Type::String,
        arg: Some(Arg { value_name: "DIR", ..Arg::long("capture") }),
        env: Some(Env::new("WALLEYE_ENTER_QEMU_CAPTURE")),
        summary: "Keep what the run left there: sent.txt, telnet.txt, console.txt, partition.txt.",
        ..Input::EMPTY
    };

    OVERLAY_OPTION_ADDED: String = Input {
        key: "overlay_option_added",
        ty: Type::String,
        arg: Some(Arg { value_name: "WORD", ..Arg::long("overlay-option-added") }),
        env: Some(Env::new("WALLEYE_ENTER_QEMU_OVERLAY_OPTION_ADDED")),
        summary: "Add WORD to the overlay line's options before it is sent: a made-up one shows the check failing.",
        ..Input::EMPTY
    };

    ROOT_INIT_REMOVED: bool = Input {
        key: "root_init_removed",
        ty: Type::Bool,
        arg: Some(Arg::long("root-init-removed")),
        env: Some(Env::new("WALLEYE_ENTER_QEMU_ROOT_INIT_REMOVED")),
        summary: "Remove the root's init from the overlay before the hand-over is asked (the partition is not written): a made-up root that shows the hand-over line refused.",
        ..Input::EMPTY
    };

    FROM_STORAGE: bool = Input {
        key: "from_storage",
        ty: Type::Bool,
        arg: Some(Arg::long("from-storage")),
        env: Some(Env::new("WALLEYE_ENTER_QEMU_FROM_STORAGE")),
        summary: "Instead of the enter: start the image that enters its root by itself (--plan: the install-steps.toml of walleye-debian-root --self-start), with no host, once per case (--case). No --lab, no dry run.",
        ..Input::EMPTY
    };

    CASE: String = Input {
        key: "case",
        ty: Type::String,
        arg: Some(Arg { value_name: "NAME", ..Arg::long("case") }),
        env: Some(Env::new("WALLEYE_ENTER_QEMU_CASE")),
        summary: "With --from-storage, the one case to start: as-written, init-crashes, init-hangs, other-label or kept (default: all five).",
        ..Input::EMPTY
    };

    HELP: bool = Input {
        key: "help",
        ty: Type::Bool,
        arg: Some(Arg { short: Some('h'), ..Arg::long("help") }),
        summary: "Print this usage and stop.",
        ..Input::EMPTY
    };
}

/// The usage `--help` prints, read from the declaration above.
pub fn usage() -> String {
    let mut out = String::from(
        "Usage: walleye-enter-qemu [--plan FILE] [--lab DIR] [--qemu FILE] [--slot a|b] [--work DIR] [--capture DIR] [--overlay-option-added WORD] [--root-init-removed] [--from-storage [--case NAME]]\n\nWith --from-storage, the image that enters its root by itself is started from a GPT partition with no host, once per case, and judged by its console: the root entered and left at the petter's window (as-written: there is no watchdog, so the root's lease is not read), a crashing or a hanging init falling back, another label refused; kept: the unchanged root on a stand-in watchdog on a second serial port, its own lease taken, a pet every 2 s until 600 s past that first lease's end, so the lease is renewed (about 25 minutes); the partition never written. Not modelled: the bootloader, the gadget (a stand-in), UFS, the SoC watchdog and its bite.\n\nOff the phone, on the lab host: QEMU boots the plan's boot.img - its own kernel and ramdisk - with the plan's rootfs.img as the partition [install.partition_root] names; the lines the pinned image-install's dry run of the plan sends for the enter go over the ramdisk's telnet, each after the last one's answer.\nWhat it models: the ramdisk's shell taking those lines (busybox's mount with the overlay's options, the partition found by its GPT name, the hand-over to the root's init) and the partition's sha256 unchanged when the root's init has said its first line (the machine is ended there: what the root does later is not read). What it does not: the USB gadget (QEMU's network card is named usb0 before the image's init runs), UFS (a virtio disk), the SoC watchdog, the start from the slot, the lease across the hand-over, the root's health check - those stay the phone's.\nPrints one line per check (ok|FAIL), then pass|fail|skip walleye-enter-qemu host DETAIL; exit 0 on pass, 2 on skip (what it needs is not on this machine), 1 on fail or a wrong call.\n\nArguments:\n",
    );
    for r in &Contract::records() {
        let sig = r.usage();
        if !sig.is_empty() {
            out.push_str(&format!(
                "  {sig:<30} {}\n",
                r.summary.clone().unwrap_or_default()
            ));
        }
    }
    out
}
