//! The core against captured text, never typed stand-ins:
//!  - tests/fixtures/kernel-text/ufshcd-purge-guard-proven-4.txt and ufshcd-flag-path-proven-3.txt: the purge
//!    guard's lines of drivers/ufs/core/ufshcd.c in the tag int/walleye/proven/v7.3/4, and the same path in
//!    the tag /3, which is without topic/ufs-match-android (each file's first line says how it was taken);
//!  - research/walleye-bootimage/2026-12-03-proven-4/composition.txt and 2026-12-03-proven-3/composition.txt:
//!    usr/share/osfact/composition of the two packed roots;
//!  - research/walleye-bootimage/2026-12-03-proven-4/install-step-1.toml: the plan of the stage's step 1 (the
//!    pack's install.toml with read-only lines added to its check);
//!  - this lab's own device.toml and kernel/topics.toml; a case is that text with one line changed here.

use std::fs;
use std::path::PathBuf;
use toml::{Table, Value};
use walleye_proven_image::{
    apk_version, composes, composition_is, image, part_topics_fit, proven_list, proven_parts,
    release_in, ufs, Entry, TAG_STEM,
};

fn lab(path: &str) -> String {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path);
    fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn told_text() -> String {
    lab(walleye_proven_image::TOLD)
}

fn told() -> Table {
    table(&told_text())
}

fn table(text: &str) -> Table {
    text.parse().expect("toml")
}

const P4: &str = "research/walleye-bootimage/2026-12-03-proven-4";

#[test]
fn proven_4_is_declared_on_its_tag_and_brings_ufs_up() {
    let i = image(&table(&lab("device.toml")), &told(), "proven-4").unwrap();
    assert_eq!(i.kernel_tag, "int/walleye/proven/v7.3/4");
    assert_eq!(i.tag_number, 4);
    assert_eq!(i.unproven_part.as_deref(), Some(ufs::PART));
}

#[test]
fn an_image_whose_layer_tag_is_another_is_refused() {
    let moved = lab("device.toml").replacen(
        "tag = \"int/walleye/proven/v7.3/11\"",
        "tag = \"int/walleye/proven/v7.3/3\"",
        1,
    );
    // /3 is an earlier image's tag: the newest image's root would be packed naming it
    for name in ["proven-4", "proven-5"] {
        let e = image(&table(&moved), &told(), name).unwrap_err();
        assert!(
            e.contains("[layer.kernel] tag is int/walleye/proven/v7.3/3"),
            "{name}: {e}"
        );
    }
    // an older image, its layer's tag moved on to a later image's: it stands built, and is read on its own tag
    assert!(image(&table(&lab("device.toml")), &told(), "proven-3").is_ok());
}

/// Keeper run 35's research row (step 1 of the UFS stage: the composed base with UFS read from RAM).
const RUN_35: &str = "walleye-proven-4-run-35-ufs-reads-on-the-composed-base";

/// The two UFS topics are known-good by run 35, each at the commit the tag /4 merged: the second parents of
/// the tag's two last merges, `git log --first-parent --format='%p | %s' v7.3..int/walleye/proven/v7.3/4`
/// in the kernel clone (95c321bd73df: a0fa20ce4b45 d0b0b5fe91ac, merge topic/ufs-match-android;
/// 1beffe6e1dd8: 95c321bd73df f8202bcac426, merge topic/walleye-ufs), read 2026-12-12.
/// proven/8's three are known-good by run 77: the modem topics at the second parents of /5's two merges of
/// them (1c820ffc5b69, d571cffa1373), and the backport at its one commit on v7.3, read 2026-12-26.
/// proven/11's three are known-good by run 85, each at the second parent of the tag /8's merge of it
/// (`git log --first-parent --format='%p | %s' int/walleye/proven/v7.3/8`: cd3980bc9e7d, 58ff1dbc725e,
/// 5cdc03e0c6a5), read 2026-12-28.
/// proven/12's one is known-good by run 87, at the second parent of the tag /9's merge of it (`git log
/// --first-parent --format='%p | %s' int/walleye/proven/v7.3/9`: 1a9585858d88), read 2026-12-29.
/// proven/13's two are known-good by run 88, each at the second parent of the tag /10's merge of it (`git log
/// --first-parent --format='%p | %s' int/walleye/proven/v7.3/10`: 4978d45f284a, 0cbd1279f0cb), read 2026-12-29.
/// proven/14's one is known-good by run 89, at the second parent of the tag /11's merge of it (`git log
/// --first-parent --format='%p | %s' int/walleye/proven/v7.3/11`: 3c70b2eae190), read 2026-12-29.
#[test]
fn the_list_is_known_good_up_to_the_usb_gadgets_mend() {
    let list = proven_list(&table(&lab("kernel/topics.toml"))).unwrap();
    // the ten proven before the modem, then the two modem topics and the qrtr fix, then the fuel gauge's three,
    // then the phone's reserved ranges, then the vibrator's two (proven/13), then the USB gadget's mend (proven/14)
    assert_eq!(list.len(), 20);
    assert!(list.iter().all(|e| matches!(e, Entry::Proven { .. })));
    assert_eq!(
        list[19],
        Entry::Proven {
            branch: "topic/u-ether-stale-suspend".into(),
            commit: "98c46d753b2f".into(),
            run: "walleye-debian-12-run-89".into(),
        }
    );
    assert_eq!(
        list[16],
        Entry::Proven {
            branch: "topic/walleye-reserved".into(),
            commit: "832823e4a841".into(),
            run: "walleye-debian-10-run-87".into(),
        }
    );
    let by_88 = |branch: &str, commit: &str| Entry::Proven {
        branch: branch.into(),
        commit: commit.into(),
        run: "walleye-debian-11-run-88".into(),
    };
    assert_eq!(
        list[17..19],
        [
            by_88("topic/walleye-drv2624", "37d683387626"),
            by_88("topic/walleye-drv2624-board", "b73342b6dee4"),
        ]
    );
    let by_85 = |branch: &str, commit: &str| Entry::Proven {
        branch: branch.into(),
        commit: commit.into(),
        run: "walleye-debian-9-run-85".into(),
    };
    assert_eq!(
        list[13..16],
        [
            by_85("topic/walleye-fuel-gauge-rfc", "f77c77d5d24d"),
            by_85("topic/walleye-fuel-gauge-board", "081da5f9d40f"),
            by_85("topic/walleye-fuel-gauge-status", "727556c23273"),
        ]
    );
    let by_77 = |branch: &str, commit: &str| Entry::Proven {
        branch: branch.into(),
        commit: commit.into(),
        run: "debian-5-run-77".into(),
    };
    assert_eq!(
        list[10..13],
        [
            by_77("topic/walleye-modem", "c272ef99a4ff"),
            by_77("topic/htc-radio-smem", "20ac475908fb"),
            by_77("backport/qrtr-announce-again/v7.3", "1b4ffcf3bc92"),
        ]
    );
    assert_eq!(
        list[8..10],
        [
            Entry::Proven {
                branch: "topic/ufs-match-android".into(),
                commit: "d0b0b5fe91ac".into(),
                run: RUN_35.into(),
            },
            Entry::Proven {
                branch: "topic/walleye-ufs".into(),
                commit: "f8202bcac426".into(),
                run: RUN_35.into(),
            }
        ]
    );
    // the root part stays the image's one unproven part: its topics are named, and known-good fits
    for name in ["proven-4", "proven-4-lease"] {
        let i = image(&table(&lab("device.toml")), &told(), name).unwrap();
        assert_eq!(
            i.part_topics,
            ["topic/ufs-match-android", "topic/walleye-ufs"]
        );
        let said = part_topics_fit(&i, &list).unwrap();
        assert!(
            said.contains(&format!("topic/walleye-ufs (known-good by {RUN_35})")),
            "{said}"
        );
    }
}

