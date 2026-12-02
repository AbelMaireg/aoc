use std::collections::VecDeque;
advent_of_code::solution!(2);

fn path_builder() -> Vec<Vec<u32>> {
    let mut paths: Vec<Vec<u32>> = vec![vec![0; 6]; 6];
    let mut queue: VecDeque<u32> = VecDeque::from([6, 1, 2, 3, 4, 5]);

    for path in paths.iter_mut() {
        *path = queue.clone().into();
        let temp = queue.pop_back();
        queue.push_front(temp.unwrap());
    }

    paths
}

pub fn part_one(program: &str) -> Option<u32> {
    let converted = program
        .trim()
        .chars()
        .map(|c| match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => unreachable!(),
        })
        .collect::<Vec<_>>();

    let paths = path_builder();
    let mut distance = paths[0][converted[0]];

    let mut iter = converted.windows(2).take(program.len() - 1);
    while let Some([a, b]) = iter.next() {
        distance += paths[*a][*b];
    }

    distance.into()
}

pub fn part_two(program: &str) -> Option<u32> {
    let mut counts = vec![0; 6];
    let path = path_builder();
    let mut distance = 0;

    program.trim().chars().for_each(|i| match i {
        'r' => counts[0] += 1,
        'o' => counts[1] += 1,
        'y' => counts[2] += 1,
        'g' => counts[3] += 1,
        'b' => counts[4] += 1,
        'v' => counts[5] += 1,
        _ => unreachable!(),
    });

    let sorted: Vec<usize> = vec![0, 5, 4, 3, 2, 1];

    let mut position = 0;
    for &color in sorted.iter().filter(|&&c| counts[c] > 0) {
        distance += path[position][color] + 6 * (counts[color] - 1);
        position = color;
    }

    distance.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one("obbvb"), Some(16));
        assert_eq!(part_one("roygbv"), Some(11));
        assert_eq!(part_one("vbgyor"), Some(30));
        assert_eq!(part_one("vvvvvv"), Some(35));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two("rybryb"), Some(32));
        assert_eq!(part_two("vrvbvg"), Some(33));
        assert_eq!(part_two("groovyyoyo"), Some(55));
        assert_eq!(part_two("roygbvroygbvroygbv"), Some(103));
    }
}
