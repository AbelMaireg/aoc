advent_of_code::solution!(23);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Register {
    A,
    B,
}

impl Register {
    fn parse(s: &str) -> Self {
        match s.trim_end_matches(',') {
            "a" => Register::A,
            "b" => Register::B,
            other => panic!("unknown register: {other}"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Instruction {
    Hlf(Register),
    Tpl(Register),
    Inc(Register),
    Jmp(i64),
    Jie(Register, i64),
    Jio(Register, i64),
}

impl Instruction {
    fn parse(line: &str) -> Self {
        let mut parts = line.split_whitespace();
        let op = parts.next().unwrap();

        match op {
            "hlf" => Instruction::Hlf(Register::parse(parts.next().unwrap())),
            "tpl" => Instruction::Tpl(Register::parse(parts.next().unwrap())),
            "inc" => Instruction::Inc(Register::parse(parts.next().unwrap())),
            "jmp" => Instruction::Jmp(parts.next().unwrap().parse().unwrap()),
            "jie" => Instruction::Jie(
                Register::parse(parts.next().unwrap()),
                parts.next().unwrap().parse().unwrap(),
            ),
            "jio" => Instruction::Jio(
                Register::parse(parts.next().unwrap()),
                parts.next().unwrap().parse().unwrap(),
            ),
            other => panic!("unknown instruction: {other}"),
        }
    }
}

fn parse(input: &str) -> Vec<Instruction> {
    input.lines().map(Instruction::parse).collect()
}

#[derive(Debug, Clone, Copy, Default)]
struct Computer {
    a: u64,
    b: u64,
    pc: i64,
}

impl Computer {
    fn get(&self, register: Register) -> u64 {
        match register {
            Register::A => self.a,
            Register::B => self.b,
        }
    }

    fn get_mut(&mut self, register: Register) -> &mut u64 {
        match register {
            Register::A => &mut self.a,
            Register::B => &mut self.b,
        }
    }

    /// Executes the instruction at the current `pc`, advancing it. Returns
    /// `false` once `pc` runs past either end of `program`.
    fn step(&mut self, program: &[Instruction]) -> bool {
        let Some(&instruction) = program.get(self.pc as usize) else {
            return false;
        };

        match instruction {
            Instruction::Hlf(r) => {
                *self.get_mut(r) /= 2;
                self.pc += 1;
            }
            Instruction::Tpl(r) => {
                *self.get_mut(r) *= 3;
                self.pc += 1;
            }
            Instruction::Inc(r) => {
                *self.get_mut(r) += 1;
                self.pc += 1;
            }
            Instruction::Jmp(offset) => self.pc += offset,
            Instruction::Jie(r, offset) => {
                self.pc += if self.get(r) % 2 == 0 { offset } else { 1 };
            }
            Instruction::Jio(r, offset) => {
                self.pc += if self.get(r) == 1 { offset } else { 1 };
            }
        }

        self.pc >= 0 && (self.pc as usize) < program.len()
    }

    fn run(&mut self, program: &[Instruction]) {
        while self.step(program) {}
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let ins = parse(input);
    let mut computer = Computer::default();
    computer.run(&ins);

    computer.b.into()
}

pub fn part_two(input: &str) -> Option<u64> {
    let ins = parse(input);
    let mut computer = Computer {
        a: 1,
        ..Default::default()
    };
    computer.run(&ins);

    computer.b.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(184));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(231));
    }
}
