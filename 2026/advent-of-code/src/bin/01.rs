// SPDX-License-Identifier: MIT

//! AoC: Day 1.

use std::collections::HashMap;
use std::io::BufRead as _;

type T = Vec<i64>;

fn load<R: std::io::Read>(contents: R) -> T {
    let mut rv = Vec::new();
    for line in std::io::BufReader::new(contents).lines() {
        rv.push(line.unwrap().parse().unwrap());
    }
    return rv;
}

fn count(data: &T) -> Vec<(i64, u64)> {
    let mut count: HashMap<i64, u64> = HashMap::new();
    for x in data {
        let entry = count.entry(*x).or_default();
        *entry = entry.saturating_add(1);
    }
    let mut pairs = count.into_iter().collect::<Vec<_>>();
    pairs.sort_unstable_by_key(|p| p.1);
    return pairs;
}

fn part1(data: &T) -> i64 {
    let counts = count(data);
    counts.iter().rev().take(3).map(|p| p.0).product()
}

fn part2(data: &T) -> i64 {
    let counts = count(data);
    counts.iter().take(3).map(|p| p.0).product()
}

fn main() {
    let fname = std::env::args().nth(1).unwrap_or_else(|| String::from("01.in"));
    let rec = load(std::fs::File::open(fname).unwrap());

    println!("Part 1: {}", part1(&rec));
    println!("Part 2: {}", part2(&rec));
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() {
        let rec = load(r#"
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
"#.trim_start().as_bytes());
        assert_eq!(part1(&rec), 186276);
        assert_eq!(part2(&rec), 193050);
    }
}
