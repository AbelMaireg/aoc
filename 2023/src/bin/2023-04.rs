advent_of_code::solution!(4);

fn cards(input: &str) -> impl Iterator<Item = (impl Iterator<Item = u32>, Vec<u32>)> + '_ {
    input.lines().map(|line| {
        let mut it = line.split(&[':', '|'][..]);
        it.next();
        let winnings = it
            .next()
            .unwrap()
            .split_whitespace()
            .map(|i| i.parse::<u32>().unwrap());

        let matches = it
            .next()
            .unwrap()
            .split_whitespace()
            .map(|i| i.parse::<u32>().unwrap())
            .collect();

        (winnings, matches)
    })
}

pub fn part_one(input: &str) -> Option<u32> {
    cards(input)
        .map(|set| {
            let likes = set.0.filter(|i| set.1.contains(i)).count() as u32;
            if likes == 0 {
                return 0;
            }
            2u32.pow(likes.saturating_sub(1))
        })
        .sum::<u32>()
        .into()
}

pub fn part_two(input: &str) -> Option<u32> {
    let mut copies = vec![1; input.lines().count()];

    cards(input).enumerate().for_each(|(idx, set)| {
        let likes = set.0.filter(|i| set.1.contains(i)).count();
        for i in (idx + 1)..=(idx + likes) {
            if i < copies.len() {
                copies[i] += copies[idx];
            }
        }
    });

    copies.iter().sum::<u32>().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(13));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(30));
    }
}
