// Day 20: BFS over the maze with portals as unit-cost edges. Part 2 adds a recursion level: inner portals go
// one level deeper, outer portals one level up (not allowed at level 0), and AA/ZZ only count at level 0.
use std::collections::{HashMap, HashSet, VecDeque};

type P = (i32, i32);
const DIRS: [P; 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

struct Maze {
    grid: Vec<Vec<u8>>,
    w: i32,
    h: i32,
    warp: HashMap<P, P>,
    labels: usize,
}

impl Maze {
    fn at(&self, p: P) -> u8 {
        if p.0 >= 0 && p.0 < self.w && p.1 >= 0 && p.1 < self.h {
            self.grid[p.1 as usize][p.0 as usize]
        } else {
            b' '
        }
    }
    fn outer(&self, p: P) -> bool {
        p.0 <= 2 || p.1 <= 2 || p.0 >= self.w - 3 || p.1 >= self.h - 3
    }
    fn bfs(&self, start: P, end: P, recursive: bool) -> i32 {
        let max_level = self.labels as i32 + 1;
        let mut seen: HashSet<(P, i32)> = HashSet::new();
        seen.insert((start, 0));
        let mut q = VecDeque::from([(start, 0, 0)]);
        while let Some((p, lv, d)) = q.pop_front() {
            if p == end && lv == 0 {
                return d;
            }
            let mut nxt = Vec::new();
            for (dx, dy) in DIRS {
                let n = (p.0 + dx, p.1 + dy);
                if self.at(n) == b'.' {
                    nxt.push((n, lv));
                }
            }
            if let Some(&w) = self.warp.get(&p) {
                let nl = if recursive { lv + if self.outer(p) { -1 } else { 1 } } else { lv };
                if nl >= 0 && nl <= max_level {
                    nxt.push((w, nl));
                }
            }
            for (n, nl) in nxt {
                if seen.insert((n, nl)) {
                    q.push_back((n, nl, d + 1));
                }
            }
        }
        -1
    }
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = std::fs::read_to_string(path).unwrap();
    let mut lines: Vec<&str> = text.split('\n').collect();
    while lines.last().map_or(false, |l| l.trim().is_empty()) {
        lines.pop();
    }
    let w = lines.iter().map(|l| l.len()).max().unwrap();
    let grid: Vec<Vec<u8>> = lines
        .iter()
        .map(|l| {
            let mut r = l.as_bytes().to_vec();
            r.resize(w, b' ');
            r
        })
        .collect();
    let mut m = Maze { w: w as i32, h: grid.len() as i32, grid, warp: HashMap::new(), labels: 0 };
    let mut cells: HashMap<[u8; 2], Vec<P>> = HashMap::new();
    for y in 0..m.h {
        for x in 0..m.w {
            if m.at((x, y)) != b'.' {
                continue;
            }
            for (dx, dy) in DIRS {
                let (a, b) = (m.at((x + dx, y + dy)), m.at((x + 2 * dx, y + 2 * dy)));
                if a.is_ascii_uppercase() && b.is_ascii_uppercase() {
                    let lab = if dx + dy > 0 { [a, b] } else { [b, a] };
                    cells.entry(lab).or_default().push((x, y));
                }
            }
        }
    }
    for c in cells.values() {
        if c.len() == 2 {
            m.warp.insert(c[0], c[1]);
            m.warp.insert(c[1], c[0]);
        }
    }
    m.labels = cells.len();
    let (start, end) = (cells[b"AA"][0], cells[b"ZZ"][0]);
    println!("{}", m.bfs(start, end, false));
    println!("{}", m.bfs(start, end, true));
}
