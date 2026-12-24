//! A fresh pack lands in a folder named by its root's content, and never over what is there (walleye_tries::pack_place). The packs are made-up files.

use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use walleye_tries::pack_place::{self, Placed};

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("pack-place-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn put(folder: &Path, file: &str, holds: &str) {
    let at = folder.join(file);
    fs::create_dir_all(at.parent().unwrap()).unwrap();
    fs::write(at, holds).unwrap();
}

fn a_pack(dir: &Path, boot: &str) -> PathBuf {
    let pack = dir.join("fresh");
    put(&pack, "rootfs.img", "a root");
    put(&pack, "boot.img", boot);
    put(&pack, "pack.log", &format!("built in {}", pack.display()));
    put(&pack, "work/tree-1.tar", "osfact's working file");
    pack
}

/// The first 12 hex of a rootfs's sha256.
fn name_of(rootfs: &str) -> String {
    Sha256::digest(rootfs.as_bytes())
        .iter()
        .take(6)
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn state(folder: &Path, file: &str) -> (String, SystemTime) {
    let at = folder.join(file);
    let modified = fs::metadata(&at).unwrap().modified().unwrap();
    (fs::read_to_string(at).unwrap(), modified)
}

#[test]
fn a_fresh_pack_is_moved_into_the_folder_named_by_its_roots_content() {
    let dir = scratch("new");
    let fresh = a_pack(&dir, "a boot image");
    let at = dir.join("root").join(name_of("a root"));
    assert_eq!(
        pack_place::pack(&fresh, &dir.join("root")),
        Ok(Placed::New(at.clone()))
    );
    assert!(!fresh.exists());
    assert_eq!(state(&at, "boot.img").0, "a boot image");
    assert_eq!(state(&at, "work/tree-1.tar").0, "osfact's working file");
}

#[test]
fn a_pack_that_is_there_already_is_left_as_it_is() {
    let dir = scratch("again");
    let into = dir.join("root");
    let Ok(Placed::New(at)) = pack_place::pack(&a_pack(&dir, "a boot image"), &into) else {
        panic!("not placed")
    };
    // a run's own log and the plans made in it are not the pack's: they do not differ it
    put(&at, "install.log", "a run");
    put(&at, "install.toml", "a plan");
    let before = state(&at, "boot.img");
    let fresh = a_pack(&dir, "a boot image");
    assert_eq!(
        pack_place::pack(&fresh, &into),
        Ok(Placed::AlreadyThere(at.clone()))
    );
    assert_eq!(state(&at, "boot.img"), before);
    assert!(state(&at, "pack.log").0.contains("built in"));
}

#[test]
fn other_bytes_under_the_same_name_are_refused_and_nothing_is_written() {
    let dir = scratch("other");
    let into = dir.join("root");
    let Ok(Placed::New(at)) = pack_place::pack(&a_pack(&dir, "a boot image"), &into) else {
        panic!("not placed")
    };
    let before = state(&at, "boot.img");
    // the same root, another boot image: another ramdisk
    let fresh = a_pack(&dir, "another boot image");
    let why = pack_place::pack(&fresh, &into).unwrap_err();
    assert!(
        why.contains("boot.img") && why.contains("other bytes"),
        "{why}"
    );
    assert_eq!(state(&at, "boot.img"), before);
    assert!(fresh.join("boot.img").exists());
    // and a file the new pack has that the folder lacks is another pack too
    let fresh = a_pack(&dir, "a boot image");
    put(&fresh, "packages", "one more");
    let why = pack_place::pack(&fresh, &into).unwrap_err();
    assert!(why.contains("packages"), "{why}");
    assert!(!at.join("packages").exists());
}

#[test]
fn a_pack_without_its_root_is_refused() {
    let dir = scratch("no-root");
    put(&dir.join("fresh"), "boot.img", "a boot image");
    let why = pack_place::pack(&dir.join("fresh"), &dir.join("root")).unwrap_err();
    assert!(why.contains("rootfs.img"), "{why}");
    assert!(!dir.join("root").exists());
}

#[test]
fn a_file_is_put_once_and_never_written_over() {
    let dir = scratch("file");
    put(&dir, "new", "bytes");
    let at = dir.join("there");
    assert_eq!(
        pack_place::file(&dir.join("new"), &at),
        Ok(Placed::New(at.clone()))
    );
    let before = state(&dir, "there");
    assert_eq!(
        pack_place::file(&dir.join("new"), &at),
        Ok(Placed::AlreadyThere(at.clone()))
    );
    put(&dir, "new", "other bytes");
    let why = pack_place::file(&dir.join("new"), &at).unwrap_err();
    assert!(why.contains("other bytes"), "{why}");
    assert_eq!(state(&dir, "there"), before);
}
