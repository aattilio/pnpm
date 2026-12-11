use super::{
    credentials_table,
    toml_basic_string,
    upsert_credentials_token,
};

#[test]
fn crates_io_maps_to_the_default_registry_table() {
    assert_eq!(credentials_table("crates-io"), "[registry]");
    assert_eq!(credentials_table("acme"), "[registries.acme]");
}

#[test]
fn a_missing_file_gains_the_table_and_token() {
    assert_eq!(
        upsert_credentials_token("", "[registries.acme]", "tok"),
        "[registries.acme]\ntoken = \"tok\"\n",
    );
}

#[test]
fn an_existing_table_gains_a_token_and_keeps_the_rest() {
    let text = "[registry]\ntoken = \"old\"\n\n[registries.other]\ntoken = \"keep\"\n";
    assert_eq!(
        upsert_credentials_token(text, "[registries.acme]", "tok"),
        "[registry]\ntoken = \"old\"\n\n[registries.other]\ntoken = \"keep\"\n\n[registries.acme]\ntoken = \"tok\"\n",
    );
}

#[test]
fn an_existing_token_is_replaced_in_place() {
    let text = "# cargo credentials\n[registries.acme]\ntoken = \"old\"\nother = 1\n";
    assert_eq!(
        upsert_credentials_token(text, "[registries.acme]", "new"),
        "# cargo credentials\n[registries.acme]\ntoken = \"new\"\nother = 1\n",
    );
}

#[test]
fn the_default_registry_table_is_updated_without_touching_named_ones() {
    let text = "[registries.acme]\ntoken = \"keep\"\n\n[registry]\ntoken = \"old\"\n";
    assert_eq!(
        upsert_credentials_token(text, "[registry]", "new"),
        "[registries.acme]\ntoken = \"keep\"\n\n[registry]\ntoken = \"new\"\n",
    );
}

#[test]
fn a_token_key_in_another_table_is_not_replaced() {
    let text = "[registries.acme]\ntoken = \"keep\"\n";
    assert_eq!(
        upsert_credentials_token(text, "[registry]", "new"),
        "[registries.acme]\ntoken = \"keep\"\n\n[registry]\ntoken = \"new\"\n",
    );
}

#[test]
fn tokens_are_escaped_as_toml_basic_strings() {
    assert_eq!(toml_basic_string(r#"a"b\c"#), r#""a\"b\\c""#);
    assert_eq!(
        upsert_credentials_token("", "[registry]", r#"a"b"#),
        "[registry]\ntoken = \"a\\\"b\"\n",
    );
}

#[test]
fn a_file_without_a_trailing_newline_still_ends_with_one() {
    assert_eq!(
        upsert_credentials_token("[registry]\ntoken = \"old\"", "[registry]", "new"),
        "[registry]\ntoken = \"new\"\n",
    );
}
