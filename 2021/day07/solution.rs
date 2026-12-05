// Try every target position; cost is |d| (part 1) or d(d+1)/2 (part 2). Brute force is fast enough.
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let xs: Vec<i64> = text.trim().split(',').map(|x| x.parse().unwrap()).collect();
    let (lo, hi) = (*xs.iter().min().unwrap(), *xs.iter().max().unwrap());
    let best1 = (lo..=hi).map(|p| xs.iter().map(|x| (x - p).abs()).sum::<i64>()).min().unwrap();
    let best2 = (lo..=hi)
        .map(|p| xs.iter().map(|x| (x - p).abs() * ((x - p).abs() + 1) / 2).sum::<i64>())
        .min()
        .unwrap();
    println!("{}", best1);
    println!("{}", best2);
}