/// The lab's list with one entry set back to trying: its state changed, its run and commit taken away.
fn list_with_trying(branch: &str) -> Vec<Entry> {
    let mut lists = table(&lab("kernel/topics.toml"));
    let entries = lists["lists"]["proven"]["entries"]
        .as_array_mut()
        .expect("entries");
    let entry = entries
        .iter_mut()
        .filter_map(|e| e.as_table_mut())
        .find(|e| e["branch"].as_str() == Some(branch))
        .expect("the entry");
    entry.insert("state".into(), "trying".into());
    entry.remove("test_run");
    entry.remove("tested_commit");
    proven_list(&lists).unwrap()
}

#[test]
fn a_parts_topic_still_trying_fits_and_another_trying_topic_is_refused() {
    let i = image(&table(&lab("device.toml")), &told(), "proven-4").unwrap();
    let said = part_topics_fit(&i, &list_with_trying("topic/walleye-ufs")).unwrap();
    assert!(said.contains("topic/walleye-ufs (trying)"), "{said}");
    let e = part_topics_fit(&i, &list_with_trying("topic/walleye-touch")).unwrap_err();
    assert!(
        e.contains("topic/walleye-touch") && e.contains("does not name as its part's"),
        "{e}"
    );
}

#[test]
fn a_part_without_topics_a_topic_off_the_list_and_topics_without_a_part_are_refused() {
    let list = proven_list(&table(&lab("kernel/topics.toml"))).unwrap();
    let manifest = table(&lab("device.toml"));
    let no_topics = told_text().replace(
        "topics = [\"topic/ufs-match-android\", \"topic/walleye-ufs\"]",
        "topics = []",
    );
    let i = image(&manifest, &table(&no_topics), "proven-4").unwrap();
    assert!(part_topics_fit(&i, &list)
        .unwrap_err()
        .contains("names no topics"));
    let off_list = told_text().replace("\"topic/walleye-ufs\"]", "\"topic/walleye-nfc\"]");
    let i = image(&manifest, &table(&off_list), "proven-4").unwrap();
    assert!(part_topics_fit(&i, &list)
        .unwrap_err()
        .contains("topic/walleye-nfc is not an entry of [lists.proven]"));
    let no_part = without_key(&manifest, "proven-4", "unproven_part");
    let i = image(&no_part, &told(), "proven-4").unwrap();
    assert!(part_topics_fit(&i, &list)
        .unwrap_err()
        .contains("names topics but [images.proven-4] declares no unproven_part"));
    // an image with no row and no part brings nothing up: it fits a list with nothing trying but a later image's
    let mut only_later = told();
    only_later.retain(|name, _| {
        matches!(
            name,
            "debian-3" | "debian-8" | "proven-11" | "proven-12" | "proven-13" | "proven-14"
        )
    });
    let i = image(&no_part, &only_later, "proven-4").unwrap();
    assert!(part_topics_fit(&i, &list_with_trying("topic/walleye-fuel-gauge-status")).is_ok());
    assert!(part_topics_fit(&i, &list_with_trying("topic/walleye-ufs"))
        .unwrap_err()
        .contains("declares no unproven_part"));
}

/// A Debian image with a kernel of its own and no root part to bring up (a change of the kernel alone): the kernel is
/// what its try proves, so its topics are named and may be trying without an unproven_part; another trying topic is
/// still refused.
#[test]
fn a_debian_images_own_kernel_is_unproven_without_a_root_part() {
    let manifest = without_key(&table(&lab("device.toml")), "proven-11", "unproven_part");
    let i = image(&manifest, &told(), "proven-11").unwrap();
    let said = part_topics_fit(&i, &list_with_trying("topic/walleye-fuel-gauge-status")).unwrap();
    assert!(
        said.contains("its own kernel")
            && said.contains("topic/walleye-fuel-gauge-status (trying)"),
        "{said}"
    );
    let e = part_topics_fit(&i, &list_with_trying("topic/walleye-ufs")).unwrap_err();
    assert!(e.contains("topic/walleye-ufs"), "{e}");
    // parts brought "with" an unproven part that no table names contradict: the part was forgotten
    let manifest = table(&lab("device.toml"));
    for (name, what) in [
        ("debian-3", "brings parts with its unproven one"),
        ("proven-9", "keeps another image's kernel"),
    ] {
        let without = without_key(&manifest, name, "unproven_part");
        let i = image(&without, &told(), name).unwrap();
        let e = part_topics_fit(&i, &list_with_trying("topic/walleye-ufs")).unwrap_err();
        assert!(
            e.contains("declares no unproven_part"),
            "{name}, {what}: {e}"
        );
    }
}

/// The manifest with one key of one image's table taken out.
fn without_key(manifest: &Table, name: &str, key: &str) -> Table {
    let mut changed = manifest.clone();
    changed["images"][name]
        .as_table_mut()
        .unwrap()
        .remove(key)
        .unwrap_or_else(|| panic!("[images.{name}] has no {key}"));
    changed
}

