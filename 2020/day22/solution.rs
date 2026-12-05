// Crab Combat with VecDeque; part 2 is Recursive Combat with per-game seen-state set (repeat => player 1 wins).
use std::collections::{HashSet, VecDeque};
use std::fs;

fn score(d: &VecDeque<usize>) -> usize {
    d.iter().enumerate().map(|(i, c)| c * (d.len() - i)).sum()
}

fn play(mut p1: VecDeque<usize>, mut p2: VecDeque<usize>, recursive: bool) -> (u8, VecDeque<usize>) {
    let mut seen: HashSet<(Vec<usize>, Vec<usize>)> = HashSet::new();
    while !p1.is_empty() && !p2.is_empty() {
        if recursive && !seen.insert((p1.iter().cloned().collect(), p2.iter().cloned().collect())) {
            return (1, p1);
        }
        let (x, y) = (p1.pop_front().unwrap(), p2.pop_front().unwrap());
        let p1wins = if recursive && p1.len() >= x && p2.len() >= y {
            play(p1.iter().take(x).cloned().collect(), p2.iter().take(y).cloned().collect(), true).0 == 1
        } else {
            x > y
        };
        if p1wins {
            p1.push_back(x);
            p1.push_back(y);
        } else {
            p2.push_back(y);
            p2.push_back(x);
        }
    }
    if p1.is_empty() { (2, p2) } else { (1, p1) }
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let data = fs::read_to_string(path).unwrap();
    let decks: Vec<VecDeque<usize>> =
        data.trim().split("\n\n").map(|b| b.lines().skip(1).map(|x| x.parse().unwrap()).collect()).collect();
    println!("{}", score(&play(decks[0].clone(), decks[1].clone(), false).1));
    println!("{}", score(&play(decks[0].clone(), decks[1].clone(), true).1));
}
