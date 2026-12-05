// Day 5: rules a|b as a set; an update is valid if sorting by the rules keeps it unchanged. Part 2 sums middles of re-sorted bad ones.
use std::cmp::Ordering;
use std::collections::HashSet;
fn main() {
    let p = std::env::args().nth(1).unwrap_or("input.txt".into());
    let s = std::fs::read_to_string(p).unwrap();
    let (rules, ups) = s.trim().split_once("\n\n").unwrap();
    let r: HashSet<(i64, i64)> = rules.lines().map(|l| {
        let (a, b) = l.split_once('|').unwrap();
        (a.parse().unwrap(), b.parse().unwrap())
    }).collect();
    let (mut p1, mut p2) = (0, 0);
    for l in ups.lines() {
        let u: Vec<i64> = l.split(',').map(|x| x.parse().unwrap()).collect();
        let mut t = u.clone();
        t.sort_by(|&a, &b| if r.contains(&(a, b)) { Ordering::Less } else if r.contains(&(b, a)) { Ordering::Greater } else { Ordering::Equal });
        if t == u { p1 += u[u.len() / 2]; } else { p2 += t[t.len() / 2]; }
    }
    println!("{}\n{}", p1, p2);
}