/// What the image brings up and the sum of its root are `[images.NAME]`'s (`unproven_part`, `root_sha256`, keys of
/// lpoco-lab's manifest), said there once: a row of the told table that still says either is refused.
#[test]
fn the_part_and_the_root_sum_are_the_manifests_and_are_said_nowhere_else() {
    let manifest = table(&lab("device.toml"));
    for name in ["proven-4-lease", "proven-5"] {
        let i = image(&manifest, &told(), name).unwrap();
        assert_eq!(i.unproven_part.as_deref(), Some(ufs::PART), "{name}");
        assert_eq!(
            i.root_sha256.as_deref(),
            manifest["images"][name]["root_sha256"].as_str(),
            "{name}"
        );
        assert!(i.root_sha256.is_some(), "{name}");
    }
    let undeclared = without_key(&manifest, "proven-4-lease", "root_sha256");
    let i = image(&undeclared, &told(), "proven-4-lease").unwrap();
    assert_eq!(i.root_sha256, None);
    for (key, is) in [
        ("unproven_part", "unproven_part"),
        ("steps_rootfs_sha256", "root_sha256"),
    ] {
        let mut told = told();
        told["proven-4-lease"]
            .as_table_mut()
            .unwrap()
            .insert(key.into(), "ufs".into());
        let e = image(&manifest, &told, "proven-4-lease").unwrap_err();
        assert!(
            e.contains(key) && e.contains(&format!("[images.proven-4-lease] {is}")),
            "{key}: {e}"
        );
    }
}

#[test]
fn an_empty_run_an_entry_twice_and_a_topic_named_twice_are_refused() {
    let real = lab("kernel/topics.toml");
    let empty = real.replacen(&format!("test_run = \"{RUN_35}\""), "test_run = \"\"", 1);
    assert!(proven_list(&table(&empty))
        .unwrap_err()
        .contains("topic/ufs-match-android: an empty tested_commit or test_run"));
    // the review's case: a known-good topic entered once more as trying, which the row would name
    let again = format!(
        "{real}\n[[lists.proven.entries]]\nbranch = \"topic/walleye-ufs\"\nstate = \"trying\"\n"
    );
    assert!(proven_list(&table(&again))
        .unwrap_err()
        .contains("topic/walleye-ufs is an entry of [lists.proven] twice"));
    let named_twice = told_text().replacen(
        "[\"topic/ufs-match-android\", \"topic/walleye-ufs\"]",
        "[\"topic/walleye-ufs\", \"topic/walleye-ufs\"]",
        1,
    );
    let i = image(
        &table(&lab("device.toml")),
        &table(&named_twice),
        "proven-4",
    )
    .unwrap();
    let list = proven_list(&table(&real)).unwrap();
    assert!(part_topics_fit(&i, &list)
        .unwrap_err()
        .contains("names the topic topic/walleye-ufs twice"));
}

#[test]
fn a_known_good_entry_without_its_run_is_refused() {
    let no_run = lab("kernel/topics.toml").replacen(&format!("test_run = \"{RUN_35}\"\n"), "", 1);
    assert_ne!(no_run, lab("kernel/topics.toml"));
    let e = proven_list(&table(&no_run)).unwrap_err();
    assert!(
        e.contains("topic/ufs-match-android") && e.contains("test_run"),
        "{e}"
    );
}

#[test]
fn the_packed_root_composes_the_proven_parts_and_ufs_alone_unproven() {
    let manifest = table(&lab("device.toml"));
    let i = image(&manifest, &told(), "proven-4").unwrap();
    let parts = proven_parts(&manifest);
    assert_eq!(parts.len(), 6);
    let said = composition_is(&lab(&format!("{P4}/composition.txt")), &i, &parts).unwrap();
    assert!(said.contains("ufs the one unproven"), "{said}");
}

#[test]
fn proven_3s_root_is_refused_as_proven_4s_naming_what_differs() {
    let manifest = table(&lab("device.toml"));
    let i = image(&manifest, &told(), "proven-4").unwrap();
    let e = composition_is(
        &lab("research/walleye-bootimage/2026-12-03-proven-3/composition.txt"),
        &i,
        &proven_parts(&manifest),
    )
    .unwrap_err();
    assert!(
        e.contains("part ufs unproven") && e.contains("proven/v7.3/3"),
        "{e}"
    );
}

#[test]
fn a_second_unproven_part_is_refused() {
    let manifest = table(&lab("device.toml"));
    let i = image(&manifest, &told(), "proven-4").unwrap();
    let two = format!(
        "{}part nfc unproven\n",
        lab(&format!("{P4}/composition.txt"))
    );
    assert!(composition_is(&two, &i, &proven_parts(&manifest))
        .unwrap_err()
        .contains("part nfc unproven"));
}

#[test]
fn the_purge_guard_is_read_in_the_tag_with_ufs_and_missed_in_the_tag_without() {
    assert!(ufs::purge_guard(&lab(
        "tests/fixtures/kernel-text/ufshcd-purge-guard-proven-4.txt"
    ))
    .is_ok());
    let e = ufs::purge_guard(&lab(
        "tests/fixtures/kernel-text/ufshcd-flag-path-proven-3.txt",
    ))
    .unwrap_err();
    assert!(e.contains("without topic/ufs-match-android"), "{e}");
}

#[test]
fn a_guard_that_lets_a_sender_through_or_an_opcode_by_is_refused() {
    let real = lab("tests/fixtures/kernel-text/ufshcd-purge-guard-proven-4.txt");
    // tests/host/ufs-match-android-selftest.sh's mutants, on the captured lines
    let no_refusal = real.replacen("\t\treturn -EPERM;", "\t\treturn 0;", 1);
    assert!(ufs::purge_guard(&no_refusal)
        .unwrap_err()
        .contains("1 senders"));
    let no_toggle = real.replacen("\tcase UPIU_QUERY_OPCODE_TOGGLE_FLAG:\n", "", 1);
    assert_ne!(no_toggle, real);
    assert!(ufs::purge_guard(&no_toggle)
        .unwrap_err()
        .contains("TOGGLE_FLAG"));
}

#[test]
fn step_1s_plan_boots_from_memory_and_names_no_write() {
    let plan = walleye_proven_image::told_of(&told(), "proven-4", "plan").unwrap();
    assert_eq!(plan, format!("{P4}/install-step-1.toml"));
    let said = ufs::plan_writes_nothing(&table(&lab(&plan))).unwrap();
    assert!(said.contains("boot-from-ram, push, enter"), "{said}");
}

/// The next image's plan is made from device.toml's own lines, so they are held to the same allow-list now.
#[test]
fn the_declared_receive_and_check_would_pass_in_a_plan_from_memory() {
    let root = &table(&lab("device.toml"))["install"]["root"];
    for key in ["receive", "check"] {
        let line = root[key].as_str().expect("a line");
        assert_eq!(ufs::command_writes(line), None, "{key}");
    }
}

