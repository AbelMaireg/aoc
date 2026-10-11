use advent_of_code::utils::md5::hash;

advent_of_code::solution!(4);

pub fn part_one(input: &str) -> Option<u64> {
    for i in 0.. {
        let mut data = format!("{}{i}", input.lines().next().unwrap())
            .bytes()
            .collect::<Vec<u8>>();

        let digest = hash(&mut data);

        let digest_str = digest
            .iter()
            .map(|x| format!("{:08x}", x))
            .collect::<Vec<String>>()
            .join("");

        if digest_str.starts_with("00000") {
            return Some(i);
        }
    }

    None
}

pub fn part_two(input: &str) -> Option<u64> {
    for i in 0.. {
        let mut data = format!("{}{i}", input.lines().next().unwrap())
            .bytes()
            .collect::<Vec<u8>>();

        let digest = hash(&mut data);

        let digest_str = digest
            .iter()
            .map(|x| format!("{:08x}", x))
            .collect::<Vec<String>>()
            .join("");

        if digest_str.starts_with("000000") {
            return Some(i);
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
        assert_eq!(result, Some(609043));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6742839));
    }
}
