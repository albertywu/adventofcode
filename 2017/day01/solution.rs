// Sum digits equal to the digit `step` ahead (circular): step 1 for part 1, len/2 for part 2.
use std::env;
use std::fs;

fn solve(s: &[u8], step: usize) -> u32 {
    let n = s.len();
    (0..n).filter(|&i| s[i] == s[(i + step) % n]).map(|i| (s[i] - b'0') as u32).sum()
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let s = text.trim().as_bytes();
    println!("{}", solve(s, 1));
    println!("{}", solve(s, s.len() / 2));
}
