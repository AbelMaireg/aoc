advent_of_code::solution!(21);

const SHOP: &str = "Weapons:    Cost  Damage  Armor
Dagger        8 4 0
Shortsword   10 5 0
Warhammer    25 6 0
Longsword    40 7 0
Greataxe     74 8 0
Null          0 0 0-Armor:      Cost  Damage  Armor
Leather      13 0 1
Chainmail    31 0 2
Splintmail   53 0 3
Bandedmail   75 0 4
Platemail   102 0 5
Null          0 0 0-Rings:      Cost  Damage  Armor
Damage +1    25 1 0
Damage +2    50 2 0
Damage +3   100 3 0
Defense +1   20 0 1
Defense +2   40 0 2
Defense +3   80 0 3
Null 0        0 0 0";

#[derive(Clone, Copy, Debug)]
struct Weapon {
    cost: i64,
    damage: i64,
}

#[derive(Clone, Copy, Debug)]
struct Armor {
    cost: i64,
    defense: i64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Ring {
    cost: i64,
    damage: i64,
    defense: i64,
}

#[derive(Clone, Debug)]
struct Player {
    hitpoints: i64,
    weapon: Weapon,
    armor: Armor,
    rings: Vec<Ring>,
}

impl Player {
    fn attack(&self, opponent: &mut Self) {
        opponent.hitpoints += opponent.armor.defense
            + opponent.rings.iter().map(|r| r.defense).sum::<i64>()
            - self.weapon.damage
            - self.rings.iter().map(|r| r.damage).sum::<i64>();
    }

    fn attack_point(&self) -> i64 {
        self.weapon.damage + self.rings.iter().map(|r| r.damage).sum::<i64>()
    }

    fn defense_point(&self) -> i64 {
        self.armor.defense + self.rings.iter().map(|r| r.defense).sum::<i64>()
    }
}

fn parse_shop(input: &str) -> (Vec<Weapon>, Vec<Armor>, Vec<Ring>) {
    let mut sec = input.split("-");
    let weapons = sec
        .next()
        .unwrap()
        .lines()
        .skip(1)
        .map(|w| {
            let mut i = w.split_whitespace().skip(1);
            // println!("- {:?}", i.next());
            Weapon {
                cost: i.next().unwrap().parse::<i64>().unwrap(),
                damage: i.next().unwrap().parse::<i64>().unwrap(),
            }
        })
        .collect::<Vec<Weapon>>();

    let armors = sec
        .next()
        .unwrap()
        .lines()
        .skip(1)
        .map(|w| {
            let mut i = w
                .split_whitespace()
                .skip(1)
                .step_by(2)
                .filter(|l| !l.is_empty());
            Armor {
                cost: i.next().unwrap().parse::<i64>().unwrap(),
                defense: i.next().unwrap().parse::<i64>().unwrap(),
            }
        })
        .collect::<Vec<Armor>>();

    let rings = sec
        .next()
        .unwrap()
        .lines()
        .skip(1)
        .map(|w| {
            let mut i = w.split_whitespace().skip(2).filter(|l| !l.is_empty());
            Ring {
                cost: i.next().unwrap().parse::<i64>().unwrap(),
                damage: i.next().unwrap().parse::<i64>().unwrap(),
                defense: i.next().unwrap().parse::<i64>().unwrap(),
            }
        })
        .collect::<Vec<Ring>>();

    (weapons, armors, rings)
}

pub fn part_one(_input: &str) -> Option<i64> {
    let shop = parse_shop(SHOP);
    let boss = Player {
        hitpoints: 104,
        weapon: Weapon { cost: 0, damage: 8 },
        armor: Armor {
            cost: 0,
            defense: 1,
        },
        rings: vec![],
    };

    let mut min_cost = i64::MAX;

    for weapon in shop.0.iter() {
        for armor in shop.1.iter() {
            for ring1 in shop.2.iter() {
                for ring2 in shop.2.iter() {
                    let mut henry = Player {
                        hitpoints: 100,
                        weapon: weapon.clone(),
                        armor: armor.clone(),
                        rings: vec![ring1.clone(), ring2.clone()],
                    };

                    let mut boss = boss.clone();

                    if henry.attack_point() <= boss.defense_point()
                        && henry.defense_point() >= boss.attack_point()
                    {
                        continue;
                    }

                    let cost = weapon.cost + armor.cost + ring1.cost + ring2.cost;

                    while henry.hitpoints > 0 && boss.hitpoints > 0 {
                        henry.attack(&mut boss);
                        boss.attack(&mut henry);
                    }

                    if boss.hitpoints <= 0 && cost < min_cost {
                        min_cost = cost;
                    }
                }
            }
        }
    }

    min_cost.into()
}

pub fn part_two(_input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(78));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }

    #[test]
    fn test_match() {
        let mut henry = Player {
            hitpoints: 8,
            weapon: Weapon { cost: 0, damage: 5 },
            armor: Armor {
                cost: 0,
                defense: 5,
            },
            rings: vec![],
        };

        let mut boss = Player {
            hitpoints: 12,
            weapon: Weapon { cost: 0, damage: 7 },
            armor: Armor {
                cost: 0,
                defense: 2,
            },
            rings: vec![],
        };

        henry.attack(&mut boss);
        boss.attack(&mut henry);
        henry.attack(&mut boss);
        boss.attack(&mut henry);
        henry.attack(&mut boss);
        boss.attack(&mut henry);
        henry.attack(&mut boss);

        assert_eq!(henry.hitpoints, 2);
        assert_eq!(boss.hitpoints, 0);
    }
}
