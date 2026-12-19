use std::collections::{BTreeMap, HashMap};

advent_of_code::solution!(7);

type Coord = (i32, i32);

enum Statement {
    At(String, Coord),
    From(String, String, Coord),
    Btw(String, String, String),
}

fn parse_point(input: &str) -> Coord {
    let (x, y) = input.split_once(',').unwrap();
    (x.parse().unwrap(), y.parse().unwrap())
}

fn parse(input: &str) -> Vec<Statement> {
    use Statement::*;
    input
        .lines()
        .map(|li| {
            let mut lit = li.split_whitespace();
            let a = lit.next().unwrap().to_string();
            lit.next();

            match lit.next() {
                Some("at") => {
                    let point = parse_point(lit.next().unwrap());
                    At(a, point)
                }
                Some("between") => {
                    let b = lit.next().unwrap().to_string();
                    lit.next();
                    let c = lit.next().unwrap().to_string();
                    Btw(a, b, c)
                }
                Some(point) => {
                    let vector = parse_point(point);
                    lit.next();
                    let b = lit.next().unwrap().to_string();
                    From(a, b, vector)
                }
                a => {
                    println!("unreachable: {a:?}");
                    unreachable!()
                }
            }
        })
        .collect()
}

const P: i64 = 1_000_000_007;

/// Modular inverse: x^(P-2) mod P.
fn inverse(x: i64) -> i64 {
    let (mut base, mut exp, mut res) = (x, P - 2, 1);
    while exp > 0 {
        if exp & 1 == 1 {
            res = res * base % P;
        }
        base = base * base % P;
        exp >>= 1;
    }
    res
}

/// Solves all statements as one linear system (mod P, to avoid fractions)
/// and returns the coordinates of `target`, if the statements determine it.
fn locate(input: &str, target: &str) -> Option<String> {
    use Statement::*;

    // target gets the highest id, so its final row contains no other unknown
    let mut ids: HashMap<String, usize> = HashMap::from([(target.to_string(), usize::MAX)]);
    let mut id = |name: String| {
        let next = ids.len();
        *ids.entry(name).or_insert(next)
    };

    // pivot -> (coefficients, x, y), scaled so the pivot's coefficient is 1
    let mut rows: HashMap<usize, (BTreeMap<usize, i64>, i64, i64)> = HashMap::new();

    for stat in parse(input) {
        let (terms, (x, y)) = match stat {
            // a = p
            At(a, p) => (vec![(id(a), 1)], p),
            // a - b = v
            From(a, b, v) => (vec![(id(a), 1), (id(b), -1)], v),
            // 2a - b - c = 0
            Btw(a, b, c) => (vec![(id(a), 2), (id(b), -1), (id(c), -1)], (0, 0)),
        };

        let mut row: BTreeMap<usize, i64> = BTreeMap::new();
        for (i, c) in terms {
            *row.entry(i).or_insert(0) += c;
        }
        let (mut x, mut y) = (x as i64, y as i64);

        while let Some((&pivot, &c)) = row.first_key_value() {
            let Some((other, ox, oy)) = rows.get(&pivot) else {
                // first row with this pivot: scale it and keep it
                let inv = inverse(c.rem_euclid(P));
                row.values_mut().for_each(|v| *v = *v * inv % P);
                rows.insert(pivot, (row, x * inv % P, y * inv % P));
                break;
            };

            // subtract c * other, which cancels the pivot
            for (&i, &o) in other {
                let e = row.entry(i).or_insert(0);
                *e = (*e - c * o) % P;
                if *e == 0 {
                    row.remove(&i);
                }
            }
            x = (x - c * ox) % P;
            y = (y - c * oy) % P;
        }
    }

    let (_, x, y) = rows.get(&usize::MAX)?;
    let signed = |v: i64| {
        let v = v.rem_euclid(P);
        if v > P / 2 { v - P } else { v }
    };
    Some(format!("{},{}", signed(*x), signed(*y)))
}

pub fn part_one(input: &str) -> Option<String> {
    locate(input, "SHOVEL")
}

pub fn part_two(input: &str) -> Option<String> {
    locate(input, "X")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("10185,13797".to_string()));
    }

    #[test]
    fn test_part_two() {
        // the example never mentions X
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }

    #[test]
    fn test_simultaneous() {
        // B, A and X each depend on one another, so no single line solves it
        let input = "D is at 10,20\nA is between B and X\nA is +1,+1 from B\nX is between A and D";
        assert_eq!(locate(input, "X"), Some("9,19".to_string()));
    }
}
