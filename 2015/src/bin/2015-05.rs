advent_of_code::solution!(5);

const VOWELS: &[char] = &['a', 'e', 'i', 'o', 'u'];
const FORBIDDEN: &[&str] = &["ab", "cd", "pq", "xy"];

fn validate_1(word: &str) -> bool {
    let vowel_count = word.chars().filter(|c| VOWELS.contains(c)).count();
    if vowel_count < 3 {
        return false;
    }

    if FORBIDDEN.iter().any(|&forbidden| word.contains(forbidden)) {
        return false;
    }

    if (0..word.len() - 1).all(|i| word.as_bytes()[i] != word.as_bytes()[i + 1]) {
        return false;
    }

    true
}

fn validate_2(word: &str) -> bool {
    let word = word.as_bytes();

    let mut found_pair = false;

    for i in 0..word.len() - 3 {
        for j in (i + 2)..word.len() - 1 {
            if word[i..i + 2] == word[j..j + 2] {
                found_pair = true;
                break;
            }
        }
    }

    if !found_pair {
        return false;
    }

    if !(0..word.len() - 2).any(|i| word[i] == word[i + 2]) {
        return false;
    }

    true
}

fn parser(input: &str, validator: fn(&str) -> bool) -> u64 {
    input.lines().filter(|line| validator(line)).count() as u64
}

pub fn part_one(input: &str) -> Option<u64> {
    parser(input, validate_1).into()
}

pub fn part_two(input: &str) -> Option<u64> {
    parser(input, validate_2).into()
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
        assert_eq!(result, Some(2));
    }
}
