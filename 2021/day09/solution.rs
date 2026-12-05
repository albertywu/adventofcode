// Part 1: low points are cells lower than all 4 neighbours (risk = height+1). Part 2: flood-fill basins (regions
// separated by 9s) and multiply the three largest sizes.
use std::env;
use std::fs;

const DIRS: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let g: Vec<Vec<u8>> = text.split_whitespace().map(|l| l.bytes().map(|b| b - b'0').collect()).collect();
    let (h, w) = (g.len() as i32, g[0].len() as i32);
    let nbrs = |r: i32, c: i32| -> Vec<(i32, i32)> {
        DIRS.iter().map(|d| (r + d.0, c + d.1)).filter(|&(a, b)| a >= 0 && a < h && b >= 0 && b < w).collect()
    };
    let at = |p: (i32, i32)| g[p.0 as usize][p.1 as usize];

    let mut p1 = 0u32;
    for r in 0..h {
        for c in 0..w {
            if nbrs(r, c).iter().all(|&p| at((r, c)) < at(p)) {
                p1 += at((r, c)) as u32 + 1;
            }
        }
    }
    println!("{}", p1);

    let mut seen = vec![vec![false; w as usize]; h as usize];
    let mut sizes = Vec::new();
    for r in 0..h {
        for c in 0..w {
            if at((r, c)) == 9 || seen[r as usize][c as usize] {
                continue;
            }
            seen[r as usize][c as usize] = true;
            let mut stack = vec![(r, c)];
            let mut n = 0u64;
            while let Some(cur) = stack.pop() {
                n += 1;
                for p in nbrs(cur.0, cur.1) {
                    if at(p) != 9 && !seen[p.0 as usize][p.1 as usize] {
                        seen[p.0 as usize][p.1 as usize] = true;
                        stack.push(p);
                    }
                }
            }
            sizes.push(n);
        }
    }
    sizes.sort_unstable_by(|a, b| b.cmp(a));
    println!("{}", sizes[0] * sizes[1] * sizes[2]);
}
