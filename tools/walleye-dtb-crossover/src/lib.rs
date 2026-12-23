//! One dtsi laid over a dtb. Built for the crossover bisect of the DSI defer (item walleye-display-dsi-crossover-bisect-images);
//! it now lays the stub DSI symbol (build/dtb-crossover/s1-dsi-symbol-stub.dtsi). The dtsi is the `group` below.
//!
//! The base dtb is decompiled with its labels (`dtc -I dtb -O dts -s`; research walleye-display-dsi-whole-tree-dtb-diff
//! shows the round trip keeps every property), the group's dtsi is appended as an `/include/`, and dtc compiles the
//! whole again with symbols. dtc merges a node defined twice, replaces a property set twice and deletes what
//! `/delete-node/` names, so a group says only what differs, in the base's own labels.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// What one crossover needs.
pub struct Job {
    pub base: String,
    pub group: String,
    pub out: String,
    pub include_dir: Option<String>,
    pub dtc: String,
}

/// The source dtc compiles: the decompiled base, then the group's include on a line of its own.
pub fn source_text(decompiled: &str, group_file_name: &str) -> String {
    let mut s = String::from(decompiled);
    if !s.ends_with('\n') {
        s.push('\n');
    }
    s.push_str(&format!("\n/include/ \"{group_file_name}\"\n"));
    s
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

/// Write `job.out`: the base with the group laid over it. The scratch source sits beside the output and goes when it is done.
pub fn crossover(job: &Job) -> Result<(), String> {
    let group = Path::new(&job.group);
    group
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| format!("{} names no file", job.group))?;
    let group_dir = group.parent().unwrap_or_else(|| Path::new("."));
    let include_dir: PathBuf = job
        .include_dir
        .as_deref()
        .map(PathBuf::from)
        .unwrap_or_else(|| group_dir.to_path_buf());
    if !group.is_file() {
        return Err(format!("the group {} is not a file", job.group));
    }
    let decompiled = run(&job.dtc, &["-I", "dtb", "-O", "dts", "-s", &job.base])?;
    let text = String::from_utf8(decompiled)
        .map_err(|e| format!("the decompiled base is not text: {e}"))?;
    let scratch = PathBuf::from(format!("{}.src.dts", job.out));
    let abs = fs::canonicalize(group).map_err(|e| format!("{}: {e}", job.group))?;
    let abs = abs.to_string_lossy();
    if abs.contains('"') || abs.contains('\n') {
        return Err(format!("the group path {abs:?} holds a quote or a newline"));
    }
    fs::write(&scratch, source_text(&text, &abs))
        .map_err(|e| format!("{}: {e}", scratch.display()))?;
    let built = run(
        &job.dtc,
        &[
            "-@",
            "-i",
            &include_dir.to_string_lossy(),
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

    #[test]
    fn the_include_follows_the_decompiled_base_on_a_line_of_its_own() {
        let s = source_text("/dts-v1/;\n/ {\n};", "g5.dtsi");
        assert!(s.starts_with("/dts-v1/;\n/ {\n};\n"));
        assert!(s.ends_with("\n/include/ \"g5.dtsi\"\n"));
    }

    #[test]
    fn a_group_that_is_not_a_file_is_refused_before_dtc_runs() {
        let job = Job {
            base: "no.dtb".into(),
            group: "/nonexistent/g.dtsi".into(),
            out: "/nonexistent/out.dtb".into(),
            include_dir: None,
            dtc: "dtc-that-is-not-there".into(),
        };
        assert_eq!(
            crossover(&job).unwrap_err(),
            "the group /nonexistent/g.dtsi is not a file"
        );
    }
}
