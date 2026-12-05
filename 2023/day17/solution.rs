// Day 17: Dijkstra over (row, col, axis of last move); each step turns 90 degrees and slides lo..hi cells.
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::env;
use std::fs;

fn solve(grid: &[Vec<i32>], lo: i32, hi: i32) -> i32 {
    let (h, w) = (grid.len() as i32, grid[0].len() as i32);
    let mut done = vec![false; (h * w * 2) as usize];
    let mut pq = BinaryHeap::new();
    pq.push(Reverse((0, 0, 0, 0))); // cost, r, c, axis (0 vertical, 1 horizontal)
    pq.push(Reverse((0, 0, 0, 1)));
    while let Some(Reverse((d, r, c, ax))) = pq.pop() {
        let key = ((r * w + c) * 2 + ax) as usize;
        if done[key] {
            continue;
        }
        done[key] = true;
        if r == h - 1 && c == w - 1 {
            return d;
        }
        for sign in [-1, 1] {
            let mut cost = d;
            for k in 1..=hi {
                let (nr, nc) = if ax == 0 { (r, c + sign * k) } else { (r + sign * k, c) };
                if nr < 0 || nr >= h || nc < 0 || nc >= w {
                    break;
                }
                cost += grid[nr as usize][nc as usize];
                if k >= lo && !done[((nr * w + nc) * 2 + 1 - ax) as usize] {
                    pq.push(Reverse((cost, nr, nc, 1 - ax)));
                }
            }
        }
    }
    -1
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let grid: Vec<Vec<i32>> = data
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| l.bytes().map(|b| (b - b'0') as i32).collect())
        .collect();
    println!("{}", solve(&grid, 1, 3));
    println!("{}", solve(&grid, 4, 10));
}