#[test]
fn a_plan_that_flashes_or_whose_check_writes_a_disk_is_refused() {
    let real = lab(&format!("{P4}/install-step-1.toml"));
    let flashes = real.replacen("do = \"boot-from-ram\"", "do = \"flash\"", 1);
    assert!(ufs::plan_writes_nothing(&table(&flashes))
        .unwrap_err()
        .contains("`flash`"));
    let writes = real.replacen("cat /proc/partitions", "dd if=/dev/zero of=/dev/sda", 1);
    assert_ne!(writes, real);
    assert!(ufs::plan_writes_nothing(&table(&writes))
        .unwrap_err()
        .contains("/dev/zero"));
    let purges = real.replacen("cat /proc/mounts", "echo 1 > /sys/bus/platform/purge", 1);
    assert!(ufs::plan_writes_nothing(&table(&purges))
        .unwrap_err()
        .contains("purge"));
}

#[test]
fn an_fstab_that_names_a_disk_of_the_card_is_refused() {
    // Alpine's own two lines, as the packed root has them (cdrom and usbdisk, noauto)
    let alpine = "/dev/cdrom\t/media/cdrom\tiso9660\tnoauto,ro 0 0\n/dev/usbdisk\t/media/usb\tvfat\tnoauto,ro 0 0\n";
    assert!(ufs::fstab_names_no_card(alpine).is_ok());
    let with = format!("{alpine}/dev/sda13 /mnt ext4 ro 0 0\n");
    assert!(ufs::fstab_names_no_card(&with)
        .unwrap_err()
        .contains("/dev/sda13"));
}

#[test]
fn the_release_is_the_word_after_linux_version_and_a_version_is_its_numbers() {
    // the banner of proven/4's Image.gz, as `strings` shows its start
    let banner = b"\0\0Linux version 7.3.0-proven-4 (mll@lab) (clang";
    assert_eq!(release_in(banner).as_deref(), Some("7.3.0-proven-4"));
    assert_eq!(release_in(b"no banner"), None);
    // two records of the packed root's lib/apk/db/installed
    let db = "P:lpoco-health\nV:0.59.40-r0\nA:aarch64\n\nP:lpoco-health-openrc\nV:0.59.40-r0\n";
    assert_eq!(apk_version(db, "lpoco-health"), Some(vec![0, 59, 40]));
    assert!(apk_version(db, "lpoco-health").unwrap() >= ufs::HEALTH_AT_LEAST.to_vec());
    assert_eq!(apk_version(db, "neard"), None);
}

#[test]
fn a_guard_whose_first_condition_is_turned_round_is_refused() {
    let real = lab("tests/fixtures/kernel-text/ufshcd-purge-guard-proven-4.txt");
    // the review's two cases: the helper would let the purge flag through, its cases and `return true` still there
    let other_flag = real.replacen(
        "idn != QUERY_FLAG_IDN_PURGE_ENABLE",
        "idn == QUERY_FLAG_IDN_PURGE_ENABLE",
        1,
    );
    let quirked = real.replacen(
        "!(hba->dev_quirks & UFS_DEVICE_QUIRK_NO_PURGE)",
        "(hba->dev_quirks & UFS_DEVICE_QUIRK_NO_PURGE)",
        1,
    );
    for mutant in [other_flag, quirked] {
        assert_ne!(mutant, real);
        assert!(ufs::purge_guard(&mutant)
            .unwrap_err()
            .contains("does not start by letting through only"));
    }
}

#[test]
fn a_plans_command_that_could_write_is_refused_however_it_is_spelt() {
    // each a command the review showed the first word list let through
    for writes in [
        "mke2fs /dev/sda1",
        "parted /dev/sda mklabel gpt",
        "echo x > /dev/block/sda",
        "mount -o rw /dev/sda1 /mnt",
        "cat x | tee /dev/sda",
        "FLASH it",
        "echo 1 > /sys/block/sda/device/delete",
        "sh -c 'echo purge'",
        "cat /proc/partitions >> /mnt/log",
    ] {
        assert!(ufs::command_writes(writes).is_some(), "{writes}");
    }
    // and the readings and the way back of the real plan are let through
    for reads in [
        "dmesg | grep -i -e ufs -e purge",
        "for d in /sys/block/sd?; do echo $d size=$(cat $d/size) ro=$(cat $d/ro); done",
        "sync; echo b > /proc/sysrq-trigger",
        "ls /nowhere 2>&1; cat /tmp/ramp.log > /dev/null",
    ] {
        assert_eq!(ufs::command_writes(reads), None, "{reads}");
    }
}

#[test]
fn a_plan_that_pushes_outside_tmp_is_refused_and_the_plan_names_the_declared_image() {
    let real = lab(&format!("{P4}/install-step-1.toml"));
    let pushes = real.replacen("to = \"/tmp/root.tar.gz\"", "to = \"/mm/root.tar.gz\"", 1);
    assert_ne!(pushes, real);
    assert!(ufs::plan_writes_nothing(&table(&pushes))
        .unwrap_err()
        .contains("not into /tmp"));
    let declared = image(&table(&lab("device.toml")), &told(), "proven-4").unwrap();
    assert_eq!(
        ufs::plan_image(&table(&real), "boot"),
        Some(declared.sha256)
    );
    assert_eq!(ufs::plan_image(&table(&real), "nothing"), None);
}

#[test]
fn an_fstab_line_by_label_or_another_device_folder_is_refused() {
    for line in [
        "/dev/disk/by-partlabel/userdata /data ext4 ro 0 0",
        "/dev/mmcblk0p1 /mnt vfat ro 0 0",
        "PARTLABEL=system_a / ext4 ro 0 0",
        "/dev/cdrom /media/cdrom iso9660 ro 0 0",
    ] {
        assert!(ufs::fstab_names_no_card(line).is_err(), "{line}");
    }
    assert!(ufs::fstab_names_no_card("# a comment\n\ntmpfs /tmp tmpfs nosuid 0 0\n").is_ok());
}

/// An image's number counts compositions, a tag's counts kernels: proven-5 changes no kernel, so it stands
/// on proven-4's tag, and its row says whose kernel it keeps (`keeps_kernel_of`).
#[test]
fn an_image_that_keeps_an_earlier_images_kernel_stands_on_that_images_tag() {
    let i = image(&table(&lab("device.toml")), &told(), "proven-5").unwrap();
    assert_eq!(i.kernel_tag, "int/walleye/proven/v7.3/4");
    assert_eq!(i.tag_number, 4);
}

