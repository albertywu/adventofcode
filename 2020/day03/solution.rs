// Day 3: count trees hit on a horizontally repeating grid for each slope (right, down).
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let g: Vec<&[u8]> = text.split_whitespace().map(|l| l.as_bytes()).collect();
    let trees = |dx: usize, dy: usize| -> u64 {
        (0..g.len()).step_by(dy).filter(|&y| g[y][(y / dy * dx) % g[0].len()] == b'#').count() as u64
    };
    println!("{}", trees(3, 1));
    let p: u64 = [(1, 1), (3, 1), (5, 1), (7, 1), (1, 2)].iter().map(|&(dx, dy)| trees(dx, dy)).product();
    println!("{}", p);
}
