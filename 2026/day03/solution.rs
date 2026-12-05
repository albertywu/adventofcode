// Day 3: count squares (axis-aligned; then any rotation) whose four corners are all trees.
// Every square has one edge vector (a, b), a > 0, b >= 0; corners p, p+(a,b), p+(a-b,a+b), p+(-b,a).
use std::env;
use std::fs;

struct Grid {
    tree: Vec<Vec<bool>>,
    h: i64,
    w: i64,
}

impl Grid {
    fn at(&self, x: i64, y: i64) -> bool {
        x >= 0 && x < self.w && self.tree[y as usize][x as usize]
    }

    fn count(&self, axis_only: bool) -> u64 {
        let mut n = 0;
        for a in 1..self.h {
            let max_b = if axis_only { 1 } else { self.h - a };
            for b in 0..max_b {
                for y in 0..self.h - a - b {
                    for x in 0..self.w {
                        if self.at(x, y)
                            && self.at(x + a, y + b)
                            && self.at(x + a - b, y + a + b)
                            && self.at(x - b, y + a)
                        {
                            n += 1;
                        }
                    }
                }
            }
        }
        n
    }
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "input.txt".to_string());
    let text = fs::read_to_string(path).unwrap();
    let tree: Vec<Vec<bool>> = text
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| l.chars().map(|c| c == '#').collect())
        .collect();
    let g = Grid { h: tree.len() as i64, w: tree[0].len() as i64, tree };
    println!("{}", g.count(true));
    println!("{}", g.count(false));
}