#[test]
fn an_earlier_tag_without_the_kept_kernels_name_or_with_a_wrong_one_is_refused() {
    let mut manifest = table(&lab("device.toml"));
    let images = manifest["images"].as_table_mut().unwrap();
    let on_the_tag = images["proven-4"].clone();
    for name in ["proven-6", "other"] {
        images.insert(name.into(), on_the_tag.clone());
    }
    // `image` read as `name`, its row naming `kept` as whose kernel it keeps (none: the row has no such key)
    let refused = |name: &str, kept: Option<&str>| {
        let mut told = told();
        let row = told
            .entry(name)
            .or_insert_with(|| Table::new().into())
            .as_table_mut()
            .unwrap();
        match kept {
            Some(kept) => row.insert("keeps_kernel_of".into(), kept.into()),
            None => row.remove("keeps_kernel_of"),
        };
        image(&manifest, &told, name).expect_err(&format!("{name} keeping {kept:?}"))
    };
    let why = refused("proven-5", None);
    assert!(
        why.contains("the image of that tag is proven-4, or a variant proven-4-WORD"),
        "{why}"
    );
    for (kept, says) in [
        ("proven-4-none", "declares no [images.proven-4-none]"),
        (
            "proven-3",
            "[images.proven-3] is on int/walleye/proven/v7.3/3, not on int/walleye/proven/v7.3/4",
        ),
        (
            "proven-5",
            "proven-5 is not a proven image of an earlier number than proven-5",
        ),
        (
            "proven-6",
            "proven-6 is not a proven image of an earlier number than proven-5",
        ),
        (
            "other",
            "other is not a proven image of an earlier number than proven-5",
        ),
    ] {
        let why = refused("proven-5", Some(kept));
        assert!(why.contains(says), "{kept}: {why}");
    }
    // the key is for an image whose number is past its tag's: not the tag's own image or its variant
    for name in ["proven-4", "proven-4-lease"] {
        let why = refused(name, Some("proven-4"));
        assert!(
            why.contains("an image whose number is past its tag's"),
            "{name}: {why}"
        );
    }
}

/// A variant of a tag's image - the same kernel under another ramdisk - is read by its own name (device.toml
/// [images.proven-4-lease], item walleye-ram-boot-held-by-a-host-lease); a name of another number is not one.
#[test]
fn a_variant_of_the_tags_image_is_read_and_another_number_is_refused() {
    let manifest = table(&lab("device.toml"));
    let i = image(&manifest, &told(), "proven-4-lease").unwrap();
    assert_eq!((i.tag_number, i.unproven_part.as_deref()), (4, Some("ufs")));
    for name in [
        "proven-5",
        "proven-4-",
        "proven-4-2",
        "proven-44",
        "proven-4--x",
        "proven-4-a/b",
        "proven-4-lease-2",
    ] {
        let mut renamed = manifest.clone();
        let images = renamed["images"].as_table_mut().unwrap();
        let row = images["proven-4-lease"].clone();
        images.insert(name.into(), row);
        // a row that names no kept kernel: proven-5's own row does, and is read elsewhere
        let mut told = told();
        if let Some(row) = told.get_mut(name).and_then(|row| row.as_table_mut()) {
            row.remove("keeps_kernel_of");
        }
        let e = image(&renamed, &told, name).unwrap_err();
        assert!(
            e.contains("the image of that tag is proven-4"),
            "{name}: {e}"
        );
    }
}

#[test]
fn a_root_packed_before_the_check_changed_is_held_to_its_copy_and_the_part_carries_the_labs() {
    let manifest = table(&lab("device.toml"));
    // proven-4's root was run on the phone (run 35) with the check as it was: its row names that copy,
    // which is not the lab's check of today
    let i = image(&manifest, &told(), "proven-4").unwrap();
    let held = ufs::check_of(&i);
    assert_eq!(held, format!("{P4}/ufs-sustained-read.sh.as-packed"));
    assert_ne!(lab(held), lab(ufs::CHECK_IN_LAB));
    // its variant's root was repacked for UFS step 2 (2026-12-13) and holds the lab's check of today
    let i = image(&manifest, &told(), "proven-4-lease").unwrap();
    assert_eq!(ufs::check_of(&i), ufs::CHECK_IN_LAB);
    // a row without the line holds its root to the lab's check
    let mut untold = told();
    untold["proven-4"]
        .as_table_mut()
        .unwrap()
        .remove("check_as_packed");
    let i = image(&manifest, &untold, "proven-4").unwrap();
    assert_eq!(ufs::check_of(&i), ufs::CHECK_IN_LAB);
    // the next root is packed from the part: its copy is the lab's check, byte for byte
    let part = table(&lab("parts/ufs.toml"));
    let content = part["file"][0]["content"].as_str().unwrap();
    assert_eq!(
        content.strip_prefix('\n').unwrap_or(content),
        lab(ufs::CHECK_IN_LAB)
    );
}

/// The modem part's check is walleye's own, byte for byte; on OpenRC rmtfs is told never to write the phone (the
/// modem's storage partitions are Android's too), by a part of its own: a systemd root refuses such a file.
#[test]
fn the_modem_part_carries_the_labs_check_and_lets_rmtfs_write_nothing() {
    let part = table(&lab("parts/modem.toml"));
    let openrc = table(&lab("parts/modem-openrc.toml"));
    assert_eq!(
        openrc["needs"].as_array().unwrap()[0].as_str(),
        Some("modem")
    );
    let file = |path: &str| {
        let files = if path.starts_with("etc/conf.d/") {
            openrc["file"].as_array().unwrap()
        } else {
            part["file"].as_array().unwrap()
        };
        let found = files.iter().find(|f| f["path"].as_str() == Some(path));
        let content = found.unwrap_or_else(|| panic!("no {path}"))["content"]
            .as_str()
            .unwrap();
        content.strip_prefix('\n').unwrap_or(content).to_string()
    };
    assert_eq!(
        file("usr/lib/lpoco-health/device/base/modem-up.sh"),
        lab("tests/health/base/modem-up.sh")
    );
    let conf: Vec<String> = file("etc/conf.d/rmtfs")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(str::to_string)
        .collect();
    assert_eq!(conf, ["rmtfs_avoid_writing=\"true\""]);
}

/// The declared images after proven-5: below, a made-up next image of another kernel stands in their place.
const AFTER_5: [&str; 10] = [
    "proven-6",
    "proven-7",
    "proven-8",
    "proven-9",
    "proven-10",
    "proven-11",
    "proven-12",
    "proven-13",
    "proven-14",
    "debian-8",
];

/// The lab's words about images without the rows of [`AFTER_5`].
fn told_without_6() -> Table {
    let mut told = told();
    for name in AFTER_5 {
        told.remove(name);
    }
    told
}

