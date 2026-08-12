advent_of_code::solution!(12);

#[allow(dead_code)]
#[derive(Debug)]
struct Shape {
    points: [[bool; 3]; 3],
}

#[allow(dead_code)]
impl Shape {
    fn new(points: [[bool; 3]; 3]) -> Self {
        Shape { points }
    }
}

#[allow(dead_code)]
#[derive(Debug)]
struct Board {
    x: u64,
    y: u64,
    presents: Vec<u64>,
}

#[allow(dead_code)]
fn parse_input(input: &str) -> (Vec<Shape>, Vec<Board>) {
    let shapes = input
        .split("\n\n")
        .take(5)
        .map(|i| {
            let shape = i
                .lines()
                .skip(1)
                .map(|line| {
                    let bytes = line.as_bytes();
                    let mut row = [false; 3];
                    for (j, &b) in bytes.iter().enumerate().take(3) {
                        row[j] = b == b'#';
                    }
                    row
                })
                .collect::<Vec<[bool; 3]>>()
                .try_into()
                .unwrap();

            Shape::new(shape)
        })
        .collect::<Vec<Shape>>();

    let board = input
        .split("\n\n")
        .last()
        .unwrap()
        .lines()
        .map(|line| {
            line.split_once(':')
                .and_then(|(xy, p)| {
                    let (x_str, y_str) = xy.split_once('x')?;
                    let x: u64 = x_str.parse().ok()?;
                    let y: u64 = y_str.parse().ok()?;
                    let presents: Vec<u64> = p
                        .split_whitespace()
                        .filter_map(|s| s.parse().ok())
                        .collect();
                    Some(Board { x, y, presents })
                })
                .unwrap()
        })
        .collect::<Vec<Board>>();

    (shapes, board)
}

pub fn part_one(input: &str) -> Option<usize> {
    let (_, boards) = parse_input(input);

    boards
        .iter()
        .filter(|board| {
            let presents = board.presents.iter().sum::<u64>();
            println!("presents: {}", presents);
            let max_presents = board.x / 3 * (board.y / 3);
            println!("max_presents: {}", max_presents);
            presents <= max_presents
        })
        .count()
        .into()
}

pub fn part_two(_input: &str) -> Option<u64> {
    None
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

    #[test]
    fn test_parse_input() {}
}
