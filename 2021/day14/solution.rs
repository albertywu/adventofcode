// Track counts of adjacent pairs instead of the polymer; each step maps pair AB -> AC and CB.
use std::collections::HashMap;

fn solve(template: &[u8], rules: &HashMap<(u8, u8), u8>, steps: usize) -> u64 {
    let mut pairs: HashMap<(u8, u8), u64> = HashMap::new();
    for w in template.windows(2) {
        *pairs.entry((w[0], w[1])).or_default() += 1;
    }
    for _ in 0..steps {
        let mut next = HashMap::new();
        for (&(a, b), &n) in &pairs {
            let c = rules[&(a, b)];
            *next.entry((a, c)).or_default() += n;
            *next.entry((c, b)).or_default() += n;
        }
        pairs = next;
    }
    let mut letters: HashMap<u8, u64> = HashMap::new();
    for (&(a, _), &n) in &pairs {
        *letters.entry(a).or_default() += n;
    }
    *letters.entry(template[template.len() - 1]).or_default() += 1;
    letters.values().max().unwrap() - letters.values().min().unwrap()
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = std::fs::read_to_string(path).unwrap();
    let (head, body) = data.trim().split_once("\n\n").unwrap();
    let mut rules = HashMap::new();
    for l in body.lines() {
        let (p, c) = l.split_once(" -> ").unwrap();
        rules.insert((p.as_bytes()[0], p.as_bytes()[1]), c.as_bytes()[0]);
    }
    println!("{}", solve(head.as_bytes(), &rules, 10));
    println!("{}", solve(head.as_bytes(), &rules, 40));
}
