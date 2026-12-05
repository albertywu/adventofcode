// Day 10: sorted adapters; part 1 = (#1-diffs)*(#3-diffs); part 2 = DP count of valid chains (steps of 1..3).
use std::collections::HashMap;
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let mut a: Vec<i64> = text.split_whitespace().map(|x| x.parse().unwrap()).collect();
    a.push(0);
    a.sort();
    a.push(a[a.len() - 1] + 3);
    let (mut d1, mut d3) = (0, 0);
    let mut ways: HashMap<i64, u64> = HashMap::new();
    ways.insert(0, 1);
    for i in 1..a.len() {
        match a[i] - a[i - 1] {
            1 => d1 += 1,
            3 => d3 += 1,
            _ => {}
        }
        let w: u64 = (1..=3).map(|k| ways.get(&(a[i] - k)).copied().unwrap_or(0)).sum();
        ways.insert(a[i], w);
    }
    println!("{}", d1 * d3);
    println!("{}", ways[&a[a.len() - 1]]);
}
