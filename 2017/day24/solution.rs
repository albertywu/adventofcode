// DFS over all bridges; part 1 = max strength, part 2 = max (length, strength).
use std::env;
use std::fs;

struct State {
    comps: Vec<(i32, i32)>,
    used: Vec<bool>,
    best1: i32,
    best_len: i32,
    best_str: i32,
}

fn dfs(s: &mut State, port: i32, strength: i32, length: i32) {
    if strength > s.best1 {
        s.best1 = strength;
    }
    if length > s.best_len || (length == s.best_len && strength > s.best_str) {
        s.best_len = length;
        s.best_str = strength;
    }
    for i in 0..s.comps.len() {
        let (a, b) = s.comps[i];
        if !s.used[i] && (a == port || b == port) {
            s.used[i] = true;
            dfs(s, if a == port { b } else { a }, strength + a + b, length + 1);
            s.used[i] = false;
        }
    }
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let comps: Vec<(i32, i32)> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let mut p = l.trim().split('/');
            (p.next().unwrap().parse().unwrap(), p.next().unwrap().parse().unwrap())
        })
        .collect();
    let n = comps.len();
    let mut s = State { comps, used: vec![false; n], best1: 0, best_len: 0, best_str: 0 };
    dfs(&mut s, 0, 0, 0);
    println!("{}", s.best1);
    println!("{}", s.best_str);
}
