// BFS over states canonicalised as (elevator, sorted (generator floor, chip floor) pairs), since elements are interchangeable.
use std::collections::{HashMap, HashSet};

fn encode(e: usize, codes: &[usize]) -> u64 {
    let mut c = codes.to_vec();
    c.sort();
    let mut k = (e as u64) << 60;
    for (i, v) in c.iter().enumerate() {
        k |= (*v as u64) << (4 * i);
    }
    k
}

fn solve(start: &[usize]) -> i32 {
    let n = start.len();
    let goal = encode(3, &vec![15; n]);
    let s = encode(0, start);
    let mut seen: HashSet<u64> = HashSet::new();
    seen.insert(s);
    let mut level = vec![s];
    let mut d = 0;
    while !level.is_empty() {
        let mut next = Vec::new();
        for &k in &level {
            if k == goal {
                return d;
            }
            let e = (k >> 60) as usize;
            let mut flat = vec![0usize; 2 * n];
            for i in 0..n {
                let c = ((k >> (4 * i)) & 15) as usize;
                flat[2 * i] = c >> 2;
                flat[2 * i + 1] = c & 3;
            }
            let here: Vec<usize> = (0..2 * n).filter(|&i| flat[i] == e).collect();
            let mut moves: Vec<Vec<usize>> = Vec::new();
            for (a, &i) in here.iter().enumerate() {
                moves.push(vec![i]);
                for &j in &here[a + 1..] {
                    moves.push(vec![i, j]);
                }
            }
            for ne in [e as i32 - 1, e as i32 + 1] {
                if !(0..=3).contains(&ne) {
                    continue;
                }
                let ne = ne as usize;
                for m in &moves {
                    let mut nf = flat.clone();
                    for &i in m {
                        nf[i] = ne;
                    }
                    let mut gens = [false; 4];
                    let mut nc = vec![0usize; n];
                    for i in 0..n {
                        nc[i] = nf[2 * i] * 4 + nf[2 * i + 1];
                        gens[nf[2 * i]] = true;
                    }
                    if (0..n).any(|i| nf[2 * i] != nf[2 * i + 1] && gens[nf[2 * i + 1]]) {
                        continue;
                    }
                    let nk = encode(ne, &nc);
                    if seen.insert(nk) {
                        next.push(nk);
                    }
                }
            }
        }
        level = next;
        d += 1;
    }
    -1
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let text = std::fs::read_to_string(path).unwrap();
    let mut gen: HashMap<String, usize> = HashMap::new();
    let mut chip: HashMap<String, usize> = HashMap::new();
    let mut names: Vec<String> = Vec::new();
    for (f, line) in text.trim().lines().enumerate() {
        let clean = line.replace(',', "").replace('.', "");
        let w: Vec<&str> = clean.split_whitespace().collect();
        for (i, x) in w.iter().enumerate() {
            if *x == "generator" {
                gen.insert(w[i - 1].to_string(), f);
                names.push(w[i - 1].to_string());
            } else if *x == "microchip" {
                chip.insert(w[i - 1].trim_end_matches("-compatible").to_string(), f);
            }
        }
    }
    let mut base: Vec<usize> = names.iter().map(|e| gen[e] * 4 + chip[e]).collect();
    println!("{}", solve(&base));
    base.extend([0, 0]);
    println!("{}", solve(&base));
}
