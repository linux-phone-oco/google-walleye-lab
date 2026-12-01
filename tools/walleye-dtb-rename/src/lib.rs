// SPDX-License-Identifier: MIT OR Apache-2.0
//! Rename one node of a dtb (item walleye-touch-image).
//!
//! dtc cannot rename a node, and `/delete-node/` takes its children with it. The touch panel sits on the QUP i2c
//! controller `i2c@c179000`, and the phone's dtbo overlay writes a node of that very name, so the image's controller must
//! be named `qup@c179000` with the touchscreen still on it (as the old dt/ file had it, z16). The dtb is decompiled with its
//! labels (`dtc -I dtb -O dts -s`), the node's header line and the symbol path that names it change, and dtc compiles
//! it again with symbols. The end-to-end test below runs dtc on a small tree and shows that only the name and its symbols differ.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

/// What one rename needs.
pub struct Job {
    pub base: String,
    pub out: String,
    /// The node's full path in the base, e.g. `/soc@0/i2c@c179000`.
    pub path: String,
    /// The node's new name (no path), e.g. `qup@c179000`.
    pub name: String,
    pub dtc: String,
}

/// The decompiled text with the node at `path` named `name`: its header line, and every `"path"` string (the symbols)
/// that names it or a node below it. Errors when no node, or more than one header, is at that path.
pub fn rename_in_text(text: &str, path: &str, name: &str) -> Result<String, String> {
    let (parent, _) = path
        .rsplit_once('/')
        .filter(|(_, o)| !o.is_empty() && !name.is_empty() && !name.contains('/'))
        .ok_or_else(|| {
            format!("{path} / {name}: want an absolute node path and a bare new name")
        })?;
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || ",._+@-".contains(c))
    {
        return Err(format!(
            "{name}: a node name holds only letters, digits and , . _ + @ -"
        ));
    }
    let new_path = format!("{parent}/{name}");
    let mut out = String::new();
    let mut stack: Vec<String> = Vec::new();
    let mut headers = 0;
    let mut taken = false;
    for line in text.lines() {
        let t = line.trim();
        let mut written = line.to_string();
        if let Some(head) = t.strip_suffix('{') {
            let n = head.trim();
            let n = n.rsplit(':').next().unwrap_or(n).trim().to_string();
            let here = if stack.is_empty() {
                String::new()
            } else {
                format!("{}/{}", stack.last().unwrap().trim_end_matches('/'), n)
            };
            let here = if n == "/" { "/".to_string() } else { here };
            if here == new_path {
                taken = true;
            }
            if here == path {
                headers += 1;
                let indent: String = line.chars().take_while(|c| c.is_whitespace()).collect();
                let label = head
                    .trim()
                    .rsplit_once(':')
                    .map(|(l, _)| format!("{}: ", l.trim()))
                    .unwrap_or_default();
                written = format!("{indent}{label}{name} {{");
            }
            stack.push(here);
        } else if t.starts_with('}') {
            stack.pop();
        } else if t.contains('"') {
            written = swap_path(line, path, &new_path);
        }
        out.push_str(&written);
        out.push('\n');
    }
    if taken {
        return Err(format!("a sibling of {path} is already named {name}"));
    }
    match headers {
        1 => Ok(out),
        0 => Err(format!("no node at {path}")),
        n => Err(format!("{n} nodes at {path}")),
    }
}

/// `"OLD"` and `"OLD/..."` inside quotes become `"NEW"` and `"NEW/..."`.
fn swap_path(line: &str, old: &str, new: &str) -> String {
    line.replace(&format!("\"{old}\""), &format!("\"{new}\""))
        .replace(&format!("\"{old}/"), &format!("\"{new}/"))
        .replace(&format!("\"{old}:"), &format!("\"{new}:"))
}

fn run(dtc: &str, args: &[&str]) -> Result<Vec<u8>, String> {
    let o = Command::new(dtc)
        .args(args)
        .output()
        .map_err(|e| format!("{dtc} did not start: {e}"))?;
    if !o.status.success() {
        return Err(format!(
            "{dtc} {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&o.stderr)
                .lines()
                .filter(|l| !l.contains("Warning"))
                .collect::<Vec<_>>()
                .join("; ")
        ));
    }
    Ok(o.stdout)
}

