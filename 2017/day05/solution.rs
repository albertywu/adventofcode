// Simulate the jump maze. Part 1: offset always +1 after a jump; part 2: -1 if offset >= 3 else +1.
use std::env;
use std::fs;

fn run(base: &[i64], strange: bool) -> u64 {
    let mut j = base.to_vec();
    let (mut pc, mut steps) = (0i64, 0u64);
    while pc >= 0 && (pc as usize) < j.len() {
        let o = j[pc as usize];
        j[pc as usize] += if strange && o >= 3 { -1 } else { 1 };
        pc += o;
        steps += 1;
    }
    steps
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let base: Vec<i64> = text.split_whitespace().map(|x| x.parse().unwrap()).collect();
    println!("{}", run(&base, false));
    println!("{}", run(&base, true));
}
