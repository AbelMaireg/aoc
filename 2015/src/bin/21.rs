advent_of_code::solution!(21);

const SHOP: &str = "Weapons:    Cost  Damage  Armor
Dagger        8 4 0
Shortsword   10 5 0
Warhammer    25 6 0
Longsword    40 7 0
Greataxe     74 8 0-Armor:      Cost  Damage  Armor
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

#[derive(Debug)]
struct Player {
    hitpoints: i64,
    weapon: Weapon,
    armor: Armor,
    rings: Vec<Ring>,
}

impl Player {
    #[cfg_attr(not(test), allow(dead_code))]
    fn attack(&self, opponent: &mut Self) {
        let damage = (self.attack_point() - opponent.defense_point()).max(1);
        opponent.hitpoints -= damage;
    }

    fn attack_point(&self) -> i64 {
        self.weapon.damage + self.rings.iter().map(|r| r.damage).sum::<i64>()
    }

    fn defense_point(&self) -> i64 {
        self.armor.defense + self.rings.iter().map(|r| r.defense).sum::<i64>()
    }
}

// A fight is fully determined by hitpoints/attack/defense, and each side always
// deals at least 1 damage, so the winner can be found by comparing kill-times
// instead of simulating the fight round by round.
fn rounds_to_kill(defender_hp: i64, damage_per_round: i64) -> i64 {
    (defender_hp + damage_per_round - 1) / damage_per_round
}

fn henry_wins(henry_hp: i64, henry_atk: i64, henry_def: i64, boss: &Player) -> bool {
    let damage_to_boss = (henry_atk - boss.defense_point()).max(1);
    let damage_to_henry = (boss.attack_point() - henry_def).max(1);

    rounds_to_kill(boss.hitpoints, damage_to_boss) <= rounds_to_kill(henry_hp, damage_to_henry)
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

fn parse_boss(input: &str) -> Player {
    let mut stats = input
        .lines()
        .map(|line| line.split(": ").nth(1).unwrap().parse::<i64>().unwrap());

    Player {
        hitpoints: stats.next().unwrap(),
        weapon: Weapon {
            cost: 0,
            damage: stats.next().unwrap(),
        },
        armor: Armor {
            cost: 0,
            defense: stats.next().unwrap(),
        },
        rings: vec![],
    }
}

pub fn part_one(input: &str) -> Option<i64> {
    let shop = parse_shop(SHOP);
    let boss = parse_boss(input);

    let mut min_cost = i64::MAX;

    for weapon in shop.0.iter() {
        for armor in shop.1.iter() {
            for ring1 in shop.2.iter() {
                for ring2 in shop.2.iter() {
                    if ring1 == ring2 && ring1.cost != 0 {
                        continue;
                    }

                    let henry_atk = weapon.damage + ring1.damage + ring2.damage;
                    let henry_def = armor.defense + ring1.defense + ring2.defense;
                    let cost = weapon.cost + armor.cost + ring1.cost + ring2.cost;

                    if henry_wins(100, henry_atk, henry_def, &boss) && cost < min_cost {
                        min_cost = cost;
                    }
                }
            }
        }
    }

    min_cost.into()
}

pub fn part_two(input: &str) -> Option<i64> {
    let shop = parse_shop(SHOP);
    let boss = parse_boss(input);

    let mut max_cost = i64::MIN;

    for weapon in shop.0.iter() {
        for armor in shop.1.iter() {
            for ring1 in shop.2.iter() {
                for ring2 in shop.2.iter() {
                    if ring1 == ring2 && ring1.cost != 0 {
                        continue;
                    }

                    let henry_atk = weapon.damage + ring1.damage + ring2.damage;
                    let henry_def = armor.defense + ring1.defense + ring2.defense;
                    let cost = weapon.cost + armor.cost + ring1.cost + ring2.cost;

                    if !henry_wins(100, henry_atk, henry_def, &boss) && cost > max_cost {
                        max_cost = cost;
                    }
                }
            }
        }
    }

    max_cost.into()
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
        assert_eq!(result, Some(148));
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
