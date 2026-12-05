// Day 7: key = (hand type from sorted card counts, card ranks). Part 2: J is a weak joker added to the biggest group.
use std::collections::HashMap;
use std::fs;

fn score(rows: &[(String, u64)], order: &str, joker: bool) -> u64 {
    let mut hs: Vec<(Vec<usize>, Vec<usize>, u64)> = rows.iter().map(|(h, bid)| {
        let mut c: HashMap<char, usize> = HashMap::new();
        for x in h.chars() { *c.entry(x).or_default() += 1; }
        let j = if joker { c.remove(&'J').unwrap_or(0) } else { 0 };
        let mut counts: Vec<usize> = c.values().cloned().collect();
        counts.sort_by(|a, b| b.cmp(a));
        if counts.is_empty() { counts.push(0); }
        counts[0] += j;
        let ranks = h.chars().map(|x| order.find(x).unwrap()).collect();
        (counts, ranks, *bid)
    }).collect();
    hs.sort(); // Vec comparison is lexicographic: matches the type ordering
    hs.iter().enumerate().map(|(i, h)| (i as u64 + 1) * h.2).sum()
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let data = fs::read_to_string(path).unwrap();
    let rows: Vec<(String, u64)> = data.lines().filter(|l| !l.is_empty()).map(|l| {
        let mut it = l.split_whitespace();
        (it.next().unwrap().to_string(), it.next().unwrap().parse().unwrap())
    }).collect();
    println!("{}\n{}", score(&rows, "23456789TJQKA", false), score(&rows, "J23456789TQKA", true));
}
