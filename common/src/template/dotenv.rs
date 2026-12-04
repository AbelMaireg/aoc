//! Minimal reader for the `.env` file at the workspace root.
use std::{fs, path::Path};

/// Looks up `key` in the `.env` file inside `root`.
///
/// Understands `KEY=value`, `export KEY=value` and values wrapped in single or double quotes.
/// Returns `None` if the file or the key is missing, or the value is empty.
#[must_use]
pub fn get(root: &Path, key: &str) -> Option<String> {
    let contents = fs::read_to_string(root.join(".env")).ok()?;
    parse(&contents, key)
}

fn parse(contents: &str, key: &str) -> Option<String> {
    contents.lines().find_map(|line| {
        let line = line.trim();
        let (k, value) = line
            .strip_prefix("export ")
            .unwrap_or(line)
            .split_once('=')?;
        if k.trim() != key {
            return None;
        }
        let value = value.trim().trim_matches(['"', '\'']).to_string();
        (!value.is_empty()).then_some(value)
    })
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn reads_plain_exported_and_quoted_values() {
        let env = "# comment\nAOC_YEAR=2026\nexport AOC_SESSION = \"abc123\"\nEMPTY=\n";
        assert_eq!(parse(env, "AOC_YEAR").as_deref(), Some("2026"));
        assert_eq!(parse(env, "AOC_SESSION").as_deref(), Some("abc123"));
        assert_eq!(parse(env, "EMPTY"), None);
        assert_eq!(parse(env, "MISSING"), None);
    }
}
