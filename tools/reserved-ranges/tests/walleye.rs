//! The judgement and the cut against captured trees: the Pixel 2's running one (cut, the lab's
//! tests/fixtures/phone-text) and ours of kernel proven/8, without and with
//! topic/walleye-reserved (tests/fixtures here). Every expected range is the phone's own, read
//! from its cut. Needs dtc.

use reserved_ranges::compare::{self, Files};
use reserved_ranges::cut::{self, Keep};
use reserved_ranges::data::{self, Row};
use reserved_ranges::dtb::{self, Ram, Range};
use reserved_ranges::supplies::{self, Node, Volts};
use reserved_ranges::Asked;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const PROVEN_8: &str = "int/walleye/proven/v7.3/8";

fn here(file: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(file)
}

fn lab(file: &str) -> PathBuf {
    here("../..").join(file)
}

fn phone_cut() -> PathBuf {
    lab("tests/fixtures/phone-text/walleye-running-fdt-cut.cap")
}

fn text(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn compiled(dts: &str, name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let source = dir.join(format!("{name}.dts"));
    let blob = dir.join(format!("{name}.dtb"));
    fs::write(&source, dts).unwrap();
    let status = Command::new("dtc")
        .args(["-q", "-I", "dts", "-O", "dtb", "-o"])
        .arg(&blob)
        .arg(&source)
        .status()
        .expect("dtc is needed");
    assert!(status.success(), "dtc refuses {name}");
    blob
}

fn ram(fixture: &Path, name: &str) -> Ram {
    dtb::read(&fs::read(compiled(&text(fixture), name)).unwrap()).unwrap()
}

fn phone(test: &str) -> Ram {
    ram(&phone_cut(), &format!("{test}-phone"))
}

fn ours(fixture: &str, test: &str) -> Ram {
    ram(
        &here(&format!("tests/fixtures/{fixture}.dts")),
        &format!("{test}-{fixture}"),
    )
}

fn exceptions() -> Vec<Row> {
    data::parse(&text(&lab("tests/host/reserved-ranges-exceptions.toml")))
        .unwrap()
        .rows
}

fn spans(ranges: &[Range]) -> Vec<(u64, u64)> {
    ranges.iter().map(|r| (r.start, r.size)).collect()
}

/// The seven the phone reserves and proven/8 left free (each from the phone's cut above).
const SEVEN: [(u64, u64); 7] = [
    (0x85f0_0000, 0x0010_0000),
    (0x95c0_0000, 0x0400_0000),
    (0x9d40_0000, 0x0240_0000),
    (0xa130_0000, 0x0050_0000),
    (0xa180_0000, 0x0200_0000),
    (0xa380_0000, 0x0020_0000),
    (0xafff_f000, 0x0000_1000),
];

#[test]
fn proven_8_leaves_seven_ranges_of_the_phone_free() {
    let found = compare::judge(
        &ours("ours-kernel-8", "seven"),
        &phone("seven"),
        &exceptions(),
    );
    assert_eq!(spans(&found.uncovered), SEVEN);
    assert_eq!(found.faults, Vec::<String>::new());
    assert_eq!(found.excepted.len(), 1);
}

#[test]
fn with_the_reserved_topic_none_is_free() {
    let found = compare::judge(
        &ours("ours-kernel-8-reserved", "none"),
        &phone("none"),
        &exceptions(),
    );
    assert_eq!(spans(&found.uncovered), []);
    assert_eq!(found.faults, Vec::<String>::new());
}

#[test]
fn a_range_of_ours_the_phone_lacks_fails_without_its_exception() {
    let found = compare::judge(&ours("ours-kernel-8", "lacks"), &phone("lacks"), &[]);
    assert_eq!(
        found.faults,
        ["memory@88f00000 0x88f00000+0x200000 is no range the phone reserves"]
    );
}

#[test]
fn an_exception_cannot_stand_over_a_range_of_the_phone() {
    let ours = ours("ours-kernel-8", "over");
    let mut rows = exceptions();
    let first = ours.reserved[0].clone();
    rows.push(Row {
        range: first,
        reason: "none".into(),
        source: "none".into(),
    });
    let found = compare::judge(&ours, &phone("over"), &rows);
    assert_eq!(found.faults.len(), 1, "{:?}", found.faults);
    assert!(found.faults[0].contains("stands by an exception"));
}

#[test]
fn an_excepted_range_the_kernel_may_map_or_hand_out_fails() {
    let starts: Vec<u64> = exceptions().iter().map(|row| row.range.start).collect();
    // the one excepted range of the capture, as it is but for one property
    for (no_map, reusable) in [(false, false), (true, true)] {
        let mut changed = ours("ours-kernel-8", "mapped");
        for range in &mut changed.reserved {
            if starts.contains(&range.start) {
                (range.no_map, range.reusable) = (no_map, reusable);
            }
        }
        let found = compare::judge(&changed, &phone("mapped"), &exceptions());
        assert_eq!(found.faults.len(), 1, "{:?}", found.faults);
        assert!(
            found.faults[0].contains("must be no-map"),
            "{:?}",
            found.faults
        );
    }
}

fn exit_of(fixture: &str, label: &str, test: &str) -> i32 {
    let tree = |path: PathBuf, whose: &str| compiled(&text(&path), &format!("{test}-{whose}"));
    compare::run(&Files {
        ours: tree(here(&format!("tests/fixtures/{fixture}.dts")), "ours"),
        phone: tree(phone_cut(), "phone"),
        exceptions: Some(lab("tests/host/reserved-ranges-exceptions.toml")),
        known_gap: Some(lab("tests/host/reserved-ranges-known-gap.toml")),
        asked: Asked {
            name: "walleye-reserved-ranges".into(),
            label: label.into(),
        },
    })
}

#[test]
fn the_known_gap_holds_for_the_builds_it_lists_and_no_other() {
    assert_eq!(exit_of("ours-kernel-8", PROVEN_8, "gap"), 0);
    assert_eq!(
        exit_of("ours-kernel-8", "int/walleye/proven/v7.3/9", "gap-next"),
        1
    );
    // a gap that closed is a failure until its row is taken out
    assert_eq!(exit_of("ours-kernel-8-reserved", PROVEN_8, "gap-closed"), 1);
    assert_eq!(
        exit_of("ours-kernel-8-reserved", "topic/walleye-reserved", "closed"),
        0
    );
}

#[test]
fn a_tree_that_cannot_be_read_is_skip_not_pass() {
    let code = compare::run(&Files {
        ours: here("tests/fixtures/no-such.dtb"),
        phone: here("tests/fixtures/no-such.dtb"),
        exceptions: None,
        known_gap: None,
        asked: Asked {
            name: "walleye-reserved-ranges".into(),
            label: "none".into(),
        },
    });
    assert_eq!(code, reserved_ranges::UNREAD);
}

fn keep() -> Keep {
    Keep::parse(&text(&lab("tests/host/reserved-ranges-keep.toml"))).unwrap()
}

/// What `check-cut` finds in the committed cut after `change` is made to its text.
fn found_after(change: impl Fn(String) -> String, name: &str) -> Vec<String> {
    let changed = change(text(&phone_cut()));
    let blob = fs::read(compiled(&changed, name)).unwrap();
    cut::judge(&changed, &blob, &keep()).unwrap().0
}

#[test]
fn the_committed_cut_holds_only_what_is_kept() {
    assert_eq!(found_after(|t| t, "kept"), Vec::<String>::new());
}

#[test]
fn a_cut_of_a_cut_is_itself() {
    let body = |t: &str| t[t.find("/dts-v1/;").unwrap()..].to_string();
    let blob = fs::read(compiled(&text(&phone_cut()), "again")).unwrap();
    assert_eq!(
        cut::render(&blob, &keep()).unwrap(),
        body(&text(&phone_cut()))
    );
}

#[test]
fn a_property_or_node_the_keep_list_does_not_name_fails() {
    let found = found_after(
        |t| {
            t.replace(
                "device_type = \"memory\";",
                "device_type = \"memory\";\n\t\textra = <1>;",
            ) + "/ { chosen { }; };\n"
        },
        "extra",
    );
    assert_eq!(
        found,
        [
            "/memory: property extra is not kept",
            "/chosen is a node the keep list does not name"
        ]
    );
}

#[test]
fn a_shape_of_an_identifier_fails() {
    // stand-ins made here: no identifier of any phone is in this file
    for (line, shape) in [
        ("// 02:00:00:00:00:01", "a MAC"),
        ("// 020000000001", "a MAC"),
        ("// 000000000000000", "an IMEI"),
        ("// ZZ000ZZ000", "a serial"),
    ] {
        let found = found_after(|t| format!("{t}{line}\n"), "shape");
        assert_eq!(found.len(), 1, "{line}: {found:?}");
        assert!(found[0].ends_with(shape), "{found:?}");
    }
    let six_bytes = found_after(
        |t| t.replace("ranges;", "ranges;\n\t\tsize = [02 00 00 00 00 01];"),
        "six",
    );
    assert_eq!(
        six_bytes,
        [
            "/reserved-memory: property size is not kept",
            "/reserved-memory: property size is six bytes, shaped like a MAC"
        ]
    );
}

/// What the judgement faults in our proven/8 tree after `from` is changed to `to` in it.
fn faults_after(from: &str, to: &str, test: &str) -> Vec<String> {
    let as_captured = text(&here("tests/fixtures/ours-kernel-8.dts"));
    assert!(as_captured.contains(from), "{from}: not in the fixture");
    let blob = compiled(&as_captured.replacen(from, to, 1), test);
    let ours = dtb::read(&fs::read(blob).unwrap()).unwrap();
    compare::judge(&ours, &phone(test), &exceptions()).faults
}

#[test]
fn a_reserved_memory_node_the_kernel_would_ignore_fails() {
    let faults = faults_after("ranges;", "", "ranges");
    assert_eq!(faults.len(), 1, "{faults:?}");
    assert!(faults[0].contains("ignores every reservation"));
}

#[test]
fn a_second_reg_entry_fails() {
    // the second entry is one of the seven: the kernel would leave it free
    let faults = faults_after(
        "0x85e00000 0x00000000 0x00100000>;",
        "0x85e00000 0x00000000 0x00100000 0x00000000 0x85f00000 0x00000000 0x00100000>;",
        "second",
    );
    assert_eq!(faults.len(), 1, "{faults:?}");
    assert!(faults[0].contains("more than one reg entry"));
}

#[test]
fn a_reusable_range_of_ours_over_one_the_phone_keeps_fails() {
    // the modem's region, no-map in the phone's tree
    let faults = faults_after(
        "0x07800000>;\n\t\t\tno-map;",
        "0x07800000>;\n\t\t\treusable;",
        "reusable",
    );
    assert_eq!(faults.len(), 1, "{faults:?}");
    assert!(faults[0].contains("is reusable"));
}

#[test]
fn a_cut_keeps_the_memreserve_entries() {
    let entry = "/memreserve/ 0x1000 0x1000;";
    let changed = text(&phone_cut()).replace("/dts-v1/;", &format!("/dts-v1/;\n{entry}"));
    let blob = fs::read(compiled(&changed, "memreserve")).unwrap();
    assert!(cut::render(&blob, &keep()).unwrap().contains(entry));
}

#[test]
fn a_cut_that_would_hold_an_identifier_is_not_printed() {
    // a stand-in: six bytes in a kept property
    let changed = text(&phone_cut()).replace(
        "compatible = \"qcom,icnss\";",
        "compatible = [02 00 00 00 00 01];",
    );
    let code = cut::print(
        &compiled(&changed, "unprinted"),
        &lab("tests/host/reserved-ranges-keep.toml"),
    );
    assert_eq!(code, reserved_ranges::UNREAD);
}

const OUR_WIFI: &str = "/soc@0/wifi@18800000";
const PHONE_WIFI: &str = "/soc/qcom,icnss@18800000";

fn supplies_of(dts: &str, node: &str, test: &str) -> Result<Node, String> {
    supplies::read(&fs::read(compiled(dts, test)).unwrap(), node)
}

fn phone_supplies(test: &str) -> BTreeMap<String, Volts> {
    let node = supplies_of(&text(&phone_cut()), PHONE_WIFI, &format!("{test}-phone"));
    let Ok(Node::Enabled(supplies)) = node else {
        panic!("{node:?}");
    };
    supplies
}

/// What fails in our Wi-Fi node's supplies after `from` is changed to `to` in our captured tree.
fn supply_faults_after(from: &str, to: &str, test: &str) -> Vec<String> {
    let as_captured = text(&here("tests/fixtures/ours-wifi.dts"));
    assert!(as_captured.contains(from), "{from}: not in the fixture");
    let node = supplies_of(&as_captured.replacen(from, to, 1), OUR_WIFI, test);
    let Ok(Node::Enabled(ours)) = node else {
        panic!("{node:?}");
    };
    supplies::judge(&ours, &phone_supplies(test))
        .into_iter()
        .filter_map(|(right, detail)| (!right).then_some(detail))
        .collect()
}

#[test]
fn the_phones_wifi_node_asks_for_these_voltages() {
    // the running fdt (sha256 b15ec009...): regulator-l5, -l7-pin-ctrl, -l17-pin-ctrl, -l25-pin-ctrl
    let expected = [
        ("vdd-0.8-cx-mx-supply", (800_000, 800_000)),
        ("vdd-1.3-rfa-supply", (1_304_000, 1_304_000)),
        ("vdd-1.8-xo-supply", (1_800_000, 1_800_000)),
        ("vdd-3.3-ch0-supply", (3_104_000, 3_312_000)),
    ];
    let read: Vec<(String, Volts)> = phone_supplies("asks").into_iter().collect();
    assert_eq!(
        read,
        expected.map(|(name, volts)| (name.to_string(), Ok(volts)))
    );
}

#[test]
fn our_wifi_node_asks_for_the_phones_voltages() {
    assert_eq!(
        supply_faults_after("okay", "okay", "same"),
        Vec::<String>::new()
    );
}

#[test]
fn another_voltage_of_ours_fails() {
    // l17 at 1.300 V where the phone gives 1.304 V
    let faults = supply_faults_after(
        "regulator-min-microvolt = <0x0013e5c0>;",
        "regulator-min-microvolt = <0x0013d620>;",
        "voltage",
    );
    assert_eq!(
        faults,
        ["vdd-1.3-rfa-supply: ours 1300000..1304000 uV, the phone's 1304000..1304000 uV"]
    );
}

#[test]
fn a_supply_only_one_side_names_fails() {
    let faults = supply_faults_after("vdd-1.8-xo-supply", "vdd-1.8-other-supply", "named");
    assert_eq!(
        faults,
        [
            "vdd-1.8-other-supply: the phone's node names no such supply",
            "vdd-1.8-xo-supply: the phone's node names it, ours does not"
        ]
    );
}

#[test]
fn a_supply_that_names_no_regulator_fails() {
    let faults = supply_faults_after("phandle = <0x000000b1>;", "", "dangling");
    assert_eq!(faults.len(), 1, "{faults:?}");
    assert!(faults[0].contains("not read (names no node)"), "{faults:?}");
}

fn supplies_exit(ours: &str, phone: &str, test: &str) -> i32 {
    supplies::run(&supplies::Files {
        ours: compiled(ours, &format!("{test}-exit-ours")),
        ours_node: OUR_WIFI.into(),
        phone: compiled(phone, &format!("{test}-exit-phone")),
        phone_node: PHONE_WIFI.into(),
        asked: Asked {
            name: "test".into(),
            label: test.into(),
        },
    })
}

#[test]
fn ci_reads_supplies_by_its_exit_code() {
    let ours = text(&here("tests/fixtures/ours-wifi.dts"));
    let phone = text(&phone_cut());
    assert_eq!(supplies_exit(&ours, &phone, "equal"), 0);
    let disabled = ours.replace("status = \"okay\";", "status = \"disabled\";");
    assert_eq!(supplies_exit(&disabled, &phone, "off"), 0);
    // the phone's node with no supply of its own: every one of ours is one the phone lacks
    let bare = phone.replace("-supply = <", "-unsupplied = <");
    assert_eq!(supplies_exit(&ours, &bare, "bare"), 1);
}

#[test]
fn a_disabled_node_of_ours_sets_no_voltage_and_a_missing_one_is_not_read() {
    let captured = text(&here("tests/fixtures/ours-wifi.dts"));
    let disabled = captured.replace("status = \"okay\";", "status = \"disabled\";");
    assert_eq!(
        supplies_of(&disabled, OUR_WIFI, "disabled"),
        Ok(Node::Disabled)
    );
    let code = supplies::run(&supplies::Files {
        ours: compiled(&captured, "missing"),
        ours_node: "/soc@0/no-such-node".into(),
        phone: compiled(&text(&phone_cut()), "missing-phone"),
        phone_node: PHONE_WIFI.into(),
        asked: Asked {
            name: "test".into(),
            label: "missing".into(),
        },
    });
    assert_eq!(code, reserved_ranges::UNREAD);
}
