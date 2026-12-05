// Per region: reject if present cells exceed the area, accept if every present fits in its own
// 3x3 block, otherwise exact backtracking (fill the first free cell with a piece, or leave it empty).
use std::collections::BTreeSet;

type Cell = (i32, i32);

fn orientations(cells: &[Cell]) -> Vec<Vec<Cell>> {
    let mut seen: BTreeSet<Vec<Cell>> = BTreeSet::new();
    let mut cur: Vec<Cell> = cells.to_vec();
    for _ in 0..2 {
        for _ in 0..4 {
            cur = cur.iter().map(|&(r, c)| (c, -r)).collect();
            let mr = cur.iter().map(|p| p.0).min().unwrap();
            let mc = cur.iter().map(|p| p.1).min().unwrap();
            let mut norm: Vec<Cell> = cur.iter().map(|&(r, c)| (r - mr, c - mc)).collect();
            norm.sort();
            seen.insert(norm);
        }
        cur = cur.iter().map(|&(r, c)| (r, -c)).collect();
    }
    seen.into_iter()
        .map(|o| { let (ar, ac) = o[0]; o.iter().map(|&(r, c)| (r - ar, c - ac)).collect() })
        .collect()
}

struct S<'a> {
    w: i32,
    h: i32,
    grid: Vec<bool>,
    counts: Vec<usize>,
    orients: &'a [Vec<Vec<Cell>>],
}

impl<'a> S<'a> {
    fn rec(&mut self, mut pos: usize, slack: i64) -> bool {
        let n = (self.w * self.h) as usize;
        while pos < n && self.grid[pos] { pos += 1; }
        if self.counts.iter().all(|&x| x == 0) { return true; }
        if pos >= n { return false; }
        let (r, c) = (pos as i32 / self.w, pos as i32 % self.w);
        for k in 0..self.counts.len() {
            if self.counts[k] == 0 { continue; }
            for oi in 0..self.orients[k].len() {
                let mut cells = Vec::new();
                let mut ok = true;
                for &(dr, dc) in &self.orients[k][oi] {
                    let (rr, cc) = (r + dr, c + dc);
                    if rr < 0 || rr >= self.h || cc < 0 || cc >= self.w || self.grid[(rr * self.w + cc) as usize] {
                        ok = false;
                        break;
                    }
                    cells.push((rr * self.w + cc) as usize);
                }
                if !ok { continue; }
                for &x in &cells { self.grid[x] = true; }
                self.counts[k] -= 1;
                let res = self.rec(pos + 1, slack);
                self.counts[k] += 1;
                for &x in &cells { self.grid[x] = false; }
                if res { return true; }
            }
        }
        if slack > 0 {
            self.grid[pos] = true;
            let res = self.rec(pos + 1, slack - 1);
            self.grid[pos] = false;
            return res;
        }
        false
    }
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = std::fs::read_to_string(path).unwrap();
    let mut shapes: Vec<Vec<Cell>> = Vec::new();
    for b in text.trim().split("\n\n") {
        let lines: Vec<&str> = b.lines().collect();
        let head = lines[0].trim();
        if head.ends_with(':') && head[..head.len() - 1].chars().all(|c| c.is_ascii_digit()) {
            let mut cells = Vec::new();
            for (r, row) in lines[1..].iter().enumerate() {
                for (c, ch) in row.chars().enumerate() {
                    if ch == '#' { cells.push((r as i32, c as i32)); }
                }
            }
            shapes.push(cells);
        }
    }
    let orients: Vec<Vec<Vec<Cell>>> = shapes.iter().map(|s| orientations(s)).collect();
    let mut p1 = 0;
    for l in text.lines() {
        let Some((dims, rest)) = l.split_once(':') else { continue };
        let Some((ws, hs)) = dims.split_once('x') else { continue };
        let (Ok(w), Ok(h)) = (ws.trim().parse::<i32>(), hs.trim().parse::<i32>()) else { continue };
        let counts: Vec<usize> = rest.split_whitespace().map(|x| x.parse().unwrap()).collect();
        let area: usize = counts.iter().zip(&shapes).map(|(n, s)| n * s.len()).sum();
        let total: usize = counts.iter().sum();
        if area as i32 > w * h { continue; }
        if ((w / 3) * (h / 3)) as usize >= total {
            p1 += 1;
            continue;
        }
        let mut s = S { w, h, grid: vec![false; (w * h) as usize], counts, orients: &orients };
        if s.rec(0, (w * h) as i64 - area as i64) { p1 += 1; }
    }
    println!("{}", p1);
    println!("*");
}
