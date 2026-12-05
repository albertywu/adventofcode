// Sum calories per elf (blank-line separated groups); part 1 max, part 2 top-3 sum.
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let mut totals: Vec<u64> = data
        .trim()
        .split("\n\n")
        .map(|g| g.split_whitespace().map(|x| x.parse::<u64>().unwrap()).sum())
        .collect();
    totals.sort_unstable_by(|a, b| b.cmp(a));
    println!("{}", totals[0]);
    println!("{}", totals[0] + totals[1] + totals[2]);
}
