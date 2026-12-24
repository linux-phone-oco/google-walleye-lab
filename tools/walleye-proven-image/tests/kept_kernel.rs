//! An image that stands on an earlier image's tag, run as the program: proven-5 keeps proven-4's kernel
//! (its row's `keeps_kernel_of`), so its built kernel and dtb are proven-4's byte for byte, or the first
//! check fails. The lab is this repository's device.toml, tests/host/proven-images.toml and
//! kernel/topics.toml; the two built folders are made up in a temporary folder and hold no real image, so
//! only the first check's line is read - [images.proven-4]'s sha256 is made the made-up boot.img's.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const CHECK: &str = "the image is declared on its tag of the list proven";
const KERNEL: &str = "parts/kernel";
const DTB: &str = "parts/qcom/msm8998-google-walleye.dtb";
const BOOT: &str = "pack/boot.img";

fn sha256(of: &Path) -> String {
    let out = Command::new("sha256sum").arg(of).output().unwrap();
    assert!(out.status.success(), "sha256sum {}", of.display());
    let said = String::from_utf8(out.stdout).unwrap();
    said.split_whitespace().next().unwrap().to_string()
}

fn put(folder: &Path, file: &str, holds: &str) {
    let at = folder.join(file);
    fs::create_dir_all(at.parent().unwrap()).unwrap();
    fs::write(at, holds).unwrap();
}

/// A temporary folder with a lab (`lab/`) and the built folders of proven-4 and proven-5 (`build/NAME`),
/// their kernel and dtb the same, proven-4's with its sums and its boot image declared.
struct Made {
    dir: PathBuf,
}

impl Made {
    fn new(name: &str) -> Made {
        let dir = std::env::temp_dir().join(format!("kept-kernel-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let made = Made { dir };
        for image in ["proven-4", "proven-5"] {
            let build = made.build(image);
            put(&build, KERNEL, "the kernel of tag 4");
            put(&build, DTB, "the dtb of tag 4");
            put(&build, BOOT, &format!("the boot image of {image}"));
        }
        let kept = made.build("proven-4");
        let sums: String = [KERNEL, DTB, BOOT]
            .iter()
            .map(|file| format!("{}  {file}\n", sha256(&kept.join(file))))
            .collect();
        put(&kept, "SHA256SUMS", &sums);
        let real = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        for file in ["tests/host/proven-images.toml", "kernel/topics.toml"] {
            put(
                &made.dir.join("lab"),
                file,
                &fs::read_to_string(real.join(file)).unwrap(),
            );
        }
        let manifest = fs::read_to_string(real.join("device.toml")).unwrap();
        let table: toml::Table = manifest.parse().unwrap();
        let declared = table["images"]["proven-4"]["sha256"].as_str().unwrap();
        let changed = manifest.replace(declared, &sha256(&kept.join(BOOT)));
        assert_ne!(changed, manifest);
        put(&made.dir.join("lab"), "device.toml", &changed);
        made
    }

    fn build(&self, image: &str) -> PathBuf {
        self.dir.join("build").join(image)
    }

    /// The line the program prints for the first check of proven-5.
    fn line(&self) -> String {
        let out = Command::new(env!("CARGO_BIN_EXE_walleye-proven-image"))
            .args(["--image", "proven-5", "--lab"])
            .arg(self.dir.join("lab"))
            .arg("--build")
            .arg(self.build("proven-5"))
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout).to_string();
        text.lines()
            .find(|l| l.contains(CHECK))
            .unwrap_or_else(|| panic!("no line of the check in:\n{text}"))
            .to_string()
    }
}

impl Drop for Made {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn an_image_whose_kernel_and_dtb_are_the_kept_images_stands_on_its_tag() {
    let line = Made::new("equal").line();
    assert!(line.starts_with(&format!("ok   {CHECK}")), "{line}");
    assert!(
        line.contains("on int/walleye/proven/v7.3/4") && line.contains("keeps proven-4's kernel"),
        "{line}"
    );
}

#[test]
fn a_step_that_changes_the_kernel_or_the_dtb_while_the_tag_does_not_move_is_refused() {
    for (file, name) in [(KERNEL, "other-kernel"), (DTB, "other-dtb")] {
        let made = Made::new(name);
        put(&made.build("proven-5"), file, "another build");
        let line = made.line();
        assert!(line.starts_with(&format!("FAIL {CHECK}")), "{line}");
        assert!(
            line.contains(&format!("{file} is not proven-4's")),
            "{line}"
        );
    }
}

#[test]
fn a_kept_images_folder_that_is_not_here_is_not_known_yet_never_a_pass() {
    for (gone, name) in [("proven-4", "no-kept"), ("proven-5", "unbuilt")] {
        let made = Made::new(name);
        fs::remove_dir_all(made.build(gone)).unwrap();
        let line = made.line();
        assert!(
            line.starts_with(&format!("skip {CHECK}: no built image in")) && line.ends_with(gone),
            "{line}"
        );
    }
}

#[test]
fn a_kept_folder_that_is_not_the_declared_images_is_refused() {
    let made = Made::new("another-boot");
    put(&made.build("proven-4"), BOOT, "another boot image");
    let line = made.line();
    assert!(line.starts_with(&format!("FAIL {CHECK}")), "{line}");
    assert!(
        line.contains("not the sha256 [images.proven-4] declares"),
        "{line}"
    );
    // its parts changed since they were summed: they are not what was packed
    let made = Made::new("parts-changed");
    for image in ["proven-4", "proven-5"] {
        put(&made.build(image), KERNEL, "changed in both folders");
    }
    let line = made.line();
    assert!(line.starts_with(&format!("FAIL {CHECK}")), "{line}");
    assert!(line.contains("SHA256SUMS"), "{line}");
}
