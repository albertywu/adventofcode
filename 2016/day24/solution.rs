// BFS from each numbered location for pairwise distances, then bitmask DP (TSP) for path and return-trip.
use std::collections::VecDeque;
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".into());
    let data = fs::read_to_string(path).unwrap();
    let grid: Vec<&[u8]> = data.split_whitespace().map(|l| l.as_bytes()).collect();
    let (h, w) = (grid.len(), grid[0].len());
    let mut pts: Vec<(usize, usize)> = vec![(0, 0); 10];
    let mut n = 0;
    for (y, r) in grid.iter().enumerate() {
        for (x, &c) in r.iter().enumerate() {
            if c.is_ascii_digit() {
                pts[(c - b'0') as usize] = (x, y);
                n += 1;
            }
        }
    }
    pts.truncate(n);
    let mut d = vec![vec![0usize; n]; n];
    for i in 0..n {
        let mut dist = vec![usize::MAX; w * h];
        dist[pts[i].1 * w + pts[i].0] = 0;
        let mut q = VecDeque::from([pts[i]]);
        while let Some((x, y)) = q.pop_front() {
            for (nx, ny) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                if grid[ny][nx] != b'#' && dist[ny * w + nx] == usize::MAX {
                    dist[ny * w + nx] = dist[y * w + x] + 1;
                    q.push_back((nx, ny));
                }
            }
        }
        for j in 0..n {
            d[i][j] = dist[pts[j].1 * w + pts[j].0];
        }
    }
    let full = (1usize << n) - 1;
    let mut dp = vec![vec![usize::MAX; n]; full + 1];
    dp[1][0] = 0;
    for mask in 0..=full {
        for last in 0..n {
            let cur = dp[mask][last];
            if cur == usize::MAX {
                continue;
            }
            for nxt in 0..n {
                if mask >> nxt & 1 == 0 {
                    let m2 = mask | 1 << nxt;
                    dp[m2][nxt] = dp[m2][nxt].min(cur + d[last][nxt]);
                }
            }
        }
    }
    println!("{}", (0..n).map(|i| dp[full][i]).min().unwrap());
    println!("{}", (0..n).map(|i| dp[full][i] + d[i][0]).min().unwrap());
}
