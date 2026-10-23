//! # Day 2 — Cube Conundrum
//!
//! Each line is a game: `Game 3: 8 green, 6 blue, 20 red; 5 blue, 4 red, 13 green`.
//! An elf reveals handfuls of red/green/blue cubes from a bag, separated by `;`.
//!
//! ## Key observation
//! Both parts only care about the **largest** count of each color in a game,
//! so the `;` grouping never matters. One pass over the line keeping a running
//! `[red, green, blue]` max is enough — no per-draw storage needed.
//!
//! ## Part 1
//! A game is possible with 12 red, 13 green, 14 blue iff every max fits.
//! Sum the IDs of possible games.
//!
//! ## Part 2
//! The fewest cubes that make a game possible are exactly those maxes.
//! Sum `red * green * blue` over all games.
//!
//! ## Parsing
//! Scan bytes: digits build a number, and the first letter after a number
//! (`r`/`g`/`b`) names its color. Resetting the number to 0 afterwards means
//! later letters (the `r` in `green`, the `b` in `blue`…) are ignored.

advent_of_code::solution!(2);

/// Game ID and the largest count of each color seen: `[red, green, blue]`.
fn games(input: &str) -> impl Iterator<Item = (u32, [u32; 3])> + '_ {
    input.lines().map(|line| {
        let (header, draws) = line.split_once(':').unwrap();
        let id = header["Game ".len()..].parse().unwrap();

        let mut max = [0; 3];
        let mut n = 0;
        for b in draws.bytes() {
            let color = match b {
                b'0'..=b'9' => {
                    n = n * 10 + (b - b'0') as u32;
                    continue;
                }
                _ if n == 0 => continue,
                b'r' => 0,
                b'g' => 1,
                b'b' => 2,
                _ => continue, // the space between count and color
            };
            max[color] = max[color].max(n);
            n = 0;
        }
        (id, max)
    })
}

pub fn part_one(input: &str) -> Option<u32> {
    const BAG: [u32; 3] = [12, 13, 14];

    games(input)
        .filter(|(_, max)| max.iter().zip(BAG).all(|(&m, b)| m <= b))
        .map(|(id, _)| id)
        .sum::<u32>()
        .into()
}

pub fn part_two(input: &str) -> Option<u32> {
    games(input)
        .map(|(_, max)| max.iter().product::<u32>())
        .sum::<u32>()
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(8));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(2286));
    }
}
