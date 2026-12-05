// Discrete log of the card key by repeated multiplication (subject 7, mod 20201227), then transform the door key. Part 2 is the free star.
use std::fs;

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let data = fs::read_to_string(path).unwrap();
    let keys: Vec<u64> = data.split_whitespace().map(|x| x.parse().unwrap()).collect();
    let (card, door) = (keys[0], keys[1]);
    const M: u64 = 20201227;
    let (mut v, mut loops) = (1u64, 0u64);
    while v != card {
        v = v * 7 % M;
        loops += 1;
    }
    let mut key = 1u64;
    for _ in 0..loops {
        key = key * door % M;
    }
    println!("{}\n*", key);
}