/// Write `job.out`: the base with the node renamed. The scratch source sits beside the output and goes when it is done.
pub fn rename(job: &Job) -> Result<(), String> {
    let text = String::from_utf8(run(&job.dtc, &["-I", "dtb", "-O", "dts", "-s", &job.base])?)
        .map_err(|e| format!("the decompiled base is not text: {e}"))?;
    let renamed = rename_in_text(&text, &job.path, &job.name)?;
    let scratch = PathBuf::from(format!("{}.src.dts", job.out));
    fs::write(&scratch, renamed).map_err(|e| format!("{}: {e}", scratch.display()))?;
    let built = run(
        &job.dtc,
        &[
            "-@",
            "-I",
            "dts",
            "-O",
            "dtb",
            "-o",
            &job.out,
            &scratch.to_string_lossy(),
        ],
    );
    if built.is_ok() {
        let _ = fs::remove_file(&scratch);
    }
    built
        .map(|_| ())
        .map_err(|e| format!("{e} (source kept at {})", scratch.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "/dts-v1/;\n\n/ {\n\tsoc@0 {\n\t\tblsp1_i2c5: i2c@c179000 {\n\t\t\treg = <0x0c179000 0x600>;\n\n\t\t\ttouchscreen@20 {\n\t\t\t\treg = <0x20>;\n\t\t\t};\n\t\t};\n\n\t\ti2c@c17a000 {\n\t\t};\n\t};\n\n\t__symbols__ {\n\t\tblsp1_i2c5 = \"/soc@0/i2c@c179000\";\n\t\tother = \"/soc@0/i2c@c17a000\";\n\t\tts = \"/soc@0/i2c@c179000/touchscreen@20\";\n\t};\n};\n";

    #[test]
    fn the_header_keeps_its_label_and_its_children() {
        let s = rename_in_text(TEXT, "/soc@0/i2c@c179000", "qup@c179000").unwrap();
        assert!(
            s.contains("\t\tblsp1_i2c5: qup@c179000 {\n\t\t\treg = <0x0c179000 0x600>;"),
            "{s}"
        );
        assert!(s.contains("\t\t\ttouchscreen@20 {"), "{s}");
        assert!(!s.contains("i2c@c179000 {"), "{s}");
    }

    #[test]
    fn the_symbols_follow_and_a_neighbour_stays() {
        let s = rename_in_text(TEXT, "/soc@0/i2c@c179000", "qup@c179000").unwrap();
        assert!(s.contains("blsp1_i2c5 = \"/soc@0/qup@c179000\";"), "{s}");
        assert!(
            s.contains("ts = \"/soc@0/qup@c179000/touchscreen@20\";"),
            "{s}"
        );
        assert!(s.contains("other = \"/soc@0/i2c@c17a000\";"), "{s}");
        assert!(s.contains("\t\ti2c@c17a000 {"), "{s}");
    }

    #[test]
    fn a_path_with_no_node_is_refused() {
        assert_eq!(
            rename_in_text(TEXT, "/soc@0/i2c@c1ff000", "x@1").unwrap_err(),
            "no node at /soc@0/i2c@c1ff000"
        );
    }

    #[test]
    fn a_new_name_with_a_slash_is_refused() {
        assert!(rename_in_text(TEXT, "/soc@0/i2c@c179000", "a/b").is_err());
    }
}

#[cfg(test)]
mod end_to_end {
    use super::*;

    #[test]
    fn dtc_round_trip_changes_only_the_name_and_its_symbols() {
        if Command::new("dtc").arg("-v").output().is_err() {
            eprintln!("skip: dtc is not installed (not known yet)");
            return;
        }
        let dir = std::env::temp_dir().join(format!("wdr-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let src = dir.join("a.dts");
        fs::write(&src, "/dts-v1/;\n/ {\n\tsoc {\n\t\tb: i2c@10 {\n\t\t\treg = <0x10>;\n\t\t\tts@20 {\n\t\t\t\treg = <0x20>;\n\t\t\t};\n\t\t};\n\t\tother@30 {\n\t\t};\n\t};\n\tchosen {\n\t\tstdout-path = \"/soc/i2c@10:115200n8\";\n\t};\n};\n").unwrap();
        let dtb = dir.join("a.dtb");
        run(
            "dtc",
            &[
                "-@",
                "-I",
                "dts",
                "-O",
                "dtb",
                "-o",
                dtb.to_str().unwrap(),
                src.to_str().unwrap(),
            ],
        )
        .unwrap();
        let out = dir.join("b.dtb");
        let job = Job {
            base: dtb.to_string_lossy().into(),
            out: out.to_string_lossy().into(),
            path: "/soc/i2c@10".into(),
            name: "qup@10".into(),
            dtc: "dtc".into(),
        };
        rename(&job).unwrap();
        let text = String::from_utf8(
            run(
                "dtc",
                &["-I", "dtb", "-O", "dts", "-s", out.to_str().unwrap()],
            )
            .unwrap(),
        )
        .unwrap();
        assert!(
            text.contains("qup@10 {") && text.contains("ts@20 {") && text.contains("other@30 {"),
            "{text}"
        );
        assert!(
            text.contains("\"/soc/qup@10:115200n8\"") && text.contains("b = \"/soc/qup@10\""),
            "{text}"
        );
        assert!(!text.contains("i2c@10"), "{text}");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_bad_name_or_a_taken_name_is_refused_before_dtc() {
        let t = "/ {\n\tsoc {\n\t\ta@1 {\n\t\t};\n\t\tb@2 {\n\t\t};\n\t};\n};\n";
        assert!(rename_in_text(t, "/soc/a@1", "x { y").is_err());
        assert!(rename_in_text(t, "/soc/a@1", "b@2")
            .unwrap_err()
            .contains("already named"));
    }
}
