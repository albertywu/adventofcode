// Simulate enough ticks for the swarm to settle; part 1 = closest particle at the end, part 2 = survivors after collisions.
use std::collections::HashMap;
use std::fs;

type P = [i64; 9];

fn step(p: &mut P) {
    p[3] += p[6];
    p[4] += p[7];
    p[5] += p[8];
    p[0] += p[3];
    p[1] += p[4];
    p[2] += p[5];
}

fn dist(p: &P) -> i64 {
    p[0].abs() + p[1].abs() + p[2].abs()
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let mut ps: Vec<P> = Vec::new();
    for l in text.lines().filter(|l| !l.trim().is_empty()) {
        let mut p: P = [0; 9];
        let mut n = 0;
        let mut cur = String::new();
        for c in l.chars().chain(std::iter::once(' ')) {
            if c.is_ascii_digit() || (c == '-' && cur.is_empty()) {
                cur.push(c);
            } else if !cur.is_empty() {
                p[n] = cur.parse().unwrap();
                n += 1;
                cur.clear();
            }
        }
        ps.push(p);
    }
    let ticks = 1000;
    let mut a = ps.clone();
    for _ in 0..ticks {
        a.iter_mut().for_each(step);
    }
    let mut best = 0;
    for i in 0..a.len() {
        if dist(&a[i]) < dist(&a[best]) {
            best = i;
        }
    }
    println!("{}", best);
    let mut b = ps.clone();
    for _ in 0..ticks {
        let mut seen: HashMap<(i64, i64, i64), u32> = HashMap::new();
        for p in &b {
            *seen.entry((p[0], p[1], p[2])).or_insert(0) += 1;
        }
        b.retain(|p| seen[&(p[0], p[1], p[2])] == 1);
        b.iter_mut().for_each(step);
    }
    println!("{}", b.len());
}
