// Day 6: count hold times h in [0,T] with h*(T-h) > D. Part 2 treats the rows as single concatenated numbers.
use std::fs;

fn ways(t: u64, d: u64) -> u64 {
    (0..=t).filter(|h| h * (t - h) > d).count() as u64
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".into());
    let data = fs::read_to_string(path).unwrap();
    let mut rows = data.lines().map(|l| l.split(':').nth(1).unwrap().split_whitespace().collect::<Vec<&str>>());
    let (ts, ds) = (rows.next().unwrap(), rows.next().unwrap());
    let p1: u64 = ts.iter().zip(&ds).map(|(t, d)| ways(t.parse().unwrap(), d.parse().unwrap())).product();
    println!("{}\n{}", p1, ways(ts.concat().parse().unwrap(), ds.concat().parse().unwrap()));
}
