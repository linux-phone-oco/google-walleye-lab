//! Where an image's pack is found, run as the program. An image whose root device.toml declares (`root_sha256`) has its pack in the folder of its built
//! folder's `root/` whose image-set.json names that root - a folder osfact named by its content, so a new pack never lands on an old one; an image without one keeps `pack/`. The lab is this
//! repository's device.toml, tests/host/proven-images.toml and kernel/topics.toml; the built folders are made up in a temporary folder and hold no
//! real image, so only the lines of the checks named here are read.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const COMPOSES: &str = "the root composes the proven parts and the one unproven part";
const HOLDS: &str = "the image holds the built parts and is the declared one";
const STEPS: &str =
    "the plan of the declared steps writes the spare slot's system and boot and nothing else";

fn real(path: &str) -> String {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path);
    fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// proven-5's image set as osfact wrote it (~/Projects/walleye-build/proven-5, research walleye-proven-5-charger), and the sums it names.
const SET: &str =
    include_str!("../../../research/walleye-bootimage/2026-12-24-proven-5/image-set.json");
const SET_ROOTFS: &str = "46e7aabf061a5aa7566cf42c2eb3aec6228778c8a84e1a716ca7413aedc8adbe";
const SET_BOOT: &str = "761d428c868510ef4cad3dcfd3cc68133def73a621edf862175a332a7ecb739b";

/// The folder a pack is made in here: a name as osfact gives it, which says nothing of the root.
const PACK: &str = "root/bac04e287e7b";

/// A key of an image's table in device.toml.
fn declared(image: &str, key: &str) -> String {
    let manifest: toml::Table = real("device.toml").parse().unwrap();
    manifest["images"][image][key].as_str().unwrap().to_string()
}

/// The image set of a pack of the declared image: the captured set with that image's sums.
fn set_of(image: &str) -> String {
    SET.replace(SET_ROOTFS, &declared(image, "root_sha256"))
        .replace(SET_BOOT, &declared(image, "sha256"))
}

/// What is said of the folder of an image's pack that is not there.
fn not_there(image: &str) -> String {
    format!(
        "root/<pack of rootfs {}>",
        &declared(image, "root_sha256")[..12]
    )
}

fn put(folder: &Path, file: &str, holds: &str) {
    let at = folder.join(file);
    fs::create_dir_all(at.parent().unwrap()).unwrap();
    fs::write(at, holds).unwrap();
}

/// A temporary folder with a lab (`lab/`) and one built folder (`build/`).
struct Made {
    dir: PathBuf,
}

