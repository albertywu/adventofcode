// Pairs "a-b,c-d": p1 counts fully-contained ranges, p2 counts any overlap.
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let (mut p1, mut p2) = (0, 0);
    for line in data.lines().filter(|l| !l.is_empty()) {
        let v: Vec<i64> = line
            .split(|c: char| !c.is_ascii_digit())
            .map(|x| x.parse().unwrap())
            .collect();
        let (a, b, c, d) = (v[0], v[1], v[2], v[3]);
        if (a <= c && d <= b) || (c <= a && b <= d) {
            p1 += 1;
        }
        if a <= d && c <= b {
            p2 += 1;
        }
    }
    println!("{}", p1);
    println!("{}", p2);
}
