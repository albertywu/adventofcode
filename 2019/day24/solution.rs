// Day 24: part 1 iterates the flat 5x5 automaton until a layout repeats (biodiversity = bit mask).
// Part 2 is the same rules on recursively nested grids, tracked as a sparse set of (x, y, level) bugs.
use std::collections::{HashMap, HashSet};

const MINUTES: usize = 200;
type Cell = (i32, i32, i32);
const DIRS: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

fn step(bugs: &HashSet<Cell>, neighbors: fn(Cell) -> Vec<Cell>) -> HashSet<Cell> {
    let mut counts: HashMap<Cell, i32> = HashMap::new();
    for &b in bugs {
        for n in neighbors(b) {
            *counts.entry(n).or_insert(0) += 1;
        }
    }
    counts
        .into_iter()
        .filter(|(c, k)| *k == 1 || (*k == 2 && !bugs.contains(c)))
        .map(|(c, _)| c)
        .collect()
}

fn flat_neighbors((x, y, _): Cell) -> Vec<Cell> {
    DIRS.iter()
        .map(|&(dx, dy)| (x + dx, y + dy, 0))
        .filter(|&(nx, ny, _)| (0..5).contains(&nx) && (0..5).contains(&ny))
        .collect()
}

fn rec_neighbors((x, y, l): Cell) -> Vec<Cell> {
    let mut out = Vec::new();
    for (dx, dy) in DIRS {
        let (nx, ny) = (x + dx, y + dy);
        if !(0..5).contains(&nx) || !(0..5).contains(&ny) {
            out.push((2 + dx, 2 + dy, l - 1));
        } else if (nx, ny) == (2, 2) {
            for i in 0..5 {
                out.push(if dx > 0 { (0, i, l + 1) } else if dx < 0 { (4, i, l + 1) } else if dy > 0 { (i, 0, l + 1) } else { (i, 4, l + 1) });
            }
        } else {
            out.push((nx, ny, l));
        }
    }
    out
}

fn rating(bugs: &HashSet<Cell>) -> u32 {
    bugs.iter().fold(0, |k, &(x, y, _)| k | 1 << (y * 5 + x))
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = std::fs::read_to_string(path).unwrap();
    let rows: Vec<&str> = text.split_whitespace().collect();
    let mut start: HashSet<Cell> = HashSet::new();
    for y in 0..5 {
        for x in 0..5 {
            if rows[y].as_bytes()[x] == b'#' {
                start.insert((x as i32, y as i32, 0));
            }
        }
    }
    let mut bugs = start.clone();
    let mut seen = HashSet::new();
    while seen.insert(rating(&bugs)) {
        bugs = step(&bugs, flat_neighbors);
    }
    println!("{}", rating(&bugs));

    let mut bugs: HashSet<Cell> = start.into_iter().filter(|&(x, y, _)| (x, y) != (2, 2)).collect();
    for _ in 0..MINUTES {
        bugs = step(&bugs, rec_neighbors);
    }
    println!("{}", bugs.len());
}
