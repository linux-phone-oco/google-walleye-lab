// SPDX-License-Identifier: MIT OR Apache-2.0
//! The check against captured text, never typed stand-ins:
//!  - tests/fixtures/device-toml/before-pr-1701.device.toml: this lab's device.toml as it stood before the keeper of
//!    run 20 added touch-composed to [kernels] test (`git show bcf5565a^:device.toml`, PR 1701);
//!  - tests/fixtures/device-toml/images-proven-2.SHA256SUMS and images-touch-composed.SHA256SUMS: the files beside
//!    those two images in ~/Projects/walleye-build on 2026-12-03 (run 31, PR 1813, found proven-2's line missing);
//!  - at-463f383b.device.toml and at-463f383b.images-outside-test.toml: the manifest and the outside table as they
//!    stood when the check was made (main 463f383b), so a later image does not move these tests; cases are that
//!    manifest with lines added here;
//!  - this lab's own device.toml and tests/host/images-outside-test.toml: only that they pass.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn lab() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fixture(name: &str) -> PathBuf {
    lab().join("tests/fixtures/device-toml").join(name)
}

fn text(p: &Path) -> String {
    fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn real_device() -> PathBuf {
    fixture("at-463f383b.device.toml")
}

fn real_outside() -> PathBuf {
    fixture("at-463f383b.images-outside-test.toml")
}

fn scratch(name: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn run(device: &Path, outside: &Path, images: &Path) -> (i32, String) {
    run_with(device, outside, images, &[])
}

fn run_with(device: &Path, outside: &Path, images: &Path, more: &[&str]) -> (i32, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_walleye-images-complete"))
        .arg("--device")
        .arg(device)
        .arg("--outside")
        .arg(outside)
        .arg("--images-dir")
        .arg(images)
        .arg("--verbose")
        .args(more)
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&o.stdout).to_string() + &String::from_utf8_lossy(&o.stderr);
    (o.status.code().unwrap_or(-1), text)
}

fn line_of<'a>(out: &'a str, image: &str, about: &str) -> &'a str {
    out.lines()
        .find(|l| l.contains(&format!(" {image}: ")) && l.contains(about))
        .unwrap_or_else(|| panic!("no line about {image} and {about:?} in:\n{out}"))
}

/// An images folder holding one image's folder with the given SHA256SUMS text.
fn images_with(name: &str, folder: &str, sums: &str) -> PathBuf {
    let d = scratch(name);
    fs::create_dir_all(d.join(folder)).unwrap();
    fs::write(d.join(folder).join("SHA256SUMS"), sums).unwrap();
    d
}

/// The first field of a SHA256SUMS text's first line.
fn sum_in(sums: &str) -> String {
    sums.split_whitespace().next().unwrap().to_string()
}

#[test]
fn an_image_missing_from_the_test_list_is_refused_as_run_20_found_it() {
    let (code, out) = run(
        &fixture("before-pr-1701.device.toml"),
        &real_outside(),
        &scratch("absent-20").join("none"),
    );
    assert_eq!(code, 1, "{out}");
    let l = line_of(&out, "touch-composed", "[kernels] test");
    assert!(l.starts_with("fail "), "{l}");
}

#[test]
fn mains_device_toml_passes_and_says_the_sums_are_not_known_without_the_images() {
    let (code, out) = run(
        &lab().join("device.toml"),
        &lab().join("tests/host/images-outside-test.toml"),
        &scratch("absent-main").join("none"),
    );
    assert_eq!(code, 0, "{out}");
    assert!(!out.lines().any(|l| l.starts_with("fail ")), "{out}");
    assert!(
        out.lines()
            .any(|l| l.starts_with("skip ") && l.contains("SHA256SUMS")),
        "{out}"
    );
    assert!(line_of(&out, "touch-composed", "[kernels] test").starts_with("pass "));
}

#[test]
fn a_seed_image_with_its_line_equal_to_the_declared_sha256_passes() {
    let images = images_with(
        "sums-equal",
        "images-proven-2",
        &text(&fixture("images-proven-2.SHA256SUMS")),
    );
    let (_, out) = run(&real_device(), &real_outside(), &images);
    assert!(
        line_of(&out, "proven-2", "SHA256SUMS").starts_with("pass "),
        "{out}"
    );
}

