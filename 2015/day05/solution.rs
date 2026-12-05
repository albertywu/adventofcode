// Day 5: count strings passing two rule sets, checked with plain scans over adjacent characters.
use std::fs;

fn nice1(s: &str) -> bool {
    let b = s.as_bytes();
    let vowels = b.iter().filter(|c| b"aeiou".contains(c)).count();
    let double = b.windows(2).any(|w| w[0] == w[1]);
    let bad = ["ab", "cd", "pq", "xy"].iter().any(|p| s.contains(p));
    vowels >= 3 && double && !bad
}

fn nice2(s: &str) -> bool {
    let b = s.as_bytes();
    let pair = (0..b.len().saturating_sub(1)).any(|i| s[i + 2..].contains(&s[i..i + 2]));
    let sandwich = b.windows(3).any(|w| w[0] == w[2]);
    pair && sandwich
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let lines: Vec<&str> = text.split_whitespace().collect();
    println!("{}", lines.iter().filter(|s| nice1(s)).count());
    println!("{}", lines.iter().filter(|s| nice2(s)).count());
}
