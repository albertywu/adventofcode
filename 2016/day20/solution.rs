// Sort and merge blocked ranges; first gap is part 1, total gap size is part 2.
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".into());
    let data = fs::read_to_string(path).unwrap();
    let mut rs: Vec<(i64, i64)> = data
        .split_whitespace()
        .map(|l| {
            let (a, b) = l.split_once('-').unwrap();
            (a.parse().unwrap(), b.parse().unwrap())
        })
        .collect();
    rs.sort();
    let (mut nxt, mut allowed, mut first) = (0i64, 0i64, -1i64);
    for (lo, hi) in rs {
        if lo > nxt {
            if first < 0 {
                first = nxt;
            }
            allowed += lo - nxt;
        }
        nxt = nxt.max(hi + 1);
    }
    let max = 1i64 << 32;
    if nxt < max {
        if first < 0 {
            first = nxt;
        }
        allowed += max - nxt;
    }
    println!("{}", first);
    println!("{}", allowed);
}
