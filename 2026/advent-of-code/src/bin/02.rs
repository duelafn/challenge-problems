// SPDX-License-Identifier: MIT

//! AoC: Day 2.

use std::iter::repeat_n;

fn part1(data: &str) -> u64 {
    let mut pos = 0_u64;
    let mut dist = 0_u64;
    #[expect(clippy::arithmetic_side_effects, reason="i in range 0..6, pos in range 0..6 and i was forced to be larger")]
    for ch in data.chars() {
        let mut i = match ch {
            'r' => 0, 'o' => 1, 'y' => 2, 'g' => 3, 'b' => 4, 'v' => 5,
            _ => continue,
        };
        if i <= pos { i += 6; }
        dist = dist.saturating_add(i - pos);
        pos = i % 6;
    }
    dist
}

fn part2(data: &str) -> u64 {
    static ORDER: &str = "oygbvr";
    let mut word = String::new();
    for ch in ORDER.bytes().rev() {
        let n = data.bytes().filter(|&b| b == ch).count();
        word.extend(repeat_n(ch as char, n));
    }
    part1(&word)
}

fn main() {
    let fname = std::env::args().nth(1).unwrap_or_else(|| String::from("02.in"));
    let prog = std::fs::read_to_string(fname).unwrap();

    println!("Part 1: {}", part1(&prog));
    println!("Part 2: {}", part2(&prog));
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
