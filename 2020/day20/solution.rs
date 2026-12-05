// Backtracking jigsaw over the 8 orientations of every tile; part 1 = corner id product, part 2 = sea monster scan.
use std::collections::HashSet;
use std::fs;

type Grid = Vec<Vec<u8>>;

fn rot(g: &Grid) -> Grid {
    (0..g[0].len()).map(|c| (0..g.len()).map(|r| g[g.len() - 1 - r][c]).collect()).collect()
}

fn flip(g: &Grid) -> Grid {
    g.iter().map(|row| row.iter().rev().cloned().collect()).collect()
}

fn orients(g: &Grid) -> Vec<Grid> {
    let mut out = vec![];
    let mut g = g.clone();
    for _ in 0..4 {
        out.push(g.clone());
        out.push(flip(&g));
        g = rot(&g);
    }
    out
}

fn col(g: &Grid, i: usize) -> Vec<u8> {
    g.iter().map(|row| row[i]).collect()
}

struct Puzzle {
    ors: Vec<Vec<Grid>>,
    placed: Vec<(usize, usize)>,
    used: Vec<bool>,
    n: usize,
    side: usize,
}

impl Puzzle {
    fn get(&self, pos: usize) -> &Grid {
        &self.ors[self.placed[pos].0][self.placed[pos].1]
    }
    fn solve(&mut self, pos: usize) -> bool {
        if pos == self.n {
            return true;
        }
        let (r, c) = (pos / self.side, pos % self.side);
        for t in 0..self.n {
            if self.used[t] {
                continue;
            }
            for o in 0..8 {
                let g = &self.ors[t][o];
                if c > 0 && col(self.get(pos - 1), g[0].len() - 1) != col(g, 0) {
                    continue;
                }
                if r > 0 && self.get(pos - self.side)[g.len() - 1] != g[0] {
                    continue;
                }
                self.used[t] = true;
                self.placed[pos] = (t, o);
                if self.solve(pos + 1) {
                    return true;
                }
                self.used[t] = false;
            }
        }
        false
    }
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let data = fs::read_to_string(path).unwrap();
    let mut ids: Vec<u64> = vec![];
    let mut ors = vec![];
    for b in data.trim().split("\n\n") {
        let l: Vec<&str> = b.lines().collect();
        ids.push(l[0][5..l[0].len() - 1].parse().unwrap());
        let g: Grid = l[1..].iter().map(|s| s.bytes().collect()).collect();
        ors.push(orients(&g));
    }
    let n = ids.len();
    let mut side = 0;
    while side * side < n {
        side += 1;
    }
    let mut pz = Puzzle { ors, placed: vec![(0, 0); n], used: vec![false; n], n, side };
    pz.solve(0);
    let p: u64 = [0, side - 1, n - side, n - 1].iter().map(|&pos| ids[pz.placed[pos].0]).product();
    println!("{}", p);
    let mut image: Grid = vec![];
    for r in 0..side {
        for k in 1..9 {
            let mut row = vec![];
            for c in 0..side {
                row.extend_from_slice(&pz.get(r * side + c)[k][1..9]);
            }
            image.push(row);
        }
    }
    let monster = ["                  # ", "#    ##    ##    ###", " #  #  #  #  #  #   "];
    let mut cells = vec![];
    for (r, row) in monster.iter().enumerate() {
        for (c, ch) in row.bytes().enumerate() {
            if ch == b'#' {
                cells.push((r, c));
            }
        }
    }
    let total: usize = image.iter().map(|row| row.iter().filter(|&&b| b == b'#').count()).sum();
    for g in orients(&image) {
        let mut hit: HashSet<(usize, usize)> = HashSet::new();
        for r in 0..g.len() - 2 {
            for c in 0..g[0].len() - 19 {
                if cells.iter().all(|&(dr, dc)| g[r + dr][c + dc] == b'#') {
                    for &(dr, dc) in &cells {
                        hit.insert((r + dr, c + dc));
                    }
                }
            }
        }
        if !hit.is_empty() {
            println!("{}", total - hit.len());
            break;
        }
    }
}
