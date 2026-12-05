// Marble game on a circular doubly linked list stored in vectors; part 2 is 100x more marbles.
use std::env;
use std::fs;

fn play(players: usize, last: usize) -> u64 {
    let mut next = vec![0usize; last + 1];
    let mut prev = vec![0usize; last + 1];
    let mut scores = vec![0u64; players];
    let mut cur = 0;
    for m in 1..=last {
        if m % 23 == 0 {
            for _ in 0..7 {
                cur = prev[cur];
            }
            scores[m % players] += (m + cur) as u64;
            let (p, n) = (prev[cur], next[cur]);
            next[p] = n;
            prev[n] = p;
            cur = n;
        } else {
            let a = next[cur];
            let b = next[a];
            next[a] = m;
            prev[m] = a;
            next[m] = b;
            prev[b] = m;
            cur = m;
        }
    }
    *scores.iter().max().unwrap()
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let n: Vec<usize> = text
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .map(|s| s.parse().unwrap())
        .collect();
    println!("{}", play(n[0], n[1]));
    println!("{}", play(n[0], n[1] * 100));
}
