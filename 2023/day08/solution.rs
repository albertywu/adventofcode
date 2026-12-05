// Day 8: follow L/R instructions through a node graph. Part 2: each ghost's cycle length to a Z node; answer = LCM.
use std::collections::HashMap;
use std::fs;

fn gcd(a: u64, b: u64) -> u64 { if b == 0 { a } else { gcd(b, a % b) } }

fn steps(g: &HashMap<&str, (&str, &str)>, ins: &[u8], start: &str, done: impl Fn(&str) -> bool) -> u64 {
    let (mut node, mut n) = (start, 0usize);
    while !done(node) {
        let (l, r) = g[node];
        node = if ins[n % ins.len()] == b'L' { l } else { r };
        n += 1;
    }
    n as u64
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let data = fs::read_to_string(path).unwrap();
    let (ins, rest) = data.trim().split_once("\n\n").unwrap();
    let mut g = HashMap::new();
    for l in rest.lines() {
        let (a, b) = l.split_once(" = ").unwrap();
        let (x, y) = b.trim_matches(|c| c == '(' || c == ')').split_once(", ").unwrap();
        g.insert(a, (x, y));
    }
    let ins = ins.as_bytes();
    let p1 = if g.contains_key("AAA") { steps(&g, ins, "AAA", |s| s == "ZZZ") } else { 0 };
    let mut l = 1u64;
    for k in g.keys().filter(|k| k.ends_with('A')) {
        let n = steps(&g, ins, k, |s| s.ends_with('Z'));
        l = l / gcd(l, n) * n;
    }
    println!("{}\n{}", p1, l);
}
