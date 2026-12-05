// Day 9: shortest and longest Hamiltonian path over all permutations of the (few) locations.
use std::collections::HashMap;
use std::fs;

fn walk(last: Option<usize>, used: &mut Vec<bool>, count: usize, total: u32, dist: &Vec<Vec<u32>>, best: &mut u32, worst: &mut u32) {
    if count == used.len() {
        *best = (*best).min(total);
        *worst = (*worst).max(total);
        return;
    }
    for i in 0..used.len() {
        if used[i] {
            continue;
        }
        used[i] = true;
        let add = last.map_or(0, |l| dist[l][i]);
        walk(Some(i), used, count + 1, total + add, dist, best, worst);
        used[i] = false;
    }
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let mut idx: HashMap<String, usize> = HashMap::new();
    let mut edges = Vec::new();
    for line in text.lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.len() != 5 {
            continue;
        }
        let mut id = |s: &str| {
            let n = idx.len();
            *idx.entry(s.to_string()).or_insert(n)
        };
        let (a, b) = (id(f[0]), id(f[2]));
        edges.push((a, b, f[4].parse::<u32>().unwrap()));
    }
    let n = idx.len();
    let mut dist = vec![vec![0u32; n]; n];
    for (a, b, d) in edges {
        dist[a][b] = d;
        dist[b][a] = d;
    }
    let (mut best, mut worst) = (u32::MAX, 0);
    walk(None, &mut vec![false; n], 0, 0, &dist, &mut best, &mut worst);
    println!("{}", best);
    println!("{}", worst);
}
