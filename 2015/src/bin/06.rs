advent_of_code::solution!(6);

#[derive(Default)]
struct Switch {
    a: (i32, i32),
    b: (i32, i32),
    ty: char,
}

impl std::fmt::Display for Switch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} {},{} | {},{}",
            self.ty, self.a.0, self.a.1, self.b.0, self.b.1
        )
    }
}

impl Switch {
    fn new(ax: i32, ay: i32, bx: i32, by: i32, ty: char) -> Self {
        Self {
            a: (ax, ay),
            b: (bx, by),
            ty,
        }
    }

    fn parse_from_str(s: &str) -> Vec<Self> {
        s.lines()
            .map(|s| {
                let mut it = s.split_whitespace().rev();
                let mut switch = Switch::default();

                let b = it
                    .next()
                    .unwrap()
                    .split(',')
                    .map(|x| x.parse::<i32>().unwrap())
                    .collect::<Vec<_>>();
                it.next();
                let a = it
                    .next()
                    .unwrap()
                    .split(',')
                    .map(|x| x.parse::<i32>().unwrap())
                    .collect::<Vec<_>>();

                switch.a = (a[0], a[1]);
                switch.b = (b[0], b[1]);

                if s.starts_with("turn off") {
                    switch.ty = 'o';
                } else if s.starts_with("turn on") {
                    switch.ty = 'n';
                } else if s.starts_with("toggle") {
                    switch.ty = 't';
                } else {
                    panic!("Invalid instruction: {}", s);
                }

                switch
            })
            .collect()
    }
}

pub fn part_one(input: &str) -> Option<u32> {
    let mut grid = vec![vec![false; 1000]; 1000];
    let switches = Switch::parse_from_str(input);

    for sw in switches.iter() {
        for x in sw.a.0..=sw.b.0 {
            for y in sw.a.1..=sw.b.1 {
                grid[y as usize][x as usize] = match sw.ty {
                    'o' => false,
                    'n' => true,
                    't' => !grid[y as usize][x as usize],
                    _ => unreachable!(),
                }
            }
        }
    }

    Some(grid.iter().flatten().filter(|&&i| i).count() as u32)
}

pub fn part_two(input: &str) -> Option<u32> {
    let mut grid = vec![vec![0; 1000]; 1000];
    let switches = Switch::parse_from_str(input);

    for sw in switches.iter() {
        for x in sw.a.0..=sw.b.0 {
            for y in sw.a.1..=sw.b.1 {
                let x = x as usize;
                let y = y as usize;
                grid[y][x] = match sw.ty {
                    'o' if grid[y][x] != 0 => grid[y][x] - 1,
                    'n' => grid[y][x] + 1,
                    't' => grid[y][x] + 2,
                    _ => grid[y][x],
                }
            }
        }
    }

    Some(grid.iter().flatten().sum::<u32>())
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

    #[test]
    fn test_switch_parse() {
        let input = "turn on 0,0 through 999,999
toggle 0,0 through 999,0
turn off 499,499 through 500,500";
        let switches = Switch::parse_from_str(input);

        assert_eq!(switches.len(), 3);
        assert_eq!(switches[0].to_string(), "n 0,0 | 999,999");
        assert_eq!(switches[1].to_string(), "t 0,0 | 999,0");
        assert_eq!(switches[2].to_string(), "o 499,499 | 500,500");
    }
}
