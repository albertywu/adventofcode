// Iterative water flow: a stack of falling streams; each stream falls until it lands, then
// spreads sideways, rising a row at a time while bounded by walls on both sides (settled ~).
// An unbounded row becomes flowing water (|) and spawns new streams at its open edges.
use std::fs;

fn solid(c: u8) -> bool {
    c == b'#' || c == b'~'
}

fn nums(s: &str) -> Vec<usize> {
    s.split(|c: char| !c.is_ascii_digit()).filter(|x| !x.is_empty()).map(|x| x.parse().unwrap()).collect()
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let mut cells: Vec<(usize, usize)> = Vec::new();
    for l in text.lines().filter(|l| !l.is_empty()) {
        let n = nums(l);
        for b in n[1]..=n[2] {
            cells.push(if l.starts_with('x') { (n[0], b) } else { (b, n[0]) });
        }
    }
    let min_y = cells.iter().map(|c| c.1).min().unwrap();
    let max_y = cells.iter().map(|c| c.1).max().unwrap();
    let min_x = cells.iter().map(|c| c.0).min().unwrap() - 2;
    let max_x = cells.iter().map(|c| c.0).max().unwrap() + 2;
    let w = max_x - min_x + 1;
    let mut g = vec![vec![b'.'; w]; max_y + 2];
    for &(x, y) in &cells {
        g[y][x - min_x] = b'#';
    }
    let mut stack = vec![(500 - min_x, 0usize)];
    while let Some((x, mut y)) = stack.pop() {
        while y < max_y && g[y + 1][x] == b'.' {
            y += 1;
            g[y][x] = b'|';
        }
        if y >= max_y || g[y + 1][x] == b'|' {
            continue;
        }
        loop {
            let mut lo = x;
            while solid(g[y + 1][lo]) && g[y][lo - 1] != b'#' {
                lo -= 1;
            }
            let mut hi = x;
            while solid(g[y + 1][hi]) && g[y][hi + 1] != b'#' {
                hi += 1;
            }
            let left_wall = g[y][lo - 1] == b'#' && solid(g[y + 1][lo]);
            let right_wall = g[y][hi + 1] == b'#' && solid(g[y + 1][hi]);
            if left_wall && right_wall {
                for i in lo..=hi {
                    g[y][i] = b'~';
                }
                y -= 1;
                g[y][x] = b'|';
                continue;
            }
            for i in lo..=hi {
                g[y][i] = b'|';
            }
            if !left_wall && g[y + 1][lo] == b'.' {
                stack.push((lo, y));
            }
            if !right_wall && g[y + 1][hi] == b'.' {
                stack.push((hi, y));
            }
            break;
        }
    }
    let (mut flow, mut still) = (0, 0);
    for row in &g[min_y..=max_y] {
        for &ch in row {
            if ch == b'~' {
                still += 1;
            }
            if ch == b'~' || ch == b'|' {
                flow += 1;
            }
        }
    }
    println!("{}", flow);
    println!("{}", still);
}
