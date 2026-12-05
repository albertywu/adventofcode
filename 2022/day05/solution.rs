// Parse stacks from the drawing (crate letters at column 1+4i), then apply moves one-by-one (p1) or in bulk (p2).
use std::env;
use std::fs;

fn run(stacks: &[Vec<u8>], moves: &[Vec<usize>], bulk: bool) -> String {
    let mut st = stacks.to_vec();
    for m in moves {
        let (k, a, b) = (m[0], m[1] - 1, m[2] - 1);
        let at = st[a].len() - k;
        let mut chunk = st[a].split_off(at);
        if !bulk {
            chunk.reverse();
        }
        st[b].extend(chunk);
    }
    st.iter().filter_map(|s| s.last()).map(|&c| c as char).collect()
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let (top, mv) = data.trim_end().split_once("\n\n").unwrap();
    let mut rows: Vec<&str> = top.lines().collect();
    rows.pop();
    let n = (rows[rows.len() - 1].len() + 1) / 4;
    let mut stacks: Vec<Vec<u8>> = vec![vec![]; n];
    for row in rows.iter().rev() {
        let b = row.as_bytes();
        for i in 0..n {
            if 1 + 4 * i < b.len() && b[1 + 4 * i] != b' ' {
                stacks[i].push(b[1 + 4 * i]);
            }
        }
    }
    let moves: Vec<Vec<usize>> = mv
        .lines()
        .map(|l| l.split_whitespace().filter_map(|w| w.parse().ok()).collect())
        .collect();
    println!("{}", run(&stacks, &moves, false));
    println!("{}", run(&stacks, &moves, true));
}
