// Day 14: roll rocks north and sum load; part 2 runs 1e9 spin cycles using cycle detection on the grid state.
use std::collections::HashMap;
use std::env;
use std::fs;

type Grid = Vec<Vec<u8>>;

fn tilt_north(g: &Grid) -> Grid {
    let (h, w) = (g.len(), g[0].len());
    let mut out = g.clone();
    for c in 0..w {
        let mut free = 0;
        for r in 0..h {
            if out[r][c] == b'#' {
                free = r + 1;
            } else if out[r][c] == b'O' {
                out[r][c] = b'.';
                out[free][c] = b'O';
                free += 1;
            }
        }
    }
    out
}

fn rotate_cw(g: &Grid) -> Grid {
    let (h, w) = (g.len(), g[0].len());
    (0..w).map(|c| (0..h).map(|r| g[h - 1 - r][c]).collect()).collect()
}

fn spin(mut g: Grid) -> Grid {
    for _ in 0..4 {
        g = rotate_cw(&tilt_north(&g));
    }
    g
}

fn load(g: &Grid) -> usize {
    g.iter().enumerate().map(|(i, r)| r.iter().filter(|&&c| c == b'O').count() * (g.len() - i)).sum()
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let grid: Grid = data.lines().filter(|l| !l.is_empty()).map(|l| l.bytes().collect()).collect();
    println!("{}", load(&tilt_north(&grid)));
    let total = 1_000_000_000usize;
    let mut seen: HashMap<Grid, usize> = HashMap::new();
    let mut g = grid;
    let mut i = 0;
    while i < total {
        if let Some(&j) = seen.get(&g) {
            let l = i - j;
            i += (total - i) / l * l;
            seen.clear();
            if i >= total {
                break;
            }
        }
        seen.insert(g.clone(), i);
        g = spin(g);
        i += 1;
    }
    println!("{}", load(&g));
}
