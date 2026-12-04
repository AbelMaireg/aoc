use std::{env, fs};

pub mod aoc_client;
pub mod commands;
pub mod dotenv;
pub mod runner;

pub use day::*;

mod day;
mod readme_benchmarks;
mod run_multi;
mod timings;

pub const ANSI_ITALIC: &str = "\x1b[3m";
pub const ANSI_BOLD: &str = "\x1b[1m";
pub const ANSI_RESET: &str = "\x1b[0m";

/// Name of the binary holding the solution for `day`, e.g. `2024-07`.
///
/// All years share one cargo workspace, so bin names carry the year to stay unique.
#[must_use]
pub fn bin_name(day: Day) -> String {
    let year = aoc_client::get_year().expect("`AOC_YEAR` is not set");
    bin_name_for(year, day)
}

/// Name of the binary holding the solution for `day` of `year`, e.g. `2024-07`.
#[must_use]
pub fn bin_name_for(year: u16, day: Day) -> String {
    format!("{year}-{day}")
}

/// Helper function that reads a text file to a string.
#[must_use]
pub fn read_file(folder: &str, day: Day) -> String {
    let cwd = env::current_dir().unwrap();
    let filepath = cwd.join("data").join(folder).join(format!("{day}.txt"));
    let f = fs::read_to_string(filepath);
    f.expect("could not open input file")
}

/// Helper function that reads a text file to string, appending a part suffix. E.g. like `01-2.txt`.
#[must_use]
pub fn read_file_part(folder: &str, day: Day, part: u8) -> String {
    let cwd = env::current_dir().unwrap();
    let filepath = cwd
        .join("data")
        .join(folder)
        .join(format!("{day}-{part}.txt"));
    let f = fs::read_to_string(filepath);
    f.expect("could not open input file")
}

/// Creates the constant `DAY` and sets up the input and runner for each part.
///
/// The optional, second parameter (1 or 2) allows you to only run a single part of the solution.
#[macro_export]
macro_rules! solution {
    ($day:expr) => {
        $crate::solution!(@impl $day, [part_one, 1] [part_two, 2]);
    };
    ($day:expr, 1) => {
        $crate::solution!(@impl $day, [part_one, 1]);
    };
    ($day:expr, 2) => {
        $crate::solution!(@impl $day, [part_two, 2]);
    };

    (@impl $day:expr, $( [$func:expr, $part:expr] )*) => {
        /// The current day.
        const DAY: $crate::template::Day = $crate::day!($day);

        #[cfg(feature = "dhat-heap")]
        #[global_allocator]
        static ALLOC: dhat::Alloc = dhat::Alloc;

        fn main() {
            use $crate::template::runner::*;
            // inputs are resolved relative to the year's directory, wherever the bin is run from.
            std::env::set_current_dir(env!("CARGO_MANIFEST_DIR")).unwrap();
            let input = $crate::template::read_file("inputs", DAY);
            $( run_part($func, &input, DAY, $part); )*
        }
    };
}

/// A `cargo` command for spawning from inside a `cargo run` process.
///
/// Cargo sets `CARGO_MANIFEST_DIR`, `CARGO_PKG_*` and friends for the program it runs. A nested
/// cargo would inherit them, and build scripts such as `ring`'s track `CARGO_MANIFEST_DIR`, so
/// every dependency would rebuild whenever the value differs from a plain `cargo test` or
/// `cargo build`. Strip them so both paths share one build cache.
pub(crate) fn child_cargo() -> std::process::Command {
    let mut cmd = std::process::Command::new("cargo");
    for (key, _) in std::env::vars_os() {
        let name = key.to_string_lossy();
        if name == "CARGO_MANIFEST_DIR"
            || name == "CARGO_MANIFEST_PATH"
            || name == "CARGO_CRATE_NAME"
            || name == "CARGO_PRIMARY_PACKAGE"
            || name.starts_with("CARGO_PKG_")
            || name.starts_with("CARGO_BIN_")
        {
            cmd.env_remove(&key);
        }
    }
    cmd
}
