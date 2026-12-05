// Day 10: DFS uphill from each 0; part 1 counts distinct reachable 9s, part 2 counts distinct trails (paths).
use std::collections::HashSet;
fn walk(g: &Vec<Vec<i32>>, r: usize, c: usize, ends: &mut Vec<(usize, usize)>) {
    if g[r][c] == 9 { ends.push((r, c)); return; }
    for (dr, dc) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
        let (y, x) = (r as i32 + dr, c as i32 + dc);
        if y >= 0 && x >= 0 && (y as usize) < g.len() && (x as usize) < g[0].len() && g[y as usize][x as usize] == g[r][c] + 1 {
            walk(g, y as usize, x as usize, ends);
        }
    }
}
fn main() {
    let p = std::env::args().nth(1).unwrap_or("input.txt".into());
    let s = std::fs::read_to_string(p).unwrap();
    let g: Vec<Vec<i32>> = s.lines().filter(|l| !l.trim().is_empty()).map(|l| l.trim().bytes().map(|b| (b - b'0') as i32).collect()).collect();
    let (mut p1, mut p2) = (0, 0);
    for r in 0..g.len() { for c in 0..g[0].len() {
        if g[r][c] == 0 {
            let mut e = vec![];
            walk(&g, r, c, &mut e);
            p2 += e.len();
            p1 += e.iter().collect::<HashSet<_>>().len();
        }
    } }
    println!("{}\n{}", p1, p2);
}
