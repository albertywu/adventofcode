// Day 11: increment the password like a base-26 counter until it meets the three rules; part 2 = next after that.
use std::collections::HashSet;
use std::fs;

fn increment(p: &mut [u8]) {
    for i in (0..p.len()).rev() {
        if p[i] == b'z' {
            p[i] = b'a';
        } else {
            p[i] += 1;
            return;
        }
    }
}

fn valid(p: &[u8]) -> bool {
    if p.iter().any(|c| b"iol".contains(c)) {
        return false;
    }
    if !p.windows(3).any(|w| w[0] + 1 == w[1] && w[0] + 2 == w[2]) {
        return false;
    }
    let pairs: HashSet<u8> = p.windows(2).filter(|w| w[0] == w[1]).map(|w| w[0]).collect();
    pairs.len() >= 2
}

fn next_password(p: &[u8]) -> Vec<u8> {
    let mut q = p.to_vec();
    loop {
        increment(&mut q);
        if valid(&q) {
            return q;
        }
    }
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let p1 = next_password(text.trim().as_bytes());
    println!("{}", String::from_utf8(p1.clone()).unwrap());
    println!("{}", String::from_utf8(next_password(&p1)).unwrap());
}
