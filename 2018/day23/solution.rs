// Part 1: count bots within strongest bot's radius. Part 2: best-first octree subdivision keyed by
// (-bots in range, min distance to origin, size); the first unit cell popped is optimal.
use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn gap(lo: i64, hi: i64, v: i64) -> i64 {
    if v < lo { lo - v } else if v > hi { v - hi } else { 0 }
}

fn parse_nums(line: &str) -> Vec<i64> {
    let mut out = Vec::new();
    let b = line.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_digit() || (b[i] == b'-' && i + 1 < b.len() && b[i + 1].is_ascii_digit()) {
            let s = i;
            i += 1;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
            out.push(line[s..i].parse().unwrap());
        } else {
            i += 1;
        }
    }
    out
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = std::fs::read_to_string(path).unwrap();
    let bots: Vec<Vec<i64>> = text.lines().map(parse_nums).filter(|v| v.len() >= 4).collect();
    let st = bots.iter().max_by_key(|b| b[3]).unwrap().clone();
    let p1 = bots
        .iter()
        .filter(|b| (b[0] - st[0]).abs() + (b[1] - st[1]).abs() + (b[2] - st[2]).abs() <= st[3])
        .count();
    let count = |x: i64, y: i64, z: i64, s: i64| -> i64 {
        bots.iter()
            .filter(|b| gap(x, x + s - 1, b[0]) + gap(y, y + s - 1, b[1]) + gap(z, z + s - 1, b[2]) <= b[3])
            .count() as i64
    };
    let mind = |x: i64, y: i64, z: i64, s: i64| -> i64 {
        gap(x, x + s - 1, 0) + gap(y, y + s - 1, 0) + gap(z, z + s - 1, 0)
    };
    let mut ext = 0;
    for b in &bots {
        for k in 0..3 {
            ext = ext.max(b[k].abs() + b[3]);
        }
    }
    let mut size = 1i64;
    while size <= 2 * ext {
        size *= 2;
    }
    let o = -size / 2;
    let mut heap = BinaryHeap::new();
    heap.push(Reverse((-count(o, o, o, size), mind(o, o, o, size), size, o, o, o)));
    let mut p2 = 0;
    while let Some(Reverse((_, d, s, x, y, z))) = heap.pop() {
        if s == 1 {
            p2 = d;
            break;
        }
        let h = s / 2;
        for dx in [0, h] {
            for dy in [0, h] {
                for dz in [0, h] {
                    let (cx, cy, cz) = (x + dx, y + dy, z + dz);
                    heap.push(Reverse((-count(cx, cy, cz, h), mind(cx, cy, cz, h), h, cx, cy, cz)));
                }
            }
        }
    }
    println!("{}", p1);
    println!("{}", p2);
}
