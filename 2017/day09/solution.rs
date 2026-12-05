// Single-pass state machine. Part 1: sum of group depths; part 2: non-cancelled characters inside garbage.
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let (mut depth, mut score, mut garbage) = (0u64, 0u64, 0u64);
    let (mut in_garbage, mut skip) = (false, false);
    for ch in text.trim().chars() {
        if skip {
            skip = false;
        } else if ch == '!' {
            skip = true;
        } else if in_garbage {
            if ch == '>' {
                in_garbage = false;
            } else {
                garbage += 1;
            }
        } else if ch == '<' {
            in_garbage = true;
        } else if ch == '{' {
            depth += 1;
            score += depth;
        } else if ch == '}' {
            depth -= 1;
        }
    }
    println!("{}", score);
    println!("{}", garbage);
}
