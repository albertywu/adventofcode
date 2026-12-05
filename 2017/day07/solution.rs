// Part 1: the root is the program nobody holds up. Part 2: walk down into the odd-weight subtree
// until its children are balanced; that node's weight must change by the difference of totals.
use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;

fn tot(n: &str, weight: &HashMap<String, i64>, kids: &HashMap<String, Vec<String>>, total: &mut HashMap<String, i64>) -> i64 {
    let mut t = weight[n];
    for c in &kids[n] {
        t += tot(c, weight, kids, total);
    }
    total.insert(n.to_string(), t);
    t
}

// Common child total and the odd child if n's children are unbalanced.
fn imbalance(n: &str, kids: &HashMap<String, Vec<String>>, total: &HashMap<String, i64>) -> Option<(i64, String)> {
    let mut counts: HashMap<i64, usize> = HashMap::new();
    for c in &kids[n] {
        *counts.entry(total[c]).or_insert(0) += 1;
    }
    if counts.len() < 2 {
        return None;
    }
    let good = *counts.iter().find(|(_, &k)| k > 1).unwrap().0;
    let odd = kids[n].iter().find(|c| total[*c] != good).unwrap().clone();
    Some((good, odd))
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let mut weight = HashMap::new();
    let mut kids: HashMap<String, Vec<String>> = HashMap::new();
    let mut order = Vec::new();
    for l in text.lines().filter(|l| !l.trim().is_empty()) {
        let (head, tail) = match l.split_once("->") {
            Some((h, t)) => (h, t),
            None => (l, ""),
        };
        let mut it = head.split_whitespace();
        let name = it.next().unwrap().to_string();
        let w: i64 = it.next().unwrap().trim_matches(|c| c == '(' || c == ')').parse().unwrap();
        weight.insert(name.clone(), w);
        kids.insert(name.clone(), tail.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect());
        order.push(name);
    }
    let held: HashSet<&String> = kids.values().flatten().collect();
    let root = order.iter().find(|n| !held.contains(n)).unwrap().clone();
    let mut total = HashMap::new();
    tot(&root, &weight, &kids, &mut total);
    let (mut want, mut node) = imbalance(&root, &kids, &total).unwrap();
    while let Some((w, nx)) = imbalance(&node, &kids, &total) {
        want = w;
        node = nx;
    }
    println!("{}", root);
    println!("{}", weight[&node] + want - total[&node]);
}
