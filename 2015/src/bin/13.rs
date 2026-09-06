advent_of_code::solution!(13);
use std::collections::HashMap;

fn optimal_happiness(input: &str, add_self: bool) -> i64 {
    // Directed happiness: person -> (neighbor -> delta)
    let mut happy: HashMap<(String, String), i64> = HashMap::new();
    let mut people: Vec<String> = Vec::new();

    for line in input.trim().lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        let a = parts[0].to_string();
        let sign = if parts[2] == "gain" { 1 } else { -1 };
        let amount: i64 = parts[3].parse().unwrap();
        let b = parts[10].trim_end_matches('.').to_string();

        if !people.contains(&a) {
            people.push(a.clone());
        }
        happy.insert((a, b), sign * amount);
    }

    if add_self {
        let me = "__me__".to_string();
        for p in people.clone() {
            happy.insert((me.clone(), p.clone()), 0);
            happy.insert((p, me.clone()), 0);
        }
        people.push(me);
    }

    let n = people.len();

    // Symmetric combined weight for seating two people side by side.
    let mut w = vec![vec![0i64; n]; n];
    for i in 0..n {
        for j in 0..n {
            if i == j {
                continue;
            }
            let ij = happy.get(&(people[i].clone(), people[j].clone())).copied().unwrap_or(0);
            let ji = happy.get(&(people[j].clone(), people[i].clone())).copied().unwrap_or(0);
            w[i][j] = ij + ji;
        }
    }

    // Held-Karp over a CYCLE: fix start at node 0.
    let full_mask = (1usize << n) - 1;
    let worst = i64::MIN;
    let mut dp = vec![vec![worst; n]; 1 << n];
    dp[1][0] = 0;

    for mask in 1..=full_mask {
        if mask & 1 == 0 {
            continue; // start must always be seated
        }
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
                let candidate = cost + w[last][next];
                let slot = &mut dp[mask | (1 << next)][next];
                if candidate > *slot {
                    *slot = candidate;
                }
            }
        }
    }

    // Close the loop back to the fixed start.
    (0..n)
        .filter(|&last| dp[full_mask][last] != worst)
        .map(|last| dp[full_mask][last] + w[last][0])
        .max()
        .unwrap()
}

pub fn part_one(input: &str) -> Option<i64> {
    optimal_happiness(input, false).into()
}

pub fn part_two(input: &str) -> Option<i64> {
    optimal_happiness(input, true).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(330));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(286));
    }
}
