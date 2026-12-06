pub struct Combinations<'a, T> {
    items: &'a [T],
    indices: Vec<usize>,
    done: bool,
}

impl<'a, T> Combinations<'a, T> {
    pub fn new(items: &'a [T], k: usize) -> Self {
        Combinations {
            items,
            indices: (0..k).collect(),
            done: k > items.len(),
        }
    }
}

impl<'a, T> Iterator for Combinations<'a, T> {
    type Item = Vec<&'a T>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }

        let result: Vec<&'a T> = self.indices.iter().map(|&i| &self.items[i]).collect();

        let k = self.indices.len();
        let n = self.items.len();

        if k == 0 {
            self.done = true;
            return Some(result);
        }

        // find the rightmost index that still has room to advance
        let mut i = k;
        loop {
            if i == 0 {
                self.done = true;
                break;
            }
            i -= 1;
            if self.indices[i] < n - k + i {
                self.indices[i] += 1;
                for j in (i + 1)..k {
                    self.indices[j] = self.indices[j - 1] + 1;
                }
                break;
            }
        }

        Some(result)
    }
}

pub struct Permutations<'a, T> {
    items: &'a [T],
    indices: Vec<usize>,
    cycles: Vec<usize>,
    k: usize,
    done: bool,
}

impl<'a, T> Permutations<'a, T> {
    pub fn new(items: &'a [T], k: usize) -> Self {
        let n = items.len();
        Permutations {
            items,
            indices: (0..n).collect(),
            cycles: if k > n {
                vec![]
            } else {
                ((n - k + 1)..=n).rev().collect()
            },
            k,
            done: k > n,
        }
    }
}

impl<'a, T> Iterator for Permutations<'a, T> {
    type Item = Vec<&'a T>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }

        let result: Vec<&'a T> = self.indices[..self.k]
            .iter()
            .map(|&i| &self.items[i])
            .collect();

        let n = self.items.len();

        // advance the rightmost position that still has unused items to try;
        // positions that run out are reset by rotating their tail back in order
        let mut i = self.k;
        loop {
            if i == 0 {
                self.done = true;
                break;
            }
            i -= 1;
            self.cycles[i] -= 1;
            if self.cycles[i] == 0 {
                self.indices[i..].rotate_left(1);
                self.cycles[i] = n - i;
            } else {
                let j = n - self.cycles[i];
                self.indices.swap(i, j);
                break;
            }
        }

        Some(result)
    }
}

pub struct CombinationsWithRepetition<'a, T> {
    items: &'a [T],
    indices: Vec<usize>,
    done: bool,
}

impl<'a, T> CombinationsWithRepetition<'a, T> {
    pub fn new(items: &'a [T], k: usize) -> Self {
        CombinationsWithRepetition {
            items,
            indices: vec![0; k],
            done: items.is_empty() && k > 0,
        }
    }
}

impl<'a, T> Iterator for CombinationsWithRepetition<'a, T> {
    type Item = Vec<&'a T>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }

        let result: Vec<&'a T> = self.indices.iter().map(|&i| &self.items[i]).collect();

        let k = self.indices.len();
        let n = self.items.len();

        // find the rightmost index that can still advance, then make every
        // index after it equal to it (indices stay non-decreasing)
        let mut i = k;
        loop {
            if i == 0 {
                self.done = true;
                break;
            }
            i -= 1;
            if self.indices[i] < n - 1 {
                self.indices[i] += 1;
                let v = self.indices[i];
                for j in (i + 1)..k {
                    self.indices[j] = v;
                }
                break;
            }
        }

        Some(result)
    }
}

pub struct PermutationsWithRepetition<'a, T> {
    items: &'a [T],
    indices: Vec<usize>,
    done: bool,
}

impl<'a, T> PermutationsWithRepetition<'a, T> {
    pub fn new(items: &'a [T], k: usize) -> Self {
        PermutationsWithRepetition {
            items,
            indices: vec![0; k],
            done: items.is_empty() && k > 0,
        }
    }
}

impl<'a, T> Iterator for PermutationsWithRepetition<'a, T> {
    type Item = Vec<&'a T>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }

        let result: Vec<&'a T> = self.indices.iter().map(|&i| &self.items[i]).collect();

        let k = self.indices.len();
        let n = self.items.len();

        // count up like an odometer in base n: bump the rightmost index that
        // can advance and reset everything after it to 0
        let mut i = k;
        loop {
            if i == 0 {
                self.done = true;
                break;
            }
            i -= 1;
            if self.indices[i] < n - 1 {
                self.indices[i] += 1;
                for j in (i + 1)..k {
                    self.indices[j] = 0;
                }
                break;
            }
        }

        Some(result)
    }
}
