//! Talks to adventofcode.com directly: downloads inputs and puzzle text, and submits answers.
//!
//! Authentication uses the `session` cookie of a logged-in browser. It is read from the
//! `AOC_SESSION` environment variable, or from `AOC_SESSION=<cookie>` in the `.env` file at the
//! workspace root (which git ignores).
use std::{fmt::Display, fs, path::Path};

use crate::template::{Day, dotenv};

const BASE_URL: &str = "https://adventofcode.com";
const USER_AGENT: &str = "advent_of_code workspace runner (rust, ureq)";

#[derive(Debug)]
pub struct ClientError(String);

impl Display for ClientError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ClientError {}

fn err<T>(message: impl Into<String>) -> Result<T, ClientError> {
    Err(ClientError(message.into()))
}

pub fn get_year() -> Option<u16> {
    match std::env::var("AOC_YEAR") {
        Ok(x) => x.parse().ok().or(None),
        Err(_) => None,
    }
}

fn workspace_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the advent_of_code crate lives inside the workspace")
}

/// The session cookie, from `AOC_SESSION` in the environment or in the root `.env` file.
pub fn session() -> Result<String, ClientError> {
    let raw = std::env::var("AOC_SESSION")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .or_else(|| dotenv::get(workspace_root(), "AOC_SESSION"));

    match raw {
        Some(value) => Ok(value.trim().trim_start_matches("session=").to_string()),
        None => err(
            "no session cookie found. Add `AOC_SESSION=<your session cookie>` to the `.env` file \
             at the repo root (copy the `session` cookie from your logged-in browser).",
        ),
    }
}

fn day_url(year: u16, day: Day) -> String {
    format!("{BASE_URL}/{year}/day/{}", day.into_inner())
}

fn describe(error: ureq::Error) -> ClientError {
    match error {
        ureq::Error::Status(400 | 401 | 403, _) => ClientError(
            "adventofcode.com rejected the session cookie. It has probably expired: copy a fresh \
             `session` cookie into `AOC_SESSION` in `.env`."
                .into(),
        ),
        ureq::Error::Status(404, _) => {
            ClientError("not found. Has this puzzle unlocked yet?".into())
        }
        ureq::Error::Status(code, _) => {
            ClientError(format!("adventofcode.com returned HTTP {code}."))
        }
        other => ClientError(format!("request failed: {other}")),
    }
}

fn fetch(url: &str) -> Result<String, ClientError> {
    let session = session()?;
    ureq::get(url)
        .set("Cookie", &format!("session={session}"))
        .set("User-Agent", USER_AGENT)
        .call()
        .map_err(describe)?
        .into_string()
        .map_err(|e| ClientError(format!("could not read the response: {e}")))
}

fn input_path(day: Day) -> String {
    format!("data/inputs/{day}.txt")
}

fn puzzle_path(day: Day) -> String {
    format!("data/puzzles/{day}.md")
}

fn write(path: &str, contents: &str) -> Result<(), ClientError> {
    if let Some(parent) = Path::new(path).parent() {
        fs::create_dir_all(parent)
            .map_err(|e| ClientError(format!("could not create {parent:?}: {e}")))?;
    }
    fs::write(path, contents).map_err(|e| ClientError(format!("could not write \"{path}\": {e}")))
}

fn require_year() -> Result<u16, ClientError> {
    match get_year() {
        Some(year) => Ok(year),
        None => err("`AOC_YEAR` is not set."),
    }
}

/// Fetches the puzzle text, saves it as markdown and prints it.
pub fn read(day: Day) -> Result<(), ClientError> {
    let html = fetch(&day_url(require_year()?, day))?;
    let markdown = html_to_markdown(main_section(&html));
    write(&puzzle_path(day), &markdown)?;
    println!("{markdown}");
    Ok(())
}

/// Fetches the puzzle input and the puzzle text, overwriting both files.
pub fn download(day: Day) -> Result<(), ClientError> {
    let url = day_url(require_year()?, day);

    let input = fetch(&format!("{url}/input"))?;
    write(&input_path(day), &input)?;

    let html = fetch(&url)?;
    write(&puzzle_path(day), &html_to_markdown(main_section(&html)))?;

    println!("---");
    println!("🎄 Successfully wrote input to \"{}\".", input_path(day));
    println!("🎄 Successfully wrote puzzle to \"{}\".", puzzle_path(day));
    Ok(())
}

