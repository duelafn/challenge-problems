// SPDX-License-Identifier: MIT

use std::io::BufRead as _;
use microlp::{ComparisonOp, OptimizationDirection, Problem, SolutionStatus};


const N: usize = 10;
const ZERO_JOLTAGE: Joltage = Joltage([0; N]);

type T = Vec<Machine>;

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
struct Joltage([u16; N]);

#[derive(Debug, Clone)]
struct Machine {
    /// bit pattern, most-significant bit is slot "0"
    target: u16,
    buttons: Vec<Button>,
    /// reversed from input since most-significant bit is slot "0"
    joltage: Joltage,
}

#[derive(Debug, Clone, Copy)]
struct Button {
    /// bit pattern, most-significant bit is slot "0"
    toggle: u16,
}

fn load<R: std::io::Read>(contents: R) -> T {
    let mut rv = Vec::new();
    for line in std::io::BufReader::new(contents).lines() {
        let line = line.unwrap();
        let mut iter = line.split_ascii_whitespace();
        let mut target = 0;
        let mut buttons = Vec::new();

        let mut bits = 0;
        for ch in iter.next().unwrap().chars() {
            match ch {
                '.' => { target <<= 1; bits += 1; }
                '#' => { target <<= 1; target |= 1; bits += 1; }
                _   => { }
            }
        }

        let mut joltage = ZERO_JOLTAGE;
        for block in iter {
            if block.starts_with('{') {
                let s = block.trim_matches(|c| c == '{' || c == '}');
                for (i, j) in s.split(',').map(str::parse::<u16>).enumerate() {
                    joltage.0[bits-i-1] = j.unwrap();
                }
                break;
            }

            else {
                let s = block.trim_matches(|c| c == '(' || c == ')');
                let mut toggle = 0;
                let bits = u8::try_from(bits).unwrap();
                for bit in s.split(',').map(str::parse::<u8>) {
                    toggle |= 1<<(bits - bit.unwrap() - 1);
                }
                buttons.push(Button { toggle });
            }
        }
        rv.push(Machine { target, buttons, joltage });
    }
    return rv;
}

fn min_startup_cost(buttons: &[Button], target: u16) -> u64 {
    if target == 0 { return 0; }

    let mut min = u64::MAX;
    for (i, b) in buttons.iter().enumerate() {
        if b.toggle == target {
            return 1;
        }
        let t2 = b.toggle ^ target;
        let cost = min_startup_cost(&buttons[i+1..], t2);
        if cost < min { min = cost; }
    }
    min.saturating_add(1)
}

fn min_joltage_cost(buttons: &[Button], target: Joltage) -> u64 {
    let mut problem = Problem::new(OptimizationDirection::Minimize);
    let mut vars = Vec::with_capacity(buttons.len());
    for _ in buttons {
        vars.push(problem.add_integer_var(1.0, (0, i32::MAX)));
    }

    for (i, jolt) in target.0.iter().enumerate() {
        let bit = 1 << i;
        let mut expr = Vec::new();
        for (v, btn) in buttons.iter().enumerate() {
            if btn.toggle & bit != 0 { expr.push((vars[v], 1.0)); }
        }
        problem.add_constraint(&expr, ComparisonOp::Eq, f64::from(*jolt));
    }

    let soln = problem.solve().unwrap().into_solution().unwrap();
    assert_eq!(soln.status(), SolutionStatus::Optimal);
    soln.objective() as u64
}

fn part1(data: &T) -> u64 {
    let mut cost = 0;
    for mach in data {
        cost += min_startup_cost(&mach.buttons, mach.target);
    }
    cost
}

fn part2(data: &T) -> u64 {
    let mut cost = 0;
    for mach in data {
        cost += min_joltage_cost(&mach.buttons, mach.joltage);
    }
    cost
}

fn main() {
    let fname = std::env::args().nth(1).unwrap_or(String::from("10.in"));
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
[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}
"#.trim_start().as_bytes());
        assert_eq!(part1(&rec), 7);
        assert_eq!(part2(&rec), 33);
    }
}
