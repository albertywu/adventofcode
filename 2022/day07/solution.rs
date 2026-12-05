// Walk the terminal log with a stack of running directory sizes; pop on "cd .." to finalize a directory total.
use std::env;
use std::fs;

fn pop(stack: &mut Vec<u64>, sizes: &mut Vec<u64>) {
    let s = stack.pop().unwrap();
    sizes.push(s);
    if let Some(top) = stack.last_mut() {
        *top += s;
    }
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let mut stack: Vec<u64> = vec![];
    let mut sizes: Vec<u64> = vec![];
    for line in data.lines() {
        if line == "$ cd /" {
            stack = vec![0];
        } else if line == "$ cd .." {
            pop(&mut stack, &mut sizes);
        } else if line.starts_with("$ cd ") {
            stack.push(0);
        } else if line.as_bytes().first().map_or(false, |c| c.is_ascii_digit()) {
            let n: u64 = line.split_whitespace().next().unwrap().parse().unwrap();
            *stack.last_mut().unwrap() += n;
        }
    }
    while !stack.is_empty() {
        pop(&mut stack, &mut sizes);
    }
    let root = *sizes.last().unwrap();
    let need = 30_000_000 - (70_000_000 - root);
    println!("{}", sizes.iter().filter(|&&s| s <= 100_000).sum::<u64>());
    println!("{}", sizes.iter().filter(|&&s| s >= need).min().unwrap());
}