#[test]
fn a_seed_image_whose_sums_file_lacks_its_line_is_refused_as_run_31_found_it() {
    // the file beside touch-composed has no line for boot-proven-2.img
    let images = images_with(
        "sums-lacking",
        "images-proven-2",
        &text(&fixture("images-touch-composed.SHA256SUMS")),
    );
    let (code, out) = run(&real_device(), &real_outside(), &images);
    assert_eq!(code, 1, "{out}");
    let l = line_of(&out, "proven-2", "SHA256SUMS");
    assert!(
        l.starts_with("fail ") && l.contains("no SHA256SUMS line for boot-proven-2.img"),
        "{l}"
    );
}

#[test]
fn a_seed_image_whose_line_differs_from_the_declared_sha256_is_refused() {
    // proven-2's own line carrying touch-composed's sum: both captured, neither typed
    let own = text(&fixture("images-proven-2.SHA256SUMS"));
    let other = sum_in(&text(&fixture("images-touch-composed.SHA256SUMS")));
    let images = images_with(
        "sums-differ",
        "images-proven-2",
        &own.replace(&sum_in(&own), &other),
    );
    let (code, out) = run(&real_device(), &real_outside(), &images);
    assert_eq!(code, 1, "{out}");
    let l = line_of(&out, "proven-2", "SHA256SUMS");
    assert!(l.starts_with("fail ") && l.contains(&other), "{l}");
}

#[test]
fn a_recipe_image_needs_no_sums_line() {
    let images = scratch("sums-recipe");
    let (_, out) = run(&real_device(), &real_outside(), &images);
    // z21 is built from its [images.z21.recipe]: `image ensure` answers for its bytes
    assert!(
        !out.lines()
            .any(|l| l.contains(" z21: ") && l.contains("SHA256SUMS")),
        "{out}"
    );
}

/// The real table with one more row.
fn outside_with(name: &str, row: &str) -> PathBuf {
    let f = scratch(name).join("outside.toml");
    fs::write(&f, format!("{}\n{row}\n", text(&real_outside()))).unwrap();
    f
}

fn kept_image() -> String {
    let m: toml::Table = text(&real_device()).parse().unwrap();
    m["kernels"]["kept"].as_str().unwrap().to_string()
}

#[test]
fn an_excuse_for_an_image_in_the_test_list_is_refused() {
    let kept = kept_image();
    let f = outside_with("stale-listed", &format!("[outside.{kept}]\nwhy = \"x\""));
    let (code, out) = run(&real_device(), &f, &scratch("absent-a").join("none"));
    assert_eq!(code, 1, "{out}");
    assert!(line_of(&out, &kept, "remove the row").starts_with("fail "));
}

#[test]
fn an_excuse_for_an_image_that_is_gone_is_refused() {
    let f = outside_with("stale-gone", "[outside.no-such-image]\nwhy = \"x\"");
    let (code, out) = run(&real_device(), &f, &scratch("absent-b").join("none"));
    assert_eq!(code, 1, "{out}");
    assert!(line_of(&out, "no-such-image", "declares no such image").starts_with("fail "));
}

#[test]
fn an_excuse_without_a_reason_is_refused() {
    let m: toml::Table = text(&real_outside()).parse().unwrap();
    let first = m["outside"]
        .as_table()
        .unwrap()
        .keys()
        .next()
        .unwrap()
        .clone();
    let f = scratch("no-why").join("outside.toml");
    fs::write(&f, format!("[outside.{first}]\nwhy = \" \"\n")).unwrap();
    let (code, out) = run(&real_device(), &f, &scratch("absent-c").join("none"));
    assert_eq!(code, 1, "{out}");
    assert!(line_of(&out, &first, "no why").starts_with("fail "));
}

#[test]
fn an_image_a_procedure_or_a_recipe_names_needs_no_row() {
    let (_, out) = run(
        &real_device(),
        &real_outside(),
        &scratch("absent-d").join("none"),
    );
    // slpi is booted by [procedures.slpi-boot-on-the-pixel-2] image = "slpi"; l6 is [images.l7.recipe]'s control
    assert!(line_of(&out, "slpi", "named by [procedures.").starts_with("pass "));
    assert!(line_of(&out, "l6", "named by [images.").starts_with("pass "));
}

#[test]
fn a_landing_reads_only_the_lines_of_the_images_it_declares() {
    // proven-2's folder lacks its line, as run 31 found it
    let images = images_with(
        "sums-landing",
        "images-proven-2",
        &text(&fixture("images-touch-composed.SHA256SUMS")),
    );
    // the landed manifest declares proven-2 in the same words: another session's folder is not this landing's
    let same = real_device();
    let (code, out) = run_with(
        &real_device(),
        &real_outside(),
        &images,
        &["--unchanged-in", same.to_str().unwrap()],
    );
    assert_eq!(code, 0, "{out}");
    assert!(!out.contains("SHA256SUMS line"), "{out}");
    // the landed manifest is the one before proven-2 was declared: this landing declares it, and is refused
    let before = fixture("before-pr-1701.device.toml");
    let (code, out) = run_with(
        &real_device(),
        &real_outside(),
        &images,
        &["--unchanged-in", before.to_str().unwrap()],
    );
    assert_eq!(code, 1, "{out}");
    assert!(line_of(&out, "proven-2", "no SHA256SUMS line").starts_with("fail "));
}

