advent_of_code::solution!(10);

fn look_and_say(s: String) -> String {
    let s = s.trim();
    let mut seq = Vec::<u32>::new();
    let mut i = 1u32;
    let mut last = s.chars().next().unwrap();

    for c in s.chars().skip(1) {
        if c == last {
            i += 1;
        } else {
            seq.push(i);
            seq.push(last.to_digit(10).unwrap());
            last = c;
            i = 1;
        }
    }

    seq.push(i);
    seq.push(last.to_digit(10).unwrap());

    let a = seq
        .iter()
        .map(|i| i.to_string())
        .collect::<Vec<String>>()
        .join("");

    a
}

pub fn part_one(input: &str) -> Option<usize> {
    let mut mem = input.to_string();
    for _ in 0..40 {
        mem = look_and_say(mem);
    }

    mem.len().into()
}

pub fn part_two(input: &str) -> Option<usize> {
    let mut mem = input.to_string();
    for _ in 0..50 {
        mem = look_and_say(mem);
    }

    mem.len().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
