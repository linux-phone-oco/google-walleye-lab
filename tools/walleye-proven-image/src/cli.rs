//! walleye-proven-image's invocation surface, declared once with argenv.
//!   walleye-proven-image --image NAME [--lab DIR] [--kernel-repo DIR] [--build DIR] [--strict]
//!   walleye-proven-image --write-pack DIR [--lab DIR] [--strict]
//!   walleye-proven-image --reviewed-write [--lab DIR]

use argenv_resolve::*;

contract! {
    IMAGE: String = Input {
        key: "image",
        ty: Type::String,
        arg: Some(Arg { value_name: "NAME", ..Arg::long("image") }),
        env: Some(Env::new("WALLEYE_PROVEN_IMAGE")),
        summary: "The [images.NAME] of device.toml to read: an image of the list proven (proven-4).",
        ..Input::EMPTY
    };

    WRITE_PACK: String = Input {
        key: "write_pack",
        ty: Type::String,
        arg: Some(Arg { value_name: "DIR", ..Arg::long("write-pack") }),
        summary: "Read the first write's pack instead of an image: the folder walleye-debian-root --self-start kept (debian-root/self-start/SHA12). Absent: not known yet.",
        ..Input::EMPTY
    };

    REVIEWED_WRITE: bool = Input {
        key: "reviewed_write",
        ty: Type::Bool,
        arg: Some(Arg::long("reviewed-write")),
        summary: "Instead of an image or a pack: whether the pinned image-install still makes the reviewed first write, plan and dry run, from this lab's device.toml (stand-in images, no phone).",
        ..Input::EMPTY
    };

    LAB: String = Input {
        key: "lab",
        ty: Type::String,
        arg: Some(Arg { value_name: "DIR", ..Arg::long("lab") }),
        env: Some(Env::new("WALLEYE_PROVEN_IMAGE_LAB")),
        summary: "The lab: its device.toml, kernel/topics.toml, parts/ and tests/ (default: the current folder).",
        ..Input::EMPTY
    };

    KERNEL_REPO: String = Input {
        key: "kernel_repo",
        ty: Type::String,
        arg: Some(Arg { value_name: "DIR", ..Arg::long("kernel-repo") }),
        env: Some(Env::new("KERNEL_REPO")),
        summary: "The kernel clone that holds the image's tag (default: ~/Projects/linux-phone-oco/linux). Absent: not known yet.",
        ..Input::EMPTY
    };

    BUILD: String = Input {
        key: "build",
        ty: Type::String,
        arg: Some(Arg { value_name: "DIR", ..Arg::long("build") }),
        env: Some(Env::new("WALLEYE_PROVEN_IMAGE_BUILD")),
        summary: "The image's built folder (default: ~/Projects/walleye-build/NAME): parts/ and its pack - where device.toml declares a root_sha256, the folder of root/ (named by osfact) whose image-set.json names that root, with SHA256SUMS and pack.log in it; else (and where the image's row says pack_beside) pack/, with SHA256SUMS and pack.log beside it. The image whose kernel it keeps is read from the folder of that name beside it. Absent: not known yet.",
        ..Input::EMPTY
    };

    STRICT: bool = Input {
        key: "strict",
        ty: Type::Bool,
        arg: Some(Arg::long("strict")),
        summary: "Take a check that could not be read here (a skip) for a failure: how the image is read before a run on the phone.",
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
        "Usage: walleye-proven-image --image NAME [--lab DIR] [--kernel-repo DIR] [--build DIR] [--strict]\n       walleye-proven-image --write-pack DIR [--lab DIR] [--strict]\n       walleye-proven-image --reviewed-write [--lab DIR]\n\nRead a proven-N image that brings one unproven part up, on the lab host: the tag holds every topic of the list proven, the part's guard is in the tag's source and in what was built, the dtb turns the part on, the root composes every proven part with its run and that one part unproven, and the plan of its first run (named in tests/host/proven-images.toml) writes nothing.\n\nWith --write-pack, read the pack of the first write to storage (walleye-debian-root --self-start) before its go: its plan is the reviewed one (rootfs to system_{other}, boot to boot_{other}, slot a its target and slot b kept, nothing made active or started), held to the pack's own plan-device.toml, which is what this lab's device.toml declares; its files are the pack's own and its root the proven one; and the dry run kept beside it, like the pinned image-install's of it now, is the reviewed one line for line.\nPrints one line per check (ok|FAIL|skip), then pass|fail|skip walleye-proven-image host DETAIL; exit 0 on pass, 2 on skip (1 with --strict), 1 on fail, 64 on a wrong call.\n\nArguments:\n",
    );
    for r in &Contract::records() {
        let sig = r.usage();
        if !sig.is_empty() {
            out.push_str(&format!(
                "  {sig:<24} {}\n",
                r.summary.clone().unwrap_or_default()
            ));
        }
    }
    out
}
