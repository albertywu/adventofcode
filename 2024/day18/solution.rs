// Part 1: BFS after the first 1024 bytes fall. Part 2: binary search for the first byte that cuts off the exit.
use std::collections::VecDeque;
use std::env;
use std::fs;

fn steps(bytes: &[(i32, i32)], n: i32, k: usize) -> Option<i32> {
    let mut blocked = vec![false; (n * n) as usize];
    for &(x, y) in &bytes[..k] {
        blocked[(y * n + x) as usize] = true;
    }
    let mut seen = vec![false; (n * n) as usize];
    seen[0] = true;
    let mut q = VecDeque::from([(0, 0, 0)]);
    while let Some((x, y, d)) = q.pop_front() {
        if x == n - 1 && y == n - 1 {
            return Some(d);
        }
        for (nx, ny) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
            if nx >= 0 && nx < n && ny >= 0 && ny < n {
                let key = (ny * n + nx) as usize;
                if !blocked[key] && !seen[key] {
                    seen[key] = true;
                    q.push_back((nx, ny, d + 1));
                }
            }
        }
    }
    None
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let bytes: Vec<(i32, i32)> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let (a, b) = l.split_once(',').unwrap();
            (a.trim().parse().unwrap(), b.trim().parse().unwrap())
        })
        .collect();
    let (n, k) = if bytes.len() < 100 { (7, 12) } else { (71, 1024) };
    println!("{}", steps(&bytes, n, k).unwrap());
    let (mut lo, mut hi) = (0usize, bytes.len()); // steps(lo) reachable, steps(hi) unreachable
    while hi - lo > 1 {
        let mid = (lo + hi) / 2;
        if steps(&bytes, n, mid).is_none() {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    println!("{},{}", bytes[hi - 1].0, bytes[hi - 1].1);
}
