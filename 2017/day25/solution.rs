// Parse the blueprint, simulate the Turing machine on a flat byte tape, count the ones.
use std::env;
use std::fs;

fn last_char(line: &str) -> u8 {
    line.trim_end().trim_end_matches(|c| c == '.' || c == ':').as_bytes().last().copied().unwrap()
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let mut rules = [[(0u8, 0i64, 0usize); 2]; 26];
    let (mut state, mut steps) = (0usize, 0usize);
    let (mut cur_state, mut cur_val, mut w, mut mv) = (0usize, 0usize, 0u8, 0i64);
    for raw in text.lines() {
        let line = raw.trim();
        if line.starts_with("Begin in state") {
            state = (last_char(line) - b'A') as usize;
        } else if line.starts_with("Perform") {
            steps = line.split_whitespace().nth(5).unwrap().parse().unwrap();
        } else if line.starts_with("In state") {
            cur_state = (last_char(line) - b'A') as usize;
        } else if line.starts_with("If the current value is") {
            cur_val = (last_char(line) - b'0') as usize;
        } else if line.starts_with("- Write") {
            w = last_char(line) - b'0';
        } else if line.starts_with("- Move") {
            mv = if line.contains("right") { 1 } else { -1 };
        } else if line.starts_with("- Continue") {
            rules[cur_state][cur_val] = (w, mv, (last_char(line) - b'A') as usize);
        }
    }
    let mut tape = vec![0u8; 2 * steps + 3];
    let mut pos = (steps + 1) as i64;
    for _ in 0..steps {
        let (wr, d, nx) = rules[state][tape[pos as usize] as usize];
        tape[pos as usize] = wr;
        pos += d;
        state = nx;
    }
    let ones: u64 = tape.iter().map(|&v| v as u64).sum();
    println!("{}", ones);
    println!("*");
}
