// Decompressed length without expanding: v1 skips marker data, v2 recurses into repeated data.
use std::env;
use std::fs;

fn length(s: &[u8], recurse: bool) -> u64 {
    let (mut i, mut n) = (0, 0u64);
    while i < s.len() {
        if s[i] == b'(' {
            let end = i + s[i..].iter().position(|&c| c == b')').unwrap();
            let inner = std::str::from_utf8(&s[i + 1..end]).unwrap();
            let (a, b) = inner.split_once('x').unwrap();
            let (ln, rep): (usize, u64) = (a.parse().unwrap(), b.parse().unwrap());
            i = end + 1;
            n += rep * if recurse { length(&s[i..i + ln], true) } else { ln as u64 };
            i += ln;
        } else {
            n += 1;
            i += 1;
        }
    }
    n
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let s: String = fs::read_to_string(path).unwrap().split_whitespace().collect();
    println!("{}", length(s.as_bytes(), false));
    println!("{}", length(s.as_bytes(), true));
}
