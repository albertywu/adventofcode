// Simulate bingo: draw numbers, mark boards, record each board's win in order. Score = sum of unmarked * last draw.
use std::env;
use std::fs;

struct Board {
    v: [[i64; 5]; 5],
    m: [[bool; 5]; 5],
    won: bool,
}

impl Board {
    fn wins(&self) -> bool {
        (0..5).any(|i| (0..5).all(|j| self.m[i][j]) || (0..5).all(|j| self.m[j][i]))
    }
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let blocks: Vec<&str> = text.trim().split("\n\n").collect();
    let draws: Vec<i64> = blocks[0].split(',').map(|x| x.parse().unwrap()).collect();
    let mut boards: Vec<Board> = blocks[1..]
        .iter()
        .map(|blk| {
            let mut b = Board { v: [[0; 5]; 5], m: [[false; 5]; 5], won: false };
            for (r, l) in blk.lines().enumerate() {
                for (c, f) in l.split_whitespace().enumerate() {
                    b.v[r][c] = f.parse().unwrap();
                }
            }
            b
        })
        .collect();
    let mut scores = Vec::new();
    for &d in &draws {
        for b in boards.iter_mut() {
            if b.won {
                continue;
            }
            for r in 0..5 {
                for c in 0..5 {
                    if b.v[r][c] == d {
                        b.m[r][c] = true;
                    }
                }
            }
            if b.wins() {
                b.won = true;
                let mut s = 0;
                for r in 0..5 {
                    for c in 0..5 {
                        if !b.m[r][c] {
                            s += b.v[r][c];
                        }
                    }
                }
                scores.push(s * d);
            }
        }
    }
    println!("{}", scores[0]);
    println!("{}", scores[scores.len() - 1]);
}
