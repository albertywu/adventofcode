// Day 23: compress the maze into a graph of junctions (edge = corridor length), then DFS for the longest simple path. Part 1 obeys slopes, part 2 ignores them.
use std::collections::HashMap;
use std::env;
use std::fs;

type Pt = (usize, usize);

struct Maze {
    grid: Vec<Vec<u8>>,
}

impl Maze {
    fn neighbors(&self, p: Pt, slopes: bool) -> Vec<Pt> {
        let all: [(i32, i32); 4] = [(0, 1), (0, -1), (1, 0), (-1, 0)];
        let one;
        let moves: &[(i32, i32)] = match (slopes, self.grid[p.0][p.1]) {
            (true, b'>') => { one = [(0, 1)]; &one }
            (true, b'<') => { one = [(0, -1)]; &one }
            (true, b'^') => { one = [(-1, 0)]; &one }
            (true, b'v') => { one = [(1, 0)]; &one }
            _ => &all,
        };
        let (h, w) = (self.grid.len() as i32, self.grid[0].len() as i32);
        let mut out = Vec::new();
        for &(dr, dc) in moves {
            let (nr, nc) = (p.0 as i32 + dr, p.1 as i32 + dc);
            if nr >= 0 && nr < h && nc >= 0 && nc < w && self.grid[nr as usize][nc as usize] != b'#' {
                out.push((nr as usize, nc as usize));
            }
        }
        out
    }
}

fn dfs(edges: &Vec<Vec<(usize, i32)>>, u: usize, goal: usize, seen: &mut Vec<bool>, dist: i32, best: &mut i32) {
    if u == goal {
        *best = (*best).max(dist);
        return;
    }
    for &(v, w) in &edges[u] {
        if !seen[v] {
            seen[v] = true;
            dfs(edges, v, goal, seen, dist + w, best);
            seen[v] = false;
        }
    }
}

fn longest(m: &Maze, slopes: bool, start: Pt, end: Pt) -> i32 {
    let (h, w) = (m.grid.len(), m.grid[0].len());
    let mut ids: HashMap<Pt, usize> = HashMap::new();
    let mut nodes: Vec<Pt> = Vec::new();
    let mut add = |p: Pt, ids: &mut HashMap<Pt, usize>| {
        if !ids.contains_key(&p) {
            ids.insert(p, nodes.len());
            nodes.push(p);
        }
    };
    add(start, &mut ids);
    add(end, &mut ids);
    for r in 0..h {
        for c in 0..w {
            if m.grid[r][c] != b'#' && m.neighbors((r, c), false).len() > 2 {
                add((r, c), &mut ids);
            }
        }
    }
    let mut edges: Vec<Vec<(usize, i32)>> = vec![Vec::new(); nodes.len()];
    for (id, &node) in nodes.iter().enumerate() {
        for first in m.neighbors(node, slopes) {
            let (mut prev, mut cur, mut length) = (node, first, 1);
            while !ids.contains_key(&cur) {
                let nxt: Vec<Pt> = m.neighbors(cur, slopes).into_iter().filter(|&n| n != prev).collect();
                if nxt.is_empty() {
                    break;
                }
                prev = cur;
                cur = nxt[0];
                length += 1;
            }
            if let Some(&to) = ids.get(&cur) {
                edges[id].push((to, length));
            }
        }
    }
    let mut seen = vec![false; nodes.len()];
    seen[ids[&start]] = true;
    let mut best = -1;
    dfs(&edges, ids[&start], ids[&end], &mut seen, 0, &mut best);
    best
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let grid: Vec<Vec<u8>> = data.lines().filter(|l| !l.is_empty()).map(|l| l.bytes().collect()).collect();
    let h = grid.len();
    let start = (0, grid[0].iter().position(|&b| b == b'.').unwrap());
    let end = (h - 1, grid[h - 1].iter().position(|&b| b == b'.').unwrap());
    let m = Maze { grid };
    println!("{}", longest(&m, true, start, end));
    println!("{}", longest(&m, false, start, end));
}
