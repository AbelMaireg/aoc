use std::collections::HashSet;

use advent_of_code::utils::countings::PermutationsWithRepetition;

advent_of_code::solution!(5);

type Op = Box<dyn Fn(i64) -> i64>;

fn parse_op(s: &str, part: u8) -> Result<Op, String> {
    let s = s.trim();

    if let Ok(num) = s.parse::<i64>() {
        if part == 1 {
            return Ok(Box::new(move |x| x * 10 + num));
        } else {
            return Ok(Box::new(move |x| {
                let new_num = x * 10 + num;
                if new_num < 10000 { new_num } else { x }
            }));
        }
    }

    if let Some((from, to)) = s.split_once("->") {
        let (from, to) = (from.parse::<i64>().unwrap(), to.parse::<i64>().unwrap());
        return Ok(Box::new(move |x: i64| {
            x.to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .unwrap()
        }));
    };

    let mut chars = s.chars();
    let symbol = chars.next().unwrap();
    let n = chars.next().unwrap().to_digit(10).unwrap_or(0) as i64;

    let op: Op = match symbol {
        '*' => Box::new(move |x| {
            let new_num = x * n;
            if new_num < 10000 { new_num } else { x }
        }),
        '/' => Box::new(move |x| x / n),
        'b' => Box::new(move |x| x / 10),
        'o' => Box::new(move |x| {
            let oct_s = format!("{x:o}");
            oct_s.parse::<i64>().unwrap()
        }),
        _ => unreachable!(),
    };

    Ok(op)
}

fn parse(input: &str, part: u8) -> Vec<Op> {
    input
        .split_whitespace()
        .map(|i| parse_op(i.trim_start_matches("[").trim_end_matches("]"), part))
        .collect::<Result<_, _>>()
        .unwrap()
}

pub fn part_one(input: &str) -> Option<i64> {
    let ops = parse(input, 1);
    let coms = (1..4).map(|i| PermutationsWithRepetition::new(&ops, i));
    let mut seen = HashSet::new();

    for com in coms.flatten() {
        seen.insert(com.iter().fold(0, |acc, op| op(acc)));
    }

    seen.iter().sum::<i64>().into()
}

pub fn part_two(input: &str) -> Option<i64> {
    let ops = parse(input, 2);
    let mut seen = HashSet::from([0i64]);
    let mut stack = vec![0i64];

    while let Some(x) = stack.pop() {
        for op in &ops {
            let y = op(x);
            let y = if y < 10000 { y } else { x };
            if seen.insert(y) {
                stack.push(y);
            }
        }
    }

    seen.iter().sum::<i64>().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
