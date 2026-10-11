use std::collections::HashMap;

advent_of_code::solution!(16);

fn parse(input: &str) -> Vec<HashMap<String, u8>> {
    input
        .lines()
        .map(|li| {
            li.splitn(3, ' ')
                .last()
                .unwrap()
                .split(", ")
                .map(|i| {
                    let (l, r) = i.split_once(": ").unwrap();
                    let r = r.parse::<u8>().unwrap();
                    (l.to_string(), r)
                })
                .collect::<HashMap<_, _>>()
        })
        .collect::<Vec<_>>()
}

pub fn part_one(input: &str) -> Option<usize> {
    let tag = HashMap::from([
        ("children", 3),
        ("cats", 7),
        ("samoyeds", 2),
        ("pomeranians", 3),
        ("akitas", 0),
        ("vizslas", 0),
        ("goldfish", 5),
        ("trees", 3),
        ("cars", 2),
        ("perfumes", 1),
    ]);

    let input = parse(input);

    for (i, sue) in input.iter().enumerate() {
        if sue.iter().all(|(t, c)| tag[t.as_str()] == *c) {
            return Some(i + 1);
        }
    }

    None
}

pub fn part_two(input: &str) -> Option<usize> {
    let tag = HashMap::from([
        ("children", 3),
        ("cats", 7),
        ("samoyeds", 2),
        ("pomeranians", 3),
        ("akitas", 0),
        ("vizslas", 0),
        ("goldfish", 5),
        ("trees", 3),
        ("cars", 2),
        ("perfumes", 1),
    ]);

    let input = parse(input);

    for (i, sue) in input.iter().enumerate() {
        if sue.iter().all(|(t, c)| {
            if ["cats", "trees"].contains(&t.as_str()) {
                tag[t.as_str()] < *c
            } else if ["pomeranians", "goldfish"].contains(&t.as_str()) {
                tag[t.as_str()] > *c
            } else {
                tag[t.as_str()] == *c
            }
        }) {
            return Some(i + 1);
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(10));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(11));
    }
}
