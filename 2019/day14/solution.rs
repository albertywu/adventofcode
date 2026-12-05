// Day 14: ORE needed for n FUEL via demand propagation with leftovers; part 2 binary-searches n for 1e12 ORE.
use std::collections::HashMap;

type Rx = HashMap<String, (i64, Vec<(i64, String)>)>;

fn term(s: &str) -> (i64, String) {
    let mut it = s.split_whitespace();
    (it.next().unwrap().parse().unwrap(), it.next().unwrap().to_string())
}

fn ore_for(rx: &Rx, fuel: i64) -> i64 {
    let mut need: HashMap<String, i64> = HashMap::new();
    need.insert("FUEL".into(), fuel);
    let mut ore = 0;
    let mut todo = vec!["FUEL".to_string()];
    while let Some(c) = todo.pop() {
        let n = *need.get(&c).unwrap_or(&0);
        if n <= 0 { continue; }
        if c == "ORE" {
            ore += n;
            need.insert(c, 0);
            continue;
        }
        let (q, ins) = &rx[&c];
        let runs = (n + q - 1) / q;
        need.insert(c, n - runs * q); // leftover stays as negative demand
        for (a, b) in ins {
            *need.entry(b.clone()).or_insert(0) += a * runs;
            todo.push(b.clone());
        }
    }
    ore
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = std::fs::read_to_string(path).unwrap();
    let mut rx: Rx = HashMap::new();
    for line in text.trim().lines() {
        let (lhs, rhs) = line.split_once(" => ").unwrap();
        let (q, name) = term(rhs);
        rx.insert(name, (q, lhs.split(", ").map(term).collect()));
    }
    const LIMIT: i64 = 1_000_000_000_000;
    println!("{}", ore_for(&rx, 1));
    let (mut lo, mut hi) = (1i64, 1i64);
    while ore_for(&rx, hi) <= LIMIT { hi *= 2; }
    while lo < hi {
        let mid = (lo + hi + 1) / 2;
        if ore_for(&rx, mid) <= LIMIT { lo = mid } else { hi = mid - 1 }
    }
    println!("{}", lo);
}
