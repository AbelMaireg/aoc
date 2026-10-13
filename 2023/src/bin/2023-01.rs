//! # Day 1 — Trebuchet
//!
//! Each line has a two-digit calibration value = first digit × 10 + last digit.
//! Sum those values over all lines.
//!
//! ## Part 1
//! Digits are only `'0'..'9'`. Scan the line, take the first and last digit chars.
//!
//! ## Part 2 — idea
//! Digits can also be spelled: `one`, `two`, …, `nine`.
//!
//! The trap is **overlaps**. In `eightwo`, both `eight` and `two` count.
//! Naive string replace fails (`eight` → `8` leaves `wo`, losing `two`).
//!
//! So we treat the line like a **compiler lexer**:
//! 1. Build a **trie** (prefix tree) of the nine words — same as a keyword table.
//! 2. Walk the line left → right. At every character:
//!    - if it's `'0'..'9'`, emit that digit;
//!    - else try to match a spelled word **starting here** via the trie.
//! 3. Always move forward by **one** character (don't skip past a match),
//!    so overlapping words are both found.
//!
//! Example: `xtwone3four`
//! positions try: `…`, `two`→2, `…`, `one`→1, `3`→3, `four`→4
//! first=2, last=4 → 24.

advent_of_code::solution!(1);

const DIGITS: &[(&str, u32)] = &[
    ("one", 1),
    ("two", 2),
    ("three", 3),
    ("four", 4),
    ("five", 5),
    ("six", 6),
    ("seven", 7),
    ("eight", 8),
    ("nine", 9),
];

/// Prefix tree of spelled digits.
///
/// Each node has up to 26 children (`a`..`z`). If a word ends at this node,
/// `value` is that digit (e.g. path `o→n→e` has `value = Some(1)`).
///
/// ```text
/// root
///  ├─ e → i → g → h → t  (8)
///  ├─ f → i → v → e      (5)
///  │     └─ o → u → r    (4)
///  ├─ o → n → e          (1)
///  ├─ t → w → o          (2)
///  │     └─ h → r → e → e (3)
///  └─ …
/// ```
struct Trie {
    children: [Option<Box<Trie>>; 26],
    value: Option<u32>,
}

impl Trie {
    fn new() -> Self {
        Self {
            children: std::array::from_fn(|_| None),
            value: None,
        }
    }

    /// Add one word → digit mapping into the tree.
    fn insert(&mut self, word: &str, value: u32) {
        let mut node = self;
        for b in word.bytes() {
            let i = (b - b'a') as usize;
            // Create the child edge if missing, then walk into it.
            node = node.children[i].get_or_insert_with(|| Box::new(Trie::new()));
        }
        node.value = Some(value);
    }

    /// Starting at `from`, walk the trie as far as letters allow.
    /// Returns the digit if we landed on (or passed) a complete word.
    ///
    /// e.g. bytes=`b"eightwo"`, from=0 → follows e-i-g-h-t → Some(8).
    fn match_at(&self, bytes: &[u8], from: usize) -> Option<u32> {
        let mut node = self;
        let mut found = None;
        for &b in &bytes[from..] {
            if !b.is_ascii_lowercase() {
                break;
            }
            let i = (b - b'a') as usize;
            match &node.children[i] {
                Some(child) => {
                    node = child;
                    // Keep the latest complete word (handles shorter prefixes if any).
                    if let Some(v) = node.value {
                        found = Some(v);
                    }
                }
                None => break, // no edge for this letter → stop
            }
        }
        found
    }
}

/// Scans one line and yields every digit token (numeric or spelled).
///
/// Cursor always `+= 1`, so after finding `eight` in `eightwo` we still
/// retry from `i`, `g`, …, `t`, `w` — and `two` is found at `w`.
struct Lexer<'a> {
    bytes: &'a [u8],
    pos: usize,
    trie: &'a Trie,
}

impl<'a> Lexer<'a> {
    fn new(line: &'a str, trie: &'a Trie) -> Self {
        Self {
            bytes: line.as_bytes(),
            pos: 0,
            trie,
        }
    }
}

impl Iterator for Lexer<'_> {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        while self.pos < self.bytes.len() {
            let start = self.pos;
            self.pos += 1; // always advance one — enables overlaps

            let b = self.bytes[start];
            if b.is_ascii_digit() {
                return Some((b - b'0') as u32);
            }
            // Try a spelled digit starting at this position.
            if let Some(v) = self.trie.match_at(self.bytes, start) {
                return Some(v);
            }
        }
        None
    }
}

/// first*10 + last (if only one digit, it counts as both).
fn calibration(mut digits: impl Iterator<Item = u32>) -> u32 {
    let first = digits.next().unwrap();
    let last = digits.last().unwrap_or(first);
    first * 10 + last
}

pub fn part_one(input: &str) -> Option<u32> {
    input
        .lines()
        .map(|line| {
            calibration(
                line.bytes()
                    .filter(u8::is_ascii_digit)
                    .map(|b| (b - b'0') as u32),
            )
        })
        .sum::<u32>()
        .into()
}

pub fn part_two(input: &str) -> Option<u32> {
    // Build the keyword trie once, then lex every line with it.
    let mut trie = Trie::new();
    for &(word, value) in DIGITS {
        trie.insert(word, value);
    }

    input
        .lines()
        .map(|line| calibration(Lexer::new(line, &trie)))
        .sum::<u32>()
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(142));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(281));
    }
}
