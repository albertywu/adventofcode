// Part 1: direct simulation with the deterministic die. Part 2: memoized count of universes per (pos, score) state.
use std::collections::HashMap;

type Key = (usize, usize, usize, usize);

// Universes won by (player about to move, the other player).
fn wins(me: usize, other: usize, my_score: usize, other_score: usize, sums: &[usize], memo: &mut HashMap<Key, (u64, u64)>) -> (u64, u64) {
    let key = (me, other, my_score, other_score);
    if let Some(&v) = memo.get(&key) {
        return v;
    }
    let mut total = (0, 0);
    for &s in sums {
        let np = (me + s - 1) % 10 + 1;
        let ns = my_score + np;
        if ns >= 21 {
            total.0 += 1;
        } else {
            let (b, a) = wins(other, np, other_score, ns, sums, memo);
            total.0 += a;
            total.1 += b;
        }
    }
    memo.insert(key, total);
    total
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = std::fs::read_to_string(path).unwrap();
    let start: Vec<usize> = data.lines().filter(|l| !l.is_empty()).map(|l| l.split(": ").nth(1).unwrap().parse().unwrap()).collect();
    let (p1, p2) = (start[0], start[1]);

    let (mut pos, mut score) = ([p1, p2], [0usize; 2]);
    let (mut rolls, mut die, mut turn) = (0, 0, 0);
    while score[0] < 1000 && score[1] < 1000 {
        let mut mv = 0;
        for _ in 0..3 {
            die = die % 100 + 1;
            mv += die;
        }
        rolls += 3;
        pos[turn] = (pos[turn] + mv - 1) % 10 + 1;
        score[turn] += pos[turn];
        turn ^= 1;
    }
    println!("{}", score[0].min(score[1]) * rolls);

    let mut sums = Vec::new();
    for a in 1..=3 {
        for b in 1..=3 {
            for c in 1..=3 {
                sums.push(a + b + c);
            }
        }
    }
    let mut memo = HashMap::new();
    let (a, b) = wins(p1, p2, 0, 0, &sums, &mut memo);
    println!("{}", a.max(b));
}
