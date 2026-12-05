// Day 13: mirror lines. Count mismatching cells across each candidate line; part 1 wants 0, part 2 exactly 1.
use std::env;
use std::fs;

fn summarize(g: &[Vec<u8>], want: usize) -> usize {
    let (h, w) = (g.len(), g[0].len());
    for r in 1..h {
        let mut bad = 0;
        for k in 0..r.min(h - r) {
            for c in 0..w {
                if g[r - 1 - k][c] != g[r + k][c] {
                    bad += 1;
                }
            }
        }
        if bad == want {
            return 100 * r;
        }
    }
    for c in 1..w {
        let mut bad = 0;
        for k in 0..c.min(w - c) {
            for y in 0..h {
                if g[y][c - 1 - k] != g[y][c + k] {
                    bad += 1;
                }
            }
        }
        if bad == want {
            return c;
        }
    }
    0
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let (mut p1, mut p2) = (0, 0);
    for b in data.trim().split("\n\n") {
        let g: Vec<Vec<u8>> = b.lines().map(|l| l.bytes().collect()).collect();
        p1 += summarize(&g, 0);
        p2 += summarize(&g, 1);
    }
    println!("{}\n{}", p1, p2);
}
