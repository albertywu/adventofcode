// Day 6: per blank-line group, part 1 sums size of union of answers, part 2 size of intersection.
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let (mut p1, mut p2) = (0, 0);
    for g in text.trim().split("\n\n") {
        let masks: Vec<u32> = g.split_whitespace().map(|p| p.bytes().fold(0, |m, c| m | 1 << (c - b'a'))).collect();
        p1 += masks.iter().fold(0u32, |a, &m| a | m).count_ones();
        p2 += masks.iter().fold(!0u32, |a, &m| a & m).count_ones();
    }
    println!("{}", p1);
    println!("{}", p2);
}
