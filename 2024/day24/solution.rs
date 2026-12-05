// Simulate gates by memoised evaluation. Part 2: find wires violating ripple-carry adder rules.
use std::collections::{BTreeSet, HashMap};

#[derive(Clone)]
struct Gate {
    a: String,
    op: String,
    b: String,
    c: String,
}

fn ev(w: &str, vals: &mut HashMap<String, u64>, by_out: &HashMap<String, Gate>) -> u64 {
    if let Some(&v) = vals.get(w) {
        return v;
    }
    let g = &by_out[w];
    let x = ev(&g.a, vals, by_out);
    let y = ev(&g.b, vals, by_out);
    let r = match g.op.as_str() {
        "AND" => x & y,
        "OR" => x | y,
        _ => x ^ y,
    };
    vals.insert(w.to_string(), r);
    r
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = std::fs::read_to_string(path).unwrap();
    let (top, bot) = text.trim().split_once("\n\n").unwrap();
    let mut vals: HashMap<String, u64> = HashMap::new();
    for l in top.lines() {
        let (k, v) = l.split_once(": ").unwrap();
        vals.insert(k.to_string(), v.parse().unwrap());
    }
    let mut gates = Vec::new();
    let mut by_out = HashMap::new();
    for l in bot.lines() {
        let f: Vec<&str> = l.split_whitespace().collect();
        let g = Gate { a: f[0].into(), op: f[1].into(), b: f[2].into(), c: f[4].into() };
        by_out.insert(g.c.clone(), g.clone());
        gates.push(g);
    }
    let zs: BTreeSet<String> = by_out.keys().filter(|w| w.starts_with('z')).cloned().collect();
    let mut r = 0u64;
    for z in &zs {
        let n: u32 = z[1..].parse().unwrap();
        r |= ev(z, &mut vals, &by_out) << n;
    }
    println!("{}", r);
    let last = zs.iter().last().unwrap().clone();
    let xy = |w: &str| w.starts_with('x') || w.starts_with('y');
    let first = |a: &str, b: &str| (a == "x00" && b == "y00") || (a == "y00" && b == "x00");
    let mut bad = BTreeSet::new();
    for g in &gates {
        let users: Vec<&str> = gates
            .iter()
            .filter(|h| h.a == g.c || h.b == g.c)
            .map(|h| h.op.as_str())
            .collect();
        let zout = g.c.starts_with('z');
        if zout && g.c != last && g.op != "XOR" {
            bad.insert(g.c.clone());
        }
        if g.op == "XOR" && !xy(&g.a) && !zout {
            bad.insert(g.c.clone());
        }
        if g.op == "XOR" && xy(&g.a) && !first(&g.a, &g.b) && !users.contains(&"XOR") {
            bad.insert(g.c.clone());
        }
        if g.op == "AND" && !first(&g.a, &g.b) && !users.contains(&"OR") {
            bad.insert(g.c.clone());
        }
    }
    if by_out[&last].op != "OR" {
        bad.insert(last);
    }
    println!("{}", bad.into_iter().collect::<Vec<_>>().join(","));
}
