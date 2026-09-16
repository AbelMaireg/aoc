advent_of_code::solution!(22);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct GameState {
    player_hp: i32,
    mana: i32,
    boss_hp: i32,
    boss_damage: i32,
    shield_timer: i32,
    poison_timer: i32,
    recharge_timer: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Spell {
    MagicMissile,
    Drain,
    Shield,
    Poison,
    Recharge,
}

impl Spell {
    fn cost(self) -> i32 {
        match self {
            Spell::MagicMissile => 53,
            Spell::Drain => 73,
            Spell::Shield => 113,
            Spell::Poison => 173,
            Spell::Recharge => 229,
        }
    }
}

impl GameState {
    fn armor(&self) -> i32 {
        if self.shield_timer > 0 { 7 } else { 0 }
    }

    fn tick_effects(&mut self) {
        if self.poison_timer > 0 {
            self.boss_hp -= 3;
            self.poison_timer -= 1;
        }
        if self.recharge_timer > 0 {
            self.mana += 101;
            self.recharge_timer -= 1;
        }
        if self.shield_timer > 0 {
            self.shield_timer -= 1;
        }
    }

    fn can_cast(&self, spell: Spell) -> bool {
        let already_active = match spell {
            Spell::Shield => self.shield_timer > 0,
            Spell::Poison => self.poison_timer > 0,
            Spell::Recharge => self.recharge_timer > 0,
            Spell::MagicMissile | Spell::Drain => false,
        };
        self.mana >= spell.cost() && !already_active
    }

    fn cast(&mut self, spell: Spell) {
        self.mana -= spell.cost();
        match spell {
            Spell::MagicMissile => self.boss_hp -= 4,
            Spell::Drain => {
                self.boss_hp -= 2;
                self.player_hp += 2;
            }
            Spell::Shield => self.shield_timer = 6,
            Spell::Poison => self.poison_timer = 6,
            Spell::Recharge => self.recharge_timer = 5,
        }
    }

    fn boss_attack(&mut self) {
        let damage = (self.boss_damage - self.armor()).max(1);
        self.player_hp -= damage;
    }

    fn player_dead(&self) -> bool {
        self.player_hp <= 0
    }

    fn boss_dead(&self) -> bool {
        self.boss_hp <= 0
    }
}

fn parse_boss(input: &str) -> (i32, i32) {
    let mut stats = input
        .lines()
        .map(|line| line.split(": ").nth(1).unwrap().parse::<i32>().unwrap());

    (stats.next().unwrap(), stats.next().unwrap())
}

const ALL_SPELLS: [Spell; 5] = [
    Spell::MagicMissile,
    Spell::Drain,
    Spell::Shield,
    Spell::Poison,
    Spell::Recharge,
];

// Depth-first search over player turns, pruned by the best total mana spend
// found so far. Each recursive call plays exactly one full round (player
// casts, then the boss attacks) and only recurses on branches that still
// beat `best`.
fn search(mut state: GameState, mana_spent: i32, hard_mode: bool, best: &mut i32) {
    if hard_mode {
        state.player_hp -= 1;
        if state.player_dead() {
            return;
        }
    }

    state.tick_effects();
    if state.boss_dead() {
        *best = mana_spent.min(*best);
        return;
    }

    for spell in ALL_SPELLS {
        if !state.can_cast(spell) {
            continue;
        }

        let spent = mana_spent + spell.cost();
        if spent >= *best {
            continue;
        }

        let mut next = state;
        next.cast(spell);
        if next.boss_dead() {
            *best = spent;
            continue;
        }

        next.tick_effects();
        if next.boss_dead() {
            *best = spent;
            continue;
        }

        next.boss_attack();
        if next.player_dead() {
            continue;
        }

        search(next, spent, hard_mode, best);
    }
}

fn min_mana_to_win(input: &str, hard_mode: bool) -> u64 {
    let (boss_hp, boss_damage) = parse_boss(input);
    let start = GameState {
        player_hp: 50,
        mana: 500,
        boss_hp,
        boss_damage,
        shield_timer: 0,
        poison_timer: 0,
        recharge_timer: 0,
    };

    let mut best = i32::MAX;
    search(start, 0, hard_mode, &mut best);
    best as u64
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(min_mana_to_win(input, false))
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(min_mana_to_win(input, true))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
