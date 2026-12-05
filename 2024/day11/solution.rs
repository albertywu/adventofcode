// Count stones per value in a HashMap; each blink maps counts to new values (order is irrelevant).
use std::collections::HashMap;
use std::env;
use std::fs;

fn blink(c: &HashMap<u64, u64>) -> HashMap<u64, u64> {
    let mut n: HashMap<u64, u64> = HashMap::new();
    for (&v, &k) in c {
        let s = v.to_string();
        if v == 0 {
            *n.entry(1).or_insert(0) += k;
        } else if s.len() % 2 == 0 {
            let h = s.len() / 2;
            *n.entry(s[..h].parse().unwrap()).or_insert(0) += k;
            *n.entry(s[h..].parse().unwrap()).or_insert(0) += k;
        } else {
            *n.entry(v * 2024).or_insert(0) += k;
        }
    }
    n
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let mut c: HashMap<u64, u64> = HashMap::new();
    for f in data.split_whitespace() {
        *c.entry(f.parse().unwrap()).or_insert(0) += 1;
    }
    for _ in 0..25 {
        c = blink(&c);
    }
    println!("{}", c.values().sum::<u64>());
    for _ in 0..50 {
        c = blink(&c);
    }
    println!("{}", c.values().sum::<u64>());
}
