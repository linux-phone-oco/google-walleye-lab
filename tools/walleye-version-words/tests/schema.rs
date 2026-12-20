//! The committed schema of the allowed table is the one its types give (`UPDATE_SCHEMAS=1 cargo test` renews it).

#[test]
fn the_schema_is_fresh() {
    schema_from_types::hold::<walleye_version_words::AllowedTable>(
        "schema/version-words-allowed.schema.json",
    );
}
