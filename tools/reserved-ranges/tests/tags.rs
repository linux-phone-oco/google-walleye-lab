//! Which kernels are compared: the layer's and the packed image's, read from the manifest.

use reserved_ranges::tags::named;

const PROCEDURE: &str = "walleye-debian-root";

/// A manifest of the three tables that are read, the image on `packed`.
fn manifest(packed: &str) -> String {
    format!(
        "[layer.kernel]\ntag = \"proven/8\"\n\
         [procedures.{PROCEDURE}]\nimage  =  'debian-10'\n\
         [images.proven-4]\nkernel_tag = \"proven/4\"\n\
         [images.debian-10]\nkernel_tag = \"{packed}\"\n"
    )
}

#[test]
fn the_layers_tag_and_the_packed_images_are_both_named() {
    assert_eq!(
        named(&manifest("proven/9"), PROCEDURE).unwrap(),
        ["proven/8", "proven/9"]
    );
    assert_eq!(
        named(&manifest("proven/8"), PROCEDURE).unwrap(),
        ["proven/8"]
    );
}

#[test]
fn a_tag_that_cannot_be_read_is_an_error_not_a_shorter_list() {
    let whole = manifest("proven/9");
    for (cut, lacking) in [
        ("tag = \"proven/8\"\n", "[layer.kernel] tag"),
        (
            "image  =  'debian-10'\n",
            "[procedures.walleye-debian-root] image",
        ),
        (
            "kernel_tag = \"proven/9\"\n",
            "[images.debian-10] kernel_tag",
        ),
    ] {
        let said = named(&whole.replace(cut, ""), PROCEDURE).unwrap_err();
        assert_eq!(said, format!("no {lacking}"));
    }
}
