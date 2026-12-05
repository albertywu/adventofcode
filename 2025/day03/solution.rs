// Greedy: pick the largest possible subsequence of k digits (2 for part 1, 12 for part 2) per bank.
use std::env;
use std::fs;

fn best(line: &[u8], k: usize) -> u64 {
    let (mut out, mut start) = (0u64, 0usize);
    for i in 0..k {
        let end = line.len() - (k - i - 1);
        let mut bi = start;
        for j in start..end {
            if line[j] > line[bi] {
                bi = j;
            }
        }
        out = out * 10 + (line[bi] - b'0') as u64;
        start = bi + 1;
    }
    out
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    for k in [2, 12] {
        let sum: u64 = data.split_whitespace().map(|l| best(l.as_bytes(), k)).sum();
        println!("{}", sum);
    }
}
