// Part 1: forward/down/up move position directly. Part 2: down/up change aim, forward also changes depth by aim*x.
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let (mut h, mut d, mut h2, mut d2, mut aim) = (0i64, 0i64, 0i64, 0i64, 0i64);
    for l in text.lines() {
        let mut it = l.split_whitespace();
        let (c, x) = match (it.next(), it.next()) {
            (Some(c), Some(x)) => (c, x.parse::<i64>().unwrap()),
            _ => continue,
        };
        match c {
            "forward" => { h += x; h2 += x; d2 += aim * x; }
            "down" => { d += x; aim += x; }
            _ => { d -= x; aim -= x; }
        }
    }
    println!("{}", h * d);
    println!("{}", h2 * d2);
}
