// Walk the spiral square by square. Part 1: Manhattan distance of square n. Part 2: neighbour-sum values until > n.
use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let n: i64 = fs::read_to_string(path).unwrap().trim().parse().unwrap();
    let mut seen: HashSet<(i64, i64)> = HashSet::new();
    let mut vals: HashMap<(i64, i64), i64> = HashMap::new();
    seen.insert((0, 0));
    vals.insert((0, 0), 1);
    let (mut x, mut y, mut dx, mut dy) = (0i64, 0i64, 1i64, 0i64);
    let mut p1: Option<i64> = if n == 1 { Some(0) } else { None };
    let mut p2: Option<i64> = None;
    let mut i = 2;
    while p1.is_none() || p2.is_none() {
        x += dx;
        y += dy;
        seen.insert((x, y));
        let mut v = 0;
        for a in -1..=1 {
            for b in -1..=1 {
                v += vals.get(&(x + a, y + b)).copied().unwrap_or(0);
            }
        }
        vals.insert((x, y), v);
        if i == n {
            p1 = Some(x.abs() + y.abs());
        }
        if p2.is_none() && v > n {
            p2 = Some(v);
        }
        let (ldx, ldy) = (-dy, dx); // turn left if that square is free
        if !seen.contains(&(x + ldx, y + ldy)) {
            dx = ldx;
            dy = ldy;
        }
        i += 1;
    }
    println!("{}", p1.unwrap());
    println!("{}", p2.unwrap());
}
