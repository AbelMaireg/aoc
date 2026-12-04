use std::process;

use crate::template::{Day, aoc_client};

pub fn handle(day: Day) {
    if let Err(e) = aoc_client::read(day) {
        eprintln!("failed to read puzzle: {e}");
        process::exit(1);
    }
}
