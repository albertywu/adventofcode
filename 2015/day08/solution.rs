// Day 8: part 1 = code length minus decoded length; part 2 = re-encoded length minus code length.
use std::fs;

fn decoded_len(s: &str) -> usize {
    let body = &s.as_bytes()[1..s.len() - 1];
    let (mut i, mut n) = (0, 0);
    while i < body.len() {
        i += if body[i] == b'\\' { if body[i + 1] == b'x' { 4 } else { 2 } } else { 1 };
        n += 1;
    }
    n
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let (mut p1, mut p2) = (0, 0);
    for s in text.split_whitespace() {
        p1 += s.len() - decoded_len(s);
        p2 += 2 + s.chars().filter(|&c| c == '"' || c == '\\').count();
    }
    println!("{}", p1);
    println!("{}", p2);
}
