//! Recording a login token in Cargo's `credentials.toml`, for
//! `pnpm login --cargo-registry <name>`. Cargo reads the crates.io token from
//! `[registry]` and a named registry's token from `[registries.<name>]`.

use std::{
    fmt::Write as _,
    io,
    path::Path,
};

use super::LoginError;
use crate::logout::{
    FsReadToString,
    FsWrite,
};

/// The `credentials.toml` table a cargo registry name maps to: `crates-io`
/// is cargo's default registry and reads `[registry]`; any other name reads
/// `[registries.<name>]`.
fn credentials_table(registry_name: &str) -> String {
    if registry_name == "crates-io" {
        "[registry]".to_string()
    } else {
        format!("[registries.{registry_name}]")
    }
}

/// `value` as a TOML basic string, escaping the characters a token may carry.
fn toml_basic_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for char in value.chars() {
        match char {
            '"' => out.push_str(r#"\""#),
            '\\' => out.push_str(r"\\"),
            '\n' => out.push_str(r"\n"),
            '\r' => out.push_str(r"\r"),
            '\t' => out.push_str(r"\t"),
            char if (char as u32) < 0x20 => {
                let _ = write!(out, r"\u{:04X}", char as u32);
            }
            char => out.push(char),
        }
    }
    out.push('"');
    out
}

/// `text` with `token` set under `table`, preserving every other line. An
/// existing `token` key in the table is replaced in place; a missing table is
/// appended. Lines are re-joined with `\n` and the result ends with one.
fn upsert_credentials_token(text: &str, table: &str, token: &str) -> String {
    let token_line = format!("token = {}", toml_basic_string(token));
    let mut lines: Vec<String> = text
        .lines()
        .map(str::to_owned)
        .collect();
    match table_position(&lines, table) {
        Some((header, section_end)) => set_token(&mut lines, header, section_end, token_line),
        None => append_table(&mut lines, table.to_owned(), token_line),
    }
    finish(&lines)
}

/// The header line of `table` and the index of the next table header after it.
fn table_position(lines: &[String], table: &str) -> Option<(usize, usize)> {
    let header = lines
        .iter()
        .position(|line| line.trim() == table)?;
    let mut section_end = lines.len();
    for (index, line) in lines
        .iter()
        .enumerate()
        .skip(header + 1)
    {
        if line.trim_start().starts_with('[') {
            section_end = index;
            break;
        }
    }
    Some((header, section_end))
}

/// Set `token_line` under the table spanning `header..section_end`, replacing
/// an existing `token` key in place or inserting one after the header.
fn set_token(lines: &mut Vec<String>, header: usize, section_end: usize, token_line: String) {
    for (index, line) in lines[header + 1..section_end].iter().enumerate() {
        if line
            .split('=')
            .next()
            .is_some_and(|key| key.trim() == "token")
        {
            lines[header + 1 + index] = token_line;
            return;
        }
    }
    lines.insert(header + 1, token_line);
}

/// Append `table` with `token_line` after everything already in `lines`.
fn append_table(lines: &mut Vec<String>, table: String, token_line: String) {
    if !lines.is_empty() {
        lines.push(String::new());
    }
    lines.push(table);
    lines.push(token_line);
}

fn finish(lines: &[String]) -> String {
    let mut out = lines.join("\n");
    out.push('\n');
    out
}

/// Record `token` in `<cargo_home>/credentials.toml` under the table
/// `registry_name` maps to. A missing file is created; any other read failure
/// or a failed write is an error.
pub(super) fn record_cargo_login<Sys: FsReadToString + FsWrite>(
    cargo_home: Option<&Path>,
    registry_name: &str,
    token: &str,
) -> Result<(), LoginError> {
    let Some(cargo_home) = cargo_home else {
        return Err(LoginError::NoCargoHome);
    };
    let path = cargo_home.join("credentials.toml");
    let original = match Sys::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        Err(error) => {
            return Err(LoginError::ReadCargoCredentials { path, error });
        }
    };
    let updated = upsert_credentials_token(&original, &credentials_table(registry_name), token);
    Sys::write(&path, updated.as_bytes())
        .map_err(|error| LoginError::WriteCargoCredentials { path, error })?;
    Ok(())
}

#[cfg(test)]
mod tests;
