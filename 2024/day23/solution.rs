// Part 1: count triangles containing a node starting with 't'. Part 2: maximum clique via Bron-Kerbosch with pivoting.
use std::collections::{BTreeSet, HashMap};

fn bk(adj: &Vec<BTreeSet<usize>>, r: &mut Vec<usize>, mut p: BTreeSet<usize>, mut x: BTreeSet<usize>, best: &mut Vec<usize>) {
    if p.is_empty() && x.is_empty() {
        if r.len() > best.len() {
            *best = r.clone();
        }
        return;
    }
    let u = *p.union(&x).max_by_key(|&&v| adj[v].intersection(&p).count()).unwrap();
    let cand: Vec<usize> = p.difference(&adj[u]).cloned().collect();
    for v in cand {
        r.push(v);
        let np: BTreeSet<usize> = p.intersection(&adj[v]).cloned().collect();
        let nx: BTreeSet<usize> = x.intersection(&adj[v]).cloned().collect();
        bk(adj, r, np, nx, best);
        r.pop();
        p.remove(&v);
        x.insert(v);
    }
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let text = std::fs::read_to_string(path).unwrap();
    let mut id: HashMap<&str, usize> = HashMap::new();
    let mut names: Vec<&str> = Vec::new();
    let mut adj: Vec<BTreeSet<usize>> = Vec::new();
    for line in text.split_whitespace() {
        let (a, b) = line.split_once('-').unwrap();
        let mut ix = [0usize; 2];
        for (k, n) in [a, b].iter().enumerate() {
            ix[k] = *id.entry(n).or_insert_with(|| {
                names.push(n);
                adj.push(BTreeSet::new());
                names.len() - 1
            });
        }
        adj[ix[0]].insert(ix[1]);
        adj[ix[1]].insert(ix[0]);
    }
    let mut count = 0;
    for a in 0..names.len() {
        for &b in adj[a].iter().filter(|&&b| b > a) {
            for &c in adj[a].iter().filter(|&&c| c > b) {
                if adj[b].contains(&c) && [a, b, c].iter().any(|&n| names[n].starts_with('t')) {
                    count += 1;
                }
            }
        }
    }
    println!("{}", count);
    let mut best = Vec::new();
    bk(&adj, &mut Vec::new(), (0..names.len()).collect(), BTreeSet::new(), &mut best);
    let mut out: Vec<&str> = best.iter().map(|&i| names[i]).collect();
    out.sort();
    println!("{}", out.join(","));
}
