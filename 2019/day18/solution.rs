// Day 18: reduce the maze to a graph of starts + keys (BFS gives distance and doors on the way), then Dijkstra
// over (robot positions, collected keys). Part 2 splits the vault into four quadrants around the start.
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

fn solve(grid: &[Vec<u8>]) -> i64 {
    let (h, w) = (grid.len(), grid[0].len());
    let mut starts = Vec::new();
    let mut key_pos: Vec<Option<(usize, usize)>> = vec![None; 26];
    for y in 0..h {
        for x in 0..w {
            match grid[y][x] {
                b'@' => starts.push((x, y)),
                c @ b'a'..=b'z' => key_pos[(c - b'a') as usize] = Some((x, y)),
                _ => {}
            }
        }
    }
    // keys present, sorted by letter
    let letters: Vec<usize> = (0..26).filter(|&i| key_pos[i].is_some()).collect();
    let mut idx = [usize::MAX; 26];
    for (i, &l) in letters.iter().enumerate() {
        idx[l] = i;
    }
    let (r, k) = (starts.len(), letters.len());
    let mut sources = starts.clone();
    sources.extend(letters.iter().map(|&l| key_pos[l].unwrap()));

    // edges: (key index, distance, doors mask)
    let graph: Vec<Vec<(usize, i64, u32)>> = sources
        .iter()
        .map(|&src| {
            let mut seen: HashMap<(usize, usize), (i64, u32)> = HashMap::new();
            seen.insert(src, (0, 0));
            let mut q = VecDeque::from([src]);
            let mut out = Vec::new();
            let mut first = true;
            while let Some(p) = q.pop_front() {
                let (d, need) = seen[&p];
                let c = grid[p.1][p.0];
                if !first && c.is_ascii_lowercase() {
                    out.push((idx[(c - b'a') as usize], d, need));
                }
                first = false;
                for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                    let n = ((p.0 as i32 + dx) as usize, (p.1 as i32 + dy) as usize);
                    let ch = grid[n.1][n.0];
                    if ch == b'#' || seen.contains_key(&n) {
                        continue;
                    }
                    let mut nn = need;
                    if ch.is_ascii_uppercase() && idx[(ch - b'A') as usize] != usize::MAX {
                        nn |= 1 << idx[(ch - b'A') as usize];
                    }
                    seen.insert(n, (d + 1, nn));
                    q.push_back(n);
                }
            }
            out
        })
        .collect();

    let full: u64 = (1u64 << k) - 1;
    // state = mask | positions packed 5 bits each above the mask
    let pack = |pos: &[usize], mask: u64| -> u64 {
        pos.iter().enumerate().fold(mask, |v, (i, &p)| v | (p as u64) << (k + 5 * i))
    };
    let start_pos: Vec<usize> = (0..r).collect();
    let s0 = pack(&start_pos, 0);
    let mut best: HashMap<u64, i64> = HashMap::new();
    best.insert(s0, 0);
    let mut heap = BinaryHeap::new();
    heap.push(Reverse((0i64, s0)));
    while let Some(Reverse((d, state))) = heap.pop() {
        if best[&state] != d {
            continue;
        }
        let mask = state & full;
        if mask == full {
            return d;
        }
        let pos: Vec<usize> = (0..r).map(|i| (state >> (k + 5 * i) & 31) as usize).collect();
        for i in 0..r {
            for &(key, dist, need) in &graph[pos[i]] {
                if mask >> key & 1 == 1 || (need as u64) & !mask != 0 {
                    continue;
                }
                let mut np = pos.clone();
                np[i] = r + key;
                let ns = pack(&np, mask | 1 << key);
                let nd = d + dist;
                if best.get(&ns).map_or(true, |&o| nd < o) {
                    best.insert(ns, nd);
                    heap.push(Reverse((nd, ns)));
                }
            }
        }
    }
    -1
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = std::fs::read_to_string(path).unwrap();
    let mut grid: Vec<Vec<u8>> = text.trim().lines().map(|l| l.bytes().collect()).collect();
    println!("{}", solve(&grid));
    let (mut sx, mut sy) = (0, 0);
    for (y, row) in grid.iter().enumerate() {
        if let Some(x) = row.iter().position(|&c| c == b'@') {
            sx = x;
            sy = y;
        }
    }
    let patch = [b"@#@", b"###", b"@#@"];
    for dy in 0..3 {
        for dx in 0..3 {
            grid[sy - 1 + dy][sx - 1 + dx] = patch[dy][dx];
        }
    }
    println!("{}", solve(&grid));
}
