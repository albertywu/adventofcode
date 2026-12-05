// Simulate steps: +1 everywhere, cascade flashes (each flash adds 1 to its 8 neighbours), reset flashed cells to 0.
// Part 1: flashes in the first 100 steps. Part 2: first step on which all cells flash.
use std::env;
use std::fs;

fn step(g: &mut Vec<Vec<u8>>) -> usize {
    let (h, w) = (g.len() as i32, g[0].len() as i32);
    let mut stack: Vec<(i32, i32)> = Vec::new();
    for r in 0..h {
        for c in 0..w {
            g[r as usize][c as usize] += 1;
            if g[r as usize][c as usize] == 10 {
                stack.push((r, c));
            }
        }
    }
    let mut flashed = 0;
    while let Some((r, c)) = stack.pop() {
        flashed += 1;
        for dr in -1..=1 {
            for dc in -1..=1 {
                let (a, b) = (r + dr, c + dc);
                if (dr != 0 || dc != 0) && a >= 0 && a < h && b >= 0 && b < w {
                    g[a as usize][b as usize] += 1;
                    if g[a as usize][b as usize] == 10 {
                        stack.push((a, b));
                    }
                }
            }
        }
    }
    for row in g.iter_mut() {
        for v in row.iter_mut() {
            if *v > 9 {
                *v = 0;
            }
        }
    }
    flashed
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let mut g: Vec<Vec<u8>> = text.split_whitespace().map(|l| l.bytes().map(|b| b - b'0').collect()).collect();
    let cells = g.len() * g[0].len();
    let (mut total, mut n, mut first_all) = (0, 0, 0);
    while first_all == 0 || n < 100 {
        n += 1;
        let f = step(&mut g);
        if n <= 100 {
            total += f;
        }
        if f == cells && first_all == 0 {
            first_all = n;
        }
    }
    println!("{}", total);
    println!("{}", first_all);
}
