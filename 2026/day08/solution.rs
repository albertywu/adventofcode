//! Step N appends the N letters starting at the Nth letter, reversed, so after step N the
//! string has L0 + N(N+1)/2 letters. A letter at any index can be traced back to the earlier
//! letter it was copied from without building the string.
use std::env;
use std::fs;

const SHIFT: i64 = 100_000_000_000_000; // part 2 offset to the password start

fn field(text: &str, key: &str) -> String {
    let line = text.lines().find(|l| l.starts_with(key)).expect("missing field");
    line[key.len()..].trim().to_string()
}

/// The letter at 0-based index i of the fully extended string.
fn letter(seed: &[u8], mut i: i64) -> u8 {
    let l0 = seed.len() as i64;
    while i >= l0 {
        let t = i - l0;
        let mut n = ((((8 * t + 1) as f64).sqrt() - 1.0) / 2.0) as i64; // smallest n with n(n+1)/2 > t
        while n * (n + 1) / 2 <= t {
            n += 1;
        }
        while n > 0 && (n - 1) * n / 2 > t {
            n -= 1;
        }
        let k = t - (n - 1) * n / 2; // offset within the n letters appended at step n
        i = (n - 1) + (n - 1 - k); // they are letters n-1 .. 2n-2, reversed
    }
    seed[i as usize]
}

fn password(seed: &[u8], start: i64, length: i64) -> String {
    (0..length).map(|j| letter(seed, start - 1 + j) as char).collect()
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let text = fs::read_to_string(args.get(1).map(String::as_str).unwrap_or("input.txt")).expect("read input");
    let seed = field(&text, "Seed:");
    let start: i64 = field(&text, "Password start:").parse().unwrap();
    let length: i64 = field(&text, "Password length:").parse().unwrap();
    println!("{}", password(seed.as_bytes(), start, length));
    println!("{}", password(seed.as_bytes(), start + SHIFT, length));
}
