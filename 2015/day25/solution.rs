// Cell (r,c) is the n-th code along diagonals; code = 20151125 * 252533^(n-1) mod 33554393.
use std::fs;

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let nums: Vec<u64> = text
        .split(|ch: char| !ch.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .map(|s| s.parse().unwrap())
        .collect();
    let (r, c) = (nums[0], nums[1]);
    const M: u64 = 33554393;
    let d = r + c - 1;
    let mut e = d * (d - 1) / 2 + c - 1;
    let (mut b, mut p) = (252533u64, 1u64);
    while e > 0 {
        if e & 1 == 1 {
            p = p * b % M;
        }
        b = b * b % M;
        e >>= 1;
    }
    println!("{}", 20151125 * p % M);
    println!("*");
}
