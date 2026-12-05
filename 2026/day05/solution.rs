// Day 5: BFS over microwave display values. Part 1: everything within 3 presses; part 2: closure with a 4-digit cap.
use std::collections::HashSet;
use std::env;
use std::fs;

fn press(v: i64, b: &str) -> i64 {
    if b == "oct" {
        return format!("{:o}", v).parse().unwrap();
    }
    if b == "bksp" {
        let s = v.to_string();
        let t = &s[..s.len() - 1];
        return if t.is_empty() { 0 } else { t.parse().unwrap() };
    }
    if let Some(n) = b.strip_prefix('*') {
        return v * n.parse::<i64>().unwrap();
    }
    if let Some(n) = b.strip_prefix('/') {
        return v / n.parse::<i64>().unwrap();
    }
    if let Some((a, c)) = b.split_once("->") {
        return v.to_string().replace(a, c).parse().unwrap();
    }
    if v == 0 { b.parse().unwrap() } else { format!("{}{}", v, b).parse().unwrap() }
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let mut buttons: Vec<&str> = Vec::new();
    let mut rest = text.as_str();
    while let Some(i) = rest.find('[') {
        let j = rest[i..].find(']').unwrap() + i;
        buttons.push(&rest[i + 1..j]);
        rest = &rest[j + 1..];
    }

    let mut seen: HashSet<i64> = HashSet::from([0]);
    let mut cur: HashSet<i64> = HashSet::from([0]);
    for _ in 0..3 {
        cur = cur.iter().flat_map(|&v| buttons.iter().map(move |b| press(v, b))).collect();
        seen.extend(cur.iter().copied());
    }
    println!("{}", seen.iter().sum::<i64>());

    let mut seen: HashSet<i64> = HashSet::from([0]);
    let mut todo = vec![0i64];
    while let Some(v) = todo.pop() {
        for b in &buttons {
            let w = press(v, b);
            if w > 9999 {
                continue; // would exceed four digits: button does nothing
            }
            if seen.insert(w) {
                todo.push(w);
            }
        }
    }
    println!("{}", seen.iter().sum::<i64>());
}
