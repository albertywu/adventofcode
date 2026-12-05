// Hex grid in axial coordinates: flip tiles per path, then 100 rounds of the black-tile automaton.
use std::collections::{HashMap, HashSet};
use std::fs;

const DIRS: [(&str, (i32, i32)); 6] =
    [("e", (1, 0)), ("w", (-1, 0)), ("ne", (1, -1)), ("nw", (0, -1)), ("se", (0, 1)), ("sw", (-1, 1))];

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let data = fs::read_to_string(path).unwrap();
    let mut black: HashSet<(i32, i32)> = HashSet::new();
    for line in data.split_whitespace() {
        let (mut q, mut r) = (0, 0);
        let mut i = 0;
        while i < line.len() {
            let n = if line.as_bytes()[i] == b'n' || line.as_bytes()[i] == b's' { 2 } else { 1 };
            let d = DIRS.iter().find(|(k, _)| *k == &line[i..i + n]).unwrap().1;
            q += d.0;
            r += d.1;
            i += n;
        }
        if !black.remove(&(q, r)) {
            black.insert((q, r));
        }
    }
    println!("{}", black.len());
    for _ in 0..100 {
        let mut cnt: HashMap<(i32, i32), u32> = HashMap::new();
        for &(q, r) in &black {
            for (_, d) in DIRS {
                *cnt.entry((q + d.0, r + d.1)).or_insert(0) += 1;
            }
        }
        black = cnt.into_iter().filter(|(p, n)| *n == 2 || (*n == 1 && black.contains(p))).map(|(p, _)| p).collect();
    }
    println!("{}", black.len());
}
