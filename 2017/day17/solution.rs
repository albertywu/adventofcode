// Part 1: simulate 2017 insertions in a Vec. Part 2: 0 stays at index 0, so only track insertions landing at index 1.
use std::fs;

fn main() {
    let file = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let step: usize = fs::read_to_string(file).unwrap().trim().parse().unwrap();
    let mut buf = vec![0usize];
    let mut pos = 0;
    for v in 1..=2017 {
        pos = (pos + step) % buf.len() + 1;
        buf.insert(pos, v);
    }
    let i = buf.iter().position(|&x| x == 2017).unwrap();
    println!("{}", buf[(i + 1) % buf.len()]);
    let (mut pos, mut after0) = (0usize, 0usize);
    for v in 1..=50_000_000usize {
        pos = (pos + step) % v + 1;
        if pos == 1 {
            after0 = v;
        }
    }
    println!("{}", after0);
}
