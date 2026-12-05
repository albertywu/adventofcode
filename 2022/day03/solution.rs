// Priority of the item common to both rucksack halves (p1) / to each group of three rucksacks (p2).
use std::env;
use std::fs;

fn prio(c: u8) -> i64 {
    if c >= b'a' { (c - 96) as i64 } else { (c - 38) as i64 }
}

fn common(strs: &[&str]) -> i64 {
    for c in strs[0].bytes() {
        if strs[1..].iter().all(|s| s.as_bytes().contains(&c)) {
            return prio(c);
        }
    }
    0
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let lines: Vec<&str> = data.lines().filter(|l| !l.is_empty()).collect();
    let mut p1 = 0;
    for l in &lines {
        let h = l.len() / 2;
        p1 += common(&[&l[..h], &l[h..]]);
    }
    let mut p2 = 0;
    for g in lines.chunks(3) {
        p2 += common(g);
    }
    println!("{}", p1);
    println!("{}", p2);
}
