// SPDX-License-Identifier: MIT

//! AoC: Day 5.

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::io::BufRead as _;

type T = Vec<Op>;

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
enum Op {
    /// [A]: appends A to the displayed value.
    Append(u8),
    /// [*A]: multiplies the displayed value by A.
    Mul(u8),
    /// [/A]: divides the displayed value by A, rounded down.
    Div(u8),
    /// [A->B]: replaces all instances of DIGIT A in the displayed value with DIGIT B.
    Map(u8, u8),
    /// [oct]: replaces the displayed value with the digits of its octal representation.
    Oct,
    /// [bksp]: removes the rightmost digit of the displayed value.
    Bksp,
}

impl Op {
    #![expect(clippy::arithmetic_side_effects, reason="too lazy, most values are digits")]
    fn apply(self, n: u64) -> u64 {
        let rv = match self {
            Op::Append(a) => n * 10 + u64::from(a),
            Op::Mul(a)    => n * u64::from(a),
            Op::Div(a)    => n / u64::from(a),
            Op::Bksp      => n / 10,
            Op::Oct       => format!("{:o}", n).parse().unwrap(),

            Op::Map(a, b) => if n == 0 && a == 0 { u64::from(b) }
            else {
                let mut n: u64 = n;
                let mut rv: u64 = 0;
                let mut mul: u64 = 1;
                while n > 0 {
                    let d = (n % 10) as u8;
                    rv += mul * u64::from(if d == a { b } else { d });
                    n /= 10;
                    mul *= 10;
                }
                rv
            }
        };
        if rv > 9999 { n } else { rv }
    }
}

impl core::str::FromStr for Op {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(
            match s.strip_circumfix('[', ']').ok_or(())? {
                "oct"  => Op::Oct,
                "bksp" => Op::Bksp,

                s if let Some(a) = s.strip_prefix('*')
                    => Op::Mul(a.parse().or(Err(()))?),

                s if let Some(a) = s.strip_prefix('/')
                    => Op::Div(a.parse().or(Err(()))?),

                s if s.len() == 1
                    => Op::Append(s.parse().or(Err(()))?),

                s if let Some((a, b)) = s.split_once("->") && a.len() == 1 && b.len() == 1
                    => Op::Map(a.parse().or(Err(()))?, b.parse().or(Err(()))?),

                _ => return Err(()),
            }
        )
    }
}

fn load<R: std::io::Read>(contents: R) -> T {
    let mut rv = Vec::new();
    for line in std::io::BufReader::new(contents).lines() {
        let line = line.unwrap();
        rv.extend(
            line.split_ascii_whitespace()
                .map(str::parse::<Op>)
                .collect::<Result<Vec<_>, _>>()
                .unwrap()
        );
    }
    return rv;
}

/// Step generationm from length `len` operations to length `len+1`.
///
/// Returns `true` if modifications made.
fn step_generation(map: &mut HashMap<u64, Vec<Op>>, data: &T, len: usize) -> bool {
    let mut modified = false;
    let keys = map.keys().copied().collect::<Vec<_>>();
    for n in keys {
        let Some(ops) = map.get(&n).cloned() else { continue; };
        if ops.len() != len { continue; }
        for &op in data {
            let m = op.apply(n);
            if let Entry::Vacant(entry) = map.entry(m) {
                let mut v = ops.clone();
                v.push(op);
                entry.insert(v);
                modified = true;
            }
        }
    }
    modified
}

fn part1(data: &T) -> u64 {
    let mut presses: HashMap<u64, Vec<Op>> = HashMap::new();
    presses.insert(0_u64, vec![]);

    for len in 0..3 {
        step_generation(&mut presses, data, len);
    }
    presses.keys().sum()
}

fn part2(data: &T) -> u64 {
    let mut presses: HashMap<u64, Vec<Op>> = HashMap::new();
    presses.insert(0_u64, vec![]);

    for len in 0.. {
        if !step_generation(&mut presses, data, len) { break; }
    }
    presses.keys().sum()
}

fn main() {
    let fname = std::env::args().nth(1).unwrap_or_else(|| String::from("05.in"));
    let rec = load(std::fs::File::open(fname).unwrap());

    println!("Part 1: {}", part1(&rec));
    println!("Part 2: {}", part2(&rec));
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn op() {
        assert_eq!(Op::Append(6).apply(0), 6);
        assert_eq!(Op::Append(6).apply(42), 426);
        assert_eq!(Op::Mul(6).apply(42), 252);
        assert_eq!(Op::Div(6).apply(42), 7);
        assert_eq!(Op::Map(0,6).apply(0), 6);
        assert_eq!(Op::Map(1,6).apply(101), 606);
        assert_eq!(Op::Map(1,9).apply(81), 89);
        assert_eq!(Op::Oct.apply(42), 52);
        assert_eq!(Op::Bksp.apply(42), 4);
    }

    #[test]
    fn test() {
        let rec = load(r#"
[9] [*9] [/2] [1->9] [oct] [bksp]
"#.trim_start().as_bytes());
        assert_eq!(part1(&rec), 4268);
        assert_eq!(part2(&rec), 35332647);
    }
}
