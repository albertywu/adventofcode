// Store every rotation/flip of each rule in a map; enhance the grid block by block (5 and 18 iterations).
use std::collections::HashMap;
use std::fs;

type G = Vec<Vec<u8>>;

fn rot(g: &G) -> G {
    let n = g.len();
    (0..n).map(|r| (0..n).map(|c| g[n - 1 - c][r]).collect()).collect()
}

fn flip(g: &G) -> G {
    g.iter().map(|row| row.iter().rev().cloned().collect()).collect()
}

fn parse(s: &str) -> G {
    s.split('/').map(|r| r.bytes().collect()).collect()
}

fn run(rules: &HashMap<G, G>, iters: usize) -> usize {
    let mut g = parse(".#./..#/###");
    for _ in 0..iters {
        let n = g.len();
        let k = if n % 2 == 0 { 2 } else { 3 };
        let m = n / k * (k + 1);
        let mut next = vec![vec![0u8; m]; m];
        for br in 0..n / k {
            for bc in 0..n / k {
                let key: G = (0..k).map(|i| g[br * k + i][bc * k..bc * k + k].to_vec()).collect();
                let out = &rules[&key];
                for i in 0..=k {
                    for j in 0..=k {
                        next[br * (k + 1) + i][bc * (k + 1) + j] = out[i][j];
                    }
                }
            }
        }
        g = next;
    }
    g.iter().map(|r| r.iter().filter(|&&c| c == b'#').count()).sum()
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let mut rules: HashMap<G, G> = HashMap::new();
    for line in text.lines().filter(|l| l.contains("=>")) {
        let (a, b) = line.trim().split_once(" => ").unwrap();
        let out = parse(b);
        let mut g = parse(a);
        for _ in 0..4 {
            rules.insert(g.clone(), out.clone());
            rules.insert(flip(&g), out.clone());
            g = rot(&g);
        }
    }
    println!("{}", run(&rules, 5));
    println!("{}", run(&rules, 18));
}
