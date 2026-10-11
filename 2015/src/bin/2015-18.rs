advent_of_code::solution!(18);

const OFFSETS: [(i32, i32); 8] = [
    (1, 1),
    (1, 0),
    (1, -1),
    (0, 1),
    (0, -1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    On,
    Off,
}

impl State {
    fn from_char(c: char) -> Self {
        match c {
            '#' => State::On,
            '.' => State::Off,
            _ => unreachable!(),
        }
    }
}

#[derive(Debug, Clone)]
struct Hood {
    grid: Vec<Vec<State>>,
}

impl Hood {
    fn new(input: &str) -> Self {
        let grid = input
            .lines()
            .map(|line| line.chars().map(State::from_char).collect())
            .collect::<Vec<Vec<State>>>();

        Hood { grid }
    }

    fn solve(&mut self, steps: i32, stuck_corners: bool) {
        use State::*;
        let height = self.grid.len() as i32;
        let width = self.grid[0].len() as i32;

        for _ in 0..steps {
            if stuck_corners {
                self.grid[0][0] = On;
                self.grid[height as usize - 1][width as usize - 1] = On;
                self.grid[0][width as usize - 1] = On;
                self.grid[height as usize - 1][0] = On;
            }

            let current = self.clone();
            for (y, row) in current.grid.iter().enumerate() {
                for (x, state) in row.iter().enumerate() {
                    let mut count = 0;

                    for (dx, dy) in OFFSETS {
                        let nx = x as i32 + dx;
                        let ny = y as i32 + dy;

                        if nx < 0 || nx >= width || ny < 0 || ny >= height {
                            continue;
                        }

                        if On == current.grid[ny as usize][nx as usize] {
                            count += 1;
                        }
                    }

                    self.grid[y][x] = match state {
                        On => {
                            if count == 2 || count == 3 {
                                On
                            } else {
                                Off
                            }
                        }
                        Off => {
                            if count == 3 {
                                On
                            } else {
                                Off
                            }
                        }
                    }
                }
            }
        }

        if stuck_corners {
            self.grid[0][0] = On;
            self.grid[height as usize - 1][width as usize - 1] = On;
            self.grid[0][width as usize - 1] = On;
            self.grid[height as usize - 1][0] = On;
        }
    }

    fn on_count(&self) -> u32 {
        self.grid
            .iter()
            .flatten()
            .filter(|&&l| l == State::On)
            .count() as u32
    }
}

pub fn part_one(input: &str) -> Option<u32> {
    let mut puzzle = Hood::new(input);
    if puzzle.grid.len() < 18 {
        puzzle.solve(4, false);
    } else {
        puzzle.solve(100, false);
    }
    puzzle.on_count().into()
}

pub fn part_two(input: &str) -> Option<u32> {
    let mut puzzle = Hood::new(input);
    if puzzle.grid.len() < 18 {
        puzzle.solve(5, true);
    } else {
        puzzle.solve(100, true);
    }
    puzzle.on_count().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(17));
    }
}
