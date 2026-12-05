// Day 11: sum of pairwise Manhattan distances after expanding empty rows/cols.
// Expand each coordinate, then sum pair distances per axis via sorted prefix sums.
use std::collections::HashSet;
use std::fs;

fn solve(gal: &[(i64, i64)], factor: i64) -> i64 {
    let mut sum = 0;
    for idx in 0..2 {
        let get = |g: &(i64, i64)| if idx == 0 { g.0 } else { g.1 };
        let occ: HashSet<i64> = gal.iter().map(get).collect();
        let mut out: Vec<i64> = gal
            .iter()
            .map(|g| {
                let v = get(g);
                let empty = (0..v).filter(|k| !occ.contains(k)).count() as i64;
                v + empty * (factor - 1)
            })
            .collect();
        out.sort();
        let mut prefix = 0;
        for (i, x) in out.iter().enumerate() {
            sum += x * i as i64 - prefix;
            prefix += x;
        }
    }
    sum
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let mut gal = vec![];
    for (r, l) in text.split_whitespace().enumerate() {
        for (c, ch) in l.chars().enumerate() {
            if ch == '#' {
                gal.push((r as i64, c as i64));
            }
        }
    }
    println!("{}", solve(&gal, 2));
    println!("{}", solve(&gal, 1000000));
}