/// The lab's manifest with `name` declared on `tag` (a copy of proven-5's row, its tag written over), and the
/// layer's tag the one given: what the manifest would say the day an image of a new kernel is declared.
fn declaring(name: &str, tag: u32, layer: u32) -> Table {
    let mut manifest = table(&lab("device.toml"));
    let images = manifest["images"].as_table_mut().unwrap();
    for later in AFTER_5 {
        images.remove(later);
    }
    let mut row = images["proven-5"].clone();
    let keys = row.as_table_mut().unwrap();
    keys.insert("kernel_tag".into(), format!("{TAG_STEM}{tag}").into());
    // the modem image's own: it brings the modem up, and no root of it is packed yet
    keys.insert("unproven_part".into(), "modem".into());
    keys.remove("root_sha256");
    images.insert(name.into(), row);
    manifest["layer"]["kernel"]
        .as_table_mut()
        .unwrap()
        .insert("tag".into(), format!("{TAG_STEM}{layer}").into());
    manifest
}

/// An image past its tag's number that changes the kernel stands on the NEXT tag: proven-4, -4-lease and -5 are
/// on /4, so proven-6 with another kernel is on /5 (item walleye-proven-5-follow-ups, point 6; decision
/// 2026-12-24-proven-5-is-a-base-of-its-own-on-proven-4-s: a tag's number counts kernels).
#[test]
fn an_image_ahead_of_a_new_tag_stands_on_the_next_one_after_the_earlier_images() {
    for name in ["proven-6", "proven-6-lease"] {
        let i = image(&declaring(name, 5, 5), &told_without_6(), name).unwrap();

        assert_eq!((i.tag_number, i.keeps_kernel_of), (5, None), "{name}");
    }
}

#[test]
fn a_tag_that_is_not_the_next_one_is_refused_for_an_image_ahead_of_it() {
    // an earlier image's own tag with no keeps_kernel_of (a kernel change would be hidden), an older tag, a tag
    // that skips one - its own number's too - and a variant of proven-5, which keeps /4, on another kernel
    let mut untried = told_without_6();
    untried.remove("debian-3");
    for (name, tag) in [
        ("proven-6", 4),
        ("proven-6", 3),
        ("proven-6", 6),
        ("proven-8", 6),
        ("proven-5-x", 5),
    ] {
        let e = image(&declaring(name, tag, tag), &untried, name).unwrap_err();

        assert!(e.contains("the next tag"), "{name} on /{tag}: {e}");
    }
    // and with no earlier proven image at all there is nothing to be next after
    let mut alone = declaring("proven-6", 5, 5);
    let images = alone["images"].as_table_mut().unwrap();
    let names: Vec<String> = images
        .keys()
        .filter(|k| k.starts_with("proven-") && k.as_str() != "proven-6")
        .cloned()
        .collect();
    for name in names {
        images.remove(&name);
    }
    assert!(image(&alone, &told_without_6(), "proven-6").is_err());
}

/// The layer's tag is the newest image's: once proven-6 is declared on /5, an image of an earlier number keeps
/// being read on its own tag, and the newest is still held to the layer's.
#[test]
fn only_the_newest_image_is_held_to_the_layers_tag() {
    let manifest = declaring("proven-6", 5, 5);
    let told = told_without_6();
    assert_eq!(image(&manifest, &told, "proven-5").unwrap().tag_number, 4);
    let stale = declaring("proven-6", 5, 4);
    let e = image(&stale, &told, "proven-6").unwrap_err();

    assert!(
        e.contains("[layer.kernel] tag is int/walleye/proven/v7.3/4"),
        "{e}"
    );
}

/// A later image's topics, while they are still being tried, are not strays of an earlier image, whose tag does
/// not hold them: the two modem topics as [lists.proven] had them until run 77.
#[test]
fn a_later_images_topics_are_no_strays_of_an_earlier_one_and_are_the_later_ones_own() {
    let list: Vec<Entry> = proven_list(&table(&lab("kernel/topics.toml")))
        .unwrap()
        .into_iter()
        .map(|e| match e.branch() {
            branch @ ("topic/walleye-modem" | "topic/htc-radio-smem") => Entry::Trying {
                branch: branch.to_string(),
            },
            _ => e,
        })
        .collect();
    let manifest = table(&lab("device.toml"));
    for name in ["proven-4", "proven-5"] {
        let i = image(&manifest, &told(), name).unwrap();
        assert_eq!(
            i.later_topics,
            [
                "topic/walleye-modem",
                "topic/htc-radio-smem",
                "topic/walleye-fuel-gauge-rfc",
                "topic/walleye-fuel-gauge-board",
                "backport/qrtr-announce-again/v7.3",
                "topic/walleye-fuel-gauge-status",
                "topic/walleye-reserved",
                "topic/walleye-drv2624",
                "topic/walleye-drv2624-board",
                "topic/u-ether-stale-suspend"
            ],
            "{name}"
        );
        part_topics_fit(&i, &list).unwrap();
    }
    let modem = image(&manifest, &told(), "debian-3").unwrap();
    // proven/9 names the qrtr fix too, debian-8 and proven/11 the fuel gauge's, proven/12 the reserved ranges,
    // proven/13 the vibrator's, proven/14 the USB mend's, none of which debian-3's tag holds
    assert_eq!(
        modem.later_topics,
        [
            "topic/walleye-fuel-gauge-rfc",
            "topic/walleye-fuel-gauge-board",
            "backport/qrtr-announce-again/v7.3",
            "topic/walleye-fuel-gauge-status",
            "topic/walleye-reserved",
            "topic/walleye-drv2624",
            "topic/walleye-drv2624-board",
            "topic/u-ether-stale-suspend"
        ]
    );
    let said = part_topics_fit(&modem, &list).unwrap();
    assert!(said.contains("topic/htc-radio-smem (trying)"), "{said}");
    // with no later row that names them, the same two are strays
    let mut untold = told();
    untold.remove("debian-3");
    untold.remove("debian-4");
    untold.remove("proven-8");
    untold.remove("proven-9");
    untold.remove("proven-10");
    untold.remove("debian-8");
    untold.remove("proven-11");
    untold.remove("proven-12");
    untold.remove("proven-13");
    let five = image(&manifest, &untold, "proven-5").unwrap();
    let e = part_topics_fit(&five, &list).unwrap_err();
    assert!(
        e.contains("topic/walleye-modem, topic/htc-radio-smem"),
        "{e}"
    );
}

/// The composition file of proven-6's root (walleye-debian-root's folder f18e98949556, root.tar.gz dbf28289).
const P6: &str = "research/walleye-bootimage/2026-12-24-proven-6-debian/composition.txt";

#[test]
fn proven_6_is_the_debian_image_that_keeps_proven_4s_kernel_and_brings_a_part_of_the_root_alone() {
    let list = proven_list(&table(&lab("kernel/topics.toml"))).unwrap();
    let i = image(&table(&lab("device.toml")), &told(), "proven-6").unwrap();
    assert_eq!(
        i.pack.folder_in(std::path::Path::new("")),
        "debian-root/root/f18e98949556"
    );
    assert_eq!(i.keeps_kernel_of.as_ref().unwrap().name, "proven-4");
    assert_eq!(i.unproven_part.as_deref(), Some("debian"));
    let said = part_topics_fit(&i, &list).unwrap();
    assert!(said.contains("the root's alone"), "{said}");
}

