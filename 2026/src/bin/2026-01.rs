use std::collections::HashMap;

advent_of_code::solution!(1);

fn parse(input: &str) -> HashMap<u32, u32> {
    let mut map = HashMap::new();

    input.lines().for_each(|i| {
        let num = i.parse::<u32>().unwrap();
        map.entry(num).and_modify(|e| *e += 1).or_insert(1);
    });

    map
}

pub fn part_one(input: &str) -> Option<u32> {
    let map = parse(input);

    let mut list: Vec<(&u32, &u32)> = map.iter().collect();

    list.sort_by_key(|i| i.1);
    list.iter()
        .rev()
        .take(3)
        .fold(1, |acc, cur| acc * cur.0)
        .into()
}

pub fn part_two(input: &str) -> Option<u32> {
    let map = parse(input);

    let mut list: Vec<(&u32, &u32)> = map.iter().collect();

    list.sort_by_key(|i| i.1);
    list.iter().take(3).fold(1, |acc, cur| acc * cur.0).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
