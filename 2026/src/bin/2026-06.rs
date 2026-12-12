use std::collections::{HashMap, VecDeque};

advent_of_code::solution!(6);

fn parse(input: &str) -> HashMap<u16, Vec<u16>> {
    let mut manual: HashMap<u16, Vec<u16>> = HashMap::new();

    input.lines().for_each(|line| {
        let lit = line
            .split(['-', ','])
            .map(|i| i.parse::<u16>().unwrap())
            .collect::<Vec<_>>(); // light iter

        manual
            .entry(lit[0])
            .and_modify(|v| {
                lit.iter().skip(1).for_each(|&i| v.push(i));
            })
            .or_insert(lit[1..].to_vec());

        lit.iter().skip(1).for_each(|&i| {
            manual
                .entry(i)
                .and_modify(|v| {
                    v.push(lit[0]);
                })
                .or_insert(vec![lit[0]]);
        });
    });

    manual
}

fn bfs(manual: &HashMap<u16, Vec<u16>>, start: u16) -> HashMap<u16, u32> {
    let mut dist = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);

    while let Some(light) = queue.pop_front() {
        let d = dist[&light];
        for &next in &manual[&light] {
            dist.entry(next).or_insert_with(|| {
                queue.push_back(next);
                d + 1
            });
        }
    }

    dist
}

pub fn part_one(input: &str) -> Option<u16> {
    let manual = parse(input);

    // corners are the only lights with exactly two neighbours
    let dists = manual
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(&k, _)| bfs(&manual, k))
        .collect::<Vec<_>>();

    // the middle light is the only one equidistant from all four corners
    manual
        .keys()
        .find(|k| dists.iter().skip(1).all(|d| d[k] == dists[0][k]))
        .unwrap()
        .to_owned()
        .into()
}

/// Places `target` on the plane, given where lights 1, 2 and 3 must sit.
fn locate(input: &str, anchors: [(i32, i32); 3], target: u16) -> (i32, i32) {
    let manual = parse(input);

    // grid position (row, col) of every light, measured from two adjacent corners
    let a = *manual.iter().find(|(_, v)| v.len() == 2).unwrap().0;
    let da = bfs(&manual, a);
    let n1 = *da.values().max().unwrap() / 2; // side length - 1
    let b = *manual
        .iter()
        .find(|&(k, v)| v.len() == 2 && da[k] == n1)
        .unwrap()
        .0;
    let db = bfs(&manual, b);
    let pos = |v: u16| {
        let (x, y) = (da[&v] as i32, db[&v] as i32);
        let n1 = n1 as i32;
        ((x + y - n1) / 2, (x - y + n1) / 2)
    };

    let g1 = pos(1);
    let delta = |v: u16| {
        let g = pos(v);
        (g.0 - g1.0, g.1 - g1.1)
    };

    // the 8 flips/rotations of the grid: swap axes or not, then negate either axis
    let orient = |(dr, dc): (i32, i32), swap: bool, sx: i32, sy: i32| {
        let (u, v) = if swap { (dc, dr) } else { (dr, dc) };
        (sx * u, sy * v)
    };
    let place = |d: (i32, i32)| (anchors[0].0 + d.0, anchors[0].1 + d.1);

    for swap in [false, true] {
        for sx in [1, -1] {
            for sy in [1, -1] {
                let fits = [(2, anchors[1]), (3, anchors[2])]
                    .iter()
                    .all(|&(v, want)| place(orient(delta(v), swap, sx, sy)) == want);
                if fits {
                    return place(orient(delta(target), swap, sx, sy));
                }
            }
        }
    }

    unreachable!("no orientation lines up lights 1, 2 and 3")
}

pub fn part_two(input: &str) -> Option<String> {
    let (x, y) = locate(input, [(47, 30), (29, 59), (56, 35)], 2026);
    Some(format!("{x},{y}"))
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
        let input = advent_of_code::template::read_file("examples", DAY);
        let result = locate(&input, [(11, 20), (10, 22), (12, 20)], 7);
        assert_eq!(result, (12, 22));
    }
}
