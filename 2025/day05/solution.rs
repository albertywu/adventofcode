// Parse ranges + IDs; p1 counts IDs inside any range; p2 sums the size of the merged range union.
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let (top, bottom) = data.trim().split_once("\n\n").unwrap();
    let mut ranges: Vec<(i64, i64)> = top
        .lines()
        .map(|l| {
            let (a, b) = l.split_once('-').unwrap();
            (a.parse().unwrap(), b.parse().unwrap())
        })
        .collect();
    ranges.sort();
    let p1 = bottom
        .split_whitespace()
        .map(|s| s.parse::<i64>().unwrap())
        .filter(|id| ranges.iter().any(|&(a, b)| a <= *id && *id <= b))
        .count();
    println!("{}", p1);
    let (mut total, mut hi) = (0i64, -1i64);
    for &(a, b) in &ranges {
        let a = a.max(hi + 1);
        if b >= a {
            total += b - a + 1;
            hi = b;
        }
    }
    println!("{}", total);
}
