// Day 1: track floor with +1/-1 per paren; part 2 = first index where floor hits -1.
use std::fs;

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let s = fs::read_to_string(path).unwrap();
    let (mut floor, mut first) = (0i64, 0usize);
    for (i, c) in s.trim().chars().enumerate() {
        floor += if c == '(' { 1 } else { -1 };
        if floor == -1 && first == 0 {
            first = i + 1;
        }
    }
    println!("{}", floor);
    println!("{}", first);
}
