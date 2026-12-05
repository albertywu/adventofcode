// Day 2: per box (l,w,h): paper = surface + smallest face; ribbon = smallest face perimeter + volume.
use std::fs;

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let (mut paper, mut ribbon) = (0u64, 0u64);
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let mut d: Vec<u64> = line.trim().split('x').map(|x| x.parse().unwrap()).collect();
        d.sort();
        let (a, b, c) = (d[0], d[1], d[2]);
        paper += 2 * (a * b + b * c + a * c) + a * b;
        ribbon += 2 * (a + b) + a * b * c;
    }
    println!("{}", paper);
    println!("{}", ribbon);
}
