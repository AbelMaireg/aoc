// Part two is not solved by actually searching the replacement space (it's
// far too large to brute force / BFS from the molecule down to "e"). Instead
// it uses the closed-form trick described by /u/topaz2078's comment here:
// https://www.reddit.com/r/adventofcode/comments/3xflz8/comment/cy4etju
//
// The generator behind this puzzle only ever emits rules of the shape:
//   e => X            (single element)
//   X => XX           (two elements)
//   X => Rn X Ar       (element wrapped in parens)
//   X => Rn X Y X Ar   (two elements wrapped in parens, joined by Y)
// Every "Rn" is always paired with a matching "Ar", and "Y" always joins two
// sub-expressions inside such a pair. Counting element tokens and these
// special tokens in the final molecule is therefore enough to work out how
// many replacement steps it took to build it, without simulating any of them.
use std::collections::{HashMap, HashSet};

advent_of_code::solution!(19);

struct Machine {
    replacments: HashMap<String, Vec<String>>,
    starter: String,
}

impl Machine {
    fn new(input: &str) -> Self {
        let (p1, p2) = input.split_once("\n\n").unwrap();

        let replacments: HashMap<String, Vec<String>> =
            p1.lines().fold(HashMap::new(), |mut acc, li| {
                let mut it = li.split_whitespace();
                let left = it.next().unwrap().to_string();
                it.next(); // skip the "=>" token
                let right = it.next().unwrap().to_string();
                acc.entry(left)
                    .and_modify(|v| v.push(right.clone()))
                    .or_insert(vec![right]);
                acc
            });

        let starter = p2.into();

        Self {
            replacments,
            starter,
        }
    }

    fn rep(&self) -> u64 {
        let mut replaced = HashSet::<String>::new();
        let mut morphs = 0;

        for (left, rights) in self.replacments.iter() {
            for i in 0..(self.starter.len() - left.len() + 1) {
                if *left == self.starter[i..i + left.len()] {
                    for r in rights {
                        let mut generated = self.starter.clone();
                        generated.replace_range(i..(i + left.len()), r);
                        if replaced.insert(generated) {
                            morphs += 1;
                        }
                    }
                }
            }
        }

        morphs
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let mac = Machine::new(input);
    mac.rep().into()
}

// See the file-level comment for where this formula comes from.
//
// - `elements` counts every element token (each starts with an uppercase
//   letter, e.g. "Ca", "F"), which is also how many replacement steps it
//   would take if every rule were the trivial "X => XX" form.
// - Every "Rn"/"Ar" pair collapses two extra elements into one step, so each
//   occurrence of "Rn" (they always come matched with an "Ar") saves 2 steps.
// - Every "Y" additionally joins two branches into one, saving 2 more steps.
// - Finally, subtract 1 because building the very first element from "e"
//   doesn't count as a replacement step.
pub fn part_two(input: &str) -> Option<usize> {
    let mac = Machine::new(input);
    let elements = mac.starter.matches(|i: char| i.is_uppercase()).count();
    let rn = mac.starter.matches("Rn").count();
    let y = mac.starter.matches("Y").count();
    (elements - 2 * rn - 2 * y - 1).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(576));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(207));
    }
}
