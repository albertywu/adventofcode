// Layer d with range r catches a packet delayed by t iff (t+d) % (2*(r-1)) == 0.
use std::fs;

fn main() {
    let file = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(file).unwrap();
    let layers: Vec<(u64, u64, u64)> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let mut it = l.split(':').map(|x| x.trim().parse::<u64>().unwrap());
            let (d, r) = (it.next().unwrap(), it.next().unwrap());
            (d, r, (2 * (r - 1)).max(1))
        })
        .collect();
    let p1: u64 = layers.iter().filter(|&&(d, _, p)| d % p == 0).map(|&(d, r, _)| d * r).sum();
    let mut t = 0;
    while layers.iter().any(|&(d, _, p)| (t + d) % p == 0) {
        t += 1;
    }
    println!("{}", p1);
    println!("{}", t);
}
