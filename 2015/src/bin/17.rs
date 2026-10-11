advent_of_code::solution!(17);

fn parse(input: &str) -> Vec<u32> {
    input.lines().map(|i| i.parse().unwrap()).collect()
}

fn count_combs(containers: &[u32], target: u32, min: bool) -> u32 {
    let n = containers.len();
    let mut count = 0;
    let mut min_containers = u32::MAX;

    for mask in 0..(1u32 << n) {
        let (len, sum) = (0..n)
            .filter(|i| mask & (1 << i) != 0)
            .map(|i| containers[i])
            .fold((0, 0), |mut acc, cur| {
                acc.0 += 1;
                acc.1 += cur;
                acc
            });

        if sum == target {
            if min {
                if len < min_containers {
                    min_containers = len;
                    count = 1;
                } else if len == min_containers {
                    count += 1;
                }
            } else {
                count += 1;
            }
        }
    }

    count
}

pub fn part_one(input: &str) -> Option<u32> {
    count_combs(&parse(input), 150, false).into()
}

pub fn part_two(input: &str) -> Option<u32> {
    count_combs(&parse(input), 150, true).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(1638));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(17));
    }
}
