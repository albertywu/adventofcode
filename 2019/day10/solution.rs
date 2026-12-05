// Part 1: count distinct reduced directions from each asteroid. Part 2: from the best one, sweep
// clockwise from "up", vaporizing the nearest asteroid per direction each rotation; take the 200th.
use std::collections::{HashMap, HashSet};
use std::f64::consts::PI;

type Pt = (i32, i32);

fn gcd(a: i32, b: i32) -> i32 {
    if b == 0 { a } else { gcd(b, a % b) }
}

fn direction(a: Pt, b: Pt) -> Pt {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let g = gcd(dx.abs(), dy.abs());
    (dx / g, dy / g)
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = std::fs::read_to_string(path).unwrap();
    let mut rocks: Vec<Pt> = vec![];
    for (y, row) in text.split_whitespace().enumerate() {
        for (x, c) in row.chars().enumerate() {
            if c == '#' {
                rocks.push((x as i32, y as i32));
            }
        }
    }
    let mut best = rocks[0];
    let mut best_count = 0;
    for &a in &rocks {
        let seen: HashSet<Pt> = rocks.iter().filter(|&&b| b != a).map(|&b| direction(a, b)).collect();
        if seen.len() > best_count {
            best_count = seen.len();
            best = a;
        }
    }
    println!("{}", best_count);

    let mut by_dir: HashMap<Pt, Vec<Pt>> = HashMap::new();
    for &b in rocks.iter().filter(|&&b| b != best) {
        by_dir.entry(direction(best, b)).or_default().push(b);
    }
    let dist = |b: &Pt| (b.0 - best.0).abs() + (b.1 - best.1).abs();
    for list in by_dir.values_mut() {
        list.sort_by_key(|b| std::cmp::Reverse(dist(b))); // nearest last
    }
    let angle = |d: &Pt| ((d.0 as f64).atan2(-d.1 as f64) + 2.0 * PI) % (2.0 * PI);
    let mut order: Vec<Pt> = by_dir.keys().copied().collect();
    order.sort_by(|p, q| angle(p).partial_cmp(&angle(q)).unwrap());
    let mut count = 0;
    loop {
        for d in &order {
            if let Some((x, y)) = by_dir.get_mut(d).unwrap().pop() {
                count += 1;
                if count == 200 {
                    println!("{}", x * 100 + y);
                    return;
                }
            }
        }
    }
}
