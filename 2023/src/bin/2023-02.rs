advent_of_code::solution!(2);

#[derive(Debug, Default)]
struct Game {
    draws: Vec<Vec<[u32; 3]>>, // [red, green, blue][]
}

impl Game {
    fn from_str(input: &str) -> Self {
        let draws = input
            .lines()
            .map(|line| {
                line.split([':', ';'])
                    .skip(1)
                    .map(|draw| {
                        let mut colors = [0u32; 3];
                        for c in draw.split(',') {
                            let (count, color) = c.trim().split_once(' ').unwrap();
                            let count = count.parse().unwrap();
                            match color {
                                "red" => colors[0] = count,
                                "green" => colors[1] = count,
                                "blue" => colors[2] = count,
                                _ => unreachable!(),
                            }
                        }
                        colors
                    })
                    .collect()
            })
            .collect::<Vec<Vec<[u32; 3]>>>();

        Self { draws }
    }

    /// config: [red, green, blue]
    fn possible_for(&self, config: [u32; 3]) -> u32 {
        self.draws
            .iter()
            .enumerate()
            .filter_map(|(idx, game)| {
                if game
                    .iter()
                    .all(|draws| config.iter().zip(draws).all(|(c, b)| c >= b))
                {
                    Some(idx as u32 + 1)
                } else {
                    None
                }
            })
            .sum()
    }

    fn power_sum(&self) -> u32 {
        self.draws
            .iter()
            .map(|game| {
                let mut maxs = [0, 0, 0];
                game.iter().for_each(|draw| {
                    maxs[0] = maxs[0].max(draw[0]);
                    maxs[1] = maxs[1].max(draw[1]);
                    maxs[2] = maxs[2].max(draw[2]);
                });
                maxs.iter().product::<u32>()
            })
            .sum::<u32>()
    }
}

pub fn part_one(input: &str) -> Option<u32> {
    let game = Game::from_str(input);
    game.possible_for([12, 13, 14]).into()
}

pub fn part_two(input: &str) -> Option<u32> {
    let game = Game::from_str(input);
    game.power_sum().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(8));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(2286));
    }
}
