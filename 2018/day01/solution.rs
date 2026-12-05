// Part 1: sum of changes. Part 2: loop the list, track seen running sums in a HashSet.
use std::collections::HashSet;
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let nums: Vec<i64> = text.split_whitespace().map(|s| s.parse().unwrap()).collect();
    println!("{}", nums.iter().sum::<i64>());
    let mut seen = HashSet::new();
    seen.insert(0i64);
    let mut f = 0i64;
    loop {
        for &n in &nums {
            f += n;
            if !seen.insert(f) {
                println!("{}", f);
                return;
            }
        }
    }
}
