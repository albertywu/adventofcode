// Day 21: BFS distances on the infinitely tiled map. Part 2: reachable count is quadratic in k for steps = r + k*size, so fit through k=0,1,2.
use std::collections::HashMap;
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let grid: Vec<&[u8]> = data.lines().filter(|l| !l.is_empty()).map(|l| l.as_bytes()).collect();
    let n = grid.len() as i64;
    let mut start = (0i64, 0i64);
    for (r, row) in grid.iter().enumerate() {
        if let Some(c) = row.iter().position(|&b| b == b'S') {
            start = (r as i64, c as i64);
        }
    }
    const STEPS: i64 = 26501365;
    let (rem, k) = (STEPS % n, STEPS / n);
    let limit = rem + 2 * n;
    let mut dist: HashMap<(i64, i64), i64> = HashMap::new();
    dist.insert(start, 0);
    let mut frontier = vec![start];
    for d in 1..=limit {
        let mut next = Vec::new();
        for &(r, c) in &frontier {
            for q in [(r + 1, c), (r - 1, c), (r, c + 1), (r, c - 1)] {
                if !dist.contains_key(&q) && grid[q.0.rem_euclid(n) as usize][q.1.rem_euclid(n) as usize] != b'#' {
                    dist.insert(q, d);
                    next.push(q);
                }
            }
        }
        frontier = next;
    }
    let reach = |s: i64| dist.values().filter(|&&d| d <= s && d % 2 == s % 2).count() as i64;
    println!("{}", reach(64));
    let (a0, a1, a2) = (reach(rem), reach(rem + n), reach(rem + 2 * n));
    println!("{}", a0 + k * (a1 - a0) + k * (k - 1) / 2 * (a2 - 2 * a1 + a0));
}
