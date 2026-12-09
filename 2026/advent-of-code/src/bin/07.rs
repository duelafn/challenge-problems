// SPDX-License-Identifier: MIT

//! AoC: Day 7.

#![expect(
    clippy::arithmetic_side_effects,
    clippy::cast_lossless,
    clippy::cast_possible_truncation,
    clippy::indexing_slicing,
    clippy::panic,
    reason="too lazy"
)]

use core::fmt::Display;

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::io::BufRead as _;

use nalgebra::{DMatrix, DVector};


type T = System;

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub struct Name([u8; 7]);

impl Name {
    #[must_use]
    const fn from_unchecked(src: &str) -> Name {
        let mut name = [0_u8; 7];
        let bytes = src.as_bytes();
        let mut i = 0;
        while i < bytes.len() && i < name.len() {
            name[i] = bytes[i];
            i += 1;
        }
        Name(name)
    }

    #[must_use]
    pub const fn from_static(src: &'static str) -> Name {
        Name::from_unchecked(src)
    }
}

impl TryFrom<&str> for Name {
    type Error = ();
    fn try_from(src: &str) -> Result<Self, Self::Error> {
        if src.len() > 7 { return Err(()); }
        Ok(Name::from_unchecked(src))
    }
}

impl Display for Name {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        for &b in self.0.iter() {
            if b == 0 { return Ok(()); }
            write!(f, "{}", b as char)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub struct Point(i16, i16);

impl core::str::FromStr for Point {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut iter = s.split(',');
        let x = iter.next().ok_or_else(|| String::from("missing x"))?.parse::<i16>().map_err(|e| e.to_string())?;
        let y = iter.next().ok_or_else(|| String::from("missing y"))?.parse::<i16>().map_err(|e| e.to_string())?;
        Ok(Point(x, y))
    }
}

impl Display for Point {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "({}, {})", self.0, self.1)
    }
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub enum Instr {
    Pos(Point),
    Offset(Name, Point),
    Between(Name, Name),
}


#[derive(Debug, Clone)]
pub struct System {
    cols: HashMap<Name, usize>,
    a: DMatrix<f64>,
    b: DVector<f64>,
}

impl Default for System { fn default() -> Self { Self::new() } }

impl System {
    #[must_use]
    pub fn new() -> System {
        System {
            cols: HashMap::new(),
            a: DMatrix::zeros(0, 0),
            b: DVector::zeros(0),
        }
    }

    /// # Panics
    /// Name missing.
    #[must_use]
    pub fn get_col(&self, name: Name) -> (usize, usize) {
        let x = self.cols[&name];
        (x, x+1)
    }

    pub fn ensure_col(&mut self, name: Name) -> (usize, usize) {
        let c = match self.cols.entry(name) {
            Entry::Occupied(e) => { *e.get() }
            Entry::Vacant(e) => {
                let c = *e.insert(self.a.ncols());
                let mut a = DMatrix::<f64>::zeros(0, 0);
                std::mem::swap(&mut self.a, &mut a);
                self.a = a.insert_columns(c, 2, 0.0);
                c
            }
        };
        return (c, c+1);
    }

    pub fn add(&mut self, name: Name, instr: Instr) {
        let rx = self.a.nrows();
        let ry = rx + 1;
        {   let mut a = DMatrix::<f64>::zeros(0, 0);
            std::mem::swap(&mut self.a, &mut a);
            self.a = a.insert_rows(rx, 2, 0.0);
        }
        {   let mut b = DVector::<f64>::zeros(0);
            std::mem::swap(&mut self.b, &mut b);
            self.b = b.insert_rows(rx, 2, 0.0);
        }
        let (cx, cy) = self.ensure_col(name);

        self.a[(rx, cx)] = 1.;
        self.a[(ry, cy)] = 1.;
        match instr {
            Instr::Pos(pt) => {
                self.b[rx] = pt.0 as f64;
                self.b[ry] = pt.1 as f64;
            }
            Instr::Offset(s, off) => {
                self.b[rx] = off.0 as f64;
                self.b[ry] = off.1 as f64;
                let (sx, sy) = self.ensure_col(s);
                self.a[(rx, sx)] = -1.;
                self.a[(ry, sy)] = -1.;
            }
            Instr::Between(s, t) => {
                let (sx, sy) = self.ensure_col(s);
                self.a[(rx, sx)] = -0.5;
                self.a[(ry, sy)] = -0.5;

                let (tx, ty) = self.ensure_col(t);
                self.a[(rx, tx)] = -0.5;
                self.a[(ry, ty)] = -0.5;
            }
        }
    }

    /// # Panics
    /// If unsolvable.
    #[must_use]
    pub fn solve(&self) -> DVector<f64> {
        // self.a.clone().lu().solve(&self.b).unwrap()
        self.a.clone().svd(true, true)
            .solve(&self.b, f64::EPSILON)
            .unwrap()
    }
}

fn load<R: std::io::Read>(contents: R) -> T {
    let mut sys = System::new();

    for line in std::io::BufReader::new(contents).lines() {
        let line = line.unwrap();
        let mut iter = line.split_ascii_whitespace();
        let name = Name::try_from(iter.next().unwrap()).unwrap();
        assert_eq!(iter.next(), Some("is"), "expected 'is'");
        let instr = match iter.next() {
            Some("at") => Instr::Pos(iter.next().unwrap().parse().unwrap()),

            Some("between") => Instr::Between(
                Name::try_from(iter.next().unwrap()).unwrap(),
                Name::try_from(iter.nth(1).unwrap()).unwrap(),
            ),

            Some(pt) => Instr::Offset(
                Name::try_from(iter.nth(1).unwrap()).unwrap(),
                pt.parse().unwrap(),
            ),

            None => panic!("bummer"),
        };

        sys.add(name, instr);
    }
    return sys;
}

fn part1(data: &T) -> Point {
    let soln = data.solve();
    let (x, y) = data.get_col(Name::from_static("SHOVEL"));
    Point(soln[x].round() as i16, soln[y].round() as i16)
}

fn part2(data: &T) -> Point {
    let soln = data.solve();
    let (x, y) = data.get_col(Name::from_static("X"));
    Point(soln[x].round() as i16, soln[y].round() as i16)
}

fn main() {
    let fname = std::env::args().nth(1).unwrap_or_else(|| String::from("07.in"));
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
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
"#.trim_start().as_bytes());
        assert_eq!(part1(&rec), Point(10185, 13797));
    }
}
