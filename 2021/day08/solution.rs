// Part 1: count outputs of length 2,3,4,7 (digits 1,7,4,8). Part 2: a digit is identified by the sum, over its
// segments, of how often each segment appears among the 10 patterns (this score is unique per digit).
use std::collections::HashMap;
use std::env;
use std::fs;

fn freq(words: &[&str]) -> [usize; 7] {
    let mut f = [0; 7];
    for w in words {
        for b in w.bytes() {
            f[(b - b'a') as usize] += 1;
        }
    }
    f
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let std = ["abcefg", "cf", "acdeg", "acdfg", "bcdf", "abdfg", "abdefg", "acf", "abcdefg", "abcdfg"];
    let std_freq = freq(&std);
    let mut score: HashMap<usize, usize> = HashMap::new();
    for (d, s) in std.iter().enumerate() {
        score.insert(s.bytes().map(|b| std_freq[(b - b'a') as usize]).sum(), d);
    }
    let (mut p1, mut p2) = (0, 0);
    for l in text.lines() {
        let parts: Vec<&str> = l.split('|').collect();
        if parts.len() != 2 {
            continue;
        }
        let pats: Vec<&str> = parts[0].split_whitespace().collect();
        let outs: Vec<&str> = parts[1].split_whitespace().collect();
        let f = freq(&pats);
        let mut v = 0;
        for o in &outs {
            if matches!(o.len(), 2 | 3 | 4 | 7) {
                p1 += 1;
            }
            let t: usize = o.bytes().map(|b| f[(b - b'a') as usize]).sum();
            v = v * 10 + score[&t];
        }
        p2 += v;
    }
    println!("{}", p1);
    println!("{}", p2);
}
