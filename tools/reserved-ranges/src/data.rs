//! The files a check reads beside the dtbs: ranges each with its reason and source.

use crate::dtb::Range;
use schemars::JsonSchema;
use serde::Deserialize;

/// Ranges, each with why it stands and where that is written: an exceptions file, or a known
/// gap when it lists `builds`.
#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RangesTable {
    /// The builds a known gap holds for; an exceptions file has none.
    #[serde(default)]
    pub builds: Vec<String>,
    /// A row per range.
    #[serde(default)]
    pub range: Vec<RangeRow>,
}

/// One range and why it stands.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RangeRow {
    /// What the range is called.
    pub name: String,
    /// Start and size in bytes. (A list, not a pair: toml reads a longer list into a pair.)
    #[schemars(length(equal = 2))]
    pub range: Vec<u64>,
    /// The reason, in a sentence; an empty one is refused.
    pub reason: String,
    /// Where the reason is written; an empty one is refused.
    pub source: String,
}

/// One row as the judgement takes it.
#[derive(Clone, Debug)]
pub struct Row {
    pub range: Range,
    pub reason: String,
    pub source: String,
}

#[derive(Debug, Default)]
pub struct Rows {
    pub builds: Vec<String>,
    pub rows: Vec<Row>,
}

pub fn parse(text: &str) -> Result<Rows, String> {
    let table: RangesTable = toml::from_str(text).map_err(|e| e.to_string())?;
    Ok(Rows {
        builds: table.builds,
        rows: table
            .range
            .into_iter()
            .map(row_of)
            .collect::<Result<_, _>>()?,
    })
}

fn row_of(row: RangeRow) -> Result<Row, String> {
    let &[start, size] = row.range.as_slice() else {
        return Err(format!("{}: range is not [START, SIZE]", row.name));
    };
    for (key, said) in [
        ("name", &row.name),
        ("reason", &row.reason),
        ("source", &row.source),
    ] {
        if said.trim().is_empty() {
            return Err(format!("range {start:#x}: empty {key}"));
        }
    }
    if size == 0 || start.checked_add(size).is_none() {
        return Err(format!("range {start:#x}: it has no size or wraps"));
    }
    Ok(Row {
        range: Range {
            start,
            size,
            node: row.name,
            ..Range::default()
        },
        reason: row.reason,
        source: row.source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_without_a_reason_or_source_is_refused() {
        let good =
            "[[range]]\nrange = [0x1000, 0x1000]\nname = \"a\"\nreason = \"r\"\nsource = \"s\"\n";
        assert_eq!(parse(good).unwrap().rows.len(), 1);
        let refused = |from: &str, to: &str, said: &str| {
            let why = parse(&good.replace(from, to)).unwrap_err();
            assert!(why.contains(said), "{to}: {why}");
        };
        refused("source = \"s\"\n", "", "source");
        refused("\"r\"", "\"  \"", "empty reason");
        refused("[0x1000, 0x1000]", "[0x1000]", "range");
        refused("[0x1000, 0x1000]", "[0x1000, \"x\", 0x1000]", "range");
        refused("[0x1000, 0x1000]", "[0x1000, 0x1000, 0x1000]", "range");
        refused("[[range]]", "[[rnage]]", "rnage");
    }
}
