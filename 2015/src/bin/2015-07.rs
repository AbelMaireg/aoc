advent_of_code::solution!(7);

use std::collections::HashMap;

#[derive(Clone)]
enum Op {
    Value(u16),
    Wire(String),
    And(String, String),
    Or(String, String),
    LShift(String, u16),
    RShift(String, u16),
    Not(String),
}

fn parse(input: &str) -> HashMap<String, Op> {
    let mut circuit = HashMap::new();
    for line in input.lines() {
        let (src, target) = line.split_once(" -> ").unwrap();
        let op = if let Ok(n) = src.parse::<u16>() {
            Op::Value(n)
        } else if let Some(w) = src.strip_prefix("NOT ") {
            Op::Not(w.to_string())
        } else if let Some((a, b)) = src.split_once(" AND ") {
            Op::And(a.to_string(), b.to_string())
        } else if let Some((a, b)) = src.split_once(" OR ") {
            Op::Or(a.to_string(), b.to_string())
        } else if let Some((a, n)) = src.split_once(" LSHIFT ") {
            Op::LShift(a.to_string(), n.parse().unwrap())
        } else if let Some((a, n)) = src.split_once(" RSHIFT ") {
            Op::RShift(a.to_string(), n.parse().unwrap())
        } else {
            Op::Wire(src.to_string())
        };
        circuit.insert(target.to_string(), op);
    }
    circuit
}

fn eval(wire: &str, circuit: &HashMap<String, Op>, cache: &mut HashMap<String, u16>) -> u16 {
    if let Ok(n) = wire.parse::<u16>() {
        return n;
    }
    if let Some(&v) = cache.get(wire) {
        return v;
    }
    let result = match circuit[wire].clone() {
        Op::Value(n) => n,
        Op::Wire(w) => eval(&w, circuit, cache),
        Op::And(a, b) => eval(&a, circuit, cache) & eval(&b, circuit, cache),
        Op::Or(a, b) => eval(&a, circuit, cache) | eval(&b, circuit, cache),
        Op::LShift(a, n) => eval(&a, circuit, cache) << n,
        Op::RShift(a, n) => eval(&a, circuit, cache) >> n,
        Op::Not(a) => !eval(&a, circuit, cache),
    };
    cache.insert(wire.to_string(), result);
    result
}

pub fn part_one(input: &str) -> Option<u16> {
    let circuit = parse(input);
    let mut cache = HashMap::new();
    Some(eval("a", &circuit, &mut cache))
}

pub fn part_two(input: &str) -> Option<u16> {
    let mut circuit = parse(input);
    let mut cache = HashMap::new();
    let a = eval("a", &circuit, &mut cache);
    circuit.insert("b".to_string(), Op::Value(a));
    let mut cache = HashMap::new();
    Some(eval("a", &circuit, &mut cache))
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
