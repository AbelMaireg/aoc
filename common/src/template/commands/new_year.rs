use std::{
    fs::{self, OpenOptions},
    io::{ErrorKind, Write},
    path::Path,
    process,
};

const CARGO_TOML: &str = r#"[package]
name = "aoc-%YEAR%"
version = "0.1.0"
edition = "2024"
publish = false

[features]
dhat-heap = ["dep:dhat", "advent_of_code/dhat-heap"]

[dependencies]
advent_of_code.workspace = true
dhat = { workspace = true, optional = true }
"#;

// gives the package a target before its first day is scaffolded; cargo rejects packages without one.
const LIB_RS: &str =
    "// Helpers shared by this year's solutions go here. Use them as `aoc_%YEAR%::...`.
";

const GITIGNORE: &str = "# Advent of Code
# @see https://old.reddit.com/r/adventofcode/comments/k99rod/sharing_input_data_were_we_requested_not_to/gf2ukkf/?context=3

data/inputs/*
!data/inputs/.keep
data/puzzles/*
!data/puzzles/.keep

# Dhat
dhat-heap.json

# Benchmarks
data/timings.json
";

const README: &str = "# 🎄 Advent of Code %YEAR%

Solutions for [Advent of Code %YEAR%](https://adventofcode.com/%YEAR%) in [Rust](https://www.rust-lang.org/).

<!--- benchmarking table --->
<!--- benchmarking table --->
";

/// Creates `<root>/<year>/` and adds it to the workspace, ready for `cargo scaffold`.
/// Existing files are left untouched, so this also completes a partially set up year.
pub fn handle(root: &Path, year: u16) {
    if year < 2015 {
        eprintln!("Advent of Code started in 2015, there is no {year} edition.");
        process::exit(1);
    }

    let year_dir = root.join(year.to_string());
    if year_dir.join("Cargo.toml").exists() {
        eprintln!("{year} already exists at \"{}\".", year_dir.display());
        process::exit(1);
    }

    for dir in ["src/bin", "data/inputs", "data/examples", "data/puzzles"] {
        if let Err(e) = fs::create_dir_all(year_dir.join(dir)) {
            eprintln!("Failed to create directory \"{dir}\": {e}");
            process::exit(1);
        }
    }

    let fill = |template: &str| template.replace("%YEAR%", &year.to_string());
    let files = [
        ("data/inputs/.keep", String::new()),
        ("data/examples/.keep", String::new()),
        ("data/puzzles/.keep", String::new()),
        ("src/lib.rs", fill(LIB_RS)),
        (".gitignore", GITIGNORE.to_string()),
        ("README.md", fill(README)),
        ("Cargo.toml", fill(CARGO_TOML)),
    ];

    for (path, contents) in files {
        match create_new(&year_dir.join(path), &contents) {
            Ok(true) => println!("Created \"{year}/{path}\""),
            Ok(false) => println!("Kept existing \"{year}/{path}\""),
            Err(e) => {
                eprintln!("Failed to create \"{year}/{path}\": {e}");
                process::exit(1);
            }
        }
    }

    // done last, once the package is complete: a broken member breaks every cargo command.
    match add_workspace_member(&root.join("Cargo.toml"), year) {
        Ok(true) => println!("Added {year} to the workspace members in Cargo.toml"),
        Ok(false) => {}
        Err(e) => {
            eprintln!("Failed to add {year} to the workspace: {e}");
            eprintln!("Add \"{year}\" to `members` in the root Cargo.toml by hand.");
            process::exit(1);
        }
    }

    match list_in_readme(&root.join("README.md"), year) {
        Ok(true) => println!("Listed {year} in README.md"),
        Ok(false) => {}
        Err(e) => eprintln!("Failed to list {year} in README.md: {e}"),
    }

    println!("---");
    println!("🎄 Type `cargo scaffold 1 --year {year}` to start on day 1.");
}

/// Writes `contents` to `path` unless the file already exists. Returns whether it was created.
fn create_new(path: &Path, contents: &str) -> std::io::Result<bool> {
    match OpenOptions::new().write(true).create_new(true).open(path) {
        Ok(mut file) => file.write_all(contents.as_bytes()).map(|()| true),
        Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(false),
        Err(e) => Err(e),
    }
}

/// Adds `"<year>"` to the single-line `members = [...]` list in the workspace manifest,
/// keeping years sorted after the other members. Returns whether the manifest changed.
fn add_workspace_member(path: &Path, year: u16) -> std::io::Result<bool> {
    let invalid = |msg: &str| std::io::Error::new(ErrorKind::InvalidData, msg.to_string());

    let manifest = fs::read_to_string(path)?;
    let line = manifest
        .lines()
        .find(|line| line.trim_start().starts_with("members = ["))
        .ok_or_else(|| invalid("no single-line `members = [...]` entry found"))?;
    let list = line
        .trim()
        .strip_prefix("members = [")
        .and_then(|rest| rest.strip_suffix(']'))
        .ok_or_else(|| invalid("`members` is not a single-line list"))?;

    let mut members: Vec<String> = list
        .split(',')
        .map(|member| member.trim().trim_matches('"').to_string())
        .filter(|member| !member.is_empty())
        .collect();
    if members.iter().any(|member| *member == year.to_string()) {
        return Ok(false);
    }
    members.push(year.to_string());
    // non-year members first, then years in order.
    members.sort_by_key(|member| (member.parse::<u16>().ok(), member.clone()));

    let quoted: Vec<String> = members
        .iter()
        .map(|member| format!("\"{member}\""))
        .collect();
    let new_line = format!("members = [{}]", quoted.join(", "));
    fs::write(path, manifest.replacen(line, &new_line, 1))?;
    Ok(true)
}

/// Adds `- [<year>](<year>/)` to the list of years in the root README, keeping it sorted.
/// Returns whether the README changed. Does nothing if the README has no such list.
fn list_in_readme(path: &Path, year: u16) -> std::io::Result<bool> {
    let readme = fs::read_to_string(path)?;
    let entry = format!("- [{year}]({year}/)");
    if readme.lines().any(|line| line == entry) {
        return Ok(false);
    }

    let listed_year = |line: &str| -> Option<u16> {
        let (year, _) = line.strip_prefix("- [")?.split_once(']')?;
        year.parse().ok()
    };

    let mut lines: Vec<&str> = readme.lines().collect();
    let Some(last) = lines.iter().rposition(|line| listed_year(line).is_some()) else {
        return Ok(false);
    };
    let position = lines
        .iter()
        .position(|line| listed_year(line).is_some_and(|listed| listed > year))
        .unwrap_or(last + 1);

    lines.insert(position, &entry);
    fs::write(path, lines.join("\n") + "\n")?;
    Ok(true)
}
