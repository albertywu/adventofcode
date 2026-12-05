// Day 2: a report is safe if strictly monotone with steps of 1-3; part 2 tries removing each level.
fn safe(r: &[i64]) -> bool {
    let d: Vec<i64> = r.windows(2).map(|w| w[1] - w[0]).collect();
    d.iter().all(|&x| (1..=3).contains(&x)) || d.iter().all(|&x| (-3..=-1).contains(&x))
}
fn main() {
    let p = std::env::args().nth(1).unwrap_or("input.txt".into());
    let s = std::fs::read_to_string(p).unwrap();
    let (mut p1, mut p2) = (0, 0);
    for l in s.lines() {
        let r: Vec<i64> = l.split_whitespace().map(|x| x.parse().unwrap()).collect();
        if r.is_empty() { continue; }
        if safe(&r) { p1 += 1; }
        if (0..r.len()).any(|i| {
            let mut t = r.clone();
            t.remove(i);
            safe(&t)
        }) { p2 += 1; }
    }
    println!("{}\n{}", p1, p2);
}
