// Day 25: convert SNAFU (balanced base 5, digits = - 0 1 2) to ints, sum, and convert the total back. Part 2 is the free star.
use std::fs;

const DIGITS: &str = "=-012";

fn from_snafu(s: &str) -> i64 {
    s.chars().fold(0, |n, ch| n * 5 + DIGITS.find(ch).unwrap() as i64 - 2)
}

fn to_snafu(mut n: i64) -> String {
    let mut out = Vec::new();
    while n > 0 {
        out.push(DIGITS.as_bytes()[((n + 2) % 5) as usize]);
        n = (n + 2) / 5;
    }
    if out.is_empty() {
        return "0".into();
    }
    out.reverse();
    String::from_utf8(out).unwrap()
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let text = fs::read_to_string(path).unwrap();
    let total: i64 = text.lines().filter(|l| !l.trim().is_empty()).map(|l| from_snafu(l.trim())).sum();
    println!("{}", to_snafu(total));
    println!("*");
}
