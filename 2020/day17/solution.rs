// Sparse Conway cubes: coordinates packed in one integer (6 bits each); count neighbours of active cells.
use std::collections::{HashMap, HashSet};
use std::fs;

fn run(grid: &[&str], dim: u32) -> usize {
    let off = 16i64;
    let pow: Vec<i64> = (0..dim).map(|i| 64i64.pow(i)).collect();
    let base: i64 = pow.iter().map(|p| off * p).sum();
    let mut active: HashSet<i64> = HashSet::new();
    for (y, row) in grid.iter().enumerate() {
        for (x, c) in row.chars().enumerate() {
            if c == '#' {
                active.insert(base + x as i64 + y as i64 * 64);
            }
        }
    }
    let mut deltas: Vec<i64> = vec![0];
    for i in 0..dim as usize {
        deltas = deltas.iter().flat_map(|&a| [-1, 0, 1].map(|d| a + d * pow[i])).collect();
    }
    deltas.retain(|&d| d != 0);
    for _ in 0..6 {
        let mut cnt: HashMap<i64, u32> = HashMap::new();
        for &p in &active {
            for &d in &deltas {
                *cnt.entry(p + d).or_insert(0) += 1;
            }
        }
        active = cnt.into_iter().filter(|&(p, n)| n == 3 || (n == 2 && active.contains(&p))).map(|(p, _)| p).collect();
    }
    active.len()
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let data = fs::read_to_string(path).unwrap();
    let grid: Vec<&str> = data.split_whitespace().collect();
    println!("{}", run(&grid, 3));
    println!("{}", run(&grid, 4));
}
