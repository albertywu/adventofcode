// Count paths in a DAG with memoization; part 2 multiplies segment counts through fft and dac (either order).
use std::collections::HashMap;

struct G {
    adj: HashMap<String, Vec<String>>,
    memo: HashMap<(String, String), u64>,
}

impl G {
    fn paths(&mut self, a: &str, b: &str) -> u64 {
        if a == b { return 1; }
        let k = (a.to_string(), b.to_string());
        if let Some(&v) = self.memo.get(&k) { return v; }
        let next = self.adj.get(a).cloned().unwrap_or_default();
        let s = next.iter().map(|c| self.paths(c, b)).sum();
        self.memo.insert(k, s);
        s
    }
    fn via(&mut self, a: &str, b: &str, c: &str, d: &str) -> u64 {
        self.paths(a, b) * self.paths(b, c) * self.paths(c, d)
    }
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = std::fs::read_to_string(path).unwrap();
    let mut g = G { adj: HashMap::new(), memo: HashMap::new() };
    for l in data.lines() {
        if l.trim().is_empty() { continue; }
        let (a, b) = l.split_once(':').unwrap();
        g.adj.insert(a.trim().to_string(), b.split_whitespace().map(String::from).collect());
    }
    println!("{}", g.paths("you", "out"));
    let p2 = g.via("svr", "fft", "dac", "out") + g.via("svr", "dac", "fft", "out");
    println!("{}", p2);
}
