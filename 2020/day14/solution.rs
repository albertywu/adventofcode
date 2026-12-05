// Emulate both decoders; v2 enumerates all submasks of the floating bits.
use std::collections::HashMap;
use std::fs;

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let data = fs::read_to_string(path).unwrap();
    let mut mem1: HashMap<u64, u64> = HashMap::new();
    let mut mem2: HashMap<u64, u64> = HashMap::new();
    let (mut ones, mut fl) = (0u64, 0u64);
    for line in data.lines() {
        if let Some(m) = line.strip_prefix("mask = ") {
            ones = u64::from_str_radix(&m.replace('X', "0"), 2).unwrap();
            fl = u64::from_str_radix(&m.replace('1', "0").replace('X', "1"), 2).unwrap();
        } else if !line.is_empty() {
            let (l, r) = line.split_once("] = ").unwrap();
            let a: u64 = l[4..].parse().unwrap();
            let v: u64 = r.parse().unwrap();
            mem1.insert(a, (v & fl) | ones);
            let base = (a | ones) & !fl;
            let mut s = fl;
            loop {
                mem2.insert(base | s, v);
                if s == 0 {
                    break;
                }
                s = (s - 1) & fl;
            }
        }
    }
    println!("{}", mem1.values().sum::<u64>());
    println!("{}", mem2.values().sum::<u64>());
}
