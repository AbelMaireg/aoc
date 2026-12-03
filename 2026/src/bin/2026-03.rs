advent_of_code::solution!(3);

fn parse(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|line| line.chars().collect()).collect()
}

pub fn part_one(input: &str) -> Option<u32> {
    let grid = parse(input);
    let len = grid.len();
    let mut count = 0;

    for y in 0..(len - 1) {
        for x in 0..(len - 1) {
            if grid[y][x] == '#' {
                for l in 1..((len - x).min(len - y)) {
                    if grid[y][x + l] == '#' && grid[y + l][x] == '#' && grid[y + l][x + l] == '#' {
                        count += 1;
                    }
                }
            }
        }
    }

    count.into()
}

pub fn part_two(input: &str) -> Option<u64> {
    let grid = parse(input);
    let len = grid.len();
    let mut count = 0;
    let mut countx2 = 0;

    for y in 0..(len - 1) {
        for x in 0..(len - 1) {
            if grid[y][x] == '#' {
                for l in 1..((len - x).min(len - y)) {
                    if grid[y][x + l] == '#' && grid[y + l][x] == '#' && grid[y + l][x + l] == '#' {
                        count += 1;
                    }
                }
            }
        }
    }

    for y in 0..(len - 1) {
        for x in 0..(len - 1) {
            if grid[y][x] == '#' {
                for y2 in (y + 1)..(len) {
                    for x2 in (x + 1)..(len) {
                        if grid[y2][x2] == '#' {
                            let x = x as i32;
                            let y = y as i32;
                            let x2 = x2 as i32;
                            let y2 = y2 as i32;

                            let v = (y2 - y, x2 - x);
                            let u = (v.1, -1 * v.0);
                            let w = (-1 * v.1, v.0);

                            for (cy, cx) in [u, w] {
                                if y + cy > -1
                                    && y + cy < len as i32
                                    && x + cx > -1
                                    && x + cx < len as i32
                                    && y2 + cy > -1
                                    && y2 + cy < len as i32
                                    && x2 + cx > -1
                                    && x2 + cx < len as i32
                                    && grid[(y + cy) as usize][(x + cx) as usize] == '#'
                                    && grid[(y2 + cy) as usize][(x2 + cx) as usize] == '#'
                                {
                                    countx2 += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    (count + countx2 / 2).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(91));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(196));
    }
}
