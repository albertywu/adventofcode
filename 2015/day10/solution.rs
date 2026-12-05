// Day 10: iterate look-and-say 40 and 50 times with a run-length scan.
use std::fs;

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let mut s: Vec<u8> = fs::read_to_string(path).unwrap().trim().bytes().collect();
    let (mut p1, mut p2) = (0, 0);
    for step in 1..=50 {
        let mut out = Vec::new();
        let mut i = 0;
        while i < s.len() {
            let mut j = i;
            while j < s.len() && s[j] == s[i] {
                j += 1;
            }
            out.extend((j - i).to_string().bytes());
            out.push(s[i]);
            i = j;
        }
        s = out;
        if step == 40 {
            p1 = s.len();
        }
        if step == 50 {
            p2 = s.len();
        }
    }
    println!("{}", p1);
    println!("{}", p2);
}
