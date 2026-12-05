// Dijkstra over (cell, direction) states from S and, on the reversed graph, from E.
// Part 2 counts tiles whose forward + backward distance sums to the best score.
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet};
use std::env;
use std::fs;

const DIRS: [(i32, i32); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];
const INF: i64 = 1 << 60;

fn dijkstra(g: &[Vec<u8>], starts: &[(usize, usize, usize)], reverse: bool) -> Vec<i64> {
    let (h, w) = (g.len(), g[0].len());
    let mut dist = vec![INF; h * w * 4];
    let mut pq = BinaryHeap::new();
    for &(y, x, d) in starts {
        pq.push(Reverse((0i64, y, x, d)));
    }
    while let Some(Reverse((c, y, x, d))) = pq.pop() {
        let k = (y * w + x) * 4 + d;
        if dist[k] != INF {
            continue;
        }
        dist[k] = c;
        let (mut dy, mut dx) = DIRS[d];
        if reverse {
            dy = -dy;
            dx = -dx;
        }
        let (ny, nx) = ((y as i32 + dy) as usize, (x as i32 + dx) as usize);
        if g[ny][nx] != b'#' {
            pq.push(Reverse((c + 1, ny, nx, d)));
        }
        pq.push(Reverse((c + 1000, y, x, (d + 1) % 4)));
        pq.push(Reverse((c + 1000, y, x, (d + 3) % 4)));
    }
    dist
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let g: Vec<Vec<u8>> = text.split_whitespace().map(|l| l.bytes().collect()).collect();
    let w = g[0].len();
    let (mut s, mut e) = ((0, 0), (0, 0));
    for (y, row) in g.iter().enumerate() {
        for (x, &ch) in row.iter().enumerate() {
            if ch == b'S' {
                s = (y, x);
            } else if ch == b'E' {
                e = (y, x);
            }
        }
    }
    let fwd = dijkstra(&g, &[(s.0, s.1, 0)], false);
    let best = (0..4).map(|d| fwd[(e.0 * w + e.1) * 4 + d]).min().unwrap();
    let ends: Vec<_> = (0..4).map(|d| (e.0, e.1, d)).collect();
    let bwd = dijkstra(&g, &ends, true);
    let mut tiles = HashSet::new();
    for k in 0..fwd.len() {
        if fwd[k] < INF && bwd[k] < INF && fwd[k] + bwd[k] == best {
            tiles.insert(k / 4);
        }
    }
    println!("{}\n{}", best, tiles.len());
}
