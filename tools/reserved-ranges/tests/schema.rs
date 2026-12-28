//! The committed schemas of the data files are the ones their types give (`UPDATE_SCHEMAS=1
//! cargo test` renews them).

#[test]
fn the_schemas_are_fresh() {
    schema_from_types::hold::<reserved_ranges::data::RangesTable>("schema/ranges.schema.json");
    schema_from_types::hold::<reserved_ranges::cut::KeepTable>("schema/keep.schema.json");
}
