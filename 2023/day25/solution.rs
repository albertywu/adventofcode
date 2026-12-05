// Day 25: find the 3-edge cut with unit-capacity max-flow (BFS augmenting paths) from a fixed source to every other node.
// A sink on the far side has max flow exactly 3; the residual-reachable set from the source is then one component. Part 2 is the free star.
use std::collections::HashMap;
use std::env;
use std::fs;

struct Graph {
    adj: Vec<Vec<usize>>,
    to: Vec<usize>,
}

fn max_flow(g: &Graph, s: usize, t: usize, limit: usize) -> (usize, usize) {
    let n = g.adj.len();
    let mut res = vec![1i32; g.to.len()];
    let mut flow = 0;
    while flow < limit {
        let mut prev = vec![usize::MAX - 1; n]; // MAX-1 = unseen, MAX = source
        prev[s] = usize::MAX;
        let mut q = vec![s];
        let mut h = 0;
        while h < q.len() && prev[t] == usize::MAX - 1 {
            let u = q[h];
            h += 1;
            for &e in &g.adj[u] {
                if res[e] > 0 && prev[g.to[e]] == usize::MAX - 1 {
                    prev[g.to[e]] = e;
                    q.push(g.to[e]);
                }
            }
        }
        if prev[t] == usize::MAX - 1 {
            return (flow, prev.iter().filter(|&&p| p != usize::MAX - 1).count());
        }
        let mut v = t;
        while v != s {
            let e = prev[v];
            res[e] -= 1;
            res[e ^ 1] += 1;
            v = g.to[e ^ 1];
        }
        flow += 1;
    }
    (flow, 0)
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let mut ids: HashMap<&str, usize> = HashMap::new();
    let mut edges = Vec::new();
    for line in data.trim().lines() {
        let (a, rest) = line.split_once(": ").unwrap();
        let next = ids.len();
        let ai = *ids.entry(a).or_insert(next);
        for b in rest.split_whitespace() {
            let next = ids.len();
            let bi = *ids.entry(b).or_insert(next);
            edges.push((ai, bi));
        }
    }
    let n = ids.len();
    let mut g = Graph { adj: vec![Vec::new(); n], to: Vec::new() };
    for &(a, b) in &edges {
        for (u, v) in [(a, b), (b, a)] {
            g.adj[u].push(g.to.len());
            g.to.push(v);
        }
    }
    for t in 1..n {
        let (flow, size) = max_flow(&g, 0, t, 4);
        if flow == 3 {
            println!("{}", size * (n - size));
            break;
        }
    }
    println!("*");
}
