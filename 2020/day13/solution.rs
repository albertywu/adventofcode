// Part 1: min wait over buses. Part 2: sieve - extend timestamp by the running lcm until each bus lines up.
use std::fs;

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let data = fs::read_to_string(path).unwrap();
    let lines: Vec<&str> = data.lines().collect();
    let t0: i64 = lines[0].parse().unwrap();
    let buses: Vec<(i64, i64)> = lines[1]
        .split(',')
        .enumerate()
        .filter(|(_, f)| *f != "x")
        .map(|(i, f)| (i as i64, f.parse().unwrap()))
        .collect();
    let (w, b) = buses.iter().map(|&(_, b)| ((b - t0 % b) % b, b)).min().unwrap();
    println!("{}", w * b);
    let (mut t, mut step) = (0i64, 1i64);
    for &(off, b) in &buses {
        while (t + off) % b != 0 {
            t += step;
        }
        step *= b;
    }
    println!("{}", t);
}
