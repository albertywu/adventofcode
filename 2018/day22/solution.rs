// Erosion levels computed on a dense grid. Part 1: sum of region types in the target rectangle.
// Part 2: A* over (x, y, tool); tool t is allowed in a region of type k iff t != k
// (0 = neither, 1 = torch, 2 = climbing gear; types 0 rocky, 1 wet, 2 narrow).
// The grid is capped at `cap`; any state outside costs >= cap to reach, so if the answer is
// <= cap the cap cannot have mattered, otherwise the cap is doubled and the search repeated.
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::fs;

fn build(depth: usize, n: usize, tx: usize, ty: usize) -> Vec<Vec<usize>> {
    let mut ero = vec![vec![0usize; n]; n];
    let mut typ = vec![vec![0usize; n]; n];
    for y in 0..n {
        for x in 0..n {
            let gi = if (x == 0 && y == 0) || (x == tx && y == ty) {
                0
            } else if y == 0 {
                x * 16807
            } else if x == 0 {
                y * 48271
            } else {
                ero[y][x - 1] * ero[y - 1][x]
            };
            ero[y][x] = (gi + depth) % 20183;
            typ[y][x] = ero[y][x] % 3;
        }
    }
    typ
}

fn search(typ: &[Vec<usize>], n: usize, tx: usize, ty: usize) -> Option<usize> {
    let h = |x: usize, y: usize, t: usize| x.abs_diff(tx) + y.abs_diff(ty) + if t != 1 { 7 } else { 0 };
    let idx = |x: usize, y: usize, t: usize| (y * n + x) * 3 + t;
    let mut best = vec![usize::MAX; n * n * 3];
    best[idx(0, 0, 1)] = 0;
    let mut pq = BinaryHeap::new();
    pq.push(Reverse((h(0, 0, 1), 0usize, 0usize, 0usize, 1usize)));
    while let Some(Reverse((_, g, x, y, t))) = pq.pop() {
        if x == tx && y == ty && t == 1 {
            return Some(g);
        }
        if best[idx(x, y, t)] < g {
            continue;
        }
        let mut nxt = vec![(x, y, 3 - t - typ[y][x], g + 7)];
        for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (x as i32 + dx, y as i32 + dy);
            if nx >= 0 && (nx as usize) < n && ny >= 0 && (ny as usize) < n && t != typ[ny as usize][nx as usize] {
                nxt.push((nx as usize, ny as usize, t, g + 1));
            }
        }
        for (nx, ny, nt, ng) in nxt {
            if ng < best[idx(nx, ny, nt)] {
                best[idx(nx, ny, nt)] = ng;
                pq.push(Reverse((ng + h(nx, ny, nt), ng, nx, ny, nt)));
            }
        }
    }
    None
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let f: Vec<&str> = text.split_whitespace().collect();
    let depth: usize = f[1].parse().unwrap();
    let mut xy = f[3].split(',').map(|v| v.parse::<usize>().unwrap());
    let (tx, ty) = (xy.next().unwrap(), xy.next().unwrap());
    let mut cap = 2 * tx.max(ty) + 10;
    let (typ, ans) = loop {
        let typ = build(depth, cap + 1, tx, ty);
        if let Some(a) = search(&typ, cap + 1, tx, ty) {
            if a <= cap {
                break (typ, a);
            }
        }
        cap *= 2;
    };
    let sum: usize = (0..=ty).map(|y| (0..=tx).map(|x| typ[y][x]).sum::<usize>()).sum();
    println!("{}", sum);
    println!("{}", ans);
}
