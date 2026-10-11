advent_of_code::solution!(2);

pub fn part_one(input: &str) -> Option<u64> {
    input
        .lines()
        .fold(0, |sum, line| {
            let dim = line
                .split('x')
                .map(|s| s.parse::<u64>().unwrap())
                .collect::<Vec<_>>();

            let sa = [dim[0] * dim[1], dim[0] * dim[2], dim[1] * dim[2]];

            sum + (sa.iter().sum::<u64>() * 2) + sa.iter().min().unwrap()
        })
        .into()
}

pub fn part_two(input: &str) -> Option<u64> {
    input
        .lines()
        .fold(0, |sum, line| {
            let mut dim = line
                .split('x')
                .map(|s| s.parse::<u64>().unwrap())
                .collect::<Vec<_>>();

            dim.sort();

            sum + dim.iter().product::<u64>() + (dim[0] + dim[1]) * 2
        })
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(101));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(48));
    }
}
