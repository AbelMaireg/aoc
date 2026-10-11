advent_of_code::solution!(9);
use std::collections::HashMap;

fn shortest_route_dp(input: &str, find_longest: bool) -> i64 {
    let mut dist: HashMap<(String, String), i64> = HashMap::new();
    let mut loc_set: Vec<String> = Vec::new();

    for line in input.trim().lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        let a = parts[0].to_string();
        let b = parts[2].to_string();
        let d: i64 = parts[4].parse().unwrap();

        if !loc_set.contains(&a) {
            loc_set.push(a.clone());
        }
        if !loc_set.contains(&b) {
            loc_set.push(b.clone());
        }

        dist.insert((a.clone(), b.clone()), d);
        dist.insert((b, a), d);
    }

    let n = loc_set.len();
    let full_mask = (1 << n) - 1;
    let worst = if find_longest { i64::MIN } else { i64::MAX };
    let mut dp = vec![vec![worst; n]; 1 << n];

    for i in 0..n {
        dp[1 << i][i] = 0;
    }

    for mask in 1..=full_mask {
        for last in 0..n {
            if mask & (1 << last) == 0 {
                continue;
            }
            let cost = dp[mask][last];
            if cost == worst {
                continue;
            }

            for next in 0..n {
                if mask & (1 << next) != 0 {
                    continue;
                }
                let d = match dist.get(&(loc_set[last].clone(), loc_set[next].clone())) {
                    Some(&d) => d,
                    None => continue,
                };

                let new_mask = mask | (1 << next);
                let candidate = cost + d;
                let current = dp[new_mask][next];
                let kept = if find_longest {
                    candidate > current
                } else {
                    candidate < current
                };

                if kept {
                    dp[new_mask][next] = candidate;
                }
            }
        }
    }

    let answer = if find_longest {
        *dp[full_mask].iter().max().unwrap()
    } else {
        *dp[full_mask].iter().min().unwrap()
    };

    answer
}

pub fn part_one(input: &str) -> Option<i64> {
    shortest_route_dp(input, false).into()
}

pub fn part_two(input: &str) -> Option<i64> {
    shortest_route_dp(input, true).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(605));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
