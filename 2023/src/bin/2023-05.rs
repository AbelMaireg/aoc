advent_of_code::solution!(5);

type MAPS = Vec<Vec<RangeMap>>;

#[derive(Debug)]
struct RangeMap {
    source: i64,
    target: i64,
    range: i64,
}

impl RangeMap {
    fn new(source: i64, target: i64, range: i64) -> Self {
        Self {
            target,
            source,
            range,
        }
    }

    fn from_plain_line(line: &str) -> Self {
        let mut nums = line.split_whitespace().map(|i| i.parse::<i64>());
        Self {
            target: nums.next().unwrap().unwrap(),
            source: nums.next().unwrap().unwrap(),
            range: nums.next().unwrap().unwrap(),
        }
    }

    fn contains(&self, num: i64) -> bool {
        num >= self.source && num < self.source + self.range
    }

    fn map(&self, num: i64) -> i64 {
        num + self.target - self.source
    }

    // Compose `self` then `other`: the part of self's output window
    // [target, target + range) that lands in other's input window
    // [source, source + range) becomes one piece mapping straight through both.
    fn merge(&self, other: &Self) -> Option<Self> {
        let lo = self.target.max(other.source);
        let hi = (self.target + self.range).min(other.source + other.range);

        // if lo < hi, do ...
        (lo < hi).then(|| Self {
            source: lo - self.target + self.source,
            target: other.map(lo),
            range: hi - lo,
        })
    }
}

// Upper bound for the identity filler; well above any input value, far below overflow.
const END: i64 = 1 << 40;

// Fill the gaps between a layer's ranges with identity pieces so the layer
// covers [0, END) completely. Then every value lands in exactly one piece.
fn complete(mut layer: Vec<RangeMap>) -> Vec<RangeMap> {
    layer.sort_by_key(|r| r.source);

    let mut out = Vec::with_capacity(layer.len() * 2 + 1);
    let mut cur = 0;
    for r in layer {
        if r.source > cur {
            out.push(RangeMap::new(cur, cur, r.source - cur));
        }
        cur = cur.max(r.source + r.range);
        out.push(r);
    }
    out.push(RangeMap::new(cur, cur, END - cur));
    out
}

fn merger(input: MAPS) -> Vec<RangeMap> {
    input
        .into_iter()
        .map(complete)
        .reduce(|acc, layer| {
            acc.iter()
                .flat_map(|a| layer.iter().filter_map(move |b| a.merge(b)))
                .collect()
        })
        .unwrap_or_default()
}

fn parse(input: &str) -> (Vec<i64>, MAPS) {
    let mut secs = input.split("\n\n");

    let seeds: Vec<i64> = secs
        .next()
        .unwrap()
        .split_whitespace()
        .skip(1)
        .map(|i| i.parse::<i64>().unwrap())
        .collect::<Vec<i64>>();

    let maps: MAPS = secs
        .map(|sec| {
            sec.lines()
                .skip(1)
                .map(|i| RangeMap::from_plain_line(i))
                .collect()
        })
        .collect();

    (seeds, maps)
}

pub fn part_one(input: &str) -> Option<i64> {
    let (seeds, maps) = parse(input);

    seeds
        .iter()
        .map(|&sd| {
            maps.iter().fold(sd, |acc, ran| {
                ran.iter()
                    .find(|ran| ran.contains(acc))
                    .map_or(acc, |r| r.map(acc))
            })
        })
        .min()
}

pub fn part_two(input: &str) -> Option<i64> {
    let (seeds, maps) = parse(input);
    let merged = &merger(maps);

    // Treat each seed range as an identity piece and push it through the
    // merged map; each resulting piece's lowest location is its `target`.
    seeds
        .chunks(2)
        .flat_map(|pair| {
            let seeds = RangeMap::new(pair[0], pair[0], pair[1]);
            merged.iter().filter_map(move |m| seeds.merge(m))
        })
        .map(|r| r.target)
        .min()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(46));
    }
}
