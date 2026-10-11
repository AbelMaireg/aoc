advent_of_code::solution!(15);

struct Ingredient {
    capacity: i64,
    durability: i64,
    flavor: i64,
    texture: i64,
    calories: i64,
}

impl Ingredient {
    fn parse(input: &str) -> Vec<Self> {
        input
            .lines()
            .map(|line| {
                let n = line
                    .split(|c: char| !c.is_ascii_digit() && c != '-')
                    .filter(|s| !s.is_empty())
                    .map(|s| s.parse().unwrap())
                    .collect::<Vec<i64>>();

                Self {
                    capacity: n[0],
                    durability: n[1],
                    flavor: n[2],
                    texture: n[3],
                    calories: n[4],
                }
            })
            .collect()
    }
}

const TOTAL: i64 = 100;
const CALORIE_TARGET: i64 = 500;

/// Iterate over every way to split `remaining` teaspoons across `count` ingredients,
/// scoring each combination and keeping the best.
fn best(
    ingredients: &[Ingredient],
    idx: usize,
    remaining: i64,
    amounts: &mut Vec<i64>,
    calorie_limit: Option<i64>,
) -> i64 {
    if idx == ingredients.len() - 1 {
        amounts.push(remaining);
        let score = score(ingredients, amounts, calorie_limit);
        amounts.pop();
        return score;
    }

    let mut top = 0;
    for take in 0..=remaining {
        amounts.push(take);
        top = top.max(best(
            ingredients,
            idx + 1,
            remaining - take,
            amounts,
            calorie_limit,
        ));
        amounts.pop();
    }
    top
}

fn score(ingredients: &[Ingredient], amounts: &[i64], calorie_limit: Option<i64>) -> i64 {
    let sum = |f: fn(&Ingredient) -> i64| {
        ingredients
            .iter()
            .zip(amounts)
            .map(|(ing, &amt)| f(ing) * amt)
            .sum::<i64>()
            .max(0)
    };

    if let Some(target) = calorie_limit {
        if sum(|i| i.calories) != target {
            return 0;
        }
    }

    sum(|i| i.capacity) * sum(|i| i.durability) * sum(|i| i.flavor) * sum(|i| i.texture)
}

pub fn part_one(input: &str) -> Option<u64> {
    let ingredients = Ingredient::parse(input);
    let mut amounts = Vec::with_capacity(ingredients.len());
    Some(best(&ingredients, 0, TOTAL, &mut amounts, None) as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let ingredients = Ingredient::parse(input);
    let mut amounts = Vec::with_capacity(ingredients.len());
    Some(best(&ingredients, 0, TOTAL, &mut amounts, Some(CALORIE_TARGET)) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(62842880));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(57600000));
    }
}
