// Day 3: walk and record visited coordinates; part 2 alternates moves between Santa and Robo-Santa.
use std::collections::HashSet;
use std::fs;

fn houses(s: &str, n: usize) -> usize {
    let mut pos = vec![(0i32, 0i32); n];
    let mut seen = HashSet::new();
    seen.insert((0, 0));
    for (i, c) in s.chars().enumerate() {
        let p = &mut pos[i % n];
        match c {
            '^' => p.1 += 1,
            'v' => p.1 -= 1,
            '>' => p.0 += 1,
            '<' => p.0 -= 1,
            _ => {}
        }
        seen.insert(*p);
    }
    seen.len()
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("input.txt".to_string());
    let s = fs::read_to_string(path).unwrap();
    let s = s.trim();
    println!("{}", houses(s, 1));
    println!("{}", houses(s, 2));
}
