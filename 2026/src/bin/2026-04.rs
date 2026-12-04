advent_of_code::solution!(4);

pub fn part_one(input: &str) -> Option<usize> {
    let mut count = 0;

    for barcode in input.lines() {
        'pl: for pl in 1.. {
            let mut register = vec!['_'; pl];
            let idx = (0..pl).cycle();

            for (idx, ch) in idx.zip(barcode.chars()) {
                if register[idx] == ch {
                    continue;
                } else if register[idx] == '_' {
                    if ch != '?' {
                        register[idx] = ch;
                    }
                } else if ch == '?' {
                    continue;
                } else {
                    continue 'pl;
                }
            }

            count += pl;

            break;
        }
    }

    count.into()
}

pub fn part_two(input: &str) -> Option<usize> {
    let mut count = 0;

    'pl: for pl in 1.. {
        let barcode = input.lines().map(|l| l.chars()).flatten();
        let mut register = vec!['_'; pl];
        let idx = (0..pl).cycle();

        for (idx, ch) in idx.zip(barcode) {
            if register[idx] == ch {
                continue;
            } else if register[idx] == '_' {
                if ch != '?' {
                    register[idx] = ch;
                }
            } else if ch == '?' {
                continue;
            } else {
                continue 'pl;
            }
        }

        count += pl;

        break;
    }

    count.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(31));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }
}
