// Day 9: part 1 first number that is not a sum of two of the previous 25; part 2 contiguous run summing to it (sliding window).
use std::env;
use std::fs;

const W: usize = 25;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let n: Vec<i64> = text.split_whitespace().map(|x| x.parse().unwrap()).collect();
    let ok = |i: usize| {
        (i - W..i).any(|a| (a + 1..i).any(|b| n[a] != n[b] && n[a] + n[b] == n[i]))
    };
    let t = (W..n.len()).map(|i| (i, n[i])).find(|&(i, _)| !ok(i)).unwrap().1;
    println!("{}", t);
    let (mut lo, mut s) = (0, 0);
    for hi in 0..n.len() {
        s += n[hi];
        while s > t {
            s -= n[lo];
            lo += 1;
        }
        if s == t && hi > lo {
            let r = &n[lo..=hi];
            println!("{}", r.iter().min().unwrap() + r.iter().max().unwrap());
            break;
        }
    }
}
