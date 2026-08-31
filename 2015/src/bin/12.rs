advent_of_code::solution!(12);

fn parse_unsigned(doc: &str) -> i32 {
    let mut num = Vec::new();
    let mut last_is_num = false;
    let mut total = 0;

    for ch in doc.chars() {
        if ch.is_digit(10) || ch == '-' {
            num.push(ch);
            last_is_num = true;
        } else {
            if last_is_num {
                total += num
                    .clone()
                    .into_iter()
                    .collect::<String>()
                    .parse::<i32>()
                    .unwrap();

                num.clear();
            }
            last_is_num = false;
        }
    }

    total
}

const RED: &[u8] = b"red";

struct Result {
    next: usize,
    ignore: bool,
    value: i32,
}

fn parse_json(input: &[u8], start: usize) -> Result {
    match input[start] {
        b'[' => parse_array(input, start),
        b'{' => parse_object(input, start),
        b'"' => parse_string(input, start),
        _ => parse_number(input, start),
    }
}

fn parse_array(input: &[u8], start: usize) -> Result {
    let mut index = start;
    let mut total = 0;

    while input[index] != b']' {
        let res = parse_json(input, index + 1);
        index = res.next;
        total += res.value;
    }

    Result {
        next: index + 1,
        ignore: false,
        value: total,
    }
}

fn parse_object(input: &[u8], start: usize) -> Result {
    let mut index = start;
    let mut total = 0;
    let mut ignore = false;

    while input[index] != b'}' {
        let l = parse_string(input, index + 1);
        let r = parse_json(input, l.next + 1);
        index = r.next;
        total += r.value;
        ignore |= r.ignore;
    }

    Result {
        next: index + 1,
        ignore: false,
        value: if ignore { 0 } else { total },
    }
}

fn parse_string(input: &[u8], start: usize) -> Result {
    let start = start + 1;
    let mut end = start;

    while input[end] != b'"' {
        end += 1;
    }

    Result {
        next: end + 1,
        ignore: RED.eq(&input[start..end]),
        value: 0,
    }
}

fn parse_number(input: &[u8], start: usize) -> Result {
    let mut end = start;
    let mut sign = 1;
    let mut acc = 0;

    if input[end] == b'-' {
        sign = -1;
        end += 1;
    }

    while input[end].is_ascii_digit() {
        acc = acc * 10 + (input[end] - b'0') as i32;
        end += 1;
    }

    Result {
        next: end,
        ignore: false,
        value: sign * acc,
    }
}

pub fn part_one(input: &str) -> Option<i32> {
    parse_unsigned(input).into()
}

pub fn part_two(input: &str) -> Option<i32> {
    parse_json(input.as_bytes(), 0).value.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(3));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(3));
    }
}
