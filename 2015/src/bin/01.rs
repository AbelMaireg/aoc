advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<i32> {
    input
        .chars()
        .map(|c| match c {
            '(' => 1,
            ')' => -1,
            _ => 0,
        })
        .sum::<i32>()
        .into()
}

pub fn part_two(input: &str) -> Option<i32> {
    let mut sum = 0;
    for (i, c) in input.chars().enumerate() {
        sum += match c {
            '(' => 1,
            ')' => -1,
            _ => 0,
        };

        if sum == -1 {
            return Some(1 + i as i32);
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
        assert_eq!(result, Some(0));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(7));
    }
}
