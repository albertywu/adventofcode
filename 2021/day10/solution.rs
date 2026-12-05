// Stack-match brackets. A mismatched closer scores for part 1; lines that just run out leave a stack whose
// completion string is scored base-5 for part 2 (answer = median).
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let close = |c: char| match c {
        '(' => Some(')'),
        '[' => Some(']'),
        '{' => Some('}'),
        '<' => Some('>'),
        _ => None,
    };
    let err = |c: char| match c { ')' => 3u64, ']' => 57, '}' => 1197, _ => 25137 };
    let fix = |c: char| match c { ')' => 1u64, ']' => 2, '}' => 3, _ => 4 };
    let mut p1 = 0;
    let mut scores: Vec<u64> = Vec::new();
    for line in text.split_whitespace() {
        let mut stack: Vec<char> = Vec::new();
        let mut corrupt = false;
        for ch in line.chars() {
            if let Some(c) = close(ch) {
                stack.push(c);
            } else if stack.pop() != Some(ch) {
                p1 += err(ch);
                corrupt = true;
                break;
            }
        }
        if !corrupt {
            scores.push(stack.iter().rev().fold(0, |s, &c| s * 5 + fix(c)));
        }
    }
    scores.sort();
    println!("{}", p1);
    println!("{}", scores[scores.len() / 2]);
}
