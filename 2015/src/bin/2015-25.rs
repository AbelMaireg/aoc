advent_of_code::solution!(25);

const FIRST: u64 = 20151125;
const MULT: u64 = 252533;
const MODULUS: u64 = 33554393;

/// Position in the diagonal fill order (1-indexed row and column).
/// Why it works: the numbers fill the grid along anti-diagonals,
/// and every cell on the same anti-diagonal has the same value of r + c.
///
/// 1. Number the diagonals d = r + c − 1. Diagonal d holds exactly d cells.
/// 2. All diagonals before it hold 1 + 2 + … + (d − 1) = (d − 1)d / 2 numbers,
/// which is the triangular number T(d − 1).
/// 3. Within a diagonal, the numbers start at column 1 (bottom-left) and
/// climb up to row 1, so the cell’s position inside its diagonal is simply c.
fn cell(row: u64, col: u64) -> u64 {
    let d = row + col;
    (d - 2) * (d - 1) / 2 + col
}

/// base^exp mod m, by repeated squaring.
fn mod_pow(mut base: u64, mut exp: u64, m: u64) -> u64 {
    let mut result = 1;
    base %= m;
    while exp > 0 {
        if exp & 1 == 1 {
            result = result * base % m;
        }
        base = base * base % m;
        exp >>= 1;
    }
    result
}

/// The nth code (1-indexed).
fn code(n: u64) -> u64 {
    FIRST * mod_pow(MULT, n - 1, MODULUS) % MODULUS
}

pub fn part_one(_input: &str) -> Option<u64> {
    code(cell(3010, 3019)).into()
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
        assert_eq!(result, None);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
