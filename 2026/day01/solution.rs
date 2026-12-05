// Day 1: product of the three most / least common IDs.
use std::collections::HashMap;

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| "input.txt".to_string());
    let data = std::fs::read_to_string(path).expect("read input");
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for id in data.split_whitespace() {
        *counts.entry(id.parse().unwrap()).or_default() += 1;
    }
    let mut by_freq: Vec<(u64, usize)> = counts.into_iter().collect();
    by_freq.sort_by_key(|&(_, c)| c);
    let n = by_freq.len();
    println!("{}", by_freq[n - 1].0 * by_freq[n - 2].0 * by_freq[n - 3].0);
    println!("{}", by_freq[0].0 * by_freq[1].0 * by_freq[2].0);
}
