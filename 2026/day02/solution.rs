// Day 2: ring of 6 colours; sum of clockwise steps, in given order and in greedy furthest-first order.
use std::env;
use std::fs;

fn step(pos: usize, c: usize) -> usize {
    let d = (c + 6 - pos) % 6;
    if d == 0 { 6 } else { d }
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let seq: Vec<usize> = text.trim().chars().map(|ch| "roygbv".find(ch).unwrap()).collect();

    let (mut pos, mut total) = (0, 0);
    for &c in &seq {
        let d = step(pos, c);
        total += d;
        pos = (pos + d) % 6;
    }
    println!("{}", total);

    let mut left = [0usize; 6];
    for &c in &seq {
        left[c] += 1;
    }
    let (mut pos, mut total) = (0, 0);
    for _ in 0..seq.len() {
        let (mut best, mut bd) = (0, 0);
        for c in 0..6 {
            if left[c] > 0 && step(pos, c) > bd {
                best = c;
                bd = step(pos, c);
            }
        }
        left[best] -= 1;
        total += bd;
        pos = (pos + bd) % 6;
    }
    println!("{}", total);
}
