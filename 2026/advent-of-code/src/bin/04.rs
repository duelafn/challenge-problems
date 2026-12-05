// SPDX-License-Identifier: MIT

//! AoC: Day 04.

#![allow(clippy::indexing_slicing, clippy::panic, clippy::arithmetic_side_effects, reason="too lazy today")]

use std::io::BufRead as _;

type T = Vec<String>;

fn load<R: std::io::Read>(contents: R) -> T {
    std::io::BufReader::new(contents).lines().collect::<Result<Vec<String>, _>>().unwrap()
}


/// Attempt to fold `line` into a Vec of length `len`.
///
/// # Returns None
/// If in index mod `len` is inconsistent.
fn compact(line: &[u8], len: usize) -> Option<Vec<u8>> {
    let mut rv = line[0..len].to_owned();
    for (i, &ch) in line.iter().enumerate().skip(len) {
        let idx = i % len;
        if ch == b'?' || rv[idx] == ch { continue; }
        if rv[idx] == b'?' { rv[idx] = ch; continue; }
        return None;
    }
    return Some(rv);
}

fn solve(line: &[u8]) -> (String, usize) {
    for len in 1..=line.len() {
        if let Some(soln) = compact(line, len) {
            return (String::from_utf8(soln).unwrap(), len);
        }
    }
    panic!("bummer: {}", String::from_utf8(Vec::from(line)).unwrap());
}

fn part1(data: &T) -> usize {
    let mut cost: usize = 0;
    for line in data {
        let soln = solve(line.as_bytes());
        cost += soln.1;
    }
    cost
}

fn part2(data: &T) -> usize {
    let soln = solve(data.join("").as_bytes());
    soln.1
}

fn main() {
    let fname = std::env::args().nth(1).unwrap_or_else(|| String::from("04.in"));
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
??b?????
rgbrgbrgbr
?rv
o??v???y
??bg?v??
???
"#.trim_start().as_bytes());
        assert_eq!(part1(&rec), 16);

        let rec = load(r#"
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
"#.trim_start().as_bytes());
        assert_eq!(part2(&rec), 16);
    }
}
