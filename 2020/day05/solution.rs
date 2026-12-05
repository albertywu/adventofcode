// Day 5: boarding pass is a 10-bit binary number (B/R = 1); part 2 is the one missing id between min and max.
use std::collections::HashSet;
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let ids: HashSet<u32> = text
        .split_whitespace()
        .map(|l| l.bytes().fold(0, |acc, c| acc * 2 + (c == b'B' || c == b'R') as u32))
        .collect();
    let (mn, mx) = (*ids.iter().min().unwrap(), *ids.iter().max().unwrap());
    println!("{}", mx);
    println!("{}", (mn..mx).find(|i| !ids.contains(i)).unwrap());
}
