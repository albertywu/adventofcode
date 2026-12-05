// Part 1: min XOR-subset of buttons. Part 2: parity halving: f(t) = min over button subsets S whose
// effect matches t mod 2 (and <= t) of |S| + 2*f((t - effect(S)) / 2), memoized.
use std::collections::HashMap;

const INF: i64 = 1_000_000_000;

fn nums(s: &str) -> Vec<usize> {
    s.split(',').map(|x| x.parse().unwrap()).collect()
}

fn solve1(diag: &str, btns: &[Vec<usize>]) -> i64 {
    let mut target = 0u32;
    for (i, c) in diag.chars().enumerate() {
        if c == '#' { target |= 1 << i; }
    }
    let masks: Vec<u32> = btns.iter().map(|b| b.iter().fold(0, |a, &x| a | (1 << x))).collect();
    let mut best = INF;
    for m in 0u32..(1 << masks.len()) {
        let mut v = 0;
        for i in 0..masks.len() {
            if m >> i & 1 == 1 { v ^= masks[i]; }
        }
        if v == target { best = best.min(m.count_ones() as i64); }
    }
    best
}

fn f(t: Vec<i32>, by: &HashMap<Vec<i32>, Vec<(i64, Vec<i32>)>>, memo: &mut HashMap<Vec<i32>, i64>) -> i64 {
    if t.iter().all(|&x| x == 0) { return 0; }
    if let Some(&v) = memo.get(&t) { return v; }
    let key: Vec<i32> = t.iter().map(|x| x & 1).collect();
    let mut best = INF;
    if let Some(list) = by.get(&key) {
        for (cnt, eff) in list {
            if eff.iter().zip(&t).all(|(e, x)| e <= x) {
                let r: Vec<i32> = t.iter().zip(eff).map(|(x, e)| (x - e) / 2).collect();
                let v = f(r, by, memo);
                if v < INF { best = best.min(cnt + 2 * v); }
            }
        }
    }
    memo.insert(t, best);
    best
}

fn solve2(btns: &[Vec<usize>], goal: &[usize]) -> i64 {
    let n = goal.len();
    let mut by: HashMap<Vec<i32>, Vec<(i64, Vec<i32>)>> = HashMap::new();
    for m in 0u32..(1 << btns.len()) {
        let mut eff = vec![0i32; n];
        let mut cnt = 0;
        for (i, b) in btns.iter().enumerate() {
            if m >> i & 1 == 1 {
                cnt += 1;
                for &x in b { eff[x] += 1; }
            }
        }
        let key: Vec<i32> = eff.iter().map(|e| e & 1).collect();
        by.entry(key).or_default().push((cnt, eff));
    }
    let mut memo = HashMap::new();
    f(goal.iter().map(|&g| g as i32).collect(), &by, &mut memo)
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = std::fs::read_to_string(path).unwrap();
    let (mut p1, mut p2) = (0, 0);
    for line in data.lines() {
        if line.trim().is_empty() { continue; }
        let inner = |open: char, close: char, from: usize| -> Option<(usize, String)> {
            let s = line[from..].find(open)? + from;
            let e = line[s..].find(close)? + s;
            Some((e + 1, line[s + 1..e].to_string()))
        };
        let diag = inner('[', ']', 0).unwrap().1;
        let mut btns = Vec::new();
        let mut pos = 0;
        while let Some((np, s)) = inner('(', ')', pos) {
            btns.push(nums(&s));
            pos = np;
        }
        let goal = nums(&inner('{', '}', 0).unwrap().1);
        p1 += solve1(&diag, &btns);
        p2 += solve2(&btns, &goal);
    }
    println!("{}", p1);
    println!("{}", p2);
}
