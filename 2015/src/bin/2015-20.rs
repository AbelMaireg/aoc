advent_of_code::solution!(20);

fn all_divisors(n: u64) -> Vec<u64> {
    let mut divisors = Vec::new();
    let mut i = 1;
    while i * i <= n {
        if n % i == 0 {
            divisors.push(i);
            if i != n / i {
                divisors.push(n / i);
            }
        }
        i += 1;
    }
    divisors.sort();
    divisors
}

pub fn part_one(input: &str) -> Option<u64> {
    let num = input.trim().parse::<u64>().unwrap();

    for i in 1.. {
        let ans = all_divisors(i).iter().map(|n| n * 10).sum::<u64>();
        if ans > num {
            return i.into();
        }
    }

    None
}

pub fn part_two(input: &str) -> Option<u64> {
    let num = input.trim().parse::<u64>().unwrap();

    for i in 1.. {
        let ans = all_divisors(i)
            .iter()
            .filter(|&&n| i / n <= 50)
            .map(|n| n * 11)
            .sum::<u64>();
        if ans > num {
            return i.into();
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
        assert_eq!(result, None);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
