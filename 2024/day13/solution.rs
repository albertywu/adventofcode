// Each machine is a 2x2 linear system solved with Cramer's rule; keep non-negative integer solutions.
use std::env;
use std::fs;

fn cost(m: [i64; 6], limit: i64) -> i64 {
    let [ax, ay, bx, by, px, py] = m;
    let det = ax * by - ay * bx;
    if det == 0 {
        return 0;
    }
    let (n1, n2) = (px * by - py * bx, ax * py - ay * px);
    if n1 % det != 0 || n2 % det != 0 {
        return 0;
    }
    let (na, nb) = (n1 / det, n2 / det);
    if na < 0 || nb < 0 || (limit > 0 && (na > limit || nb > limit)) {
        return 0;
    }
    3 * na + nb
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let off: i64 = 10_000_000_000_000;
    let (mut p1, mut p2) = (0i64, 0i64);
    for blk in text.trim().split("\n\n") {
        let mut v = [0i64; 6];
        let mut k = 0;
        for tok in blk.split(|c: char| !c.is_ascii_digit()).filter(|s| !s.is_empty()) {
            v[k] = tok.parse().unwrap();
            k += 1;
        }
        p1 += cost(v, 100);
        let mut w = v;
        w[4] += off;
        w[5] += off;
        p2 += cost(w, 0);
    }
    println!("{}\n{}", p1, p2);
}
