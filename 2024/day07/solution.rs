// Day 7: DFS over left-to-right operator choices (+, *, and || for part 2), pruning once the value exceeds the target.
fn ok(t: i64, n: &[i64], i: usize, cur: i64, cat: bool) -> bool {
    if cur > t { return false; }
    if i == n.len() { return cur == t; }
    if ok(t, n, i + 1, cur + n[i], cat) || ok(t, n, i + 1, cur * n[i], cat) { return true; }
    if cat {
        let mut m = 1;
        while m <= n[i] { m *= 10; }
        return ok(t, n, i + 1, cur * m + n[i], cat);
    }
    false
}
fn main() {
    let p = std::env::args().nth(1).unwrap_or("input.txt".into());
    let s = std::fs::read_to_string(p).unwrap();
    let (mut p1, mut p2) = (0i64, 0i64);
    for l in s.lines().filter(|l| !l.trim().is_empty()) {
        let (t, rest) = l.split_once(':').unwrap();
        let t: i64 = t.trim().parse().unwrap();
        let n: Vec<i64> = rest.split_whitespace().map(|x| x.parse().unwrap()).collect();
        if ok(t, &n, 1, n[0], false) { p1 += t; }
        if ok(t, &n, 1, n[0], true) { p2 += t; }
    }
    println!("{}\n{}", p1, p2);
}
