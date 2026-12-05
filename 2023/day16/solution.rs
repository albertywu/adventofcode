// Day 16: trace light through mirrors/splitters with an explicit stack over (row, col, dir) states; part 2 tries every edge entry.
use std::env;
use std::fs;

const DR: [i32; 4] = [-1, 0, 1, 0]; // up right down left
const DC: [i32; 4] = [0, 1, 0, -1];
const SLASH: [usize; 4] = [1, 0, 3, 2];
const BACK: [usize; 4] = [3, 2, 1, 0];

fn energized(grid: &[Vec<u8>], r0: i32, c0: i32, d0: usize) -> usize {
    let (h, w) = (grid.len() as i32, grid[0].len() as i32);
    let mut seen = vec![false; (h * w * 4) as usize];
    let mut cells = vec![false; (h * w) as usize];
    let mut count = 0;
    let mut stack = vec![(r0, c0, d0)];
    while let Some((r, c, d)) = stack.pop() {
        if r < 0 || r >= h || c < 0 || c >= w {
            continue;
        }
        let k = ((r * w + c) * 4) as usize + d;
        if seen[k] {
            continue;
        }
        seen[k] = true;
        if !cells[(r * w + c) as usize] {
            cells[(r * w + c) as usize] = true;
            count += 1;
        }
        let dirs: Vec<usize> = match grid[r as usize][c as usize] {
            b'/' => vec![SLASH[d]],
            b'\\' => vec![BACK[d]],
            b'|' if d % 2 == 1 => vec![0, 2],
            b'-' if d % 2 == 0 => vec![1, 3],
            _ => vec![d],
        };
        for nd in dirs {
            stack.push((r + DR[nd], c + DC[nd], nd));
        }
    }
    count
}

fn main() {
    let path = env::args().nth(1).unwrap_or("input.txt".to_string());
    let data = fs::read_to_string(path).unwrap();
    let grid: Vec<Vec<u8>> = data.lines().filter(|l| !l.is_empty()).map(|l| l.bytes().collect()).collect();
    let (h, w) = (grid.len() as i32, grid[0].len() as i32);
    println!("{}", energized(&grid, 0, 0, 1));
    let mut best = 0;
    for i in 0..h {
        best = best.max(energized(&grid, i, 0, 1)).max(energized(&grid, i, w - 1, 3));
    }
    for j in 0..w {
        best = best.max(energized(&grid, 0, j, 2)).max(energized(&grid, h - 1, j, 0));
    }
    println!("{}", best);
}
