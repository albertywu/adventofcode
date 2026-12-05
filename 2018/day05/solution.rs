// Stack-based reaction (adjacent same letter, opposite case). Part 2: try removing each letter type.
use std::env;
use std::fs;

fn react(s: &[u8], skip: u8) -> usize {
    let mut st: Vec<u8> = Vec::with_capacity(s.len());
    for &c in s {
        if skip != 0 && (c | 0x20) == skip {
            continue;
        }
        match st.last() {
            Some(&t) if t != c && (t | 0x20) == (c | 0x20) => {
                st.pop();
            }
            _ => st.push(c),
        }
    }
    st.len()
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let s = text.trim().as_bytes();
    println!("{}", react(s, 0));
    println!("{}", (b'a'..=b'z').map(|t| react(s, t)).min().unwrap());
}
