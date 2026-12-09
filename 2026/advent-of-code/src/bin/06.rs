// SPDX-License-Identifier: MIT

//! AoC: Day 6.

#![expect(
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::indexing_slicing,
    clippy::panic,
    reason="too lazy"
)]

use std::collections::{HashMap, HashSet};
use std::io::BufRead as _;

/// Vertex => { ALL connected vertices }.
type T = HashMap<usize, HashSet<usize>>;


fn load<R: std::io::Read>(contents: R) -> T {
    let mut rv: T = HashMap::new();
    for line in std::io::BufReader::new(contents).lines() {
        let line = line.unwrap();
        let Some((a, csv)) = line.split_once('-') else { panic!("Bummer: '{line}'"); };
        let a: usize = a.parse().unwrap();
        for b in csv.split(',') {
            let b: usize = b.parse().unwrap();
            rv.entry(a).or_default().insert(b);
            rv.entry(b).or_default().insert(a);
        }
    }
    return rv;
}

fn build_grid(data: &T) -> Vec<Vec<usize>> {
    let mut rv = Vec::new();
    let mut prev;
    let mut row = {
        let (v0, set) = data.iter().find(|&(_, set)| set.len() == 2).unwrap();
        vec![ *v0, *set.iter().next().unwrap() ]
    };

    // First row
    loop {
        let (a, b) = (row[row.len()-2], row[row.len()-1]);
        if let Some(&edge) = data[&b].iter().find(|&&v| v != a && data[&v].len() == 3) {
            row.push(edge);
        }
        else {
            let last = *data[&b].iter().find(|&&v| v != a && data[&v].len() == 2).unwrap();
            row.push(last);
            let next = *data[&row[0]].iter().find(|&&v| v != row[1] && data[&v].len() == 3).unwrap();
            rv.push(row);
            prev = rv[rv.len()-1].as_slice();
            row = vec![ next ];
            break;
        }
    }

    loop {
        if let Some(&b) = prev.get(row.len()) {
            // Find x: neioghbor of c and b that isn't a.
            //    a b
            //    c x
            let (a, c) = (prev[row.len()-1], row[row.len()-1]);
            let set_b = &data[&b];
            let x: usize = *data[&c].iter().find(|&&x| x != a && set_b.contains(&x)).unwrap();
            row.push(x);
        }
        else if let Some(&next) = data[&row[0]].iter().find(|&&v| v != row[1] && v != prev[0]) {
            // End of row.
            rv.push(row);
            prev = rv[rv.len()-1].as_slice();
            row = vec![ next ];
        }
        else {
            // Done, that was the last row!
            rv.push(row);
            break;
        }
    }

    return rv;
}


fn part1(data: &[Vec<usize>]) -> usize {
    let row = &data[data.len()/2];
    row[row.len()/2]
}

fn part2(data: &[Vec<usize>], id: usize) -> (i64, i64) {
    use nalgebra::{Matrix3, Vector3};
    // The light with ID 1 goes at coordinates 47,30.
    // The light with ID 2 goes at coordinates 29,59.
    // The light with ID 3 goes at coordinates 56,35.
    //
    // ( a b c ) ( i1 i2 i3 )   ( 47 29 56 )
    // ( c d e ) ( j1 j2 j3 ) = ( 30 59 35 )
    // ( f g h ) (  1  1  1 )   (  1  1  1 )

    let light = if id == 7 {
        Matrix3::new(11.0_f64, 10., 12., 20., 22., 20., 1., 1., 1.)
    } else {
        Matrix3::new(47.0_f64, 29., 56., 30., 59., 35., 1., 1., 1.)
    };
    let mut ij = Matrix3::repeat(1.0_f64);
    let mut n = Vector3::repeat(1.0_f64);

    // Find all positions
    for (i, row) in data.iter().enumerate() {
        for (j, &v) in row.iter().enumerate() {
            if      v == 1 { ij.m11 = i as f64; ij.m21 = j as f64; }
            else if v == 2 { ij.m12 = i as f64; ij.m22 = j as f64; }
            else if v == 3 { ij.m13 = i as f64; ij.m23 = j as f64; }
            else if v == id { n.x = i as f64; n.y = j as f64; }
            else { }
        }
    }

    let Some(inv) = ij.try_inverse() else { panic!("Singular matrix!"); };
    let rv = light * (inv * n);

    return (rv.x.round() as i64, rv.y.round() as i64);
}

#[expect(clippy::use_debug, reason="too lazy")]
fn main() {
    let fname = std::env::args().nth(1).unwrap_or_else(|| String::from("06.in"));
    let rec = load(std::fs::File::open(fname).unwrap());
    let grid = build_grid(&rec);

    println!("Part 1: {}", part1(&grid));
    println!("Part 2: {:?}", part2(&grid, 2026));
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() {
        let rec = load(r#"
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
"#.trim_start().as_bytes());
        let grid = build_grid(&rec);

        assert_eq!(part1(&grid), 6);
        assert_eq!(part2(&grid, 7), (12, 22));
    }
}
