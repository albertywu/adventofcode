// Day 23: simulate elf proposal rounds on a set of coordinates; part 1 = empty tiles in the bounding box after
// 10 rounds, part 2 = first round in which nobody moves.
use std::collections::{HashMap, HashSet};
use std::fs;

type P = (i32, i32);

const RULES: [([P; 3], P); 4] = [
    ([(-1, -1), (-1, 0), (-1, 1)], (-1, 0)),
    ([(1, -1), (1, 0), (1, 1)], (1, 0)),
    ([(-1, -1), (0, -1), (1, -1)], (0, -1)),
    ([(-1, 1), (0, 1), (1, 1)], (0, 1)),
];

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let text = fs::read_to_string(path).unwrap();
    let mut elves: Vec<P> = Vec::new();
    for (r, line) in text.split('\n').enumerate() {
        for (c, ch) in line.chars().enumerate() {
            if ch == '#' {
                elves.push((r as i32, c as i32));
            }
        }
    }
    let mut k = 0;
    let mut moved = true;
    while moved {
        let occ: HashSet<P> = elves.iter().cloned().collect();
        let mut props: Vec<Option<P>> = vec![None; elves.len()];
        let mut count: HashMap<P, i32> = HashMap::new();
        for (idx, &(r, c)) in elves.iter().enumerate() {
            let mut alone = true;
            for dr in -1..=1 {
                for dc in -1..=1 {
                    if (dr != 0 || dc != 0) && occ.contains(&(r + dr, c + dc)) {
                        alone = false;
                    }
                }
            }
            if alone {
                continue;
            }
            for i in 0..4 {
                let (cells, (sr, sc)) = RULES[(k + i) % 4];
                if !cells.iter().any(|&(dr, dc)| occ.contains(&(r + dr, c + dc))) {
                    let np = (r + sr, c + sc);
                    props[idx] = Some(np);
                    *count.entry(np).or_insert(0) += 1;
                    break;
                }
            }
        }
        moved = false;
        for (idx, p) in props.iter().enumerate() {
            if let Some(np) = p {
                if count[np] == 1 {
                    elves[idx] = *np;
                    moved = true;
                }
            }
        }
        k += 1;
        if k == 10 {
            let (min_r, max_r) = (elves.iter().map(|e| e.0).min().unwrap(), elves.iter().map(|e| e.0).max().unwrap());
            let (min_c, max_c) = (elves.iter().map(|e| e.1).min().unwrap(), elves.iter().map(|e| e.1).max().unwrap());
            println!("{}", (max_r - min_r + 1) * (max_c - min_c + 1) - elves.len() as i32);
        }
    }
    println!("{}", k);
}
