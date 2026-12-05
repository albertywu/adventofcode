// Redistribute the fullest bank (first on ties) until a configuration repeats.
// Part 1: steps until the first repeat; part 2: length of the cycle.
use std::collections::HashMap;
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let mut b: Vec<usize> = text.split_whitespace().map(|x| x.parse().unwrap()).collect();
    let mut seen: HashMap<Vec<usize>, usize> = HashMap::new();
    let mut step = 0;
    while !seen.contains_key(&b) {
        seen.insert(b.clone(), step);
        let mut i = 0;
        for j in 0..b.len() {
            if b[j] > b[i] {
                i = j;
            }
        }
        let n = b[i];
        b[i] = 0;
        let len = b.len();
        for k in 1..=n {
            b[(i + k) % len] += 1;
        }
        step += 1;
    }
    println!("{}", step);
    println!("{}", step - seen[&b]);
}
