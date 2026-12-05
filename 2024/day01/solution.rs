// Day 1: sort both columns and pair them (part 1); weight left values by occurrences in right (part 2).
use std::collections::HashMap;
fn main() {
    let p = std::env::args().nth(1).unwrap_or("input.txt".into());
    let s = std::fs::read_to_string(p).unwrap();
    let (mut a, mut b) = (vec![], vec![]);
    for l in s.lines() {
        let v: Vec<i64> = l.split_whitespace().map(|x| x.parse().unwrap()).collect();
        if v.len() == 2 { a.push(v[0]); b.push(v[1]); }
    }
    a.sort(); b.sort();
    let mut c: HashMap<i64, i64> = HashMap::new();
    for &y in &b { *c.entry(y).or_insert(0) += 1; }
    let p1: i64 = a.iter().zip(&b).map(|(x, y)| (x - y).abs()).sum();
    let p2: i64 = a.iter().map(|x| x * c.get(x).copied().unwrap_or(0)).sum();
    println!("{}\n{}", p1, p2);
}
