// Fuel = mass/3-2; part 2 repeats on the fuel itself until non-positive.
use std::fs;

fn fuel(m: i64) -> i64 { m / 3 - 2 }

fn total(m: i64) -> i64 {
    let mut t = 0;
    let mut f = fuel(m);
    while f > 0 { t += f; f = fuel(f); }
    t
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let ms: Vec<i64> = text.split_whitespace().map(|s| s.parse().unwrap()).collect();
    println!("{}", ms.iter().map(|&m| fuel(m)).sum::<i64>());
    println!("{}", ms.iter().map(|&m| total(m)).sum::<i64>());
}
