// Day 4: matches per card; part 1 = 2^(m-1) points, part 2 = each card wins copies of the next m cards.
use std::collections::HashSet;
use std::fs;

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let data = fs::read_to_string(path).unwrap();
    let cards: Vec<usize> = data.lines().filter(|l| !l.is_empty()).map(|line| {
        let body = line.split(':').nth(1).unwrap();
        let mut it = body.split('|');
        let win: HashSet<&str> = it.next().unwrap().split_whitespace().collect();
        it.next().unwrap().split_whitespace().filter(|x| win.contains(x)).count()
    }).collect();
    let p1: u64 = cards.iter().filter(|&&m| m > 0).map(|&m| 1u64 << (m - 1)).sum();
    let mut cnt = vec![1u64; cards.len()];
    for (i, &m) in cards.iter().enumerate() {
        for j in i + 1..=(i + m).min(cards.len() - 1) {
            cnt[j] += cnt[i];
        }
    }
    println!("{}\n{}", p1, cnt.iter().sum::<u64>());
}
