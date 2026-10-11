advent_of_code::solution!(14);

struct Reindeer {
    speed: u32,
    ft: u32, // fly time
    rt: u32, // rest time
}

impl Reindeer {
    fn new(speed: u32, ft: u32, rt: u32) -> Self {
        Self { speed, ft, rt }
    }

    fn parse(input: &str) -> Vec<Self> {
        input
            .lines()
            .map(|line| {
                let it = line.split_whitespace().collect::<Vec<&str>>();
                let speed = it[3].parse().unwrap();
                let ft = it[6].parse().unwrap();
                let rt = it[13].parse().unwrap();

                Self::new(speed, ft, rt)
            })
            .collect()
    }

    fn rate(&self) -> (u32, u32) {
        (self.speed * self.ft, self.ft + self.rt)
    }

    fn distance(&self, time: u32) -> u32 {
        let (rd, rt) = self.rate();

        let uq = time / rt; // full rounds
        let urem = time - uq * rt; // remeinders

        let d1 = uq * rd;
        let d2 = if urem >= self.ft {
            rd
        } else {
            urem * self.speed
        };
        d1 + d2
    }
}

const LIMIT: u32 = 2503;

pub fn part_one(input: &str) -> Option<u32> {
    Reindeer::parse(input)
        .iter()
        .map(|i| i.distance(LIMIT))
        .max()
}

pub fn part_two(input: &str) -> Option<u32> {
    let reindeers = Reindeer::parse(input);
    let mut points = vec![0u32; reindeers.len()];

    for at in 1..=LIMIT {
        let idx =
            reindeers
                .iter()
                .map(|i| i.distance(at))
                .enumerate()
                .fold(vec![], |mut acc, cur| {
                    if acc.is_empty() {
                        acc.push(cur);
                    } else if acc[0].1 < cur.1 {
                        acc.clear();
                        acc.push(cur);
                    } else if acc[0].1 == cur.1 {
                        acc.push(cur);
                    }

                    acc
                });

        idx.iter().for_each(|i| {
            points[i.0] += 1;
        })
    }

    (*points.iter().max().unwrap()).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(1120));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(689));
    }
}
