// Walk the turns on a grid; part 2 records every visited block and stops at the first repeat.
use std::collections::HashSet;
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap().replace(',', " ");
    let (mut x, mut y, mut dx, mut dy) = (0i32, 0i32, 0i32, 1i32);
    let mut seen: HashSet<(i32, i32)> = HashSet::new();
    seen.insert((0, 0));
    let mut second: Option<i32> = None;
    for t in data.split_whitespace() {
        if t.starts_with('L') {
            let (a, b) = (-dy, dx);
            dx = a;
            dy = b;
        } else {
            let (a, b) = (dy, -dx);
            dx = a;
            dy = b;
        }
        let n: i32 = t[1..].parse().unwrap();
        for _ in 0..n {
            x += dx;
            y += dy;
            if second.is_none() {
                if seen.contains(&(x, y)) {
                    second = Some(x.abs() + y.abs());
                }
                seen.insert((x, y));
            }
        }
    }
    println!("{}", x.abs() + y.abs());
    println!("{}", second.unwrap());
}
