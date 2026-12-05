// Day 12: ferry navigation. Part 1 moves/turns the ship; part 2 moves a waypoint that the ship follows on F.
use std::env;
use std::fs;

// Rotate (x, y) counter-clockwise by deg (a multiple of 90).
fn rotate(mut x: i64, mut y: i64, deg: i64) -> (i64, i64) {
    for _ in 0..((deg / 90) % 4 + 4) % 4 {
        let t = x;
        x = -y;
        y = t;
    }
    (x, y)
}

fn dir(c: char) -> Option<(i64, i64)> {
    match c {
        'N' => Some((0, 1)),
        'S' => Some((0, -1)),
        'E' => Some((1, 0)),
        'W' => Some((-1, 0)),
        _ => None,
    }
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let cmds: Vec<(char, i64)> =
        text.split_whitespace().map(|l| (l.chars().next().unwrap(), l[1..].parse().unwrap())).collect();
    for part in 1..=2 {
        let (mut x, mut y) = (0i64, 0i64);
        let (mut hx, mut hy) = if part == 1 { (1, 0) } else { (10, 1) };
        for &(c, n) in &cmds {
            if let Some((dx, dy)) = dir(c) {
                if part == 1 {
                    x += dx * n;
                    y += dy * n;
                } else {
                    hx += dx * n;
                    hy += dy * n;
                }
            } else if c == 'L' {
                (hx, hy) = rotate(hx, hy, n);
            } else if c == 'R' {
                (hx, hy) = rotate(hx, hy, -n);
            } else {
                x += hx * n;
                y += hy * n;
            }
        }
        println!("{}", x.abs() + y.abs());
    }
}
