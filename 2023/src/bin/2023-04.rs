advent_of_code::solution!(4);

// Every number is < 100 and right-aligned in a 3-byte slot (" 41", "  4"),
// so the layout is fixed: find the column offsets once from the first line,
// decode each slot as (tens & 0xF) * 10 + (ones & 0xF) (' ' & 0xF == 0),
// and intersect the two sides as u128 bitsets.
fn matches(input: &str) -> impl Iterator<Item = u32> + '_ {
    let bytes = input.as_bytes();
    let width = bytes.iter().position(|&b| b == b'\n').unwrap_or(bytes.len());
    let colon = bytes.iter().position(|&b| b == b':').unwrap();
    let bar = bytes.iter().position(|&b| b == b'|').unwrap();

    let mask = |line: &[u8], from: usize, to: usize| {
        (from..to).step_by(3).fold(0u128, |acc, i| {
            acc | 1 << ((line[i + 2] & 0xF) * 10 + (line[i + 3] & 0xF))
        })
    };

    bytes.chunks(width + 1).map(move |line| {
        let winning = mask(line, colon, bar - 2);
        let have = mask(line, bar, width - 3);
        (winning & have).count_ones()
    })
}

pub fn part_one(input: &str) -> Option<u32> {
    matches(input).map(|n| (1 << n) >> 1).sum::<u32>().into()
}

pub fn part_two(input: &str) -> Option<u32> {
    let mut copies = [1u32; 256];
    let mut total = 0;

    for (idx, n) in matches(input).enumerate() {
        let c = copies[idx];
        total += c;
        for slot in &mut copies[idx + 1..=idx + n as usize] {
            *slot += c;
        }
    }

    total.into()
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
