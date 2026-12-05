// Day 9: extrapolate with repeated differences; next value = sum of last elements, previous = same on reversed row.
use std::fs;

fn extrap(v: &[i64]) -> i64 {
    if v.iter().all(|&x| x == 0) { return 0; }
    let d: Vec<i64> = v.windows(2).map(|w| w[1] - w[0]).collect();
    v[v.len() - 1] + extrap(&d)
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let data = fs::read_to_string(path).unwrap();
    let (mut p1, mut p2) = (0, 0);
    for l in data.lines().filter(|l| !l.is_empty()) {
        let mut r: Vec<i64> = l.split_whitespace().map(|x| x.parse().unwrap()).collect();
        p1 += extrap(&r);
        r.reverse();
        p2 += extrap(&r);
    }
    println!("{}\n{}", p1, p2);
}
