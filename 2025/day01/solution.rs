// Simulate the dial mod 100; part 1 counts rests at 0, part 2 counts every click that hits 0.
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let (mut pos, mut p1, mut p2) = (50i64, 0i64, 0i64);
    for line in data.split_whitespace() {
        let n: i64 = line[1..].parse().unwrap();
        let right = line.starts_with('R');
        let mut first = if right { (100 - pos) % 100 } else { pos };
        if first == 0 {
            first = 100;
        }
        if n >= first {
            p2 += 1 + (n - first) / 100;
        }
        pos = (pos + if right { n } else { -n }).rem_euclid(100);
        if pos == 0 {
            p1 += 1;
        }
    }
    println!("{}", p1);
    println!("{}", p2);
}
