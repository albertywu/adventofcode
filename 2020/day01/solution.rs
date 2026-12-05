// Day 1: find 2 / 3 entries summing to 2020 and multiply them (set lookup).
use std::collections::HashSet;
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let nums: Vec<i64> = text.split_whitespace().map(|x| x.parse().unwrap()).collect();
    let s: HashSet<i64> = nums.iter().cloned().collect();
    let mut p1 = 0;
    let mut p2 = 0;
    for &a in &nums {
        if p1 == 0 && s.contains(&(2020 - a)) {
            p1 = a * (2020 - a);
        }
        for &b in &nums {
            if p2 == 0 && s.contains(&(2020 - a - b)) {
                p2 = a * b * (2020 - a - b);
            }
        }
    }
    println!("{}", p1);
    println!("{}", p2);
}
