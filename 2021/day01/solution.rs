// Count increases between values, and between sliding windows of 3 (compare a[i] vs a[i-3]).
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let a: Vec<i64> = fs::read_to_string(path).unwrap().split_whitespace().map(|x| x.parse().unwrap()).collect();
    let count = |k: usize| (k..a.len()).filter(|&i| a[i] > a[i - k]).count();
    println!("{}", count(1));
    println!("{}", count(3));
}
