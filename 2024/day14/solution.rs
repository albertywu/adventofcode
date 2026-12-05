// Part 1: advance 100 s with modular wrap and multiply quadrant counts.
// Part 2: the tree appears at the first second when every robot stands on its own tile.
use std::collections::HashSet;
use std::env;
use std::fs;

fn md(a: i64, m: i64) -> i64 {
    ((a % m) + m) % m
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let robots: Vec<Vec<i64>> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            l.split(|c: char| !(c.is_ascii_digit() || c == '-'))
                .filter(|s| !s.is_empty())
                .map(|s| s.parse().unwrap())
                .collect()
        })
        .collect();
    let (w, h) = if robots.len() == 12 { (11, 7) } else { (101, 103) };
    let mut q = [0i64; 4];
    for r in &robots {
        let (px, py) = (md(r[0] + r[2] * 100, w), md(r[1] + r[3] * 100, h));
        if px != w / 2 && py != h / 2 {
            q[((px > w / 2) as usize) * 2 + (py > h / 2) as usize] += 1;
        }
    }
    println!("{}", q[0] * q[1] * q[2] * q[3]);
    let mut ans = -1;
    for t in 1..=w * h {
        let seen: HashSet<(i64, i64)> = robots.iter().map(|r| (md(r[0] + r[2] * t, w), md(r[1] + r[3] * t, h))).collect();
        if seen.len() == robots.len() {
            ans = t;
            break;
        }
    }
    println!("{}", ans);
}