/// Submits `answer` for `part` and prints the site's verdict.
pub fn submit(day: Day, part: u8, answer: &str) -> Result<(), ClientError> {
    let session = session()?;
    let url = format!("{}/answer", day_url(require_year()?, day));

    let html = ureq::post(&url)
        .set("Cookie", &format!("session={session}"))
        .set("User-Agent", USER_AGENT)
        .send_form(&[("level", &part.to_string()), ("answer", answer)])
        .map_err(describe)?
        .into_string()
        .map_err(|e| ClientError(format!("could not read the response: {e}")))?;

    println!("{}", html_to_markdown(main_section(&html)).trim());
    Ok(())
}

/// The contents of the `<main>` element, or the whole page if there is none.
fn main_section(html: &str) -> &str {
    let start = html.find("<main>").map_or(0, |i| i + "<main>".len());
    let end = html[start..]
        .find("</main>")
        .map_or(html.len(), |i| start + i);
    &html[start..end]
}

fn decode_entities(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

/// Converts the subset of HTML that puzzle pages use to markdown.
fn html_to_markdown(html: &str) -> String {
    let mut out = String::new();
    let mut hrefs: Vec<String> = Vec::new();
    let mut in_pre = false;
    let mut skip_until: Option<&str> = None;
    let mut rest = html;

    while !rest.is_empty() {
        let Some(open) = rest.find('<') else {
            if skip_until.is_none() {
                out.push_str(&decode_entities(rest));
            }
            break;
        };

        if skip_until.is_none() {
            out.push_str(&decode_entities(&rest[..open]));
        }
        rest = &rest[open..];

        let Some(close) = rest.find('>') else { break };
        let tag = &rest[1..close];
        rest = &rest[close + 1..];

        let closing = tag.starts_with('/');
        let name = tag
            .trim_start_matches('/')
            .split(|c: char| c.is_whitespace() || c == '/')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();

        if let Some(skipped) = skip_until {
            if closing && name == skipped {
                skip_until = None;
            }
            continue;
        }

        match (name.as_str(), closing) {
            ("script", false) => skip_until = Some("script"),
            ("form", false) => skip_until = Some("form"),
            ("style", false) => skip_until = Some("style"),
            ("h2", false) => out.push('\\'),
            ("h2", true) => out.push_str("\n----------\n\n"),
            ("p", true) => out.push_str("\n\n"),
            ("pre", false) => {
                in_pre = true;
                out.push_str("```\n");
            }
            ("pre", true) => {
                in_pre = false;
                out.push_str("```\n\n");
            }
            ("code", _) if !in_pre => out.push('`'),
            ("em", _) => out.push('*'),
            ("li", false) => out.push_str("* "),
            ("li", true) => out.push('\n'),
            ("ul", true) => out.push('\n'),
            ("br", _) => out.push('\n'),
            ("a", false) => {
                let href = tag
                    .split("href=\"")
                    .nth(1)
                    .and_then(|s| s.split('"').next())
                    .unwrap_or("")
                    .to_string();
                hrefs.push(href);
                out.push('[');
            }
            ("a", true) => {
                out.push_str("](");
                out.push_str(&hrefs.pop().unwrap_or_default());
                out.push(')');
            }
            _ => {}
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_puzzle_html() {
        let html = "<article><h2>--- Day 1: Test ---</h2><p>Count <em>trees</em> with <code>#</code> &amp; <a href=\"https://x.y\">more</a>.</p><pre><code>#..#\n</code></pre><ul><li>one</li></ul></article>";
        let md = html_to_markdown(html);
        assert!(md.starts_with("\\--- Day 1: Test ---\n----------\n\n"));
        assert!(md.contains("Count *trees* with `#` & [more](https://x.y).\n\n"));
        assert!(md.contains("```\n#..#\n```\n\n"));
        assert!(md.contains("* one\n"));
    }

    #[test]
    fn skips_forms_and_scripts() {
        let md = html_to_markdown("<p>keep</p><form><input>drop</form><script>drop()</script>");
        assert_eq!(md.trim(), "keep");
    }

    #[test]
    fn extracts_main_section() {
        assert_eq!(main_section("<body><main>hi</main></body>"), "hi");
        assert_eq!(main_section("no main"), "no main");
    }
}
