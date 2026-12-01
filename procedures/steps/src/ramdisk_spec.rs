// SPDX-License-Identifier: MIT OR Apache-2.0
//! A ramdisk's gen_init_cpio spec, read before it is packed: every entry's folder is made by an earlier `dir` line.
//!
//! Why: the kernel unpacks a cpio one entry at a time and makes a folder with a plain mkdir, never its parents
//! (init/initramfs.c, `do_name` -> `init_mkdir`; a file is created the same way). An entry whose folder comes later in
//! the archive is skipped without a word. Seen: the nfc-defconfig image's `/lib/modules/7.3.0-.../kernel/...` entries
//! came before `dir /lib/modules`, so none of its five modules existed and every insmod failed (research
//! walleye-nfc-defconfig-image-run-insmod-fails; the archive's own listing, `xz -dc ramdisk | cpio -t`, shows the
//! order). `lpoco bringup initramfs build` packs a spec in the order it is written and does not check this.

/// The first entry of the spec whose folder was not made by an earlier `dir` line, as `(line number, path)`; none when every folder comes first.
pub fn first_entry_before_its_folder(spec: &str) -> Option<(usize, String)> {
    let mut made: Vec<String> = Vec::new();
    for (i, line) in spec.lines().enumerate() {
        let w: Vec<&str> = line.split_whitespace().collect();
        if w.len() < 2 || w[0].starts_with('#') || !["dir", "file", "nod", "slink"].contains(&w[0])
        {
            continue;
        }
        let path = w[1].trim_end_matches('/');
        let folder = match path.rfind('/') {
            Some(0) | None => "", // the root
            Some(at) => &path[..at],
        };
        if !folder.is_empty() && !made.iter().any(|m| m == folder) {
            return Some((i + 1, path.to_string()));
        }
        if w[0] == "dir" {
            made.push(path.to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// The specs of this lab's ramdisks: each is a file a build reads, none a copy typed here.
    const SPECS: [&str; 5] = [
        "build/initramfs-osfact-display/spec",
        "build/initramfs-osfact-display-nfc/spec",
        "build/initramfs-osfact-nfc/spec",
        "build/initramfs-slpi/spec",
        "research/walleye-bootimage/2026-12-01-nfc-defconfig-image/ramdisk.spec",
    ];

    fn lab_file(path: &str) -> String {
        let p = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(path);
        std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
    }

    #[test]
    fn a_file_before_its_folder_is_found_and_named() {
        let spec =
            "dir /lib 755 0 0\nfile /lib/modules/a/x.ko x.ko 644 0 0\ndir /lib/modules 755 0 0\n";
        assert_eq!(
            first_entry_before_its_folder(spec),
            Some((2, "/lib/modules/a/x.ko".to_string()))
        );
    }

    #[test]
    fn folders_made_in_order_and_the_root_are_fine() {
        let spec = "dir /bin 755 0 0\ndir /lib 755 0 0\ndir /lib/modules 755 0 0\nfile /lib/modules/x.ko x.ko 644 0 0\nfile /init init 755 0 0\n# a comment\nslink /bin/sh busybox 777 0 0\n";
        assert_eq!(first_entry_before_its_folder(spec), None);
    }

    /// The archive's own order, read with `xz -dc ramdisk | cpio -t` on the image 673a4ca3 (2026-12-01): `lib/modules/7.3.0-00012-g551243abf00a` is listed before `lib/modules`.
    #[test]
    fn every_ramdisk_spec_of_the_lab_makes_a_folder_before_what_is_in_it() {
        for spec in SPECS {
            assert_eq!(
                first_entry_before_its_folder(&lab_file(spec)),
                None,
                "{spec}"
            );
        }
    }
}