/// proven-9 is past the number of proven-8's tag, so it keeps proven-8's kernel, which proven-8's own row
/// names the built folder of.
#[test]
fn a_debian_image_keeps_the_kernel_folder_the_kept_images_row_names() {
    let i = image(&table(&lab("device.toml")), &told(), "proven-9").unwrap();
    let kept = i.keeps_kernel_of.unwrap();
    assert_eq!(kept.name, "proven-8");
    assert_eq!(
        kept.kernel_built.as_deref(),
        told()["proven-8"]["kernel_built"].as_str()
    );
    assert!(kept.kernel_built.is_some());
}

#[test]
fn a_debian_image_that_keeps_no_images_kernel_is_refused() {
    let mut untold = told();
    untold["proven-6"]
        .as_table_mut()
        .unwrap()
        .remove("keeps_kernel_of");
    let e = image(&table(&lab("device.toml")), &untold, "proven-6").unwrap_err();
    assert!(e.contains("keeps_kernel_of"), "{e}");
}

/// The lab's manifest as it was while the Debian tool packed proven-6: the tool's image, and the `debian` composition as proven-6's kept file
/// says it (its unproven part with no run).
fn while_packing_proven_6() -> Table {
    let mut manifest = table(&lab("device.toml"));
    manifest["procedures"]["walleye-debian-root"]["image"] = "proven-6".into();
    let parts: Vec<Value> = lab(P6)
        .lines()
        .filter_map(|l| {
            let mut words = l.strip_prefix("part ")?.split_whitespace();
            let (name, run) = (words.next()?, words.next()?);
            let mut part = Table::new();
            part.insert("name".into(), name.into());
            if run != "unproven" {
                part.insert("run".into(), run.into());
            }
            Some(Value::Table(part))
        })
        .collect();
    debian_composition(&mut manifest).clone_from(&parts);
    manifest
}

fn debian_composition(manifest: &mut Table) -> &mut Vec<Value> {
    manifest["composition"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|c| c["distribution"].as_str() == Some("debian"))
        .unwrap()["part"]
        .as_array_mut()
        .unwrap()
}

/// What the lab's manifest says once the Debian tool packs the next image: the composition is that image's, not proven-6's.
fn moved_on() -> Table {
    let mut manifest = while_packing_proven_6();
    manifest["procedures"]["walleye-debian-root"]["image"] = "proven-11".into();
    let mut part = Table::new();
    part.insert("name".into(), "lab/next".into());
    debian_composition(&mut manifest).push(Value::Table(part));
    manifest
}

#[test]
fn a_debian_root_composes_the_debian_parts_while_the_tool_packs_it_and_its_kept_file_after() {
    let now = while_packing_proven_6();
    let i = image(&now, &told(), "proven-6").unwrap();
    assert_eq!(i.composition_as_packed.as_deref(), Some(P6));
    let said = composes(&now, &lab(P6), &i, None).unwrap();
    assert!(said.contains("debian the one unproven"), "{said}");
    let said = composes(&moved_on(), &lab(P6), &i, Some(&lab(P6))).unwrap();
    assert!(said.contains("as it was packed"), "{said}");
}

#[test]
fn a_debian_root_that_stands_built_is_refused_when_it_differs_from_its_kept_file() {
    let then = moved_on();
    let i = image(&then, &told(), "proven-6").unwrap();
    let real = lab(P6);
    for (case, root) in [
        (
            "one part alone",
            real.lines()
                .filter(|l| l.contains("debian") || l.starts_with("kernel"))
                .map(|l| format!("{l}\n"))
                .collect(),
        ),
        ("a part gone", real.replace("part ufs 35\n", "")),
        ("another run", real.replace("part core 26", "part core 999")),
        ("a part twice", format!("{real}part core 26\n")),
        (
            "two unproven",
            real.replace("part core 26", "part core unproven"),
        ),
        (
            "another kernel",
            real.replace("proven/v7.3/4", "proven/v7.3/3"),
        ),
    ] {
        assert_ne!(root, real, "{case}");
        assert!(composes(&then, &root, &i, Some(&real)).is_err(), "{case}");
    }
    // and with no kept file there is nothing to hold it to
    let e = composes(&then, &real, &i, None).unwrap_err();
    assert!(e.contains("composition_as_packed"), "{e}");
}

/// A Debian image with a kernel of its own is read by the number it takes once proven, and by the built folder
/// its row names for that kernel.
#[test]
fn debian_3_is_declared_with_a_kernel_of_its_own_and_counts_as_proven_8() {
    let manifest = table(&lab("device.toml"));
    let i = image(&manifest, &told(), "debian-3").unwrap();
    assert_eq!((i.tag_number, i.keeps_kernel_of.as_ref()), (5, None));
    assert_eq!(i.unproven_part.as_deref(), Some("modem-debian"));
    let mut untold = told();
    untold["debian-3"]
        .as_table_mut()
        .unwrap()
        .remove("kernel_built");
    let e = image(&manifest, &untold, "debian-3").unwrap_err();
    assert!(e.contains("kernel_built"), "{e}");
}

/// The lab's manifest and words with a second try of proven/8 declared beside debian-3, on `tag`, and no
/// later one (debian-4 has no row of the words here, proven-8 is not there yet).
fn a_second_try(tag: u32) -> (Table, Table) {
    let mut manifest = table(&lab("device.toml"));
    let images = manifest["images"].as_table_mut().unwrap();
    images.remove("proven-8");
    let mut row = images["debian-3"].clone();
    row.as_table_mut()
        .unwrap()
        .insert("kernel_tag".into(), format!("{TAG_STEM}{tag}").into());
    images.insert("second-try".into(), row);
    let mut told = told();
    let row = told["debian-3"].clone();
    told.insert("second-try".into(), row);
    told.remove("debian-4");
    told.remove("proven-8");
    (manifest, told)
}

/// A try that was not proven holds its tag: another try of the same number with another kernel stands on the
/// next tag after it, and the earlier try stays where it was.
#[test]
fn a_tag_used_by_a_declared_try_is_not_reused_and_the_next_one_is_after_it() {
    let (manifest, told) = a_second_try(6);
    for (name, tag) in [("second-try", 6), ("debian-3", 5)] {
        let i = image(&manifest, &told, name).unwrap();
        assert_eq!(i.tag_number, tag, "{name}");
    }
    let (manifest, told) = a_second_try(7);
    let e = image(&manifest, &told, "second-try").unwrap_err();
    assert!(e.contains("the next tag"), "no try stands on /6: {e}");
    // a try that skipped a tag holds none: with the first one on /6, no kernel stands on /5, and /7 is no next one
    let (mut manifest, told) = a_second_try(7);
    let first = &mut manifest["images"].as_table_mut().unwrap()["debian-3"];
    first["kernel_tag"] = format!("{TAG_STEM}6").into();
    for name in ["debian-3", "second-try"] {
        let e = image(&manifest, &told, name).unwrap_err();
        assert!(e.contains("the next tag"), "{name}: {e}");
    }
}

