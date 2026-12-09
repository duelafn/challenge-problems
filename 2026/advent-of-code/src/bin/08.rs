// SPDX-License-Identifier: MIT

//! AoC: Day 8.

#![expect(
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::indexing_slicing,
    clippy::missing_assert_message,
    reason="too lazy"
)]

use std::io::BufRead as _;

type T = Params;

#[derive(Debug, Clone)]
pub struct Params {
    seed: String,
    start: usize,
    length: usize,
}

fn load<R: std::io::Read>(contents: R) -> T {
    let mut iter = std::io::BufReader::new(contents).lines();
    let seed = iter.next().unwrap().unwrap().split(": ").nth(1).unwrap().to_owned();
    let start = iter.next().unwrap().unwrap().split(": ").nth(1).unwrap().parse::<usize>().unwrap();
    let length = iter.next().unwrap().unwrap().split(": ").nth(1).unwrap().parse::<usize>().unwrap();
    return Params { seed, start, length };
}

fn part1(data: &T) -> String {
    let target = data.start + data.length;
    let mut passwd = data.seed.as_bytes().to_owned();
    let mut step = 0;
    while passwd.len() < target {
        let mut new = passwd.clone();
        let iter = passwd.iter().skip(step);
        step += 1;
        new.extend(iter.take(step).rev().copied());
        passwd = new;
    }
    String::from_utf8(passwd.iter().skip(data.start - 1).take(data.length).copied().collect()).unwrap()
}

fn part2(data: &T) -> String {
    let mut data = data.clone();
    data.start += 100000000000000;

    // How many iterations will we need.
    //   len after step n = 8 + n*(n+1)/2
    //   solve: 0 = 0.5 n^2 + 0.5 n + 8 - start - length
    //   -> n = ceil(sqrt(0.25 - 2c) - 0.5)
    let c = (data.start + data.length - data.seed.len()) as f64;
    let m = (2.0_f64.mul_add(c, 0.25).sqrt() - 0.5).ceil() as usize;
    // eprintln!("{m}"); // -> m ≈ 14,142,136 iterations
    //
    // The HEAD moves linearly (step by 1) and will only ever read the first 2*n
    // (~30MiB) of data. The TAIL only needs to read/save the 16 bytes required for
    // the password so we need only track where in the TAIL the password starts.
    //
    // To produce 8 + 2 * 14,142,136 bytes, we need even fewer iterations.
    let c2 = (2 * m + data.seed.len()) as f64;
    let n = (2.0_f64.mul_add(c2, 0.25).sqrt() - 0.5).ceil() as usize;

    let mut vec: Vec<u8> = data.seed.as_bytes().to_owned();
    vec.reserve(n * (n+1) / 2);

    for i in 0..n {
        let start = vec.len();
        vec.extend_from_within(i..=2*i);
        vec[start..=start+i].reverse();
    }

    // At step 14142135, the string is 99999998250188 chars long (not enough)
    // Step 14142136 appends bytes 14142136..END reversed.

    // Verify goal is wholly within the m-th step.
    assert!(data.seed.len() + (m-1) * m / 2 < data.start);
    assert!(data.seed.len() + m * (m+1) / 2 > data.start);
    assert!(vec.len() >= 2*m+8);

    // offset is the shortfall / offset into the last step copy.
    let offset = data.start - (data.seed.len() + (m-1) * m / 2) + 1;

    // m-th copy at end will be reversed, we can destructively edit vec:
    vec[m..=2*m].reverse();
    let slice = &vec[m+offset..m+offset+data.length];

    String::from_utf8(slice.to_owned()).unwrap()
}


fn main() {
    let fname = std::env::args().nth(1).unwrap_or_else(|| String::from("08.in"));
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
Seed: abcde
Password start: 60
Password length: 8
"#.trim_start().as_bytes());
        assert_eq!(part1(&rec).as_str(), "dceacbed");
        assert_eq!(part2(&rec).as_str(), "edebcaac");
    }
}
