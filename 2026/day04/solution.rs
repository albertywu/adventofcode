// Day 4: smallest period p such that, within each residue class mod p, all non-'?' characters agree.
// Part 1 sums the period of every line; part 2 takes the period of all lines joined.
use std::env;
use std::fs;

fn period(s: &[u8]) -> usize {
    let n = s.len();
    for p in 1..=n {
        let mut seen = vec![0u8; p];
        let mut ok = true;
        for (i, &ch) in s.iter().enumerate() {
            if ch == b'?' {
                continue;
            }
            let k = i % p;
            if seen[k] == 0 {
                seen[k] = ch;
            } else if seen[k] != ch {
                ok = false;
                break;
            }
        }
        if ok {
            return p;
        }
    }
    n
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let lines: Vec<&str> = text.split_whitespace().collect();
    let sum: usize = lines.iter().map(|l| period(l.as_bytes())).sum();
    println!("{}", sum);
    println!("{}", period(lines.concat().as_bytes()));
}