/// Once proven/8 is declared on a later try's tag, the earlier try stays read on its own tag below it; a try
/// above its proven image's tag stands on no kernel of that number and is refused.
#[test]
fn an_earlier_try_stays_read_once_its_proven_image_is_declared_above_it() {
    let (mut manifest, mut told) = a_second_try(6);
    let images = manifest["images"].as_table_mut().unwrap();
    let mut proven = images["second-try"].clone();
    images.insert("proven-8".into(), proven.clone());
    let mut row = told["debian-3"].clone();
    row.as_table_mut().unwrap().remove("counts_as");
    told.insert("proven-8".into(), row);
    for (name, tag) in [("proven-8", 6), ("second-try", 6), ("debian-3", 5)] {
        let i = image(&manifest, &told, name).unwrap();
        assert_eq!(i.tag_number, tag, "{name}");
    }
    proven["kernel_tag"] = format!("{TAG_STEM}5").into();
    manifest["images"]
        .as_table_mut()
        .unwrap()
        .insert("proven-8".into(), proven);
    let e = image(&manifest, &told, "second-try").unwrap_err();
    assert!(e.contains("the next tag"), "{e}");
}

/// proven/11 (debian-9 as tried) is the try after debian-8, on the tag after its: the topic it adds to the list, trying
/// as it was until run 85, is no stray of debian-8, whose tag does not hold it, and proven/11's own three are all its
/// part's.
#[test]
fn a_later_trys_topic_is_no_stray_of_the_earlier_try_of_the_same_number() {
    let list = list_with_trying("topic/walleye-fuel-gauge-status");
    let manifest = table(&lab("device.toml"));
    let earlier = image(&manifest, &told(), "debian-8").unwrap();
    // proven/12, proven/13 and proven/14 come later than both
    assert_eq!(
        earlier.later_topics,
        [
            "topic/walleye-fuel-gauge-status",
            "topic/walleye-reserved",
            "topic/walleye-drv2624",
            "topic/walleye-drv2624-board",
            "topic/u-ether-stale-suspend"
        ]
    );
    let after_eight = [
        "topic/walleye-reserved",
        "topic/walleye-drv2624",
        "topic/walleye-drv2624-board",
        "topic/u-ether-stale-suspend",
    ];
    part_topics_fit(&earlier, &list).unwrap();

    let later = image(&manifest, &told(), "proven-11").unwrap();
    assert_eq!(later.tag_number, 8);
    assert_eq!(later.later_topics, after_eight);
    let said = part_topics_fit(&later, &list).unwrap();
    assert!(
        said.contains("topic/walleye-fuel-gauge-status (trying)"),
        "{said}"
    );

    // on debian-8's own tag it would be no later try: its topic is then one that tag must hold
    let mut manifest = manifest;
    manifest["images"].as_table_mut().unwrap()["proven-11"]["kernel_tag"] =
        format!("{TAG_STEM}7").into();
    let earlier = image(&manifest, &told(), "debian-8").unwrap();
    assert_eq!(earlier.later_topics, after_eight);
    let e = part_topics_fit(&earlier, &list).unwrap_err();
    assert!(e.contains("topic/walleye-fuel-gauge-status"), "{e}");
}

/// The keys of a kernel of its own are a Debian image's alone, and never beside a kept kernel.
#[test]
fn a_kernel_of_its_own_is_refused_outside_a_debian_image_and_beside_a_kept_one() {
    let manifest = table(&lab("device.toml"));
    for (name, key, value) in [
        ("proven-5", "kernel_built", Value::from("proven-4")),
        ("proven-5", "counts_as", Value::from(5)),
        ("proven-7", "kernel_built", Value::from("proven-4")),
    ] {
        let mut rows = told();
        rows[name].as_table_mut().unwrap().insert(key.into(), value);
        let e = image(&manifest, &rows, name).unwrap_err();
        assert!(e.contains(key), "{name} {key}: {e}");
    }
}

/// The manifest as it stood when the Debian tool packed proven-9: it packed that image, neither `up` nor
/// `health/up` had a run, and the parts of proven/10, proven/11 and proven/13 were not composed yet.
fn as_proven_9_was_packed(mut manifest: Table) -> Table {
    manifest["procedures"]["walleye-debian-root"]["image"] = Value::from("proven-9");
    for composition in manifest["composition"].as_array_mut().unwrap() {
        let parts = composition["part"].as_array_mut().unwrap();
        parts.retain(|part| {
            !matches!(
                part["name"].as_str(),
                Some("shutdown-ends/sysrq" | "lab/fuel-gauge" | "lab/haptics")
            )
        });
        for part in parts {
            let part = part.as_table_mut().unwrap();
            if matches!(part["name"].as_str(), Some("up" | "health/up")) {
                part.remove("run");
            }
        }
    }
    manifest
}

#[test]
fn a_part_and_what_only_it_needs_is_the_one_change_of_a_root() {
    // proven-9 as the Debian tool packed it: it brought up, and health/up with it, both without a run then
    let manifest = as_proven_9_was_packed(table(&lab("device.toml")));
    let i = image(&manifest, &told(), "proven-9").unwrap();
    let root = lab("research/walleye-bootimage/2026-12-27-debian-6/composition.txt");
    let said = composes(&manifest, &root, &i, None).unwrap();
    assert!(
        said.contains("up (with health/up) the one unproven"),
        "{said}"
    );
    for (case, root) in [
        ("a second change", format!("{root}part nfc unproven\n")),
        (
            "a part it brings gone",
            root.replace("part health/up unproven\n", ""),
        ),
        (
            "a proven part without its run",
            root.replace("part core 26", "part core unproven"),
        ),
    ] {
        assert!(composes(&manifest, &root, &i, None).is_err(), "{case}");
    }
    // a row that does not say what the part brings holds the root to the part alone
    let mut untold = told();
    untold["proven-9"]
        .as_table_mut()
        .unwrap()
        .remove("unproven_with");
    let i = image(&manifest, &untold, "proven-9").unwrap();
    let e = composes(&manifest, &root, &i, None).unwrap_err();
    assert!(e.contains("part health/up unproven"), "{e}");
}
