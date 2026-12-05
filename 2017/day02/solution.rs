// Part 1: sum of (max-min) per row. Part 2: sum of a/b for the unique pair in each row where b divides a.
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let (mut p1, mut p2) = (0i64, 0i64);
    for line in text.lines() {
        let r: Vec<i64> = line.split_whitespace().map(|x| x.parse().unwrap()).collect();
        if r.is_empty() {
            continue;
        }
        p1 += r.iter().max().unwrap() - r.iter().min().unwrap();
        for &a in &r {
            for &b in &r {
                if a != b && a % b == 0 {
                    p2 += a / b;
                }
            }
        }
    }
    println!("{}", p1);
    println!("{}", p2);
}
