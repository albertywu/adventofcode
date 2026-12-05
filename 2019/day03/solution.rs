// Record first-visit step counts of wire 1 in a HashMap, walk wire 2 and look up crossings.
use std::collections::HashMap;

fn walk(path: &str, mut visit: impl FnMut((i32, i32), i32)) {
    let (mut x, mut y, mut s) = (0, 0, 0);
    for tok in path.split(',') {
        let (dx, dy) = match &tok[..1] {
            "R" => (1, 0),
            "L" => (-1, 0),
            "U" => (0, 1),
            _ => (0, -1),
        };
        for _ in 0..tok[1..].parse::<i32>().unwrap() {
            x += dx;
            y += dy;
            s += 1;
            visit((x, y), s);
        }
    }
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = std::fs::read_to_string(path).unwrap();
    let lines: Vec<&str> = text.split_whitespace().collect();
    let mut first: HashMap<(i32, i32), i32> = HashMap::new();
    walk(lines[0], |p, s| {
        first.entry(p).or_insert(s);
    });
    let (mut best1, mut best2) = (i32::MAX, i32::MAX);
    walk(lines[1], |p, s| {
        if let Some(f) = first.get(&p) {
            best1 = best1.min(p.0.abs() + p.1.abs());
            best2 = best2.min(f + s);
        }
    });
    println!("{}\n{}", best1, best2);
}
