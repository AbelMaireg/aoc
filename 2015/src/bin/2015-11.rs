advent_of_code::solution!(11);

type Word = Vec<u8>;

fn wrapping_add_az(value: u8, add: u8) -> u8 {
    const LOW: u8 = 97; // 'a'
    const HIGH: u8 = 122; // 'z'
    const RANGE: u8 = HIGH - LOW + 1; // 26

    LOW + ((value - LOW + add) % RANGE)
}

fn increment_word(word: &mut Word) {
    for letter in word.iter_mut().rev() {
        *letter = wrapping_add_az(*letter, 1);

        if *letter != b'a' {
            break;
        }
    }
}

fn is_valid(word: &Word) -> bool {
    let mut has_3l = false;
    for w in word.windows(3) {
        if w[2] > w[1] && w[1] > w[0] && w[2] - w[1] == 1 && w[1] - w[0] == 1 {
            has_3l = true;
            break;
        }
    }

    if !has_3l {
        return false;
    }

    for &l in word.iter() {
        if l == b'i' || l == b'o' || l == b'i' {
            return false;
        }
    }

    let dups = word
        .windows(2)
        .enumerate()
        .fold(Vec::<u8>::new(), |mut acc, (i, cur)| {
            if cur[0] == cur[1] {
                acc.push(i as u8);
            }

            acc
        });

    if dups.len() < 2 || dups.last().unwrap() - dups.first().unwrap() < 2 {
        return false;
    }

    true
}

pub fn part_one(input: &str) -> Option<String> {
    let mut word = input.trim().as_bytes().to_vec();
    increment_word(&mut word);
    loop {
        if is_valid(&word) {
            break;
        }
        increment_word(&mut word);
    }

    String::from_utf8(word).unwrap().into()
}

pub fn part_two(input: &str) -> Option<String> {
    let mut word = input.trim().as_bytes().to_vec();
    let mut is_second = false;

    increment_word(&mut word);
    loop {
        if is_valid(&word) {
            if is_second {
                break;
            }
            is_second = true
        }
        increment_word(&mut word);
    }

    String::from_utf8(word).unwrap().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result.unwrap(), String::from("ghjaabcc"));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result.unwrap(), String::from("ghjbbcdd"));
    }
}
