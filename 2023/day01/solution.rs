// Day 1: first/last digit per line; part 2 also accepts spelled-out digits (overlaps allowed).
use std::fs;

const W: [&str; 9] = ["one", "two", "three", "four", "five", "six", "seven", "eight", "nine"];

fn val(line: &str, words: bool) -> u32 {
    let b = line.as_bytes();
    let mut ds = vec![];
    for i in 0..b.len() {
        if b[i].is_ascii_digit() {
            ds.push((b[i] - b'0') as u32);
        } else if words {
            for (k, w) in W.iter().enumerate() {
                if line[i..].starts_with(w) {
                    ds.push(k as u32 + 1);
                }
            }
        }
    }
    if ds.is_empty() { 0 } else { ds[0] * 10 + ds[ds.len() - 1] }
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let data = fs::read_to_string(path).unwrap();
    let (mut a, mut b) = (0, 0);
    for l in data.split_whitespace() {
        a += val(l, false);
        b += val(l, true);
    }
    println!("{}\n{}", a, b);
}
