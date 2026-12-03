// SPDX-License-Identifier: MIT

//! AoC: Day 3.

// use std::collections::HashMap;
use std::io::BufRead as _;

type T = Vec<Vec<bool>>;

fn load<R: std::io::Read>(contents: R) -> T {
    let mut rv = Vec::new();
    for line in std::io::BufReader::new(contents).lines() {
        let line = line.unwrap();
        rv.push(line.trim().bytes().map(|ch| ch == b'#').collect::<Vec<_>>());
    }
    return rv;
}

fn is_square(data: &T, i: usize, j: usize, size: usize) -> Option<bool> {
    let r1 = data.get(j)?;
    let r2 = data.get(j.checked_add(size)?)?;
    Some(
        *r1.get(i)? && *r1.get(i.checked_add(size)?)?
     && *r2.get(i)? && *r2.get(i.checked_add(size)?)?
    )
}

fn part1(data: &T) -> u64 {
    let mut n: u64 = 0;
    let len = data.len();
    for i in 0..len.saturating_sub(1) {
        for j in 0..len.saturating_sub(1) {
            for size in 1..len.saturating_sub(i.max(j)) {
                n = n.saturating_add(u64::from(is_square(data, i, j, size).unwrap_or_default()));
            }
        }
    }
    n
}

fn is_rot_square(data: &T, i: usize, j: usize, dx: usize, dy: usize) -> Option<bool> {
    Some(
    // origin (top-left)
    *data.get(j)?.get(i)?
        && // top-right
        *data.get(j.checked_add(dy)?)?.get(i.checked_add(dx)?)?
        && // bottom-left
        *data.get(j.checked_add(dx)?)?.get(i.checked_sub(dy)?)?
        && // bottom-right
        *data.get(j.checked_add(dx)?.checked_add(dy)?)?.get(i.checked_sub(dy)?.checked_add(dx)?)?
    )
}

fn part2(data: &T) -> u64 {
    let mut n: u64 = 0;
    let len = data.len();
    for i in 0..len.saturating_sub(1) {
        for j in 0..len.saturating_sub(1) {
            for dx in 1..=len.saturating_sub(i) {
                for dy in 0..=len.saturating_sub(j) {
                    n = n.saturating_add(u64::from(is_rot_square(data, i, j, dx, dy).unwrap_or_default()));
                }
            }
        }
    }
    n
}

fn main() {
    let fname = std::env::args().nth(1).unwrap_or_else(|| String::from("03.in"));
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
#.#.#
.....
#.#.#
.....
#.#.#
"#.trim_start().as_bytes());
        assert_eq!(part1(&rec), 5);

        let rec = load(r#"
#####
#####
#####
#####
#####
"#.trim_start().as_bytes());
        assert_eq!(part1(&rec), 30);

        let rec = load(r#"
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
"#.trim_start().as_bytes());
        assert_eq!(part2(&rec), 6);

        let rec = load(r#"
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
"#.trim_start().as_bytes());
        assert_eq!(part2(&rec), 6);

        let rec = load(r#"
#.###
.##.#
##.##
.#.#.
.##.#
"#.trim_start().as_bytes());
        assert_eq!(part2(&rec), 5);

        let rec = load(r#"
#######
#######
#######
#######
#######
#######
#######
"#.trim_start().as_bytes());
        assert_eq!(part2(&rec), 196);
    }
}
