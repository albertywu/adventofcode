// Crab Cups as a successor array (linked list by label); part 2 uses 1M cups and 10M moves.
use std::fs;

fn play(digits: &[usize], n: usize, moves: usize) -> Vec<usize> {
    let mut order = digits.to_vec();
    order.extend(digits.len() + 1..=n);
    let mut nxt = vec![0usize; n + 1];
    for i in 0..n {
        nxt[order[i]] = order[(i + 1) % n];
    }
    let mut cur = order[0];
    for _ in 0..moves {
        let a = nxt[cur];
        let b = nxt[a];
        let c = nxt[b];
        nxt[cur] = nxt[c];
        let mut d = if cur == 1 { n } else { cur - 1 };
        while d == a || d == b || d == c {
            d = if d == 1 { n } else { d - 1 };
        }
        nxt[c] = nxt[d];
        nxt[d] = a;
        cur = nxt[cur];
    }
    nxt
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let data = fs::read_to_string(path).unwrap();
    let digits: Vec<usize> = data.trim().bytes().map(|b| (b - b'0') as usize).collect();
    let nxt = play(&digits, digits.len(), 100);
    let mut s = String::new();
    let mut x = nxt[1];
    while x != 1 {
        s.push_str(&x.to_string());
        x = nxt[x];
    }
    println!("{}", s);
    let nxt = play(&digits, 1000000, 10000000);
    println!("{}", nxt[1] * nxt[nxt[1]]);
}
