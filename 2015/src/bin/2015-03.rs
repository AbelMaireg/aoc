use std::collections::HashSet;

advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u32> {
    let mut last = (0, 0);
    let mut houses = HashSet::new();

    houses.insert(last);

    input.chars().for_each(|c| {
        let dir = match c {
            '>' => (1, 0),
            '<' => (-1, 0),
            '^' => (0, 1),
            'v' => (0, -1),
            _ => (0, 0),
        };

        last = (last.0 + dir.0, last.1 + dir.1);
        houses.insert(last);
    });

    Some(houses.len() as u32)
}

pub fn part_two(input: &str) -> Option<u32> {
    let mut santa_last = (0, 0);
    let mut robot_last = (0, 0);

    let mut houses = HashSet::new();
    houses.insert((0, 0));

    input.chars().enumerate().for_each(|(i, c)| {
        let dir = match c {
            '>' => (1, 0),
            '<' => (-1, 0),
            '^' => (0, 1),
            'v' => (0, -1),
            _ => (0, 0),
        };

        if i.is_multiple_of(2) {
            santa_last.0 += dir.0;
            santa_last.1 += dir.1;
            houses.insert(santa_last);
        } else {
            robot_last.0 += dir.0;
            robot_last.1 += dir.1;
            houses.insert(robot_last);
        };
    });

    Some(houses.len() as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(2));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(11));
    }
}
