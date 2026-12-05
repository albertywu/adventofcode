// First position where the last N characters are all distinct (N=4 then 14); answer is the 1-based end index.
use std::collections::HashSet;
use std::env;
use std::fs;

fn find(s: &[u8], n: usize) -> usize {
    for i in n..=s.len() {
        let set: HashSet<u8> = s[i - n..i].iter().cloned().collect();
        if set.len() == n {
            return i;
        }
    }
    0
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let s = data.trim().as_bytes();
    println!("{}", find(s, 4));
    println!("{}", find(s, 14));
}
