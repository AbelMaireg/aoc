use std::collections::HashMap;

advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u32> {
    let mut nums = vec![];

    let input = input
        .lines()
        .map(|l| l.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let mut reg: Vec<char> = Vec::new();
    let mut is_valid = false;
    for y in 0..input.len() {
        for x in 0..input[0].len() {
            match input[y][x] {
                i if i.is_digit(10) => reg.push(i),
                _ => {
                    if is_valid {
                        nums.push(reg.iter().collect::<String>().parse::<u32>().unwrap());
                    }
                    reg.clear();
                    is_valid = false;
                    continue;
                }
            }

            let xl = x.saturating_sub(1);
            let xr = x.min(input[y].len() - 1);
            let yl = y.saturating_sub(1);
            let yr = (y + 1).min(input.len() - 1);

            for b in yl..=yr {
                for a in xl..=xr {
                    if !input[b][a].is_digit(10) && input[b][a].ne(&'.') {
                        is_valid = true;
                    }
                }
            }
        }

        if is_valid {
            nums.push(reg.iter().collect::<String>().parse::<u32>().unwrap());
        }
        reg.clear();
        is_valid = false;
    }

    nums.iter().sum::<u32>().into()
}

pub fn part_two(input: &str) -> Option<u64> {
    let input = input
        .lines()
        .map(|l| l.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let mut stars: HashMap<(usize, usize), Vec<u64>> = HashMap::new();

    for y in 0..input.len() {
        let mut x = 0;
        while x < input[y].len() {
            if !input[y][x].is_digit(10) {
                x += 1;
                continue;
            }

            let start = x;
            while x < input[y].len() && input[y][x].is_digit(10) {
                x += 1;
            }
            let num = input[y][start..x]
                .iter()
                .collect::<String>()
                .parse::<u64>()
                .unwrap();

            let xl = start.saturating_sub(1);
            let xr = x.min(input[y].len() - 1);
            let yl = y.saturating_sub(1);
            let yr = (y + 1).min(input.len() - 1);

            for b in yl..=yr {
                for a in xl..=xr {
                    if input[b][a] == '*' {
                        stars.entry((b, a)).or_default().push(num);
                    }
                }
            }
        }
    }

    stars
        .values()
        .filter(|nums| nums.len() == 2)
        .map(|nums| nums[0] * nums[1])
        .sum::<u64>()
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4361));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(467835));
    }
}
