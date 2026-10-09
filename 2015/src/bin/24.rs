use advent_of_code::utils::countings::Combinations;

advent_of_code::solution!(24);

type Weight = u64;

fn parse(input: &str) -> Vec<Weight> {
    input.lines().map(|l| l.trim().parse().unwrap()).collect()
}

/// A pile of packages that must be split into `groups` equally heavy groups.
struct Load {
    weights: Vec<Weight>,
    groups: usize,
}

impl Load {
    fn new(mut weights: Vec<Weight>, groups: usize) -> Self {
        // heavy first makes the subset search below prune sooner
        weights.sort_unstable_by(|a, b| b.cmp(a));
        Load { weights, groups }
    }

    /// Weight every group has to carry, if the load divides evenly.
    fn target(&self) -> Option<Weight> {
        let total: Weight = self.weights.iter().sum();
        (total % self.groups as Weight == 0).then(|| total / self.groups as Weight)
    }

    /// Quantum entanglement of the ideal front group: fewest packages first,
    /// ties broken by the smallest product, and the rest must still be
    /// splittable into the remaining groups.
    fn ideal_quantum_entanglement(&self) -> Option<Weight> {
        let target = self.target()?;

        (1..=self.weights.len()).find_map(|size| {
            Combinations::new(&self.weights, size)
                .filter(|group| group.iter().copied().sum::<Weight>() == target)
                .filter(|group| {
                    let rest = without(&self.weights, group);
                    can_split(&rest, self.groups - 1, target)
                })
                .map(|group| quantum_entanglement(&group))
                .min()
        })
    }
}

fn quantum_entanglement(group: &[&Weight]) -> Weight {
    group.iter().copied().product()
}

/// `weights` minus one occurrence of every weight in `group`.
fn without(weights: &[Weight], group: &[&Weight]) -> Vec<Weight> {
    let mut rest = weights.to_vec();
    for &&w in group {
        let pos = rest.iter().position(|&r| r == w).unwrap();
        rest.remove(pos);
    }
    rest
}

/// Can `weights` be divided into `groups` groups that each weigh `target`?
fn can_split(weights: &[Weight], groups: usize, target: Weight) -> bool {
    if groups <= 1 {
        return weights.iter().sum::<Weight>() == target * groups as Weight;
    }
    let Some((&first, tail)) = weights.split_first() else {
        return false;
    };

    // Any valid split puts `first` in some group, so only groups containing
    // it need to be tried.
    let mut chosen = Vec::new();
    subsets_summing_to(
        tail,
        target - first.min(target),
        &mut chosen,
        &mut |picked| {
            first <= target && {
                let rest: Vec<Weight> = tail
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| !picked.contains(i))
                    .map(|(_, &w)| w)
                    .collect();
                can_split(&rest, groups - 1, target)
            }
        },
    )
}

/// Depth-first walk over index subsets of `weights` adding up to `remaining`.
/// Stops and returns `true` as soon as `visit` accepts one.
fn subsets_summing_to(
    weights: &[Weight],
    remaining: Weight,
    chosen: &mut Vec<usize>,
    visit: &mut impl FnMut(&[usize]) -> bool,
) -> bool {
    if remaining == 0 {
        return visit(chosen);
    }
    let start = chosen.last().map_or(0, |&i| i + 1);
    for i in start..weights.len() {
        if weights[i] > remaining {
            continue;
        }
        chosen.push(i);
        let found = subsets_summing_to(weights, remaining - weights[i], chosen, visit);
        chosen.pop();
        if found {
            return true;
        }
    }
    false
}

pub fn part_one(input: &str) -> Option<u64> {
    Load::new(parse(input), 3).ideal_quantum_entanglement()
}

pub fn part_two(input: &str) -> Option<u64> {
    Load::new(parse(input), 4).ideal_quantum_entanglement()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(99));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