#[test]
fn without_verbose_only_what_failed_and_the_count_are_said() {
    let o = Command::new(env!("CARGO_BIN_EXE_walleye-images-complete"))
        .arg("--device")
        .arg(fixture("before-pr-1701.device.toml"))
        .arg("--outside")
        .arg(real_outside())
        .output()
        .unwrap();
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(
        out.lines()
            .all(|l| !l.starts_with("pass ") || l.contains("readings pass")),
        "{out}"
    );
    assert!(out.lines().last().unwrap().starts_with("fail "), "{out}");
}

/// The manifest as it stood, with lines added at its end.
fn device_with(name: &str, more: &str) -> PathBuf {
    let f = scratch(name).join("device.toml");
    fs::write(&f, format!("{}\n{more}\n", text(&real_device()))).unwrap();
    f
}

fn none() -> PathBuf {
    scratch("absent-shared").join("none")
}

#[test]
fn only_a_procedures_image_or_a_recipes_control_names_an_image() {
    // a procedure value under another key, and an image that is its own control, name nothing
    let f = device_with(
        "loose",
        "[images.loose-one]\npath = \"a/boot-a.img\"\nsha256 = \"00\"\n[procedures.loose-user]\nkind = \"loose-one\"\n\
         [images.loose-two]\npath = \"a/boot-b.img\"\nsha256 = \"00\"\n[images.loose-two.recipe]\ncontrol = \"loose-two\"\n\
         [images.tight]\npath = \"a/boot-c.img\"\nsha256 = \"00\"\n[procedures.tight-user]\nimage = \"tight\"",
    );
    let (code, out) = run(&f, &real_outside(), &none());
    assert_eq!(code, 1, "{out}");
    assert!(line_of(&out, "loose-one", "[kernels] test").starts_with("fail "));
    assert!(line_of(&out, "loose-two", "[kernels] test").starts_with("fail "));
    assert!(line_of(&out, "tight", "named by [procedures.tight-user]").starts_with("pass "));
}

#[test]
fn an_excuse_for_an_image_a_procedure_names_is_refused() {
    let f = outside_with("stale-named", "[outside.slpi]\nwhy = \"x\"");
    let (code, out) = run(&real_device(), &f, &none());
    assert_eq!(code, 1, "{out}");
    assert!(line_of(&out, "slpi", "remove the row").starts_with("fail "));
}

#[test]
fn a_test_name_no_image_declares_is_refused() {
    let m =
        text(&real_device()).replacen("test = [\"z21\",", "test = [\"z21\", \"no-such-image\",", 1);
    let f = scratch("ghost").join("device.toml");
    fs::write(&f, m).unwrap();
    let (code, out) = run(&f, &real_outside(), &none());
    assert_eq!(code, 1, "{out}");
    assert!(line_of(&out, "no-such-image", "declares it").starts_with("fail "));
}

#[test]
fn an_image_without_a_path_is_refused_by_that_name() {
    let f = device_with(
        "no-path",
        "[images.pathless]\nsha256 = \"00\"\n[procedures.p]\nimage = \"pathless\"",
    );
    let (code, out) = run(&f, &real_outside(), &scratch("empty-images"));
    assert_eq!(code, 1, "{out}");
    assert!(line_of(&out, "pathless", "declares no path").starts_with("fail "));
    assert!(
        !out.lines()
            .any(|l| l.contains(" pathless: ") && l.contains("SHA256SUMS")),
        "{out}"
    );
}

#[test]
fn two_sums_files_that_differ_for_one_image_are_refused() {
    let own = text(&fixture("images-proven-2.SHA256SUMS"));
    let other = sum_in(&text(&fixture("images-touch-composed.SHA256SUMS")));
    let images = images_with("sums-two", "images-proven-2", &own);
    fs::write(
        images.join("images-proven-2/SHA256SUMS-old"),
        own.replace(&sum_in(&own), &other),
    )
    .unwrap();
    let (code, out) = run(&real_device(), &real_outside(), &images);
    assert_eq!(code, 1, "{out}");
    assert!(line_of(&out, "proven-2", "2 different sums").starts_with("fail "));
}