impl Made {
    fn new(name: &str) -> Made {
        let dir = std::env::temp_dir().join(format!("by-content-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let made = Made { dir };
        for file in [
            "device.toml",
            "tests/host/proven-images.toml",
            "kernel/topics.toml",
        ] {
            put(&made.dir.join("lab"), file, &real(file));
        }
        made
    }

    fn build(&self) -> PathBuf {
        self.dir.join("build")
    }

    /// The image set of the pack in `folder` of the built folder.
    fn set(&self, folder: &str, holds: &str) {
        put(&self.build().join(folder), "image-set.json", holds);
    }

    /// A pack in `folder` of the built folder whose root.tar.gz composes what `composition` says.
    fn pack(&self, folder: &str, composition: &str) {
        let pack = self.build().join(folder);
        put(&pack, "boot.img", "a boot image");
        let tree = self.dir.join("tree");
        put(&tree, "usr/share/osfact/composition", composition);
        let done = Command::new("tar")
            .arg("-czf")
            .arg(pack.join("root.tar.gz"))
            .arg("-C")
            .arg(&tree)
            .arg("./usr/share/osfact/composition")
            .status()
            .unwrap();
        assert!(done.success());
    }

    fn line(&self, image: &str, check: &str) -> String {
        let out = Command::new(env!("CARGO_BIN_EXE_walleye-proven-image"))
            .args(["--image", image, "--lab"])
            .arg(self.dir.join("lab"))
            .arg("--build")
            .arg(self.build())
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout).to_string();
        text.lines()
            .find(|l| l.contains(check))
            .unwrap_or_else(|| panic!("no line of the check in:\n{text}"))
            .to_string()
    }
}

impl Drop for Made {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

/// proven-4's composition is proven-5's too: the same parts with their runs on the same tag.
fn composition() -> String {
    real("research/walleye-bootimage/2026-12-03-proven-4/composition.txt")
}

#[test]
fn an_image_whose_root_is_declared_is_read_from_the_folder_whose_image_set_names_it() {
    let made = Made::new("declared");
    made.pack("pack", "part other unproven\n");
    let line = made.line("proven-5", COMPOSES);
    assert!(
        line.starts_with(&format!("skip {COMPOSES}: no built image in"))
            && line.ends_with(&not_there("proven-5")),
        "{line}"
    );
    // another image's pack and one still being built are not it
    made.pack("root/0123456789ab", "part other unproven\n");
    made.set("root/0123456789ab", &set_of("proven-4-lease"));
    made.set("root/.packing-1", &set_of("proven-5"));
    let line = made.line("proven-5", COMPOSES);
    assert!(line.ends_with(&not_there("proven-5")), "{line}");
    made.pack(PACK, &composition());
    made.set(PACK, &set_of("proven-5"));
    let line = made.line("proven-5", COMPOSES);
    assert!(line.starts_with(&format!("ok   {COMPOSES}")), "{line}");
}

#[test]
fn of_two_packs_of_one_root_the_one_of_the_declared_boot_image_is_read_and_two_alike_are_refused() {
    let made = Made::new("two-packs");
    made.pack(PACK, &composition());
    made.set(PACK, &set_of("proven-5"));
    made.pack("root/0123456789ab", "part other unproven\n");
    let other_boot = set_of("proven-5").replace(&declared("proven-5", "sha256"), &"0".repeat(64));
    made.set("root/0123456789ab", &other_boot);
    let line = made.line("proven-5", COMPOSES);
    assert!(line.starts_with(&format!("ok   {COMPOSES}")), "{line}");
    made.set("root/0123456789ab", &set_of("proven-5"));
    let line = made.line("proven-5", COMPOSES);
    assert!(
        line.starts_with(&format!("FAIL {COMPOSES}"))
            && line.contains("0123456789ab")
            && line.contains("bac04e287e7b"),
        "{line}"
    );
}

#[test]
fn an_image_without_a_declared_root_keeps_pack() {
    let made = Made::new("undeclared");
    made.pack(PACK, &composition());
    made.set(PACK, &set_of("proven-5"));
    let line = made.line("proven-4", COMPOSES);
    assert!(line.starts_with(&format!("skip {COMPOSES}")), "{line}");
    made.pack("pack", &composition());
    let line = made.line("proven-4", COMPOSES);
    assert!(line.starts_with(&format!("ok   {COMPOSES}")), "{line}");
}

/// proven-4-lease was packed before a pack's folder was named by its content: device.toml declares its root,
/// its row says its pack lies in `pack/` (`pack_beside`), and that folder is held to the declared root too.
#[test]
fn an_image_packed_before_folders_were_named_by_content_keeps_pack_and_its_root_is_held() {
    let folder = not_there("proven-4-lease");
    let made = Made::new("beside");
    made.pack("pack", &composition());
    let line = made.line("proven-4-lease", COMPOSES);
    assert!(line.starts_with(&format!("ok   {COMPOSES}")), "{line}");
    put(&made.build(), "pack/rootfs.img", "another root");
    let line = made.line("proven-4-lease", HOLDS);
    assert!(
        line.contains(
            "pack/rootfs.img is not the sha256 [images.proven-4-lease] declares as root_sha256"
        ),
        "{line}"
    );
    // without the row's word its pack is the folder its root names; a word that is neither true nor false is refused
    let rows = made.dir.join("lab/tests/host/proven-images.toml");
    let real = fs::read_to_string(&rows).unwrap();
    let word = real
        .lines()
        .find(|l| l.starts_with("pack_beside = "))
        .expect("the lease's row says where its pack lies");
    fs::write(&rows, real.replace(word, "")).unwrap();
    let line = made.line("proven-4-lease", COMPOSES);
    assert!(
        line.starts_with(&format!("skip {COMPOSES}")) && line.ends_with(&folder),
        "{line}"
    );
    fs::write(&rows, real.replace(word, "pack_beside = \"yes\"")).unwrap();
    let line = made.line("proven-4-lease", COMPOSES);
    assert!(line.contains("pack_beside is not true or false"), "{line}");
}

#[test]
fn a_folder_whose_rootfs_is_not_the_declared_root_is_refused_by_name() {
    let folder = PACK;
    let made = Made::new("other-root");
    made.pack(folder, &composition());
    made.set(folder, &set_of("proven-5"));
    put(&made.build().join(folder), "rootfs.img", "another root");
    let line = made.line("proven-5", HOLDS);
    assert!(line.starts_with(&format!("FAIL {HOLDS}")), "{line}");
    assert!(
        line.contains(&format!(
            "{folder}/rootfs.img is not the sha256 [images.proven-5] declares as root_sha256"
        )),
        "{line}"
    );
}

/// proven-6 is a Debian image: its pack is walleye-debian-root's folder, named beside the built folders, and its root composes the `debian`
/// composition (the captured file of that root).
#[test]
fn a_debian_images_pack_is_walleye_debian_roots_folder_and_its_root_the_debian_composition() {
    let folder = "debian-root/root/f18e98949556";
    let made = Made::new("debian");
    // no built folder of proven-6's own: nothing of a Debian image lies in one
    let line = made.line("proven-6", COMPOSES);
    assert!(
        line.starts_with(&format!("skip {COMPOSES}: no built image in")) && line.ends_with(folder),
        "{line}"
    );
    // the composition file its row keeps
    let kept = "research/walleye-bootimage/2026-12-24-proven-6-debian/composition.txt";
    put(&made.dir.join("lab"), kept, &real(kept));
    made.pack(made.dir.join(folder).to_str().unwrap(), &real(kept));

    let line = made.line("proven-6", COMPOSES);
    assert!(line.starts_with(&format!("ok   {COMPOSES}")), "{line}");
}

/// The declared steps' plan a run would take is that folder's, never `pack/`'s.
#[test]
fn the_steps_plan_is_read_from_the_folder_named_by_the_root() {
    let folder = PACK;
    let made = Made::new("steps");
    made.pack("pack", &composition());
    put(&made.build(), "pack/install-steps.toml", "");
    // the plan proven-5's row names, and the plan and dry run that stand for its dry run: at those paths the ones
    // made again with the battery's floor, the dry run the pinned release's
    for (capture, at) in [
        (
            "2026-12-29-image-install-090/proven-5-install-steps.toml",
            "2026-12-24-proven-5/install-steps.toml",
        ),
        (
            "2026-12-29-image-install-090/install-steps.toml",
            "2026-12-24-step-2-dry-run-on-image-install/install-steps.toml",
        ),
        (
            "2026-12-29-image-install-090/dry-run.txt",
            "2026-12-24-step-2-dry-run-on-image-install/dry-run.txt",
        ),
    ] {
        let capture = format!("research/walleye-bootimage/{capture}");
        let at = format!("research/walleye-bootimage/{at}");
        put(&made.dir.join("lab"), &at, &real(&capture));
    }
    let line = made.line("proven-5", STEPS);
    assert!(
        line.starts_with(&format!("skip {STEPS}: no built image in"))
            && line.ends_with(&not_there("proven-5")),
        "{line}"
    );
    made.set(folder, &set_of("proven-5"));
    put(&made.build().join(folder), "boot.img", "a boot image");
    let line = made.line("proven-5", STEPS);
    assert!(line.starts_with(&format!("FAIL {STEPS}")), "{line}");
    assert!(
        line.contains(&format!("{folder}/install-steps.toml is not there")),
        "{line}"
    );
    // a row that names the folder of its pack's plans made again has the plan read from there, and no other folder
    let rows = made.dir.join("lab/tests/host/proven-images.toml");
    let real = fs::read_to_string(&rows).unwrap();
    assert!(real.contains("[proven-5]\n"));
    let named = |folder: &str| {
        real.replace(
            "[proven-5]\n",
            &format!("[proven-5]\nplans_folder = \"{folder}\"\n"),
        )
    };
    fs::write(&rows, named("plans-0123456789ab")).unwrap();
    let line = made.line("proven-5", STEPS);
    assert!(
        line.contains(&format!(
            "{folder}/plans-0123456789ab/install-steps.toml is not there"
        )),
        "{line}"
    );
    fs::write(&rows, named("../elsewhere")).unwrap();
    let line = made.line("proven-5", STEPS);
    assert!(
        line.starts_with(&format!("FAIL {STEPS}")) && line.contains("not a folder"),
        "{line}"
    );
}
