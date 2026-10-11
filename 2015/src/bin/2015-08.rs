advent_of_code::solution!(8);

pub fn part_one(input: &str) -> Option<usize> {
    let mut len = 0;
    let mut mem = 0;

    for code in input.lines() {
        let code = code.as_bytes();
        len += code.len();

        let mut i = 0;
        let mut m = 0;

        while i < code.len() {
            if code[i] == b'\\' {
                match code[i + 1] {
                    b'x' => i += 4,
                    b'\\' | b'\"' => i += 2,
                    _ => unreachable!(),
                }
            } else {
                i += 1;
            }
            m += 1;
        }

        mem += m - 2;
    }

    (len - mem).into()
}

pub fn part_two(input: &str) -> Option<usize> {
    let mut len = 0;
    let mut ext = 0;

    for code in input.lines() {
        len += code.len();
        let mut i = 0;
        let mut l = 0;

        while i < code.len() {
            match code.as_bytes()[i] {
                b'\\' => l += 2,
                b'\"' => l += 2,
                _ => l += 1,
            }
            i += 1;
        }

        ext += 2 + l;
    }

    (ext - len).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(12));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(19));
    }
}
