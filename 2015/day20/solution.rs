// Sieve: each elf adds presents to its multiples; find first house reaching target.
use std::env;
use std::fs;

fn solve(t: usize, per: usize, limit: usize) -> usize {
    let n = t / per + 1;
    let mut h = vec![0usize; n + 1];
    for e in 1..=n {
        let end = if limit > 0 { n.min(e * limit) } else { n };
        let mut k = e;
        while k <= end {
            h[k] += e * per;
            k += e;
        }
    }
    (1..=n).find(|&i| h[i] >= t).unwrap()
}

fn main() {
    let p = env::args().nth(1).unwrap_or("input.txt".to_string());
    let t: usize = fs::read_to_string(p).unwrap().trim().parse().unwrap();
    println!("{}", solve(t, 10, 0));
    println!("{}", solve(t, 11, 50));
}
