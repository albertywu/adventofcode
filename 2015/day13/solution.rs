// Seating: brute-force all circular permutations (first person fixed); part 2 adds a neutral "me".
use std::collections::HashMap;

fn rec(n: usize, val: &Vec<Vec<i64>>, used: &mut Vec<bool>, last: usize, count: usize, sum: i64, top: &mut i64) {
    if count == n {
        *top = (*top).max(sum + val[last][0]);
        return;
    }
    for i in 1..n {
        if used[i] {
            continue;
        }
        used[i] = true;
        rec(n, val, used, i, count + 1, sum + val[last][i], top);
        used[i] = false;
    }
}

fn best(n: usize, val: &Vec<Vec<i64>>) -> i64 {
    let mut used = vec![false; n];
    used[0] = true;
    let mut top = i64::MIN;
    rec(n, val, &mut used, 0, 1, 0, &mut top);
    top
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = std::fs::read_to_string(path).unwrap();
    let mut idx: HashMap<String, usize> = HashMap::new();
    let mut edges: Vec<(usize, usize, i64)> = vec![];
    for line in text.lines() {
        // "A would gain 54 happiness units by sitting next to B."
        let w: Vec<&str> = line.trim_end_matches('.').split_whitespace().collect();
        if w.len() < 11 {
            continue;
        }
        let mut id = |s: &str| {
            let k = idx.len();
            *idx.entry(s.to_string()).or_insert(k)
        };
        let a = id(w[0]);
        let b = id(w[10]);
        let mut v: i64 = w[3].parse().unwrap();
        if w[2] == "lose" {
            v = -v;
        }
        edges.push((a, b, v));
    }
    let n = idx.len();
    for k in [n, n + 1] {
        let mut val = vec![vec![0i64; k]; k];
        for &(a, b, v) in &edges {
            val[a][b] += v;
            val[b][a] += v;
        }
        println!("{}", best(k, &val));
    }
}
