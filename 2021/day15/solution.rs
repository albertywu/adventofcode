// Dijkstra with a heap from top-left to bottom-right; part 2 tiles the grid 5x5 with risk wrapping 9 -> 1.
use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn lowest_risk(grid: &Vec<Vec<usize>>) -> usize {
    let (h, w) = (grid.len(), grid[0].len());
    let mut dist = vec![vec![usize::MAX; w]; h];
    dist[0][0] = 0;
    let mut pq = BinaryHeap::new();
    pq.push(Reverse((0usize, 0usize, 0usize)));
    while let Some(Reverse((d, y, x))) = pq.pop() {
        if y == h - 1 && x == w - 1 {
            return d;
        }
        if d > dist[y][x] {
            continue;
        }
        for (dy, dx) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
            let (ny, nx) = (y as i32 + dy, x as i32 + dx);
            if ny < 0 || nx < 0 || ny >= h as i32 || nx >= w as i32 {
                continue;
            }
            let (ny, nx) = (ny as usize, nx as usize);
            if d + grid[ny][nx] < dist[ny][nx] {
                dist[ny][nx] = d + grid[ny][nx];
                pq.push(Reverse((dist[ny][nx], ny, nx)));
            }
        }
    }
    0
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = std::fs::read_to_string(path).unwrap();
    let grid: Vec<Vec<usize>> = data
        .lines()
        .map(|l| l.bytes().map(|b| (b - b'0') as usize).collect())
        .collect();
    let (h, w) = (grid.len(), grid[0].len());
    let big: Vec<Vec<usize>> = (0..5 * h)
        .map(|y| (0..5 * w).map(|x| (grid[y % h][x % w] + y / h + x / w - 1) % 9 + 1).collect())
        .collect();
    println!("{}", lowest_risk(&grid));
    println!("{}", lowest_risk(&big));
}
