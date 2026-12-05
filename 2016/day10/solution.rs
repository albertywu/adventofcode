// Simulate bots: hand out chips, any bot holding two chips fires per its low/high rule until none can.
use std::collections::HashMap;

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let text = std::fs::read_to_string(path).unwrap();
    let mut chips: HashMap<usize, Vec<i64>> = HashMap::new();
    let mut rules: HashMap<usize, [(bool, usize); 2]> = HashMap::new();
    let mut out: HashMap<usize, i64> = HashMap::new();
    for l in text.lines().filter(|l| !l.is_empty()) {
        let w: Vec<&str> = l.split_whitespace().collect();
        if w[0] == "value" {
            chips.entry(w[5].parse().unwrap()).or_default().push(w[1].parse().unwrap());
        } else {
            rules.insert(
                w[1].parse().unwrap(),
                [(w[5] == "output", w[6].parse().unwrap()), (w[10] == "output", w[11].parse().unwrap())],
            );
        }
    }
    let mut stack: Vec<usize> = chips.iter().filter(|(_, c)| c.len() == 2).map(|(b, _)| *b).collect();
    let mut p1 = -1i64;
    while let Some(b) = stack.pop() {
        let c = std::mem::take(chips.get_mut(&b).unwrap());
        let (lo, hi) = (c[0].min(c[1]), c[0].max(c[1]));
        if lo == 17 && hi == 61 {
            p1 = b as i64;
        }
        let r = rules[&b];
        for (t, v) in [(r[0], lo), (r[1], hi)] {
            if t.0 {
                out.insert(t.1, v);
            } else {
                let e = chips.entry(t.1).or_default();
                e.push(v);
                if e.len() == 2 {
                    stack.push(t.1);
                }
            }
        }
    }
    println!("{}", p1);
    println!("{}", out[&0] * out[&1] * out[&2]);
}
