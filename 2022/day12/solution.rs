// One BFS from E walking downhill in reverse (can step to neighbor if its height >= current-1): p1 = distance to S, p2 = nearest 'a'.
use std::collections::VecDeque;
use std::env;
use std::fs;

fn height(ch: u8) -> i32 {
    match ch {
        b'S' => b'a' as i32,
        b'E' => b'z' as i32,
        _ => ch as i32,
    }
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let g: Vec<&[u8]> = data.lines().filter(|l| !l.is_empty()).map(|l| l.as_bytes()).collect();
    let (rows, cols) = (g.len(), g[0].len());
    let (mut s, mut e) = ((0, 0), (0, 0));
    for r in 0..rows {
        for c in 0..cols {
            if g[r][c] == b'S' { s = (r, c); }
            if g[r][c] == b'E' { e = (r, c); }
        }
    }
    let mut dist = vec![vec![-1i32; cols]; rows];
    dist[e.0][e.1] = 0;
    let mut q = VecDeque::from([e]);
    let (mut p1, mut p2) = (-1, -1);
    while let Some((r, c)) = q.pop_front() {
        let h = height(g[r][c]);
        if (r, c) == s { p1 = dist[r][c]; }
        if p2 < 0 && h == b'a' as i32 { p2 = dist[r][c]; }
        for (dr, dc) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
            let (nr, nc) = (r as i32 + dr, c as i32 + dc);
            if nr < 0 || nc < 0 || nr >= rows as i32 || nc >= cols as i32 { continue; }
            let (nr, nc) = (nr as usize, nc as usize);
            if dist[nr][nc] < 0 && height(g[nr][nc]) >= h - 1 {
                dist[nr][nc] = dist[r][c] + 1;
                q.push_back((nr, nc));
            }
        }
    }
    println!("{}", p1);
    println!("{}", p2);
}
