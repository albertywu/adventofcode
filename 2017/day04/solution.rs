// Part 1: lines with no repeated word. Part 2: no two words that are anagrams (compare sorted letters).
use std::collections::HashSet;
use std::env;
use std::fs;

fn ok(words: &[String]) -> bool {
    let set: HashSet<&String> = words.iter().collect();
    set.len() == words.len()
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let (mut p1, mut p2) = (0, 0);
    for line in text.lines() {
        let words: Vec<String> = line.split_whitespace().map(String::from).collect();
        if words.is_empty() {
            continue;
        }
        if ok(&words) {
            p1 += 1;
        }
        let sorted: Vec<String> = words
            .iter()
            .map(|w| {
                let mut c: Vec<char> = w.chars().collect();
                c.sort();
                c.into_iter().collect()
            })
            .collect();
        if ok(&sorted) {
            p2 += 1;
        }
    }
    println!("{}", p1);
    println!("{}", p2);
}
