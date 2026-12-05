// Day 8: for each ordered pair of same-frequency antennas, extend the line beyond the first (one step for part 1, all steps for part 2).
use std::collections::{HashMap, HashSet};
fn main() {
    let p = std::env::args().nth(1).unwrap_or("input.txt".into());
    let s = std::fs::read_to_string(p).unwrap();
    let g: Vec<&[u8]> = s.lines().filter(|l| !l.trim().is_empty()).map(|l| l.trim().as_bytes()).collect();
    let (h, w) = (g.len() as i32, g[0].len() as i32);
    let mut ant: HashMap<u8, Vec<(i32, i32)>> = HashMap::new();
    for r in 0..h { for c in 0..w {
        let ch = g[r as usize][c as usize];
        if ch != b'.' { ant.entry(ch).or_default().push((r, c)); }
    } }
    let (mut a1, mut a2) = (HashSet::new(), HashSet::new());
    for pts in ant.values() {
        for &(r1, c1) in pts { for &(r2, c2) in pts {
            if (r1, c1) == (r2, c2) { continue; }
            let (dr, dc) = (r1 - r2, c1 - c2);
            let (mut r, mut c, mut k) = (r1, c1, 0);
            while r >= 0 && r < h && c >= 0 && c < w {
                a2.insert((r, c));
                if k == 1 { a1.insert((r, c)); }
                r += dr; c += dc; k += 1;
            }
        } }
    }
    println!("{}\n{}", a1.len(), a2.len());
}
