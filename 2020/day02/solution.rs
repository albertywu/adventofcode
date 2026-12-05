// Day 2: parse "lo-hi c: pw"; part 1 counts letter occurrences in range, part 2 XORs two positions.
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let (mut p1, mut p2) = (0, 0);
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let parts: Vec<&str> = line.split_whitespace().collect();
        let (lo, hi) = parts[0].split_once('-').unwrap();
        let (lo, hi): (usize, usize) = (lo.parse().unwrap(), hi.parse().unwrap());
        let ch = parts[1].as_bytes()[0];
        let pw = parts[2].as_bytes();
        let cnt = pw.iter().filter(|&&b| b == ch).count();
        if cnt >= lo && cnt <= hi {
            p1 += 1;
        }
        if (pw[lo - 1] == ch) != (pw[hi - 1] == ch) {
            p2 += 1;
        }
    }
    println!("{}", p1);
    println!("{}", p2);
}
