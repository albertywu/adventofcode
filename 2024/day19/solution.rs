// DP over prefixes: ways[i] = number of ways to tile design[:i]; part 1 counts ways > 0, part 2 sums ways.
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let (head, body) = text.trim().split_once("\n\n").unwrap();
    let towels: Vec<&str> = head.split(", ").collect();
    let (mut p1, mut p2) = (0, 0u64);
    for d in body.lines() {
        let d = d.as_bytes();
        let mut w = vec![0u64; d.len() + 1];
        w[0] = 1;
        for i in 1..=d.len() {
            for t in &towels {
                let n = t.len();
                if n <= i && &d[i - n..i] == t.as_bytes() {
                    w[i] += w[i - n];
                }
            }
        }
        if w[d.len()] > 0 {
            p1 += 1;
        }
        p2 += w[d.len()];
    }
    println!("{}\n{}", p1, p2);
}
