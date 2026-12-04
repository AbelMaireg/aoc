use crate::template::{Day, aoc_client};
use std::process;

pub fn handle(day: Day) {
    if let Err(e) = aoc_client::download(day) {
        eprintln!("failed to download: {e}");
        process::exit(1);
    }
}
